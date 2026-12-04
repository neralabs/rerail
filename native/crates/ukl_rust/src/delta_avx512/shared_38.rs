//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use rerail_ukl_lanes::x86::avx512::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::x86::avx512_w16::*;
use super::shared::*;

/// `consolidate_sketch`'s chunk of every lane.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i5aaf21076bf2c42e(cx: Cx) {
	let mut v24: R<1>;
	let mut v25: u64;
	let mut v26: u64;
	let mut v27: u64;
	let mut v28: u64;
	let mut v29: u64;
	let mut v30: u64;
	let mut v31: u64;
	let mut v32: u64;
	let mut v33: u64;
	let mut v34: u64;
	let mut v35: u64;
	let mut v36: u64;
	let mut v37: u64;
	let mut v38: u64;
	let mut v39: u64;
	let mut v40: u64;
	let mut v41: u64;
	let mut v42: u64;
	let mut v43: u64;
	let mut v44: u64;
	let mut v45: u64;
	let mut v46: u64;
	let mut v47: u64;
	let mut v48: u64;
	let mut v49: u64;
	let mut v50: u64;
	let mut v51: u64;
	let mut v52: u64;
	let mut v53: u32;
	let mut v58: u64;
	let mut v59: u64;
	let mut v68: u32;
	let mut v74: i64;
	let mut v78: u64;
	let mut v94: u32;
	let mut v96: u32;
	let mut v97: u32;
	let mut v100: u32;
	let mut v104: u32;
	let mut v109: u32;
	let mut v114: u32;
	let mut v128: u32;
	let mut v129: R<1>;
	let mut v130: u32;
	let mut v131: u64;
	let mut v132: u64;
	let mut v134: u64;
	let mut v137: u32;
	let mut v118: u32;
	let mut v123: u32;
	let mut v141: u32;
	let mut v145: u64;
	let mut v148: u64;
	let mut v154: u64;
	let mut v155: u64;
	let mut v156: u64;
	let mut v157: u32;
	let mut v158: R<1>;
	let mut v159: R<1>;
	let mut v160: bool;
	let mut v162: u64;
	let mut v167: u32;
	let mut v168: bool;
	let mut v182: R<1>;
	let mut v179: u32;
	let mut v180: bool;
	let mut v173: u32;
	let mut v174: bool;
	let mut v183: bool;
	let mut v191: R<1>;
	let mut v187: u32;
	let mut v189: R<1>;
	let mut v203: R<2>;
	let mut v204: R<2>;
	let mut v206: R<2>;
	let mut v209: R<2>;
	let mut v210: u64;
	let mut v211: u32;
	let mut v212: u64;
	let mut v213: R<2>;
	let mut v214: R<1>;
	let mut v215: u32;
	let mut v216: R<2>;
	let mut v218: R<1>;
	let mut v219: R<1>;
	let mut v220: bool;
	let mut v199: u32;
	let mut v193: i32;
	let mut v195: R<1>;
	let mut v223: R<2>;
	let mut v227: R<2>;
	let mut v231: u32;
	let mut v232: u64;
	let mut v234: u32;
	let mut v235: u64;
	let mut v236: R<2>;
	let mut v241: u64;
	let mut v244: u64;
	let mut v245: R<2>;
	let mut v246: R<1>;
	let mut v247: u32;
	let mut v250: R<1>;
	let mut v251: u32;
	let mut v252: R<2>;
	let mut v253: u64;
	let mut v255: u64;
	let mut v257: u32;
	let mut v258: u32;
	let mut v260: i64;
	let mut v263: i32;
	let mut v267: u32;
	let mut v271: u32;
	let mut v272: u32;
	let mut v276: u32;
	let mut v277: R<2>;
	let mut v278: u32;
	let mut v281: u32;
	let mut v284: u64;
	let mut v285: u32;
	let mut v279: bool;
	let mut v290: i64;
	let mut v293: i32;
	let mut v297: u32;
	let mut v298: u32;
	let mut v299: u32;
	let mut v302: u64;
	let mut v308: u64;
	let mut v309: u32;
	let mut v311: u64;
	let mut v312: u32;
	let mut v325: u64;
	let mut v326: R<1>;
	let mut v327: bool;
	let mut v328: bool;
	let mut v318: R<2>;
	let mut v319: u64;
	let mut v321: R<1>;
	let mut v322: R<1>;
	let mut v323: bool;
	let mut v339: R<2>;
	let mut v343: R<2>;
	let mut v346: R<2>;
	let mut v348: R<1>;
	let mut v349: u32;
	let mut v352: u32;
	let mut v353: R<1>;
	let mut v355: u64;
	let mut v356: u32;
	let mut v358: R<1>;
	let mut v359: R<1>;
	let mut v360: bool;
	let mut v362: R<1>;
	let mut v363: u32;
	let mut v364: R<2>;
	let mut v366: R<2>;
	let mut v368: u32;
	let mut v372: u32;
	let mut v377: R<2>;
	let mut v380: R<2>;
	let mut v681: u64;
	let mut v381: R<2>;
	let mut v382: bool;
	let mut v684: u64;
	let mut v685: u64;
	let mut v686: u32;
	let mut v687: u64;
	let mut v691: u64;
	let mut v387: R<1>;
	let mut v385: bool;
	let mut v829: u32;
	let mut v830: u64;
	let mut v835: u32;
	let mut v695: R<1>;
	let mut v696: u32;
	let mut v702: u32;
	let mut v705: u32;
	let mut v388: R<1>;
	let mut v389: R<1>;
	let mut v390: R<1>;
	let mut v391: R<1>;
	let mut v392: R<1>;
	let mut v393: u32;
	let mut v394: bool;
	let mut v396: R<1>;
	let mut v397: R<1>;
	let mut v398: R<1>;
	let mut v399: bool;
	let mut v831: u32;
	let mut v832: u64;
	let mut v837: u32;
	let mut v843: u32;
	let mut v844: u32;
	let mut v707: R<1>;
	let mut v708: R<1>;
	let mut v419: u32;
	let mut v426: u32;
	let mut v421: u32;
	let mut v423: R<1>;
	let mut v424: bool;
	let mut v402: u64;
	let mut v403: i64;
	let mut v404: R<2>;
	let mut v405: i64;
	let mut v406: R<1>;
	let mut v408: R<1>;
	let mut v411: R<1>;
	let mut v412: R<1>;
	let mut v416: R<1>;
	let mut v845: R<1>;
	let mut v847: R<1>;
	let mut v848: R<1>;
	let mut v849: bool;
	let mut v709: bool;
	let mut v427: i64;
	let mut v851: u64;
	let mut v855: R<1>;
	let mut v856: R<2>;
	let mut v857: R<2>;
	let mut v860: R<2>;
	let mut v863: R<2>;
	let mut v714: R<1>;
	let mut v715: R<1>;
	let mut v716: bool;
	let mut v437: R<1>;
	let mut v438: R<1>;
	let mut v439: R<1>;
	let mut v864: R<2>;
	let mut v865: R<2>;
	let mut v719: R<2>;
	let mut v721: R<1>;
	let mut v722: R<1>;
	let mut v723: u32;
	let mut v724: R<2>;
	let mut v728: R<2>;
	let mut v729: u64;
	let mut v731: R<2>;
	let mut v734: R<1>;
	let mut v737: R<2>;
	let mut v740: R<1>;
	let mut v741: R<1>;
	let mut v745: R<1>;
	let mut v746: u64;
	let mut v748: R<1>;
	let mut v750: R<2>;
	let mut v753: R<1>;
	let mut v754: R<2>;
	let mut v755: R<1>;
	let mut v477: u32;
	let mut v440: bool;
	let mut v876: R<1>;
	let mut v877: R<2>;
	let mut v878: R<1>;
	let mut v869: R<1>;
	let mut v756: bool;
	let mut v447: R<1>;
	let mut v448: R<1>;
	let mut v449: bool;
	let mut v442: R<1>;
	let mut v879: bool;
	let mut v870: R<1>;
	let mut v871: R<1>;
	let mut v872: R<1>;
	let mut v873: u32;
	let mut v874: bool;
	let mut v773: R<1>;
	let mut v774: R<1>;
	let mut v775: bool;
	let mut v487: R<2>;
	let mut v490: R<2>;
	let mut v666: u32;
	let mut v454: R<2>;
	let mut v455: R<1>;
	let mut v457: R<1>;
	let mut v458: R<1>;
	let mut v459: R<1>;
	let mut v460: R<1>;
	let mut v462: R<1>;
	let mut v443: u32;
	let mut v882: R<1>;
	let mut v883: R<1>;
	let mut v884: bool;
	let mut v896: R<2>;
	let mut v899: R<1>;
	let mut v900: u32;
	let mut v939: R<1>;
	let mut v940: u32;
	let mut v779: R<2>;
	let mut v781: R<1>;
	let mut v758: R<1>;
	let mut v759: R<1>;
	let mut v761: R<1>;
	let mut v762: R<1>;
	let mut v799: R<1>;
	let mut v800: R<1>;
	let mut v491: R<2>;
	let mut v493: R<1>;
	let mut v674: u32;
	let mut v672: u32;
	let mut v484: u32;
	let mut v466: R<1>;
	let mut v888: R<1>;
	let mut v901: R<1>;
	let mut v902: R<1>;
	let mut v904: R<1>;
	let mut v905: R<1>;
	let mut v906: R<1>;
	let mut v908: R<1>;
	let mut v910: R<1>;
	let mut v911: u32;
	let mut v941: R<1>;
	let mut v942: R<1>;
	let mut v944: R<1>;
	let mut v945: R<1>;
	let mut v946: R<1>;
	let mut v948: R<1>;
	let mut v950: R<1>;
	let mut v951: u32;
	let mut v785: R<1>;
	let mut v801: bool;
	let mut v495: u32;
	let mut v502: u32;
	let mut v497: u32;
	let mut v499: R<1>;
	let mut v500: bool;
	let mut v892: R<2>;
	let mut v915: R<2>;
	let mut v916: R<1>;
	let mut v918: R<2>;
	let mut v921: R<2>;
	let mut v922: R<1>;
	let mut v923: u32;
	let mut v925: R<2>;
	let mut v957: R<1>;
	let mut v958: bool;
	let mut v804: R<1>;
	let mut v805: R<1>;
	let mut v806: bool;
	let mut v504: R<1>;
	let mut v928: R<2>;
	let mut v929: R<2>;
	let mut v932: R<2>;
	let mut v933: R<1>;
	let mut v934: u32;
	let mut v935: u32;
	let mut v936: u32;
	let mut v962: R<2>;
	let mut v963: R<1>;
	let mut v809: u64;
	let mut v811: R<2>;
	let mut v812: R<1>;
	let mut v815: R<1>;
	let mut v816: R<1>;
	let mut v817: bool;
	let mut v541: u32;
	let mut v548: u32;
	let mut v543: u32;
	let mut v545: R<1>;
	let mut v546: bool;
	let mut v514: R<1>;
	let mut v515: R<1>;
	let mut v516: R<1>;
	let mut v820: R<1>;
	let mut v549: R<2>;
	let mut v551: R<1>;
	let mut v552: R<1>;
	let mut v553: R<1>;
	let mut v517: bool;
	let mut v1063: u64;
	let mut v1064: u32;
	let mut v1065: u64;
	let mut v971: R<1>;
	let mut v972: R<1>;
	let mut v976: R<1>;
	let mut v977: R<1>;
	let mut v985: R<1>;
	let mut v986: u32;
	let mut v590: u32;
	let mut v597: u32;
	let mut v592: u32;
	let mut v594: R<1>;
	let mut v595: bool;
	let mut v563: R<1>;
	let mut v564: R<1>;
	let mut v565: R<1>;
	let mut v524: R<1>;
	let mut v525: R<1>;
	let mut v526: bool;
	let mut v519: R<1>;
	let mut v1070: u32;
	let mut v1071: u64;
	let mut v1076: u32;
	let mut v1141: u64;
	let mut v1142: u32;
	let mut v1146: R<1>;
	let mut v1147: R<1>;
	let mut v1148: R<1>;
	let mut v1144: bool;
	let mut v987: R<1>;
	let mut v989: R<1>;
	let mut v990: R<1>;
	let mut v991: R<1>;
	let mut v993: R<1>;
	let mut v995: R<1>;
	let mut v996: u32;
	let mut v826: R<1>;
	let mut v566: bool;
	let mut v532: R<1>;
	let mut v534: R<1>;
	let mut v520: u32;
	let mut v1072: u32;
	let mut v1073: u64;
	let mut v1149: bool;
	let mut v1484: u64;
	let mut v1488: u64;
	let mut v1486: u64;
	let mut v1000: R<2>;
	let mut v1001: R<1>;
	let mut v1003: R<1>;
	let mut v1004: R<1>;
	let mut v1008: R<2>;
	let mut v1009: R<1>;
	let mut v1040: u32;
	let mut v1015: R<2>;
	let mut v1019: R<1>;
	let mut v1020: R<1>;
	let mut v1024: R<2>;
	let mut v1028: u32;
	let mut v635: u32;
	let mut v636: u32;
	let mut v608: R<1>;
	let mut v609: R<1>;
	let mut v610: R<1>;
	let mut v573: R<1>;
	let mut v574: R<1>;
	let mut v575: bool;
	let mut v568: R<1>;
	let mut v538: R<1>;
	let mut v1083: u32;
	let mut v1084: u32;
	let mut v1099: u32;
	let mut v1154: R<1>;
	let mut v1155: R<1>;
	let mut v1156: bool;
	let mut v1151: R<1>;
	let mut v981: R<2>;
	let mut v982: R<2>;
	let mut v1031: u32;
	let mut v1032: u32;
	let mut v642: u32;
	let mut v611: bool;
	let mut v581: R<1>;
	let mut v583: R<1>;
	let mut v569: u32;
	let mut v1085: u64;
	let mut v1088: u64;
	let mut v1090: i64;
	let mut v1092: i64;
	let mut v1093: i64;
	let mut v1096: u64;
	let mut v1100: u32;
	let mut v1138: u32;
	let mut v1159: u64;
	let mut v1162: R<2>;
	let mut v1164: R<2>;
	let mut v1165: R<1>;
	let mut v1166: R<1>;
	let mut v1167: R<1>;
	let mut v1169: R<2>;
	let mut v1172: R<1>;
	let mut v1173: R<1>;
	let mut v1176: R<1>;
	let mut v1492: u32;
	let mut v1035: u64;
	let mut v1036: u32;
	let mut v1038: u32;
	let mut v643: u64;
	let mut v644: u64;
	let mut v618: R<1>;
	let mut v619: R<1>;
	let mut v620: bool;
	let mut v613: R<1>;
	let mut v587: R<1>;
	let mut v1104: u32;
	let mut v1105: u64;
	let mut v1110: u32;
	let mut v1180: R<1>;
	let mut v1183: u32;
	let mut v1190: u32;
	let mut v1185: u32;
	let mut v1187: R<1>;
	let mut v1188: bool;
	let mut v1494: R<1>;
	let mut v1495: R<1>;
	let mut v1496: R<1>;
	let mut v1051: u32;
	let mut v649: u64;
	let mut v650: u64;
	let mut v653: u64;
	let mut v654: u64;
	let mut v657: u64;
	let mut v658: R<1>;
	let mut v659: u32;
	let mut v660: u64;
	let mut v661: u64;
	let mut v626: R<1>;
	let mut v628: R<1>;
	let mut v614: u32;
	let mut v1106: u32;
	let mut v1107: u64;
	let mut v1112: i64;
	let mut v1113: u64;
	let mut v1968: u64;
	let mut v1969: R<1>;
	let mut v1191: u64;
	let mut v1497: bool;
	let mut v632: R<1>;
	let mut v1120: u32;
	let mut v1121: u64;
	let mut v1126: u32;
	let mut v1975: u32;
	let mut v1230: u32;
	let mut v1231: u64;
	let mut v1236: u32;
	let mut v1203: R<1>;
	let mut v1204: R<1>;
	let mut v1502: R<1>;
	let mut v1503: R<1>;
	let mut v1504: bool;
	let mut v1499: R<1>;
	let mut v1122: u32;
	let mut v1123: u64;
	let mut v1128: u32;
	let mut v1129: u32;
	let mut v1979: u64;
	let mut v1980: u32;
	let mut v1981: u64;
	let mut v1232: u32;
	let mut v1233: u64;
	let mut v1237: u32;
	let mut v1205: bool;
	let mut v1510: R<1>;
	let mut v1512: R<1>;
	let mut v1513: R<1>;
	let mut v1516: R<1>;
	let mut v1984: u32;
	let mut v1985: u64;
	let mut v1990: u32;
	let mut v1244: u32;
	let mut v1245: u32;
	let mut v1212: R<1>;
	let mut v1213: R<1>;
	let mut v1214: bool;
	let mut v1520: R<1>;
	let mut v1523: u32;
	let mut v1530: u32;
	let mut v1525: u32;
	let mut v1527: R<1>;
	let mut v1528: bool;
	let mut v1986: u32;
	let mut v1987: u64;
	let mut v1991: u32;
	let mut v1992: bool;
	let mut v1246: R<1>;
	let mut v1247: R<1>;
	let mut v1248: R<1>;
	let mut v1249: u64;
	let mut v1252: R<2>;
	let mut v1253: R<2>;
	let mut v1254: R<2>;
	let mut v1256: R<1>;
	let mut v1257: R<1>;
	let mut v1258: R<2>;
	let mut v1259: R<2>;
	let mut v1261: R<1>;
	let mut v1262: R<2>;
	let mut v1263: R<1>;
	let mut v1264: R<1>;
	let mut v1265: bool;
	let mut v1220: R<1>;
	let mut v1221: R<1>;
	let mut v1207: R<1>;
	let mut v1208: u32;
	let mut v1531: u64;
	let mut v2000: R<1>;
	let mut v1269: R<2>;
	let mut v1270: R<2>;
	let mut v1276: R<1>;
	let mut v1277: R<2>;
	let mut v1278: R<1>;
	let mut v1273: R<1>;
	let mut v1227: R<1>;
	let mut v1570: u32;
	let mut v1571: u64;
	let mut v1576: u32;
	let mut v1543: R<1>;
	let mut v1544: R<1>;
	let mut v2001: R<1>;
	let mut v2002: bool;
	let mut v1279: bool;
	let mut v1274: R<1>;
	let mut v1572: u32;
	let mut v1573: u64;
	let mut v1545: bool;
	let mut v2009: u64;
	let mut v2012: u32;
	let mut v2013: u64;
	let mut v2014: u32;
	let mut v1286: R<1>;
	let mut v1287: R<1>;
	let mut v1288: bool;
	let mut v1281: R<1>;
	let mut v1322: R<2>;
	let mut v1325: R<1>;
	let mut v1326: u32;
	let mut v1363: R<1>;
	let mut v1364: u32;
	let mut v1583: i64;
	let mut v1585: i64;
	let mut v1586: i64;
	let mut v1589: u64;
	let mut v1593: u32;
	let mut v1552: R<1>;
	let mut v1553: R<1>;
	let mut v1554: bool;
	let mut v1292: R<1>;
	let mut v1282: R<2>;
	let mut v1283: R<2>;
	let mut v1299: R<1>;
	let mut v1300: R<2>;
	let mut v1301: R<1>;
	let mut v1327: R<1>;
	let mut v1328: R<1>;
	let mut v1330: R<1>;
	let mut v1331: R<1>;
	let mut v1332: R<1>;
	let mut v1334: R<1>;
	let mut v1336: R<1>;
	let mut v1337: u32;
	let mut v1365: R<1>;
	let mut v1366: R<1>;
	let mut v1368: R<1>;
	let mut v1369: R<1>;
	let mut v1370: R<1>;
	let mut v1372: R<1>;
	let mut v1374: R<1>;
	let mut v1375: u32;
	let mut v1602: u32;
	let mut v1603: u64;
	let mut v1595: u32;
	let mut v1596: u64;
	let mut v1597: R<2>;
	let mut v1560: R<1>;
	let mut v1561: R<1>;
	let mut v1547: R<1>;
	let mut v1548: u32;
	let mut v2022: R<1>;
	let mut v2023: R<1>;
	let mut v1296: R<2>;
	let mut v1302: bool;
	let mut v1341: R<2>;
	let mut v1342: R<1>;
	let mut v1344: R<2>;
	let mut v1347: R<2>;
	let mut v1348: R<1>;
	let mut v1349: u32;
	let mut v1381: R<1>;
	let mut v1382: bool;
	let mut v1604: u32;
	let mut v1605: u64;
	let mut v1612: u32;
	let mut v1613: u32;
	let mut v1567: R<1>;
	let mut v2024: bool;
	let mut v2020: u32;
	let mut v2047: u32;
	let mut v2048: u32;
	let mut v1308: R<1>;
	let mut v1309: R<1>;
	let mut v1310: bool;
	let mut v1304: R<1>;
	let mut v1353: R<2>;
	let mut v1356: R<2>;
	let mut v1357: R<1>;
	let mut v1358: u32;
	let mut v1359: u32;
	let mut v1360: u32;
	let mut v1386: R<2>;
	let mut v1387: R<1>;
	let mut v1614: R<1>;
	let mut v1616: R<1>;
	let mut v1617: R<1>;
	let mut v1618: u64;
	let mut v1622: R<1>;
	let mut v1623: R<1>;
	let mut v1625: R<1>;
	let mut v1626: R<1>;
	let mut v1628: R<1>;
	let mut v1629: R<2>;
	let mut v1630: u64;
	let mut v1631: R<2>;
	let mut v1633: R<1>;
	let mut v1634: u32;
	let mut v2027: R<1>;
	let mut v2028: R<1>;
	let mut v2029: bool;
	let mut v2049: R<1>;
	let mut v2050: R<1>;
	let mut v2051: R<1>;
	let mut v2052: R<1>;
	let mut v2053: bool;
	let mut v1314: R<1>;
	let mut v1305: R<1>;
	let mut v1639: R<1>;
	let mut v1661: R<1>;
	let mut v2032: u32;
	let mut v2033: R<1>;
	let mut v2035: R<2>;
	let mut v2036: u64;
	let mut v2039: R<1>;
	let mut v2055: u64;
	let mut v2059: R<1>;
	let mut v2060: R<2>;
	let mut v2061: R<2>;
	let mut v2064: R<2>;
	let mut v2067: R<2>;
	let mut v1318: R<2>;
	let mut v1395: R<1>;
	let mut v1396: R<1>;
	let mut v1400: R<1>;
	let mut v1401: R<1>;
	let mut v1408: R<1>;
	let mut v1409: u32;
	let mut v1640: R<1>;
	let mut v1641: u32;
	let mut v1642: R<1>;
	let mut v1643: R<1>;
	let mut v1645: R<1>;
	let mut v1646: R<1>;
	let mut v1647: R<1>;
	let mut v1648: R<1>;
	let mut v1649: R<1>;
	let mut v1652: R<1>;
	let mut v1653: R<1>;
	let mut v1654: R<1>;
	let mut v1657: R<1>;
	let mut v1658: u32;
	let mut v1662: R<1>;
	let mut v1663: R<1>;
	let mut v1665: R<1>;
	let mut v1666: R<1>;
	let mut v1670: R<1>;
	let mut v1673: R<1>;
	let mut v1674: bool;
	let mut v2044: R<1>;
	let mut v2068: R<2>;
	let mut v1410: R<1>;
	let mut v1412: R<1>;
	let mut v1413: R<1>;
	let mut v1414: R<1>;
	let mut v1416: R<1>;
	let mut v1418: R<1>;
	let mut v1419: u32;
	let mut v2075: R<1>;
	let mut v2076: R<2>;
	let mut v2077: R<1>;
	let mut v2072: R<1>;
	let mut v1423: R<2>;
	let mut v1424: R<1>;
	let mut v1426: R<1>;
	let mut v1427: R<1>;
	let mut v1431: R<2>;
	let mut v1432: R<1>;
	let mut v1463: u32;
	let mut v1438: R<2>;
	let mut v1442: R<1>;
	let mut v1443: R<1>;
	let mut v1447: R<2>;
	let mut v1451: u32;
	let mut v1687: bool;
	let mut v2078: bool;
	let mut v2073: R<1>;
	let mut v1405: R<2>;
	let mut v1454: u32;
	let mut v1455: u32;
	let mut v1689: u32;
	let mut v1690: R<1>;
	let mut v1691: u32;
	let mut v1703: R<1>;
	let mut v1704: u32;
	let mut v2081: R<1>;
	let mut v2082: R<1>;
	let mut v2083: bool;
	let mut v2095: R<2>;
	let mut v2098: R<1>;
	let mut v2099: u32;
	let mut v2129: R<1>;
	let mut v2130: u32;
	let mut v1458: u64;
	let mut v1459: u32;
	let mut v1461: u32;
	let mut v1695: u32;
	let mut v1696: R<1>;
	let mut v1699: R<1>;
	let mut v1700: R<1>;
	let mut v1706: R<2>;
	let mut v1707: R<1>;
	let mut v1709: R<1>;
	let mut v1710: R<1>;
	let mut v1711: R<1>;
	let mut v1714: R<2>;
	let mut v1716: R<2>;
	let mut v1718: R<2>;
	let mut v1721: R<1>;
	let mut v1723: R<1>;
	let mut v1724: R<1>;
	let mut v1725: R<1>;
	let mut v1726: R<1>;
	let mut v1727: R<1>;
	let mut v1728: R<1>;
	let mut v1729: R<2>;
	let mut v1730: bool;
	let mut v2087: R<1>;
	let mut v2100: R<1>;
	let mut v2101: R<1>;
	let mut v2103: R<1>;
	let mut v2104: R<1>;
	let mut v2105: R<1>;
	let mut v2107: R<1>;
	let mut v2109: R<1>;
	let mut v2110: u32;
	let mut v2131: R<1>;
	let mut v2132: R<1>;
	let mut v2134: R<1>;
	let mut v2135: R<1>;
	let mut v2136: R<1>;
	let mut v2138: R<1>;
	let mut v2140: R<1>;
	let mut v2141: u32;
	let mut v1474: u32;
	let mut v1736: u32;
	let mut v1743: R<2>;
	let mut v1751: R<1>;
	let mut v1752: R<2>;
	let mut v1753: R<1>;
	let mut v1746: R<1>;
	let mut v2091: R<2>;
	let mut v2114: R<2>;
	let mut v2115: R<1>;
	let mut v2117: R<2>;
	let mut v2120: R<2>;
	let mut v2121: R<1>;
	let mut v2122: u32;
	let mut v2147: R<1>;
	let mut v2148: bool;
	let mut v1737: u32;
	let mut v1754: bool;
	let mut v1747: R<1>;
	let mut v1748: R<2>;
	let mut v1749: u64;
	let mut v2152: R<2>;
	let mut v2153: R<1>;
	let mut v1759: R<2>;
	let mut v1761: R<1>;
	let mut v1762: R<1>;
	let mut v1763: bool;
	let mut v1756: R<1>;
	let mut v1802: R<1>;
	let mut v1803: u32;
	let mut v1842: R<1>;
	let mut v1843: u32;
	let mut v2250: R<1>;
	let mut v1767: R<1>;
	let mut v1757: R<2>;
	let mut v1775: R<1>;
	let mut v1776: R<2>;
	let mut v1777: R<1>;
	let mut v1804: R<1>;
	let mut v1806: R<1>;
	let mut v1807: R<1>;
	let mut v1808: R<1>;
	let mut v1810: R<1>;
	let mut v1812: R<1>;
	let mut v1813: u32;
	let mut v1844: R<1>;
	let mut v1846: R<1>;
	let mut v1847: R<1>;
	let mut v1848: R<1>;
	let mut v1850: R<1>;
	let mut v1852: R<1>;
	let mut v1853: u32;
	let mut v2251: R<1>;
	let mut v2252: bool;
	let mut v2161: R<1>;
	let mut v2162: R<1>;
	let mut v2166: R<1>;
	let mut v2167: R<1>;
	let mut v2174: R<1>;
	let mut v2175: u32;
	let mut v1772: R<2>;
	let mut v1778: bool;
	let mut v1817: R<1>;
	let mut v1819: R<2>;
	let mut v1822: R<2>;
	let mut v1823: R<1>;
	let mut v1824: u32;
	let mut v1826: R<2>;
	let mut v2254: u32;
	let mut v2255: R<1>;
	let mut v2257: R<1>;
	let mut v2176: R<1>;
	let mut v2178: R<1>;
	let mut v2179: R<1>;
	let mut v2180: R<1>;
	let mut v2182: R<1>;
	let mut v2184: R<1>;
	let mut v2185: u32;
	let mut v1783: R<2>;
	let mut v1785: R<1>;
	let mut v1786: R<1>;
	let mut v1787: bool;
	let mut v1780: R<1>;
	let mut v1829: R<2>;
	let mut v1830: R<2>;
	let mut v1833: R<2>;
	let mut v1834: R<1>;
	let mut v1835: u32;
	let mut v1836: u32;
	let mut v1837: R<2>;
	let mut v1838: R<1>;
	let mut v1839: u32;
	let mut v1861: R<2>;
	let mut v1862: R<1>;
	let mut v2260: R<1>;
	let mut v2261: u32;
	let mut v2262: u32;
	let mut v2263: u32;
	let mut v2189: R<2>;
	let mut v2190: R<1>;
	let mut v2192: R<1>;
	let mut v2193: R<1>;
	let mut v2197: R<2>;
	let mut v2198: R<1>;
	let mut v2229: u32;
	let mut v2204: R<2>;
	let mut v2208: R<1>;
	let mut v2209: R<1>;
	let mut v2213: R<2>;
	let mut v2217: u32;
	let mut v1791: R<1>;
	let mut v1781: R<1>;
	let mut v1957: R<1>;
	let mut v1958: u32;
	let mut v2171: R<2>;
	let mut v2220: u32;
	let mut v2221: u32;
	let mut v1796: R<2>;
	let mut v1963: u32;
	let mut v1870: R<1>;
	let mut v1871: R<1>;
	let mut v1875: R<1>;
	let mut v1876: R<1>;
	let mut v1884: R<1>;
	let mut v1885: u32;
	let mut v2270: u64;
	let mut v2271: u32;
	let mut v2272: u64;
	let mut v2224: u64;
	let mut v2225: u32;
	let mut v2227: u32;
	let mut v1886: R<1>;
	let mut v1888: R<1>;
	let mut v1889: R<1>;
	let mut v1890: R<1>;
	let mut v1892: R<1>;
	let mut v1894: R<1>;
	let mut v1895: u32;
	let mut v2277: u64;
	let mut v2375: u64;
	let mut v2376: u32;
	let mut v2380: R<1>;
	let mut v2381: R<1>;
	let mut v2382: R<1>;
	let mut v2378: bool;
	let mut v2240: u32;
	let mut v1899: R<2>;
	let mut v1900: R<1>;
	let mut v1902: R<1>;
	let mut v1903: R<1>;
	let mut v1907: R<2>;
	let mut v1908: R<1>;
	let mut v1939: u32;
	let mut v1914: R<2>;
	let mut v1918: R<1>;
	let mut v1919: R<1>;
	let mut v1923: R<2>;
	let mut v1927: u32;
	let mut v2278: u64;
	let mut v2281: bool;
	let mut v2383: bool;
	let mut v2748: u64;
	let mut v2752: u64;
	let mut v2750: u64;
	let mut v1880: R<2>;
	let mut v1881: R<2>;
	let mut v1930: u32;
	let mut v1931: u32;
	let mut v2287: u32;
	let mut v2388: R<1>;
	let mut v2389: R<1>;
	let mut v2390: bool;
	let mut v2385: R<1>;
	let mut v1934: u64;
	let mut v1935: u32;
	let mut v1937: u32;
	let mut v2288: u64;
	let mut v2291: u64;
	let mut v2293: i64;
	let mut v2295: i64;
	let mut v2296: i64;
	let mut v2299: u64;
	let mut v2393: u64;
	let mut v2396: R<2>;
	let mut v2398: R<2>;
	let mut v2399: R<1>;
	let mut v2400: R<1>;
	let mut v2401: R<1>;
	let mut v2403: R<2>;
	let mut v2406: R<1>;
	let mut v2407: R<1>;
	let mut v2410: R<1>;
	let mut v2756: u32;
	let mut v1949: u32;
	let mut v2305: u64;
	let mut v2333: R<1>;
	let mut v2414: R<1>;
	let mut v2417: u32;
	let mut v2424: u32;
	let mut v2419: u32;
	let mut v2421: R<1>;
	let mut v2422: bool;
	let mut v2758: R<1>;
	let mut v2759: R<1>;
	let mut v2760: R<1>;
	let mut v2306: u64;
	let mut v2310: i64;
	let mut v2311: u64;
	let mut v2334: R<1>;
	let mut v2335: bool;
	let mut v2761: bool;
	let mut v2318: u64;
	let mut v2338: u32;
	let mut v2464: R<1>;
	let mut v2435: R<1>;
	let mut v2436: R<1>;
	let mut v2766: R<1>;
	let mut v2767: R<1>;
	let mut v2768: bool;
	let mut v2763: R<1>;
	let mut v2319: u64;
	let mut v2326: u32;
	let mut v2465: R<1>;
	let mut v2466: bool;
	let mut v2437: bool;
	let mut v2774: R<1>;
	let mut v2776: R<1>;
	let mut v2777: R<1>;
	let mut v2780: R<1>;
	let mut v2341: u32;
	let mut v2342: u32;
	let mut v3272: u32;
	let mut v3275: i64;
	let mut v3278: i32;
	let mut v3282: u32;
	let mut v2468: u32;
	let mut v2470: u32;
	let mut v2444: R<1>;
	let mut v2445: R<1>;
	let mut v2446: bool;
	let mut v2784: R<1>;
	let mut v2787: u32;
	let mut v2794: u32;
	let mut v2789: u32;
	let mut v2791: R<1>;
	let mut v2792: bool;
	let mut v2343: u64;
	let mut v2346: u64;
	let mut v2348: i64;
	let mut v2350: i64;
	let mut v2351: i64;
	let mut v2355: u32;
	let mut v2357: i64;
	let mut v2359: u32;
	let mut v2473: u64;
	let mut v2452: R<1>;
	let mut v2453: R<1>;
	let mut v2439: R<1>;
	let mut v2440: u32;
	let mut v2365: u32;
	let mut v2476: u32;
	let mut v2477: u64;
	let mut v2482: u32;
	let mut v2459: R<1>;
	let mut v2834: R<1>;
	let mut v2805: R<1>;
	let mut v2806: R<1>;
	let mut v2478: u32;
	let mut v2479: u64;
	let mut v2483: u32;
	let mut v2835: R<1>;
	let mut v2836: bool;
	let mut v2807: bool;
	let mut v2490: u32;
	let mut v2491: u32;
	let mut v2838: u32;
	let mut v2840: u32;
	let mut v2814: R<1>;
	let mut v2815: R<1>;
	let mut v2816: bool;
	let mut v2492: R<1>;
	let mut v2493: R<1>;
	let mut v2494: R<1>;
	let mut v2495: u64;
	let mut v2498: R<2>;
	let mut v2499: R<2>;
	let mut v2500: R<2>;
	let mut v2502: R<1>;
	let mut v2503: R<1>;
	let mut v2504: R<2>;
	let mut v2505: R<2>;
	let mut v2507: R<1>;
	let mut v2508: R<2>;
	let mut v2509: R<1>;
	let mut v2510: R<1>;
	let mut v2511: bool;
	let mut v2847: i64;
	let mut v2849: i64;
	let mut v2850: i64;
	let mut v2854: u32;
	let mut v2843: u64;
	let mut v2822: R<1>;
	let mut v2823: R<1>;
	let mut v2809: R<1>;
	let mut v2810: u32;
	let mut v2515: R<2>;
	let mut v2516: R<2>;
	let mut v2522: R<1>;
	let mut v2523: R<2>;
	let mut v2524: R<1>;
	let mut v2519: R<1>;
	let mut v2857: u32;
	let mut v2858: u64;
	let mut v2863: u32;
	let mut v2829: R<1>;
	let mut v2525: bool;
	let mut v2520: R<1>;
	let mut v2859: u32;
	let mut v2860: u64;
	let mut v2532: R<1>;
	let mut v2533: R<1>;
	let mut v2534: bool;
	let mut v2527: R<1>;
	let mut v2568: R<2>;
	let mut v2571: R<1>;
	let mut v2572: u32;
	let mut v2603: R<1>;
	let mut v2604: u32;
	let mut v2870: i64;
	let mut v2872: i64;
	let mut v2873: i64;
	let mut v2876: u64;
	let mut v2880: u32;
	let mut v2538: R<1>;
	let mut v2528: R<2>;
	let mut v2529: R<2>;
	let mut v2545: R<1>;
	let mut v2546: R<2>;
	let mut v2547: R<1>;
	let mut v2573: R<1>;
	let mut v2574: R<1>;
	let mut v2576: R<1>;
	let mut v2577: R<1>;
	let mut v2578: R<1>;
	let mut v2580: R<1>;
	let mut v2582: R<1>;
	let mut v2583: u32;
	let mut v2605: R<1>;
	let mut v2606: R<1>;
	let mut v2608: R<1>;
	let mut v2609: R<1>;
	let mut v2610: R<1>;
	let mut v2612: R<1>;
	let mut v2614: R<1>;
	let mut v2615: u32;
	let mut v2889: u32;
	let mut v2890: u64;
	let mut v2882: u32;
	let mut v2883: u64;
	let mut v2884: R<2>;
	let mut v2542: R<2>;
	let mut v2548: bool;
	let mut v2587: R<2>;
	let mut v2588: R<1>;
	let mut v2590: R<2>;
	let mut v2593: R<2>;
	let mut v2594: R<1>;
	let mut v2595: u32;
	let mut v2621: R<1>;
	let mut v2622: bool;
	let mut v2891: u32;
	let mut v2892: u64;
	let mut v2899: u32;
	let mut v2900: u32;
	let mut v2554: R<1>;
	let mut v2555: R<1>;
	let mut v2556: bool;
	let mut v2550: R<1>;
	let mut v2599: R<2>;
	let mut v2626: R<2>;
	let mut v2627: R<1>;
	let mut v2901: R<1>;
	let mut v2903: R<1>;
	let mut v2904: R<1>;
	let mut v2905: u64;
	let mut v2909: R<1>;
	let mut v2910: R<1>;
	let mut v2911: R<1>;
	let mut v2912: R<1>;
	let mut v2913: R<1>;
	let mut v2915: R<1>;
	let mut v2916: R<2>;
	let mut v2917: u64;
	let mut v2918: R<2>;
	let mut v2920: R<1>;
	let mut v2921: u32;
	let mut v2560: R<1>;
	let mut v2551: R<1>;
	let mut v2724: R<1>;
	let mut v2926: R<1>;
	let mut v2948: R<1>;
	let mut v2564: R<2>;
	let mut v2725: R<1>;
	let mut v2726: bool;
	let mut v2635: R<1>;
	let mut v2636: R<1>;
	let mut v2640: R<1>;
	let mut v2641: R<1>;
	let mut v2648: R<1>;
	let mut v2649: u32;
	let mut v2927: R<1>;
	let mut v2928: u32;
	let mut v2929: R<1>;
	let mut v2930: R<1>;
	let mut v2932: R<1>;
	let mut v2933: R<1>;
	let mut v2934: R<1>;
	let mut v2935: R<1>;
	let mut v2936: R<1>;
	let mut v2939: R<1>;
	let mut v2940: R<1>;
	let mut v2941: R<1>;
	let mut v2944: R<1>;
	let mut v2945: u32;
	let mut v2949: R<1>;
	let mut v2950: R<1>;
	let mut v2952: R<1>;
	let mut v2953: R<1>;
	let mut v2957: R<1>;
	let mut v2960: R<1>;
	let mut v2961: bool;
	let mut v2728: u32;
	let mut v2729: R<1>;
	let mut v2730: R<1>;
	let mut v2731: R<2>;
	let mut v2733: R<1>;
	let mut v2734: R<2>;
	let mut v2736: R<1>;
	let mut v2650: R<1>;
	let mut v2652: R<1>;
	let mut v2653: R<1>;
	let mut v2654: R<1>;
	let mut v2656: R<1>;
	let mut v2658: R<1>;
	let mut v2659: u32;
	let mut v2739: R<2>;
	let mut v2740: R<1>;
	let mut v2741: u32;
	let mut v2742: u32;
	let mut v2743: u32;
	let mut v2663: R<2>;
	let mut v2664: R<1>;
	let mut v2666: R<1>;
	let mut v2667: R<1>;
	let mut v2671: R<2>;
	let mut v2672: R<1>;
	let mut v2703: u32;
	let mut v2678: R<2>;
	let mut v2682: R<1>;
	let mut v2683: R<1>;
	let mut v2687: R<2>;
	let mut v2691: u32;
	let mut v2974: bool;
	let mut v2645: R<2>;
	let mut v2694: u32;
	let mut v2695: u32;
	let mut v2976: u32;
	let mut v2977: R<1>;
	let mut v2978: u32;
	let mut v2990: R<1>;
	let mut v2991: u32;
	let mut v2698: u64;
	let mut v2699: u32;
	let mut v2701: u32;
	let mut v2982: u32;
	let mut v2983: R<1>;
	let mut v2986: R<1>;
	let mut v2987: R<1>;
	let mut v2993: R<2>;
	let mut v2994: R<1>;
	let mut v2996: R<1>;
	let mut v2997: R<1>;
	let mut v2998: R<1>;
	let mut v3001: R<2>;
	let mut v3003: R<2>;
	let mut v3005: R<2>;
	let mut v3008: R<1>;
	let mut v3010: R<1>;
	let mut v3011: R<1>;
	let mut v3012: R<1>;
	let mut v3013: R<1>;
	let mut v3014: R<1>;
	let mut v3015: R<1>;
	let mut v3016: R<2>;
	let mut v3017: bool;
	let mut v2714: u32;
	let mut v3023: u32;
	let mut v3030: R<2>;
	let mut v3038: R<1>;
	let mut v3039: R<2>;
	let mut v3040: R<1>;
	let mut v3033: R<1>;
	let mut v3024: u32;
	let mut v3041: bool;
	let mut v3034: R<1>;
	let mut v3035: R<2>;
	let mut v3036: u64;
	let mut v3046: R<2>;
	let mut v3048: R<1>;
	let mut v3049: R<1>;
	let mut v3050: bool;
	let mut v3043: R<1>;
	let mut v3089: R<1>;
	let mut v3090: u32;
	let mut v3121: R<1>;
	let mut v3122: u32;
	let mut v3054: R<1>;
	let mut v3044: R<2>;
	let mut v3062: R<1>;
	let mut v3063: R<2>;
	let mut v3064: R<1>;
	let mut v3091: R<1>;
	let mut v3093: R<1>;
	let mut v3094: R<1>;
	let mut v3095: R<1>;
	let mut v3097: R<1>;
	let mut v3099: R<1>;
	let mut v3100: u32;
	let mut v3123: R<1>;
	let mut v3125: R<1>;
	let mut v3126: R<1>;
	let mut v3127: R<1>;
	let mut v3129: R<1>;
	let mut v3131: R<1>;
	let mut v3132: u32;
	let mut v3059: R<2>;
	let mut v3065: bool;
	let mut v3104: R<1>;
	let mut v3106: R<2>;
	let mut v3109: R<2>;
	let mut v3110: R<1>;
	let mut v3111: u32;
	let mut v3113: R<2>;
	let mut v3070: R<2>;
	let mut v3072: R<1>;
	let mut v3073: R<1>;
	let mut v3074: bool;
	let mut v3067: R<1>;
	let mut v3116: R<2>;
	let mut v3117: R<2>;
	let mut v3140: R<2>;
	let mut v3141: R<1>;
	let mut v3078: R<1>;
	let mut v3068: R<1>;
	let mut v3238: R<1>;
	let mut v3083: R<2>;
	let mut v3239: R<1>;
	let mut v3240: bool;
	let mut v3149: R<1>;
	let mut v3150: R<1>;
	let mut v3154: R<1>;
	let mut v3155: R<1>;
	let mut v3163: R<1>;
	let mut v3164: u32;
	let mut v3242: u32;
	let mut v3243: R<1>;
	let mut v3244: R<1>;
	let mut v3247: R<1>;
	let mut v3249: R<1>;
	let mut v3165: R<1>;
	let mut v3167: R<1>;
	let mut v3168: R<1>;
	let mut v3169: R<1>;
	let mut v3171: R<1>;
	let mut v3173: R<1>;
	let mut v3174: u32;
	let mut v3252: R<2>;
	let mut v3253: R<1>;
	let mut v3254: u32;
	let mut v3255: u32;
	let mut v3256: R<2>;
	let mut v3257: R<1>;
	let mut v3258: u32;
	let mut v3178: R<2>;
	let mut v3179: R<1>;
	let mut v3181: R<1>;
	let mut v3182: R<1>;
	let mut v3186: R<2>;
	let mut v3187: R<1>;
	let mut v3218: u32;
	let mut v3193: R<2>;
	let mut v3197: R<1>;
	let mut v3198: R<1>;
	let mut v3202: R<2>;
	let mut v3206: u32;
	let mut v3261: R<1>;
	let mut v3262: u32;
	let mut v3159: R<2>;
	let mut v3160: R<2>;
	let mut v3209: u32;
	let mut v3210: u32;
	let mut v3267: u32;
	let mut v3213: u64;
	let mut v3214: u32;
	let mut v3216: u32;
	let mut v3228: u32;
	'b5: {
		v24 = R([vdupq_n_u32(u32::MAX); 1]);
		v25 = (*cx.argv.add(0) as *const u64).read_unaligned();
		v26 = (*cx.argv.add(1) as *const u64).read_unaligned();
		v27 = (*cx.argv.add(2) as *const u64).read_unaligned();
		v28 = (*cx.argv.add(3) as u64);
		v29 = (*cx.argv.add(4) as *const u64).read_unaligned();
		v30 = (*cx.argv.add(5) as *const u64).read_unaligned();
		v31 = (*cx.argv.add(6) as *const u64).read_unaligned();
		v32 = (*cx.argv.add(7) as *const u64).read_unaligned();
		v33 = (*cx.argv.add(8) as *const u64).read_unaligned();
		v34 = (*cx.argv.add(9) as *const u64).read_unaligned();
		v35 = (*cx.argv.add(10) as *const u64).read_unaligned();
		v36 = (*cx.argv.add(11) as *const u64).read_unaligned();
		v37 = (*cx.argv.add(12) as *const u64).read_unaligned();
		v38 = (*cx.argv.add(13) as *const u64).read_unaligned();
		v39 = (*cx.argv.add(14) as *const u64).read_unaligned();
		v40 = (*cx.argv.add(15) as *const u64).read_unaligned();
		v41 = (*cx.argv.add(16) as *const u64).read_unaligned();
		v42 = (*cx.argv.add(17) as *const u64).read_unaligned();
		v43 = (*cx.argv.add(18) as *const u64).read_unaligned();
		v44 = (*cx.argv.add(19) as *const u64).read_unaligned();
		v45 = (*cx.argv.add(20) as *const u64).read_unaligned();
		v46 = (*cx.argv.add(21) as *const u64).read_unaligned();
		v47 = (*cx.argv.add(22) as *const u64).read_unaligned();
		v48 = (*cx.argv.add(23) as *const u64).read_unaligned();
		v49 = (*cx.argv.add(24) as *const u64).read_unaligned();
		v50 = (*cx.argv.add(25) as *const u64).read_unaligned();
		v51 = (*cx.argv.add(26) as *const u64).read_unaligned();
		v52 = (*cx.argv.add(27) as *const u64).read_unaligned();
		v53 = (*cx.argv.add(28) as *const u32).read_unaligned();
		v58 = (cx.tg as u64 + 0);
		v59 = (cx.tg as u64 + 272);
		v68 = 0u32;
		v74 = 0i64;
		v78 = 0u64;
		v94 = (((v28.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
		v96 = (((v28.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
		v97 = (((v28 as u64)) as *const u32).read_unaligned();
		if ((v52 != 0)) {
			v100 = (if (0u32 as usize) < 3 { cx.l.group[(0u32 as usize)] } else { 0 }) as u32;
			v104 = (((v52.wrapping_add((((v53 as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			if ((v100 >= v104)) {
				return;
			} else {
				v109 = (if (1u32 as usize) < 3 { cx.l.group[(1u32 as usize)] } else { 0 }) as u32;
				v114 = (((v52.wrapping_add((((v53.wrapping_add(1u32) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
				if ((v109 >= v114)) {
					return;
				} else {
					v118 = (if (2u32 as usize) < 3 { cx.l.group[(2u32 as usize)] } else { 0 }) as u32;
					v123 = (((v52.wrapping_add((((v53.wrapping_add(2u32) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
					if ((v118 >= v123)) {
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
	v128 = (if (0u32 as usize) < 3 { cx.l.group[(0u32 as usize)] } else { 0 }) as u32;
	v129 = iota(cx.lid0);
	v130 = (if (0u32 as usize) < 3 { cx.l.block[(0u32 as usize)] } else { 1 }) as u32;
	v131 = (cx.fp as u64 + 16896);
	v132 = (cx.fp as u64 + 22528);
	if3f64f8c70ba2bbf(Cx { fp: cx.fp.wrapping_add(48128), ..cx }, v24, v25, v31, v32, v33, v34, v35, v36, v37, v38, v39, v40, v41, v42, v43, v44, v45, v46, v47, v48, v49, v50, v51);
	v134 = (cx.fp as u64 + 65024);
	{ let f = [(v134 as u64); 16]; core::ptr::copy(f[first(&v24)] as *const u8, (v132 as u64) as *mut u8, 176); }
	{ let f = [(v132 as u64); 16]; core::ptr::copy(f[first(&v24)] as *const u8, (v131 as u64) as *mut u8, 176); }
	v137 = i46b0026be3ff77b2(Cx { fp: cx.fp.wrapping_add(48128), ..cx }, v24, v30, v28, v128);
	if ((v137 == 4294967295u32)) {
		return;
	} else {
		'b16: {
			v141 = ibd779f6dbb644542(Cx { fp: cx.fp.wrapping_add(48128), ..cx }, v24, v30, v28, v137);
			v145 = v26.wrapping_add((((v137.wrapping_mul(v94) as u64)).wrapping_mul(4u64)));
			v148 = v27.wrapping_add(((v137.wrapping_mul(v96) as u64)));
			v154 = ((v137.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v155 = v29.wrapping_add(v154);
			v156 = v30.wrapping_add(v154);
			v157 = v128.wrapping_sub(v141);
			v158 = ceq_r(v129, splat(0u32 as u32));
			v159 = v158;
			v160 = any(&v159);
			if v160 {
				'b17: {
					v162 = v58.wrapping_add(0u64);
					v167 = (((v155.wrapping_add((((0u32.wrapping_add(v97) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
					v168 = (v157 >= v167);
					if v168 {
						v182 = splat(if v168 { u32::MAX } else { 0 });
						break 'b17;
					} else {
						'b24: {
							v179 = (((v156.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
							v180 = (v179 != 0u32);
							if v180 {
								v191 = splat(if v180 { u32::MAX } else { 0 });
								break 'b24;
							} else {
								v187 = (((v156.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
								v189 = bsl_r(v159, splat(if ((v187 != 0u32)) { u32::MAX } else { 0 }), splat(if v180 { u32::MAX } else { 0 }));
								v191 = v189;
								break 'b24;
							}
						}
						v193 = (words1(and_r(v191, splat(1)))[first(&v159)] as i32);
						v195 = bsl_r(v159, splat(if ((v193 != 0)) { u32::MAX } else { 0 }), splat(if v168 { u32::MAX } else { 0 }));
						v182 = v195;
						break 'b17;
					}
				}
				'b27: {
					v183 = (words1(v182)[first(&v159)] != 0);
					if v183 {
						v199 = 1u32;
						break 'b27;
					} else {
						v199 = 0u32;
						break 'b27;
					}
				}
				(((v162 as u64)) as *mut u32).write_unaligned(v199);
				break 'b16;
			} else {
				break 'b16;
			}
		}
		v173 = (((v58.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
		v174 = (v173 != 0u32);
		if v174 {
			return;
		} else {
			'b28: {
				v203 = fla(cx.fp as u64 + 29184, 216);
				v204 = fla(cx.fp as u64 + 36096, 216);
				if1e0436c498d59a7(Cx { fp: cx.fp.wrapping_add(48128), ..cx }, v24, v131, v145, v148, true);
				v206 = fla(cx.fp as u64 + 68096, 216);
				cpy(at((cx.fp as u64 + 36096), iota(0), 216), at((cx.fp as u64 + 68096), iota(0), 216), &v24, 216);
				cpy(at((cx.fp as u64 + 29184), iota(0), 216), at((cx.fp as u64 + 36096), iota(0), 216), &v24, 216);
				v209 = fla(cx.fp as u64 + 43008, 64);
				v210 = v145.wrapping_add(4u64);
				v211 = (((v210 as u64)) as *const u32).read_unaligned();
				v212 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(48128), ..cx }, v24, v131, v211);
				v213 = fla(cx.fp as u64 + 29396, 216);
				v214 = ld_u32(((cx.fp as u64 + 29396)) as *const u8, iota(0), 216);
				v215 = (((cx.fp as u64 + 29396).wrapping_add(first(&v24) as u64 * 216)) as *const u32).read_unaligned();
				v216 = fla(cx.fp as u64 + 45056, 64);
				v218 = splat(if ((v212 == v212)) { u32::MAX } else { 0 });
				v219 = bic_r(v24, v218);
				v220 = any(&v219);
				if v220 {
					i50b13ff54919098f(Cx { fp: cx.fp.wrapping_add(48128), ..cx }, v24, splat64(v212 as u64), splat(v215 as u32));
					v223 = fla(cx.fp as u64 + 51200, 64);
					cpy(at((cx.fp as u64 + 45056), iota(0), 64), at((cx.fp as u64 + 51200), iota(0), 64), &v24, 64);
					break 'b28;
				} else {
					ia271358698530942(Cx { fp: cx.fp.wrapping_add(48128), ..cx }, v24, v212, v215);
					v227 = fla(cx.fp as u64 + 51200, 64);
					cpy(at((cx.fp as u64 + 45056), iota(0), 64), at((cx.fp as u64 + 51200), iota(0), 64), &v24, 64);
					break 'b28;
				}
			}
			'b33: {
				cpy(at((cx.fp as u64 + 43008), iota(0), 64), at((cx.fp as u64 + 45056), iota(0), 64), &v24, 64);
				v231 = (((v210 as u64)) as *const u32).read_unaligned();
				v232 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(48128), ..cx }, v24, v131, v231);
				v234 = (((v145.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
				v235 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(48128), ..cx }, v24, v131, v234);
				v236 = fla(cx.fp as u64 + 48128, 216);
				cpy(at((cx.fp as u64 + 48128), iota(0), 216), at((cx.fp as u64 + 29184), iota(0), 216), &v24, 216);
				v241 = v235.wrapping_add(((((383u32 & ((!63u32)))) as u64)));
				v244 = v241.wrapping_add(((v157.wrapping_mul(84352u32) as u64)));
				v245 = fla(cx.fp as u64 + 48336, 216);
				v246 = ld_u32(((cx.fp as u64 + 48336)) as *const u8, iota(0), 216);
				v247 = (((cx.fp as u64 + 48336).wrapping_add(first(&v24) as u64 * 216)) as *const u32).read_unaligned();
				if ((v247 != 4294967295u32)) {
					v250 = ld_u32(((cx.fp as u64 + 48336)) as *const u8, iota(0), 216);
					v251 = (((cx.fp as u64 + 48336).wrapping_add(first(&v24) as u64 * 216)) as *const u32).read_unaligned();
					v252 = i724a0b838c21070b(Cx { fp: cx.fp.wrapping_add(67584), ..cx }, v24, v236, splat(v251 as u32));
					v253 = (l64(v252)[first(&v24)] as u64);
					v255 = (((v253.wrapping_add(336u64) as u64)) as *const u64).read_unaligned();
					v257 = ((v255 as u32)).wrapping_add(216u32);
					v258 = (!0u32);
					v260 = (((v257 & v258)) as i64);
					v263 = (((v253.wrapping_add(((v257 as u64))) as u64)) as *const i32).read_unaligned();
					v267 = (v260.wrapping_add((((v263 as i64)).wrapping_mul((1i64 as i64)))) as u32);
					v271 = (((v253.wrapping_add(((v257.wrapping_add(4u32) as u64))) as u64)) as *const u32).read_unaligned();
					v272 = 8u32.wrapping_mul(v157);
					if ((v271 > v272)) {
						v281 = v267.wrapping_add(v272);
						v284 = v253.wrapping_add(((v281.wrapping_add(4u32) as u64)));
						v285 = (((v284 as u64)) as *const u32).read_unaligned();
						if ((v285 > 0u32)) {
							v290 = (((v281 & v258)) as i64);
							v293 = (((v253.wrapping_add(((v281 as u64))) as u64)) as *const i32).read_unaligned();
							v297 = (v290.wrapping_add((((v293 as i64)).wrapping_mul((1i64 as i64)))) as u32);
							v298 = (((v284 as u64)) as *const u32).read_unaligned();
							v299 = v297.wrapping_add(v298);
							(v276, v277, v278) = (v297, v252, v299);
							break 'b33;
						} else {
							(v276, v277, v278) = (4294967295u32, v252, 0u32);
							break 'b33;
						}
					} else {
						(v276, v277, v278) = (4294967295u32, v252, 0u32);
						break 'b33;
					}
				} else {
					(v276, v277, v278) = (4294967295u32, splat64(0u64 as u64), 0u32);
					break 'b33;
				}
			}
			'b38: {
				v279 = (v276 != 4294967295u32);
				if v279 {
					v302 = (l64(v277)[first(&v24)] as u64);
					i25a376f8ef026fe4(Cx { fp: cx.fp.wrapping_add(67584), ..cx }, v24, v244, v302, v276, v278, v129, v130);
					break 'b38;
				} else {
					break 'b38;
				}
			}
			'b43: {
				v308 = (((v232.wrapping_add(336u64) as u64)) as *const u64).read_unaligned();
				v309 = (v308 as u32);
				v311 = (((v232.wrapping_add(352u64) as u64)) as *const u64).read_unaligned();
				v312 = (v311 as u32);
				if v160 {
					ibebb5cfbfea26198(Cx { fp: cx.fp.wrapping_add(67584), ..cx }, v159, v244);
					if v279 {
						'b48: {
							v325 = (l64(v277)[first(&v159)] as u64);
							v326 = id434e2b30fdda12d(Cx { fp: cx.fp.wrapping_add(69632), ..cx }, v159, v244, v325, v276, v278, true);
							v327 = (words1(v326)[first(&v159)] != 0);
							v328 = (!v327);
							if v328 {
								ibebb5cfbfea26198(Cx { fp: cx.fp.wrapping_add(69632), ..cx }, v159, v244);
								break 'b48;
							} else {
								break 'b48;
							}
						}
						if v328 {
							ibebb5cfbfea26198(Cx { fp: cx.fp.wrapping_add(67584), ..cx }, v159, v244);
							break 'b43;
						} else {
							break 'b43;
						}
					} else {
						break 'b43;
					}
				} else {
					break 'b43;
				}
			}
			'b49: {
				v318 = fla(cx.fp as u64 + 58624, 248);
				v319 = (l64(v236)[first(&v24)] as u64);
				v321 = eq64(v236, splat64(v319 as u64));
				v322 = bic_r(v24, v321);
				v323 = any(&v322);
				if v323 {
					icc878032b313769c(Cx { fp: cx.fp.wrapping_add(67584), ..cx }, v24, v236, splat64(v232 as u64));
					v339 = fla(cx.fp as u64 + 84992, 248);
					cpy(at((cx.fp as u64 + 58624), iota(0), 248), at((cx.fp as u64 + 84992), iota(0), 248), &v24, 248);
					break 'b49;
				} else {
					ib1aa2fb3e3fd58f0(Cx { fp: cx.fp.wrapping_add(67584), ..cx }, v24, v319, v232);
					v343 = fla(cx.fp as u64 + 84992, 248);
					cpy(at((cx.fp as u64 + 58624), iota(0), 248), at((cx.fp as u64 + 84992), iota(0), 248), &v24, 248);
					break 'b49;
				}
			}
			'b55: {
				v346 = fla(cx.fp as u64 + 67840, 248);
				cpy(at((cx.fp as u64 + 67840), iota(0), 248), at((cx.fp as u64 + 58624), iota(0), 248), &v24, 248);
				v348 = ie726af1051036fdd(Cx { fp: cx.fp.wrapping_add(80384), ..cx }, v24, v346);
				v349 = (words1(v348)[first(&v24)] as u32);
				if ((0u32 < v349)) {
					v352 = 0u32;
					'l54: loop {
						'b60: {
							v353 = add_r(splat(v352 as u32), v129);
							v355 = (((v244.wrapping_add(8u64) as u64)) as *const u64).read_unaligned();
							v356 = (v355 as u32);
							v358 = clt_r(v353, v348);
							v359 = bic_r(v24, v358);
							v360 = any(&v358);
							if v360 {
								v377 = i26d405862e6e46e5(Cx { fp: cx.fp.wrapping_add(80384), ..cx }, v358, v346, v353, splat(v157 as u32));
								v380 = v377;
								break 'b60;
							} else {
								v380 = splat64(v74 as u64);
								break 'b60;
							}
						}
						'b72: {
							v381 = bsl_w(v359, splat64((0i64 as i64) as u64), v380);
							v382 = (v356 == 3u32);
							if v382 {
								v387 = splat(if v382 { u32::MAX } else { 0 });
								break 'b72;
							} else {
								v385 = (v356 == 1u32);
								if v385 {
									v396 = cge_r(v353, v348);
									v397 = v396;
									v398 = bic_r(v24, v397);
									v399 = any(&v398);
									if v399 {
										v402 = v244.wrapping_add(24u64);
										v403 = (((v402 as u64)) as *const i64).read_unaligned();
										v404 = sub64(v381, splat64(v403 as u64));
										v405 = (((v402 as u64)) as *const i64).read_unaligned();
										v406 = ge64s(v381, splat64(v405 as u64));
										v408 = and_r(v406, ge64s(v404, splat64((0i64 as i64) as u64)));
										v411 = and_r(v408, lt64s(v404, splat64((4096i64 as i64) as u64)));
										v412 = bic_r(v398, v411);
										v416 = bsl_r(v398, cne_r(bsl_r(v412, splat(4294967295u32 as u32), (lo::<1, 2>(v404))), splat(4294967295u32 as u32)), v396);
										v387 = v416;
										break 'b72;
									} else {
										v387 = v396;
										break 'b72;
									}
								} else {
									v387 = splat(if v385 { u32::MAX } else { 0 });
									break 'b72;
								}
							}
						}
						'b87: {
							v388 = v387;
							v389 = bic_r(v24, v388);
							v390 = bsl_r(v389, splat(0u32 as u32), splat(1u32 as u32));
							v391 = and_r(v129, splat(15));
							v392 = R(core::array::from_fn(|r| vshlq_u32(v129.0[r], vdupq_n_s32(-4))));
							v393 = v130.checked_div(16u32).unwrap_or(0);
							v394 = (v393 <= 1u32);
							if v394 {
								v419 = { let v = words1(v390); let b = bits(&v24); let mut r: Option<u32> = None; for j in 0..16 { if b >> j & 1 != 0 { let x = (v[j] as u32); r = Some(match r { Some(a) => a.min(x), None => x }); } } r.unwrap_or(0u32) };
								v426 = v419;
								break 'b87;
							} else {
								'b96: {
									v421 = { let v = words1(v390); let b = bits(&v24); let mut r: Option<u32> = None; for j in 0..16 { if b >> j & 1 != 0 { let x = (v[j] as u32); r = Some(match r { Some(a) => a.min(x), None => x }); } } r.unwrap_or(0u32) };
									v423 = ceq_r(v391, splat(0u32 as u32));
									v424 = any(&v423);
									if v424 {
										{ let i = words1(v392); stj_u32(v423, splat(v421 as u32), |j| ((0u64.wrapping_add((v58 as u64))).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
										break 'b96;
									} else {
										break 'b96;
									}
								}
								(v437, v438, v439) = (v24, v391, splat(4294967295u32 as u32));
								'l102: loop {
									'b123: {
										v440 = any(&v437);
										if v440 {
											v447 = clt_r(v438, splat(v393 as u32));
											v448 = and_r(v437, v447);
											v449 = any(&v448);
											if v449 {
												v454 = add64(splat64(v58 as u64), mul64(cat_w(v438, R([vdupq_n_u32(0); 1])), splat64(4u64 as u64)));
												v455 = ld_u32((0u64.wrapping_add((v58 as u64))) as *const u8, ix_on(v448, v438), 4);
												v457 = clt_r(v455, v439);
												v458 = and_r(v448, v457);
												v459 = bic_r(v448, v457);
												v460 = ld_u32(base_on(&v458, 0u64.wrapping_add((v58 as u64))), ix_on(v458, v438), 4);
												v462 = bsl_r(v448, bsl_r(v459, v439, v460), v439);
												if v449 {
													v466 = bsl_r(v448, add_r(v438, splat(16u32 as u32)), v438);
													(v437, v438, v439) = (v448, v466, v462);
													continue 'l102;
												} else {
													v442 = v462;
													break 'b123;
												}
											} else {
												v442 = v439;
												break 'b123;
											}
										} else {
											v442 = v439;
											break 'b123;
										}
									}
									v443 = { let v = words1(v442); let b = bits(&v24); let mut r: Option<u32> = None; for j in 0..16 { if b >> j & 1 != 0 { let x = (v[j] as u32); r = Some(match r { Some(a) => a.min(x), None => x }); } } r.unwrap_or(0u32) };
									v426 = v443;
									break 'b87;
								}
							}
						}
						'b101: {
							v427 = (v58 as i64);
							if v160 {
								((((((v427 as u64)).wrapping_add(0u64)) as u64)) as *mut u32).write_unaligned(v426);
								break 'b101;
							} else {
								break 'b101;
							}
						}
						'b136: {
							v477 = ((((((v427 as u64)).wrapping_add(0u64)) as u64)) as *const u32).read_unaligned();
							if ((v477 != 0u32)) {
								'b133: {
									if v360 {
										v487 = i023156818c29dc49(Cx { fp: cx.fp.wrapping_add(80384), ..cx }, v358, v244, v381);
										v490 = v487;
										break 'b133;
									} else {
										v490 = splat64(v78 as u64);
										break 'b133;
									}
								}
								'b160: {
									v491 = bsl_w(v359, splat64(0u64 as u64), v490);
									v493 = lo::<1, 2>(and_r(v491, splat64(65535u64 as u64)));
									if v394 {
										v495 = { let v = words1(v493); let b = bits(&v24); let mut r: Option<u32> = None; for j in 0..16 { if b >> j & 1 != 0 { let x = (v[j] as u32); r = Some(match r { Some(a) => a.wrapping_add(x), None => x }); } } r.unwrap_or(0u32) };
										v502 = v495;
										break 'b160;
									} else {
										'b170: {
											v497 = { let v = words1(v493); let b = bits(&v24); let mut r: Option<u32> = None; for j in 0..16 { if b >> j & 1 != 0 { let x = (v[j] as u32); r = Some(match r { Some(a) => a.wrapping_add(x), None => x }); } } r.unwrap_or(0u32) };
											v499 = ceq_r(v391, splat(0u32 as u32));
											v500 = any(&v499);
											if v500 {
												{ let i = words1(v392); stj_u32(v499, splat(v497 as u32), |j| ((0u64.wrapping_add((v58 as u64))).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
												break 'b170;
											} else {
												break 'b170;
											}
										}
										(v514, v515, v516) = (v24, v391, splat(0u32 as u32));
										'l179: loop {
											'b205: {
												v517 = any(&v514);
												if v517 {
													v524 = clt_r(v515, splat(v393 as u32));
													v525 = and_r(v514, v524);
													v526 = any(&v525);
													if v526 {
														v532 = ld_u32((0u64.wrapping_add((v58 as u64))) as *const u8, ix_on(v525, v515), 4);
														v534 = bsl_r(v525, add_r(v516, v532), v516);
														if v526 {
															v538 = bsl_r(v525, add_r(v515, splat(16u32 as u32)), v515);
															(v514, v515, v516) = (v525, v538, v534);
															continue 'l179;
														} else {
															v519 = v534;
															break 'b205;
														}
													} else {
														v519 = v516;
														break 'b205;
													}
												} else {
													v519 = v516;
													break 'b205;
												}
											}
											v520 = { let v = words1(v519); let b = bits(&v24); let mut r: Option<u32> = None; for j in 0..16 { if b >> j & 1 != 0 { let x = (v[j] as u32); r = Some(match r { Some(a) => a.wrapping_add(x), None => x }); } } r.unwrap_or(0u32) };
											v502 = v520;
											break 'b160;
										}
									}
								}
								'b176: {
									v504 = lo::<1, 2>(shr64(v491, (16u64 as u32) % 64));
									if v394 {
										v541 = { let v = words1(v504); let b = bits(&v24); let mut r: Option<u32> = None; for j in 0..16 { if b >> j & 1 != 0 { let x = (v[j] as u32); r = Some(match r { Some(a) => a.wrapping_add(x), None => x }); } } r.unwrap_or(0u32) };
										v548 = v541;
										break 'b176;
									} else {
										'b187: {
											v543 = { let v = words1(v504); let b = bits(&v24); let mut r: Option<u32> = None; for j in 0..16 { if b >> j & 1 != 0 { let x = (v[j] as u32); r = Some(match r { Some(a) => a.wrapping_add(x), None => x }); } } r.unwrap_or(0u32) };
											v545 = ceq_r(v391, splat(0u32 as u32));
											v546 = any(&v545);
											if v546 {
												{ let i = words1(v392); stj_u32(v545, splat(v543 as u32), |j| ((0u64.wrapping_add((v58 as u64))).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
												break 'b187;
											} else {
												break 'b187;
											}
										}
										(v563, v564, v565) = (v24, v391, splat(0u32 as u32));
										'l202: loop {
											'b239: {
												v566 = any(&v563);
												if v566 {
													v573 = clt_r(v564, splat(v393 as u32));
													v574 = and_r(v563, v573);
													v575 = any(&v574);
													if v575 {
														v581 = ld_u32((0u64.wrapping_add((v58 as u64))) as *const u8, ix_on(v574, v564), 4);
														v583 = bsl_r(v574, add_r(v565, v581), v565);
														if v575 {
															v587 = bsl_r(v574, add_r(v564, splat(16u32 as u32)), v564);
															(v563, v564, v565) = (v574, v587, v583);
															continue 'l202;
														} else {
															v568 = v583;
															break 'b239;
														}
													} else {
														v568 = v565;
														break 'b239;
													}
												} else {
													v568 = v565;
													break 'b239;
												}
											}
											v569 = { let v = words1(v568); let b = bits(&v24); let mut r: Option<u32> = None; for j in 0..16 { if b >> j & 1 != 0 { let x = (v[j] as u32); r = Some(match r { Some(a) => a.wrapping_add(x), None => x }); } } r.unwrap_or(0u32) };
											v548 = v569;
											break 'b176;
										}
									}
								}
								'b199: {
									v549 = fla(cx.fp as u64 + 79360, 4);
									v551 = eq64(v491, splat64(1u64 as u64));
									v552 = bic_r(v24, v551);
									v553 = bsl_r(v552, splat(0u32 as u32), splat(1u32 as u32));
									if v394 {
										v590 = { let v = words1(v553); let b = bits(&v24); let mut r: Option<u32> = None; for j in 0..16 { if b >> j & 1 != 0 { let x = (v[j] as u32); r = Some(match r { Some(a) => a.wrapping_add(x), None => x }); } } r.unwrap_or(0u32) };
										v597 = v590;
										break 'b199;
									} else {
										'b218: {
											v592 = { let v = words1(v553); let b = bits(&v24); let mut r: Option<u32> = None; for j in 0..16 { if b >> j & 1 != 0 { let x = (v[j] as u32); r = Some(match r { Some(a) => a.wrapping_add(x), None => x }); } } r.unwrap_or(0u32) };
											v594 = ceq_r(v391, splat(0u32 as u32));
											v595 = any(&v594);
											if v595 {
												{ let i = words1(v392); stj_u32(v594, splat(v592 as u32), |j| ((0u64.wrapping_add((v58 as u64))).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
												break 'b218;
											} else {
												break 'b218;
											}
										}
										(v608, v609, v610) = (v24, v391, splat(0u32 as u32));
										'l236: loop {
											'b267: {
												v611 = any(&v608);
												if v611 {
													v618 = clt_r(v609, splat(v393 as u32));
													v619 = and_r(v608, v618);
													v620 = any(&v619);
													if v620 {
														v626 = ld_u32((0u64.wrapping_add((v58 as u64))) as *const u8, ix_on(v619, v609), 4);
														v628 = bsl_r(v619, add_r(v610, v626), v610);
														if v620 {
															v632 = bsl_r(v619, add_r(v609, splat(16u32 as u32)), v609);
															(v608, v609, v610) = (v619, v632, v628);
															continue 'l236;
														} else {
															v613 = v628;
															break 'b267;
														}
													} else {
														v613 = v610;
														break 'b267;
													}
												} else {
													v613 = v610;
													break 'b267;
												}
											}
											v614 = { let v = words1(v613); let b = bits(&v24); let mut r: Option<u32> = None; for j in 0..16 { if b >> j & 1 != 0 { let x = (v[j] as u32); r = Some(match r { Some(a) => a.wrapping_add(x), None => x }); } } r.unwrap_or(0u32) };
											v597 = v614;
											break 'b199;
										}
									}
								}
								{ let v: R<1> = splat(v597 as u32); for r in 0..1 { vst1q_u32((((cx.fp as u64 + 79360)) as *mut u32).add(16 * r), v.0[r]); } }
								if v160 {
									'b248: {
										v635 = (words1(v348)[first(&v159)] as u32);
										v636 = v635.wrapping_sub(v352);
										if ((v636 < v130)) {
											v642 = v636;
											break 'b248;
										} else {
											v642 = v130;
											break 'b248;
										}
									}
									v643 = (v642 as u64);
									v644 = (((v244 as u64)) as *const u64).read_unaligned();
									(((v244 as u64)) as *mut u64).write_unaligned(v644.wrapping_add(v643));
									if ((v356 == 1u32)) {
										v649 = v244.wrapping_add(40u64);
										v650 = (v502 as u64);
										v653 = v650.wrapping_add((((v548 as u64)).wrapping_shl(16u64 as u32)));
										v654 = (((v649 as u64)) as *const u64).read_unaligned();
										(((v649 as u64)) as *mut u64).write_unaligned(v654.wrapping_add(v653));
										v657 = v244.wrapping_add(32u64);
										v658 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 79360)) as *const u32).add(16 * r))));
										v659 = (((cx.fp as u64 + 79360).wrapping_add(first(&v159) as u64 * 4)) as *const u32).read_unaligned();
										v660 = (v659 as u64);
										v661 = (((v657 as u64)) as *const u64).read_unaligned();
										(((v657 as u64)) as *mut u64).write_unaligned(v661.wrapping_add(v660));
										break 'b136;
									} else {
										break 'b136;
									}
								} else {
									break 'b136;
								}
							} else {
								if v160 {
									'b149: {
										v666 = (words1(v348)[first(&v159)] as u32);
										if ((v666.wrapping_sub(v352) < v130)) {
											v674 = v666;
											break 'b149;
										} else {
											v672 = v352.wrapping_add(v130);
											v674 = v672;
											break 'b149;
										}
									}
									ibd892bc6b347c2d8(Cx { fp: cx.fp.wrapping_add(80384), ..cx }, v159, v244, v346, v157, v352, v674);
									break 'b136;
								} else {
									break 'b136;
								}
							}
						}
						v484 = v352.wrapping_add(v130);
						if ((v484 < v349)) {
							v352 = v484;
							continue 'l54;
						} else {
							break 'b55;
						}
					}
				} else {
					break 'b55;
				}
			}
			'b61: {
				v362 = ld_u32(((cx.fp as u64 + 48336)) as *const u8, iota(0), 216);
				v363 = (((cx.fp as u64 + 48336).wrapping_add(first(&v24) as u64 * 216)) as *const u32).read_unaligned();
				v364 = fla(cx.fp as u64 + 67840, 176);
				cpy(at((cx.fp as u64 + 67840), iota(0), 176), at((cx.fp as u64 + 48128), iota(0), 216), &v24, 176);
				v366 = fla(cx.fp as u64 + 74240, 4);
				{ let v: R<1> = splat(v157 as u32); for r in 0..1 { vst1q_u32((((cx.fp as u64 + 74240)) as *mut u32).add(16 * r), v.0[r]); } }
				v368 = v312.wrapping_add(40u32);
				v372 = (((v232.wrapping_add(((v368.wrapping_add(0u32) as u64))) as u64)) as *const u32).read_unaligned();
				if ((v372 == 0u32)) {
					break 'b61;
				} else {
					v681 = (((v244.wrapping_add(8u64) as u64)) as *const u64).read_unaligned();
					if ((v681 != 3u64)) {
						'b77: {
							if v160 {
								v695 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 74240)) as *const u32).add(16 * r))));
								v696 = (((cx.fp as u64 + 74240).wrapping_add(first(&v159) as u64 * 4)) as *const u32).read_unaligned();
								i0e15ea31eec3dfdb(Cx { fp: cx.fp.wrapping_add(77312), ..cx }, v159, v244, v364, v363, v232, v312, v696, 0u32, v372);
								break 'b77;
							} else {
								break 'b77;
							}
						}
						break 'b61;
					} else {
						'b78: {
							v691 = (((v244 as u64)) as *const u64).read_unaligned();
							if ((v691 < ((v372 as u64)))) {
								v702 = (v691 as u32);
								v705 = v702;
								break 'b78;
							} else {
								v705 = v372;
								break 'b78;
							}
						}
						(v707, v708) = (v24, v129);
						'l86: loop {
							'b100: {
								v709 = any(&v707);
								if v709 {
									v714 = clt_r(v708, splat(v705 as u32));
									v715 = and_r(v707, v714);
									v716 = any(&v715);
									if v716 {
										v719 = i7222eb0c88f4e0a3(Cx { fp: cx.fp.wrapping_add(78848), ..cx }, v715, v232, v368, v708, 1u32);
										v721 = lo::<1, 2>(v719);
										v722 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 74240)) as *const u32).add(16 * r))));
										v723 = (((cx.fp as u64 + 74240).wrapping_add(first(&v715) as u64 * 4)) as *const u32).read_unaligned();
										v724 = i6481f0ce2e8791e9(Cx { fp: cx.fp.wrapping_add(77312), ..cx }, v715, v364, splat(v363 as u32), v721, splat(v723 as u32));
										v728 = i5a040fc981a5d854(Cx { fp: cx.fp.wrapping_add(78336), ..cx }, v715, 0u64, 0u32, v724);
										v729 = v244.wrapping_add(336u64);
										v731 = v728;
										v734 = lo::<1, 2>(and_r(shr64(v731, (8u64 as u32) % 64), splat64(255u64 as u64)));
										v737 = add64(splat64(v729 as u64), mul64(cat_w(v734, R([vdupq_n_u32(0); 1])), splat64(4u64 as u64)));
										v740 = eq64(and_r(v731, splat64(1u64 as u64)), splat64(0u64 as u64));
										v741 = bic_r(v715, v740);
										{ let a = at(0u64.wrapping_add((v729 as u64)), v734, 4); let xs = words1(sub_r(R([vdupq_n_u32(0); 1]), bsl_r(v741, splat((-1i64 as i32) as u32), splat((1i64 as i32) as u32)))); let ys = [0; 16]; let b = bits(&v715); let mut o = [0; 16]; for j in 0..16 { if b >> j & 1 != 0 { o[j] = AtomicU32::from_ptr(a[j] as *mut u32).fetch_add((xs[j] as u32), Relaxed) as _; } } regs1(o) };
										v746 = v244.wrapping_add(51536u64);
										v748 = lo::<1, 2>(shr64(v731, (56u64 as u32) % 64));
										v750 = orr_r(shl64(v731, (8u64 as u32) % 64), splat64(128u64 as u64));
										(v753, v754, v755) = (v715, v750, splat(0u32 as u32));
										'l105: loop {
											'b130: {
												v756 = any(&v753);
												if v756 {
													v773 = eq64(and_r(v754, splat64(9223372036854775808u64 as u64)), splat64(0u64 as u64));
													v774 = and_r(v753, v773);
													v775 = any(&v774);
													if v775 {
														v779 = bsl_w(v774, shl64(v754, (1u64 as u32) % 64), v754);
														v781 = bsl_r(v774, add_r(v755, splat(1u32 as u32)), v755);
														(v753, v754, v755) = (v774, v779, v781);
														continue 'l105;
													} else {
														break 'b130;
													}
												} else {
													break 'b130;
												}
											}
											v758 = add_r(v755, splat(1u32 as u32));
											v759 = mul_r(v748, splat(32u32 as u32));
											v761 = clt_r(v758, splat(32u32 as u32));
											v762 = bic_r(v715, v761);
											i9f0f934d423591fd(Cx { fp: cx.fp.wrapping_add(77312), ..cx }, v715, add64(splat64(v746 as u64), mul64(cat_w(sub_r(add_r(v759, bsl_r(v762, splat(32u32 as u32), v758)), splat(1u32 as u32)), R([vdupq_n_u32(0); 1])), splat64(4u64 as u64))));
											if v716 {
												v785 = bsl_r(v715, add_r(v708, splat(v130 as u32)), v708);
												(v707, v708) = (v715, v785);
												continue 'l86;
											} else {
												break 'b100;
											}
										}
									} else {
										break 'b100;
									}
								} else {
									break 'b100;
								}
							}
							'b116: {
								if v160 {
									(((v244 as u64)) as *mut u64).write_unaligned(v691.wrapping_sub(((v705 as u64))));
									break 'b116;
								} else {
									break 'b116;
								}
							}
							'b146: {
								if ((v705 != 0u32)) {
									(v799, v800) = (v24, v129);
									'l145: loop {
										v801 = any(&v799);
										if v801 {
											v804 = clt_r(v800, splat(256u32 as u32));
											v805 = and_r(v799, v804);
											v806 = any(&v805);
											if v806 {
												'b184: {
													v809 = v244.wrapping_add(80u64);
													v811 = add64(splat64(v809 as u64), cat_w(v800, R([vdupq_n_u32(0); 1])));
													v812 = ld_u8((0u64.wrapping_add((v809 as u64))) as *const u8, ix_on(v805, v800), 1);
													v815 = cle_r(v812, splat(32u32 as u32));
													v816 = and_r(v805, v815);
													v817 = any(&v816);
													if v817 {
														v820 = icef323da7af5f139(Cx { fp: cx.fp.wrapping_add(77312), ..cx }, v816, v244, v800);
														{ let i = words1(v800); stj_u8(v816, v820, |j| ((0u64.wrapping_add((v809 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
														break 'b184;
													} else {
														break 'b184;
													}
												}
												if v806 {
													v826 = bsl_r(v805, add_r(v800, splat(v130 as u32)), v800);
													(v799, v800) = (v805, v826);
													continue 'l145;
												} else {
													break 'b146;
												}
											} else {
												break 'b146;
											}
										} else {
											break 'b146;
										}
									}
								} else {
									break 'b146;
								}
							}
							break 'b61;
						}
					}
				}
			}
			'b76: {
				v684 = v244.wrapping_add(8u64);
				v685 = (((v684 as u64)) as *const u64).read_unaligned();
				v686 = (v685 as u32);
				v687 = (((v244 as u64)) as *const u64).read_unaligned();
				if ((v687 >= 128u64)) {
					(v829, v830) = (1u32, v687);
					'l75: loop {
						v831 = v829.wrapping_add(1u32);
						v832 = v830.wrapping_shr(7u64 as u32);
						if ((v832 >= 128u64)) {
							(v829, v830) = (v831, v832);
							continue 'l75;
						} else {
							v835 = v831;
							break 'b76;
						}
					}
				} else {
					v835 = 1u32;
					break 'b76;
				}
			}
			v837 = 2u32.wrapping_add(v835).wrapping_add(256u32);
			(v843, v844) = (0u32, v837);
			'l85: loop {
				'b97: {
					v845 = add_r(splat(v843 as u32), v129);
					v847 = clt_r(v845, splat(256u32 as u32));
					v848 = bic_r(v24, v847);
					v849 = any(&v847);
					if v849 {
						v851 = v244.wrapping_add(336u64);
						v855 = ld_u32((0u64.wrapping_add((v851 as u64))) as *const u8, ix_on(v847, v845), 4);
						v856 = sx64(v855);
						v857 = shl64(v856, ((1i64 as i64) as u32) % 64);
						v860 = eor_r(v857, sar64(v856, ((63i64 as i64) as u32) % 64));
						v863 = v860;
						break 'b97;
					} else {
						v863 = splat64(v78 as u64);
						break 'b97;
					}
				}
				'b113: {
					v864 = bsl_w(v848, splat64(0u64 as u64), v863);
					v865 = fla(cx.fp as u64 + 70400, 8);
					if v849 {
						(v876, v877, v878) = (v847, v864, splat(1u32 as u32));
						'l112: loop {
							v879 = any(&v876);
							if v879 {
								v882 = ge64(v877, splat64(128u64 as u64));
								v883 = and_r(v876, v882);
								v884 = any(&v883);
								if v884 {
									v888 = bsl_r(v883, add_r(v878, splat(1u32 as u32)), v878);
									if v884 {
										v892 = bsl_w(v883, shr64(v877, (7u64 as u32) % 64), v877);
										(v876, v877, v878) = (v883, v892, v888);
										continue 'l112;
									} else {
										v869 = v888;
										break 'b113;
									}
								} else {
									v869 = v878;
									break 'b113;
								}
							} else {
								v869 = v878;
								break 'b113;
							}
						}
					} else {
						v869 = splat(v68 as u32);
						break 'b113;
					}
				}
				'b163: {
					v870 = bsl_r(v848, splat(0u32 as u32), v869);
					v871 = and_r(v129, splat(15));
					v872 = R(core::array::from_fn(|r| vshlq_u32(v129.0[r], vdupq_n_s32(-4))));
					v873 = v130.checked_div(16u32).unwrap_or(0);
					v874 = (v873 <= 1u32);
					if v874 {
						{ let v: R<1> = splat(0u32 as u32); for r in 0..1 { vst1q_u32((((cx.fp as u64 + 74240)) as *mut u32).add(16 * r), v.0[r]); } }
						v896 = v366;
						(v899, v900) = (v870, 1u32);
						'l141: loop {
							v901 = { let v = words1(v899); let l = words1(splat(v900 as u32)); let b = bits(&v24); let f = |j: usize| { let s = ((j as u32).wrapping_sub(l[j]) as usize) % 32; if l[j] <= j as u32 && s < 16 && b >> s & 1 != 0 { v[s] } else { v[j] } }; regs1(core::array::from_fn(f)) };
							v902 = iota(cx.lid0 % 32);
							v904 = cge_r(v902, splat(v900 as u32));
							v905 = bic_r(v24, v904);
							v906 = bsl_r(v905, v899, v901);
							v908 = cge_r(v871, splat(v900 as u32));
							v910 = bsl_r(v908, add_r(v899, v906), v899);
							v911 = v900.wrapping_shl(1u32 as u32);
							if ((v911 < 16u32)) {
								(v899, v900) = (v910, v911);
								continue 'l141;
							} else {
								v915 = v896;
								v916 = { let v = words1(v910); let l = words1(splat(15u32 as u32)); let b = bits(&v24); let f = |j: usize| { let s = (l[j] as usize) % 32; if true && s < 16 && b >> s & 1 != 0 { v[s] } else { 0 } }; regs1(core::array::from_fn(f)) };
								{ let v: R<1> = v916; for r in 0..1 { vst1q_u32((((cx.fp as u64 + 74240)) as *mut u32).add(16 * r), v.0[r]); } }
								v918 = fla(cx.fp as u64 + 73984, 8);
								{ let i = words1(iota(0)); stjf_u32(sub_r(v910, v870), |j| (((cx.fp as u64 + 73984)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
								v921 = fla(cx.fp as u64 + 73988, 8);
								v922 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 74240)) as *const u32).add(16 * r))));
								v923 = (((cx.fp as u64 + 74240).wrapping_add(first(&v24) as u64 * 4)) as *const u32).read_unaligned();
								{ let i = words1(iota(0)); stjf_u32(splat(v923 as u32), |j| (((cx.fp as u64 + 73988)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
								v925 = fla(cx.fp as u64 + 75264, 8);
								cpy(at((cx.fp as u64 + 75264), iota(0), 8), at((cx.fp as u64 + 73984), iota(0), 8), &v24, 8);
								break 'b163;
							}
						}
					} else {
						(v939, v940) = (v870, 1u32);
						'l142: loop {
							v941 = { let v = words1(v939); let l = words1(splat(v940 as u32)); let b = bits(&v24); let f = |j: usize| { let s = ((j as u32).wrapping_sub(l[j]) as usize) % 32; if l[j] <= j as u32 && s < 16 && b >> s & 1 != 0 { v[s] } else { v[j] } }; regs1(core::array::from_fn(f)) };
							v942 = iota(cx.lid0 % 32);
							v944 = cge_r(v942, splat(v940 as u32));
							v945 = bic_r(v24, v944);
							v946 = bsl_r(v945, v939, v941);
							v948 = cge_r(v871, splat(v940 as u32));
							v950 = bsl_r(v948, add_r(v939, v946), v939);
							v951 = v940.wrapping_shl(1u32 as u32);
							if ((v951 < 16u32)) {
								(v939, v940) = (v950, v951);
								continue 'l142;
							} else {
								'b173: {
									{ let v: R<1> = v950; for r in 0..1 { vst1q_u32((((cx.fp as u64 + 74240)) as *mut u32).add(16 * r), v.0[r]); } }
									v957 = ceq_r(v871, splat(15u32 as u32));
									v958 = any(&v957);
									if v958 {
										v962 = add64(splat64(v58 as u64), mul64(cat_w(v872, R([vdupq_n_u32(0); 1])), splat64(4u64 as u64)));
										v963 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 74240)) as *const u32).add(16 * r))));
										{ let i = words1(v872); stj_u32(v957, v963, |j| ((0u64.wrapping_add((v58 as u64))).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
										break 'b173;
									} else {
										break 'b173;
									}
								}
								'b230: {
									if ((v873 <= 16u32)) {
										v971 = clt_r(v871, splat(v873 as u32));
										v972 = bic_r(v24, v971);
										v976 = ld_u32(base_on(&v971, 0u64.wrapping_add((v58 as u64))), ix_on(v971, v871), 4);
										v977 = bsl_r(v972, splat(0u32 as u32), v976);
										(v985, v986) = (v977, 1u32);
										'l194: loop {
											v987 = { let v = words1(v985); let l = words1(splat(v986 as u32)); let b = bits(&v24); let f = |j: usize| { let s = ((j as u32).wrapping_sub(l[j]) as usize) % 32; if l[j] <= j as u32 && s < 16 && b >> s & 1 != 0 { v[s] } else { v[j] } }; regs1(core::array::from_fn(f)) };
											v989 = cge_r(v942, splat(v986 as u32));
											v990 = bic_r(v24, v989);
											v991 = bsl_r(v990, v985, v987);
											v993 = cge_r(v871, splat(v986 as u32));
											v995 = bsl_r(v993, add_r(v985, v991), v985);
											v996 = v986.wrapping_shl(1u32 as u32);
											if ((v996 < 16u32)) {
												(v985, v986) = (v995, v996);
												continue 'l194;
											} else {
												v1000 = fla(cx.fp as u64 + 73984, 8);
												v1001 = sub_r(v995, v977);
												v1003 = { let v = words1(v1001); let l = words1(and_r(v872, splat(15u32 as u32))); let b = bits(&v24); let f = |j: usize| { let s = (l[j] as usize) % 32; if true && s < 16 && b >> s & 1 != 0 { v[s] } else { 0 } }; regs1(core::array::from_fn(f)) };
												v1004 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 74240)) as *const u32).add(16 * r))));
												{ let i = words1(iota(0)); stjf_u32(sub_r(add_r(v1003, v1004), v870), |j| (((cx.fp as u64 + 73984)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
												v1008 = fla(cx.fp as u64 + 73988, 8);
												v1009 = { let v = words1(v995); let l = words1(splat(15u32 as u32)); let b = bits(&v24); let f = |j: usize| { let s = (l[j] as usize) % 32; if true && s < 16 && b >> s & 1 != 0 { v[s] } else { 0 } }; regs1(core::array::from_fn(f)) };
												{ let i = words1(iota(0)); stjf_u32(v1009, |j| (((cx.fp as u64 + 73988)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
												break 'b230;
											}
										}
									} else {
										'b215: {
											if v160 {
												'b233: {
													if v160 {
														if ((0u32 < v873)) {
															(v1031, v1032) = (0u32, 0u32);
															'l247: loop {
																v1035 = v58.wrapping_add((((v1031 as u64)).wrapping_mul(4u64)));
																v1036 = (((v1035 as u64)) as *const u32).read_unaligned();
																(((v1035 as u64)) as *mut u32).write_unaligned(v1032);
																v1038 = v1032.wrapping_add(v1036);
																if v160 {
																	v1051 = v1031.wrapping_add(1u32);
																	if v160 {
																		if ((v1051 < v873)) {
																			(v1031, v1032) = (v1051, v1038);
																			continue 'l247;
																		} else {
																			v1040 = v1038;
																			break 'b233;
																		}
																	} else {
																		v1040 = v1038;
																		break 'b233;
																	}
																} else {
																	v1040 = v1038;
																	break 'b233;
																}
															}
														} else {
															v1040 = 0u32;
															break 'b233;
														}
													} else {
														v1040 = 0u32;
														break 'b233;
													}
												}
												(((v58.wrapping_add((((v873 as u64)).wrapping_mul(4u64))) as u64)) as *mut u32).write_unaligned(v1040);
												break 'b215;
											} else {
												break 'b215;
											}
										}
										v1015 = fla(cx.fp as u64 + 73984, 8);
										v1019 = ld_u32((0u64.wrapping_add((v58 as u64))) as *const u8, v872, 4);
										v1020 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 74240)) as *const u32).add(16 * r))));
										{ let i = words1(iota(0)); stjf_u32(sub_r(add_r(v1019, v1020), v870), |j| (((cx.fp as u64 + 73984)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
										v1024 = fla(cx.fp as u64 + 73988, 8);
										v1028 = (((v58.wrapping_add((((v873 as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
										{ let i = words1(iota(0)); stjf_u32(splat(v1028 as u32), |j| (((cx.fp as u64 + 73988)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
										break 'b230;
									}
								}
								v981 = fla(cx.fp as u64 + 73984, 8);
								v982 = fla(cx.fp as u64 + 75264, 8);
								cpy(at((cx.fp as u64 + 75264), iota(0), 8), at((cx.fp as u64 + 73984), iota(0), 8), &v24, 8);
								break 'b163;
							}
						}
					}
				}
				v928 = fla(cx.fp as u64 + 75264, 8);
				v929 = fla(cx.fp as u64 + 70656, 8);
				cpy(at((cx.fp as u64 + 70656), iota(0), 8), at((cx.fp as u64 + 75264), iota(0), 8), &v24, 8);
				cpy(at((cx.fp as u64 + 70400), iota(0), 8), at((cx.fp as u64 + 70656), iota(0), 8), &v24, 8);
				v932 = fla(cx.fp as u64 + 70404, 8);
				v933 = ld_u32(((cx.fp as u64 + 70404)) as *const u8, iota(0), 8);
				v934 = (((cx.fp as u64 + 70404).wrapping_add(first(&v24) as u64 * 8)) as *const u32).read_unaligned();
				v935 = v844.wrapping_add(v934);
				v936 = v843.wrapping_add(v130);
				if ((v936 < 256u32)) {
					(v843, v844) = (v936, v935);
					continue 'l85;
				} else {
					'b255: {
						if ((v686 == 0u32)) {
							'b207: {
								v1063 = (((v244.wrapping_add(16u64) as u64)) as *const u64).read_unaligned();
								v1064 = (v1063 as u32);
								v1065 = (v1064 as u64);
								if ((v1065 >= 128u64)) {
									(v1070, v1071) = (1u32, v1065);
									'l206: loop {
										v1072 = v1070.wrapping_add(1u32);
										v1073 = v1071.wrapping_shr(7u64 as u32);
										if ((v1073 >= 128u64)) {
											(v1070, v1071) = (v1072, v1073);
											continue 'l206;
										} else {
											v1076 = v1072;
											break 'b207;
										}
									}
								} else {
									v1076 = 1u32;
									break 'b207;
								}
							}
							'b241: {
								if ((0u32 < v1064)) {
									(v1083, v1084) = (0u32, v1076);
									'l240: loop {
										'b269: {
											v1085 = v244.wrapping_add(1360u64);
											v1088 = v1085.wrapping_add((((v1083 as u64)).wrapping_mul(16u64)));
											v1090 = (((v1088.wrapping_add(0u64) as u64)) as *const i64).read_unaligned();
											v1092 = (((v1090 as u64)) as i64);
											v1093 = v1092.wrapping_shl((1i64 as i64) as u32);
											v1096 = (((v1093 ^ v1092.wrapping_shr((63i64 as i64) as u32))) as u64);
											if ((v1096 >= 128u64)) {
												(v1104, v1105) = (1u32, v1096);
												'l268: loop {
													v1106 = v1104.wrapping_add(1u32);
													v1107 = v1105.wrapping_shr(7u64 as u32);
													if ((v1107 >= 128u64)) {
														(v1104, v1105) = (v1106, v1107);
														continue 'l268;
													} else {
														v1110 = v1106;
														break 'b269;
													}
												}
											} else {
												v1110 = 1u32;
												break 'b269;
											}
										}
										'b293: {
											v1112 = (((v1088.wrapping_add(8u64) as u64)) as *const i64).read_unaligned();
											v1113 = (v1112 as u64);
											if ((v1113 >= 128u64)) {
												(v1120, v1121) = (1u32, v1113);
												'l292: loop {
													v1122 = v1120.wrapping_add(1u32);
													v1123 = v1121.wrapping_shr(7u64 as u32);
													if ((v1123 >= 128u64)) {
														(v1120, v1121) = (v1122, v1123);
														continue 'l292;
													} else {
														v1126 = v1122;
														break 'b293;
													}
												}
											} else {
												v1126 = 1u32;
												break 'b293;
											}
										}
										v1128 = v1084.wrapping_add(v1110.wrapping_add(v1126));
										v1129 = v1083.wrapping_add(1u32);
										if ((v1129 < v1064)) {
											(v1083, v1084) = (v1129, v1128);
											continue 'l240;
										} else {
											v1099 = v1128;
											break 'b241;
										}
									}
								} else {
									v1099 = v1076;
									break 'b241;
								}
							}
							v1100 = v935.wrapping_add(v1099);
							v1138 = v1100;
							break 'b255;
						} else {
							if ((v686 == 2u32)) {
								v1141 = (((v244.wrapping_add(48u64) as u64)) as *const u64).read_unaligned();
								v1142 = (v1141 as u32);
								(v1146, v1147, v1148) = (v24, v129, splat(0u32 as u32));
								'l208: loop {
									'b244: {
										v1149 = any(&v1146);
										if v1149 {
											v1154 = clt_r(v1147, splat(v1142 as u32));
											v1155 = and_r(v1146, v1154);
											v1156 = any(&v1155);
											if v1156 {
												v1159 = v244.wrapping_add(18768u64);
												v1162 = add64(splat64(v1159 as u64), mul64(cat_w(v1147, R([vdupq_n_u32(0); 1])), splat64(16u64 as u64)));
												v1164 = ld_u64((0u64.wrapping_add((v1159 as u64)).wrapping_add(0u64)) as *const u8, ix_on(v1155, v1147), 16);
												v1165 = ne64(v1164, splat64((-1i64 as i64) as u64));
												v1166 = v1165;
												v1167 = and_r(v1155, v1166);
												v1169 = ld_u64(base_on(&v1167, 0u64.wrapping_add((v1159 as u64)).wrapping_add(8u64)), ix_on(v1167, v1147), 16);
												v1172 = and_r(v1165, lt64s(splat64((0i64 as i64) as u64), v1169));
												v1173 = bic_r(v1155, v1172);
												v1176 = bsl_r(v1155, add_r(v1148, bsl_r(v1173, splat(0u32 as u32), splat(1u32 as u32))), v1148);
												if v1156 {
													v1180 = bsl_r(v1155, add_r(v1147, splat(v130 as u32)), v1147);
													(v1146, v1147, v1148) = (v1155, v1180, v1176);
													continue 'l208;
												} else {
													v1151 = v1176;
													break 'b244;
												}
											} else {
												v1151 = v1148;
												break 'b244;
											}
										} else {
											v1151 = v1148;
											break 'b244;
										}
									}
									'b272: {
										if v874 {
											v1183 = { let v = words1(v1151); let b = bits(&v24); let mut r: Option<u32> = None; for j in 0..16 { if b >> j & 1 != 0 { let x = (v[j] as u32); r = Some(match r { Some(a) => a.wrapping_add(x), None => x }); } } r.unwrap_or(0u32) };
											v1190 = v1183;
											break 'b272;
										} else {
											'b287: {
												v1185 = { let v = words1(v1151); let b = bits(&v24); let mut r: Option<u32> = None; for j in 0..16 { if b >> j & 1 != 0 { let x = (v[j] as u32); r = Some(match r { Some(a) => a.wrapping_add(x), None => x }); } } r.unwrap_or(0u32) };
												v1187 = ceq_r(v871, splat(0u32 as u32));
												v1188 = any(&v1187);
												if v1188 {
													{ let i = words1(v872); stj_u32(v1187, splat(v1185 as u32), |j| ((0u64.wrapping_add((v58 as u64))).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
													break 'b287;
												} else {
													break 'b287;
												}
											}
											{ let v: R<1> = splat(0u32 as u32); for r in 0..1 { vst1q_u32((((cx.fp as u64 + 74240)) as *mut u32).add(16 * r), v.0[r]); } }
											(v1203, v1204) = (v24, v871);
											'l298: loop {
												'b323: {
													v1205 = any(&v1203);
													if v1205 {
														v1212 = clt_r(v1204, splat(v873 as u32));
														v1213 = and_r(v1203, v1212);
														v1214 = any(&v1213);
														if v1214 {
															v1220 = ld_u32((0u64.wrapping_add((v58 as u64))) as *const u8, ix_on(v1213, v1204), 4);
															v1221 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 74240)) as *const u32).add(16 * r))));
															{ let i = words1(iota(0)); stj_u32(v1213, add_r(v1221, v1220), |j| (((cx.fp as u64 + 74240)).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
															if v1214 {
																v1227 = bsl_r(v1213, add_r(v1204, splat(16u32 as u32)), v1204);
																(v1203, v1204) = (v1213, v1227);
																continue 'l298;
															} else {
																break 'b323;
															}
														} else {
															break 'b323;
														}
													} else {
														break 'b323;
													}
												}
												v1207 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 74240)) as *const u32).add(16 * r))));
												v1208 = { let v = words1(v1207); let b = bits(&v24); let mut r: Option<u32> = None; for j in 0..16 { if b >> j & 1 != 0 { let x = (v[j] as u32); r = Some(match r { Some(a) => a.wrapping_add(x), None => x }); } } r.unwrap_or(0u32) };
												v1190 = v1208;
												break 'b272;
											}
										}
									}
									'b297: {
										v1191 = (v1190 as u64);
										if ((v1191 >= 128u64)) {
											(v1230, v1231) = (1u32, v1191);
											'l296: loop {
												v1232 = v1230.wrapping_add(1u32);
												v1233 = v1231.wrapping_shr(7u64 as u32);
												if ((v1233 >= 128u64)) {
													(v1230, v1231) = (v1232, v1233);
													continue 'l296;
												} else {
													v1236 = v1232;
													break 'b297;
												}
											}
										} else {
											v1236 = 1u32;
											break 'b297;
										}
									}
									v1237 = v935.wrapping_add(v1236);
									if ((0u32 < v1142)) {
										(v1244, v1245) = (0u32, v1237);
										'l320: loop {
											'b340: {
												v1246 = add_r(splat(v1244 as u32), v129);
												v1247 = clt_r(v1246, splat(v1142 as u32));
												v1248 = v1247;
												v1249 = v244.wrapping_add(18768u64);
												v1252 = add64(splat64(v1249 as u64), mul64(cat_w(v1246, R([vdupq_n_u32(0); 1])), splat64(16u64 as u64)));
												v1253 = add64(v1252, splat64(0u64 as u64));
												v1254 = ld_u64(base_on(&v1248, 0u64.wrapping_add((v1249 as u64)).wrapping_add(0u64)), ix_on(v1248, v1246), 16);
												v1256 = and_r(v1247, ne64(v1254, splat64((-1i64 as i64) as u64)));
												v1257 = v1256;
												v1258 = add64(v1252, splat64(8u64 as u64));
												v1259 = ld_u64(base_on(&v1257, 0u64.wrapping_add((v1249 as u64)).wrapping_add(8u64)), ix_on(v1257, v1246), 16);
												v1261 = and_r(v1256, lt64s(splat64((0i64 as i64) as u64), v1259));
												v1262 = fla(cx.fp as u64 + 70912, 8);
												v1263 = v1261;
												v1264 = bic_r(v24, v1263);
												v1265 = any(&v1263);
												if v1265 {
													v1269 = ld_u64((0u64.wrapping_add((v1249 as u64)).wrapping_add(0u64)) as *const u8, ix_on(v1263, v1246), 16);
													v1270 = v1269;
													(v1276, v1277, v1278) = (v1263, v1270, splat(1u32 as u32));
													'l339: loop {
														'b359: {
															v1279 = any(&v1276);
															if v1279 {
																v1286 = ge64(v1277, splat64(128u64 as u64));
																v1287 = and_r(v1276, v1286);
																v1288 = any(&v1287);
																if v1288 {
																	v1292 = bsl_r(v1287, add_r(v1278, splat(1u32 as u32)), v1278);
																	if v1288 {
																		v1296 = bsl_w(v1287, shr64(v1277, (7u64 as u32) % 64), v1277);
																		(v1276, v1277, v1278) = (v1287, v1296, v1292);
																		continue 'l339;
																	} else {
																		v1281 = v1292;
																		break 'b359;
																	}
																} else {
																	v1281 = v1278;
																	break 'b359;
																}
															} else {
																v1281 = v1278;
																break 'b359;
															}
														}
														v1282 = ld_u64((0u64.wrapping_add((v1249 as u64)).wrapping_add(8u64)) as *const u8, ix_on(v1263, v1246), 16);
														v1283 = v1282;
														(v1299, v1300, v1301) = (v1263, v1283, splat(1u32 as u32));
														'l372: loop {
															'b397: {
																v1302 = any(&v1299);
																if v1302 {
																	v1308 = ge64(v1300, splat64(128u64 as u64));
																	v1309 = and_r(v1299, v1308);
																	v1310 = any(&v1309);
																	if v1310 {
																		v1314 = bsl_r(v1309, add_r(v1301, splat(1u32 as u32)), v1301);
																		if v1310 {
																			v1318 = bsl_w(v1309, shr64(v1300, (7u64 as u32) % 64), v1300);
																			(v1299, v1300, v1301) = (v1309, v1318, v1314);
																			continue 'l372;
																		} else {
																			v1304 = v1314;
																			break 'b397;
																		}
																	} else {
																		v1304 = v1301;
																		break 'b397;
																	}
																} else {
																	v1304 = v1301;
																	break 'b397;
																}
															}
															v1305 = add_r(v1281, v1304);
															v1273 = v1305;
															break 'b340;
														}
													}
												} else {
													v1273 = splat(v68 as u32);
													break 'b340;
												}
											}
											'b386: {
												v1274 = bsl_r(v1264, splat(0u32 as u32), v1273);
												if v874 {
													{ let v: R<1> = splat(0u32 as u32); for r in 0..1 { vst1q_u32((((cx.fp as u64 + 74240)) as *mut u32).add(16 * r), v.0[r]); } }
													v1322 = v366;
													(v1325, v1326) = (v1274, 1u32);
													'l360: loop {
														v1327 = { let v = words1(v1325); let l = words1(splat(v1326 as u32)); let b = bits(&v24); let f = |j: usize| { let s = ((j as u32).wrapping_sub(l[j]) as usize) % 32; if l[j] <= j as u32 && s < 16 && b >> s & 1 != 0 { v[s] } else { v[j] } }; regs1(core::array::from_fn(f)) };
														v1328 = iota(cx.lid0 % 32);
														v1330 = cge_r(v1328, splat(v1326 as u32));
														v1331 = bic_r(v24, v1330);
														v1332 = bsl_r(v1331, v1325, v1327);
														v1334 = cge_r(v871, splat(v1326 as u32));
														v1336 = bsl_r(v1334, add_r(v1325, v1332), v1325);
														v1337 = v1326.wrapping_shl(1u32 as u32);
														if ((v1337 < 16u32)) {
															(v1325, v1326) = (v1336, v1337);
															continue 'l360;
														} else {
															v1341 = v1322;
															v1342 = { let v = words1(v1336); let l = words1(splat(15u32 as u32)); let b = bits(&v24); let f = |j: usize| { let s = (l[j] as usize) % 32; if true && s < 16 && b >> s & 1 != 0 { v[s] } else { 0 } }; regs1(core::array::from_fn(f)) };
															{ let v: R<1> = v1342; for r in 0..1 { vst1q_u32((((cx.fp as u64 + 74240)) as *mut u32).add(16 * r), v.0[r]); } }
															v1344 = fla(cx.fp as u64 + 73984, 8);
															{ let i = words1(iota(0)); stjf_u32(sub_r(v1336, v1274), |j| (((cx.fp as u64 + 73984)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
															v1347 = fla(cx.fp as u64 + 73988, 8);
															v1348 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 74240)) as *const u32).add(16 * r))));
															v1349 = (((cx.fp as u64 + 74240).wrapping_add(first(&v24) as u64 * 4)) as *const u32).read_unaligned();
															{ let i = words1(iota(0)); stjf_u32(splat(v1349 as u32), |j| (((cx.fp as u64 + 73988)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
															cpy(at((cx.fp as u64 + 75264), iota(0), 8), at((cx.fp as u64 + 73984), iota(0), 8), &v24, 8);
															break 'b386;
														}
													}
												} else {
													(v1363, v1364) = (v1274, 1u32);
													'l361: loop {
														v1365 = { let v = words1(v1363); let l = words1(splat(v1364 as u32)); let b = bits(&v24); let f = |j: usize| { let s = ((j as u32).wrapping_sub(l[j]) as usize) % 32; if l[j] <= j as u32 && s < 16 && b >> s & 1 != 0 { v[s] } else { v[j] } }; regs1(core::array::from_fn(f)) };
														v1366 = iota(cx.lid0 % 32);
														v1368 = cge_r(v1366, splat(v1364 as u32));
														v1369 = bic_r(v24, v1368);
														v1370 = bsl_r(v1369, v1363, v1365);
														v1372 = cge_r(v871, splat(v1364 as u32));
														v1374 = bsl_r(v1372, add_r(v1363, v1370), v1363);
														v1375 = v1364.wrapping_shl(1u32 as u32);
														if ((v1375 < 16u32)) {
															(v1363, v1364) = (v1374, v1375);
															continue 'l361;
														} else {
															'b400: {
																{ let v: R<1> = v1374; for r in 0..1 { vst1q_u32((((cx.fp as u64 + 74240)) as *mut u32).add(16 * r), v.0[r]); } }
																v1381 = ceq_r(v871, splat(15u32 as u32));
																v1382 = any(&v1381);
																if v1382 {
																	v1386 = add64(splat64(v58 as u64), mul64(cat_w(v872, R([vdupq_n_u32(0); 1])), splat64(4u64 as u64)));
																	v1387 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 74240)) as *const u32).add(16 * r))));
																	{ let i = words1(v872); stj_u32(v1381, v1387, |j| ((0u64.wrapping_add((v58 as u64))).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
																	break 'b400;
																} else {
																	break 'b400;
																}
															}
															'b433: {
																if ((v873 <= 16u32)) {
																	v1395 = clt_r(v871, splat(v873 as u32));
																	v1396 = bic_r(v24, v1395);
																	v1400 = ld_u32(base_on(&v1395, 0u64.wrapping_add((v58 as u64))), ix_on(v1395, v871), 4);
																	v1401 = bsl_r(v1396, splat(0u32 as u32), v1400);
																	(v1408, v1409) = (v1401, 1u32);
																	'l416: loop {
																		v1410 = { let v = words1(v1408); let l = words1(splat(v1409 as u32)); let b = bits(&v24); let f = |j: usize| { let s = ((j as u32).wrapping_sub(l[j]) as usize) % 32; if l[j] <= j as u32 && s < 16 && b >> s & 1 != 0 { v[s] } else { v[j] } }; regs1(core::array::from_fn(f)) };
																		v1412 = cge_r(v1366, splat(v1409 as u32));
																		v1413 = bic_r(v24, v1412);
																		v1414 = bsl_r(v1413, v1408, v1410);
																		v1416 = cge_r(v871, splat(v1409 as u32));
																		v1418 = bsl_r(v1416, add_r(v1408, v1414), v1408);
																		v1419 = v1409.wrapping_shl(1u32 as u32);
																		if ((v1419 < 16u32)) {
																			(v1408, v1409) = (v1418, v1419);
																			continue 'l416;
																		} else {
																			v1423 = fla(cx.fp as u64 + 73984, 8);
																			v1424 = sub_r(v1418, v1401);
																			v1426 = { let v = words1(v1424); let l = words1(and_r(v872, splat(15u32 as u32))); let b = bits(&v24); let f = |j: usize| { let s = (l[j] as usize) % 32; if true && s < 16 && b >> s & 1 != 0 { v[s] } else { 0 } }; regs1(core::array::from_fn(f)) };
																			v1427 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 74240)) as *const u32).add(16 * r))));
																			{ let i = words1(iota(0)); stjf_u32(sub_r(add_r(v1426, v1427), v1274), |j| (((cx.fp as u64 + 73984)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
																			v1431 = fla(cx.fp as u64 + 73988, 8);
																			v1432 = { let v = words1(v1418); let l = words1(splat(15u32 as u32)); let b = bits(&v24); let f = |j: usize| { let s = (l[j] as usize) % 32; if true && s < 16 && b >> s & 1 != 0 { v[s] } else { 0 } }; regs1(core::array::from_fn(f)) };
																			{ let i = words1(iota(0)); stjf_u32(v1432, |j| (((cx.fp as u64 + 73988)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
																			break 'b433;
																		}
																	}
																} else {
																	'b429: {
																		if v160 {
																			'b436: {
																				if v160 {
																					if ((0u32 < v873)) {
																						(v1454, v1455) = (0u32, 0u32);
																						'l443: loop {
																							v1458 = v58.wrapping_add((((v1454 as u64)).wrapping_mul(4u64)));
																							v1459 = (((v1458 as u64)) as *const u32).read_unaligned();
																							(((v1458 as u64)) as *mut u32).write_unaligned(v1455);
																							v1461 = v1455.wrapping_add(v1459);
																							if v160 {
																								v1474 = v1454.wrapping_add(1u32);
																								if v160 {
																									if ((v1474 < v873)) {
																										(v1454, v1455) = (v1474, v1461);
																										continue 'l443;
																									} else {
																										v1463 = v1461;
																										break 'b436;
																									}
																								} else {
																									v1463 = v1461;
																									break 'b436;
																								}
																							} else {
																								v1463 = v1461;
																								break 'b436;
																							}
																						}
																					} else {
																						v1463 = 0u32;
																						break 'b436;
																					}
																				} else {
																					v1463 = 0u32;
																					break 'b436;
																				}
																			}
																			(((v58.wrapping_add((((v873 as u64)).wrapping_mul(4u64))) as u64)) as *mut u32).write_unaligned(v1463);
																			break 'b429;
																		} else {
																			break 'b429;
																		}
																	}
																	v1438 = fla(cx.fp as u64 + 73984, 8);
																	v1442 = ld_u32((0u64.wrapping_add((v58 as u64))) as *const u8, v872, 4);
																	v1443 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 74240)) as *const u32).add(16 * r))));
																	{ let i = words1(iota(0)); stjf_u32(sub_r(add_r(v1442, v1443), v1274), |j| (((cx.fp as u64 + 73984)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
																	v1447 = fla(cx.fp as u64 + 73988, 8);
																	v1451 = (((v58.wrapping_add((((v873 as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
																	{ let i = words1(iota(0)); stjf_u32(splat(v1451 as u32), |j| (((cx.fp as u64 + 73988)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
																	break 'b433;
																}
															}
															v1405 = fla(cx.fp as u64 + 73984, 8);
															cpy(at((cx.fp as u64 + 75264), iota(0), 8), at((cx.fp as u64 + 73984), iota(0), 8), &v24, 8);
															break 'b386;
														}
													}
												}
											}
											v1353 = fla(cx.fp as u64 + 71168, 8);
											cpy(at((cx.fp as u64 + 71168), iota(0), 8), at((cx.fp as u64 + 75264), iota(0), 8), &v24, 8);
											cpy(at((cx.fp as u64 + 70912), iota(0), 8), at((cx.fp as u64 + 71168), iota(0), 8), &v24, 8);
											v1356 = fla(cx.fp as u64 + 70916, 8);
											v1357 = ld_u32(((cx.fp as u64 + 70916)) as *const u8, iota(0), 8);
											v1358 = (((cx.fp as u64 + 70916).wrapping_add(first(&v24) as u64 * 8)) as *const u32).read_unaligned();
											v1359 = v1245.wrapping_add(v1358);
											v1360 = v1244.wrapping_add(v130);
											if ((v1360 < v1142)) {
												(v1244, v1245) = (v1360, v1359);
												continue 'l320;
											} else {
												v1138 = v1359;
												break 'b255;
											}
										}
									} else {
										v1138 = v1237;
										break 'b255;
									}
								}
							} else {
								'b229: {
									v1144 = (v686 == 1u32);
									if v1144 {
										v1484 = v244.wrapping_add(2384u64);
										v1488 = v1484;
										break 'b229;
									} else {
										v1486 = v244.wrapping_add(51536u64);
										v1488 = v1486;
										break 'b229;
									}
								}
								'b260: {
									if v1144 {
										v1492 = 4096u32;
										break 'b260;
									} else {
										v1492 = 8192u32;
										break 'b260;
									}
								}
								(v1494, v1495, v1496) = (v24, v129, splat(0u32 as u32));
								'l275: loop {
									'b301: {
										v1497 = any(&v1494);
										if v1497 {
											v1502 = clt_r(v1495, splat(v1492 as u32));
											v1503 = and_r(v1494, v1502);
											v1504 = any(&v1503);
											if v1504 {
												v1510 = ld_u32((0u64.wrapping_add((v1488 as u64))) as *const u8, ix_on(v1503, v1495), 4);
												v1512 = cne_r(v1510, splat(0u32 as u32));
												v1513 = bic_r(v1503, v1512);
												v1516 = bsl_r(v1503, add_r(v1496, bsl_r(v1513, splat(0u32 as u32), splat(1u32 as u32))), v1496);
												if v1504 {
													v1520 = bsl_r(v1503, add_r(v1495, splat(v130 as u32)), v1495);
													(v1494, v1495, v1496) = (v1503, v1520, v1516);
													continue 'l275;
												} else {
													v1499 = v1516;
													break 'b301;
												}
											} else {
												v1499 = v1496;
												break 'b301;
											}
										} else {
											v1499 = v1496;
											break 'b301;
										}
									}
									'b324: {
										if v874 {
											v1523 = { let v = words1(v1499); let b = bits(&v24); let mut r: Option<u32> = None; for j in 0..16 { if b >> j & 1 != 0 { let x = (v[j] as u32); r = Some(match r { Some(a) => a.wrapping_add(x), None => x }); } } r.unwrap_or(0u32) };
											v1530 = v1523;
											break 'b324;
										} else {
											'b337: {
												v1525 = { let v = words1(v1499); let b = bits(&v24); let mut r: Option<u32> = None; for j in 0..16 { if b >> j & 1 != 0 { let x = (v[j] as u32); r = Some(match r { Some(a) => a.wrapping_add(x), None => x }); } } r.unwrap_or(0u32) };
												v1527 = ceq_r(v871, splat(0u32 as u32));
												v1528 = any(&v1527);
												if v1528 {
													{ let i = words1(v872); stj_u32(v1527, splat(v1525 as u32), |j| ((0u64.wrapping_add((v58 as u64))).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
													break 'b337;
												} else {
													break 'b337;
												}
											}
											{ let v: R<1> = splat(0u32 as u32); for r in 0..1 { vst1q_u32((((cx.fp as u64 + 74240)) as *mut u32).add(16 * r), v.0[r]); } }
											(v1543, v1544) = (v24, v871);
											'l343: loop {
												'b367: {
													v1545 = any(&v1543);
													if v1545 {
														v1552 = clt_r(v1544, splat(v873 as u32));
														v1553 = and_r(v1543, v1552);
														v1554 = any(&v1553);
														if v1554 {
															v1560 = ld_u32((0u64.wrapping_add((v58 as u64))) as *const u8, ix_on(v1553, v1544), 4);
															v1561 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 74240)) as *const u32).add(16 * r))));
															{ let i = words1(iota(0)); stj_u32(v1553, add_r(v1561, v1560), |j| (((cx.fp as u64 + 74240)).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
															if v1554 {
																v1567 = bsl_r(v1553, add_r(v1544, splat(16u32 as u32)), v1544);
																(v1543, v1544) = (v1553, v1567);
																continue 'l343;
															} else {
																break 'b367;
															}
														} else {
															break 'b367;
														}
													} else {
														break 'b367;
													}
												}
												v1547 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 74240)) as *const u32).add(16 * r))));
												v1548 = { let v = words1(v1547); let b = bits(&v24); let mut r: Option<u32> = None; for j in 0..16 { if b >> j & 1 != 0 { let x = (v[j] as u32); r = Some(match r { Some(a) => a.wrapping_add(x), None => x }); } } r.unwrap_or(0u32) };
												v1530 = v1548;
												break 'b324;
											}
										}
									}
									'b342: {
										v1531 = (v1530 as u64);
										if ((v1531 >= 128u64)) {
											(v1570, v1571) = (1u32, v1531);
											'l341: loop {
												v1572 = v1570.wrapping_add(1u32);
												v1573 = v1571.wrapping_shr(7u64 as u32);
												if ((v1573 >= 128u64)) {
													(v1570, v1571) = (v1572, v1573);
													continue 'l341;
												} else {
													v1576 = v1572;
													break 'b342;
												}
											}
										} else {
											v1576 = 1u32;
											break 'b342;
										}
									}
									'b364: {
										if v1144 {
											v1583 = (((v244.wrapping_add(24u64) as u64)) as *const i64).read_unaligned();
											v1585 = (((v1583 as u64)) as i64);
											v1586 = v1585.wrapping_shl((1i64 as i64) as u32);
											v1589 = (((v1586 ^ v1585.wrapping_shr((63i64 as i64) as u32))) as u64);
											if ((v1589 >= 128u64)) {
												(v1602, v1603) = (1u32, v1589);
												'l377: loop {
													v1604 = v1602.wrapping_add(1u32);
													v1605 = v1603.wrapping_shr(7u64 as u32);
													if ((v1605 >= 128u64)) {
														(v1602, v1603) = (v1604, v1605);
														continue 'l377;
													} else {
														v1593 = v1604;
														break 'b364;
													}
												}
											} else {
												v1593 = 1u32;
												break 'b364;
											}
										} else {
											v1593 = 0u32;
											break 'b364;
										}
									}
									v1595 = v935.wrapping_add(v1576.wrapping_add(v1593));
									v1596 = (v1488 as u64);
									v1597 = fla(cx.fp as u64 + 73984, 8);
									st64n((cx.fp as u64 + 73984) as u64, splat64(v58 as u64));
									{ let v: R<1> = splat(0u32 as u32); for r in 0..1 { vst1q_u32((((cx.fp as u64 + 74240)) as *mut u32).add(16 * r), v.0[r]); } }
									if ((0u32 < v1492)) {
										(v1612, v1613) = (0u32, v1595);
										'l391: loop {
											'b412: {
												v1614 = add_r(splat(v1612 as u32), v129);
												v1616 = clt_r(v1614, splat(v1492 as u32));
												v1617 = bic_r(v24, v1616);
												v1618 = (v1596 as u64);
												v1622 = ld_u32(base_on(&v1616, 0u64.wrapping_add((v1618 as u64))), ix_on(v1616, v1614), 4);
												v1623 = bsl_r(v1617, splat(0u32 as u32), v1622);
												v1625 = cne_r(v1623, splat(0u32 as u32));
												v1626 = bic_r(v24, v1625);
												v1628 = bsl_r(v1626, splat(0u32 as u32), add_r(v1614, splat(1u32 as u32)));
												v1629 = ld64n((cx.fp as u64 + 73984) as u64);
												v1630 = (((cx.fp as u64 + 73984).wrapping_add(first(&v24) as u64 * 8)) as *const u64).read_unaligned();
												v1631 = fla(cx.fp as u64 + 79360, 4);
												{ let v: R<1> = splat(1u32 as u32); for r in 0..1 { vst1q_u32((((cx.fp as u64 + 79360)) as *mut u32).add(16 * r), v.0[r]); } }
												v1633 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 79360)) as *const u32).add(16 * r))));
												v1634 = (((cx.fp as u64 + 79360).wrapping_add(first(&v24) as u64 * 4)) as *const u32).read_unaligned();
												if ((v1634 < 16u32)) {
													v1639 = v1628;
													'l411: loop {
														v1640 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 79360)) as *const u32).add(16 * r))));
														v1641 = (((cx.fp as u64 + 79360).wrapping_add(first(&v24) as u64 * 4)) as *const u32).read_unaligned();
														v1642 = { let v = words1(v1639); let l = words1(splat(v1641 as u32)); let b = bits(&v24); let f = |j: usize| { let s = ((j as u32).wrapping_sub(l[j]) as usize) % 32; if l[j] <= j as u32 && s < 16 && b >> s & 1 != 0 { v[s] } else { v[j] } }; regs1(core::array::from_fn(f)) };
														v1643 = iota(cx.lid0 % 32);
														v1645 = cge_r(v1643, splat(v1641 as u32));
														v1646 = bic_r(v24, v1645);
														v1647 = bsl_r(v1646, v1639, v1642);
														v1648 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 79360)) as *const u32).add(16 * r))));
														v1649 = cge_r(v871, v1648);
														v1652 = and_r(v1649, cgt_r(v1647, v1639));
														v1653 = bsl_r(v1652, v1647, v1639);
														v1654 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 79360)) as *const u32).add(16 * r))));
														{ let v: R<1> = R(core::array::from_fn(|r| vshlq_u32(v1654.0[r], vdupq_n_s32((((1u32 as u32) % 32) as i32))))); for r in 0..1 { vst1q_u32((((cx.fp as u64 + 79360)) as *mut u32).add(16 * r), v.0[r]); } }
														v1657 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 79360)) as *const u32).add(16 * r))));
														v1658 = (((cx.fp as u64 + 79360).wrapping_add(first(&v24) as u64 * 4)) as *const u32).read_unaligned();
														if ((v1658 < 16u32)) {
															v1639 = v1653;
															continue 'l411;
														} else {
															v1661 = v1653;
															break 'b412;
														}
													}
												} else {
													v1661 = v1628;
													break 'b412;
												}
											}
											'b430: {
												v1662 = { let v = words1(v1661); let l = words1(splat(1u32 as u32)); let b = bits(&v24); let f = |j: usize| { let s = ((j as u32).wrapping_sub(l[j]) as usize) % 32; if l[j] <= j as u32 && s < 16 && b >> s & 1 != 0 { v[s] } else { v[j] } }; regs1(core::array::from_fn(f)) };
												v1663 = iota(cx.lid0 % 32);
												v1665 = cge_r(v1663, splat(1u32 as u32));
												v1666 = bic_r(v24, v1665);
												{ let v: R<1> = bsl_r(v1666, v1661, v1662); for r in 0..1 { vst1q_u32((((cx.fp as u64 + 79360)) as *mut u32).add(16 * r), v.0[r]); } }
												v1670 = ceq_r(v871, splat(0u32 as u32));
												{ let i = words1(iota(0)); stj_u32(v1670, splat(0u32 as u32), |j| (((cx.fp as u64 + 79360)).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
												v1673 = ceq_r(v871, splat(15u32 as u32));
												v1674 = any(&v1673);
												if v1674 {
													{ let i = words1(v872); stj_u32(v1673, v1661, |j| ((0u64.wrapping_add((v1630 as u64))).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
													break 'b430;
												} else {
													break 'b430;
												}
											}
											'b445: {
												v1687 = (0u32 < v873);
												if v1687 {
													(v1689, v1690, v1691) = (0u32, splat(0u32 as u32), 0u32);
													'l444: loop {
														'b464: {
															v1695 = (((v1630.wrapping_add((((v1689 as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
															v1696 = clt_r(splat(v1689 as u32), v872);
															v1699 = and_r(v1696, cgt_r(splat(v1695 as u32), v1690));
															v1700 = bsl_r(v1699, splat(v1695 as u32), v1690);
															if ((v1695 > v1691)) {
																v1736 = v1695;
																break 'b464;
															} else {
																v1736 = v1691;
																break 'b464;
															}
														}
														v1737 = v1689.wrapping_add(1u32);
														if ((v1737 < v873)) {
															(v1689, v1690, v1691) = (v1737, v1700, v1736);
															continue 'l444;
														} else {
															(v1703, v1704) = (v1700, v1736);
															break 'b445;
														}
													}
												} else {
													(v1703, v1704) = (splat(0u32 as u32), 0u32);
													break 'b445;
												}
											}
											'b466: {
												v1706 = fla(cx.fp as u64 + 80128, 8);
												v1707 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 79360)) as *const u32).add(16 * r))));
												v1709 = cgt_r(v1703, v1707);
												v1710 = bic_r(v24, v1709);
												v1711 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 79360)) as *const u32).add(16 * r))));
												{ let i = words1(iota(0)); stjf_u32(bsl_r(v1710, v1711, v1703), |j| (((cx.fp as u64 + 80128)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
												v1714 = fla(cx.fp as u64 + 80132, 8);
												{ let i = words1(iota(0)); stjf_u32(splat(v1704 as u32), |j| (((cx.fp as u64 + 80132)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
												v1716 = fla(cx.fp as u64 + 80896, 8);
												cpy(at((cx.fp as u64 + 80896), iota(0), 8), at((cx.fp as u64 + 80128), iota(0), 8), &v24, 8);
												v1718 = fla(cx.fp as u64 + 75520, 8);
												cpy(at((cx.fp as u64 + 75520), iota(0), 8), at((cx.fp as u64 + 80896), iota(0), 8), &v24, 8);
												cpy(at((cx.fp as u64 + 75264), iota(0), 8), at((cx.fp as u64 + 75520), iota(0), 8), &v24, 8);
												v1721 = ld_u32(((cx.fp as u64 + 75264)) as *const u8, iota(0), 8);
												v1723 = cne_r(v1721, splat(0u32 as u32));
												v1724 = bic_r(v24, v1723);
												v1725 = ld_u32(((cx.fp as u64 + 75264)) as *const u8, iota(0), 8);
												v1726 = sub_r(v1725, splat(1u32 as u32));
												v1727 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 74240)) as *const u32).add(16 * r))));
												v1728 = bsl_r(v1724, v1727, v1726);
												v1729 = fla(cx.fp as u64 + 76032, 8);
												v1730 = any(&v1625);
												if v1730 {
													v1743 = cat_w(sub_r(v1614, v1728), R([vdupq_n_u32(0); 1]));
													(v1751, v1752, v1753) = (v1625, v1743, splat(1u32 as u32));
													'l465: loop {
														'b483: {
															v1754 = any(&v1751);
															if v1754 {
																v1759 = v1752;
																v1761 = ge64(v1759, splat64(128u64 as u64));
																v1762 = and_r(v1751, v1761);
																v1763 = any(&v1762);
																if v1763 {
																	v1767 = bsl_r(v1762, add_r(v1753, splat(1u32 as u32)), v1753);
																	if v1763 {
																		v1772 = bsl_w(v1762, shr64(v1759, (7u64 as u32) % 64), v1752);
																		(v1751, v1752, v1753) = (v1762, v1772, v1767);
																		continue 'l465;
																	} else {
																		v1756 = v1767;
																		break 'b483;
																	}
																} else {
																	v1756 = v1753;
																	break 'b483;
																}
															} else {
																v1756 = v1753;
																break 'b483;
															}
														}
														v1757 = cat_w(v1623, R([vdupq_n_u32(0); 1]));
														(v1775, v1776, v1777) = (v1625, v1757, splat(1u32 as u32));
														'l491: loop {
															'b514: {
																v1778 = any(&v1775);
																if v1778 {
																	v1783 = v1776;
																	v1785 = ge64(v1783, splat64(128u64 as u64));
																	v1786 = and_r(v1775, v1785);
																	v1787 = any(&v1786);
																	if v1787 {
																		v1791 = bsl_r(v1786, add_r(v1777, splat(1u32 as u32)), v1777);
																		if v1787 {
																			v1796 = bsl_w(v1786, shr64(v1783, (7u64 as u32) % 64), v1776);
																			(v1775, v1776, v1777) = (v1786, v1796, v1791);
																			continue 'l491;
																		} else {
																			v1780 = v1791;
																			break 'b514;
																		}
																	} else {
																		v1780 = v1777;
																		break 'b514;
																	}
																} else {
																	v1780 = v1777;
																	break 'b514;
																}
															}
															v1781 = add_r(v1756, v1780);
															v1746 = v1781;
															break 'b466;
														}
													}
												} else {
													v1746 = splat(v68 as u32);
													break 'b466;
												}
											}
											'b503: {
												v1747 = bsl_r(v1626, splat(0u32 as u32), v1746);
												v1748 = ld64n((cx.fp as u64 + 73984) as u64);
												v1749 = (((cx.fp as u64 + 73984).wrapping_add(first(&v24) as u64 * 8)) as *const u64).read_unaligned();
												if v874 {
													{ let v: R<1> = splat(0u32 as u32); for r in 0..1 { vst1q_u32((((cx.fp as u64 + 79360)) as *mut u32).add(16 * r), v.0[r]); } }
													(v1802, v1803) = (v1747, 1u32);
													'l484: loop {
														v1804 = { let v = words1(v1802); let l = words1(splat(v1803 as u32)); let b = bits(&v24); let f = |j: usize| { let s = ((j as u32).wrapping_sub(l[j]) as usize) % 32; if l[j] <= j as u32 && s < 16 && b >> s & 1 != 0 { v[s] } else { v[j] } }; regs1(core::array::from_fn(f)) };
														v1806 = cge_r(v1663, splat(v1803 as u32));
														v1807 = bic_r(v24, v1806);
														v1808 = bsl_r(v1807, v1802, v1804);
														v1810 = cge_r(v871, splat(v1803 as u32));
														v1812 = bsl_r(v1810, add_r(v1802, v1808), v1802);
														v1813 = v1803.wrapping_shl(1u32 as u32);
														if ((v1813 < 16u32)) {
															(v1802, v1803) = (v1812, v1813);
															continue 'l484;
														} else {
															v1817 = { let v = words1(v1812); let l = words1(splat(15u32 as u32)); let b = bits(&v24); let f = |j: usize| { let s = (l[j] as usize) % 32; if true && s < 16 && b >> s & 1 != 0 { v[s] } else { 0 } }; regs1(core::array::from_fn(f)) };
															{ let v: R<1> = v1817; for r in 0..1 { vst1q_u32((((cx.fp as u64 + 79360)) as *mut u32).add(16 * r), v.0[r]); } }
															v1819 = fla(cx.fp as u64 + 79104, 8);
															{ let i = words1(iota(0)); stjf_u32(sub_r(v1812, v1747), |j| (((cx.fp as u64 + 79104)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
															v1822 = fla(cx.fp as u64 + 79108, 8);
															v1823 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 79360)) as *const u32).add(16 * r))));
															v1824 = (((cx.fp as u64 + 79360).wrapping_add(first(&v24) as u64 * 4)) as *const u32).read_unaligned();
															{ let i = words1(iota(0)); stjf_u32(splat(v1824 as u32), |j| (((cx.fp as u64 + 79108)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
															v1826 = fla(cx.fp as u64 + 80384, 8);
															cpy(at((cx.fp as u64 + 80384), iota(0), 8), at((cx.fp as u64 + 79104), iota(0), 8), &v24, 8);
															break 'b503;
														}
													}
												} else {
													(v1842, v1843) = (v1747, 1u32);
													'l485: loop {
														v1844 = { let v = words1(v1842); let l = words1(splat(v1843 as u32)); let b = bits(&v24); let f = |j: usize| { let s = ((j as u32).wrapping_sub(l[j]) as usize) % 32; if l[j] <= j as u32 && s < 16 && b >> s & 1 != 0 { v[s] } else { v[j] } }; regs1(core::array::from_fn(f)) };
														v1846 = cge_r(v1663, splat(v1843 as u32));
														v1847 = bic_r(v24, v1846);
														v1848 = bsl_r(v1847, v1842, v1844);
														v1850 = cge_r(v871, splat(v1843 as u32));
														v1852 = bsl_r(v1850, add_r(v1842, v1848), v1842);
														v1853 = v1843.wrapping_shl(1u32 as u32);
														if ((v1853 < 16u32)) {
															(v1842, v1843) = (v1852, v1853);
															continue 'l485;
														} else {
															'b517: {
																{ let v: R<1> = v1852; for r in 0..1 { vst1q_u32((((cx.fp as u64 + 79360)) as *mut u32).add(16 * r), v.0[r]); } }
																if v1674 {
																	v1861 = add64(splat64(v1749 as u64), mul64(cat_w(v872, R([vdupq_n_u32(0); 1])), splat64(4u64 as u64)));
																	v1862 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 79360)) as *const u32).add(16 * r))));
																	{ let i = words1(v872); stj_u32(v1673, v1862, |j| ((0u64.wrapping_add((v1749 as u64))).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
																	break 'b517;
																} else {
																	break 'b517;
																}
															}
															'b555: {
																if ((v873 <= 16u32)) {
																	v1870 = clt_r(v871, splat(v873 as u32));
																	v1871 = bic_r(v24, v1870);
																	v1875 = ld_u32(base_on(&v1870, 0u64.wrapping_add((v1749 as u64))), ix_on(v1870, v871), 4);
																	v1876 = bsl_r(v1871, splat(0u32 as u32), v1875);
																	(v1884, v1885) = (v1876, 1u32);
																	'l534: loop {
																		v1886 = { let v = words1(v1884); let l = words1(splat(v1885 as u32)); let b = bits(&v24); let f = |j: usize| { let s = ((j as u32).wrapping_sub(l[j]) as usize) % 32; if l[j] <= j as u32 && s < 16 && b >> s & 1 != 0 { v[s] } else { v[j] } }; regs1(core::array::from_fn(f)) };
																		v1888 = cge_r(v1663, splat(v1885 as u32));
																		v1889 = bic_r(v24, v1888);
																		v1890 = bsl_r(v1889, v1884, v1886);
																		v1892 = cge_r(v871, splat(v1885 as u32));
																		v1894 = bsl_r(v1892, add_r(v1884, v1890), v1884);
																		v1895 = v1885.wrapping_shl(1u32 as u32);
																		if ((v1895 < 16u32)) {
																			(v1884, v1885) = (v1894, v1895);
																			continue 'l534;
																		} else {
																			v1899 = fla(cx.fp as u64 + 79104, 8);
																			v1900 = sub_r(v1894, v1876);
																			v1902 = { let v = words1(v1900); let l = words1(and_r(v872, splat(15u32 as u32))); let b = bits(&v24); let f = |j: usize| { let s = (l[j] as usize) % 32; if true && s < 16 && b >> s & 1 != 0 { v[s] } else { 0 } }; regs1(core::array::from_fn(f)) };
																			v1903 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 79360)) as *const u32).add(16 * r))));
																			{ let i = words1(iota(0)); stjf_u32(sub_r(add_r(v1902, v1903), v1747), |j| (((cx.fp as u64 + 79104)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
																			v1907 = fla(cx.fp as u64 + 79108, 8);
																			v1908 = { let v = words1(v1894); let l = words1(splat(15u32 as u32)); let b = bits(&v24); let f = |j: usize| { let s = (l[j] as usize) % 32; if true && s < 16 && b >> s & 1 != 0 { v[s] } else { 0 } }; regs1(core::array::from_fn(f)) };
																			{ let i = words1(iota(0)); stjf_u32(v1908, |j| (((cx.fp as u64 + 79108)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
																			break 'b555;
																		}
																	}
																} else {
																	'b547: {
																		if v160 {
																			'b558: {
																				if v160 {
																					if v1687 {
																						(v1930, v1931) = (0u32, 0u32);
																						'l568: loop {
																							v1934 = v1749.wrapping_add((((v1930 as u64)).wrapping_mul(4u64)));
																							v1935 = (((v1934 as u64)) as *const u32).read_unaligned();
																							(((v1934 as u64)) as *mut u32).write_unaligned(v1931);
																							v1937 = v1931.wrapping_add(v1935);
																							if v160 {
																								v1949 = v1930.wrapping_add(1u32);
																								if v160 {
																									if ((v1949 < v873)) {
																										(v1930, v1931) = (v1949, v1937);
																										continue 'l568;
																									} else {
																										v1939 = v1937;
																										break 'b558;
																									}
																								} else {
																									v1939 = v1937;
																									break 'b558;
																								}
																							} else {
																								v1939 = v1937;
																								break 'b558;
																							}
																						}
																					} else {
																						v1939 = 0u32;
																						break 'b558;
																					}
																				} else {
																					v1939 = 0u32;
																					break 'b558;
																				}
																			}
																			(((v1749.wrapping_add((((v873 as u64)).wrapping_mul(4u64))) as u64)) as *mut u32).write_unaligned(v1939);
																			break 'b547;
																		} else {
																			break 'b547;
																		}
																	}
																	v1914 = fla(cx.fp as u64 + 79104, 8);
																	v1918 = ld_u32((0u64.wrapping_add((v1749 as u64))) as *const u8, v872, 4);
																	v1919 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 79360)) as *const u32).add(16 * r))));
																	{ let i = words1(iota(0)); stjf_u32(sub_r(add_r(v1918, v1919), v1747), |j| (((cx.fp as u64 + 79104)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
																	v1923 = fla(cx.fp as u64 + 79108, 8);
																	v1927 = (((v1749.wrapping_add((((v873 as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
																	{ let i = words1(iota(0)); stjf_u32(splat(v1927 as u32), |j| (((cx.fp as u64 + 79108)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
																	break 'b555;
																}
															}
															v1880 = fla(cx.fp as u64 + 79104, 8);
															v1881 = fla(cx.fp as u64 + 80384, 8);
															cpy(at((cx.fp as u64 + 80384), iota(0), 8), at((cx.fp as u64 + 79104), iota(0), 8), &v24, 8);
															break 'b503;
														}
													}
												}
											}
											'b526: {
												v1829 = fla(cx.fp as u64 + 80384, 8);
												v1830 = fla(cx.fp as u64 + 76288, 8);
												cpy(at((cx.fp as u64 + 76288), iota(0), 8), at((cx.fp as u64 + 80384), iota(0), 8), &v24, 8);
												cpy(at((cx.fp as u64 + 76032), iota(0), 8), at((cx.fp as u64 + 76288), iota(0), 8), &v24, 8);
												v1833 = fla(cx.fp as u64 + 76036, 8);
												v1834 = ld_u32(((cx.fp as u64 + 76036)) as *const u8, iota(0), 8);
												v1835 = (((cx.fp as u64 + 76036).wrapping_add(first(&v24) as u64 * 8)) as *const u32).read_unaligned();
												v1836 = v1613.wrapping_add(v1835);
												v1837 = fla(cx.fp as u64 + 75268, 8);
												v1838 = ld_u32(((cx.fp as u64 + 75268)) as *const u8, iota(0), 8);
												v1839 = (((cx.fp as u64 + 75268).wrapping_add(first(&v24) as u64 * 8)) as *const u32).read_unaligned();
												if ((v1839 != 0u32)) {
													v1957 = ld_u32(((cx.fp as u64 + 75268)) as *const u8, iota(0), 8);
													v1958 = (((cx.fp as u64 + 75268).wrapping_add(first(&v24) as u64 * 8)) as *const u32).read_unaligned();
													{ let v: R<1> = splat(v1958.wrapping_sub(1u32) as u32); for r in 0..1 { vst1q_u32((((cx.fp as u64 + 74240)) as *mut u32).add(16 * r), v.0[r]); } }
													break 'b526;
												} else {
													break 'b526;
												}
											}
											v1963 = v1612.wrapping_add(v130);
											if ((v1963 < v1492)) {
												(v1612, v1613) = (v1963, v1836);
												continue 'l391;
											} else {
												v1138 = v1836;
												break 'b255;
											}
										}
									} else {
										v1138 = v1595;
										break 'b255;
									}
								}
							}
						}
					}
					'b284: {
						if v160 {
							v1968 = v59.wrapping_add(0u64);
							v1969 = ieb815fd498de775a(Cx { fp: cx.fp.wrapping_add(67584), ..cx }, v159, v156, 1u32, v1138, 8u32);
							(((v1968 as u64)) as *mut u32).write_unaligned((words1(v1969)[last(&v159)] as u32));
							break 'b284;
						} else {
							break 'b284;
						}
					}
					v1975 = (((v59.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
					if ((v1975 == 4294967295u32)) {
						return;
					} else {
						'b319: {
							v1979 = (((v684 as u64)) as *const u64).read_unaligned();
							v1980 = (v1979 as u32);
							v1981 = (((v244 as u64)) as *const u64).read_unaligned();
							if ((v1981 >= 128u64)) {
								(v1984, v1985) = (1u32, v1981);
								'l318: loop {
									v1986 = v1984.wrapping_add(1u32);
									v1987 = v1985.wrapping_shr(7u64 as u32);
									if ((v1987 >= 128u64)) {
										(v1984, v1985) = (v1986, v1987);
										continue 'l318;
									} else {
										v1990 = v1986;
										break 'b319;
									}
								}
							} else {
								v1990 = 1u32;
								break 'b319;
							}
						}
						'b338: {
							v1991 = 2u32.wrapping_add(v1990);
							v1992 = (v232 != 0u64);
							if v1992 {
								v2000 = v158;
								break 'b338;
							} else {
								v2000 = splat(if v1992 { u32::MAX } else { 0 });
								break 'b338;
							}
						}
						'b356: {
							v2001 = v2000;
							v2002 = any(&v2001);
							if v2002 {
								(((v232.wrapping_add(((v1975 as u64))) as u64)) as *mut u8).write_unaligned(1u8);
								v2009 = v232.wrapping_add(((v1975.wrapping_add(1u32) as u64)));
								(((v2009 as u64)) as *mut u8).write_unaligned(((v1980 as u8)));
								v2012 = v1975.wrapping_add(2u32);
								v2013 = (((v244 as u64)) as *const u64).read_unaligned();
								v2014 = if11fbbc777158c4f(Cx { fp: cx.fp.wrapping_add(72192), ..cx }, v2001, v232, v2012, v2013);
								break 'b356;
							} else {
								break 'b356;
							}
						}
						'b383: {
							if v1992 {
								(v2022, v2023) = (v24, v129);
								'l382: loop {
									v2024 = any(&v2022);
									if v2024 {
										v2027 = clt_r(v2023, splat(256u32 as u32));
										v2028 = and_r(v2022, v2027);
										v2029 = any(&v2028);
										if v2029 {
											v2032 = v1975.wrapping_add(v1991);
											v2033 = add_r(splat(v2032 as u32), v2023);
											v2035 = add64(splat64(v232 as u64), cat_w(v2033, R([vdupq_n_u32(0); 1])));
											v2036 = v244.wrapping_add(80u64);
											v2039 = ld_u8((0u64.wrapping_add((v2036 as u64))) as *const u8, ix_on(v2028, v2023), 1);
											{ let i = words1(v2033); stj_u8(v2028, v2039, |j| ((0u64.wrapping_add((v232 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
											if v2029 {
												v2044 = bsl_r(v2028, add_r(v2023, splat(v130 as u32)), v2023);
												(v2022, v2023) = (v2028, v2044);
												continue 'l382;
											} else {
												break 'b383;
											}
										} else {
											break 'b383;
										}
									} else {
										break 'b383;
									}
								}
							} else {
								break 'b383;
							}
						}
						v2020 = v1991.wrapping_add(256u32);
						(v2047, v2048) = (0u32, v2020);
						'l394: loop {
							'b415: {
								v2049 = add_r(splat(v2047 as u32), v129);
								v2050 = clt_r(v2049, splat(256u32 as u32));
								v2051 = v2050;
								v2052 = bic_r(v24, v2051);
								v2053 = any(&v2051);
								if v2053 {
									v2055 = v244.wrapping_add(336u64);
									v2059 = ld_u32((0u64.wrapping_add((v2055 as u64))) as *const u8, ix_on(v2051, v2049), 4);
									v2060 = sx64(v2059);
									v2061 = shl64(v2060, ((1i64 as i64) as u32) % 64);
									v2064 = eor_r(v2061, sar64(v2060, ((63i64 as i64) as u32) % 64));
									v2067 = v2064;
									break 'b415;
								} else {
									v2067 = splat64(v78 as u64);
									break 'b415;
								}
							}
							'b432: {
								v2068 = bsl_w(v2052, splat64(0u64 as u64), v2067);
								if v2053 {
									(v2075, v2076, v2077) = (v2051, v2068, splat(1u32 as u32));
									'l431: loop {
										v2078 = any(&v2075);
										if v2078 {
											v2081 = ge64(v2076, splat64(128u64 as u64));
											v2082 = and_r(v2075, v2081);
											v2083 = any(&v2082);
											if v2083 {
												v2087 = bsl_r(v2082, add_r(v2077, splat(1u32 as u32)), v2077);
												if v2083 {
													v2091 = bsl_w(v2082, shr64(v2076, (7u64 as u32) % 64), v2076);
													(v2075, v2076, v2077) = (v2082, v2091, v2087);
													continue 'l431;
												} else {
													v2072 = v2087;
													break 'b432;
												}
											} else {
												v2072 = v2077;
												break 'b432;
											}
										} else {
											v2072 = v2077;
											break 'b432;
										}
									}
								} else {
									v2072 = splat(v68 as u32);
									break 'b432;
								}
							}
							'b467: {
								v2073 = bsl_r(v2052, splat(0u32 as u32), v2072);
								if v874 {
									{ let v: R<1> = splat(0u32 as u32); for r in 0..1 { vst1q_u32((((cx.fp as u64 + 74240)) as *mut u32).add(16 * r), v.0[r]); } }
									v2095 = v366;
									(v2098, v2099) = (v2073, 1u32);
									'l448: loop {
										v2100 = { let v = words1(v2098); let l = words1(splat(v2099 as u32)); let b = bits(&v24); let f = |j: usize| { let s = ((j as u32).wrapping_sub(l[j]) as usize) % 32; if l[j] <= j as u32 && s < 16 && b >> s & 1 != 0 { v[s] } else { v[j] } }; regs1(core::array::from_fn(f)) };
										v2101 = iota(cx.lid0 % 32);
										v2103 = cge_r(v2101, splat(v2099 as u32));
										v2104 = bic_r(v24, v2103);
										v2105 = bsl_r(v2104, v2098, v2100);
										v2107 = cge_r(v871, splat(v2099 as u32));
										v2109 = bsl_r(v2107, add_r(v2098, v2105), v2098);
										v2110 = v2099.wrapping_shl(1u32 as u32);
										if ((v2110 < 16u32)) {
											(v2098, v2099) = (v2109, v2110);
											continue 'l448;
										} else {
											v2114 = v2095;
											v2115 = { let v = words1(v2109); let l = words1(splat(15u32 as u32)); let b = bits(&v24); let f = |j: usize| { let s = (l[j] as usize) % 32; if true && s < 16 && b >> s & 1 != 0 { v[s] } else { 0 } }; regs1(core::array::from_fn(f)) };
											{ let v: R<1> = v2115; for r in 0..1 { vst1q_u32((((cx.fp as u64 + 74240)) as *mut u32).add(16 * r), v.0[r]); } }
											v2117 = fla(cx.fp as u64 + 73984, 8);
											{ let i = words1(iota(0)); stjf_u32(sub_r(v2109, v2073), |j| (((cx.fp as u64 + 73984)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
											v2120 = fla(cx.fp as u64 + 73988, 8);
											v2121 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 74240)) as *const u32).add(16 * r))));
											v2122 = (((cx.fp as u64 + 74240).wrapping_add(first(&v24) as u64 * 4)) as *const u32).read_unaligned();
											{ let i = words1(iota(0)); stjf_u32(splat(v2122 as u32), |j| (((cx.fp as u64 + 73988)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
											cpy(at((cx.fp as u64 + 75264), iota(0), 8), at((cx.fp as u64 + 73984), iota(0), 8), &v24, 8);
											break 'b467;
										}
									}
								} else {
									(v2129, v2130) = (v2073, 1u32);
									'l449: loop {
										v2131 = { let v = words1(v2129); let l = words1(splat(v2130 as u32)); let b = bits(&v24); let f = |j: usize| { let s = ((j as u32).wrapping_sub(l[j]) as usize) % 32; if l[j] <= j as u32 && s < 16 && b >> s & 1 != 0 { v[s] } else { v[j] } }; regs1(core::array::from_fn(f)) };
										v2132 = iota(cx.lid0 % 32);
										v2134 = cge_r(v2132, splat(v2130 as u32));
										v2135 = bic_r(v24, v2134);
										v2136 = bsl_r(v2135, v2129, v2131);
										v2138 = cge_r(v871, splat(v2130 as u32));
										v2140 = bsl_r(v2138, add_r(v2129, v2136), v2129);
										v2141 = v2130.wrapping_shl(1u32 as u32);
										if ((v2141 < 16u32)) {
											(v2129, v2130) = (v2140, v2141);
											continue 'l449;
										} else {
											'b480: {
												{ let v: R<1> = v2140; for r in 0..1 { vst1q_u32((((cx.fp as u64 + 74240)) as *mut u32).add(16 * r), v.0[r]); } }
												v2147 = ceq_r(v871, splat(15u32 as u32));
												v2148 = any(&v2147);
												if v2148 {
													v2152 = add64(splat64(v58 as u64), mul64(cat_w(v872, R([vdupq_n_u32(0); 1])), splat64(4u64 as u64)));
													v2153 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 74240)) as *const u32).add(16 * r))));
													{ let i = words1(v872); stj_u32(v2147, v2153, |j| ((0u64.wrapping_add((v58 as u64))).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
													break 'b480;
												} else {
													break 'b480;
												}
											}
											'b520: {
												if ((v873 <= 16u32)) {
													v2161 = clt_r(v871, splat(v873 as u32));
													v2162 = bic_r(v24, v2161);
													v2166 = ld_u32(base_on(&v2161, 0u64.wrapping_add((v58 as u64))), ix_on(v2161, v871), 4);
													v2167 = bsl_r(v2162, splat(0u32 as u32), v2166);
													(v2174, v2175) = (v2167, 1u32);
													'l498: loop {
														v2176 = { let v = words1(v2174); let l = words1(splat(v2175 as u32)); let b = bits(&v24); let f = |j: usize| { let s = ((j as u32).wrapping_sub(l[j]) as usize) % 32; if l[j] <= j as u32 && s < 16 && b >> s & 1 != 0 { v[s] } else { v[j] } }; regs1(core::array::from_fn(f)) };
														v2178 = cge_r(v2132, splat(v2175 as u32));
														v2179 = bic_r(v24, v2178);
														v2180 = bsl_r(v2179, v2174, v2176);
														v2182 = cge_r(v871, splat(v2175 as u32));
														v2184 = bsl_r(v2182, add_r(v2174, v2180), v2174);
														v2185 = v2175.wrapping_shl(1u32 as u32);
														if ((v2185 < 16u32)) {
															(v2174, v2175) = (v2184, v2185);
															continue 'l498;
														} else {
															v2189 = fla(cx.fp as u64 + 73984, 8);
															v2190 = sub_r(v2184, v2167);
															v2192 = { let v = words1(v2190); let l = words1(and_r(v872, splat(15u32 as u32))); let b = bits(&v24); let f = |j: usize| { let s = (l[j] as usize) % 32; if true && s < 16 && b >> s & 1 != 0 { v[s] } else { 0 } }; regs1(core::array::from_fn(f)) };
															v2193 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 74240)) as *const u32).add(16 * r))));
															{ let i = words1(iota(0)); stjf_u32(sub_r(add_r(v2192, v2193), v2073), |j| (((cx.fp as u64 + 73984)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
															v2197 = fla(cx.fp as u64 + 73988, 8);
															v2198 = { let v = words1(v2184); let l = words1(splat(15u32 as u32)); let b = bits(&v24); let f = |j: usize| { let s = (l[j] as usize) % 32; if true && s < 16 && b >> s & 1 != 0 { v[s] } else { 0 } }; regs1(core::array::from_fn(f)) };
															{ let i = words1(iota(0)); stjf_u32(v2198, |j| (((cx.fp as u64 + 73988)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
															break 'b520;
														}
													}
												} else {
													'b511: {
														if v160 {
															'b523: {
																if v160 {
																	if ((0u32 < v873)) {
																		(v2220, v2221) = (0u32, 0u32);
																		'l531: loop {
																			v2224 = v58.wrapping_add((((v2220 as u64)).wrapping_mul(4u64)));
																			v2225 = (((v2224 as u64)) as *const u32).read_unaligned();
																			(((v2224 as u64)) as *mut u32).write_unaligned(v2221);
																			v2227 = v2221.wrapping_add(v2225);
																			if v160 {
																				v2240 = v2220.wrapping_add(1u32);
																				if v160 {
																					if ((v2240 < v873)) {
																						(v2220, v2221) = (v2240, v2227);
																						continue 'l531;
																					} else {
																						v2229 = v2227;
																						break 'b523;
																					}
																				} else {
																					v2229 = v2227;
																					break 'b523;
																				}
																			} else {
																				v2229 = v2227;
																				break 'b523;
																			}
																		}
																	} else {
																		v2229 = 0u32;
																		break 'b523;
																	}
																} else {
																	v2229 = 0u32;
																	break 'b523;
																}
															}
															(((v58.wrapping_add((((v873 as u64)).wrapping_mul(4u64))) as u64)) as *mut u32).write_unaligned(v2229);
															break 'b511;
														} else {
															break 'b511;
														}
													}
													v2204 = fla(cx.fp as u64 + 73984, 8);
													v2208 = ld_u32((0u64.wrapping_add((v58 as u64))) as *const u8, v872, 4);
													v2209 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 74240)) as *const u32).add(16 * r))));
													{ let i = words1(iota(0)); stjf_u32(sub_r(add_r(v2208, v2209), v2073), |j| (((cx.fp as u64 + 73984)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
													v2213 = fla(cx.fp as u64 + 73988, 8);
													v2217 = (((v58.wrapping_add((((v873 as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
													{ let i = words1(iota(0)); stjf_u32(splat(v2217 as u32), |j| (((cx.fp as u64 + 73988)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
													break 'b520;
												}
											}
											v2171 = fla(cx.fp as u64 + 73984, 8);
											cpy(at((cx.fp as u64 + 75264), iota(0), 8), at((cx.fp as u64 + 73984), iota(0), 8), &v24, 8);
											break 'b467;
										}
									}
								}
							}
							'b486: {
								cpy(at((cx.fp as u64 + 70656), iota(0), 8), at((cx.fp as u64 + 75264), iota(0), 8), &v24, 8);
								cpy(at((cx.fp as u64 + 70400), iota(0), 8), at((cx.fp as u64 + 70656), iota(0), 8), &v24, 8);
								if v1992 {
									v2250 = v2050;
									break 'b486;
								} else {
									v2250 = splat(if v1992 { u32::MAX } else { 0 });
									break 'b486;
								}
							}
							'b506: {
								v2251 = v2250;
								v2252 = any(&v2251);
								if v2252 {
									v2254 = v1975.wrapping_add(v2048);
									v2255 = ld_u32(((cx.fp as u64 + 70400)) as *const u8, iota(0), 8);
									v2257 = id397dd8b37ce2fb2(Cx { fp: cx.fp.wrapping_add(72192), ..cx }, v2251, v232, add_r(splat(v2254 as u32), v2255), v2068);
									break 'b506;
								} else {
									break 'b506;
								}
							}
							v2260 = ld_u32(((cx.fp as u64 + 70404)) as *const u8, iota(0), 8);
							v2261 = (((cx.fp as u64 + 70404).wrapping_add(first(&v24) as u64 * 8)) as *const u32).read_unaligned();
							v2262 = v2048.wrapping_add(v2261);
							v2263 = v2047.wrapping_add(v130);
							if ((v2263 < 256u32)) {
								(v2047, v2048) = (v2263, v2262);
								continue 'l394;
							} else {
								'b613: {
									if ((v1980 == 0u32)) {
										'b549: {
											v2270 = (((v244.wrapping_add(16u64) as u64)) as *const u64).read_unaligned();
											v2271 = (v2270 as u32);
											v2272 = (v2271 as u64);
											if ((v2272 >= 128u64)) {
												v2277 = v2272;
												'l548: loop {
													v2278 = v2277.wrapping_shr(7u64 as u32);
													if ((v2278 >= 128u64)) {
														v2277 = v2278;
														continue 'l548;
													} else {
														break 'b549;
													}
												}
											} else {
												break 'b549;
											}
										}
										'b570: {
											v2281 = (0u32 < v2271);
											if v2281 {
												v2287 = 0u32;
												'l569: loop {
													'b590: {
														v2288 = v244.wrapping_add(1360u64);
														v2291 = v2288.wrapping_add((((v2287 as u64)).wrapping_mul(16u64)));
														v2293 = (((v2291.wrapping_add(0u64) as u64)) as *const i64).read_unaligned();
														v2295 = (((v2293 as u64)) as i64);
														v2296 = v2295.wrapping_shl((1i64 as i64) as u32);
														v2299 = (((v2296 ^ v2295.wrapping_shr((63i64 as i64) as u32))) as u64);
														if ((v2299 >= 128u64)) {
															v2305 = v2299;
															'l589: loop {
																v2306 = v2305.wrapping_shr(7u64 as u32);
																if ((v2306 >= 128u64)) {
																	v2305 = v2306;
																	continue 'l589;
																} else {
																	break 'b590;
																}
															}
														} else {
															break 'b590;
														}
													}
													'b610: {
														v2310 = (((v2291.wrapping_add(8u64) as u64)) as *const i64).read_unaligned();
														v2311 = (v2310 as u64);
														if ((v2311 >= 128u64)) {
															v2318 = v2311;
															'l609: loop {
																v2319 = v2318.wrapping_shr(7u64 as u32);
																if ((v2319 >= 128u64)) {
																	v2318 = v2319;
																	continue 'l609;
																} else {
																	break 'b610;
																}
															}
														} else {
															break 'b610;
														}
													}
													v2326 = v2287.wrapping_add(1u32);
													if ((v2326 < v2271)) {
														v2287 = v2326;
														continue 'l569;
													} else {
														break 'b570;
													}
												}
											} else {
												break 'b570;
											}
										}
										'b591: {
											if v1992 {
												v2333 = v158;
												break 'b591;
											} else {
												v2333 = splat(if v1992 { u32::MAX } else { 0 });
												break 'b591;
											}
										}
										v2334 = v2333;
										v2335 = any(&v2334);
										if v2335 {
											v2338 = if11fbbc777158c4f(Cx { fp: cx.fp.wrapping_add(72192), ..cx }, v2334, v232, v1975.wrapping_add(v2262), v2272);
											if v2335 {
												if v2281 {
													(v2341, v2342) = (v2338, 0u32);
													'l635: loop {
														v2343 = v244.wrapping_add(1360u64);
														v2346 = v2343.wrapping_add((((v2342 as u64)).wrapping_mul(16u64)));
														v2348 = (((v2346.wrapping_add(0u64) as u64)) as *const i64).read_unaligned();
														v2350 = (((v2348 as u64)) as i64);
														v2351 = v2350.wrapping_shl((1i64 as i64) as u32);
														v2355 = if11fbbc777158c4f(Cx { fp: cx.fp.wrapping_add(72192), ..cx }, v2334, v232, v2341, ((((v2351 ^ v2350.wrapping_shr((63i64 as i64) as u32))) as u64)));
														v2357 = (((v2346.wrapping_add(8u64) as u64)) as *const i64).read_unaligned();
														v2359 = if11fbbc777158c4f(Cx { fp: cx.fp.wrapping_add(72192), ..cx }, v2334, v232, v2355, ((v2357 as u64)));
														if v2335 {
															v2365 = v2342.wrapping_add(1u32);
															if v2335 {
																if ((v2365 < v2271)) {
																	(v2341, v2342) = (v2359, v2365);
																	continue 'l635;
																} else {
																	break 'b613;
																}
															} else {
																break 'b613;
															}
														} else {
															break 'b613;
														}
													}
												} else {
													break 'b613;
												}
											} else {
												break 'b613;
											}
										} else {
											break 'b613;
										}
									} else {
										if ((v1980 == 2u32)) {
											v2375 = (((v244.wrapping_add(48u64) as u64)) as *const u64).read_unaligned();
											v2376 = (v2375 as u32);
											(v2380, v2381, v2382) = (v24, v129, splat(0u32 as u32));
											'l550: loop {
												'b573: {
													v2383 = any(&v2380);
													if v2383 {
														v2388 = clt_r(v2381, splat(v2376 as u32));
														v2389 = and_r(v2380, v2388);
														v2390 = any(&v2389);
														if v2390 {
															v2393 = v244.wrapping_add(18768u64);
															v2396 = add64(splat64(v2393 as u64), mul64(cat_w(v2381, R([vdupq_n_u32(0); 1])), splat64(16u64 as u64)));
															v2398 = ld_u64((0u64.wrapping_add((v2393 as u64)).wrapping_add(0u64)) as *const u8, ix_on(v2389, v2381), 16);
															v2399 = ne64(v2398, splat64((-1i64 as i64) as u64));
															v2400 = v2399;
															v2401 = and_r(v2389, v2400);
															v2403 = ld_u64(base_on(&v2401, 0u64.wrapping_add((v2393 as u64)).wrapping_add(8u64)), ix_on(v2401, v2381), 16);
															v2406 = and_r(v2399, lt64s(splat64((0i64 as i64) as u64), v2403));
															v2407 = bic_r(v2389, v2406);
															v2410 = bsl_r(v2389, add_r(v2382, bsl_r(v2407, splat(0u32 as u32), splat(1u32 as u32))), v2382);
															if v2390 {
																v2414 = bsl_r(v2389, add_r(v2381, splat(v130 as u32)), v2381);
																(v2380, v2381, v2382) = (v2389, v2414, v2410);
																continue 'l550;
															} else {
																v2385 = v2410;
																break 'b573;
															}
														} else {
															v2385 = v2382;
															break 'b573;
														}
													} else {
														v2385 = v2382;
														break 'b573;
													}
												}
												'b592: {
													if v874 {
														v2417 = { let v = words1(v2385); let b = bits(&v24); let mut r: Option<u32> = None; for j in 0..16 { if b >> j & 1 != 0 { let x = (v[j] as u32); r = Some(match r { Some(a) => a.wrapping_add(x), None => x }); } } r.unwrap_or(0u32) };
														v2424 = v2417;
														break 'b592;
													} else {
														'b606: {
															v2419 = { let v = words1(v2385); let b = bits(&v24); let mut r: Option<u32> = None; for j in 0..16 { if b >> j & 1 != 0 { let x = (v[j] as u32); r = Some(match r { Some(a) => a.wrapping_add(x), None => x }); } } r.unwrap_or(0u32) };
															v2421 = ceq_r(v871, splat(0u32 as u32));
															v2422 = any(&v2421);
															if v2422 {
																{ let i = words1(v872); stj_u32(v2421, splat(v2419 as u32), |j| ((0u64.wrapping_add((v58 as u64))).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
																break 'b606;
															} else {
																break 'b606;
															}
														}
														{ let v: R<1> = splat(0u32 as u32); for r in 0..1 { vst1q_u32((((cx.fp as u64 + 74240)) as *mut u32).add(16 * r), v.0[r]); } }
														(v2435, v2436) = (v24, v871);
														'l615: loop {
															'b639: {
																v2437 = any(&v2435);
																if v2437 {
																	v2444 = clt_r(v2436, splat(v873 as u32));
																	v2445 = and_r(v2435, v2444);
																	v2446 = any(&v2445);
																	if v2446 {
																		v2452 = ld_u32((0u64.wrapping_add((v58 as u64))) as *const u8, ix_on(v2445, v2436), 4);
																		v2453 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 74240)) as *const u32).add(16 * r))));
																		{ let i = words1(iota(0)); stj_u32(v2445, add_r(v2453, v2452), |j| (((cx.fp as u64 + 74240)).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
																		if v2446 {
																			v2459 = bsl_r(v2445, add_r(v2436, splat(16u32 as u32)), v2436);
																			(v2435, v2436) = (v2445, v2459);
																			continue 'l615;
																		} else {
																			break 'b639;
																		}
																	} else {
																		break 'b639;
																	}
																} else {
																	break 'b639;
																}
															}
															v2439 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 74240)) as *const u32).add(16 * r))));
															v2440 = { let v = words1(v2439); let b = bits(&v24); let mut r: Option<u32> = None; for j in 0..16 { if b >> j & 1 != 0 { let x = (v[j] as u32); r = Some(match r { Some(a) => a.wrapping_add(x), None => x }); } } r.unwrap_or(0u32) };
															v2424 = v2440;
															break 'b592;
														}
													}
												}
												'b614: {
													if v1992 {
														v2464 = v158;
														break 'b614;
													} else {
														v2464 = splat(if v1992 { u32::MAX } else { 0 });
														break 'b614;
													}
												}
												'b636: {
													v2465 = v2464;
													v2466 = any(&v2465);
													if v2466 {
														v2468 = v1975.wrapping_add(v2262);
														v2470 = if11fbbc777158c4f(Cx { fp: cx.fp.wrapping_add(72192), ..cx }, v2465, v232, v2468, ((v2424 as u64)));
														break 'b636;
													} else {
														break 'b636;
													}
												}
												'b655: {
													v2473 = (v2424 as u64);
													if ((v2473 >= 128u64)) {
														(v2476, v2477) = (1u32, v2473);
														'l654: loop {
															v2478 = v2476.wrapping_add(1u32);
															v2479 = v2477.wrapping_shr(7u64 as u32);
															if ((v2479 >= 128u64)) {
																(v2476, v2477) = (v2478, v2479);
																continue 'l654;
															} else {
																v2482 = v2478;
																break 'b655;
															}
														}
													} else {
														v2482 = 1u32;
														break 'b655;
													}
												}
												v2483 = v2262.wrapping_add(v2482);
												if ((0u32 < v2376)) {
													(v2490, v2491) = (0u32, v2483);
													'l668: loop {
														'b682: {
															v2492 = add_r(splat(v2490 as u32), v129);
															v2493 = clt_r(v2492, splat(v2376 as u32));
															v2494 = v2493;
															v2495 = v244.wrapping_add(18768u64);
															v2498 = add64(splat64(v2495 as u64), mul64(cat_w(v2492, R([vdupq_n_u32(0); 1])), splat64(16u64 as u64)));
															v2499 = add64(v2498, splat64(0u64 as u64));
															v2500 = ld_u64(base_on(&v2494, 0u64.wrapping_add((v2495 as u64)).wrapping_add(0u64)), ix_on(v2494, v2492), 16);
															v2502 = and_r(v2493, ne64(v2500, splat64((-1i64 as i64) as u64)));
															v2503 = v2502;
															v2504 = add64(v2498, splat64(8u64 as u64));
															v2505 = ld_u64(base_on(&v2503, 0u64.wrapping_add((v2495 as u64)).wrapping_add(8u64)), ix_on(v2503, v2492), 16);
															v2507 = and_r(v2502, lt64s(splat64((0i64 as i64) as u64), v2505));
															v2508 = fla(cx.fp as u64 + 70912, 8);
															v2509 = v2507;
															v2510 = bic_r(v24, v2509);
															v2511 = any(&v2509);
															if v2511 {
																v2515 = ld_u64((0u64.wrapping_add((v2495 as u64)).wrapping_add(0u64)) as *const u8, ix_on(v2509, v2492), 16);
																v2516 = v2515;
																(v2522, v2523, v2524) = (v2509, v2516, splat(1u32 as u32));
																'l681: loop {
																	'b695: {
																		v2525 = any(&v2522);
																		if v2525 {
																			v2532 = ge64(v2523, splat64(128u64 as u64));
																			v2533 = and_r(v2522, v2532);
																			v2534 = any(&v2533);
																			if v2534 {
																				v2538 = bsl_r(v2533, add_r(v2524, splat(1u32 as u32)), v2524);
																				if v2534 {
																					v2542 = bsl_w(v2533, shr64(v2523, (7u64 as u32) % 64), v2523);
																					(v2522, v2523, v2524) = (v2533, v2542, v2538);
																					continue 'l681;
																				} else {
																					v2527 = v2538;
																					break 'b695;
																				}
																			} else {
																				v2527 = v2524;
																				break 'b695;
																			}
																		} else {
																			v2527 = v2524;
																			break 'b695;
																		}
																	}
																	v2528 = ld_u64((0u64.wrapping_add((v2495 as u64)).wrapping_add(8u64)) as *const u8, ix_on(v2509, v2492), 16);
																	v2529 = v2528;
																	(v2545, v2546, v2547) = (v2509, v2529, splat(1u32 as u32));
																	'l703: loop {
																		'b721: {
																			v2548 = any(&v2545);
																			if v2548 {
																				v2554 = ge64(v2546, splat64(128u64 as u64));
																				v2555 = and_r(v2545, v2554);
																				v2556 = any(&v2555);
																				if v2556 {
																					v2560 = bsl_r(v2555, add_r(v2547, splat(1u32 as u32)), v2547);
																					if v2556 {
																						v2564 = bsl_w(v2555, shr64(v2546, (7u64 as u32) % 64), v2546);
																						(v2545, v2546, v2547) = (v2555, v2564, v2560);
																						continue 'l703;
																					} else {
																						v2550 = v2560;
																						break 'b721;
																					}
																				} else {
																					v2550 = v2547;
																					break 'b721;
																				}
																			} else {
																				v2550 = v2547;
																				break 'b721;
																			}
																		}
																		v2551 = add_r(v2527, v2550);
																		v2519 = v2551;
																		break 'b682;
																	}
																}
															} else {
																v2519 = splat(v68 as u32);
																break 'b682;
															}
														}
														'b713: {
															v2520 = bsl_r(v2510, splat(0u32 as u32), v2519);
															if v874 {
																{ let v: R<1> = splat(0u32 as u32); for r in 0..1 { vst1q_u32((((cx.fp as u64 + 74240)) as *mut u32).add(16 * r), v.0[r]); } }
																v2568 = v366;
																(v2571, v2572) = (v2520, 1u32);
																'l696: loop {
																	v2573 = { let v = words1(v2571); let l = words1(splat(v2572 as u32)); let b = bits(&v24); let f = |j: usize| { let s = ((j as u32).wrapping_sub(l[j]) as usize) % 32; if l[j] <= j as u32 && s < 16 && b >> s & 1 != 0 { v[s] } else { v[j] } }; regs1(core::array::from_fn(f)) };
																	v2574 = iota(cx.lid0 % 32);
																	v2576 = cge_r(v2574, splat(v2572 as u32));
																	v2577 = bic_r(v24, v2576);
																	v2578 = bsl_r(v2577, v2571, v2573);
																	v2580 = cge_r(v871, splat(v2572 as u32));
																	v2582 = bsl_r(v2580, add_r(v2571, v2578), v2571);
																	v2583 = v2572.wrapping_shl(1u32 as u32);
																	if ((v2583 < 16u32)) {
																		(v2571, v2572) = (v2582, v2583);
																		continue 'l696;
																	} else {
																		v2587 = v2568;
																		v2588 = { let v = words1(v2582); let l = words1(splat(15u32 as u32)); let b = bits(&v24); let f = |j: usize| { let s = (l[j] as usize) % 32; if true && s < 16 && b >> s & 1 != 0 { v[s] } else { 0 } }; regs1(core::array::from_fn(f)) };
																		{ let v: R<1> = v2588; for r in 0..1 { vst1q_u32((((cx.fp as u64 + 74240)) as *mut u32).add(16 * r), v.0[r]); } }
																		v2590 = fla(cx.fp as u64 + 73984, 8);
																		{ let i = words1(iota(0)); stjf_u32(sub_r(v2582, v2520), |j| (((cx.fp as u64 + 73984)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
																		v2593 = fla(cx.fp as u64 + 73988, 8);
																		v2594 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 74240)) as *const u32).add(16 * r))));
																		v2595 = (((cx.fp as u64 + 74240).wrapping_add(first(&v24) as u64 * 4)) as *const u32).read_unaligned();
																		{ let i = words1(iota(0)); stjf_u32(splat(v2595 as u32), |j| (((cx.fp as u64 + 73988)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
																		cpy(at((cx.fp as u64 + 75264), iota(0), 8), at((cx.fp as u64 + 73984), iota(0), 8), &v24, 8);
																		break 'b713;
																	}
																}
															} else {
																(v2603, v2604) = (v2520, 1u32);
																'l697: loop {
																	v2605 = { let v = words1(v2603); let l = words1(splat(v2604 as u32)); let b = bits(&v24); let f = |j: usize| { let s = ((j as u32).wrapping_sub(l[j]) as usize) % 32; if l[j] <= j as u32 && s < 16 && b >> s & 1 != 0 { v[s] } else { v[j] } }; regs1(core::array::from_fn(f)) };
																	v2606 = iota(cx.lid0 % 32);
																	v2608 = cge_r(v2606, splat(v2604 as u32));
																	v2609 = bic_r(v24, v2608);
																	v2610 = bsl_r(v2609, v2603, v2605);
																	v2612 = cge_r(v871, splat(v2604 as u32));
																	v2614 = bsl_r(v2612, add_r(v2603, v2610), v2603);
																	v2615 = v2604.wrapping_shl(1u32 as u32);
																	if ((v2615 < 16u32)) {
																		(v2603, v2604) = (v2614, v2615);
																		continue 'l697;
																	} else {
																		'b724: {
																			{ let v: R<1> = v2614; for r in 0..1 { vst1q_u32((((cx.fp as u64 + 74240)) as *mut u32).add(16 * r), v.0[r]); } }
																			v2621 = ceq_r(v871, splat(15u32 as u32));
																			v2622 = any(&v2621);
																			if v2622 {
																				v2626 = add64(splat64(v58 as u64), mul64(cat_w(v872, R([vdupq_n_u32(0); 1])), splat64(4u64 as u64)));
																				v2627 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 74240)) as *const u32).add(16 * r))));
																				{ let i = words1(v872); stj_u32(v2621, v2627, |j| ((0u64.wrapping_add((v58 as u64))).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
																				break 'b724;
																			} else {
																				break 'b724;
																			}
																		}
																		'b752: {
																			if ((v873 <= 16u32)) {
																				v2635 = clt_r(v871, splat(v873 as u32));
																				v2636 = bic_r(v24, v2635);
																				v2640 = ld_u32(base_on(&v2635, 0u64.wrapping_add((v58 as u64))), ix_on(v2635, v871), 4);
																				v2641 = bsl_r(v2636, splat(0u32 as u32), v2640);
																				(v2648, v2649) = (v2641, 1u32);
																				'l736: loop {
																					v2650 = { let v = words1(v2648); let l = words1(splat(v2649 as u32)); let b = bits(&v24); let f = |j: usize| { let s = ((j as u32).wrapping_sub(l[j]) as usize) % 32; if l[j] <= j as u32 && s < 16 && b >> s & 1 != 0 { v[s] } else { v[j] } }; regs1(core::array::from_fn(f)) };
																					v2652 = cge_r(v2606, splat(v2649 as u32));
																					v2653 = bic_r(v24, v2652);
																					v2654 = bsl_r(v2653, v2648, v2650);
																					v2656 = cge_r(v871, splat(v2649 as u32));
																					v2658 = bsl_r(v2656, add_r(v2648, v2654), v2648);
																					v2659 = v2649.wrapping_shl(1u32 as u32);
																					if ((v2659 < 16u32)) {
																						(v2648, v2649) = (v2658, v2659);
																						continue 'l736;
																					} else {
																						v2663 = fla(cx.fp as u64 + 73984, 8);
																						v2664 = sub_r(v2658, v2641);
																						v2666 = { let v = words1(v2664); let l = words1(and_r(v872, splat(15u32 as u32))); let b = bits(&v24); let f = |j: usize| { let s = (l[j] as usize) % 32; if true && s < 16 && b >> s & 1 != 0 { v[s] } else { 0 } }; regs1(core::array::from_fn(f)) };
																						v2667 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 74240)) as *const u32).add(16 * r))));
																						{ let i = words1(iota(0)); stjf_u32(sub_r(add_r(v2666, v2667), v2520), |j| (((cx.fp as u64 + 73984)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
																						v2671 = fla(cx.fp as u64 + 73988, 8);
																						v2672 = { let v = words1(v2658); let l = words1(splat(15u32 as u32)); let b = bits(&v24); let f = |j: usize| { let s = (l[j] as usize) % 32; if true && s < 16 && b >> s & 1 != 0 { v[s] } else { 0 } }; regs1(core::array::from_fn(f)) };
																						{ let i = words1(iota(0)); stjf_u32(v2672, |j| (((cx.fp as u64 + 73988)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
																						break 'b752;
																					}
																				}
																			} else {
																				'b748: {
																					if v160 {
																						'b755: {
																							if v160 {
																								if ((0u32 < v873)) {
																									(v2694, v2695) = (0u32, 0u32);
																									'l758: loop {
																										v2698 = v58.wrapping_add((((v2694 as u64)).wrapping_mul(4u64)));
																										v2699 = (((v2698 as u64)) as *const u32).read_unaligned();
																										(((v2698 as u64)) as *mut u32).write_unaligned(v2695);
																										v2701 = v2695.wrapping_add(v2699);
																										if v160 {
																											v2714 = v2694.wrapping_add(1u32);
																											if v160 {
																												if ((v2714 < v873)) {
																													(v2694, v2695) = (v2714, v2701);
																													continue 'l758;
																												} else {
																													v2703 = v2701;
																													break 'b755;
																												}
																											} else {
																												v2703 = v2701;
																												break 'b755;
																											}
																										} else {
																											v2703 = v2701;
																											break 'b755;
																										}
																									}
																								} else {
																									v2703 = 0u32;
																									break 'b755;
																								}
																							} else {
																								v2703 = 0u32;
																								break 'b755;
																							}
																						}
																						(((v58.wrapping_add((((v873 as u64)).wrapping_mul(4u64))) as u64)) as *mut u32).write_unaligned(v2703);
																						break 'b748;
																					} else {
																						break 'b748;
																					}
																				}
																				v2678 = fla(cx.fp as u64 + 73984, 8);
																				v2682 = ld_u32((0u64.wrapping_add((v58 as u64))) as *const u8, v872, 4);
																				v2683 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 74240)) as *const u32).add(16 * r))));
																				{ let i = words1(iota(0)); stjf_u32(sub_r(add_r(v2682, v2683), v2520), |j| (((cx.fp as u64 + 73984)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
																				v2687 = fla(cx.fp as u64 + 73988, 8);
																				v2691 = (((v58.wrapping_add((((v873 as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
																				{ let i = words1(iota(0)); stjf_u32(splat(v2691 as u32), |j| (((cx.fp as u64 + 73988)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
																				break 'b752;
																			}
																		}
																		v2645 = fla(cx.fp as u64 + 73984, 8);
																		cpy(at((cx.fp as u64 + 75264), iota(0), 8), at((cx.fp as u64 + 73984), iota(0), 8), &v24, 8);
																		break 'b713;
																	}
																}
															}
														}
														'b729: {
															v2599 = fla(cx.fp as u64 + 71168, 8);
															cpy(at((cx.fp as u64 + 71168), iota(0), 8), at((cx.fp as u64 + 75264), iota(0), 8), &v24, 8);
															cpy(at((cx.fp as u64 + 70912), iota(0), 8), at((cx.fp as u64 + 71168), iota(0), 8), &v24, 8);
															if v1992 {
																v2724 = v2507;
																break 'b729;
															} else {
																v2724 = splat(if v1992 { u32::MAX } else { 0 });
																break 'b729;
															}
														}
														'b743: {
															v2725 = v2724;
															v2726 = any(&v2725);
															if v2726 {
																v2728 = v1975.wrapping_add(v2491);
																v2729 = ld_u32(((cx.fp as u64 + 70912)) as *const u8, iota(0), 8);
																v2730 = add_r(splat(v2728 as u32), v2729);
																v2731 = ld_u64((0u64.wrapping_add((v2495 as u64)).wrapping_add(0u64)) as *const u8, ix_on(v2725, v2492), 16);
																v2733 = id397dd8b37ce2fb2(Cx { fp: cx.fp.wrapping_add(72192), ..cx }, v2725, v232, v2730, v2731);
																v2734 = ld_u64((0u64.wrapping_add((v2495 as u64)).wrapping_add(8u64)) as *const u8, ix_on(v2725, v2492), 16);
																v2736 = id397dd8b37ce2fb2(Cx { fp: cx.fp.wrapping_add(72192), ..cx }, v2725, v232, v2733, v2734);
																break 'b743;
															} else {
																break 'b743;
															}
														}
														v2739 = fla(cx.fp as u64 + 70916, 8);
														v2740 = ld_u32(((cx.fp as u64 + 70916)) as *const u8, iota(0), 8);
														v2741 = (((cx.fp as u64 + 70916).wrapping_add(first(&v24) as u64 * 8)) as *const u32).read_unaligned();
														v2742 = v2491.wrapping_add(v2741);
														v2743 = v2490.wrapping_add(v130);
														if ((v2743 < v2376)) {
															(v2490, v2491) = (v2743, v2742);
															continue 'l668;
														} else {
															break 'b613;
														}
													}
												} else {
													break 'b613;
												}
											}
										} else {
											'b565: {
												v2378 = (v1980 == 1u32);
												if v2378 {
													v2748 = v244.wrapping_add(2384u64);
													v2752 = v2748;
													break 'b565;
												} else {
													v2750 = v244.wrapping_add(51536u64);
													v2752 = v2750;
													break 'b565;
												}
											}
											'b586: {
												if v2378 {
													v2756 = 4096u32;
													break 'b586;
												} else {
													v2756 = 8192u32;
													break 'b586;
												}
											}
											(v2758, v2759, v2760) = (v24, v129, splat(0u32 as u32));
											'l595: loop {
												'b618: {
													v2761 = any(&v2758);
													if v2761 {
														v2766 = clt_r(v2759, splat(v2756 as u32));
														v2767 = and_r(v2758, v2766);
														v2768 = any(&v2767);
														if v2768 {
															v2774 = ld_u32((0u64.wrapping_add((v2752 as u64))) as *const u8, ix_on(v2767, v2759), 4);
															v2776 = cne_r(v2774, splat(0u32 as u32));
															v2777 = bic_r(v2767, v2776);
															v2780 = bsl_r(v2767, add_r(v2760, bsl_r(v2777, splat(0u32 as u32), splat(1u32 as u32))), v2760);
															if v2768 {
																v2784 = bsl_r(v2767, add_r(v2759, splat(v130 as u32)), v2759);
																(v2758, v2759, v2760) = (v2767, v2784, v2780);
																continue 'l595;
															} else {
																v2763 = v2780;
																break 'b618;
															}
														} else {
															v2763 = v2760;
															break 'b618;
														}
													} else {
														v2763 = v2760;
														break 'b618;
													}
												}
												'b640: {
													if v874 {
														v2787 = { let v = words1(v2763); let b = bits(&v24); let mut r: Option<u32> = None; for j in 0..16 { if b >> j & 1 != 0 { let x = (v[j] as u32); r = Some(match r { Some(a) => a.wrapping_add(x), None => x }); } } r.unwrap_or(0u32) };
														v2794 = v2787;
														break 'b640;
													} else {
														'b651: {
															v2789 = { let v = words1(v2763); let b = bits(&v24); let mut r: Option<u32> = None; for j in 0..16 { if b >> j & 1 != 0 { let x = (v[j] as u32); r = Some(match r { Some(a) => a.wrapping_add(x), None => x }); } } r.unwrap_or(0u32) };
															v2791 = ceq_r(v871, splat(0u32 as u32));
															v2792 = any(&v2791);
															if v2792 {
																{ let i = words1(v872); stj_u32(v2791, splat(v2789 as u32), |j| ((0u64.wrapping_add((v58 as u64))).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
																break 'b651;
															} else {
																break 'b651;
															}
														}
														{ let v: R<1> = splat(0u32 as u32); for r in 0..1 { vst1q_u32((((cx.fp as u64 + 74240)) as *mut u32).add(16 * r), v.0[r]); } }
														(v2805, v2806) = (v24, v871);
														'l657: loop {
															'b674: {
																v2807 = any(&v2805);
																if v2807 {
																	v2814 = clt_r(v2806, splat(v873 as u32));
																	v2815 = and_r(v2805, v2814);
																	v2816 = any(&v2815);
																	if v2816 {
																		v2822 = ld_u32((0u64.wrapping_add((v58 as u64))) as *const u8, ix_on(v2815, v2806), 4);
																		v2823 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 74240)) as *const u32).add(16 * r))));
																		{ let i = words1(iota(0)); stj_u32(v2815, add_r(v2823, v2822), |j| (((cx.fp as u64 + 74240)).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
																		if v2816 {
																			v2829 = bsl_r(v2815, add_r(v2806, splat(16u32 as u32)), v2806);
																			(v2805, v2806) = (v2815, v2829);
																			continue 'l657;
																		} else {
																			break 'b674;
																		}
																	} else {
																		break 'b674;
																	}
																} else {
																	break 'b674;
																}
															}
															v2809 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 74240)) as *const u32).add(16 * r))));
															v2810 = { let v = words1(v2809); let b = bits(&v24); let mut r: Option<u32> = None; for j in 0..16 { if b >> j & 1 != 0 { let x = (v[j] as u32); r = Some(match r { Some(a) => a.wrapping_add(x), None => x }); } } r.unwrap_or(0u32) };
															v2794 = v2810;
															break 'b640;
														}
													}
												}
												'b656: {
													if v1992 {
														v2834 = v158;
														break 'b656;
													} else {
														v2834 = splat(if v1992 { u32::MAX } else { 0 });
														break 'b656;
													}
												}
												'b671: {
													v2835 = v2834;
													v2836 = any(&v2835);
													if v2836 {
														v2838 = v1975.wrapping_add(v2262);
														v2840 = if11fbbc777158c4f(Cx { fp: cx.fp.wrapping_add(72192), ..cx }, v2835, v232, v2838, ((v2794 as u64)));
														if v2378 {
															v2847 = (((v244.wrapping_add(24u64) as u64)) as *const i64).read_unaligned();
															v2849 = (((v2847 as u64)) as i64);
															v2850 = v2849.wrapping_shl((1i64 as i64) as u32);
															v2854 = if11fbbc777158c4f(Cx { fp: cx.fp.wrapping_add(72192), ..cx }, v2835, v232, v2840, ((((v2850 ^ v2849.wrapping_shr((63i64 as i64) as u32))) as u64)));
															break 'b671;
														} else {
															break 'b671;
														}
													} else {
														break 'b671;
													}
												}
												'b684: {
													v2843 = (v2794 as u64);
													if ((v2843 >= 128u64)) {
														(v2857, v2858) = (1u32, v2843);
														'l683: loop {
															v2859 = v2857.wrapping_add(1u32);
															v2860 = v2858.wrapping_shr(7u64 as u32);
															if ((v2860 >= 128u64)) {
																(v2857, v2858) = (v2859, v2860);
																continue 'l683;
															} else {
																v2863 = v2859;
																break 'b684;
															}
														}
													} else {
														v2863 = 1u32;
														break 'b684;
													}
												}
												'b700: {
													if v2378 {
														v2870 = (((v244.wrapping_add(24u64) as u64)) as *const i64).read_unaligned();
														v2872 = (((v2870 as u64)) as i64);
														v2873 = v2872.wrapping_shl((1i64 as i64) as u32);
														v2876 = (((v2873 ^ v2872.wrapping_shr((63i64 as i64) as u32))) as u64);
														if ((v2876 >= 128u64)) {
															(v2889, v2890) = (1u32, v2876);
															'l708: loop {
																v2891 = v2889.wrapping_add(1u32);
																v2892 = v2890.wrapping_shr(7u64 as u32);
																if ((v2892 >= 128u64)) {
																	(v2889, v2890) = (v2891, v2892);
																	continue 'l708;
																} else {
																	v2880 = v2891;
																	break 'b700;
																}
															}
														} else {
															v2880 = 1u32;
															break 'b700;
														}
													} else {
														v2880 = 0u32;
														break 'b700;
													}
												}
												v2882 = v2262.wrapping_add(v2863.wrapping_add(v2880));
												v2883 = (v2752 as u64);
												v2884 = fla(cx.fp as u64 + 73984, 8);
												st64n((cx.fp as u64 + 73984) as u64, splat64(v58 as u64));
												{ let v: R<1> = splat(0u32 as u32); for r in 0..1 { vst1q_u32((((cx.fp as u64 + 74240)) as *mut u32).add(16 * r), v.0[r]); } }
												if ((0u32 < v2756)) {
													(v2899, v2900) = (0u32, v2882);
													'l718: loop {
														'b733: {
															v2901 = add_r(splat(v2899 as u32), v129);
															v2903 = clt_r(v2901, splat(v2756 as u32));
															v2904 = bic_r(v24, v2903);
															v2905 = (v2883 as u64);
															v2909 = ld_u32(base_on(&v2903, 0u64.wrapping_add((v2905 as u64))), ix_on(v2903, v2901), 4);
															v2910 = bsl_r(v2904, splat(0u32 as u32), v2909);
															v2911 = cne_r(v2910, splat(0u32 as u32));
															v2912 = v2911;
															v2913 = bic_r(v24, v2912);
															v2915 = bsl_r(v2913, splat(0u32 as u32), add_r(v2901, splat(1u32 as u32)));
															v2916 = ld64n((cx.fp as u64 + 73984) as u64);
															v2917 = (((cx.fp as u64 + 73984).wrapping_add(first(&v24) as u64 * 8)) as *const u64).read_unaligned();
															v2918 = fla(cx.fp as u64 + 79360, 4);
															{ let v: R<1> = splat(1u32 as u32); for r in 0..1 { vst1q_u32((((cx.fp as u64 + 79360)) as *mut u32).add(16 * r), v.0[r]); } }
															v2920 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 79360)) as *const u32).add(16 * r))));
															v2921 = (((cx.fp as u64 + 79360).wrapping_add(first(&v24) as u64 * 4)) as *const u32).read_unaligned();
															if ((v2921 < 16u32)) {
																v2926 = v2915;
																'l732: loop {
																	v2927 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 79360)) as *const u32).add(16 * r))));
																	v2928 = (((cx.fp as u64 + 79360).wrapping_add(first(&v24) as u64 * 4)) as *const u32).read_unaligned();
																	v2929 = { let v = words1(v2926); let l = words1(splat(v2928 as u32)); let b = bits(&v24); let f = |j: usize| { let s = ((j as u32).wrapping_sub(l[j]) as usize) % 32; if l[j] <= j as u32 && s < 16 && b >> s & 1 != 0 { v[s] } else { v[j] } }; regs1(core::array::from_fn(f)) };
																	v2930 = iota(cx.lid0 % 32);
																	v2932 = cge_r(v2930, splat(v2928 as u32));
																	v2933 = bic_r(v24, v2932);
																	v2934 = bsl_r(v2933, v2926, v2929);
																	v2935 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 79360)) as *const u32).add(16 * r))));
																	v2936 = cge_r(v871, v2935);
																	v2939 = and_r(v2936, cgt_r(v2934, v2926));
																	v2940 = bsl_r(v2939, v2934, v2926);
																	v2941 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 79360)) as *const u32).add(16 * r))));
																	{ let v: R<1> = R(core::array::from_fn(|r| vshlq_u32(v2941.0[r], vdupq_n_s32((((1u32 as u32) % 32) as i32))))); for r in 0..1 { vst1q_u32((((cx.fp as u64 + 79360)) as *mut u32).add(16 * r), v.0[r]); } }
																	v2944 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 79360)) as *const u32).add(16 * r))));
																	v2945 = (((cx.fp as u64 + 79360).wrapping_add(first(&v24) as u64 * 4)) as *const u32).read_unaligned();
																	if ((v2945 < 16u32)) {
																		v2926 = v2940;
																		continue 'l732;
																	} else {
																		v2948 = v2940;
																		break 'b733;
																	}
																}
															} else {
																v2948 = v2915;
																break 'b733;
															}
														}
														'b749: {
															v2949 = { let v = words1(v2948); let l = words1(splat(1u32 as u32)); let b = bits(&v24); let f = |j: usize| { let s = ((j as u32).wrapping_sub(l[j]) as usize) % 32; if l[j] <= j as u32 && s < 16 && b >> s & 1 != 0 { v[s] } else { v[j] } }; regs1(core::array::from_fn(f)) };
															v2950 = iota(cx.lid0 % 32);
															v2952 = cge_r(v2950, splat(1u32 as u32));
															v2953 = bic_r(v24, v2952);
															{ let v: R<1> = bsl_r(v2953, v2948, v2949); for r in 0..1 { vst1q_u32((((cx.fp as u64 + 79360)) as *mut u32).add(16 * r), v.0[r]); } }
															v2957 = ceq_r(v871, splat(0u32 as u32));
															{ let i = words1(iota(0)); stj_u32(v2957, splat(0u32 as u32), |j| (((cx.fp as u64 + 79360)).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
															v2960 = ceq_r(v871, splat(15u32 as u32));
															v2961 = any(&v2960);
															if v2961 {
																{ let i = words1(v872); stj_u32(v2960, v2948, |j| ((0u64.wrapping_add((v2917 as u64))).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
																break 'b749;
															} else {
																break 'b749;
															}
														}
														'b760: {
															v2974 = (0u32 < v873);
															if v2974 {
																(v2976, v2977, v2978) = (0u32, splat(0u32 as u32), 0u32);
																'l759: loop {
																	'b769: {
																		v2982 = (((v2917.wrapping_add((((v2976 as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
																		v2983 = clt_r(splat(v2976 as u32), v872);
																		v2986 = and_r(v2983, cgt_r(splat(v2982 as u32), v2977));
																		v2987 = bsl_r(v2986, splat(v2982 as u32), v2977);
																		if ((v2982 > v2978)) {
																			v3023 = v2982;
																			break 'b769;
																		} else {
																			v3023 = v2978;
																			break 'b769;
																		}
																	}
																	v3024 = v2976.wrapping_add(1u32);
																	if ((v3024 < v873)) {
																		(v2976, v2977, v2978) = (v3024, v2987, v3023);
																		continue 'l759;
																	} else {
																		(v2990, v2991) = (v2987, v3023);
																		break 'b760;
																	}
																}
															} else {
																(v2990, v2991) = (splat(0u32 as u32), 0u32);
																break 'b760;
															}
														}
														'b771: {
															v2993 = fla(cx.fp as u64 + 80128, 8);
															v2994 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 79360)) as *const u32).add(16 * r))));
															v2996 = cgt_r(v2990, v2994);
															v2997 = bic_r(v24, v2996);
															v2998 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 79360)) as *const u32).add(16 * r))));
															{ let i = words1(iota(0)); stjf_u32(bsl_r(v2997, v2998, v2990), |j| (((cx.fp as u64 + 80128)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
															v3001 = fla(cx.fp as u64 + 80132, 8);
															{ let i = words1(iota(0)); stjf_u32(splat(v2991 as u32), |j| (((cx.fp as u64 + 80132)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
															v3003 = fla(cx.fp as u64 + 80896, 8);
															cpy(at((cx.fp as u64 + 80896), iota(0), 8), at((cx.fp as u64 + 80128), iota(0), 8), &v24, 8);
															v3005 = fla(cx.fp as u64 + 75520, 8);
															cpy(at((cx.fp as u64 + 75520), iota(0), 8), at((cx.fp as u64 + 80896), iota(0), 8), &v24, 8);
															cpy(at((cx.fp as u64 + 75264), iota(0), 8), at((cx.fp as u64 + 75520), iota(0), 8), &v24, 8);
															v3008 = ld_u32(((cx.fp as u64 + 75264)) as *const u8, iota(0), 8);
															v3010 = cne_r(v3008, splat(0u32 as u32));
															v3011 = bic_r(v24, v3010);
															v3012 = ld_u32(((cx.fp as u64 + 75264)) as *const u8, iota(0), 8);
															v3013 = sub_r(v3012, splat(1u32 as u32));
															v3014 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 74240)) as *const u32).add(16 * r))));
															v3015 = bsl_r(v3011, v3014, v3013);
															v3016 = fla(cx.fp as u64 + 76032, 8);
															v3017 = any(&v2912);
															if v3017 {
																v3030 = cat_w(sub_r(v2901, v3015), R([vdupq_n_u32(0); 1]));
																(v3038, v3039, v3040) = (v2912, v3030, splat(1u32 as u32));
																'l770: loop {
																	'b782: {
																		v3041 = any(&v3038);
																		if v3041 {
																			v3046 = v3039;
																			v3048 = ge64(v3046, splat64(128u64 as u64));
																			v3049 = and_r(v3038, v3048);
																			v3050 = any(&v3049);
																			if v3050 {
																				v3054 = bsl_r(v3049, add_r(v3040, splat(1u32 as u32)), v3040);
																				if v3050 {
																					v3059 = bsl_w(v3049, shr64(v3046, (7u64 as u32) % 64), v3039);
																					(v3038, v3039, v3040) = (v3049, v3059, v3054);
																					continue 'l770;
																				} else {
																					v3043 = v3054;
																					break 'b782;
																				}
																			} else {
																				v3043 = v3040;
																				break 'b782;
																			}
																		} else {
																			v3043 = v3040;
																			break 'b782;
																		}
																	}
																	v3044 = cat_w(v2910, R([vdupq_n_u32(0); 1]));
																	(v3062, v3063, v3064) = (v2912, v3044, splat(1u32 as u32));
																	'l787: loop {
																		'b799: {
																			v3065 = any(&v3062);
																			if v3065 {
																				v3070 = v3063;
																				v3072 = ge64(v3070, splat64(128u64 as u64));
																				v3073 = and_r(v3062, v3072);
																				v3074 = any(&v3073);
																				if v3074 {
																					v3078 = bsl_r(v3073, add_r(v3064, splat(1u32 as u32)), v3064);
																					if v3074 {
																						v3083 = bsl_w(v3073, shr64(v3070, (7u64 as u32) % 64), v3063);
																						(v3062, v3063, v3064) = (v3073, v3083, v3078);
																						continue 'l787;
																					} else {
																						v3067 = v3078;
																						break 'b799;
																					}
																				} else {
																					v3067 = v3064;
																					break 'b799;
																				}
																			} else {
																				v3067 = v3064;
																				break 'b799;
																			}
																		}
																		v3068 = add_r(v3043, v3067);
																		v3033 = v3068;
																		break 'b771;
																	}
																}
															} else {
																v3033 = splat(v68 as u32);
																break 'b771;
															}
														}
														'b794: {
															v3034 = bsl_r(v2913, splat(0u32 as u32), v3033);
															v3035 = ld64n((cx.fp as u64 + 73984) as u64);
															v3036 = (((cx.fp as u64 + 73984).wrapping_add(first(&v24) as u64 * 8)) as *const u64).read_unaligned();
															if v874 {
																{ let v: R<1> = splat(0u32 as u32); for r in 0..1 { vst1q_u32((((cx.fp as u64 + 79360)) as *mut u32).add(16 * r), v.0[r]); } }
																(v3089, v3090) = (v3034, 1u32);
																'l783: loop {
																	v3091 = { let v = words1(v3089); let l = words1(splat(v3090 as u32)); let b = bits(&v24); let f = |j: usize| { let s = ((j as u32).wrapping_sub(l[j]) as usize) % 32; if l[j] <= j as u32 && s < 16 && b >> s & 1 != 0 { v[s] } else { v[j] } }; regs1(core::array::from_fn(f)) };
																	v3093 = cge_r(v2950, splat(v3090 as u32));
																	v3094 = bic_r(v24, v3093);
																	v3095 = bsl_r(v3094, v3089, v3091);
																	v3097 = cge_r(v871, splat(v3090 as u32));
																	v3099 = bsl_r(v3097, add_r(v3089, v3095), v3089);
																	v3100 = v3090.wrapping_shl(1u32 as u32);
																	if ((v3100 < 16u32)) {
																		(v3089, v3090) = (v3099, v3100);
																		continue 'l783;
																	} else {
																		v3104 = { let v = words1(v3099); let l = words1(splat(15u32 as u32)); let b = bits(&v24); let f = |j: usize| { let s = (l[j] as usize) % 32; if true && s < 16 && b >> s & 1 != 0 { v[s] } else { 0 } }; regs1(core::array::from_fn(f)) };
																		{ let v: R<1> = v3104; for r in 0..1 { vst1q_u32((((cx.fp as u64 + 79360)) as *mut u32).add(16 * r), v.0[r]); } }
																		v3106 = fla(cx.fp as u64 + 79104, 8);
																		{ let i = words1(iota(0)); stjf_u32(sub_r(v3099, v3034), |j| (((cx.fp as u64 + 79104)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
																		v3109 = fla(cx.fp as u64 + 79108, 8);
																		v3110 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 79360)) as *const u32).add(16 * r))));
																		v3111 = (((cx.fp as u64 + 79360).wrapping_add(first(&v24) as u64 * 4)) as *const u32).read_unaligned();
																		{ let i = words1(iota(0)); stjf_u32(splat(v3111 as u32), |j| (((cx.fp as u64 + 79108)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
																		v3113 = fla(cx.fp as u64 + 80384, 8);
																		cpy(at((cx.fp as u64 + 80384), iota(0), 8), at((cx.fp as u64 + 79104), iota(0), 8), &v24, 8);
																		break 'b794;
																	}
																}
															} else {
																(v3121, v3122) = (v3034, 1u32);
																'l784: loop {
																	v3123 = { let v = words1(v3121); let l = words1(splat(v3122 as u32)); let b = bits(&v24); let f = |j: usize| { let s = ((j as u32).wrapping_sub(l[j]) as usize) % 32; if l[j] <= j as u32 && s < 16 && b >> s & 1 != 0 { v[s] } else { v[j] } }; regs1(core::array::from_fn(f)) };
																	v3125 = cge_r(v2950, splat(v3122 as u32));
																	v3126 = bic_r(v24, v3125);
																	v3127 = bsl_r(v3126, v3121, v3123);
																	v3129 = cge_r(v871, splat(v3122 as u32));
																	v3131 = bsl_r(v3129, add_r(v3121, v3127), v3121);
																	v3132 = v3122.wrapping_shl(1u32 as u32);
																	if ((v3132 < 16u32)) {
																		(v3121, v3122) = (v3131, v3132);
																		continue 'l784;
																	} else {
																		'b802: {
																			{ let v: R<1> = v3131; for r in 0..1 { vst1q_u32((((cx.fp as u64 + 79360)) as *mut u32).add(16 * r), v.0[r]); } }
																			if v2961 {
																				v3140 = add64(splat64(v3036 as u64), mul64(cat_w(v872, R([vdupq_n_u32(0); 1])), splat64(4u64 as u64)));
																				v3141 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 79360)) as *const u32).add(16 * r))));
																				{ let i = words1(v872); stj_u32(v2960, v3141, |j| ((0u64.wrapping_add((v3036 as u64))).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
																				break 'b802;
																			} else {
																				break 'b802;
																			}
																		}
																		'b821: {
																			if ((v873 <= 16u32)) {
																				v3149 = clt_r(v871, splat(v873 as u32));
																				v3150 = bic_r(v24, v3149);
																				v3154 = ld_u32(base_on(&v3149, 0u64.wrapping_add((v3036 as u64))), ix_on(v3149, v871), 4);
																				v3155 = bsl_r(v3150, splat(0u32 as u32), v3154);
																				(v3163, v3164) = (v3155, 1u32);
																				'l810: loop {
																					v3165 = { let v = words1(v3163); let l = words1(splat(v3164 as u32)); let b = bits(&v24); let f = |j: usize| { let s = ((j as u32).wrapping_sub(l[j]) as usize) % 32; if l[j] <= j as u32 && s < 16 && b >> s & 1 != 0 { v[s] } else { v[j] } }; regs1(core::array::from_fn(f)) };
																					v3167 = cge_r(v2950, splat(v3164 as u32));
																					v3168 = bic_r(v24, v3167);
																					v3169 = bsl_r(v3168, v3163, v3165);
																					v3171 = cge_r(v871, splat(v3164 as u32));
																					v3173 = bsl_r(v3171, add_r(v3163, v3169), v3163);
																					v3174 = v3164.wrapping_shl(1u32 as u32);
																					if ((v3174 < 16u32)) {
																						(v3163, v3164) = (v3173, v3174);
																						continue 'l810;
																					} else {
																						v3178 = fla(cx.fp as u64 + 79104, 8);
																						v3179 = sub_r(v3173, v3155);
																						v3181 = { let v = words1(v3179); let l = words1(and_r(v872, splat(15u32 as u32))); let b = bits(&v24); let f = |j: usize| { let s = (l[j] as usize) % 32; if true && s < 16 && b >> s & 1 != 0 { v[s] } else { 0 } }; regs1(core::array::from_fn(f)) };
																						v3182 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 79360)) as *const u32).add(16 * r))));
																						{ let i = words1(iota(0)); stjf_u32(sub_r(add_r(v3181, v3182), v3034), |j| (((cx.fp as u64 + 79104)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
																						v3186 = fla(cx.fp as u64 + 79108, 8);
																						v3187 = { let v = words1(v3173); let l = words1(splat(15u32 as u32)); let b = bits(&v24); let f = |j: usize| { let s = (l[j] as usize) % 32; if true && s < 16 && b >> s & 1 != 0 { v[s] } else { 0 } }; regs1(core::array::from_fn(f)) };
																						{ let i = words1(iota(0)); stjf_u32(v3187, |j| (((cx.fp as u64 + 79108)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
																						break 'b821;
																					}
																				}
																			} else {
																				'b818: {
																					if v160 {
																						'b824: {
																							if v160 {
																								if v2974 {
																									(v3209, v3210) = (0u32, 0u32);
																									'l826: loop {
																										v3213 = v3036.wrapping_add((((v3209 as u64)).wrapping_mul(4u64)));
																										v3214 = (((v3213 as u64)) as *const u32).read_unaligned();
																										(((v3213 as u64)) as *mut u32).write_unaligned(v3210);
																										v3216 = v3210.wrapping_add(v3214);
																										if v160 {
																											v3228 = v3209.wrapping_add(1u32);
																											if v160 {
																												if ((v3228 < v873)) {
																													(v3209, v3210) = (v3228, v3216);
																													continue 'l826;
																												} else {
																													v3218 = v3216;
																													break 'b824;
																												}
																											} else {
																												v3218 = v3216;
																												break 'b824;
																											}
																										} else {
																											v3218 = v3216;
																											break 'b824;
																										}
																									}
																								} else {
																									v3218 = 0u32;
																									break 'b824;
																								}
																							} else {
																								v3218 = 0u32;
																								break 'b824;
																							}
																						}
																						(((v3036.wrapping_add((((v873 as u64)).wrapping_mul(4u64))) as u64)) as *mut u32).write_unaligned(v3218);
																						break 'b818;
																					} else {
																						break 'b818;
																					}
																				}
																				v3193 = fla(cx.fp as u64 + 79104, 8);
																				v3197 = ld_u32((0u64.wrapping_add((v3036 as u64))) as *const u8, v872, 4);
																				v3198 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 79360)) as *const u32).add(16 * r))));
																				{ let i = words1(iota(0)); stjf_u32(sub_r(add_r(v3197, v3198), v3034), |j| (((cx.fp as u64 + 79104)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
																				v3202 = fla(cx.fp as u64 + 79108, 8);
																				v3206 = (((v3036.wrapping_add((((v873 as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
																				{ let i = words1(iota(0)); stjf_u32(splat(v3206 as u32), |j| (((cx.fp as u64 + 79108)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
																				break 'b821;
																			}
																		}
																		v3159 = fla(cx.fp as u64 + 79104, 8);
																		v3160 = fla(cx.fp as u64 + 80384, 8);
																		cpy(at((cx.fp as u64 + 80384), iota(0), 8), at((cx.fp as u64 + 79104), iota(0), 8), &v24, 8);
																		break 'b794;
																	}
																}
															}
														}
														'b805: {
															v3116 = fla(cx.fp as u64 + 80384, 8);
															v3117 = fla(cx.fp as u64 + 76288, 8);
															cpy(at((cx.fp as u64 + 76288), iota(0), 8), at((cx.fp as u64 + 80384), iota(0), 8), &v24, 8);
															cpy(at((cx.fp as u64 + 76032), iota(0), 8), at((cx.fp as u64 + 76288), iota(0), 8), &v24, 8);
															if v1992 {
																v3238 = v2911;
																break 'b805;
															} else {
																v3238 = splat(if v1992 { u32::MAX } else { 0 });
																break 'b805;
															}
														}
														'b813: {
															v3239 = v3238;
															v3240 = any(&v3239);
															if v3240 {
																v3242 = v1975.wrapping_add(v2900);
																v3243 = ld_u32(((cx.fp as u64 + 76032)) as *const u8, iota(0), 8);
																v3244 = add_r(splat(v3242 as u32), v3243);
																v3247 = id397dd8b37ce2fb2(Cx { fp: cx.fp.wrapping_add(77312), ..cx }, v3239, v232, v3244, cat_w(sub_r(v2901, v3015), R([vdupq_n_u32(0); 1])));
																v3249 = id397dd8b37ce2fb2(Cx { fp: cx.fp.wrapping_add(77312), ..cx }, v3239, v232, v3247, cat_w(v2910, R([vdupq_n_u32(0); 1])));
																break 'b813;
															} else {
																break 'b813;
															}
														}
														'b825: {
															v3252 = fla(cx.fp as u64 + 76036, 8);
															v3253 = ld_u32(((cx.fp as u64 + 76036)) as *const u8, iota(0), 8);
															v3254 = (((cx.fp as u64 + 76036).wrapping_add(first(&v24) as u64 * 8)) as *const u32).read_unaligned();
															v3255 = v2900.wrapping_add(v3254);
															v3256 = fla(cx.fp as u64 + 75268, 8);
															v3257 = ld_u32(((cx.fp as u64 + 75268)) as *const u8, iota(0), 8);
															v3258 = (((cx.fp as u64 + 75268).wrapping_add(first(&v24) as u64 * 8)) as *const u32).read_unaligned();
															if ((v3258 != 0u32)) {
																v3261 = ld_u32(((cx.fp as u64 + 75268)) as *const u8, iota(0), 8);
																v3262 = (((cx.fp as u64 + 75268).wrapping_add(first(&v24) as u64 * 8)) as *const u32).read_unaligned();
																{ let v: R<1> = splat(v3262.wrapping_sub(1u32) as u32); for r in 0..1 { vst1q_u32((((cx.fp as u64 + 74240)) as *mut u32).add(16 * r), v.0[r]); } }
																break 'b825;
															} else {
																break 'b825;
															}
														}
														v3267 = v2899.wrapping_add(v130);
														if ((v3267 < v2756)) {
															(v2899, v2900) = (v3267, v3255);
															continue 'l718;
														} else {
															break 'b613;
														}
													}
												} else {
													break 'b613;
												}
											}
										}
									}
								}
								if v160 {
									v3272 = v309.wrapping_add(216u32);
									v3275 = (((v3272 & ((!0u32)))) as i64);
									v3278 = (((v232.wrapping_add(((v3272 as u64))) as u64)) as *const i32).read_unaligned();
									v3282 = (v3275.wrapping_add((((v3278 as i64)).wrapping_mul((1i64 as i64)))) as u32);
									ia08e8d4b64d6d2d5(Cx { fp: cx.fp.wrapping_add(67584), ..cx }, v159, v232, v3282.wrapping_add(8u32.wrapping_mul(v157)), v1975, v1138, 1u32);
									return;
								} else {
									return;
								}
							}
						}
					}
				}
			}
		}
	}
}

