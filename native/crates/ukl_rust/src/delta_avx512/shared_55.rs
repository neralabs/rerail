//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use rerail_ukl_lanes::x86::avx512::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::x86::avx512_w16::*;
use super::shared::*;

/// `merge_sketch`'s chunk of every lane.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i8e70ac8c7fb7161f(cx: Cx) {
	let mut v25: R<1>;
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
	let mut v53: u64;
	let mut v54: u32;
	let mut v59: u64;
	let mut v60: u64;
	let mut v69: u32;
	let mut v75: i64;
	let mut v79: u64;
	let mut v95: u32;
	let mut v97: u32;
	let mut v98: u32;
	let mut v101: u32;
	let mut v105: u32;
	let mut v110: u32;
	let mut v115: u32;
	let mut v129: u32;
	let mut v130: R<1>;
	let mut v131: u32;
	let mut v132: u64;
	let mut v133: u64;
	let mut v135: u64;
	let mut v138: u32;
	let mut v119: u32;
	let mut v124: u32;
	let mut v142: u32;
	let mut v146: u64;
	let mut v149: u64;
	let mut v155: u64;
	let mut v156: u64;
	let mut v157: u64;
	let mut v158: u32;
	let mut v159: R<1>;
	let mut v160: R<1>;
	let mut v161: bool;
	let mut v163: u64;
	let mut v168: u32;
	let mut v169: bool;
	let mut v183: R<1>;
	let mut v180: u32;
	let mut v181: bool;
	let mut v174: u32;
	let mut v175: bool;
	let mut v184: bool;
	let mut v192: R<1>;
	let mut v188: u32;
	let mut v190: R<1>;
	let mut v204: R<2>;
	let mut v205: R<2>;
	let mut v207: R<2>;
	let mut v210: R<2>;
	let mut v211: u64;
	let mut v212: u32;
	let mut v213: u64;
	let mut v214: R<2>;
	let mut v215: R<1>;
	let mut v216: u32;
	let mut v217: R<2>;
	let mut v219: R<1>;
	let mut v220: R<1>;
	let mut v221: bool;
	let mut v200: u32;
	let mut v194: i32;
	let mut v196: R<1>;
	let mut v224: R<2>;
	let mut v228: R<2>;
	let mut v232: u32;
	let mut v233: u64;
	let mut v235: u32;
	let mut v236: u64;
	let mut v237: R<2>;
	let mut v242: u64;
	let mut v245: u64;
	let mut v246: R<2>;
	let mut v247: R<1>;
	let mut v248: u32;
	let mut v251: R<1>;
	let mut v252: u32;
	let mut v253: R<2>;
	let mut v254: u64;
	let mut v256: u64;
	let mut v258: u32;
	let mut v259: u32;
	let mut v261: i64;
	let mut v264: i32;
	let mut v268: u32;
	let mut v272: u32;
	let mut v273: u32;
	let mut v277: u32;
	let mut v278: R<2>;
	let mut v279: u32;
	let mut v282: u32;
	let mut v285: u64;
	let mut v286: u32;
	let mut v280: bool;
	let mut v291: i64;
	let mut v294: i32;
	let mut v298: u32;
	let mut v299: u32;
	let mut v300: u32;
	let mut v303: u64;
	let mut v309: u64;
	let mut v310: u32;
	let mut v312: u64;
	let mut v313: u32;
	let mut v326: u64;
	let mut v327: R<1>;
	let mut v328: bool;
	let mut v329: bool;
	let mut v319: R<2>;
	let mut v320: u64;
	let mut v322: R<1>;
	let mut v323: R<1>;
	let mut v324: bool;
	let mut v340: R<2>;
	let mut v344: R<2>;
	let mut v347: R<2>;
	let mut v349: R<1>;
	let mut v350: u32;
	let mut v353: u32;
	let mut v354: R<1>;
	let mut v356: u64;
	let mut v357: u32;
	let mut v359: R<1>;
	let mut v360: R<1>;
	let mut v361: bool;
	let mut v363: R<1>;
	let mut v364: u32;
	let mut v365: R<2>;
	let mut v367: R<2>;
	let mut v369: u32;
	let mut v373: u32;
	let mut v378: R<2>;
	let mut v381: R<2>;
	let mut v682: u64;
	let mut v382: R<2>;
	let mut v383: bool;
	let mut v685: u64;
	let mut v686: u64;
	let mut v687: u32;
	let mut v688: u64;
	let mut v692: u64;
	let mut v388: R<1>;
	let mut v386: bool;
	let mut v830: u32;
	let mut v831: u64;
	let mut v836: u32;
	let mut v696: R<1>;
	let mut v697: u32;
	let mut v703: u32;
	let mut v706: u32;
	let mut v389: R<1>;
	let mut v390: R<1>;
	let mut v391: R<1>;
	let mut v392: R<1>;
	let mut v393: R<1>;
	let mut v394: u32;
	let mut v395: bool;
	let mut v397: R<1>;
	let mut v398: R<1>;
	let mut v399: R<1>;
	let mut v400: bool;
	let mut v832: u32;
	let mut v833: u64;
	let mut v838: u32;
	let mut v844: u32;
	let mut v845: u32;
	let mut v708: R<1>;
	let mut v709: R<1>;
	let mut v420: u32;
	let mut v427: u32;
	let mut v422: u32;
	let mut v424: R<1>;
	let mut v425: bool;
	let mut v403: u64;
	let mut v404: i64;
	let mut v405: R<2>;
	let mut v406: i64;
	let mut v407: R<1>;
	let mut v409: R<1>;
	let mut v412: R<1>;
	let mut v413: R<1>;
	let mut v417: R<1>;
	let mut v846: R<1>;
	let mut v848: R<1>;
	let mut v849: R<1>;
	let mut v850: bool;
	let mut v710: bool;
	let mut v428: i64;
	let mut v852: u64;
	let mut v856: R<1>;
	let mut v857: R<2>;
	let mut v858: R<2>;
	let mut v861: R<2>;
	let mut v864: R<2>;
	let mut v715: R<1>;
	let mut v716: R<1>;
	let mut v717: bool;
	let mut v438: R<1>;
	let mut v439: R<1>;
	let mut v440: R<1>;
	let mut v865: R<2>;
	let mut v866: R<2>;
	let mut v720: R<2>;
	let mut v722: R<1>;
	let mut v723: R<1>;
	let mut v724: u32;
	let mut v725: R<2>;
	let mut v729: R<2>;
	let mut v730: u64;
	let mut v732: R<2>;
	let mut v735: R<1>;
	let mut v738: R<2>;
	let mut v741: R<1>;
	let mut v742: R<1>;
	let mut v746: R<1>;
	let mut v747: u64;
	let mut v749: R<1>;
	let mut v751: R<2>;
	let mut v754: R<1>;
	let mut v755: R<2>;
	let mut v756: R<1>;
	let mut v478: u32;
	let mut v441: bool;
	let mut v877: R<1>;
	let mut v878: R<2>;
	let mut v879: R<1>;
	let mut v870: R<1>;
	let mut v757: bool;
	let mut v448: R<1>;
	let mut v449: R<1>;
	let mut v450: bool;
	let mut v443: R<1>;
	let mut v880: bool;
	let mut v871: R<1>;
	let mut v872: R<1>;
	let mut v873: R<1>;
	let mut v874: u32;
	let mut v875: bool;
	let mut v774: R<1>;
	let mut v775: R<1>;
	let mut v776: bool;
	let mut v488: R<2>;
	let mut v491: R<2>;
	let mut v667: u32;
	let mut v455: R<2>;
	let mut v456: R<1>;
	let mut v458: R<1>;
	let mut v459: R<1>;
	let mut v460: R<1>;
	let mut v461: R<1>;
	let mut v463: R<1>;
	let mut v444: u32;
	let mut v883: R<1>;
	let mut v884: R<1>;
	let mut v885: bool;
	let mut v897: R<2>;
	let mut v900: R<1>;
	let mut v901: u32;
	let mut v940: R<1>;
	let mut v941: u32;
	let mut v780: R<2>;
	let mut v782: R<1>;
	let mut v759: R<1>;
	let mut v760: R<1>;
	let mut v762: R<1>;
	let mut v763: R<1>;
	let mut v800: R<1>;
	let mut v801: R<1>;
	let mut v492: R<2>;
	let mut v494: R<1>;
	let mut v675: u32;
	let mut v673: u32;
	let mut v485: u32;
	let mut v467: R<1>;
	let mut v889: R<1>;
	let mut v902: R<1>;
	let mut v903: R<1>;
	let mut v905: R<1>;
	let mut v906: R<1>;
	let mut v907: R<1>;
	let mut v909: R<1>;
	let mut v911: R<1>;
	let mut v912: u32;
	let mut v942: R<1>;
	let mut v943: R<1>;
	let mut v945: R<1>;
	let mut v946: R<1>;
	let mut v947: R<1>;
	let mut v949: R<1>;
	let mut v951: R<1>;
	let mut v952: u32;
	let mut v786: R<1>;
	let mut v802: bool;
	let mut v496: u32;
	let mut v503: u32;
	let mut v498: u32;
	let mut v500: R<1>;
	let mut v501: bool;
	let mut v893: R<2>;
	let mut v916: R<2>;
	let mut v917: R<1>;
	let mut v919: R<2>;
	let mut v922: R<2>;
	let mut v923: R<1>;
	let mut v924: u32;
	let mut v926: R<2>;
	let mut v958: R<1>;
	let mut v959: bool;
	let mut v805: R<1>;
	let mut v806: R<1>;
	let mut v807: bool;
	let mut v505: R<1>;
	let mut v929: R<2>;
	let mut v930: R<2>;
	let mut v933: R<2>;
	let mut v934: R<1>;
	let mut v935: u32;
	let mut v936: u32;
	let mut v937: u32;
	let mut v963: R<2>;
	let mut v964: R<1>;
	let mut v810: u64;
	let mut v812: R<2>;
	let mut v813: R<1>;
	let mut v816: R<1>;
	let mut v817: R<1>;
	let mut v818: bool;
	let mut v542: u32;
	let mut v549: u32;
	let mut v544: u32;
	let mut v546: R<1>;
	let mut v547: bool;
	let mut v515: R<1>;
	let mut v516: R<1>;
	let mut v517: R<1>;
	let mut v821: R<1>;
	let mut v550: R<2>;
	let mut v552: R<1>;
	let mut v553: R<1>;
	let mut v554: R<1>;
	let mut v518: bool;
	let mut v1064: u64;
	let mut v1065: u32;
	let mut v1066: u64;
	let mut v972: R<1>;
	let mut v973: R<1>;
	let mut v977: R<1>;
	let mut v978: R<1>;
	let mut v986: R<1>;
	let mut v987: u32;
	let mut v591: u32;
	let mut v598: u32;
	let mut v593: u32;
	let mut v595: R<1>;
	let mut v596: bool;
	let mut v564: R<1>;
	let mut v565: R<1>;
	let mut v566: R<1>;
	let mut v525: R<1>;
	let mut v526: R<1>;
	let mut v527: bool;
	let mut v520: R<1>;
	let mut v1071: u32;
	let mut v1072: u64;
	let mut v1077: u32;
	let mut v1142: u64;
	let mut v1143: u32;
	let mut v1147: R<1>;
	let mut v1148: R<1>;
	let mut v1149: R<1>;
	let mut v1145: bool;
	let mut v988: R<1>;
	let mut v990: R<1>;
	let mut v991: R<1>;
	let mut v992: R<1>;
	let mut v994: R<1>;
	let mut v996: R<1>;
	let mut v997: u32;
	let mut v827: R<1>;
	let mut v567: bool;
	let mut v533: R<1>;
	let mut v535: R<1>;
	let mut v521: u32;
	let mut v1073: u32;
	let mut v1074: u64;
	let mut v1150: bool;
	let mut v1485: u64;
	let mut v1489: u64;
	let mut v1487: u64;
	let mut v1001: R<2>;
	let mut v1002: R<1>;
	let mut v1004: R<1>;
	let mut v1005: R<1>;
	let mut v1009: R<2>;
	let mut v1010: R<1>;
	let mut v1041: u32;
	let mut v1016: R<2>;
	let mut v1020: R<1>;
	let mut v1021: R<1>;
	let mut v1025: R<2>;
	let mut v1029: u32;
	let mut v636: u32;
	let mut v637: u32;
	let mut v609: R<1>;
	let mut v610: R<1>;
	let mut v611: R<1>;
	let mut v574: R<1>;
	let mut v575: R<1>;
	let mut v576: bool;
	let mut v569: R<1>;
	let mut v539: R<1>;
	let mut v1084: u32;
	let mut v1085: u32;
	let mut v1100: u32;
	let mut v1155: R<1>;
	let mut v1156: R<1>;
	let mut v1157: bool;
	let mut v1152: R<1>;
	let mut v982: R<2>;
	let mut v983: R<2>;
	let mut v1032: u32;
	let mut v1033: u32;
	let mut v643: u32;
	let mut v612: bool;
	let mut v582: R<1>;
	let mut v584: R<1>;
	let mut v570: u32;
	let mut v1086: u64;
	let mut v1089: u64;
	let mut v1091: i64;
	let mut v1093: i64;
	let mut v1094: i64;
	let mut v1097: u64;
	let mut v1101: u32;
	let mut v1139: u32;
	let mut v1160: u64;
	let mut v1163: R<2>;
	let mut v1165: R<2>;
	let mut v1166: R<1>;
	let mut v1167: R<1>;
	let mut v1168: R<1>;
	let mut v1170: R<2>;
	let mut v1173: R<1>;
	let mut v1174: R<1>;
	let mut v1177: R<1>;
	let mut v1493: u32;
	let mut v1036: u64;
	let mut v1037: u32;
	let mut v1039: u32;
	let mut v644: u64;
	let mut v645: u64;
	let mut v619: R<1>;
	let mut v620: R<1>;
	let mut v621: bool;
	let mut v614: R<1>;
	let mut v588: R<1>;
	let mut v1105: u32;
	let mut v1106: u64;
	let mut v1111: u32;
	let mut v1181: R<1>;
	let mut v1184: u32;
	let mut v1191: u32;
	let mut v1186: u32;
	let mut v1188: R<1>;
	let mut v1189: bool;
	let mut v1495: R<1>;
	let mut v1496: R<1>;
	let mut v1497: R<1>;
	let mut v1052: u32;
	let mut v650: u64;
	let mut v651: u64;
	let mut v654: u64;
	let mut v655: u64;
	let mut v658: u64;
	let mut v659: R<1>;
	let mut v660: u32;
	let mut v661: u64;
	let mut v662: u64;
	let mut v627: R<1>;
	let mut v629: R<1>;
	let mut v615: u32;
	let mut v1107: u32;
	let mut v1108: u64;
	let mut v1113: i64;
	let mut v1114: u64;
	let mut v1969: u64;
	let mut v1970: R<1>;
	let mut v1192: u64;
	let mut v1498: bool;
	let mut v633: R<1>;
	let mut v1121: u32;
	let mut v1122: u64;
	let mut v1127: u32;
	let mut v1976: u32;
	let mut v1231: u32;
	let mut v1232: u64;
	let mut v1237: u32;
	let mut v1204: R<1>;
	let mut v1205: R<1>;
	let mut v1503: R<1>;
	let mut v1504: R<1>;
	let mut v1505: bool;
	let mut v1500: R<1>;
	let mut v1123: u32;
	let mut v1124: u64;
	let mut v1129: u32;
	let mut v1130: u32;
	let mut v1980: u64;
	let mut v1981: u32;
	let mut v1982: u64;
	let mut v1233: u32;
	let mut v1234: u64;
	let mut v1238: u32;
	let mut v1206: bool;
	let mut v1511: R<1>;
	let mut v1513: R<1>;
	let mut v1514: R<1>;
	let mut v1517: R<1>;
	let mut v1985: u32;
	let mut v1986: u64;
	let mut v1991: u32;
	let mut v1245: u32;
	let mut v1246: u32;
	let mut v1213: R<1>;
	let mut v1214: R<1>;
	let mut v1215: bool;
	let mut v1521: R<1>;
	let mut v1524: u32;
	let mut v1531: u32;
	let mut v1526: u32;
	let mut v1528: R<1>;
	let mut v1529: bool;
	let mut v1987: u32;
	let mut v1988: u64;
	let mut v1992: u32;
	let mut v1993: bool;
	let mut v1247: R<1>;
	let mut v1248: R<1>;
	let mut v1249: R<1>;
	let mut v1250: u64;
	let mut v1253: R<2>;
	let mut v1254: R<2>;
	let mut v1255: R<2>;
	let mut v1257: R<1>;
	let mut v1258: R<1>;
	let mut v1259: R<2>;
	let mut v1260: R<2>;
	let mut v1262: R<1>;
	let mut v1263: R<2>;
	let mut v1264: R<1>;
	let mut v1265: R<1>;
	let mut v1266: bool;
	let mut v1221: R<1>;
	let mut v1222: R<1>;
	let mut v1208: R<1>;
	let mut v1209: u32;
	let mut v1532: u64;
	let mut v2001: R<1>;
	let mut v1270: R<2>;
	let mut v1271: R<2>;
	let mut v1277: R<1>;
	let mut v1278: R<2>;
	let mut v1279: R<1>;
	let mut v1274: R<1>;
	let mut v1228: R<1>;
	let mut v1571: u32;
	let mut v1572: u64;
	let mut v1577: u32;
	let mut v1544: R<1>;
	let mut v1545: R<1>;
	let mut v2002: R<1>;
	let mut v2003: bool;
	let mut v1280: bool;
	let mut v1275: R<1>;
	let mut v1573: u32;
	let mut v1574: u64;
	let mut v1546: bool;
	let mut v2010: u64;
	let mut v2013: u32;
	let mut v2014: u64;
	let mut v2015: u32;
	let mut v1287: R<1>;
	let mut v1288: R<1>;
	let mut v1289: bool;
	let mut v1282: R<1>;
	let mut v1323: R<2>;
	let mut v1326: R<1>;
	let mut v1327: u32;
	let mut v1364: R<1>;
	let mut v1365: u32;
	let mut v1584: i64;
	let mut v1586: i64;
	let mut v1587: i64;
	let mut v1590: u64;
	let mut v1594: u32;
	let mut v1553: R<1>;
	let mut v1554: R<1>;
	let mut v1555: bool;
	let mut v1293: R<1>;
	let mut v1283: R<2>;
	let mut v1284: R<2>;
	let mut v1300: R<1>;
	let mut v1301: R<2>;
	let mut v1302: R<1>;
	let mut v1328: R<1>;
	let mut v1329: R<1>;
	let mut v1331: R<1>;
	let mut v1332: R<1>;
	let mut v1333: R<1>;
	let mut v1335: R<1>;
	let mut v1337: R<1>;
	let mut v1338: u32;
	let mut v1366: R<1>;
	let mut v1367: R<1>;
	let mut v1369: R<1>;
	let mut v1370: R<1>;
	let mut v1371: R<1>;
	let mut v1373: R<1>;
	let mut v1375: R<1>;
	let mut v1376: u32;
	let mut v1603: u32;
	let mut v1604: u64;
	let mut v1596: u32;
	let mut v1597: u64;
	let mut v1598: R<2>;
	let mut v1561: R<1>;
	let mut v1562: R<1>;
	let mut v1548: R<1>;
	let mut v1549: u32;
	let mut v2023: R<1>;
	let mut v2024: R<1>;
	let mut v1297: R<2>;
	let mut v1303: bool;
	let mut v1342: R<2>;
	let mut v1343: R<1>;
	let mut v1345: R<2>;
	let mut v1348: R<2>;
	let mut v1349: R<1>;
	let mut v1350: u32;
	let mut v1382: R<1>;
	let mut v1383: bool;
	let mut v1605: u32;
	let mut v1606: u64;
	let mut v1613: u32;
	let mut v1614: u32;
	let mut v1568: R<1>;
	let mut v2025: bool;
	let mut v2021: u32;
	let mut v2048: u32;
	let mut v2049: u32;
	let mut v1309: R<1>;
	let mut v1310: R<1>;
	let mut v1311: bool;
	let mut v1305: R<1>;
	let mut v1354: R<2>;
	let mut v1357: R<2>;
	let mut v1358: R<1>;
	let mut v1359: u32;
	let mut v1360: u32;
	let mut v1361: u32;
	let mut v1387: R<2>;
	let mut v1388: R<1>;
	let mut v1615: R<1>;
	let mut v1617: R<1>;
	let mut v1618: R<1>;
	let mut v1619: u64;
	let mut v1623: R<1>;
	let mut v1624: R<1>;
	let mut v1626: R<1>;
	let mut v1627: R<1>;
	let mut v1629: R<1>;
	let mut v1630: R<2>;
	let mut v1631: u64;
	let mut v1632: R<2>;
	let mut v1634: R<1>;
	let mut v1635: u32;
	let mut v2028: R<1>;
	let mut v2029: R<1>;
	let mut v2030: bool;
	let mut v2050: R<1>;
	let mut v2051: R<1>;
	let mut v2052: R<1>;
	let mut v2053: R<1>;
	let mut v2054: bool;
	let mut v1315: R<1>;
	let mut v1306: R<1>;
	let mut v1640: R<1>;
	let mut v1662: R<1>;
	let mut v2033: u32;
	let mut v2034: R<1>;
	let mut v2036: R<2>;
	let mut v2037: u64;
	let mut v2040: R<1>;
	let mut v2056: u64;
	let mut v2060: R<1>;
	let mut v2061: R<2>;
	let mut v2062: R<2>;
	let mut v2065: R<2>;
	let mut v2068: R<2>;
	let mut v1319: R<2>;
	let mut v1396: R<1>;
	let mut v1397: R<1>;
	let mut v1401: R<1>;
	let mut v1402: R<1>;
	let mut v1409: R<1>;
	let mut v1410: u32;
	let mut v1641: R<1>;
	let mut v1642: u32;
	let mut v1643: R<1>;
	let mut v1644: R<1>;
	let mut v1646: R<1>;
	let mut v1647: R<1>;
	let mut v1648: R<1>;
	let mut v1649: R<1>;
	let mut v1650: R<1>;
	let mut v1653: R<1>;
	let mut v1654: R<1>;
	let mut v1655: R<1>;
	let mut v1658: R<1>;
	let mut v1659: u32;
	let mut v1663: R<1>;
	let mut v1664: R<1>;
	let mut v1666: R<1>;
	let mut v1667: R<1>;
	let mut v1671: R<1>;
	let mut v1674: R<1>;
	let mut v1675: bool;
	let mut v2045: R<1>;
	let mut v2069: R<2>;
	let mut v1411: R<1>;
	let mut v1413: R<1>;
	let mut v1414: R<1>;
	let mut v1415: R<1>;
	let mut v1417: R<1>;
	let mut v1419: R<1>;
	let mut v1420: u32;
	let mut v2076: R<1>;
	let mut v2077: R<2>;
	let mut v2078: R<1>;
	let mut v2073: R<1>;
	let mut v1424: R<2>;
	let mut v1425: R<1>;
	let mut v1427: R<1>;
	let mut v1428: R<1>;
	let mut v1432: R<2>;
	let mut v1433: R<1>;
	let mut v1464: u32;
	let mut v1439: R<2>;
	let mut v1443: R<1>;
	let mut v1444: R<1>;
	let mut v1448: R<2>;
	let mut v1452: u32;
	let mut v1688: bool;
	let mut v2079: bool;
	let mut v2074: R<1>;
	let mut v1406: R<2>;
	let mut v1455: u32;
	let mut v1456: u32;
	let mut v1690: u32;
	let mut v1691: R<1>;
	let mut v1692: u32;
	let mut v1704: R<1>;
	let mut v1705: u32;
	let mut v2082: R<1>;
	let mut v2083: R<1>;
	let mut v2084: bool;
	let mut v2096: R<2>;
	let mut v2099: R<1>;
	let mut v2100: u32;
	let mut v2130: R<1>;
	let mut v2131: u32;
	let mut v1459: u64;
	let mut v1460: u32;
	let mut v1462: u32;
	let mut v1696: u32;
	let mut v1697: R<1>;
	let mut v1700: R<1>;
	let mut v1701: R<1>;
	let mut v1707: R<2>;
	let mut v1708: R<1>;
	let mut v1710: R<1>;
	let mut v1711: R<1>;
	let mut v1712: R<1>;
	let mut v1715: R<2>;
	let mut v1717: R<2>;
	let mut v1719: R<2>;
	let mut v1722: R<1>;
	let mut v1724: R<1>;
	let mut v1725: R<1>;
	let mut v1726: R<1>;
	let mut v1727: R<1>;
	let mut v1728: R<1>;
	let mut v1729: R<1>;
	let mut v1730: R<2>;
	let mut v1731: bool;
	let mut v2088: R<1>;
	let mut v2101: R<1>;
	let mut v2102: R<1>;
	let mut v2104: R<1>;
	let mut v2105: R<1>;
	let mut v2106: R<1>;
	let mut v2108: R<1>;
	let mut v2110: R<1>;
	let mut v2111: u32;
	let mut v2132: R<1>;
	let mut v2133: R<1>;
	let mut v2135: R<1>;
	let mut v2136: R<1>;
	let mut v2137: R<1>;
	let mut v2139: R<1>;
	let mut v2141: R<1>;
	let mut v2142: u32;
	let mut v1475: u32;
	let mut v1737: u32;
	let mut v1744: R<2>;
	let mut v1752: R<1>;
	let mut v1753: R<2>;
	let mut v1754: R<1>;
	let mut v1747: R<1>;
	let mut v2092: R<2>;
	let mut v2115: R<2>;
	let mut v2116: R<1>;
	let mut v2118: R<2>;
	let mut v2121: R<2>;
	let mut v2122: R<1>;
	let mut v2123: u32;
	let mut v2148: R<1>;
	let mut v2149: bool;
	let mut v1738: u32;
	let mut v1755: bool;
	let mut v1748: R<1>;
	let mut v1749: R<2>;
	let mut v1750: u64;
	let mut v2153: R<2>;
	let mut v2154: R<1>;
	let mut v1760: R<2>;
	let mut v1762: R<1>;
	let mut v1763: R<1>;
	let mut v1764: bool;
	let mut v1757: R<1>;
	let mut v1803: R<1>;
	let mut v1804: u32;
	let mut v1843: R<1>;
	let mut v1844: u32;
	let mut v2251: R<1>;
	let mut v1768: R<1>;
	let mut v1758: R<2>;
	let mut v1776: R<1>;
	let mut v1777: R<2>;
	let mut v1778: R<1>;
	let mut v1805: R<1>;
	let mut v1807: R<1>;
	let mut v1808: R<1>;
	let mut v1809: R<1>;
	let mut v1811: R<1>;
	let mut v1813: R<1>;
	let mut v1814: u32;
	let mut v1845: R<1>;
	let mut v1847: R<1>;
	let mut v1848: R<1>;
	let mut v1849: R<1>;
	let mut v1851: R<1>;
	let mut v1853: R<1>;
	let mut v1854: u32;
	let mut v2252: R<1>;
	let mut v2253: bool;
	let mut v2162: R<1>;
	let mut v2163: R<1>;
	let mut v2167: R<1>;
	let mut v2168: R<1>;
	let mut v2175: R<1>;
	let mut v2176: u32;
	let mut v1773: R<2>;
	let mut v1779: bool;
	let mut v1818: R<1>;
	let mut v1820: R<2>;
	let mut v1823: R<2>;
	let mut v1824: R<1>;
	let mut v1825: u32;
	let mut v1827: R<2>;
	let mut v2255: u32;
	let mut v2256: R<1>;
	let mut v2258: R<1>;
	let mut v2177: R<1>;
	let mut v2179: R<1>;
	let mut v2180: R<1>;
	let mut v2181: R<1>;
	let mut v2183: R<1>;
	let mut v2185: R<1>;
	let mut v2186: u32;
	let mut v1784: R<2>;
	let mut v1786: R<1>;
	let mut v1787: R<1>;
	let mut v1788: bool;
	let mut v1781: R<1>;
	let mut v1830: R<2>;
	let mut v1831: R<2>;
	let mut v1834: R<2>;
	let mut v1835: R<1>;
	let mut v1836: u32;
	let mut v1837: u32;
	let mut v1838: R<2>;
	let mut v1839: R<1>;
	let mut v1840: u32;
	let mut v1862: R<2>;
	let mut v1863: R<1>;
	let mut v2261: R<1>;
	let mut v2262: u32;
	let mut v2263: u32;
	let mut v2264: u32;
	let mut v2190: R<2>;
	let mut v2191: R<1>;
	let mut v2193: R<1>;
	let mut v2194: R<1>;
	let mut v2198: R<2>;
	let mut v2199: R<1>;
	let mut v2230: u32;
	let mut v2205: R<2>;
	let mut v2209: R<1>;
	let mut v2210: R<1>;
	let mut v2214: R<2>;
	let mut v2218: u32;
	let mut v1792: R<1>;
	let mut v1782: R<1>;
	let mut v1958: R<1>;
	let mut v1959: u32;
	let mut v2172: R<2>;
	let mut v2221: u32;
	let mut v2222: u32;
	let mut v1797: R<2>;
	let mut v1964: u32;
	let mut v1871: R<1>;
	let mut v1872: R<1>;
	let mut v1876: R<1>;
	let mut v1877: R<1>;
	let mut v1885: R<1>;
	let mut v1886: u32;
	let mut v2271: u64;
	let mut v2272: u32;
	let mut v2273: u64;
	let mut v2225: u64;
	let mut v2226: u32;
	let mut v2228: u32;
	let mut v1887: R<1>;
	let mut v1889: R<1>;
	let mut v1890: R<1>;
	let mut v1891: R<1>;
	let mut v1893: R<1>;
	let mut v1895: R<1>;
	let mut v1896: u32;
	let mut v2278: u64;
	let mut v2376: u64;
	let mut v2377: u32;
	let mut v2381: R<1>;
	let mut v2382: R<1>;
	let mut v2383: R<1>;
	let mut v2379: bool;
	let mut v2241: u32;
	let mut v1900: R<2>;
	let mut v1901: R<1>;
	let mut v1903: R<1>;
	let mut v1904: R<1>;
	let mut v1908: R<2>;
	let mut v1909: R<1>;
	let mut v1940: u32;
	let mut v1915: R<2>;
	let mut v1919: R<1>;
	let mut v1920: R<1>;
	let mut v1924: R<2>;
	let mut v1928: u32;
	let mut v2279: u64;
	let mut v2282: bool;
	let mut v2384: bool;
	let mut v2749: u64;
	let mut v2753: u64;
	let mut v2751: u64;
	let mut v1881: R<2>;
	let mut v1882: R<2>;
	let mut v1931: u32;
	let mut v1932: u32;
	let mut v2288: u32;
	let mut v2389: R<1>;
	let mut v2390: R<1>;
	let mut v2391: bool;
	let mut v2386: R<1>;
	let mut v1935: u64;
	let mut v1936: u32;
	let mut v1938: u32;
	let mut v2289: u64;
	let mut v2292: u64;
	let mut v2294: i64;
	let mut v2296: i64;
	let mut v2297: i64;
	let mut v2300: u64;
	let mut v2394: u64;
	let mut v2397: R<2>;
	let mut v2399: R<2>;
	let mut v2400: R<1>;
	let mut v2401: R<1>;
	let mut v2402: R<1>;
	let mut v2404: R<2>;
	let mut v2407: R<1>;
	let mut v2408: R<1>;
	let mut v2411: R<1>;
	let mut v2757: u32;
	let mut v1950: u32;
	let mut v2306: u64;
	let mut v2334: R<1>;
	let mut v2415: R<1>;
	let mut v2418: u32;
	let mut v2425: u32;
	let mut v2420: u32;
	let mut v2422: R<1>;
	let mut v2423: bool;
	let mut v2759: R<1>;
	let mut v2760: R<1>;
	let mut v2761: R<1>;
	let mut v2307: u64;
	let mut v2311: i64;
	let mut v2312: u64;
	let mut v2335: R<1>;
	let mut v2336: bool;
	let mut v2762: bool;
	let mut v2319: u64;
	let mut v2339: u32;
	let mut v2465: R<1>;
	let mut v2436: R<1>;
	let mut v2437: R<1>;
	let mut v2767: R<1>;
	let mut v2768: R<1>;
	let mut v2769: bool;
	let mut v2764: R<1>;
	let mut v2320: u64;
	let mut v2327: u32;
	let mut v2466: R<1>;
	let mut v2467: bool;
	let mut v2438: bool;
	let mut v2775: R<1>;
	let mut v2777: R<1>;
	let mut v2778: R<1>;
	let mut v2781: R<1>;
	let mut v2342: u32;
	let mut v2343: u32;
	let mut v3273: u32;
	let mut v3276: i64;
	let mut v3279: i32;
	let mut v3283: u32;
	let mut v2469: u32;
	let mut v2471: u32;
	let mut v2445: R<1>;
	let mut v2446: R<1>;
	let mut v2447: bool;
	let mut v2785: R<1>;
	let mut v2788: u32;
	let mut v2795: u32;
	let mut v2790: u32;
	let mut v2792: R<1>;
	let mut v2793: bool;
	let mut v2344: u64;
	let mut v2347: u64;
	let mut v2349: i64;
	let mut v2351: i64;
	let mut v2352: i64;
	let mut v2356: u32;
	let mut v2358: i64;
	let mut v2360: u32;
	let mut v2474: u64;
	let mut v2453: R<1>;
	let mut v2454: R<1>;
	let mut v2440: R<1>;
	let mut v2441: u32;
	let mut v2366: u32;
	let mut v2477: u32;
	let mut v2478: u64;
	let mut v2483: u32;
	let mut v2460: R<1>;
	let mut v2835: R<1>;
	let mut v2806: R<1>;
	let mut v2807: R<1>;
	let mut v2479: u32;
	let mut v2480: u64;
	let mut v2484: u32;
	let mut v2836: R<1>;
	let mut v2837: bool;
	let mut v2808: bool;
	let mut v2491: u32;
	let mut v2492: u32;
	let mut v2839: u32;
	let mut v2841: u32;
	let mut v2815: R<1>;
	let mut v2816: R<1>;
	let mut v2817: bool;
	let mut v2493: R<1>;
	let mut v2494: R<1>;
	let mut v2495: R<1>;
	let mut v2496: u64;
	let mut v2499: R<2>;
	let mut v2500: R<2>;
	let mut v2501: R<2>;
	let mut v2503: R<1>;
	let mut v2504: R<1>;
	let mut v2505: R<2>;
	let mut v2506: R<2>;
	let mut v2508: R<1>;
	let mut v2509: R<2>;
	let mut v2510: R<1>;
	let mut v2511: R<1>;
	let mut v2512: bool;
	let mut v2848: i64;
	let mut v2850: i64;
	let mut v2851: i64;
	let mut v2855: u32;
	let mut v2844: u64;
	let mut v2823: R<1>;
	let mut v2824: R<1>;
	let mut v2810: R<1>;
	let mut v2811: u32;
	let mut v2516: R<2>;
	let mut v2517: R<2>;
	let mut v2523: R<1>;
	let mut v2524: R<2>;
	let mut v2525: R<1>;
	let mut v2520: R<1>;
	let mut v2858: u32;
	let mut v2859: u64;
	let mut v2864: u32;
	let mut v2830: R<1>;
	let mut v2526: bool;
	let mut v2521: R<1>;
	let mut v2860: u32;
	let mut v2861: u64;
	let mut v2533: R<1>;
	let mut v2534: R<1>;
	let mut v2535: bool;
	let mut v2528: R<1>;
	let mut v2569: R<2>;
	let mut v2572: R<1>;
	let mut v2573: u32;
	let mut v2604: R<1>;
	let mut v2605: u32;
	let mut v2871: i64;
	let mut v2873: i64;
	let mut v2874: i64;
	let mut v2877: u64;
	let mut v2881: u32;
	let mut v2539: R<1>;
	let mut v2529: R<2>;
	let mut v2530: R<2>;
	let mut v2546: R<1>;
	let mut v2547: R<2>;
	let mut v2548: R<1>;
	let mut v2574: R<1>;
	let mut v2575: R<1>;
	let mut v2577: R<1>;
	let mut v2578: R<1>;
	let mut v2579: R<1>;
	let mut v2581: R<1>;
	let mut v2583: R<1>;
	let mut v2584: u32;
	let mut v2606: R<1>;
	let mut v2607: R<1>;
	let mut v2609: R<1>;
	let mut v2610: R<1>;
	let mut v2611: R<1>;
	let mut v2613: R<1>;
	let mut v2615: R<1>;
	let mut v2616: u32;
	let mut v2890: u32;
	let mut v2891: u64;
	let mut v2883: u32;
	let mut v2884: u64;
	let mut v2885: R<2>;
	let mut v2543: R<2>;
	let mut v2549: bool;
	let mut v2588: R<2>;
	let mut v2589: R<1>;
	let mut v2591: R<2>;
	let mut v2594: R<2>;
	let mut v2595: R<1>;
	let mut v2596: u32;
	let mut v2622: R<1>;
	let mut v2623: bool;
	let mut v2892: u32;
	let mut v2893: u64;
	let mut v2900: u32;
	let mut v2901: u32;
	let mut v2555: R<1>;
	let mut v2556: R<1>;
	let mut v2557: bool;
	let mut v2551: R<1>;
	let mut v2600: R<2>;
	let mut v2627: R<2>;
	let mut v2628: R<1>;
	let mut v2902: R<1>;
	let mut v2904: R<1>;
	let mut v2905: R<1>;
	let mut v2906: u64;
	let mut v2910: R<1>;
	let mut v2911: R<1>;
	let mut v2912: R<1>;
	let mut v2913: R<1>;
	let mut v2914: R<1>;
	let mut v2916: R<1>;
	let mut v2917: R<2>;
	let mut v2918: u64;
	let mut v2919: R<2>;
	let mut v2921: R<1>;
	let mut v2922: u32;
	let mut v2561: R<1>;
	let mut v2552: R<1>;
	let mut v2725: R<1>;
	let mut v2927: R<1>;
	let mut v2949: R<1>;
	let mut v2565: R<2>;
	let mut v2726: R<1>;
	let mut v2727: bool;
	let mut v2636: R<1>;
	let mut v2637: R<1>;
	let mut v2641: R<1>;
	let mut v2642: R<1>;
	let mut v2649: R<1>;
	let mut v2650: u32;
	let mut v2928: R<1>;
	let mut v2929: u32;
	let mut v2930: R<1>;
	let mut v2931: R<1>;
	let mut v2933: R<1>;
	let mut v2934: R<1>;
	let mut v2935: R<1>;
	let mut v2936: R<1>;
	let mut v2937: R<1>;
	let mut v2940: R<1>;
	let mut v2941: R<1>;
	let mut v2942: R<1>;
	let mut v2945: R<1>;
	let mut v2946: u32;
	let mut v2950: R<1>;
	let mut v2951: R<1>;
	let mut v2953: R<1>;
	let mut v2954: R<1>;
	let mut v2958: R<1>;
	let mut v2961: R<1>;
	let mut v2962: bool;
	let mut v2729: u32;
	let mut v2730: R<1>;
	let mut v2731: R<1>;
	let mut v2732: R<2>;
	let mut v2734: R<1>;
	let mut v2735: R<2>;
	let mut v2737: R<1>;
	let mut v2651: R<1>;
	let mut v2653: R<1>;
	let mut v2654: R<1>;
	let mut v2655: R<1>;
	let mut v2657: R<1>;
	let mut v2659: R<1>;
	let mut v2660: u32;
	let mut v2740: R<2>;
	let mut v2741: R<1>;
	let mut v2742: u32;
	let mut v2743: u32;
	let mut v2744: u32;
	let mut v2664: R<2>;
	let mut v2665: R<1>;
	let mut v2667: R<1>;
	let mut v2668: R<1>;
	let mut v2672: R<2>;
	let mut v2673: R<1>;
	let mut v2704: u32;
	let mut v2679: R<2>;
	let mut v2683: R<1>;
	let mut v2684: R<1>;
	let mut v2688: R<2>;
	let mut v2692: u32;
	let mut v2975: bool;
	let mut v2646: R<2>;
	let mut v2695: u32;
	let mut v2696: u32;
	let mut v2977: u32;
	let mut v2978: R<1>;
	let mut v2979: u32;
	let mut v2991: R<1>;
	let mut v2992: u32;
	let mut v2699: u64;
	let mut v2700: u32;
	let mut v2702: u32;
	let mut v2983: u32;
	let mut v2984: R<1>;
	let mut v2987: R<1>;
	let mut v2988: R<1>;
	let mut v2994: R<2>;
	let mut v2995: R<1>;
	let mut v2997: R<1>;
	let mut v2998: R<1>;
	let mut v2999: R<1>;
	let mut v3002: R<2>;
	let mut v3004: R<2>;
	let mut v3006: R<2>;
	let mut v3009: R<1>;
	let mut v3011: R<1>;
	let mut v3012: R<1>;
	let mut v3013: R<1>;
	let mut v3014: R<1>;
	let mut v3015: R<1>;
	let mut v3016: R<1>;
	let mut v3017: R<2>;
	let mut v3018: bool;
	let mut v2715: u32;
	let mut v3024: u32;
	let mut v3031: R<2>;
	let mut v3039: R<1>;
	let mut v3040: R<2>;
	let mut v3041: R<1>;
	let mut v3034: R<1>;
	let mut v3025: u32;
	let mut v3042: bool;
	let mut v3035: R<1>;
	let mut v3036: R<2>;
	let mut v3037: u64;
	let mut v3047: R<2>;
	let mut v3049: R<1>;
	let mut v3050: R<1>;
	let mut v3051: bool;
	let mut v3044: R<1>;
	let mut v3090: R<1>;
	let mut v3091: u32;
	let mut v3122: R<1>;
	let mut v3123: u32;
	let mut v3055: R<1>;
	let mut v3045: R<2>;
	let mut v3063: R<1>;
	let mut v3064: R<2>;
	let mut v3065: R<1>;
	let mut v3092: R<1>;
	let mut v3094: R<1>;
	let mut v3095: R<1>;
	let mut v3096: R<1>;
	let mut v3098: R<1>;
	let mut v3100: R<1>;
	let mut v3101: u32;
	let mut v3124: R<1>;
	let mut v3126: R<1>;
	let mut v3127: R<1>;
	let mut v3128: R<1>;
	let mut v3130: R<1>;
	let mut v3132: R<1>;
	let mut v3133: u32;
	let mut v3060: R<2>;
	let mut v3066: bool;
	let mut v3105: R<1>;
	let mut v3107: R<2>;
	let mut v3110: R<2>;
	let mut v3111: R<1>;
	let mut v3112: u32;
	let mut v3114: R<2>;
	let mut v3071: R<2>;
	let mut v3073: R<1>;
	let mut v3074: R<1>;
	let mut v3075: bool;
	let mut v3068: R<1>;
	let mut v3117: R<2>;
	let mut v3118: R<2>;
	let mut v3141: R<2>;
	let mut v3142: R<1>;
	let mut v3079: R<1>;
	let mut v3069: R<1>;
	let mut v3239: R<1>;
	let mut v3084: R<2>;
	let mut v3240: R<1>;
	let mut v3241: bool;
	let mut v3150: R<1>;
	let mut v3151: R<1>;
	let mut v3155: R<1>;
	let mut v3156: R<1>;
	let mut v3164: R<1>;
	let mut v3165: u32;
	let mut v3243: u32;
	let mut v3244: R<1>;
	let mut v3245: R<1>;
	let mut v3248: R<1>;
	let mut v3250: R<1>;
	let mut v3166: R<1>;
	let mut v3168: R<1>;
	let mut v3169: R<1>;
	let mut v3170: R<1>;
	let mut v3172: R<1>;
	let mut v3174: R<1>;
	let mut v3175: u32;
	let mut v3253: R<2>;
	let mut v3254: R<1>;
	let mut v3255: u32;
	let mut v3256: u32;
	let mut v3257: R<2>;
	let mut v3258: R<1>;
	let mut v3259: u32;
	let mut v3179: R<2>;
	let mut v3180: R<1>;
	let mut v3182: R<1>;
	let mut v3183: R<1>;
	let mut v3187: R<2>;
	let mut v3188: R<1>;
	let mut v3219: u32;
	let mut v3194: R<2>;
	let mut v3198: R<1>;
	let mut v3199: R<1>;
	let mut v3203: R<2>;
	let mut v3207: u32;
	let mut v3262: R<1>;
	let mut v3263: u32;
	let mut v3160: R<2>;
	let mut v3161: R<2>;
	let mut v3210: u32;
	let mut v3211: u32;
	let mut v3268: u32;
	let mut v3214: u64;
	let mut v3215: u32;
	let mut v3217: u32;
	let mut v3229: u32;
	'b5: {
		v25 = R([vdupq_n_u32(u32::MAX); 1]);
		v26 = (*cx.argv.add(0) as *const u64).read_unaligned();
		v27 = (*cx.argv.add(1) as *const u64).read_unaligned();
		v28 = (*cx.argv.add(2) as *const u64).read_unaligned();
		v29 = (*cx.argv.add(3) as u64);
		v30 = (*cx.argv.add(4) as *const u64).read_unaligned();
		v31 = (*cx.argv.add(5) as *const u64).read_unaligned();
		v32 = (*cx.argv.add(6) as *const u64).read_unaligned();
		v33 = (*cx.argv.add(7) as *const u64).read_unaligned();
		v34 = (*cx.argv.add(8) as *const u64).read_unaligned();
		v35 = (*cx.argv.add(9) as *const u64).read_unaligned();
		v36 = (*cx.argv.add(10) as *const u64).read_unaligned();
		v37 = (*cx.argv.add(11) as *const u64).read_unaligned();
		v38 = (*cx.argv.add(12) as *const u64).read_unaligned();
		v39 = (*cx.argv.add(13) as *const u64).read_unaligned();
		v40 = (*cx.argv.add(14) as *const u64).read_unaligned();
		v41 = (*cx.argv.add(15) as *const u64).read_unaligned();
		v42 = (*cx.argv.add(16) as *const u64).read_unaligned();
		v43 = (*cx.argv.add(17) as *const u64).read_unaligned();
		v44 = (*cx.argv.add(18) as *const u64).read_unaligned();
		v45 = (*cx.argv.add(19) as *const u64).read_unaligned();
		v46 = (*cx.argv.add(20) as *const u64).read_unaligned();
		v47 = (*cx.argv.add(21) as *const u64).read_unaligned();
		v48 = (*cx.argv.add(22) as *const u64).read_unaligned();
		v49 = (*cx.argv.add(23) as *const u64).read_unaligned();
		v50 = (*cx.argv.add(24) as *const u64).read_unaligned();
		v51 = (*cx.argv.add(25) as *const u64).read_unaligned();
		v52 = (*cx.argv.add(26) as *const u64).read_unaligned();
		v53 = (*cx.argv.add(27) as *const u64).read_unaligned();
		v54 = (*cx.argv.add(28) as *const u32).read_unaligned();
		v59 = (cx.tg as u64 + 0);
		v60 = (cx.tg as u64 + 272);
		v69 = 0u32;
		v75 = 0i64;
		v79 = 0u64;
		v95 = (((v29.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
		v97 = (((v29.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
		v98 = (((v29 as u64)) as *const u32).read_unaligned();
		if ((v53 != 0)) {
			v101 = (if (0u32 as usize) < 3 { cx.l.group[(0u32 as usize)] } else { 0 }) as u32;
			v105 = (((v53.wrapping_add((((v54 as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			if ((v101 >= v105)) {
				return;
			} else {
				v110 = (if (1u32 as usize) < 3 { cx.l.group[(1u32 as usize)] } else { 0 }) as u32;
				v115 = (((v53.wrapping_add((((v54.wrapping_add(1u32) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
				if ((v110 >= v115)) {
					return;
				} else {
					v119 = (if (2u32 as usize) < 3 { cx.l.group[(2u32 as usize)] } else { 0 }) as u32;
					v124 = (((v53.wrapping_add((((v54.wrapping_add(2u32) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
					if ((v119 >= v124)) {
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
	v129 = (if (0u32 as usize) < 3 { cx.l.group[(0u32 as usize)] } else { 0 }) as u32;
	v130 = iota(cx.lid0);
	v131 = (if (0u32 as usize) < 3 { cx.l.block[(0u32 as usize)] } else { 1 }) as u32;
	v132 = (cx.fp as u64 + 16896);
	v133 = (cx.fp as u64 + 22528);
	if3f64f8c70ba2bbf(Cx { fp: cx.fp.wrapping_add(48128), ..cx }, v25, v26, v32, v33, v34, v35, v36, v37, v38, v39, v40, v41, v42, v43, v44, v45, v46, v47, v48, v49, v50, v51, v52);
	v135 = (cx.fp as u64 + 65024);
	{ let f = [(v135 as u64); 16]; core::ptr::copy(f[first(&v25)] as *const u8, (v133 as u64) as *mut u8, 176); }
	{ let f = [(v133 as u64); 16]; core::ptr::copy(f[first(&v25)] as *const u8, (v132 as u64) as *mut u8, 176); }
	v138 = i46b0026be3ff77b2(Cx { fp: cx.fp.wrapping_add(48128), ..cx }, v25, v31, v29, v129);
	if ((v138 == 4294967295u32)) {
		return;
	} else {
		'b16: {
			v142 = ibd779f6dbb644542(Cx { fp: cx.fp.wrapping_add(48128), ..cx }, v25, v31, v29, v138);
			v146 = v27.wrapping_add((((v138.wrapping_mul(v95) as u64)).wrapping_mul(4u64)));
			v149 = v28.wrapping_add(((v138.wrapping_mul(v97) as u64)));
			v155 = ((v138.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v156 = v30.wrapping_add(v155);
			v157 = v31.wrapping_add(v155);
			v158 = v129.wrapping_sub(v142);
			v159 = ceq_r(v130, splat(0u32 as u32));
			v160 = v159;
			v161 = any(&v160);
			if v161 {
				'b17: {
					v163 = v59.wrapping_add(0u64);
					v168 = (((v156.wrapping_add((((0u32.wrapping_add(v98) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
					v169 = (v158 >= v168);
					if v169 {
						v183 = splat(if v169 { u32::MAX } else { 0 });
						break 'b17;
					} else {
						'b24: {
							v180 = (((v157.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
							v181 = (v180 != 0u32);
							if v181 {
								v192 = splat(if v181 { u32::MAX } else { 0 });
								break 'b24;
							} else {
								v188 = (((v157.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
								v190 = bsl_r(v160, splat(if ((v188 != 0u32)) { u32::MAX } else { 0 }), splat(if v181 { u32::MAX } else { 0 }));
								v192 = v190;
								break 'b24;
							}
						}
						v194 = (words1(and_r(v192, splat(1)))[first(&v160)] as i32);
						v196 = bsl_r(v160, splat(if ((v194 != 0)) { u32::MAX } else { 0 }), splat(if v169 { u32::MAX } else { 0 }));
						v183 = v196;
						break 'b17;
					}
				}
				'b27: {
					v184 = (words1(v183)[first(&v160)] != 0);
					if v184 {
						v200 = 1u32;
						break 'b27;
					} else {
						v200 = 0u32;
						break 'b27;
					}
				}
				(((v163 as u64)) as *mut u32).write_unaligned(v200);
				break 'b16;
			} else {
				break 'b16;
			}
		}
		v174 = (((v59.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
		v175 = (v174 != 0u32);
		if v175 {
			return;
		} else {
			'b28: {
				v204 = fla(cx.fp as u64 + 29184, 216);
				v205 = fla(cx.fp as u64 + 36096, 216);
				if1e0436c498d59a7(Cx { fp: cx.fp.wrapping_add(48128), ..cx }, v25, v132, v146, v149, false);
				v207 = fla(cx.fp as u64 + 68096, 216);
				cpy(at((cx.fp as u64 + 36096), iota(0), 216), at((cx.fp as u64 + 68096), iota(0), 216), &v25, 216);
				cpy(at((cx.fp as u64 + 29184), iota(0), 216), at((cx.fp as u64 + 36096), iota(0), 216), &v25, 216);
				v210 = fla(cx.fp as u64 + 43008, 64);
				v211 = v146.wrapping_add(4u64);
				v212 = (((v211 as u64)) as *const u32).read_unaligned();
				v213 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(48128), ..cx }, v25, v132, v212);
				v214 = fla(cx.fp as u64 + 29396, 216);
				v215 = ld_u32(((cx.fp as u64 + 29396)) as *const u8, iota(0), 216);
				v216 = (((cx.fp as u64 + 29396).wrapping_add(first(&v25) as u64 * 216)) as *const u32).read_unaligned();
				v217 = fla(cx.fp as u64 + 45056, 64);
				v219 = splat(if ((v213 == v213)) { u32::MAX } else { 0 });
				v220 = bic_r(v25, v219);
				v221 = any(&v220);
				if v221 {
					i50b13ff54919098f(Cx { fp: cx.fp.wrapping_add(48128), ..cx }, v25, splat64(v213 as u64), splat(v216 as u32));
					v224 = fla(cx.fp as u64 + 51200, 64);
					cpy(at((cx.fp as u64 + 45056), iota(0), 64), at((cx.fp as u64 + 51200), iota(0), 64), &v25, 64);
					break 'b28;
				} else {
					ia271358698530942(Cx { fp: cx.fp.wrapping_add(48128), ..cx }, v25, v213, v216);
					v228 = fla(cx.fp as u64 + 51200, 64);
					cpy(at((cx.fp as u64 + 45056), iota(0), 64), at((cx.fp as u64 + 51200), iota(0), 64), &v25, 64);
					break 'b28;
				}
			}
			'b33: {
				cpy(at((cx.fp as u64 + 43008), iota(0), 64), at((cx.fp as u64 + 45056), iota(0), 64), &v25, 64);
				v232 = (((v211 as u64)) as *const u32).read_unaligned();
				v233 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(48128), ..cx }, v25, v132, v232);
				v235 = (((v146.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
				v236 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(48128), ..cx }, v25, v132, v235);
				v237 = fla(cx.fp as u64 + 48128, 216);
				cpy(at((cx.fp as u64 + 48128), iota(0), 216), at((cx.fp as u64 + 29184), iota(0), 216), &v25, 216);
				v242 = v236.wrapping_add(((((383u32 & ((!63u32)))) as u64)));
				v245 = v242.wrapping_add(((v158.wrapping_mul(84352u32) as u64)));
				v246 = fla(cx.fp as u64 + 48336, 216);
				v247 = ld_u32(((cx.fp as u64 + 48336)) as *const u8, iota(0), 216);
				v248 = (((cx.fp as u64 + 48336).wrapping_add(first(&v25) as u64 * 216)) as *const u32).read_unaligned();
				if ((v248 != 4294967295u32)) {
					v251 = ld_u32(((cx.fp as u64 + 48336)) as *const u8, iota(0), 216);
					v252 = (((cx.fp as u64 + 48336).wrapping_add(first(&v25) as u64 * 216)) as *const u32).read_unaligned();
					v253 = i724a0b838c21070b(Cx { fp: cx.fp.wrapping_add(67584), ..cx }, v25, v237, splat(v252 as u32));
					v254 = (l64(v253)[first(&v25)] as u64);
					v256 = (((v254.wrapping_add(336u64) as u64)) as *const u64).read_unaligned();
					v258 = ((v256 as u32)).wrapping_add(216u32);
					v259 = (!0u32);
					v261 = (((v258 & v259)) as i64);
					v264 = (((v254.wrapping_add(((v258 as u64))) as u64)) as *const i32).read_unaligned();
					v268 = (v261.wrapping_add((((v264 as i64)).wrapping_mul((1i64 as i64)))) as u32);
					v272 = (((v254.wrapping_add(((v258.wrapping_add(4u32) as u64))) as u64)) as *const u32).read_unaligned();
					v273 = 8u32.wrapping_mul(v158);
					if ((v272 > v273)) {
						v282 = v268.wrapping_add(v273);
						v285 = v254.wrapping_add(((v282.wrapping_add(4u32) as u64)));
						v286 = (((v285 as u64)) as *const u32).read_unaligned();
						if ((v286 > 0u32)) {
							v291 = (((v282 & v259)) as i64);
							v294 = (((v254.wrapping_add(((v282 as u64))) as u64)) as *const i32).read_unaligned();
							v298 = (v291.wrapping_add((((v294 as i64)).wrapping_mul((1i64 as i64)))) as u32);
							v299 = (((v285 as u64)) as *const u32).read_unaligned();
							v300 = v298.wrapping_add(v299);
							(v277, v278, v279) = (v298, v253, v300);
							break 'b33;
						} else {
							(v277, v278, v279) = (4294967295u32, v253, 0u32);
							break 'b33;
						}
					} else {
						(v277, v278, v279) = (4294967295u32, v253, 0u32);
						break 'b33;
					}
				} else {
					(v277, v278, v279) = (4294967295u32, splat64(0u64 as u64), 0u32);
					break 'b33;
				}
			}
			'b38: {
				v280 = (v277 != 4294967295u32);
				if v280 {
					v303 = (l64(v278)[first(&v25)] as u64);
					i25a376f8ef026fe4(Cx { fp: cx.fp.wrapping_add(67584), ..cx }, v25, v245, v303, v277, v279, v130, v131);
					break 'b38;
				} else {
					break 'b38;
				}
			}
			'b43: {
				v309 = (((v233.wrapping_add(336u64) as u64)) as *const u64).read_unaligned();
				v310 = (v309 as u32);
				v312 = (((v233.wrapping_add(352u64) as u64)) as *const u64).read_unaligned();
				v313 = (v312 as u32);
				if v161 {
					ibebb5cfbfea26198(Cx { fp: cx.fp.wrapping_add(67584), ..cx }, v160, v245);
					if v280 {
						'b48: {
							v326 = (l64(v278)[first(&v160)] as u64);
							v327 = id434e2b30fdda12d(Cx { fp: cx.fp.wrapping_add(69632), ..cx }, v160, v245, v326, v277, v279, true);
							v328 = (words1(v327)[first(&v160)] != 0);
							v329 = (!v328);
							if v329 {
								ibebb5cfbfea26198(Cx { fp: cx.fp.wrapping_add(69632), ..cx }, v160, v245);
								break 'b48;
							} else {
								break 'b48;
							}
						}
						if v329 {
							ibebb5cfbfea26198(Cx { fp: cx.fp.wrapping_add(67584), ..cx }, v160, v245);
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
				v319 = fla(cx.fp as u64 + 58624, 248);
				v320 = (l64(v237)[first(&v25)] as u64);
				v322 = eq64(v237, splat64(v320 as u64));
				v323 = bic_r(v25, v322);
				v324 = any(&v323);
				if v324 {
					icc878032b313769c(Cx { fp: cx.fp.wrapping_add(67584), ..cx }, v25, v237, splat64(v233 as u64));
					v340 = fla(cx.fp as u64 + 84992, 248);
					cpy(at((cx.fp as u64 + 58624), iota(0), 248), at((cx.fp as u64 + 84992), iota(0), 248), &v25, 248);
					break 'b49;
				} else {
					ib1aa2fb3e3fd58f0(Cx { fp: cx.fp.wrapping_add(67584), ..cx }, v25, v320, v233);
					v344 = fla(cx.fp as u64 + 84992, 248);
					cpy(at((cx.fp as u64 + 58624), iota(0), 248), at((cx.fp as u64 + 84992), iota(0), 248), &v25, 248);
					break 'b49;
				}
			}
			'b55: {
				v347 = fla(cx.fp as u64 + 67840, 248);
				cpy(at((cx.fp as u64 + 67840), iota(0), 248), at((cx.fp as u64 + 58624), iota(0), 248), &v25, 248);
				v349 = ie726af1051036fdd(Cx { fp: cx.fp.wrapping_add(80384), ..cx }, v25, v347);
				v350 = (words1(v349)[first(&v25)] as u32);
				if ((0u32 < v350)) {
					v353 = 0u32;
					'l54: loop {
						'b60: {
							v354 = add_r(splat(v353 as u32), v130);
							v356 = (((v245.wrapping_add(8u64) as u64)) as *const u64).read_unaligned();
							v357 = (v356 as u32);
							v359 = clt_r(v354, v349);
							v360 = bic_r(v25, v359);
							v361 = any(&v359);
							if v361 {
								v378 = i26d405862e6e46e5(Cx { fp: cx.fp.wrapping_add(80384), ..cx }, v359, v347, v354, splat(v158 as u32));
								v381 = v378;
								break 'b60;
							} else {
								v381 = splat64(v75 as u64);
								break 'b60;
							}
						}
						'b72: {
							v382 = bsl_w(v360, splat64((0i64 as i64) as u64), v381);
							v383 = (v357 == 3u32);
							if v383 {
								v388 = splat(if v383 { u32::MAX } else { 0 });
								break 'b72;
							} else {
								v386 = (v357 == 1u32);
								if v386 {
									v397 = cge_r(v354, v349);
									v398 = v397;
									v399 = bic_r(v25, v398);
									v400 = any(&v399);
									if v400 {
										v403 = v245.wrapping_add(24u64);
										v404 = (((v403 as u64)) as *const i64).read_unaligned();
										v405 = sub64(v382, splat64(v404 as u64));
										v406 = (((v403 as u64)) as *const i64).read_unaligned();
										v407 = ge64s(v382, splat64(v406 as u64));
										v409 = and_r(v407, ge64s(v405, splat64((0i64 as i64) as u64)));
										v412 = and_r(v409, lt64s(v405, splat64((4096i64 as i64) as u64)));
										v413 = bic_r(v399, v412);
										v417 = bsl_r(v399, cne_r(bsl_r(v413, splat(4294967295u32 as u32), (lo::<1, 2>(v405))), splat(4294967295u32 as u32)), v397);
										v388 = v417;
										break 'b72;
									} else {
										v388 = v397;
										break 'b72;
									}
								} else {
									v388 = splat(if v386 { u32::MAX } else { 0 });
									break 'b72;
								}
							}
						}
						'b87: {
							v389 = v388;
							v390 = bic_r(v25, v389);
							v391 = bsl_r(v390, splat(0u32 as u32), splat(1u32 as u32));
							v392 = and_r(v130, splat(15));
							v393 = R(core::array::from_fn(|r| vshlq_u32(v130.0[r], vdupq_n_s32(-4))));
							v394 = v131.checked_div(16u32).unwrap_or(0);
							v395 = (v394 <= 1u32);
							if v395 {
								v420 = { let v = words1(v391); let b = bits(&v25); let mut r: Option<u32> = None; for j in 0..16 { if b >> j & 1 != 0 { let x = (v[j] as u32); r = Some(match r { Some(a) => a.min(x), None => x }); } } r.unwrap_or(0u32) };
								v427 = v420;
								break 'b87;
							} else {
								'b96: {
									v422 = { let v = words1(v391); let b = bits(&v25); let mut r: Option<u32> = None; for j in 0..16 { if b >> j & 1 != 0 { let x = (v[j] as u32); r = Some(match r { Some(a) => a.min(x), None => x }); } } r.unwrap_or(0u32) };
									v424 = ceq_r(v392, splat(0u32 as u32));
									v425 = any(&v424);
									if v425 {
										{ let i = words1(v393); stj_u32(v424, splat(v422 as u32), |j| ((0u64.wrapping_add((v59 as u64))).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
										break 'b96;
									} else {
										break 'b96;
									}
								}
								(v438, v439, v440) = (v25, v392, splat(4294967295u32 as u32));
								'l102: loop {
									'b123: {
										v441 = any(&v438);
										if v441 {
											v448 = clt_r(v439, splat(v394 as u32));
											v449 = and_r(v438, v448);
											v450 = any(&v449);
											if v450 {
												v455 = add64(splat64(v59 as u64), mul64(cat_w(v439, R([vdupq_n_u32(0); 1])), splat64(4u64 as u64)));
												v456 = ld_u32((0u64.wrapping_add((v59 as u64))) as *const u8, ix_on(v449, v439), 4);
												v458 = clt_r(v456, v440);
												v459 = and_r(v449, v458);
												v460 = bic_r(v449, v458);
												v461 = ld_u32(base_on(&v459, 0u64.wrapping_add((v59 as u64))), ix_on(v459, v439), 4);
												v463 = bsl_r(v449, bsl_r(v460, v440, v461), v440);
												if v450 {
													v467 = bsl_r(v449, add_r(v439, splat(16u32 as u32)), v439);
													(v438, v439, v440) = (v449, v467, v463);
													continue 'l102;
												} else {
													v443 = v463;
													break 'b123;
												}
											} else {
												v443 = v440;
												break 'b123;
											}
										} else {
											v443 = v440;
											break 'b123;
										}
									}
									v444 = { let v = words1(v443); let b = bits(&v25); let mut r: Option<u32> = None; for j in 0..16 { if b >> j & 1 != 0 { let x = (v[j] as u32); r = Some(match r { Some(a) => a.min(x), None => x }); } } r.unwrap_or(0u32) };
									v427 = v444;
									break 'b87;
								}
							}
						}
						'b101: {
							v428 = (v59 as i64);
							if v161 {
								((((((v428 as u64)).wrapping_add(0u64)) as u64)) as *mut u32).write_unaligned(v427);
								break 'b101;
							} else {
								break 'b101;
							}
						}
						'b136: {
							v478 = ((((((v428 as u64)).wrapping_add(0u64)) as u64)) as *const u32).read_unaligned();
							if ((v478 != 0u32)) {
								'b133: {
									if v361 {
										v488 = i023156818c29dc49(Cx { fp: cx.fp.wrapping_add(80384), ..cx }, v359, v245, v382);
										v491 = v488;
										break 'b133;
									} else {
										v491 = splat64(v79 as u64);
										break 'b133;
									}
								}
								'b160: {
									v492 = bsl_w(v360, splat64(0u64 as u64), v491);
									v494 = lo::<1, 2>(and_r(v492, splat64(65535u64 as u64)));
									if v395 {
										v496 = { let v = words1(v494); let b = bits(&v25); let mut r: Option<u32> = None; for j in 0..16 { if b >> j & 1 != 0 { let x = (v[j] as u32); r = Some(match r { Some(a) => a.wrapping_add(x), None => x }); } } r.unwrap_or(0u32) };
										v503 = v496;
										break 'b160;
									} else {
										'b170: {
											v498 = { let v = words1(v494); let b = bits(&v25); let mut r: Option<u32> = None; for j in 0..16 { if b >> j & 1 != 0 { let x = (v[j] as u32); r = Some(match r { Some(a) => a.wrapping_add(x), None => x }); } } r.unwrap_or(0u32) };
											v500 = ceq_r(v392, splat(0u32 as u32));
											v501 = any(&v500);
											if v501 {
												{ let i = words1(v393); stj_u32(v500, splat(v498 as u32), |j| ((0u64.wrapping_add((v59 as u64))).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
												break 'b170;
											} else {
												break 'b170;
											}
										}
										(v515, v516, v517) = (v25, v392, splat(0u32 as u32));
										'l179: loop {
											'b205: {
												v518 = any(&v515);
												if v518 {
													v525 = clt_r(v516, splat(v394 as u32));
													v526 = and_r(v515, v525);
													v527 = any(&v526);
													if v527 {
														v533 = ld_u32((0u64.wrapping_add((v59 as u64))) as *const u8, ix_on(v526, v516), 4);
														v535 = bsl_r(v526, add_r(v517, v533), v517);
														if v527 {
															v539 = bsl_r(v526, add_r(v516, splat(16u32 as u32)), v516);
															(v515, v516, v517) = (v526, v539, v535);
															continue 'l179;
														} else {
															v520 = v535;
															break 'b205;
														}
													} else {
														v520 = v517;
														break 'b205;
													}
												} else {
													v520 = v517;
													break 'b205;
												}
											}
											v521 = { let v = words1(v520); let b = bits(&v25); let mut r: Option<u32> = None; for j in 0..16 { if b >> j & 1 != 0 { let x = (v[j] as u32); r = Some(match r { Some(a) => a.wrapping_add(x), None => x }); } } r.unwrap_or(0u32) };
											v503 = v521;
											break 'b160;
										}
									}
								}
								'b176: {
									v505 = lo::<1, 2>(shr64(v492, (16u64 as u32) % 64));
									if v395 {
										v542 = { let v = words1(v505); let b = bits(&v25); let mut r: Option<u32> = None; for j in 0..16 { if b >> j & 1 != 0 { let x = (v[j] as u32); r = Some(match r { Some(a) => a.wrapping_add(x), None => x }); } } r.unwrap_or(0u32) };
										v549 = v542;
										break 'b176;
									} else {
										'b187: {
											v544 = { let v = words1(v505); let b = bits(&v25); let mut r: Option<u32> = None; for j in 0..16 { if b >> j & 1 != 0 { let x = (v[j] as u32); r = Some(match r { Some(a) => a.wrapping_add(x), None => x }); } } r.unwrap_or(0u32) };
											v546 = ceq_r(v392, splat(0u32 as u32));
											v547 = any(&v546);
											if v547 {
												{ let i = words1(v393); stj_u32(v546, splat(v544 as u32), |j| ((0u64.wrapping_add((v59 as u64))).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
												break 'b187;
											} else {
												break 'b187;
											}
										}
										(v564, v565, v566) = (v25, v392, splat(0u32 as u32));
										'l202: loop {
											'b239: {
												v567 = any(&v564);
												if v567 {
													v574 = clt_r(v565, splat(v394 as u32));
													v575 = and_r(v564, v574);
													v576 = any(&v575);
													if v576 {
														v582 = ld_u32((0u64.wrapping_add((v59 as u64))) as *const u8, ix_on(v575, v565), 4);
														v584 = bsl_r(v575, add_r(v566, v582), v566);
														if v576 {
															v588 = bsl_r(v575, add_r(v565, splat(16u32 as u32)), v565);
															(v564, v565, v566) = (v575, v588, v584);
															continue 'l202;
														} else {
															v569 = v584;
															break 'b239;
														}
													} else {
														v569 = v566;
														break 'b239;
													}
												} else {
													v569 = v566;
													break 'b239;
												}
											}
											v570 = { let v = words1(v569); let b = bits(&v25); let mut r: Option<u32> = None; for j in 0..16 { if b >> j & 1 != 0 { let x = (v[j] as u32); r = Some(match r { Some(a) => a.wrapping_add(x), None => x }); } } r.unwrap_or(0u32) };
											v549 = v570;
											break 'b176;
										}
									}
								}
								'b199: {
									v550 = fla(cx.fp as u64 + 79360, 4);
									v552 = eq64(v492, splat64(1u64 as u64));
									v553 = bic_r(v25, v552);
									v554 = bsl_r(v553, splat(0u32 as u32), splat(1u32 as u32));
									if v395 {
										v591 = { let v = words1(v554); let b = bits(&v25); let mut r: Option<u32> = None; for j in 0..16 { if b >> j & 1 != 0 { let x = (v[j] as u32); r = Some(match r { Some(a) => a.wrapping_add(x), None => x }); } } r.unwrap_or(0u32) };
										v598 = v591;
										break 'b199;
									} else {
										'b218: {
											v593 = { let v = words1(v554); let b = bits(&v25); let mut r: Option<u32> = None; for j in 0..16 { if b >> j & 1 != 0 { let x = (v[j] as u32); r = Some(match r { Some(a) => a.wrapping_add(x), None => x }); } } r.unwrap_or(0u32) };
											v595 = ceq_r(v392, splat(0u32 as u32));
											v596 = any(&v595);
											if v596 {
												{ let i = words1(v393); stj_u32(v595, splat(v593 as u32), |j| ((0u64.wrapping_add((v59 as u64))).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
												break 'b218;
											} else {
												break 'b218;
											}
										}
										(v609, v610, v611) = (v25, v392, splat(0u32 as u32));
										'l236: loop {
											'b267: {
												v612 = any(&v609);
												if v612 {
													v619 = clt_r(v610, splat(v394 as u32));
													v620 = and_r(v609, v619);
													v621 = any(&v620);
													if v621 {
														v627 = ld_u32((0u64.wrapping_add((v59 as u64))) as *const u8, ix_on(v620, v610), 4);
														v629 = bsl_r(v620, add_r(v611, v627), v611);
														if v621 {
															v633 = bsl_r(v620, add_r(v610, splat(16u32 as u32)), v610);
															(v609, v610, v611) = (v620, v633, v629);
															continue 'l236;
														} else {
															v614 = v629;
															break 'b267;
														}
													} else {
														v614 = v611;
														break 'b267;
													}
												} else {
													v614 = v611;
													break 'b267;
												}
											}
											v615 = { let v = words1(v614); let b = bits(&v25); let mut r: Option<u32> = None; for j in 0..16 { if b >> j & 1 != 0 { let x = (v[j] as u32); r = Some(match r { Some(a) => a.wrapping_add(x), None => x }); } } r.unwrap_or(0u32) };
											v598 = v615;
											break 'b199;
										}
									}
								}
								{ let v: R<1> = splat(v598 as u32); for r in 0..1 { vst1q_u32((((cx.fp as u64 + 79360)) as *mut u32).add(16 * r), v.0[r]); } }
								if v161 {
									'b248: {
										v636 = (words1(v349)[first(&v160)] as u32);
										v637 = v636.wrapping_sub(v353);
										if ((v637 < v131)) {
											v643 = v637;
											break 'b248;
										} else {
											v643 = v131;
											break 'b248;
										}
									}
									v644 = (v643 as u64);
									v645 = (((v245 as u64)) as *const u64).read_unaligned();
									(((v245 as u64)) as *mut u64).write_unaligned(v645.wrapping_add(v644));
									if ((v357 == 1u32)) {
										v650 = v245.wrapping_add(40u64);
										v651 = (v503 as u64);
										v654 = v651.wrapping_add((((v549 as u64)).wrapping_shl(16u64 as u32)));
										v655 = (((v650 as u64)) as *const u64).read_unaligned();
										(((v650 as u64)) as *mut u64).write_unaligned(v655.wrapping_add(v654));
										v658 = v245.wrapping_add(32u64);
										v659 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 79360)) as *const u32).add(16 * r))));
										v660 = (((cx.fp as u64 + 79360).wrapping_add(first(&v160) as u64 * 4)) as *const u32).read_unaligned();
										v661 = (v660 as u64);
										v662 = (((v658 as u64)) as *const u64).read_unaligned();
										(((v658 as u64)) as *mut u64).write_unaligned(v662.wrapping_add(v661));
										break 'b136;
									} else {
										break 'b136;
									}
								} else {
									break 'b136;
								}
							} else {
								if v161 {
									'b149: {
										v667 = (words1(v349)[first(&v160)] as u32);
										if ((v667.wrapping_sub(v353) < v131)) {
											v675 = v667;
											break 'b149;
										} else {
											v673 = v353.wrapping_add(v131);
											v675 = v673;
											break 'b149;
										}
									}
									ibd892bc6b347c2d8(Cx { fp: cx.fp.wrapping_add(80384), ..cx }, v160, v245, v347, v158, v353, v675);
									break 'b136;
								} else {
									break 'b136;
								}
							}
						}
						v485 = v353.wrapping_add(v131);
						if ((v485 < v350)) {
							v353 = v485;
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
				v363 = ld_u32(((cx.fp as u64 + 48336)) as *const u8, iota(0), 216);
				v364 = (((cx.fp as u64 + 48336).wrapping_add(first(&v25) as u64 * 216)) as *const u32).read_unaligned();
				v365 = fla(cx.fp as u64 + 67840, 176);
				cpy(at((cx.fp as u64 + 67840), iota(0), 176), at((cx.fp as u64 + 48128), iota(0), 216), &v25, 176);
				v367 = fla(cx.fp as u64 + 74240, 4);
				{ let v: R<1> = splat(v158 as u32); for r in 0..1 { vst1q_u32((((cx.fp as u64 + 74240)) as *mut u32).add(16 * r), v.0[r]); } }
				v369 = v313.wrapping_add(40u32);
				v373 = (((v233.wrapping_add(((v369.wrapping_add(0u32) as u64))) as u64)) as *const u32).read_unaligned();
				if ((v373 == 0u32)) {
					break 'b61;
				} else {
					v682 = (((v245.wrapping_add(8u64) as u64)) as *const u64).read_unaligned();
					if ((v682 != 3u64)) {
						'b77: {
							if v161 {
								v696 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 74240)) as *const u32).add(16 * r))));
								v697 = (((cx.fp as u64 + 74240).wrapping_add(first(&v160) as u64 * 4)) as *const u32).read_unaligned();
								i0e15ea31eec3dfdb(Cx { fp: cx.fp.wrapping_add(77312), ..cx }, v160, v245, v365, v364, v233, v313, v697, 0u32, v373);
								break 'b77;
							} else {
								break 'b77;
							}
						}
						break 'b61;
					} else {
						'b78: {
							v692 = (((v245 as u64)) as *const u64).read_unaligned();
							if ((v692 < ((v373 as u64)))) {
								v703 = (v692 as u32);
								v706 = v703;
								break 'b78;
							} else {
								v706 = v373;
								break 'b78;
							}
						}
						(v708, v709) = (v25, v130);
						'l86: loop {
							'b100: {
								v710 = any(&v708);
								if v710 {
									v715 = clt_r(v709, splat(v706 as u32));
									v716 = and_r(v708, v715);
									v717 = any(&v716);
									if v717 {
										v720 = i7222eb0c88f4e0a3(Cx { fp: cx.fp.wrapping_add(78848), ..cx }, v716, v233, v369, v709, 1u32);
										v722 = lo::<1, 2>(v720);
										v723 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 74240)) as *const u32).add(16 * r))));
										v724 = (((cx.fp as u64 + 74240).wrapping_add(first(&v716) as u64 * 4)) as *const u32).read_unaligned();
										v725 = i6481f0ce2e8791e9(Cx { fp: cx.fp.wrapping_add(77312), ..cx }, v716, v365, splat(v364 as u32), v722, splat(v724 as u32));
										v729 = i5a040fc981a5d854(Cx { fp: cx.fp.wrapping_add(78336), ..cx }, v716, 0u64, 0u32, v725);
										v730 = v245.wrapping_add(336u64);
										v732 = v729;
										v735 = lo::<1, 2>(and_r(shr64(v732, (8u64 as u32) % 64), splat64(255u64 as u64)));
										v738 = add64(splat64(v730 as u64), mul64(cat_w(v735, R([vdupq_n_u32(0); 1])), splat64(4u64 as u64)));
										v741 = eq64(and_r(v732, splat64(1u64 as u64)), splat64(0u64 as u64));
										v742 = bic_r(v716, v741);
										{ let a = at(0u64.wrapping_add((v730 as u64)), v735, 4); let xs = words1(sub_r(R([vdupq_n_u32(0); 1]), bsl_r(v742, splat((-1i64 as i32) as u32), splat((1i64 as i32) as u32)))); let ys = [0; 16]; let b = bits(&v716); let mut o = [0; 16]; for j in 0..16 { if b >> j & 1 != 0 { o[j] = AtomicU32::from_ptr(a[j] as *mut u32).fetch_add((xs[j] as u32), Relaxed) as _; } } regs1(o) };
										v747 = v245.wrapping_add(51536u64);
										v749 = lo::<1, 2>(shr64(v732, (56u64 as u32) % 64));
										v751 = orr_r(shl64(v732, (8u64 as u32) % 64), splat64(128u64 as u64));
										(v754, v755, v756) = (v716, v751, splat(0u32 as u32));
										'l105: loop {
											'b130: {
												v757 = any(&v754);
												if v757 {
													v774 = eq64(and_r(v755, splat64(9223372036854775808u64 as u64)), splat64(0u64 as u64));
													v775 = and_r(v754, v774);
													v776 = any(&v775);
													if v776 {
														v780 = bsl_w(v775, shl64(v755, (1u64 as u32) % 64), v755);
														v782 = bsl_r(v775, add_r(v756, splat(1u32 as u32)), v756);
														(v754, v755, v756) = (v775, v780, v782);
														continue 'l105;
													} else {
														break 'b130;
													}
												} else {
													break 'b130;
												}
											}
											v759 = add_r(v756, splat(1u32 as u32));
											v760 = mul_r(v749, splat(32u32 as u32));
											v762 = clt_r(v759, splat(32u32 as u32));
											v763 = bic_r(v716, v762);
											i9f0f934d423591fd(Cx { fp: cx.fp.wrapping_add(77312), ..cx }, v716, add64(splat64(v747 as u64), mul64(cat_w(sub_r(add_r(v760, bsl_r(v763, splat(32u32 as u32), v759)), splat(1u32 as u32)), R([vdupq_n_u32(0); 1])), splat64(4u64 as u64))));
											if v717 {
												v786 = bsl_r(v716, add_r(v709, splat(v131 as u32)), v709);
												(v708, v709) = (v716, v786);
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
								if v161 {
									(((v245 as u64)) as *mut u64).write_unaligned(v692.wrapping_sub(((v706 as u64))));
									break 'b116;
								} else {
									break 'b116;
								}
							}
							'b146: {
								if ((v706 != 0u32)) {
									(v800, v801) = (v25, v130);
									'l145: loop {
										v802 = any(&v800);
										if v802 {
											v805 = clt_r(v801, splat(256u32 as u32));
											v806 = and_r(v800, v805);
											v807 = any(&v806);
											if v807 {
												'b184: {
													v810 = v245.wrapping_add(80u64);
													v812 = add64(splat64(v810 as u64), cat_w(v801, R([vdupq_n_u32(0); 1])));
													v813 = ld_u8((0u64.wrapping_add((v810 as u64))) as *const u8, ix_on(v806, v801), 1);
													v816 = cle_r(v813, splat(32u32 as u32));
													v817 = and_r(v806, v816);
													v818 = any(&v817);
													if v818 {
														v821 = icef323da7af5f139(Cx { fp: cx.fp.wrapping_add(77312), ..cx }, v817, v245, v801);
														{ let i = words1(v801); stj_u8(v817, v821, |j| ((0u64.wrapping_add((v810 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
														break 'b184;
													} else {
														break 'b184;
													}
												}
												if v807 {
													v827 = bsl_r(v806, add_r(v801, splat(v131 as u32)), v801);
													(v800, v801) = (v806, v827);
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
				v685 = v245.wrapping_add(8u64);
				v686 = (((v685 as u64)) as *const u64).read_unaligned();
				v687 = (v686 as u32);
				v688 = (((v245 as u64)) as *const u64).read_unaligned();
				if ((v688 >= 128u64)) {
					(v830, v831) = (1u32, v688);
					'l75: loop {
						v832 = v830.wrapping_add(1u32);
						v833 = v831.wrapping_shr(7u64 as u32);
						if ((v833 >= 128u64)) {
							(v830, v831) = (v832, v833);
							continue 'l75;
						} else {
							v836 = v832;
							break 'b76;
						}
					}
				} else {
					v836 = 1u32;
					break 'b76;
				}
			}
			v838 = 2u32.wrapping_add(v836).wrapping_add(256u32);
			(v844, v845) = (0u32, v838);
			'l85: loop {
				'b97: {
					v846 = add_r(splat(v844 as u32), v130);
					v848 = clt_r(v846, splat(256u32 as u32));
					v849 = bic_r(v25, v848);
					v850 = any(&v848);
					if v850 {
						v852 = v245.wrapping_add(336u64);
						v856 = ld_u32((0u64.wrapping_add((v852 as u64))) as *const u8, ix_on(v848, v846), 4);
						v857 = sx64(v856);
						v858 = shl64(v857, ((1i64 as i64) as u32) % 64);
						v861 = eor_r(v858, sar64(v857, ((63i64 as i64) as u32) % 64));
						v864 = v861;
						break 'b97;
					} else {
						v864 = splat64(v79 as u64);
						break 'b97;
					}
				}
				'b113: {
					v865 = bsl_w(v849, splat64(0u64 as u64), v864);
					v866 = fla(cx.fp as u64 + 70400, 8);
					if v850 {
						(v877, v878, v879) = (v848, v865, splat(1u32 as u32));
						'l112: loop {
							v880 = any(&v877);
							if v880 {
								v883 = ge64(v878, splat64(128u64 as u64));
								v884 = and_r(v877, v883);
								v885 = any(&v884);
								if v885 {
									v889 = bsl_r(v884, add_r(v879, splat(1u32 as u32)), v879);
									if v885 {
										v893 = bsl_w(v884, shr64(v878, (7u64 as u32) % 64), v878);
										(v877, v878, v879) = (v884, v893, v889);
										continue 'l112;
									} else {
										v870 = v889;
										break 'b113;
									}
								} else {
									v870 = v879;
									break 'b113;
								}
							} else {
								v870 = v879;
								break 'b113;
							}
						}
					} else {
						v870 = splat(v69 as u32);
						break 'b113;
					}
				}
				'b163: {
					v871 = bsl_r(v849, splat(0u32 as u32), v870);
					v872 = and_r(v130, splat(15));
					v873 = R(core::array::from_fn(|r| vshlq_u32(v130.0[r], vdupq_n_s32(-4))));
					v874 = v131.checked_div(16u32).unwrap_or(0);
					v875 = (v874 <= 1u32);
					if v875 {
						{ let v: R<1> = splat(0u32 as u32); for r in 0..1 { vst1q_u32((((cx.fp as u64 + 74240)) as *mut u32).add(16 * r), v.0[r]); } }
						v897 = v367;
						(v900, v901) = (v871, 1u32);
						'l141: loop {
							v902 = { let v = words1(v900); let l = words1(splat(v901 as u32)); let b = bits(&v25); let f = |j: usize| { let s = ((j as u32).wrapping_sub(l[j]) as usize) % 32; if l[j] <= j as u32 && s < 16 && b >> s & 1 != 0 { v[s] } else { v[j] } }; regs1(core::array::from_fn(f)) };
							v903 = iota(cx.lid0 % 32);
							v905 = cge_r(v903, splat(v901 as u32));
							v906 = bic_r(v25, v905);
							v907 = bsl_r(v906, v900, v902);
							v909 = cge_r(v872, splat(v901 as u32));
							v911 = bsl_r(v909, add_r(v900, v907), v900);
							v912 = v901.wrapping_shl(1u32 as u32);
							if ((v912 < 16u32)) {
								(v900, v901) = (v911, v912);
								continue 'l141;
							} else {
								v916 = v897;
								v917 = { let v = words1(v911); let l = words1(splat(15u32 as u32)); let b = bits(&v25); let f = |j: usize| { let s = (l[j] as usize) % 32; if true && s < 16 && b >> s & 1 != 0 { v[s] } else { 0 } }; regs1(core::array::from_fn(f)) };
								{ let v: R<1> = v917; for r in 0..1 { vst1q_u32((((cx.fp as u64 + 74240)) as *mut u32).add(16 * r), v.0[r]); } }
								v919 = fla(cx.fp as u64 + 73984, 8);
								{ let i = words1(iota(0)); stjf_u32(sub_r(v911, v871), |j| (((cx.fp as u64 + 73984)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
								v922 = fla(cx.fp as u64 + 73988, 8);
								v923 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 74240)) as *const u32).add(16 * r))));
								v924 = (((cx.fp as u64 + 74240).wrapping_add(first(&v25) as u64 * 4)) as *const u32).read_unaligned();
								{ let i = words1(iota(0)); stjf_u32(splat(v924 as u32), |j| (((cx.fp as u64 + 73988)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
								v926 = fla(cx.fp as u64 + 75264, 8);
								cpy(at((cx.fp as u64 + 75264), iota(0), 8), at((cx.fp as u64 + 73984), iota(0), 8), &v25, 8);
								break 'b163;
							}
						}
					} else {
						(v940, v941) = (v871, 1u32);
						'l142: loop {
							v942 = { let v = words1(v940); let l = words1(splat(v941 as u32)); let b = bits(&v25); let f = |j: usize| { let s = ((j as u32).wrapping_sub(l[j]) as usize) % 32; if l[j] <= j as u32 && s < 16 && b >> s & 1 != 0 { v[s] } else { v[j] } }; regs1(core::array::from_fn(f)) };
							v943 = iota(cx.lid0 % 32);
							v945 = cge_r(v943, splat(v941 as u32));
							v946 = bic_r(v25, v945);
							v947 = bsl_r(v946, v940, v942);
							v949 = cge_r(v872, splat(v941 as u32));
							v951 = bsl_r(v949, add_r(v940, v947), v940);
							v952 = v941.wrapping_shl(1u32 as u32);
							if ((v952 < 16u32)) {
								(v940, v941) = (v951, v952);
								continue 'l142;
							} else {
								'b173: {
									{ let v: R<1> = v951; for r in 0..1 { vst1q_u32((((cx.fp as u64 + 74240)) as *mut u32).add(16 * r), v.0[r]); } }
									v958 = ceq_r(v872, splat(15u32 as u32));
									v959 = any(&v958);
									if v959 {
										v963 = add64(splat64(v59 as u64), mul64(cat_w(v873, R([vdupq_n_u32(0); 1])), splat64(4u64 as u64)));
										v964 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 74240)) as *const u32).add(16 * r))));
										{ let i = words1(v873); stj_u32(v958, v964, |j| ((0u64.wrapping_add((v59 as u64))).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
										break 'b173;
									} else {
										break 'b173;
									}
								}
								'b230: {
									if ((v874 <= 16u32)) {
										v972 = clt_r(v872, splat(v874 as u32));
										v973 = bic_r(v25, v972);
										v977 = ld_u32(base_on(&v972, 0u64.wrapping_add((v59 as u64))), ix_on(v972, v872), 4);
										v978 = bsl_r(v973, splat(0u32 as u32), v977);
										(v986, v987) = (v978, 1u32);
										'l194: loop {
											v988 = { let v = words1(v986); let l = words1(splat(v987 as u32)); let b = bits(&v25); let f = |j: usize| { let s = ((j as u32).wrapping_sub(l[j]) as usize) % 32; if l[j] <= j as u32 && s < 16 && b >> s & 1 != 0 { v[s] } else { v[j] } }; regs1(core::array::from_fn(f)) };
											v990 = cge_r(v943, splat(v987 as u32));
											v991 = bic_r(v25, v990);
											v992 = bsl_r(v991, v986, v988);
											v994 = cge_r(v872, splat(v987 as u32));
											v996 = bsl_r(v994, add_r(v986, v992), v986);
											v997 = v987.wrapping_shl(1u32 as u32);
											if ((v997 < 16u32)) {
												(v986, v987) = (v996, v997);
												continue 'l194;
											} else {
												v1001 = fla(cx.fp as u64 + 73984, 8);
												v1002 = sub_r(v996, v978);
												v1004 = { let v = words1(v1002); let l = words1(and_r(v873, splat(15u32 as u32))); let b = bits(&v25); let f = |j: usize| { let s = (l[j] as usize) % 32; if true && s < 16 && b >> s & 1 != 0 { v[s] } else { 0 } }; regs1(core::array::from_fn(f)) };
												v1005 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 74240)) as *const u32).add(16 * r))));
												{ let i = words1(iota(0)); stjf_u32(sub_r(add_r(v1004, v1005), v871), |j| (((cx.fp as u64 + 73984)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
												v1009 = fla(cx.fp as u64 + 73988, 8);
												v1010 = { let v = words1(v996); let l = words1(splat(15u32 as u32)); let b = bits(&v25); let f = |j: usize| { let s = (l[j] as usize) % 32; if true && s < 16 && b >> s & 1 != 0 { v[s] } else { 0 } }; regs1(core::array::from_fn(f)) };
												{ let i = words1(iota(0)); stjf_u32(v1010, |j| (((cx.fp as u64 + 73988)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
												break 'b230;
											}
										}
									} else {
										'b215: {
											if v161 {
												'b233: {
													if v161 {
														if ((0u32 < v874)) {
															(v1032, v1033) = (0u32, 0u32);
															'l247: loop {
																v1036 = v59.wrapping_add((((v1032 as u64)).wrapping_mul(4u64)));
																v1037 = (((v1036 as u64)) as *const u32).read_unaligned();
																(((v1036 as u64)) as *mut u32).write_unaligned(v1033);
																v1039 = v1033.wrapping_add(v1037);
																if v161 {
																	v1052 = v1032.wrapping_add(1u32);
																	if v161 {
																		if ((v1052 < v874)) {
																			(v1032, v1033) = (v1052, v1039);
																			continue 'l247;
																		} else {
																			v1041 = v1039;
																			break 'b233;
																		}
																	} else {
																		v1041 = v1039;
																		break 'b233;
																	}
																} else {
																	v1041 = v1039;
																	break 'b233;
																}
															}
														} else {
															v1041 = 0u32;
															break 'b233;
														}
													} else {
														v1041 = 0u32;
														break 'b233;
													}
												}
												(((v59.wrapping_add((((v874 as u64)).wrapping_mul(4u64))) as u64)) as *mut u32).write_unaligned(v1041);
												break 'b215;
											} else {
												break 'b215;
											}
										}
										v1016 = fla(cx.fp as u64 + 73984, 8);
										v1020 = ld_u32((0u64.wrapping_add((v59 as u64))) as *const u8, v873, 4);
										v1021 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 74240)) as *const u32).add(16 * r))));
										{ let i = words1(iota(0)); stjf_u32(sub_r(add_r(v1020, v1021), v871), |j| (((cx.fp as u64 + 73984)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
										v1025 = fla(cx.fp as u64 + 73988, 8);
										v1029 = (((v59.wrapping_add((((v874 as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
										{ let i = words1(iota(0)); stjf_u32(splat(v1029 as u32), |j| (((cx.fp as u64 + 73988)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
										break 'b230;
									}
								}
								v982 = fla(cx.fp as u64 + 73984, 8);
								v983 = fla(cx.fp as u64 + 75264, 8);
								cpy(at((cx.fp as u64 + 75264), iota(0), 8), at((cx.fp as u64 + 73984), iota(0), 8), &v25, 8);
								break 'b163;
							}
						}
					}
				}
				v929 = fla(cx.fp as u64 + 75264, 8);
				v930 = fla(cx.fp as u64 + 70656, 8);
				cpy(at((cx.fp as u64 + 70656), iota(0), 8), at((cx.fp as u64 + 75264), iota(0), 8), &v25, 8);
				cpy(at((cx.fp as u64 + 70400), iota(0), 8), at((cx.fp as u64 + 70656), iota(0), 8), &v25, 8);
				v933 = fla(cx.fp as u64 + 70404, 8);
				v934 = ld_u32(((cx.fp as u64 + 70404)) as *const u8, iota(0), 8);
				v935 = (((cx.fp as u64 + 70404).wrapping_add(first(&v25) as u64 * 8)) as *const u32).read_unaligned();
				v936 = v845.wrapping_add(v935);
				v937 = v844.wrapping_add(v131);
				if ((v937 < 256u32)) {
					(v844, v845) = (v937, v936);
					continue 'l85;
				} else {
					'b255: {
						if ((v687 == 0u32)) {
							'b207: {
								v1064 = (((v245.wrapping_add(16u64) as u64)) as *const u64).read_unaligned();
								v1065 = (v1064 as u32);
								v1066 = (v1065 as u64);
								if ((v1066 >= 128u64)) {
									(v1071, v1072) = (1u32, v1066);
									'l206: loop {
										v1073 = v1071.wrapping_add(1u32);
										v1074 = v1072.wrapping_shr(7u64 as u32);
										if ((v1074 >= 128u64)) {
											(v1071, v1072) = (v1073, v1074);
											continue 'l206;
										} else {
											v1077 = v1073;
											break 'b207;
										}
									}
								} else {
									v1077 = 1u32;
									break 'b207;
								}
							}
							'b241: {
								if ((0u32 < v1065)) {
									(v1084, v1085) = (0u32, v1077);
									'l240: loop {
										'b269: {
											v1086 = v245.wrapping_add(1360u64);
											v1089 = v1086.wrapping_add((((v1084 as u64)).wrapping_mul(16u64)));
											v1091 = (((v1089.wrapping_add(0u64) as u64)) as *const i64).read_unaligned();
											v1093 = (((v1091 as u64)) as i64);
											v1094 = v1093.wrapping_shl((1i64 as i64) as u32);
											v1097 = (((v1094 ^ v1093.wrapping_shr((63i64 as i64) as u32))) as u64);
											if ((v1097 >= 128u64)) {
												(v1105, v1106) = (1u32, v1097);
												'l268: loop {
													v1107 = v1105.wrapping_add(1u32);
													v1108 = v1106.wrapping_shr(7u64 as u32);
													if ((v1108 >= 128u64)) {
														(v1105, v1106) = (v1107, v1108);
														continue 'l268;
													} else {
														v1111 = v1107;
														break 'b269;
													}
												}
											} else {
												v1111 = 1u32;
												break 'b269;
											}
										}
										'b293: {
											v1113 = (((v1089.wrapping_add(8u64) as u64)) as *const i64).read_unaligned();
											v1114 = (v1113 as u64);
											if ((v1114 >= 128u64)) {
												(v1121, v1122) = (1u32, v1114);
												'l292: loop {
													v1123 = v1121.wrapping_add(1u32);
													v1124 = v1122.wrapping_shr(7u64 as u32);
													if ((v1124 >= 128u64)) {
														(v1121, v1122) = (v1123, v1124);
														continue 'l292;
													} else {
														v1127 = v1123;
														break 'b293;
													}
												}
											} else {
												v1127 = 1u32;
												break 'b293;
											}
										}
										v1129 = v1085.wrapping_add(v1111.wrapping_add(v1127));
										v1130 = v1084.wrapping_add(1u32);
										if ((v1130 < v1065)) {
											(v1084, v1085) = (v1130, v1129);
											continue 'l240;
										} else {
											v1100 = v1129;
											break 'b241;
										}
									}
								} else {
									v1100 = v1077;
									break 'b241;
								}
							}
							v1101 = v936.wrapping_add(v1100);
							v1139 = v1101;
							break 'b255;
						} else {
							if ((v687 == 2u32)) {
								v1142 = (((v245.wrapping_add(48u64) as u64)) as *const u64).read_unaligned();
								v1143 = (v1142 as u32);
								(v1147, v1148, v1149) = (v25, v130, splat(0u32 as u32));
								'l208: loop {
									'b244: {
										v1150 = any(&v1147);
										if v1150 {
											v1155 = clt_r(v1148, splat(v1143 as u32));
											v1156 = and_r(v1147, v1155);
											v1157 = any(&v1156);
											if v1157 {
												v1160 = v245.wrapping_add(18768u64);
												v1163 = add64(splat64(v1160 as u64), mul64(cat_w(v1148, R([vdupq_n_u32(0); 1])), splat64(16u64 as u64)));
												v1165 = ld_u64((0u64.wrapping_add((v1160 as u64)).wrapping_add(0u64)) as *const u8, ix_on(v1156, v1148), 16);
												v1166 = ne64(v1165, splat64((-1i64 as i64) as u64));
												v1167 = v1166;
												v1168 = and_r(v1156, v1167);
												v1170 = ld_u64(base_on(&v1168, 0u64.wrapping_add((v1160 as u64)).wrapping_add(8u64)), ix_on(v1168, v1148), 16);
												v1173 = and_r(v1166, lt64s(splat64((0i64 as i64) as u64), v1170));
												v1174 = bic_r(v1156, v1173);
												v1177 = bsl_r(v1156, add_r(v1149, bsl_r(v1174, splat(0u32 as u32), splat(1u32 as u32))), v1149);
												if v1157 {
													v1181 = bsl_r(v1156, add_r(v1148, splat(v131 as u32)), v1148);
													(v1147, v1148, v1149) = (v1156, v1181, v1177);
													continue 'l208;
												} else {
													v1152 = v1177;
													break 'b244;
												}
											} else {
												v1152 = v1149;
												break 'b244;
											}
										} else {
											v1152 = v1149;
											break 'b244;
										}
									}
									'b272: {
										if v875 {
											v1184 = { let v = words1(v1152); let b = bits(&v25); let mut r: Option<u32> = None; for j in 0..16 { if b >> j & 1 != 0 { let x = (v[j] as u32); r = Some(match r { Some(a) => a.wrapping_add(x), None => x }); } } r.unwrap_or(0u32) };
											v1191 = v1184;
											break 'b272;
										} else {
											'b287: {
												v1186 = { let v = words1(v1152); let b = bits(&v25); let mut r: Option<u32> = None; for j in 0..16 { if b >> j & 1 != 0 { let x = (v[j] as u32); r = Some(match r { Some(a) => a.wrapping_add(x), None => x }); } } r.unwrap_or(0u32) };
												v1188 = ceq_r(v872, splat(0u32 as u32));
												v1189 = any(&v1188);
												if v1189 {
													{ let i = words1(v873); stj_u32(v1188, splat(v1186 as u32), |j| ((0u64.wrapping_add((v59 as u64))).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
													break 'b287;
												} else {
													break 'b287;
												}
											}
											{ let v: R<1> = splat(0u32 as u32); for r in 0..1 { vst1q_u32((((cx.fp as u64 + 74240)) as *mut u32).add(16 * r), v.0[r]); } }
											(v1204, v1205) = (v25, v872);
											'l298: loop {
												'b323: {
													v1206 = any(&v1204);
													if v1206 {
														v1213 = clt_r(v1205, splat(v874 as u32));
														v1214 = and_r(v1204, v1213);
														v1215 = any(&v1214);
														if v1215 {
															v1221 = ld_u32((0u64.wrapping_add((v59 as u64))) as *const u8, ix_on(v1214, v1205), 4);
															v1222 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 74240)) as *const u32).add(16 * r))));
															{ let i = words1(iota(0)); stj_u32(v1214, add_r(v1222, v1221), |j| (((cx.fp as u64 + 74240)).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
															if v1215 {
																v1228 = bsl_r(v1214, add_r(v1205, splat(16u32 as u32)), v1205);
																(v1204, v1205) = (v1214, v1228);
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
												v1208 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 74240)) as *const u32).add(16 * r))));
												v1209 = { let v = words1(v1208); let b = bits(&v25); let mut r: Option<u32> = None; for j in 0..16 { if b >> j & 1 != 0 { let x = (v[j] as u32); r = Some(match r { Some(a) => a.wrapping_add(x), None => x }); } } r.unwrap_or(0u32) };
												v1191 = v1209;
												break 'b272;
											}
										}
									}
									'b297: {
										v1192 = (v1191 as u64);
										if ((v1192 >= 128u64)) {
											(v1231, v1232) = (1u32, v1192);
											'l296: loop {
												v1233 = v1231.wrapping_add(1u32);
												v1234 = v1232.wrapping_shr(7u64 as u32);
												if ((v1234 >= 128u64)) {
													(v1231, v1232) = (v1233, v1234);
													continue 'l296;
												} else {
													v1237 = v1233;
													break 'b297;
												}
											}
										} else {
											v1237 = 1u32;
											break 'b297;
										}
									}
									v1238 = v936.wrapping_add(v1237);
									if ((0u32 < v1143)) {
										(v1245, v1246) = (0u32, v1238);
										'l320: loop {
											'b340: {
												v1247 = add_r(splat(v1245 as u32), v130);
												v1248 = clt_r(v1247, splat(v1143 as u32));
												v1249 = v1248;
												v1250 = v245.wrapping_add(18768u64);
												v1253 = add64(splat64(v1250 as u64), mul64(cat_w(v1247, R([vdupq_n_u32(0); 1])), splat64(16u64 as u64)));
												v1254 = add64(v1253, splat64(0u64 as u64));
												v1255 = ld_u64(base_on(&v1249, 0u64.wrapping_add((v1250 as u64)).wrapping_add(0u64)), ix_on(v1249, v1247), 16);
												v1257 = and_r(v1248, ne64(v1255, splat64((-1i64 as i64) as u64)));
												v1258 = v1257;
												v1259 = add64(v1253, splat64(8u64 as u64));
												v1260 = ld_u64(base_on(&v1258, 0u64.wrapping_add((v1250 as u64)).wrapping_add(8u64)), ix_on(v1258, v1247), 16);
												v1262 = and_r(v1257, lt64s(splat64((0i64 as i64) as u64), v1260));
												v1263 = fla(cx.fp as u64 + 70912, 8);
												v1264 = v1262;
												v1265 = bic_r(v25, v1264);
												v1266 = any(&v1264);
												if v1266 {
													v1270 = ld_u64((0u64.wrapping_add((v1250 as u64)).wrapping_add(0u64)) as *const u8, ix_on(v1264, v1247), 16);
													v1271 = v1270;
													(v1277, v1278, v1279) = (v1264, v1271, splat(1u32 as u32));
													'l339: loop {
														'b359: {
															v1280 = any(&v1277);
															if v1280 {
																v1287 = ge64(v1278, splat64(128u64 as u64));
																v1288 = and_r(v1277, v1287);
																v1289 = any(&v1288);
																if v1289 {
																	v1293 = bsl_r(v1288, add_r(v1279, splat(1u32 as u32)), v1279);
																	if v1289 {
																		v1297 = bsl_w(v1288, shr64(v1278, (7u64 as u32) % 64), v1278);
																		(v1277, v1278, v1279) = (v1288, v1297, v1293);
																		continue 'l339;
																	} else {
																		v1282 = v1293;
																		break 'b359;
																	}
																} else {
																	v1282 = v1279;
																	break 'b359;
																}
															} else {
																v1282 = v1279;
																break 'b359;
															}
														}
														v1283 = ld_u64((0u64.wrapping_add((v1250 as u64)).wrapping_add(8u64)) as *const u8, ix_on(v1264, v1247), 16);
														v1284 = v1283;
														(v1300, v1301, v1302) = (v1264, v1284, splat(1u32 as u32));
														'l372: loop {
															'b397: {
																v1303 = any(&v1300);
																if v1303 {
																	v1309 = ge64(v1301, splat64(128u64 as u64));
																	v1310 = and_r(v1300, v1309);
																	v1311 = any(&v1310);
																	if v1311 {
																		v1315 = bsl_r(v1310, add_r(v1302, splat(1u32 as u32)), v1302);
																		if v1311 {
																			v1319 = bsl_w(v1310, shr64(v1301, (7u64 as u32) % 64), v1301);
																			(v1300, v1301, v1302) = (v1310, v1319, v1315);
																			continue 'l372;
																		} else {
																			v1305 = v1315;
																			break 'b397;
																		}
																	} else {
																		v1305 = v1302;
																		break 'b397;
																	}
																} else {
																	v1305 = v1302;
																	break 'b397;
																}
															}
															v1306 = add_r(v1282, v1305);
															v1274 = v1306;
															break 'b340;
														}
													}
												} else {
													v1274 = splat(v69 as u32);
													break 'b340;
												}
											}
											'b386: {
												v1275 = bsl_r(v1265, splat(0u32 as u32), v1274);
												if v875 {
													{ let v: R<1> = splat(0u32 as u32); for r in 0..1 { vst1q_u32((((cx.fp as u64 + 74240)) as *mut u32).add(16 * r), v.0[r]); } }
													v1323 = v367;
													(v1326, v1327) = (v1275, 1u32);
													'l360: loop {
														v1328 = { let v = words1(v1326); let l = words1(splat(v1327 as u32)); let b = bits(&v25); let f = |j: usize| { let s = ((j as u32).wrapping_sub(l[j]) as usize) % 32; if l[j] <= j as u32 && s < 16 && b >> s & 1 != 0 { v[s] } else { v[j] } }; regs1(core::array::from_fn(f)) };
														v1329 = iota(cx.lid0 % 32);
														v1331 = cge_r(v1329, splat(v1327 as u32));
														v1332 = bic_r(v25, v1331);
														v1333 = bsl_r(v1332, v1326, v1328);
														v1335 = cge_r(v872, splat(v1327 as u32));
														v1337 = bsl_r(v1335, add_r(v1326, v1333), v1326);
														v1338 = v1327.wrapping_shl(1u32 as u32);
														if ((v1338 < 16u32)) {
															(v1326, v1327) = (v1337, v1338);
															continue 'l360;
														} else {
															v1342 = v1323;
															v1343 = { let v = words1(v1337); let l = words1(splat(15u32 as u32)); let b = bits(&v25); let f = |j: usize| { let s = (l[j] as usize) % 32; if true && s < 16 && b >> s & 1 != 0 { v[s] } else { 0 } }; regs1(core::array::from_fn(f)) };
															{ let v: R<1> = v1343; for r in 0..1 { vst1q_u32((((cx.fp as u64 + 74240)) as *mut u32).add(16 * r), v.0[r]); } }
															v1345 = fla(cx.fp as u64 + 73984, 8);
															{ let i = words1(iota(0)); stjf_u32(sub_r(v1337, v1275), |j| (((cx.fp as u64 + 73984)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
															v1348 = fla(cx.fp as u64 + 73988, 8);
															v1349 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 74240)) as *const u32).add(16 * r))));
															v1350 = (((cx.fp as u64 + 74240).wrapping_add(first(&v25) as u64 * 4)) as *const u32).read_unaligned();
															{ let i = words1(iota(0)); stjf_u32(splat(v1350 as u32), |j| (((cx.fp as u64 + 73988)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
															cpy(at((cx.fp as u64 + 75264), iota(0), 8), at((cx.fp as u64 + 73984), iota(0), 8), &v25, 8);
															break 'b386;
														}
													}
												} else {
													(v1364, v1365) = (v1275, 1u32);
													'l361: loop {
														v1366 = { let v = words1(v1364); let l = words1(splat(v1365 as u32)); let b = bits(&v25); let f = |j: usize| { let s = ((j as u32).wrapping_sub(l[j]) as usize) % 32; if l[j] <= j as u32 && s < 16 && b >> s & 1 != 0 { v[s] } else { v[j] } }; regs1(core::array::from_fn(f)) };
														v1367 = iota(cx.lid0 % 32);
														v1369 = cge_r(v1367, splat(v1365 as u32));
														v1370 = bic_r(v25, v1369);
														v1371 = bsl_r(v1370, v1364, v1366);
														v1373 = cge_r(v872, splat(v1365 as u32));
														v1375 = bsl_r(v1373, add_r(v1364, v1371), v1364);
														v1376 = v1365.wrapping_shl(1u32 as u32);
														if ((v1376 < 16u32)) {
															(v1364, v1365) = (v1375, v1376);
															continue 'l361;
														} else {
															'b400: {
																{ let v: R<1> = v1375; for r in 0..1 { vst1q_u32((((cx.fp as u64 + 74240)) as *mut u32).add(16 * r), v.0[r]); } }
																v1382 = ceq_r(v872, splat(15u32 as u32));
																v1383 = any(&v1382);
																if v1383 {
																	v1387 = add64(splat64(v59 as u64), mul64(cat_w(v873, R([vdupq_n_u32(0); 1])), splat64(4u64 as u64)));
																	v1388 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 74240)) as *const u32).add(16 * r))));
																	{ let i = words1(v873); stj_u32(v1382, v1388, |j| ((0u64.wrapping_add((v59 as u64))).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
																	break 'b400;
																} else {
																	break 'b400;
																}
															}
															'b433: {
																if ((v874 <= 16u32)) {
																	v1396 = clt_r(v872, splat(v874 as u32));
																	v1397 = bic_r(v25, v1396);
																	v1401 = ld_u32(base_on(&v1396, 0u64.wrapping_add((v59 as u64))), ix_on(v1396, v872), 4);
																	v1402 = bsl_r(v1397, splat(0u32 as u32), v1401);
																	(v1409, v1410) = (v1402, 1u32);
																	'l416: loop {
																		v1411 = { let v = words1(v1409); let l = words1(splat(v1410 as u32)); let b = bits(&v25); let f = |j: usize| { let s = ((j as u32).wrapping_sub(l[j]) as usize) % 32; if l[j] <= j as u32 && s < 16 && b >> s & 1 != 0 { v[s] } else { v[j] } }; regs1(core::array::from_fn(f)) };
																		v1413 = cge_r(v1367, splat(v1410 as u32));
																		v1414 = bic_r(v25, v1413);
																		v1415 = bsl_r(v1414, v1409, v1411);
																		v1417 = cge_r(v872, splat(v1410 as u32));
																		v1419 = bsl_r(v1417, add_r(v1409, v1415), v1409);
																		v1420 = v1410.wrapping_shl(1u32 as u32);
																		if ((v1420 < 16u32)) {
																			(v1409, v1410) = (v1419, v1420);
																			continue 'l416;
																		} else {
																			v1424 = fla(cx.fp as u64 + 73984, 8);
																			v1425 = sub_r(v1419, v1402);
																			v1427 = { let v = words1(v1425); let l = words1(and_r(v873, splat(15u32 as u32))); let b = bits(&v25); let f = |j: usize| { let s = (l[j] as usize) % 32; if true && s < 16 && b >> s & 1 != 0 { v[s] } else { 0 } }; regs1(core::array::from_fn(f)) };
																			v1428 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 74240)) as *const u32).add(16 * r))));
																			{ let i = words1(iota(0)); stjf_u32(sub_r(add_r(v1427, v1428), v1275), |j| (((cx.fp as u64 + 73984)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
																			v1432 = fla(cx.fp as u64 + 73988, 8);
																			v1433 = { let v = words1(v1419); let l = words1(splat(15u32 as u32)); let b = bits(&v25); let f = |j: usize| { let s = (l[j] as usize) % 32; if true && s < 16 && b >> s & 1 != 0 { v[s] } else { 0 } }; regs1(core::array::from_fn(f)) };
																			{ let i = words1(iota(0)); stjf_u32(v1433, |j| (((cx.fp as u64 + 73988)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
																			break 'b433;
																		}
																	}
																} else {
																	'b429: {
																		if v161 {
																			'b436: {
																				if v161 {
																					if ((0u32 < v874)) {
																						(v1455, v1456) = (0u32, 0u32);
																						'l443: loop {
																							v1459 = v59.wrapping_add((((v1455 as u64)).wrapping_mul(4u64)));
																							v1460 = (((v1459 as u64)) as *const u32).read_unaligned();
																							(((v1459 as u64)) as *mut u32).write_unaligned(v1456);
																							v1462 = v1456.wrapping_add(v1460);
																							if v161 {
																								v1475 = v1455.wrapping_add(1u32);
																								if v161 {
																									if ((v1475 < v874)) {
																										(v1455, v1456) = (v1475, v1462);
																										continue 'l443;
																									} else {
																										v1464 = v1462;
																										break 'b436;
																									}
																								} else {
																									v1464 = v1462;
																									break 'b436;
																								}
																							} else {
																								v1464 = v1462;
																								break 'b436;
																							}
																						}
																					} else {
																						v1464 = 0u32;
																						break 'b436;
																					}
																				} else {
																					v1464 = 0u32;
																					break 'b436;
																				}
																			}
																			(((v59.wrapping_add((((v874 as u64)).wrapping_mul(4u64))) as u64)) as *mut u32).write_unaligned(v1464);
																			break 'b429;
																		} else {
																			break 'b429;
																		}
																	}
																	v1439 = fla(cx.fp as u64 + 73984, 8);
																	v1443 = ld_u32((0u64.wrapping_add((v59 as u64))) as *const u8, v873, 4);
																	v1444 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 74240)) as *const u32).add(16 * r))));
																	{ let i = words1(iota(0)); stjf_u32(sub_r(add_r(v1443, v1444), v1275), |j| (((cx.fp as u64 + 73984)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
																	v1448 = fla(cx.fp as u64 + 73988, 8);
																	v1452 = (((v59.wrapping_add((((v874 as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
																	{ let i = words1(iota(0)); stjf_u32(splat(v1452 as u32), |j| (((cx.fp as u64 + 73988)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
																	break 'b433;
																}
															}
															v1406 = fla(cx.fp as u64 + 73984, 8);
															cpy(at((cx.fp as u64 + 75264), iota(0), 8), at((cx.fp as u64 + 73984), iota(0), 8), &v25, 8);
															break 'b386;
														}
													}
												}
											}
											v1354 = fla(cx.fp as u64 + 71168, 8);
											cpy(at((cx.fp as u64 + 71168), iota(0), 8), at((cx.fp as u64 + 75264), iota(0), 8), &v25, 8);
											cpy(at((cx.fp as u64 + 70912), iota(0), 8), at((cx.fp as u64 + 71168), iota(0), 8), &v25, 8);
											v1357 = fla(cx.fp as u64 + 70916, 8);
											v1358 = ld_u32(((cx.fp as u64 + 70916)) as *const u8, iota(0), 8);
											v1359 = (((cx.fp as u64 + 70916).wrapping_add(first(&v25) as u64 * 8)) as *const u32).read_unaligned();
											v1360 = v1246.wrapping_add(v1359);
											v1361 = v1245.wrapping_add(v131);
											if ((v1361 < v1143)) {
												(v1245, v1246) = (v1361, v1360);
												continue 'l320;
											} else {
												v1139 = v1360;
												break 'b255;
											}
										}
									} else {
										v1139 = v1238;
										break 'b255;
									}
								}
							} else {
								'b229: {
									v1145 = (v687 == 1u32);
									if v1145 {
										v1485 = v245.wrapping_add(2384u64);
										v1489 = v1485;
										break 'b229;
									} else {
										v1487 = v245.wrapping_add(51536u64);
										v1489 = v1487;
										break 'b229;
									}
								}
								'b260: {
									if v1145 {
										v1493 = 4096u32;
										break 'b260;
									} else {
										v1493 = 8192u32;
										break 'b260;
									}
								}
								(v1495, v1496, v1497) = (v25, v130, splat(0u32 as u32));
								'l275: loop {
									'b301: {
										v1498 = any(&v1495);
										if v1498 {
											v1503 = clt_r(v1496, splat(v1493 as u32));
											v1504 = and_r(v1495, v1503);
											v1505 = any(&v1504);
											if v1505 {
												v1511 = ld_u32((0u64.wrapping_add((v1489 as u64))) as *const u8, ix_on(v1504, v1496), 4);
												v1513 = cne_r(v1511, splat(0u32 as u32));
												v1514 = bic_r(v1504, v1513);
												v1517 = bsl_r(v1504, add_r(v1497, bsl_r(v1514, splat(0u32 as u32), splat(1u32 as u32))), v1497);
												if v1505 {
													v1521 = bsl_r(v1504, add_r(v1496, splat(v131 as u32)), v1496);
													(v1495, v1496, v1497) = (v1504, v1521, v1517);
													continue 'l275;
												} else {
													v1500 = v1517;
													break 'b301;
												}
											} else {
												v1500 = v1497;
												break 'b301;
											}
										} else {
											v1500 = v1497;
											break 'b301;
										}
									}
									'b324: {
										if v875 {
											v1524 = { let v = words1(v1500); let b = bits(&v25); let mut r: Option<u32> = None; for j in 0..16 { if b >> j & 1 != 0 { let x = (v[j] as u32); r = Some(match r { Some(a) => a.wrapping_add(x), None => x }); } } r.unwrap_or(0u32) };
											v1531 = v1524;
											break 'b324;
										} else {
											'b337: {
												v1526 = { let v = words1(v1500); let b = bits(&v25); let mut r: Option<u32> = None; for j in 0..16 { if b >> j & 1 != 0 { let x = (v[j] as u32); r = Some(match r { Some(a) => a.wrapping_add(x), None => x }); } } r.unwrap_or(0u32) };
												v1528 = ceq_r(v872, splat(0u32 as u32));
												v1529 = any(&v1528);
												if v1529 {
													{ let i = words1(v873); stj_u32(v1528, splat(v1526 as u32), |j| ((0u64.wrapping_add((v59 as u64))).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
													break 'b337;
												} else {
													break 'b337;
												}
											}
											{ let v: R<1> = splat(0u32 as u32); for r in 0..1 { vst1q_u32((((cx.fp as u64 + 74240)) as *mut u32).add(16 * r), v.0[r]); } }
											(v1544, v1545) = (v25, v872);
											'l343: loop {
												'b367: {
													v1546 = any(&v1544);
													if v1546 {
														v1553 = clt_r(v1545, splat(v874 as u32));
														v1554 = and_r(v1544, v1553);
														v1555 = any(&v1554);
														if v1555 {
															v1561 = ld_u32((0u64.wrapping_add((v59 as u64))) as *const u8, ix_on(v1554, v1545), 4);
															v1562 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 74240)) as *const u32).add(16 * r))));
															{ let i = words1(iota(0)); stj_u32(v1554, add_r(v1562, v1561), |j| (((cx.fp as u64 + 74240)).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
															if v1555 {
																v1568 = bsl_r(v1554, add_r(v1545, splat(16u32 as u32)), v1545);
																(v1544, v1545) = (v1554, v1568);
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
												v1548 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 74240)) as *const u32).add(16 * r))));
												v1549 = { let v = words1(v1548); let b = bits(&v25); let mut r: Option<u32> = None; for j in 0..16 { if b >> j & 1 != 0 { let x = (v[j] as u32); r = Some(match r { Some(a) => a.wrapping_add(x), None => x }); } } r.unwrap_or(0u32) };
												v1531 = v1549;
												break 'b324;
											}
										}
									}
									'b342: {
										v1532 = (v1531 as u64);
										if ((v1532 >= 128u64)) {
											(v1571, v1572) = (1u32, v1532);
											'l341: loop {
												v1573 = v1571.wrapping_add(1u32);
												v1574 = v1572.wrapping_shr(7u64 as u32);
												if ((v1574 >= 128u64)) {
													(v1571, v1572) = (v1573, v1574);
													continue 'l341;
												} else {
													v1577 = v1573;
													break 'b342;
												}
											}
										} else {
											v1577 = 1u32;
											break 'b342;
										}
									}
									'b364: {
										if v1145 {
											v1584 = (((v245.wrapping_add(24u64) as u64)) as *const i64).read_unaligned();
											v1586 = (((v1584 as u64)) as i64);
											v1587 = v1586.wrapping_shl((1i64 as i64) as u32);
											v1590 = (((v1587 ^ v1586.wrapping_shr((63i64 as i64) as u32))) as u64);
											if ((v1590 >= 128u64)) {
												(v1603, v1604) = (1u32, v1590);
												'l377: loop {
													v1605 = v1603.wrapping_add(1u32);
													v1606 = v1604.wrapping_shr(7u64 as u32);
													if ((v1606 >= 128u64)) {
														(v1603, v1604) = (v1605, v1606);
														continue 'l377;
													} else {
														v1594 = v1605;
														break 'b364;
													}
												}
											} else {
												v1594 = 1u32;
												break 'b364;
											}
										} else {
											v1594 = 0u32;
											break 'b364;
										}
									}
									v1596 = v936.wrapping_add(v1577.wrapping_add(v1594));
									v1597 = (v1489 as u64);
									v1598 = fla(cx.fp as u64 + 73984, 8);
									st64n((cx.fp as u64 + 73984) as u64, splat64(v59 as u64));
									{ let v: R<1> = splat(0u32 as u32); for r in 0..1 { vst1q_u32((((cx.fp as u64 + 74240)) as *mut u32).add(16 * r), v.0[r]); } }
									if ((0u32 < v1493)) {
										(v1613, v1614) = (0u32, v1596);
										'l391: loop {
											'b412: {
												v1615 = add_r(splat(v1613 as u32), v130);
												v1617 = clt_r(v1615, splat(v1493 as u32));
												v1618 = bic_r(v25, v1617);
												v1619 = (v1597 as u64);
												v1623 = ld_u32(base_on(&v1617, 0u64.wrapping_add((v1619 as u64))), ix_on(v1617, v1615), 4);
												v1624 = bsl_r(v1618, splat(0u32 as u32), v1623);
												v1626 = cne_r(v1624, splat(0u32 as u32));
												v1627 = bic_r(v25, v1626);
												v1629 = bsl_r(v1627, splat(0u32 as u32), add_r(v1615, splat(1u32 as u32)));
												v1630 = ld64n((cx.fp as u64 + 73984) as u64);
												v1631 = (((cx.fp as u64 + 73984).wrapping_add(first(&v25) as u64 * 8)) as *const u64).read_unaligned();
												v1632 = fla(cx.fp as u64 + 79360, 4);
												{ let v: R<1> = splat(1u32 as u32); for r in 0..1 { vst1q_u32((((cx.fp as u64 + 79360)) as *mut u32).add(16 * r), v.0[r]); } }
												v1634 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 79360)) as *const u32).add(16 * r))));
												v1635 = (((cx.fp as u64 + 79360).wrapping_add(first(&v25) as u64 * 4)) as *const u32).read_unaligned();
												if ((v1635 < 16u32)) {
													v1640 = v1629;
													'l411: loop {
														v1641 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 79360)) as *const u32).add(16 * r))));
														v1642 = (((cx.fp as u64 + 79360).wrapping_add(first(&v25) as u64 * 4)) as *const u32).read_unaligned();
														v1643 = { let v = words1(v1640); let l = words1(splat(v1642 as u32)); let b = bits(&v25); let f = |j: usize| { let s = ((j as u32).wrapping_sub(l[j]) as usize) % 32; if l[j] <= j as u32 && s < 16 && b >> s & 1 != 0 { v[s] } else { v[j] } }; regs1(core::array::from_fn(f)) };
														v1644 = iota(cx.lid0 % 32);
														v1646 = cge_r(v1644, splat(v1642 as u32));
														v1647 = bic_r(v25, v1646);
														v1648 = bsl_r(v1647, v1640, v1643);
														v1649 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 79360)) as *const u32).add(16 * r))));
														v1650 = cge_r(v872, v1649);
														v1653 = and_r(v1650, cgt_r(v1648, v1640));
														v1654 = bsl_r(v1653, v1648, v1640);
														v1655 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 79360)) as *const u32).add(16 * r))));
														{ let v: R<1> = R(core::array::from_fn(|r| vshlq_u32(v1655.0[r], vdupq_n_s32((((1u32 as u32) % 32) as i32))))); for r in 0..1 { vst1q_u32((((cx.fp as u64 + 79360)) as *mut u32).add(16 * r), v.0[r]); } }
														v1658 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 79360)) as *const u32).add(16 * r))));
														v1659 = (((cx.fp as u64 + 79360).wrapping_add(first(&v25) as u64 * 4)) as *const u32).read_unaligned();
														if ((v1659 < 16u32)) {
															v1640 = v1654;
															continue 'l411;
														} else {
															v1662 = v1654;
															break 'b412;
														}
													}
												} else {
													v1662 = v1629;
													break 'b412;
												}
											}
											'b430: {
												v1663 = { let v = words1(v1662); let l = words1(splat(1u32 as u32)); let b = bits(&v25); let f = |j: usize| { let s = ((j as u32).wrapping_sub(l[j]) as usize) % 32; if l[j] <= j as u32 && s < 16 && b >> s & 1 != 0 { v[s] } else { v[j] } }; regs1(core::array::from_fn(f)) };
												v1664 = iota(cx.lid0 % 32);
												v1666 = cge_r(v1664, splat(1u32 as u32));
												v1667 = bic_r(v25, v1666);
												{ let v: R<1> = bsl_r(v1667, v1662, v1663); for r in 0..1 { vst1q_u32((((cx.fp as u64 + 79360)) as *mut u32).add(16 * r), v.0[r]); } }
												v1671 = ceq_r(v872, splat(0u32 as u32));
												{ let i = words1(iota(0)); stj_u32(v1671, splat(0u32 as u32), |j| (((cx.fp as u64 + 79360)).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
												v1674 = ceq_r(v872, splat(15u32 as u32));
												v1675 = any(&v1674);
												if v1675 {
													{ let i = words1(v873); stj_u32(v1674, v1662, |j| ((0u64.wrapping_add((v1631 as u64))).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
													break 'b430;
												} else {
													break 'b430;
												}
											}
											'b445: {
												v1688 = (0u32 < v874);
												if v1688 {
													(v1690, v1691, v1692) = (0u32, splat(0u32 as u32), 0u32);
													'l444: loop {
														'b464: {
															v1696 = (((v1631.wrapping_add((((v1690 as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
															v1697 = clt_r(splat(v1690 as u32), v873);
															v1700 = and_r(v1697, cgt_r(splat(v1696 as u32), v1691));
															v1701 = bsl_r(v1700, splat(v1696 as u32), v1691);
															if ((v1696 > v1692)) {
																v1737 = v1696;
																break 'b464;
															} else {
																v1737 = v1692;
																break 'b464;
															}
														}
														v1738 = v1690.wrapping_add(1u32);
														if ((v1738 < v874)) {
															(v1690, v1691, v1692) = (v1738, v1701, v1737);
															continue 'l444;
														} else {
															(v1704, v1705) = (v1701, v1737);
															break 'b445;
														}
													}
												} else {
													(v1704, v1705) = (splat(0u32 as u32), 0u32);
													break 'b445;
												}
											}
											'b466: {
												v1707 = fla(cx.fp as u64 + 80128, 8);
												v1708 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 79360)) as *const u32).add(16 * r))));
												v1710 = cgt_r(v1704, v1708);
												v1711 = bic_r(v25, v1710);
												v1712 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 79360)) as *const u32).add(16 * r))));
												{ let i = words1(iota(0)); stjf_u32(bsl_r(v1711, v1712, v1704), |j| (((cx.fp as u64 + 80128)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
												v1715 = fla(cx.fp as u64 + 80132, 8);
												{ let i = words1(iota(0)); stjf_u32(splat(v1705 as u32), |j| (((cx.fp as u64 + 80132)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
												v1717 = fla(cx.fp as u64 + 80896, 8);
												cpy(at((cx.fp as u64 + 80896), iota(0), 8), at((cx.fp as u64 + 80128), iota(0), 8), &v25, 8);
												v1719 = fla(cx.fp as u64 + 75520, 8);
												cpy(at((cx.fp as u64 + 75520), iota(0), 8), at((cx.fp as u64 + 80896), iota(0), 8), &v25, 8);
												cpy(at((cx.fp as u64 + 75264), iota(0), 8), at((cx.fp as u64 + 75520), iota(0), 8), &v25, 8);
												v1722 = ld_u32(((cx.fp as u64 + 75264)) as *const u8, iota(0), 8);
												v1724 = cne_r(v1722, splat(0u32 as u32));
												v1725 = bic_r(v25, v1724);
												v1726 = ld_u32(((cx.fp as u64 + 75264)) as *const u8, iota(0), 8);
												v1727 = sub_r(v1726, splat(1u32 as u32));
												v1728 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 74240)) as *const u32).add(16 * r))));
												v1729 = bsl_r(v1725, v1728, v1727);
												v1730 = fla(cx.fp as u64 + 76032, 8);
												v1731 = any(&v1626);
												if v1731 {
													v1744 = cat_w(sub_r(v1615, v1729), R([vdupq_n_u32(0); 1]));
													(v1752, v1753, v1754) = (v1626, v1744, splat(1u32 as u32));
													'l465: loop {
														'b483: {
															v1755 = any(&v1752);
															if v1755 {
																v1760 = v1753;
																v1762 = ge64(v1760, splat64(128u64 as u64));
																v1763 = and_r(v1752, v1762);
																v1764 = any(&v1763);
																if v1764 {
																	v1768 = bsl_r(v1763, add_r(v1754, splat(1u32 as u32)), v1754);
																	if v1764 {
																		v1773 = bsl_w(v1763, shr64(v1760, (7u64 as u32) % 64), v1753);
																		(v1752, v1753, v1754) = (v1763, v1773, v1768);
																		continue 'l465;
																	} else {
																		v1757 = v1768;
																		break 'b483;
																	}
																} else {
																	v1757 = v1754;
																	break 'b483;
																}
															} else {
																v1757 = v1754;
																break 'b483;
															}
														}
														v1758 = cat_w(v1624, R([vdupq_n_u32(0); 1]));
														(v1776, v1777, v1778) = (v1626, v1758, splat(1u32 as u32));
														'l491: loop {
															'b514: {
																v1779 = any(&v1776);
																if v1779 {
																	v1784 = v1777;
																	v1786 = ge64(v1784, splat64(128u64 as u64));
																	v1787 = and_r(v1776, v1786);
																	v1788 = any(&v1787);
																	if v1788 {
																		v1792 = bsl_r(v1787, add_r(v1778, splat(1u32 as u32)), v1778);
																		if v1788 {
																			v1797 = bsl_w(v1787, shr64(v1784, (7u64 as u32) % 64), v1777);
																			(v1776, v1777, v1778) = (v1787, v1797, v1792);
																			continue 'l491;
																		} else {
																			v1781 = v1792;
																			break 'b514;
																		}
																	} else {
																		v1781 = v1778;
																		break 'b514;
																	}
																} else {
																	v1781 = v1778;
																	break 'b514;
																}
															}
															v1782 = add_r(v1757, v1781);
															v1747 = v1782;
															break 'b466;
														}
													}
												} else {
													v1747 = splat(v69 as u32);
													break 'b466;
												}
											}
											'b503: {
												v1748 = bsl_r(v1627, splat(0u32 as u32), v1747);
												v1749 = ld64n((cx.fp as u64 + 73984) as u64);
												v1750 = (((cx.fp as u64 + 73984).wrapping_add(first(&v25) as u64 * 8)) as *const u64).read_unaligned();
												if v875 {
													{ let v: R<1> = splat(0u32 as u32); for r in 0..1 { vst1q_u32((((cx.fp as u64 + 79360)) as *mut u32).add(16 * r), v.0[r]); } }
													(v1803, v1804) = (v1748, 1u32);
													'l484: loop {
														v1805 = { let v = words1(v1803); let l = words1(splat(v1804 as u32)); let b = bits(&v25); let f = |j: usize| { let s = ((j as u32).wrapping_sub(l[j]) as usize) % 32; if l[j] <= j as u32 && s < 16 && b >> s & 1 != 0 { v[s] } else { v[j] } }; regs1(core::array::from_fn(f)) };
														v1807 = cge_r(v1664, splat(v1804 as u32));
														v1808 = bic_r(v25, v1807);
														v1809 = bsl_r(v1808, v1803, v1805);
														v1811 = cge_r(v872, splat(v1804 as u32));
														v1813 = bsl_r(v1811, add_r(v1803, v1809), v1803);
														v1814 = v1804.wrapping_shl(1u32 as u32);
														if ((v1814 < 16u32)) {
															(v1803, v1804) = (v1813, v1814);
															continue 'l484;
														} else {
															v1818 = { let v = words1(v1813); let l = words1(splat(15u32 as u32)); let b = bits(&v25); let f = |j: usize| { let s = (l[j] as usize) % 32; if true && s < 16 && b >> s & 1 != 0 { v[s] } else { 0 } }; regs1(core::array::from_fn(f)) };
															{ let v: R<1> = v1818; for r in 0..1 { vst1q_u32((((cx.fp as u64 + 79360)) as *mut u32).add(16 * r), v.0[r]); } }
															v1820 = fla(cx.fp as u64 + 79104, 8);
															{ let i = words1(iota(0)); stjf_u32(sub_r(v1813, v1748), |j| (((cx.fp as u64 + 79104)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
															v1823 = fla(cx.fp as u64 + 79108, 8);
															v1824 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 79360)) as *const u32).add(16 * r))));
															v1825 = (((cx.fp as u64 + 79360).wrapping_add(first(&v25) as u64 * 4)) as *const u32).read_unaligned();
															{ let i = words1(iota(0)); stjf_u32(splat(v1825 as u32), |j| (((cx.fp as u64 + 79108)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
															v1827 = fla(cx.fp as u64 + 80384, 8);
															cpy(at((cx.fp as u64 + 80384), iota(0), 8), at((cx.fp as u64 + 79104), iota(0), 8), &v25, 8);
															break 'b503;
														}
													}
												} else {
													(v1843, v1844) = (v1748, 1u32);
													'l485: loop {
														v1845 = { let v = words1(v1843); let l = words1(splat(v1844 as u32)); let b = bits(&v25); let f = |j: usize| { let s = ((j as u32).wrapping_sub(l[j]) as usize) % 32; if l[j] <= j as u32 && s < 16 && b >> s & 1 != 0 { v[s] } else { v[j] } }; regs1(core::array::from_fn(f)) };
														v1847 = cge_r(v1664, splat(v1844 as u32));
														v1848 = bic_r(v25, v1847);
														v1849 = bsl_r(v1848, v1843, v1845);
														v1851 = cge_r(v872, splat(v1844 as u32));
														v1853 = bsl_r(v1851, add_r(v1843, v1849), v1843);
														v1854 = v1844.wrapping_shl(1u32 as u32);
														if ((v1854 < 16u32)) {
															(v1843, v1844) = (v1853, v1854);
															continue 'l485;
														} else {
															'b517: {
																{ let v: R<1> = v1853; for r in 0..1 { vst1q_u32((((cx.fp as u64 + 79360)) as *mut u32).add(16 * r), v.0[r]); } }
																if v1675 {
																	v1862 = add64(splat64(v1750 as u64), mul64(cat_w(v873, R([vdupq_n_u32(0); 1])), splat64(4u64 as u64)));
																	v1863 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 79360)) as *const u32).add(16 * r))));
																	{ let i = words1(v873); stj_u32(v1674, v1863, |j| ((0u64.wrapping_add((v1750 as u64))).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
																	break 'b517;
																} else {
																	break 'b517;
																}
															}
															'b555: {
																if ((v874 <= 16u32)) {
																	v1871 = clt_r(v872, splat(v874 as u32));
																	v1872 = bic_r(v25, v1871);
																	v1876 = ld_u32(base_on(&v1871, 0u64.wrapping_add((v1750 as u64))), ix_on(v1871, v872), 4);
																	v1877 = bsl_r(v1872, splat(0u32 as u32), v1876);
																	(v1885, v1886) = (v1877, 1u32);
																	'l534: loop {
																		v1887 = { let v = words1(v1885); let l = words1(splat(v1886 as u32)); let b = bits(&v25); let f = |j: usize| { let s = ((j as u32).wrapping_sub(l[j]) as usize) % 32; if l[j] <= j as u32 && s < 16 && b >> s & 1 != 0 { v[s] } else { v[j] } }; regs1(core::array::from_fn(f)) };
																		v1889 = cge_r(v1664, splat(v1886 as u32));
																		v1890 = bic_r(v25, v1889);
																		v1891 = bsl_r(v1890, v1885, v1887);
																		v1893 = cge_r(v872, splat(v1886 as u32));
																		v1895 = bsl_r(v1893, add_r(v1885, v1891), v1885);
																		v1896 = v1886.wrapping_shl(1u32 as u32);
																		if ((v1896 < 16u32)) {
																			(v1885, v1886) = (v1895, v1896);
																			continue 'l534;
																		} else {
																			v1900 = fla(cx.fp as u64 + 79104, 8);
																			v1901 = sub_r(v1895, v1877);
																			v1903 = { let v = words1(v1901); let l = words1(and_r(v873, splat(15u32 as u32))); let b = bits(&v25); let f = |j: usize| { let s = (l[j] as usize) % 32; if true && s < 16 && b >> s & 1 != 0 { v[s] } else { 0 } }; regs1(core::array::from_fn(f)) };
																			v1904 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 79360)) as *const u32).add(16 * r))));
																			{ let i = words1(iota(0)); stjf_u32(sub_r(add_r(v1903, v1904), v1748), |j| (((cx.fp as u64 + 79104)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
																			v1908 = fla(cx.fp as u64 + 79108, 8);
																			v1909 = { let v = words1(v1895); let l = words1(splat(15u32 as u32)); let b = bits(&v25); let f = |j: usize| { let s = (l[j] as usize) % 32; if true && s < 16 && b >> s & 1 != 0 { v[s] } else { 0 } }; regs1(core::array::from_fn(f)) };
																			{ let i = words1(iota(0)); stjf_u32(v1909, |j| (((cx.fp as u64 + 79108)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
																			break 'b555;
																		}
																	}
																} else {
																	'b547: {
																		if v161 {
																			'b558: {
																				if v161 {
																					if v1688 {
																						(v1931, v1932) = (0u32, 0u32);
																						'l568: loop {
																							v1935 = v1750.wrapping_add((((v1931 as u64)).wrapping_mul(4u64)));
																							v1936 = (((v1935 as u64)) as *const u32).read_unaligned();
																							(((v1935 as u64)) as *mut u32).write_unaligned(v1932);
																							v1938 = v1932.wrapping_add(v1936);
																							if v161 {
																								v1950 = v1931.wrapping_add(1u32);
																								if v161 {
																									if ((v1950 < v874)) {
																										(v1931, v1932) = (v1950, v1938);
																										continue 'l568;
																									} else {
																										v1940 = v1938;
																										break 'b558;
																									}
																								} else {
																									v1940 = v1938;
																									break 'b558;
																								}
																							} else {
																								v1940 = v1938;
																								break 'b558;
																							}
																						}
																					} else {
																						v1940 = 0u32;
																						break 'b558;
																					}
																				} else {
																					v1940 = 0u32;
																					break 'b558;
																				}
																			}
																			(((v1750.wrapping_add((((v874 as u64)).wrapping_mul(4u64))) as u64)) as *mut u32).write_unaligned(v1940);
																			break 'b547;
																		} else {
																			break 'b547;
																		}
																	}
																	v1915 = fla(cx.fp as u64 + 79104, 8);
																	v1919 = ld_u32((0u64.wrapping_add((v1750 as u64))) as *const u8, v873, 4);
																	v1920 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 79360)) as *const u32).add(16 * r))));
																	{ let i = words1(iota(0)); stjf_u32(sub_r(add_r(v1919, v1920), v1748), |j| (((cx.fp as u64 + 79104)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
																	v1924 = fla(cx.fp as u64 + 79108, 8);
																	v1928 = (((v1750.wrapping_add((((v874 as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
																	{ let i = words1(iota(0)); stjf_u32(splat(v1928 as u32), |j| (((cx.fp as u64 + 79108)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
																	break 'b555;
																}
															}
															v1881 = fla(cx.fp as u64 + 79104, 8);
															v1882 = fla(cx.fp as u64 + 80384, 8);
															cpy(at((cx.fp as u64 + 80384), iota(0), 8), at((cx.fp as u64 + 79104), iota(0), 8), &v25, 8);
															break 'b503;
														}
													}
												}
											}
											'b526: {
												v1830 = fla(cx.fp as u64 + 80384, 8);
												v1831 = fla(cx.fp as u64 + 76288, 8);
												cpy(at((cx.fp as u64 + 76288), iota(0), 8), at((cx.fp as u64 + 80384), iota(0), 8), &v25, 8);
												cpy(at((cx.fp as u64 + 76032), iota(0), 8), at((cx.fp as u64 + 76288), iota(0), 8), &v25, 8);
												v1834 = fla(cx.fp as u64 + 76036, 8);
												v1835 = ld_u32(((cx.fp as u64 + 76036)) as *const u8, iota(0), 8);
												v1836 = (((cx.fp as u64 + 76036).wrapping_add(first(&v25) as u64 * 8)) as *const u32).read_unaligned();
												v1837 = v1614.wrapping_add(v1836);
												v1838 = fla(cx.fp as u64 + 75268, 8);
												v1839 = ld_u32(((cx.fp as u64 + 75268)) as *const u8, iota(0), 8);
												v1840 = (((cx.fp as u64 + 75268).wrapping_add(first(&v25) as u64 * 8)) as *const u32).read_unaligned();
												if ((v1840 != 0u32)) {
													v1958 = ld_u32(((cx.fp as u64 + 75268)) as *const u8, iota(0), 8);
													v1959 = (((cx.fp as u64 + 75268).wrapping_add(first(&v25) as u64 * 8)) as *const u32).read_unaligned();
													{ let v: R<1> = splat(v1959.wrapping_sub(1u32) as u32); for r in 0..1 { vst1q_u32((((cx.fp as u64 + 74240)) as *mut u32).add(16 * r), v.0[r]); } }
													break 'b526;
												} else {
													break 'b526;
												}
											}
											v1964 = v1613.wrapping_add(v131);
											if ((v1964 < v1493)) {
												(v1613, v1614) = (v1964, v1837);
												continue 'l391;
											} else {
												v1139 = v1837;
												break 'b255;
											}
										}
									} else {
										v1139 = v1596;
										break 'b255;
									}
								}
							}
						}
					}
					'b284: {
						if v161 {
							v1969 = v60.wrapping_add(0u64);
							v1970 = ieb815fd498de775a(Cx { fp: cx.fp.wrapping_add(67584), ..cx }, v160, v157, 1u32, v1139, 8u32);
							(((v1969 as u64)) as *mut u32).write_unaligned((words1(v1970)[last(&v160)] as u32));
							break 'b284;
						} else {
							break 'b284;
						}
					}
					v1976 = (((v60.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
					if ((v1976 == 4294967295u32)) {
						return;
					} else {
						'b319: {
							v1980 = (((v685 as u64)) as *const u64).read_unaligned();
							v1981 = (v1980 as u32);
							v1982 = (((v245 as u64)) as *const u64).read_unaligned();
							if ((v1982 >= 128u64)) {
								(v1985, v1986) = (1u32, v1982);
								'l318: loop {
									v1987 = v1985.wrapping_add(1u32);
									v1988 = v1986.wrapping_shr(7u64 as u32);
									if ((v1988 >= 128u64)) {
										(v1985, v1986) = (v1987, v1988);
										continue 'l318;
									} else {
										v1991 = v1987;
										break 'b319;
									}
								}
							} else {
								v1991 = 1u32;
								break 'b319;
							}
						}
						'b338: {
							v1992 = 2u32.wrapping_add(v1991);
							v1993 = (v233 != 0u64);
							if v1993 {
								v2001 = v159;
								break 'b338;
							} else {
								v2001 = splat(if v1993 { u32::MAX } else { 0 });
								break 'b338;
							}
						}
						'b356: {
							v2002 = v2001;
							v2003 = any(&v2002);
							if v2003 {
								(((v233.wrapping_add(((v1976 as u64))) as u64)) as *mut u8).write_unaligned(1u8);
								v2010 = v233.wrapping_add(((v1976.wrapping_add(1u32) as u64)));
								(((v2010 as u64)) as *mut u8).write_unaligned(((v1981 as u8)));
								v2013 = v1976.wrapping_add(2u32);
								v2014 = (((v245 as u64)) as *const u64).read_unaligned();
								v2015 = if11fbbc777158c4f(Cx { fp: cx.fp.wrapping_add(72192), ..cx }, v2002, v233, v2013, v2014);
								break 'b356;
							} else {
								break 'b356;
							}
						}
						'b383: {
							if v1993 {
								(v2023, v2024) = (v25, v130);
								'l382: loop {
									v2025 = any(&v2023);
									if v2025 {
										v2028 = clt_r(v2024, splat(256u32 as u32));
										v2029 = and_r(v2023, v2028);
										v2030 = any(&v2029);
										if v2030 {
											v2033 = v1976.wrapping_add(v1992);
											v2034 = add_r(splat(v2033 as u32), v2024);
											v2036 = add64(splat64(v233 as u64), cat_w(v2034, R([vdupq_n_u32(0); 1])));
											v2037 = v245.wrapping_add(80u64);
											v2040 = ld_u8((0u64.wrapping_add((v2037 as u64))) as *const u8, ix_on(v2029, v2024), 1);
											{ let i = words1(v2034); stj_u8(v2029, v2040, |j| ((0u64.wrapping_add((v233 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
											if v2030 {
												v2045 = bsl_r(v2029, add_r(v2024, splat(v131 as u32)), v2024);
												(v2023, v2024) = (v2029, v2045);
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
						v2021 = v1992.wrapping_add(256u32);
						(v2048, v2049) = (0u32, v2021);
						'l394: loop {
							'b415: {
								v2050 = add_r(splat(v2048 as u32), v130);
								v2051 = clt_r(v2050, splat(256u32 as u32));
								v2052 = v2051;
								v2053 = bic_r(v25, v2052);
								v2054 = any(&v2052);
								if v2054 {
									v2056 = v245.wrapping_add(336u64);
									v2060 = ld_u32((0u64.wrapping_add((v2056 as u64))) as *const u8, ix_on(v2052, v2050), 4);
									v2061 = sx64(v2060);
									v2062 = shl64(v2061, ((1i64 as i64) as u32) % 64);
									v2065 = eor_r(v2062, sar64(v2061, ((63i64 as i64) as u32) % 64));
									v2068 = v2065;
									break 'b415;
								} else {
									v2068 = splat64(v79 as u64);
									break 'b415;
								}
							}
							'b432: {
								v2069 = bsl_w(v2053, splat64(0u64 as u64), v2068);
								if v2054 {
									(v2076, v2077, v2078) = (v2052, v2069, splat(1u32 as u32));
									'l431: loop {
										v2079 = any(&v2076);
										if v2079 {
											v2082 = ge64(v2077, splat64(128u64 as u64));
											v2083 = and_r(v2076, v2082);
											v2084 = any(&v2083);
											if v2084 {
												v2088 = bsl_r(v2083, add_r(v2078, splat(1u32 as u32)), v2078);
												if v2084 {
													v2092 = bsl_w(v2083, shr64(v2077, (7u64 as u32) % 64), v2077);
													(v2076, v2077, v2078) = (v2083, v2092, v2088);
													continue 'l431;
												} else {
													v2073 = v2088;
													break 'b432;
												}
											} else {
												v2073 = v2078;
												break 'b432;
											}
										} else {
											v2073 = v2078;
											break 'b432;
										}
									}
								} else {
									v2073 = splat(v69 as u32);
									break 'b432;
								}
							}
							'b467: {
								v2074 = bsl_r(v2053, splat(0u32 as u32), v2073);
								if v875 {
									{ let v: R<1> = splat(0u32 as u32); for r in 0..1 { vst1q_u32((((cx.fp as u64 + 74240)) as *mut u32).add(16 * r), v.0[r]); } }
									v2096 = v367;
									(v2099, v2100) = (v2074, 1u32);
									'l448: loop {
										v2101 = { let v = words1(v2099); let l = words1(splat(v2100 as u32)); let b = bits(&v25); let f = |j: usize| { let s = ((j as u32).wrapping_sub(l[j]) as usize) % 32; if l[j] <= j as u32 && s < 16 && b >> s & 1 != 0 { v[s] } else { v[j] } }; regs1(core::array::from_fn(f)) };
										v2102 = iota(cx.lid0 % 32);
										v2104 = cge_r(v2102, splat(v2100 as u32));
										v2105 = bic_r(v25, v2104);
										v2106 = bsl_r(v2105, v2099, v2101);
										v2108 = cge_r(v872, splat(v2100 as u32));
										v2110 = bsl_r(v2108, add_r(v2099, v2106), v2099);
										v2111 = v2100.wrapping_shl(1u32 as u32);
										if ((v2111 < 16u32)) {
											(v2099, v2100) = (v2110, v2111);
											continue 'l448;
										} else {
											v2115 = v2096;
											v2116 = { let v = words1(v2110); let l = words1(splat(15u32 as u32)); let b = bits(&v25); let f = |j: usize| { let s = (l[j] as usize) % 32; if true && s < 16 && b >> s & 1 != 0 { v[s] } else { 0 } }; regs1(core::array::from_fn(f)) };
											{ let v: R<1> = v2116; for r in 0..1 { vst1q_u32((((cx.fp as u64 + 74240)) as *mut u32).add(16 * r), v.0[r]); } }
											v2118 = fla(cx.fp as u64 + 73984, 8);
											{ let i = words1(iota(0)); stjf_u32(sub_r(v2110, v2074), |j| (((cx.fp as u64 + 73984)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
											v2121 = fla(cx.fp as u64 + 73988, 8);
											v2122 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 74240)) as *const u32).add(16 * r))));
											v2123 = (((cx.fp as u64 + 74240).wrapping_add(first(&v25) as u64 * 4)) as *const u32).read_unaligned();
											{ let i = words1(iota(0)); stjf_u32(splat(v2123 as u32), |j| (((cx.fp as u64 + 73988)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
											cpy(at((cx.fp as u64 + 75264), iota(0), 8), at((cx.fp as u64 + 73984), iota(0), 8), &v25, 8);
											break 'b467;
										}
									}
								} else {
									(v2130, v2131) = (v2074, 1u32);
									'l449: loop {
										v2132 = { let v = words1(v2130); let l = words1(splat(v2131 as u32)); let b = bits(&v25); let f = |j: usize| { let s = ((j as u32).wrapping_sub(l[j]) as usize) % 32; if l[j] <= j as u32 && s < 16 && b >> s & 1 != 0 { v[s] } else { v[j] } }; regs1(core::array::from_fn(f)) };
										v2133 = iota(cx.lid0 % 32);
										v2135 = cge_r(v2133, splat(v2131 as u32));
										v2136 = bic_r(v25, v2135);
										v2137 = bsl_r(v2136, v2130, v2132);
										v2139 = cge_r(v872, splat(v2131 as u32));
										v2141 = bsl_r(v2139, add_r(v2130, v2137), v2130);
										v2142 = v2131.wrapping_shl(1u32 as u32);
										if ((v2142 < 16u32)) {
											(v2130, v2131) = (v2141, v2142);
											continue 'l449;
										} else {
											'b480: {
												{ let v: R<1> = v2141; for r in 0..1 { vst1q_u32((((cx.fp as u64 + 74240)) as *mut u32).add(16 * r), v.0[r]); } }
												v2148 = ceq_r(v872, splat(15u32 as u32));
												v2149 = any(&v2148);
												if v2149 {
													v2153 = add64(splat64(v59 as u64), mul64(cat_w(v873, R([vdupq_n_u32(0); 1])), splat64(4u64 as u64)));
													v2154 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 74240)) as *const u32).add(16 * r))));
													{ let i = words1(v873); stj_u32(v2148, v2154, |j| ((0u64.wrapping_add((v59 as u64))).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
													break 'b480;
												} else {
													break 'b480;
												}
											}
											'b520: {
												if ((v874 <= 16u32)) {
													v2162 = clt_r(v872, splat(v874 as u32));
													v2163 = bic_r(v25, v2162);
													v2167 = ld_u32(base_on(&v2162, 0u64.wrapping_add((v59 as u64))), ix_on(v2162, v872), 4);
													v2168 = bsl_r(v2163, splat(0u32 as u32), v2167);
													(v2175, v2176) = (v2168, 1u32);
													'l498: loop {
														v2177 = { let v = words1(v2175); let l = words1(splat(v2176 as u32)); let b = bits(&v25); let f = |j: usize| { let s = ((j as u32).wrapping_sub(l[j]) as usize) % 32; if l[j] <= j as u32 && s < 16 && b >> s & 1 != 0 { v[s] } else { v[j] } }; regs1(core::array::from_fn(f)) };
														v2179 = cge_r(v2133, splat(v2176 as u32));
														v2180 = bic_r(v25, v2179);
														v2181 = bsl_r(v2180, v2175, v2177);
														v2183 = cge_r(v872, splat(v2176 as u32));
														v2185 = bsl_r(v2183, add_r(v2175, v2181), v2175);
														v2186 = v2176.wrapping_shl(1u32 as u32);
														if ((v2186 < 16u32)) {
															(v2175, v2176) = (v2185, v2186);
															continue 'l498;
														} else {
															v2190 = fla(cx.fp as u64 + 73984, 8);
															v2191 = sub_r(v2185, v2168);
															v2193 = { let v = words1(v2191); let l = words1(and_r(v873, splat(15u32 as u32))); let b = bits(&v25); let f = |j: usize| { let s = (l[j] as usize) % 32; if true && s < 16 && b >> s & 1 != 0 { v[s] } else { 0 } }; regs1(core::array::from_fn(f)) };
															v2194 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 74240)) as *const u32).add(16 * r))));
															{ let i = words1(iota(0)); stjf_u32(sub_r(add_r(v2193, v2194), v2074), |j| (((cx.fp as u64 + 73984)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
															v2198 = fla(cx.fp as u64 + 73988, 8);
															v2199 = { let v = words1(v2185); let l = words1(splat(15u32 as u32)); let b = bits(&v25); let f = |j: usize| { let s = (l[j] as usize) % 32; if true && s < 16 && b >> s & 1 != 0 { v[s] } else { 0 } }; regs1(core::array::from_fn(f)) };
															{ let i = words1(iota(0)); stjf_u32(v2199, |j| (((cx.fp as u64 + 73988)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
															break 'b520;
														}
													}
												} else {
													'b511: {
														if v161 {
															'b523: {
																if v161 {
																	if ((0u32 < v874)) {
																		(v2221, v2222) = (0u32, 0u32);
																		'l531: loop {
																			v2225 = v59.wrapping_add((((v2221 as u64)).wrapping_mul(4u64)));
																			v2226 = (((v2225 as u64)) as *const u32).read_unaligned();
																			(((v2225 as u64)) as *mut u32).write_unaligned(v2222);
																			v2228 = v2222.wrapping_add(v2226);
																			if v161 {
																				v2241 = v2221.wrapping_add(1u32);
																				if v161 {
																					if ((v2241 < v874)) {
																						(v2221, v2222) = (v2241, v2228);
																						continue 'l531;
																					} else {
																						v2230 = v2228;
																						break 'b523;
																					}
																				} else {
																					v2230 = v2228;
																					break 'b523;
																				}
																			} else {
																				v2230 = v2228;
																				break 'b523;
																			}
																		}
																	} else {
																		v2230 = 0u32;
																		break 'b523;
																	}
																} else {
																	v2230 = 0u32;
																	break 'b523;
																}
															}
															(((v59.wrapping_add((((v874 as u64)).wrapping_mul(4u64))) as u64)) as *mut u32).write_unaligned(v2230);
															break 'b511;
														} else {
															break 'b511;
														}
													}
													v2205 = fla(cx.fp as u64 + 73984, 8);
													v2209 = ld_u32((0u64.wrapping_add((v59 as u64))) as *const u8, v873, 4);
													v2210 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 74240)) as *const u32).add(16 * r))));
													{ let i = words1(iota(0)); stjf_u32(sub_r(add_r(v2209, v2210), v2074), |j| (((cx.fp as u64 + 73984)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
													v2214 = fla(cx.fp as u64 + 73988, 8);
													v2218 = (((v59.wrapping_add((((v874 as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
													{ let i = words1(iota(0)); stjf_u32(splat(v2218 as u32), |j| (((cx.fp as u64 + 73988)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
													break 'b520;
												}
											}
											v2172 = fla(cx.fp as u64 + 73984, 8);
											cpy(at((cx.fp as u64 + 75264), iota(0), 8), at((cx.fp as u64 + 73984), iota(0), 8), &v25, 8);
											break 'b467;
										}
									}
								}
							}
							'b486: {
								cpy(at((cx.fp as u64 + 70656), iota(0), 8), at((cx.fp as u64 + 75264), iota(0), 8), &v25, 8);
								cpy(at((cx.fp as u64 + 70400), iota(0), 8), at((cx.fp as u64 + 70656), iota(0), 8), &v25, 8);
								if v1993 {
									v2251 = v2051;
									break 'b486;
								} else {
									v2251 = splat(if v1993 { u32::MAX } else { 0 });
									break 'b486;
								}
							}
							'b506: {
								v2252 = v2251;
								v2253 = any(&v2252);
								if v2253 {
									v2255 = v1976.wrapping_add(v2049);
									v2256 = ld_u32(((cx.fp as u64 + 70400)) as *const u8, iota(0), 8);
									v2258 = id397dd8b37ce2fb2(Cx { fp: cx.fp.wrapping_add(72192), ..cx }, v2252, v233, add_r(splat(v2255 as u32), v2256), v2069);
									break 'b506;
								} else {
									break 'b506;
								}
							}
							v2261 = ld_u32(((cx.fp as u64 + 70404)) as *const u8, iota(0), 8);
							v2262 = (((cx.fp as u64 + 70404).wrapping_add(first(&v25) as u64 * 8)) as *const u32).read_unaligned();
							v2263 = v2049.wrapping_add(v2262);
							v2264 = v2048.wrapping_add(v131);
							if ((v2264 < 256u32)) {
								(v2048, v2049) = (v2264, v2263);
								continue 'l394;
							} else {
								'b613: {
									if ((v1981 == 0u32)) {
										'b549: {
											v2271 = (((v245.wrapping_add(16u64) as u64)) as *const u64).read_unaligned();
											v2272 = (v2271 as u32);
											v2273 = (v2272 as u64);
											if ((v2273 >= 128u64)) {
												v2278 = v2273;
												'l548: loop {
													v2279 = v2278.wrapping_shr(7u64 as u32);
													if ((v2279 >= 128u64)) {
														v2278 = v2279;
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
											v2282 = (0u32 < v2272);
											if v2282 {
												v2288 = 0u32;
												'l569: loop {
													'b590: {
														v2289 = v245.wrapping_add(1360u64);
														v2292 = v2289.wrapping_add((((v2288 as u64)).wrapping_mul(16u64)));
														v2294 = (((v2292.wrapping_add(0u64) as u64)) as *const i64).read_unaligned();
														v2296 = (((v2294 as u64)) as i64);
														v2297 = v2296.wrapping_shl((1i64 as i64) as u32);
														v2300 = (((v2297 ^ v2296.wrapping_shr((63i64 as i64) as u32))) as u64);
														if ((v2300 >= 128u64)) {
															v2306 = v2300;
															'l589: loop {
																v2307 = v2306.wrapping_shr(7u64 as u32);
																if ((v2307 >= 128u64)) {
																	v2306 = v2307;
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
														v2311 = (((v2292.wrapping_add(8u64) as u64)) as *const i64).read_unaligned();
														v2312 = (v2311 as u64);
														if ((v2312 >= 128u64)) {
															v2319 = v2312;
															'l609: loop {
																v2320 = v2319.wrapping_shr(7u64 as u32);
																if ((v2320 >= 128u64)) {
																	v2319 = v2320;
																	continue 'l609;
																} else {
																	break 'b610;
																}
															}
														} else {
															break 'b610;
														}
													}
													v2327 = v2288.wrapping_add(1u32);
													if ((v2327 < v2272)) {
														v2288 = v2327;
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
											if v1993 {
												v2334 = v159;
												break 'b591;
											} else {
												v2334 = splat(if v1993 { u32::MAX } else { 0 });
												break 'b591;
											}
										}
										v2335 = v2334;
										v2336 = any(&v2335);
										if v2336 {
											v2339 = if11fbbc777158c4f(Cx { fp: cx.fp.wrapping_add(72192), ..cx }, v2335, v233, v1976.wrapping_add(v2263), v2273);
											if v2336 {
												if v2282 {
													(v2342, v2343) = (v2339, 0u32);
													'l635: loop {
														v2344 = v245.wrapping_add(1360u64);
														v2347 = v2344.wrapping_add((((v2343 as u64)).wrapping_mul(16u64)));
														v2349 = (((v2347.wrapping_add(0u64) as u64)) as *const i64).read_unaligned();
														v2351 = (((v2349 as u64)) as i64);
														v2352 = v2351.wrapping_shl((1i64 as i64) as u32);
														v2356 = if11fbbc777158c4f(Cx { fp: cx.fp.wrapping_add(72192), ..cx }, v2335, v233, v2342, ((((v2352 ^ v2351.wrapping_shr((63i64 as i64) as u32))) as u64)));
														v2358 = (((v2347.wrapping_add(8u64) as u64)) as *const i64).read_unaligned();
														v2360 = if11fbbc777158c4f(Cx { fp: cx.fp.wrapping_add(72192), ..cx }, v2335, v233, v2356, ((v2358 as u64)));
														if v2336 {
															v2366 = v2343.wrapping_add(1u32);
															if v2336 {
																if ((v2366 < v2272)) {
																	(v2342, v2343) = (v2360, v2366);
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
										if ((v1981 == 2u32)) {
											v2376 = (((v245.wrapping_add(48u64) as u64)) as *const u64).read_unaligned();
											v2377 = (v2376 as u32);
											(v2381, v2382, v2383) = (v25, v130, splat(0u32 as u32));
											'l550: loop {
												'b573: {
													v2384 = any(&v2381);
													if v2384 {
														v2389 = clt_r(v2382, splat(v2377 as u32));
														v2390 = and_r(v2381, v2389);
														v2391 = any(&v2390);
														if v2391 {
															v2394 = v245.wrapping_add(18768u64);
															v2397 = add64(splat64(v2394 as u64), mul64(cat_w(v2382, R([vdupq_n_u32(0); 1])), splat64(16u64 as u64)));
															v2399 = ld_u64((0u64.wrapping_add((v2394 as u64)).wrapping_add(0u64)) as *const u8, ix_on(v2390, v2382), 16);
															v2400 = ne64(v2399, splat64((-1i64 as i64) as u64));
															v2401 = v2400;
															v2402 = and_r(v2390, v2401);
															v2404 = ld_u64(base_on(&v2402, 0u64.wrapping_add((v2394 as u64)).wrapping_add(8u64)), ix_on(v2402, v2382), 16);
															v2407 = and_r(v2400, lt64s(splat64((0i64 as i64) as u64), v2404));
															v2408 = bic_r(v2390, v2407);
															v2411 = bsl_r(v2390, add_r(v2383, bsl_r(v2408, splat(0u32 as u32), splat(1u32 as u32))), v2383);
															if v2391 {
																v2415 = bsl_r(v2390, add_r(v2382, splat(v131 as u32)), v2382);
																(v2381, v2382, v2383) = (v2390, v2415, v2411);
																continue 'l550;
															} else {
																v2386 = v2411;
																break 'b573;
															}
														} else {
															v2386 = v2383;
															break 'b573;
														}
													} else {
														v2386 = v2383;
														break 'b573;
													}
												}
												'b592: {
													if v875 {
														v2418 = { let v = words1(v2386); let b = bits(&v25); let mut r: Option<u32> = None; for j in 0..16 { if b >> j & 1 != 0 { let x = (v[j] as u32); r = Some(match r { Some(a) => a.wrapping_add(x), None => x }); } } r.unwrap_or(0u32) };
														v2425 = v2418;
														break 'b592;
													} else {
														'b606: {
															v2420 = { let v = words1(v2386); let b = bits(&v25); let mut r: Option<u32> = None; for j in 0..16 { if b >> j & 1 != 0 { let x = (v[j] as u32); r = Some(match r { Some(a) => a.wrapping_add(x), None => x }); } } r.unwrap_or(0u32) };
															v2422 = ceq_r(v872, splat(0u32 as u32));
															v2423 = any(&v2422);
															if v2423 {
																{ let i = words1(v873); stj_u32(v2422, splat(v2420 as u32), |j| ((0u64.wrapping_add((v59 as u64))).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
																break 'b606;
															} else {
																break 'b606;
															}
														}
														{ let v: R<1> = splat(0u32 as u32); for r in 0..1 { vst1q_u32((((cx.fp as u64 + 74240)) as *mut u32).add(16 * r), v.0[r]); } }
														(v2436, v2437) = (v25, v872);
														'l615: loop {
															'b639: {
																v2438 = any(&v2436);
																if v2438 {
																	v2445 = clt_r(v2437, splat(v874 as u32));
																	v2446 = and_r(v2436, v2445);
																	v2447 = any(&v2446);
																	if v2447 {
																		v2453 = ld_u32((0u64.wrapping_add((v59 as u64))) as *const u8, ix_on(v2446, v2437), 4);
																		v2454 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 74240)) as *const u32).add(16 * r))));
																		{ let i = words1(iota(0)); stj_u32(v2446, add_r(v2454, v2453), |j| (((cx.fp as u64 + 74240)).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
																		if v2447 {
																			v2460 = bsl_r(v2446, add_r(v2437, splat(16u32 as u32)), v2437);
																			(v2436, v2437) = (v2446, v2460);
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
															v2440 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 74240)) as *const u32).add(16 * r))));
															v2441 = { let v = words1(v2440); let b = bits(&v25); let mut r: Option<u32> = None; for j in 0..16 { if b >> j & 1 != 0 { let x = (v[j] as u32); r = Some(match r { Some(a) => a.wrapping_add(x), None => x }); } } r.unwrap_or(0u32) };
															v2425 = v2441;
															break 'b592;
														}
													}
												}
												'b614: {
													if v1993 {
														v2465 = v159;
														break 'b614;
													} else {
														v2465 = splat(if v1993 { u32::MAX } else { 0 });
														break 'b614;
													}
												}
												'b636: {
													v2466 = v2465;
													v2467 = any(&v2466);
													if v2467 {
														v2469 = v1976.wrapping_add(v2263);
														v2471 = if11fbbc777158c4f(Cx { fp: cx.fp.wrapping_add(72192), ..cx }, v2466, v233, v2469, ((v2425 as u64)));
														break 'b636;
													} else {
														break 'b636;
													}
												}
												'b655: {
													v2474 = (v2425 as u64);
													if ((v2474 >= 128u64)) {
														(v2477, v2478) = (1u32, v2474);
														'l654: loop {
															v2479 = v2477.wrapping_add(1u32);
															v2480 = v2478.wrapping_shr(7u64 as u32);
															if ((v2480 >= 128u64)) {
																(v2477, v2478) = (v2479, v2480);
																continue 'l654;
															} else {
																v2483 = v2479;
																break 'b655;
															}
														}
													} else {
														v2483 = 1u32;
														break 'b655;
													}
												}
												v2484 = v2263.wrapping_add(v2483);
												if ((0u32 < v2377)) {
													(v2491, v2492) = (0u32, v2484);
													'l668: loop {
														'b682: {
															v2493 = add_r(splat(v2491 as u32), v130);
															v2494 = clt_r(v2493, splat(v2377 as u32));
															v2495 = v2494;
															v2496 = v245.wrapping_add(18768u64);
															v2499 = add64(splat64(v2496 as u64), mul64(cat_w(v2493, R([vdupq_n_u32(0); 1])), splat64(16u64 as u64)));
															v2500 = add64(v2499, splat64(0u64 as u64));
															v2501 = ld_u64(base_on(&v2495, 0u64.wrapping_add((v2496 as u64)).wrapping_add(0u64)), ix_on(v2495, v2493), 16);
															v2503 = and_r(v2494, ne64(v2501, splat64((-1i64 as i64) as u64)));
															v2504 = v2503;
															v2505 = add64(v2499, splat64(8u64 as u64));
															v2506 = ld_u64(base_on(&v2504, 0u64.wrapping_add((v2496 as u64)).wrapping_add(8u64)), ix_on(v2504, v2493), 16);
															v2508 = and_r(v2503, lt64s(splat64((0i64 as i64) as u64), v2506));
															v2509 = fla(cx.fp as u64 + 70912, 8);
															v2510 = v2508;
															v2511 = bic_r(v25, v2510);
															v2512 = any(&v2510);
															if v2512 {
																v2516 = ld_u64((0u64.wrapping_add((v2496 as u64)).wrapping_add(0u64)) as *const u8, ix_on(v2510, v2493), 16);
																v2517 = v2516;
																(v2523, v2524, v2525) = (v2510, v2517, splat(1u32 as u32));
																'l681: loop {
																	'b695: {
																		v2526 = any(&v2523);
																		if v2526 {
																			v2533 = ge64(v2524, splat64(128u64 as u64));
																			v2534 = and_r(v2523, v2533);
																			v2535 = any(&v2534);
																			if v2535 {
																				v2539 = bsl_r(v2534, add_r(v2525, splat(1u32 as u32)), v2525);
																				if v2535 {
																					v2543 = bsl_w(v2534, shr64(v2524, (7u64 as u32) % 64), v2524);
																					(v2523, v2524, v2525) = (v2534, v2543, v2539);
																					continue 'l681;
																				} else {
																					v2528 = v2539;
																					break 'b695;
																				}
																			} else {
																				v2528 = v2525;
																				break 'b695;
																			}
																		} else {
																			v2528 = v2525;
																			break 'b695;
																		}
																	}
																	v2529 = ld_u64((0u64.wrapping_add((v2496 as u64)).wrapping_add(8u64)) as *const u8, ix_on(v2510, v2493), 16);
																	v2530 = v2529;
																	(v2546, v2547, v2548) = (v2510, v2530, splat(1u32 as u32));
																	'l703: loop {
																		'b721: {
																			v2549 = any(&v2546);
																			if v2549 {
																				v2555 = ge64(v2547, splat64(128u64 as u64));
																				v2556 = and_r(v2546, v2555);
																				v2557 = any(&v2556);
																				if v2557 {
																					v2561 = bsl_r(v2556, add_r(v2548, splat(1u32 as u32)), v2548);
																					if v2557 {
																						v2565 = bsl_w(v2556, shr64(v2547, (7u64 as u32) % 64), v2547);
																						(v2546, v2547, v2548) = (v2556, v2565, v2561);
																						continue 'l703;
																					} else {
																						v2551 = v2561;
																						break 'b721;
																					}
																				} else {
																					v2551 = v2548;
																					break 'b721;
																				}
																			} else {
																				v2551 = v2548;
																				break 'b721;
																			}
																		}
																		v2552 = add_r(v2528, v2551);
																		v2520 = v2552;
																		break 'b682;
																	}
																}
															} else {
																v2520 = splat(v69 as u32);
																break 'b682;
															}
														}
														'b713: {
															v2521 = bsl_r(v2511, splat(0u32 as u32), v2520);
															if v875 {
																{ let v: R<1> = splat(0u32 as u32); for r in 0..1 { vst1q_u32((((cx.fp as u64 + 74240)) as *mut u32).add(16 * r), v.0[r]); } }
																v2569 = v367;
																(v2572, v2573) = (v2521, 1u32);
																'l696: loop {
																	v2574 = { let v = words1(v2572); let l = words1(splat(v2573 as u32)); let b = bits(&v25); let f = |j: usize| { let s = ((j as u32).wrapping_sub(l[j]) as usize) % 32; if l[j] <= j as u32 && s < 16 && b >> s & 1 != 0 { v[s] } else { v[j] } }; regs1(core::array::from_fn(f)) };
																	v2575 = iota(cx.lid0 % 32);
																	v2577 = cge_r(v2575, splat(v2573 as u32));
																	v2578 = bic_r(v25, v2577);
																	v2579 = bsl_r(v2578, v2572, v2574);
																	v2581 = cge_r(v872, splat(v2573 as u32));
																	v2583 = bsl_r(v2581, add_r(v2572, v2579), v2572);
																	v2584 = v2573.wrapping_shl(1u32 as u32);
																	if ((v2584 < 16u32)) {
																		(v2572, v2573) = (v2583, v2584);
																		continue 'l696;
																	} else {
																		v2588 = v2569;
																		v2589 = { let v = words1(v2583); let l = words1(splat(15u32 as u32)); let b = bits(&v25); let f = |j: usize| { let s = (l[j] as usize) % 32; if true && s < 16 && b >> s & 1 != 0 { v[s] } else { 0 } }; regs1(core::array::from_fn(f)) };
																		{ let v: R<1> = v2589; for r in 0..1 { vst1q_u32((((cx.fp as u64 + 74240)) as *mut u32).add(16 * r), v.0[r]); } }
																		v2591 = fla(cx.fp as u64 + 73984, 8);
																		{ let i = words1(iota(0)); stjf_u32(sub_r(v2583, v2521), |j| (((cx.fp as u64 + 73984)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
																		v2594 = fla(cx.fp as u64 + 73988, 8);
																		v2595 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 74240)) as *const u32).add(16 * r))));
																		v2596 = (((cx.fp as u64 + 74240).wrapping_add(first(&v25) as u64 * 4)) as *const u32).read_unaligned();
																		{ let i = words1(iota(0)); stjf_u32(splat(v2596 as u32), |j| (((cx.fp as u64 + 73988)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
																		cpy(at((cx.fp as u64 + 75264), iota(0), 8), at((cx.fp as u64 + 73984), iota(0), 8), &v25, 8);
																		break 'b713;
																	}
																}
															} else {
																(v2604, v2605) = (v2521, 1u32);
																'l697: loop {
																	v2606 = { let v = words1(v2604); let l = words1(splat(v2605 as u32)); let b = bits(&v25); let f = |j: usize| { let s = ((j as u32).wrapping_sub(l[j]) as usize) % 32; if l[j] <= j as u32 && s < 16 && b >> s & 1 != 0 { v[s] } else { v[j] } }; regs1(core::array::from_fn(f)) };
																	v2607 = iota(cx.lid0 % 32);
																	v2609 = cge_r(v2607, splat(v2605 as u32));
																	v2610 = bic_r(v25, v2609);
																	v2611 = bsl_r(v2610, v2604, v2606);
																	v2613 = cge_r(v872, splat(v2605 as u32));
																	v2615 = bsl_r(v2613, add_r(v2604, v2611), v2604);
																	v2616 = v2605.wrapping_shl(1u32 as u32);
																	if ((v2616 < 16u32)) {
																		(v2604, v2605) = (v2615, v2616);
																		continue 'l697;
																	} else {
																		'b724: {
																			{ let v: R<1> = v2615; for r in 0..1 { vst1q_u32((((cx.fp as u64 + 74240)) as *mut u32).add(16 * r), v.0[r]); } }
																			v2622 = ceq_r(v872, splat(15u32 as u32));
																			v2623 = any(&v2622);
																			if v2623 {
																				v2627 = add64(splat64(v59 as u64), mul64(cat_w(v873, R([vdupq_n_u32(0); 1])), splat64(4u64 as u64)));
																				v2628 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 74240)) as *const u32).add(16 * r))));
																				{ let i = words1(v873); stj_u32(v2622, v2628, |j| ((0u64.wrapping_add((v59 as u64))).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
																				break 'b724;
																			} else {
																				break 'b724;
																			}
																		}
																		'b752: {
																			if ((v874 <= 16u32)) {
																				v2636 = clt_r(v872, splat(v874 as u32));
																				v2637 = bic_r(v25, v2636);
																				v2641 = ld_u32(base_on(&v2636, 0u64.wrapping_add((v59 as u64))), ix_on(v2636, v872), 4);
																				v2642 = bsl_r(v2637, splat(0u32 as u32), v2641);
																				(v2649, v2650) = (v2642, 1u32);
																				'l736: loop {
																					v2651 = { let v = words1(v2649); let l = words1(splat(v2650 as u32)); let b = bits(&v25); let f = |j: usize| { let s = ((j as u32).wrapping_sub(l[j]) as usize) % 32; if l[j] <= j as u32 && s < 16 && b >> s & 1 != 0 { v[s] } else { v[j] } }; regs1(core::array::from_fn(f)) };
																					v2653 = cge_r(v2607, splat(v2650 as u32));
																					v2654 = bic_r(v25, v2653);
																					v2655 = bsl_r(v2654, v2649, v2651);
																					v2657 = cge_r(v872, splat(v2650 as u32));
																					v2659 = bsl_r(v2657, add_r(v2649, v2655), v2649);
																					v2660 = v2650.wrapping_shl(1u32 as u32);
																					if ((v2660 < 16u32)) {
																						(v2649, v2650) = (v2659, v2660);
																						continue 'l736;
																					} else {
																						v2664 = fla(cx.fp as u64 + 73984, 8);
																						v2665 = sub_r(v2659, v2642);
																						v2667 = { let v = words1(v2665); let l = words1(and_r(v873, splat(15u32 as u32))); let b = bits(&v25); let f = |j: usize| { let s = (l[j] as usize) % 32; if true && s < 16 && b >> s & 1 != 0 { v[s] } else { 0 } }; regs1(core::array::from_fn(f)) };
																						v2668 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 74240)) as *const u32).add(16 * r))));
																						{ let i = words1(iota(0)); stjf_u32(sub_r(add_r(v2667, v2668), v2521), |j| (((cx.fp as u64 + 73984)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
																						v2672 = fla(cx.fp as u64 + 73988, 8);
																						v2673 = { let v = words1(v2659); let l = words1(splat(15u32 as u32)); let b = bits(&v25); let f = |j: usize| { let s = (l[j] as usize) % 32; if true && s < 16 && b >> s & 1 != 0 { v[s] } else { 0 } }; regs1(core::array::from_fn(f)) };
																						{ let i = words1(iota(0)); stjf_u32(v2673, |j| (((cx.fp as u64 + 73988)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
																						break 'b752;
																					}
																				}
																			} else {
																				'b748: {
																					if v161 {
																						'b755: {
																							if v161 {
																								if ((0u32 < v874)) {
																									(v2695, v2696) = (0u32, 0u32);
																									'l758: loop {
																										v2699 = v59.wrapping_add((((v2695 as u64)).wrapping_mul(4u64)));
																										v2700 = (((v2699 as u64)) as *const u32).read_unaligned();
																										(((v2699 as u64)) as *mut u32).write_unaligned(v2696);
																										v2702 = v2696.wrapping_add(v2700);
																										if v161 {
																											v2715 = v2695.wrapping_add(1u32);
																											if v161 {
																												if ((v2715 < v874)) {
																													(v2695, v2696) = (v2715, v2702);
																													continue 'l758;
																												} else {
																													v2704 = v2702;
																													break 'b755;
																												}
																											} else {
																												v2704 = v2702;
																												break 'b755;
																											}
																										} else {
																											v2704 = v2702;
																											break 'b755;
																										}
																									}
																								} else {
																									v2704 = 0u32;
																									break 'b755;
																								}
																							} else {
																								v2704 = 0u32;
																								break 'b755;
																							}
																						}
																						(((v59.wrapping_add((((v874 as u64)).wrapping_mul(4u64))) as u64)) as *mut u32).write_unaligned(v2704);
																						break 'b748;
																					} else {
																						break 'b748;
																					}
																				}
																				v2679 = fla(cx.fp as u64 + 73984, 8);
																				v2683 = ld_u32((0u64.wrapping_add((v59 as u64))) as *const u8, v873, 4);
																				v2684 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 74240)) as *const u32).add(16 * r))));
																				{ let i = words1(iota(0)); stjf_u32(sub_r(add_r(v2683, v2684), v2521), |j| (((cx.fp as u64 + 73984)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
																				v2688 = fla(cx.fp as u64 + 73988, 8);
																				v2692 = (((v59.wrapping_add((((v874 as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
																				{ let i = words1(iota(0)); stjf_u32(splat(v2692 as u32), |j| (((cx.fp as u64 + 73988)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
																				break 'b752;
																			}
																		}
																		v2646 = fla(cx.fp as u64 + 73984, 8);
																		cpy(at((cx.fp as u64 + 75264), iota(0), 8), at((cx.fp as u64 + 73984), iota(0), 8), &v25, 8);
																		break 'b713;
																	}
																}
															}
														}
														'b729: {
															v2600 = fla(cx.fp as u64 + 71168, 8);
															cpy(at((cx.fp as u64 + 71168), iota(0), 8), at((cx.fp as u64 + 75264), iota(0), 8), &v25, 8);
															cpy(at((cx.fp as u64 + 70912), iota(0), 8), at((cx.fp as u64 + 71168), iota(0), 8), &v25, 8);
															if v1993 {
																v2725 = v2508;
																break 'b729;
															} else {
																v2725 = splat(if v1993 { u32::MAX } else { 0 });
																break 'b729;
															}
														}
														'b743: {
															v2726 = v2725;
															v2727 = any(&v2726);
															if v2727 {
																v2729 = v1976.wrapping_add(v2492);
																v2730 = ld_u32(((cx.fp as u64 + 70912)) as *const u8, iota(0), 8);
																v2731 = add_r(splat(v2729 as u32), v2730);
																v2732 = ld_u64((0u64.wrapping_add((v2496 as u64)).wrapping_add(0u64)) as *const u8, ix_on(v2726, v2493), 16);
																v2734 = id397dd8b37ce2fb2(Cx { fp: cx.fp.wrapping_add(72192), ..cx }, v2726, v233, v2731, v2732);
																v2735 = ld_u64((0u64.wrapping_add((v2496 as u64)).wrapping_add(8u64)) as *const u8, ix_on(v2726, v2493), 16);
																v2737 = id397dd8b37ce2fb2(Cx { fp: cx.fp.wrapping_add(72192), ..cx }, v2726, v233, v2734, v2735);
																break 'b743;
															} else {
																break 'b743;
															}
														}
														v2740 = fla(cx.fp as u64 + 70916, 8);
														v2741 = ld_u32(((cx.fp as u64 + 70916)) as *const u8, iota(0), 8);
														v2742 = (((cx.fp as u64 + 70916).wrapping_add(first(&v25) as u64 * 8)) as *const u32).read_unaligned();
														v2743 = v2492.wrapping_add(v2742);
														v2744 = v2491.wrapping_add(v131);
														if ((v2744 < v2377)) {
															(v2491, v2492) = (v2744, v2743);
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
												v2379 = (v1981 == 1u32);
												if v2379 {
													v2749 = v245.wrapping_add(2384u64);
													v2753 = v2749;
													break 'b565;
												} else {
													v2751 = v245.wrapping_add(51536u64);
													v2753 = v2751;
													break 'b565;
												}
											}
											'b586: {
												if v2379 {
													v2757 = 4096u32;
													break 'b586;
												} else {
													v2757 = 8192u32;
													break 'b586;
												}
											}
											(v2759, v2760, v2761) = (v25, v130, splat(0u32 as u32));
											'l595: loop {
												'b618: {
													v2762 = any(&v2759);
													if v2762 {
														v2767 = clt_r(v2760, splat(v2757 as u32));
														v2768 = and_r(v2759, v2767);
														v2769 = any(&v2768);
														if v2769 {
															v2775 = ld_u32((0u64.wrapping_add((v2753 as u64))) as *const u8, ix_on(v2768, v2760), 4);
															v2777 = cne_r(v2775, splat(0u32 as u32));
															v2778 = bic_r(v2768, v2777);
															v2781 = bsl_r(v2768, add_r(v2761, bsl_r(v2778, splat(0u32 as u32), splat(1u32 as u32))), v2761);
															if v2769 {
																v2785 = bsl_r(v2768, add_r(v2760, splat(v131 as u32)), v2760);
																(v2759, v2760, v2761) = (v2768, v2785, v2781);
																continue 'l595;
															} else {
																v2764 = v2781;
																break 'b618;
															}
														} else {
															v2764 = v2761;
															break 'b618;
														}
													} else {
														v2764 = v2761;
														break 'b618;
													}
												}
												'b640: {
													if v875 {
														v2788 = { let v = words1(v2764); let b = bits(&v25); let mut r: Option<u32> = None; for j in 0..16 { if b >> j & 1 != 0 { let x = (v[j] as u32); r = Some(match r { Some(a) => a.wrapping_add(x), None => x }); } } r.unwrap_or(0u32) };
														v2795 = v2788;
														break 'b640;
													} else {
														'b651: {
															v2790 = { let v = words1(v2764); let b = bits(&v25); let mut r: Option<u32> = None; for j in 0..16 { if b >> j & 1 != 0 { let x = (v[j] as u32); r = Some(match r { Some(a) => a.wrapping_add(x), None => x }); } } r.unwrap_or(0u32) };
															v2792 = ceq_r(v872, splat(0u32 as u32));
															v2793 = any(&v2792);
															if v2793 {
																{ let i = words1(v873); stj_u32(v2792, splat(v2790 as u32), |j| ((0u64.wrapping_add((v59 as u64))).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
																break 'b651;
															} else {
																break 'b651;
															}
														}
														{ let v: R<1> = splat(0u32 as u32); for r in 0..1 { vst1q_u32((((cx.fp as u64 + 74240)) as *mut u32).add(16 * r), v.0[r]); } }
														(v2806, v2807) = (v25, v872);
														'l657: loop {
															'b674: {
																v2808 = any(&v2806);
																if v2808 {
																	v2815 = clt_r(v2807, splat(v874 as u32));
																	v2816 = and_r(v2806, v2815);
																	v2817 = any(&v2816);
																	if v2817 {
																		v2823 = ld_u32((0u64.wrapping_add((v59 as u64))) as *const u8, ix_on(v2816, v2807), 4);
																		v2824 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 74240)) as *const u32).add(16 * r))));
																		{ let i = words1(iota(0)); stj_u32(v2816, add_r(v2824, v2823), |j| (((cx.fp as u64 + 74240)).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
																		if v2817 {
																			v2830 = bsl_r(v2816, add_r(v2807, splat(16u32 as u32)), v2807);
																			(v2806, v2807) = (v2816, v2830);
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
															v2810 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 74240)) as *const u32).add(16 * r))));
															v2811 = { let v = words1(v2810); let b = bits(&v25); let mut r: Option<u32> = None; for j in 0..16 { if b >> j & 1 != 0 { let x = (v[j] as u32); r = Some(match r { Some(a) => a.wrapping_add(x), None => x }); } } r.unwrap_or(0u32) };
															v2795 = v2811;
															break 'b640;
														}
													}
												}
												'b656: {
													if v1993 {
														v2835 = v159;
														break 'b656;
													} else {
														v2835 = splat(if v1993 { u32::MAX } else { 0 });
														break 'b656;
													}
												}
												'b671: {
													v2836 = v2835;
													v2837 = any(&v2836);
													if v2837 {
														v2839 = v1976.wrapping_add(v2263);
														v2841 = if11fbbc777158c4f(Cx { fp: cx.fp.wrapping_add(72192), ..cx }, v2836, v233, v2839, ((v2795 as u64)));
														if v2379 {
															v2848 = (((v245.wrapping_add(24u64) as u64)) as *const i64).read_unaligned();
															v2850 = (((v2848 as u64)) as i64);
															v2851 = v2850.wrapping_shl((1i64 as i64) as u32);
															v2855 = if11fbbc777158c4f(Cx { fp: cx.fp.wrapping_add(72192), ..cx }, v2836, v233, v2841, ((((v2851 ^ v2850.wrapping_shr((63i64 as i64) as u32))) as u64)));
															break 'b671;
														} else {
															break 'b671;
														}
													} else {
														break 'b671;
													}
												}
												'b684: {
													v2844 = (v2795 as u64);
													if ((v2844 >= 128u64)) {
														(v2858, v2859) = (1u32, v2844);
														'l683: loop {
															v2860 = v2858.wrapping_add(1u32);
															v2861 = v2859.wrapping_shr(7u64 as u32);
															if ((v2861 >= 128u64)) {
																(v2858, v2859) = (v2860, v2861);
																continue 'l683;
															} else {
																v2864 = v2860;
																break 'b684;
															}
														}
													} else {
														v2864 = 1u32;
														break 'b684;
													}
												}
												'b700: {
													if v2379 {
														v2871 = (((v245.wrapping_add(24u64) as u64)) as *const i64).read_unaligned();
														v2873 = (((v2871 as u64)) as i64);
														v2874 = v2873.wrapping_shl((1i64 as i64) as u32);
														v2877 = (((v2874 ^ v2873.wrapping_shr((63i64 as i64) as u32))) as u64);
														if ((v2877 >= 128u64)) {
															(v2890, v2891) = (1u32, v2877);
															'l708: loop {
																v2892 = v2890.wrapping_add(1u32);
																v2893 = v2891.wrapping_shr(7u64 as u32);
																if ((v2893 >= 128u64)) {
																	(v2890, v2891) = (v2892, v2893);
																	continue 'l708;
																} else {
																	v2881 = v2892;
																	break 'b700;
																}
															}
														} else {
															v2881 = 1u32;
															break 'b700;
														}
													} else {
														v2881 = 0u32;
														break 'b700;
													}
												}
												v2883 = v2263.wrapping_add(v2864.wrapping_add(v2881));
												v2884 = (v2753 as u64);
												v2885 = fla(cx.fp as u64 + 73984, 8);
												st64n((cx.fp as u64 + 73984) as u64, splat64(v59 as u64));
												{ let v: R<1> = splat(0u32 as u32); for r in 0..1 { vst1q_u32((((cx.fp as u64 + 74240)) as *mut u32).add(16 * r), v.0[r]); } }
												if ((0u32 < v2757)) {
													(v2900, v2901) = (0u32, v2883);
													'l718: loop {
														'b733: {
															v2902 = add_r(splat(v2900 as u32), v130);
															v2904 = clt_r(v2902, splat(v2757 as u32));
															v2905 = bic_r(v25, v2904);
															v2906 = (v2884 as u64);
															v2910 = ld_u32(base_on(&v2904, 0u64.wrapping_add((v2906 as u64))), ix_on(v2904, v2902), 4);
															v2911 = bsl_r(v2905, splat(0u32 as u32), v2910);
															v2912 = cne_r(v2911, splat(0u32 as u32));
															v2913 = v2912;
															v2914 = bic_r(v25, v2913);
															v2916 = bsl_r(v2914, splat(0u32 as u32), add_r(v2902, splat(1u32 as u32)));
															v2917 = ld64n((cx.fp as u64 + 73984) as u64);
															v2918 = (((cx.fp as u64 + 73984).wrapping_add(first(&v25) as u64 * 8)) as *const u64).read_unaligned();
															v2919 = fla(cx.fp as u64 + 79360, 4);
															{ let v: R<1> = splat(1u32 as u32); for r in 0..1 { vst1q_u32((((cx.fp as u64 + 79360)) as *mut u32).add(16 * r), v.0[r]); } }
															v2921 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 79360)) as *const u32).add(16 * r))));
															v2922 = (((cx.fp as u64 + 79360).wrapping_add(first(&v25) as u64 * 4)) as *const u32).read_unaligned();
															if ((v2922 < 16u32)) {
																v2927 = v2916;
																'l732: loop {
																	v2928 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 79360)) as *const u32).add(16 * r))));
																	v2929 = (((cx.fp as u64 + 79360).wrapping_add(first(&v25) as u64 * 4)) as *const u32).read_unaligned();
																	v2930 = { let v = words1(v2927); let l = words1(splat(v2929 as u32)); let b = bits(&v25); let f = |j: usize| { let s = ((j as u32).wrapping_sub(l[j]) as usize) % 32; if l[j] <= j as u32 && s < 16 && b >> s & 1 != 0 { v[s] } else { v[j] } }; regs1(core::array::from_fn(f)) };
																	v2931 = iota(cx.lid0 % 32);
																	v2933 = cge_r(v2931, splat(v2929 as u32));
																	v2934 = bic_r(v25, v2933);
																	v2935 = bsl_r(v2934, v2927, v2930);
																	v2936 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 79360)) as *const u32).add(16 * r))));
																	v2937 = cge_r(v872, v2936);
																	v2940 = and_r(v2937, cgt_r(v2935, v2927));
																	v2941 = bsl_r(v2940, v2935, v2927);
																	v2942 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 79360)) as *const u32).add(16 * r))));
																	{ let v: R<1> = R(core::array::from_fn(|r| vshlq_u32(v2942.0[r], vdupq_n_s32((((1u32 as u32) % 32) as i32))))); for r in 0..1 { vst1q_u32((((cx.fp as u64 + 79360)) as *mut u32).add(16 * r), v.0[r]); } }
																	v2945 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 79360)) as *const u32).add(16 * r))));
																	v2946 = (((cx.fp as u64 + 79360).wrapping_add(first(&v25) as u64 * 4)) as *const u32).read_unaligned();
																	if ((v2946 < 16u32)) {
																		v2927 = v2941;
																		continue 'l732;
																	} else {
																		v2949 = v2941;
																		break 'b733;
																	}
																}
															} else {
																v2949 = v2916;
																break 'b733;
															}
														}
														'b749: {
															v2950 = { let v = words1(v2949); let l = words1(splat(1u32 as u32)); let b = bits(&v25); let f = |j: usize| { let s = ((j as u32).wrapping_sub(l[j]) as usize) % 32; if l[j] <= j as u32 && s < 16 && b >> s & 1 != 0 { v[s] } else { v[j] } }; regs1(core::array::from_fn(f)) };
															v2951 = iota(cx.lid0 % 32);
															v2953 = cge_r(v2951, splat(1u32 as u32));
															v2954 = bic_r(v25, v2953);
															{ let v: R<1> = bsl_r(v2954, v2949, v2950); for r in 0..1 { vst1q_u32((((cx.fp as u64 + 79360)) as *mut u32).add(16 * r), v.0[r]); } }
															v2958 = ceq_r(v872, splat(0u32 as u32));
															{ let i = words1(iota(0)); stj_u32(v2958, splat(0u32 as u32), |j| (((cx.fp as u64 + 79360)).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
															v2961 = ceq_r(v872, splat(15u32 as u32));
															v2962 = any(&v2961);
															if v2962 {
																{ let i = words1(v873); stj_u32(v2961, v2949, |j| ((0u64.wrapping_add((v2918 as u64))).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
																break 'b749;
															} else {
																break 'b749;
															}
														}
														'b760: {
															v2975 = (0u32 < v874);
															if v2975 {
																(v2977, v2978, v2979) = (0u32, splat(0u32 as u32), 0u32);
																'l759: loop {
																	'b769: {
																		v2983 = (((v2918.wrapping_add((((v2977 as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
																		v2984 = clt_r(splat(v2977 as u32), v873);
																		v2987 = and_r(v2984, cgt_r(splat(v2983 as u32), v2978));
																		v2988 = bsl_r(v2987, splat(v2983 as u32), v2978);
																		if ((v2983 > v2979)) {
																			v3024 = v2983;
																			break 'b769;
																		} else {
																			v3024 = v2979;
																			break 'b769;
																		}
																	}
																	v3025 = v2977.wrapping_add(1u32);
																	if ((v3025 < v874)) {
																		(v2977, v2978, v2979) = (v3025, v2988, v3024);
																		continue 'l759;
																	} else {
																		(v2991, v2992) = (v2988, v3024);
																		break 'b760;
																	}
																}
															} else {
																(v2991, v2992) = (splat(0u32 as u32), 0u32);
																break 'b760;
															}
														}
														'b771: {
															v2994 = fla(cx.fp as u64 + 80128, 8);
															v2995 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 79360)) as *const u32).add(16 * r))));
															v2997 = cgt_r(v2991, v2995);
															v2998 = bic_r(v25, v2997);
															v2999 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 79360)) as *const u32).add(16 * r))));
															{ let i = words1(iota(0)); stjf_u32(bsl_r(v2998, v2999, v2991), |j| (((cx.fp as u64 + 80128)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
															v3002 = fla(cx.fp as u64 + 80132, 8);
															{ let i = words1(iota(0)); stjf_u32(splat(v2992 as u32), |j| (((cx.fp as u64 + 80132)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
															v3004 = fla(cx.fp as u64 + 80896, 8);
															cpy(at((cx.fp as u64 + 80896), iota(0), 8), at((cx.fp as u64 + 80128), iota(0), 8), &v25, 8);
															v3006 = fla(cx.fp as u64 + 75520, 8);
															cpy(at((cx.fp as u64 + 75520), iota(0), 8), at((cx.fp as u64 + 80896), iota(0), 8), &v25, 8);
															cpy(at((cx.fp as u64 + 75264), iota(0), 8), at((cx.fp as u64 + 75520), iota(0), 8), &v25, 8);
															v3009 = ld_u32(((cx.fp as u64 + 75264)) as *const u8, iota(0), 8);
															v3011 = cne_r(v3009, splat(0u32 as u32));
															v3012 = bic_r(v25, v3011);
															v3013 = ld_u32(((cx.fp as u64 + 75264)) as *const u8, iota(0), 8);
															v3014 = sub_r(v3013, splat(1u32 as u32));
															v3015 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 74240)) as *const u32).add(16 * r))));
															v3016 = bsl_r(v3012, v3015, v3014);
															v3017 = fla(cx.fp as u64 + 76032, 8);
															v3018 = any(&v2913);
															if v3018 {
																v3031 = cat_w(sub_r(v2902, v3016), R([vdupq_n_u32(0); 1]));
																(v3039, v3040, v3041) = (v2913, v3031, splat(1u32 as u32));
																'l770: loop {
																	'b782: {
																		v3042 = any(&v3039);
																		if v3042 {
																			v3047 = v3040;
																			v3049 = ge64(v3047, splat64(128u64 as u64));
																			v3050 = and_r(v3039, v3049);
																			v3051 = any(&v3050);
																			if v3051 {
																				v3055 = bsl_r(v3050, add_r(v3041, splat(1u32 as u32)), v3041);
																				if v3051 {
																					v3060 = bsl_w(v3050, shr64(v3047, (7u64 as u32) % 64), v3040);
																					(v3039, v3040, v3041) = (v3050, v3060, v3055);
																					continue 'l770;
																				} else {
																					v3044 = v3055;
																					break 'b782;
																				}
																			} else {
																				v3044 = v3041;
																				break 'b782;
																			}
																		} else {
																			v3044 = v3041;
																			break 'b782;
																		}
																	}
																	v3045 = cat_w(v2911, R([vdupq_n_u32(0); 1]));
																	(v3063, v3064, v3065) = (v2913, v3045, splat(1u32 as u32));
																	'l787: loop {
																		'b799: {
																			v3066 = any(&v3063);
																			if v3066 {
																				v3071 = v3064;
																				v3073 = ge64(v3071, splat64(128u64 as u64));
																				v3074 = and_r(v3063, v3073);
																				v3075 = any(&v3074);
																				if v3075 {
																					v3079 = bsl_r(v3074, add_r(v3065, splat(1u32 as u32)), v3065);
																					if v3075 {
																						v3084 = bsl_w(v3074, shr64(v3071, (7u64 as u32) % 64), v3064);
																						(v3063, v3064, v3065) = (v3074, v3084, v3079);
																						continue 'l787;
																					} else {
																						v3068 = v3079;
																						break 'b799;
																					}
																				} else {
																					v3068 = v3065;
																					break 'b799;
																				}
																			} else {
																				v3068 = v3065;
																				break 'b799;
																			}
																		}
																		v3069 = add_r(v3044, v3068);
																		v3034 = v3069;
																		break 'b771;
																	}
																}
															} else {
																v3034 = splat(v69 as u32);
																break 'b771;
															}
														}
														'b794: {
															v3035 = bsl_r(v2914, splat(0u32 as u32), v3034);
															v3036 = ld64n((cx.fp as u64 + 73984) as u64);
															v3037 = (((cx.fp as u64 + 73984).wrapping_add(first(&v25) as u64 * 8)) as *const u64).read_unaligned();
															if v875 {
																{ let v: R<1> = splat(0u32 as u32); for r in 0..1 { vst1q_u32((((cx.fp as u64 + 79360)) as *mut u32).add(16 * r), v.0[r]); } }
																(v3090, v3091) = (v3035, 1u32);
																'l783: loop {
																	v3092 = { let v = words1(v3090); let l = words1(splat(v3091 as u32)); let b = bits(&v25); let f = |j: usize| { let s = ((j as u32).wrapping_sub(l[j]) as usize) % 32; if l[j] <= j as u32 && s < 16 && b >> s & 1 != 0 { v[s] } else { v[j] } }; regs1(core::array::from_fn(f)) };
																	v3094 = cge_r(v2951, splat(v3091 as u32));
																	v3095 = bic_r(v25, v3094);
																	v3096 = bsl_r(v3095, v3090, v3092);
																	v3098 = cge_r(v872, splat(v3091 as u32));
																	v3100 = bsl_r(v3098, add_r(v3090, v3096), v3090);
																	v3101 = v3091.wrapping_shl(1u32 as u32);
																	if ((v3101 < 16u32)) {
																		(v3090, v3091) = (v3100, v3101);
																		continue 'l783;
																	} else {
																		v3105 = { let v = words1(v3100); let l = words1(splat(15u32 as u32)); let b = bits(&v25); let f = |j: usize| { let s = (l[j] as usize) % 32; if true && s < 16 && b >> s & 1 != 0 { v[s] } else { 0 } }; regs1(core::array::from_fn(f)) };
																		{ let v: R<1> = v3105; for r in 0..1 { vst1q_u32((((cx.fp as u64 + 79360)) as *mut u32).add(16 * r), v.0[r]); } }
																		v3107 = fla(cx.fp as u64 + 79104, 8);
																		{ let i = words1(iota(0)); stjf_u32(sub_r(v3100, v3035), |j| (((cx.fp as u64 + 79104)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
																		v3110 = fla(cx.fp as u64 + 79108, 8);
																		v3111 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 79360)) as *const u32).add(16 * r))));
																		v3112 = (((cx.fp as u64 + 79360).wrapping_add(first(&v25) as u64 * 4)) as *const u32).read_unaligned();
																		{ let i = words1(iota(0)); stjf_u32(splat(v3112 as u32), |j| (((cx.fp as u64 + 79108)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
																		v3114 = fla(cx.fp as u64 + 80384, 8);
																		cpy(at((cx.fp as u64 + 80384), iota(0), 8), at((cx.fp as u64 + 79104), iota(0), 8), &v25, 8);
																		break 'b794;
																	}
																}
															} else {
																(v3122, v3123) = (v3035, 1u32);
																'l784: loop {
																	v3124 = { let v = words1(v3122); let l = words1(splat(v3123 as u32)); let b = bits(&v25); let f = |j: usize| { let s = ((j as u32).wrapping_sub(l[j]) as usize) % 32; if l[j] <= j as u32 && s < 16 && b >> s & 1 != 0 { v[s] } else { v[j] } }; regs1(core::array::from_fn(f)) };
																	v3126 = cge_r(v2951, splat(v3123 as u32));
																	v3127 = bic_r(v25, v3126);
																	v3128 = bsl_r(v3127, v3122, v3124);
																	v3130 = cge_r(v872, splat(v3123 as u32));
																	v3132 = bsl_r(v3130, add_r(v3122, v3128), v3122);
																	v3133 = v3123.wrapping_shl(1u32 as u32);
																	if ((v3133 < 16u32)) {
																		(v3122, v3123) = (v3132, v3133);
																		continue 'l784;
																	} else {
																		'b802: {
																			{ let v: R<1> = v3132; for r in 0..1 { vst1q_u32((((cx.fp as u64 + 79360)) as *mut u32).add(16 * r), v.0[r]); } }
																			if v2962 {
																				v3141 = add64(splat64(v3037 as u64), mul64(cat_w(v873, R([vdupq_n_u32(0); 1])), splat64(4u64 as u64)));
																				v3142 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 79360)) as *const u32).add(16 * r))));
																				{ let i = words1(v873); stj_u32(v2961, v3142, |j| ((0u64.wrapping_add((v3037 as u64))).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
																				break 'b802;
																			} else {
																				break 'b802;
																			}
																		}
																		'b821: {
																			if ((v874 <= 16u32)) {
																				v3150 = clt_r(v872, splat(v874 as u32));
																				v3151 = bic_r(v25, v3150);
																				v3155 = ld_u32(base_on(&v3150, 0u64.wrapping_add((v3037 as u64))), ix_on(v3150, v872), 4);
																				v3156 = bsl_r(v3151, splat(0u32 as u32), v3155);
																				(v3164, v3165) = (v3156, 1u32);
																				'l810: loop {
																					v3166 = { let v = words1(v3164); let l = words1(splat(v3165 as u32)); let b = bits(&v25); let f = |j: usize| { let s = ((j as u32).wrapping_sub(l[j]) as usize) % 32; if l[j] <= j as u32 && s < 16 && b >> s & 1 != 0 { v[s] } else { v[j] } }; regs1(core::array::from_fn(f)) };
																					v3168 = cge_r(v2951, splat(v3165 as u32));
																					v3169 = bic_r(v25, v3168);
																					v3170 = bsl_r(v3169, v3164, v3166);
																					v3172 = cge_r(v872, splat(v3165 as u32));
																					v3174 = bsl_r(v3172, add_r(v3164, v3170), v3164);
																					v3175 = v3165.wrapping_shl(1u32 as u32);
																					if ((v3175 < 16u32)) {
																						(v3164, v3165) = (v3174, v3175);
																						continue 'l810;
																					} else {
																						v3179 = fla(cx.fp as u64 + 79104, 8);
																						v3180 = sub_r(v3174, v3156);
																						v3182 = { let v = words1(v3180); let l = words1(and_r(v873, splat(15u32 as u32))); let b = bits(&v25); let f = |j: usize| { let s = (l[j] as usize) % 32; if true && s < 16 && b >> s & 1 != 0 { v[s] } else { 0 } }; regs1(core::array::from_fn(f)) };
																						v3183 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 79360)) as *const u32).add(16 * r))));
																						{ let i = words1(iota(0)); stjf_u32(sub_r(add_r(v3182, v3183), v3035), |j| (((cx.fp as u64 + 79104)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
																						v3187 = fla(cx.fp as u64 + 79108, 8);
																						v3188 = { let v = words1(v3174); let l = words1(splat(15u32 as u32)); let b = bits(&v25); let f = |j: usize| { let s = (l[j] as usize) % 32; if true && s < 16 && b >> s & 1 != 0 { v[s] } else { 0 } }; regs1(core::array::from_fn(f)) };
																						{ let i = words1(iota(0)); stjf_u32(v3188, |j| (((cx.fp as u64 + 79108)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
																						break 'b821;
																					}
																				}
																			} else {
																				'b818: {
																					if v161 {
																						'b824: {
																							if v161 {
																								if v2975 {
																									(v3210, v3211) = (0u32, 0u32);
																									'l826: loop {
																										v3214 = v3037.wrapping_add((((v3210 as u64)).wrapping_mul(4u64)));
																										v3215 = (((v3214 as u64)) as *const u32).read_unaligned();
																										(((v3214 as u64)) as *mut u32).write_unaligned(v3211);
																										v3217 = v3211.wrapping_add(v3215);
																										if v161 {
																											v3229 = v3210.wrapping_add(1u32);
																											if v161 {
																												if ((v3229 < v874)) {
																													(v3210, v3211) = (v3229, v3217);
																													continue 'l826;
																												} else {
																													v3219 = v3217;
																													break 'b824;
																												}
																											} else {
																												v3219 = v3217;
																												break 'b824;
																											}
																										} else {
																											v3219 = v3217;
																											break 'b824;
																										}
																									}
																								} else {
																									v3219 = 0u32;
																									break 'b824;
																								}
																							} else {
																								v3219 = 0u32;
																								break 'b824;
																							}
																						}
																						(((v3037.wrapping_add((((v874 as u64)).wrapping_mul(4u64))) as u64)) as *mut u32).write_unaligned(v3219);
																						break 'b818;
																					} else {
																						break 'b818;
																					}
																				}
																				v3194 = fla(cx.fp as u64 + 79104, 8);
																				v3198 = ld_u32((0u64.wrapping_add((v3037 as u64))) as *const u8, v873, 4);
																				v3199 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 79360)) as *const u32).add(16 * r))));
																				{ let i = words1(iota(0)); stjf_u32(sub_r(add_r(v3198, v3199), v3035), |j| (((cx.fp as u64 + 79104)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
																				v3203 = fla(cx.fp as u64 + 79108, 8);
																				v3207 = (((v3037.wrapping_add((((v874 as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
																				{ let i = words1(iota(0)); stjf_u32(splat(v3207 as u32), |j| (((cx.fp as u64 + 79108)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
																				break 'b821;
																			}
																		}
																		v3160 = fla(cx.fp as u64 + 79104, 8);
																		v3161 = fla(cx.fp as u64 + 80384, 8);
																		cpy(at((cx.fp as u64 + 80384), iota(0), 8), at((cx.fp as u64 + 79104), iota(0), 8), &v25, 8);
																		break 'b794;
																	}
																}
															}
														}
														'b805: {
															v3117 = fla(cx.fp as u64 + 80384, 8);
															v3118 = fla(cx.fp as u64 + 76288, 8);
															cpy(at((cx.fp as u64 + 76288), iota(0), 8), at((cx.fp as u64 + 80384), iota(0), 8), &v25, 8);
															cpy(at((cx.fp as u64 + 76032), iota(0), 8), at((cx.fp as u64 + 76288), iota(0), 8), &v25, 8);
															if v1993 {
																v3239 = v2912;
																break 'b805;
															} else {
																v3239 = splat(if v1993 { u32::MAX } else { 0 });
																break 'b805;
															}
														}
														'b813: {
															v3240 = v3239;
															v3241 = any(&v3240);
															if v3241 {
																v3243 = v1976.wrapping_add(v2901);
																v3244 = ld_u32(((cx.fp as u64 + 76032)) as *const u8, iota(0), 8);
																v3245 = add_r(splat(v3243 as u32), v3244);
																v3248 = id397dd8b37ce2fb2(Cx { fp: cx.fp.wrapping_add(77312), ..cx }, v3240, v233, v3245, cat_w(sub_r(v2902, v3016), R([vdupq_n_u32(0); 1])));
																v3250 = id397dd8b37ce2fb2(Cx { fp: cx.fp.wrapping_add(77312), ..cx }, v3240, v233, v3248, cat_w(v2911, R([vdupq_n_u32(0); 1])));
																break 'b813;
															} else {
																break 'b813;
															}
														}
														'b825: {
															v3253 = fla(cx.fp as u64 + 76036, 8);
															v3254 = ld_u32(((cx.fp as u64 + 76036)) as *const u8, iota(0), 8);
															v3255 = (((cx.fp as u64 + 76036).wrapping_add(first(&v25) as u64 * 8)) as *const u32).read_unaligned();
															v3256 = v2901.wrapping_add(v3255);
															v3257 = fla(cx.fp as u64 + 75268, 8);
															v3258 = ld_u32(((cx.fp as u64 + 75268)) as *const u8, iota(0), 8);
															v3259 = (((cx.fp as u64 + 75268).wrapping_add(first(&v25) as u64 * 8)) as *const u32).read_unaligned();
															if ((v3259 != 0u32)) {
																v3262 = ld_u32(((cx.fp as u64 + 75268)) as *const u8, iota(0), 8);
																v3263 = (((cx.fp as u64 + 75268).wrapping_add(first(&v25) as u64 * 8)) as *const u32).read_unaligned();
																{ let v: R<1> = splat(v3263.wrapping_sub(1u32) as u32); for r in 0..1 { vst1q_u32((((cx.fp as u64 + 74240)) as *mut u32).add(16 * r), v.0[r]); } }
																break 'b825;
															} else {
																break 'b825;
															}
														}
														v3268 = v2900.wrapping_add(v131);
														if ((v3268 < v2757)) {
															(v2900, v2901) = (v3268, v3256);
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
								if v161 {
									v3273 = v310.wrapping_add(216u32);
									v3276 = (((v3273 & ((!0u32)))) as i64);
									v3279 = (((v233.wrapping_add(((v3273 as u64))) as u64)) as *const i32).read_unaligned();
									v3283 = (v3276.wrapping_add((((v3279 as i64)).wrapping_mul((1i64 as i64)))) as u32);
									ia08e8d4b64d6d2d5(Cx { fp: cx.fp.wrapping_add(67584), ..cx }, v160, v233, v3283.wrapping_add(8u32.wrapping_mul(v158)), v1976, v1139, 1u32);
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

