//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, improper_ctypes_definitions, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use core::arch::aarch64::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::neon::w16::*;
use super::shared::*;

/// `predictForest1LaneKernel`'s chunk of every lane.
pub(super) unsafe fn i7b81ad955c6b6201(cx: Cx) {
	let (fp, cx) = (cx.fp, &cx);
	let mut v17: R<4>;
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
	let mut v29: u32;
	let mut v35: R<4>;
	let mut v59: bool;
	let mut v61: u32;
	let mut v63: u32;
	let mut v65: u32;
	let mut v67: u32;
	let mut v69: u32;
	let mut v72: u32;
	let mut v76: u32;
	let mut v81: u32;
	let mut v86: u32;
	let mut v100: u32;
	let mut v101: R<4>;
	let mut v102: u32;
	let mut v103: R<4>;
	let mut v106: u32;
	let mut v108: R<4>;
	let mut v110: R<4>;
	let mut v111: R<4>;
	let mut v112: bool;
	let mut v90: u32;
	let mut v95: u32;
	let mut v114: u32;
	let mut v115: R<4>;
	let mut v117: R<4>;
	let mut v119: R<4>;
	let mut v120: bool;
	let mut v121: bool;
	let mut v127: R<4>;
	let mut v128: R<4>;
	let mut v129: R<4>;
	let mut v130: R<4>;
	let mut v131: R<4>;
	let mut v132: R<4>;
	let mut v133: R<4>;
	let mut v134: R<4>;
	let mut v135: R<4>;
	let mut v136: R<4>;
	let mut v137: R<4>;
	let mut v155: u64;
	let mut v157: u32;
	let mut v159: R<4>;
	let mut v160: R<4>;
	let mut v163: R<4>;
	let mut v141: R<4>;
	let mut v142: R<4>;
	let mut v146: R<4>;
	let mut v147: R<4>;
	let mut v148: R<4>;
	let mut v149: R<4>;
	let mut v150: bool;
	let mut v449: R<4>;
	let mut v450: R<4>;
	let mut v451: R<4>;
	let mut v452: R<4>;
	let mut v453: R<4>;
	let mut v454: R<4>;
	let mut v455: R<4>;
	let mut v456: R<4>;
	let mut v457: R<4>;
	let mut v458: R<4>;
	let mut v459: R<4>;
	let mut v460: R<4>;
	let mut v461: R<4>;
	let mut v462: R<4>;
	let mut v445: R<4>;
	let mut v446: R<4>;
	let mut v169: u64;
	let mut v171: u32;
	let mut v173: R<4>;
	let mut v174: R<4>;
	let mut v177: R<4>;
	let mut v463: bool;
	let mut v447: bool;
	let mut v471: R<4>;
	let mut v473: R<4>;
	let mut v474: R<4>;
	let mut v475: bool;
	let mut v465: R<4>;
	let mut v466: R<4>;
	let mut v467: R<4>;
	let mut v1478: R<4>;
	let mut v1479: R<4>;
	let mut v1480: R<4>;
	let mut v1481: R<4>;
	let mut v1482: R<4>;
	let mut v1483: R<4>;
	let mut v1475: R<4>;
	let mut v1476: R<4>;
	let mut v183: u64;
	let mut v185: u32;
	let mut v187: R<4>;
	let mut v188: R<4>;
	let mut v191: R<4>;
	let mut v479: R<8>;
	let mut v481: R<4>;
	let mut v482: R<4>;
	let mut v484: R<8>;
	let mut v486: R<4>;
	let mut v487: R<4>;
	let mut v489: R<8>;
	let mut v491: R<4>;
	let mut v492: R<4>;
	let mut v494: R<8>;
	let mut v496: R<4>;
	let mut v499: R<4>;
	let mut v500: R<4>;
	let mut v501: R<4>;
	let mut v502: R<4>;
	let mut v503: R<4>;
	let mut v504: R<4>;
	let mut v505: R<4>;
	let mut v506: R<4>;
	let mut v507: R<4>;
	let mut v508: R<4>;
	let mut v468: R<4>;
	let mut v469: bool;
	let mut v1484: bool;
	let mut v509: bool;
	let mut v1302: R<4>;
	let mut v1303: R<4>;
	let mut v1304: bool;
	let mut v1487: R<4>;
	let mut v1488: R<4>;
	let mut v1489: bool;
	let mut v1730: R<4>;
	let mut v1735: R<4>;
	let mut v197: u64;
	let mut v199: u32;
	let mut v201: R<4>;
	let mut v202: R<4>;
	let mut v205: R<4>;
	let mut v522: bool;
	let mut v511: R<4>;
	let mut v512: R<4>;
	let mut v513: R<4>;
	let mut v514: R<4>;
	let mut v515: R<4>;
	let mut v516: R<4>;
	let mut v517: R<4>;
	let mut v518: R<4>;
	let mut v1309: R<4>;
	let mut v1310: R<4>;
	let mut v1311: R<4>;
	let mut v1312: R<4>;
	let mut v1313: R<4>;
	let mut v1314: R<4>;
	let mut v1493: R<8>;
	let mut v1495: R<4>;
	let mut v526: R<4>;
	let mut v529: R<4>;
	let mut v519: R<4>;
	let mut v821: R<4>;
	let mut v822: R<4>;
	let mut v823: R<4>;
	let mut v824: R<4>;
	let mut v1315: bool;
	let mut v1511: R<4>;
	let mut v1512: R<4>;
	let mut v211: u64;
	let mut v213: u32;
	let mut v215: R<4>;
	let mut v216: R<4>;
	let mut v219: R<4>;
	let mut v531: R<4>;
	let mut v533: R<4>;
	let mut v536: R<4>;
	let mut v537: R<4>;
	let mut v538: bool;
	let mut v825: bool;
	let mut v1318: R<4>;
	let mut v1319: R<4>;
	let mut v1320: bool;
	let mut v1498: R<4>;
	let mut v1499: R<4>;
	let mut v1500: R<4>;
	let mut v1501: R<4>;
	let mut v1502: i32;
	let mut v1513: R<4>;
	let mut v1514: bool;
	let mut v541: R<4>;
	let mut v543: R<8>;
	let mut v545: R<8>;
	let mut v546: u64;
	let mut v548: R<8>;
	let mut v549: R<4>;
	let mut v551: R<4>;
	let mut v552: R<4>;
	let mut v553: R<4>;
	let mut v555: R<4>;
	let mut v556: R<4>;
	let mut v557: R<4>;
	let mut v561: R<4>;
	let mut v563: R<4>;
	let mut v564: R<4>;
	let mut v565: R<4>;
	let mut v567: R<4>;
	let mut v568: R<4>;
	let mut v570: R<4>;
	let mut v575: R<4>;
	let mut v576: bool;
	let mut v830: R<4>;
	let mut v833: R<4>;
	let mut v834: R<4>;
	let mut v835: bool;
	let mut v827: R<4>;
	let mut v828: R<4>;
	let mut v1324: R<8>;
	let mut v1326: R<4>;
	let mut v1329: R<4>;
	let mut v1330: i32;
	let mut v1331: R<4>;
	let mut v1332: R<4>;
	let mut v1504: R<4>;
	let mut v1505: R<4>;
	let mut v1506: R<4>;
	let mut v1507: R<4>;
	let mut v1508: R<4>;
	let mut v1509: bool;
	let mut v1685: R<4>;
	let mut v1686: R<4>;
	let mut v1687: f32;
	let mut v1688: R<4>;
	let mut v1689: R<4>;
	let mut v1690: R<4>;
	let mut v1691: R<4>;
	let mut v1692: R<4>;
	let mut v1693: bool;
	let mut v1696: R<4>;
	let mut v1697: R<4>;
	let mut v1698: R<4>;
	let mut v225: u64;
	let mut v227: u32;
	let mut v229: R<4>;
	let mut v230: R<4>;
	let mut v233: R<4>;
	let mut v582: R<8>;
	let mut v584: R<4>;
	let mut v585: R<4>;
	let mut v586: R<4>;
	let mut v587: R<4>;
	let mut v592: R<4>;
	let mut v598: R<4>;
	let mut v601: R<4>;
	let mut v839: R<4>;
	let mut v841: R<8>;
	let mut v843: R<8>;
	let mut v844: u64;
	let mut v846: R<8>;
	let mut v847: R<4>;
	let mut v849: R<4>;
	let mut v850: R<4>;
	let mut v851: R<4>;
	let mut v853: R<4>;
	let mut v854: R<4>;
	let mut v855: R<4>;
	let mut v859: R<4>;
	let mut v861: R<4>;
	let mut v862: R<4>;
	let mut v863: R<4>;
	let mut v865: R<4>;
	let mut v866: R<4>;
	let mut v868: R<4>;
	let mut v873: R<4>;
	let mut v874: bool;
	let mut v914: R<4>;
	let mut v915: R<4>;
	let mut v916: R<4>;
	let mut v917: R<4>;
	let mut v1333: bool;
	let mut v1524: R<4>;
	let mut v1526: R<8>;
	let mut v1528: R<8>;
	let mut v1529: u64;
	let mut v1531: R<8>;
	let mut v1532: R<4>;
	let mut v1534: R<4>;
	let mut v1535: R<4>;
	let mut v1536: R<4>;
	let mut v1539: R<4>;
	let mut v1540: R<4>;
	let mut v1706: R<4>;
	let mut v1708: R<4>;
	let mut v1709: R<4>;
	let mut v1713: R<8>;
	let mut v1716: R<4>;
	let mut v1717: R<4>;
	let mut v1718: R<4>;
	let mut v1722: R<4>;
	let mut v1723: R<4>;
	let mut v1724: R<4>;
	let mut v1699: R<4>;
	let mut v1700: R<4>;
	let mut v1701: bool;
	let mut v602: R<4>;
	let mut v603: R<4>;
	let mut v604: R<4>;
	let mut v609: R<4>;
	let mut v611: R<4>;
	let mut v613: R<8>;
	let mut v615: R<8>;
	let mut v617: R<8>;
	let mut v618: R<4>;
	let mut v620: R<4>;
	let mut v621: R<4>;
	let mut v622: R<4>;
	let mut v624: R<4>;
	let mut v625: R<4>;
	let mut v626: R<4>;
	let mut v630: R<4>;
	let mut v632: R<4>;
	let mut v633: R<4>;
	let mut v634: R<4>;
	let mut v636: R<4>;
	let mut v637: R<4>;
	let mut v639: R<4>;
	let mut v644: R<4>;
	let mut v645: bool;
	let mut v880: R<8>;
	let mut v882: R<4>;
	let mut v883: R<4>;
	let mut v884: R<4>;
	let mut v885: R<4>;
	let mut v890: R<4>;
	let mut v896: R<4>;
	let mut v899: R<4>;
	let mut v918: bool;
	let mut v1349: u32;
	let mut v1350: bool;
	let mut v1335: R<4>;
	let mut v1336: R<4>;
	let mut v1542: R<4>;
	let mut v1546: R<4>;
	let mut v1551: R<4>;
	let mut v1556: R<4>;
	let mut v1561: R<4>;
	let mut v1565: R<4>;
	let mut v1568: R<4>;
	let mut v1727: R<4>;
	let mut v239: u64;
	let mut v241: u32;
	let mut v243: R<4>;
	let mut v244: R<4>;
	let mut v247: R<4>;
	let mut v650: R<8>;
	let mut v652: R<4>;
	let mut v653: R<4>;
	let mut v654: R<4>;
	let mut v655: R<4>;
	let mut v660: R<4>;
	let mut v666: R<4>;
	let mut v669: R<4>;
	let mut v900: R<4>;
	let mut v901: R<4>;
	let mut v902: R<4>;
	let mut v907: R<4>;
	let mut v908: R<4>;
	let mut v909: bool;
	let mut v923: R<4>;
	let mut v926: R<4>;
	let mut v927: R<4>;
	let mut v928: bool;
	let mut v920: R<4>;
	let mut v921: R<4>;
	let mut v1354: R<4>;
	let mut v1357: R<4>;
	let mut v1337: R<4>;
	let mut v1339: R<4>;
	let mut v1340: R<4>;
	let mut v1341: f32;
	let mut v1342: R<4>;
	let mut v1343: R<4>;
	let mut v1344: R<4>;
	let mut v1345: R<4>;
	let mut v1346: R<4>;
	let mut v1347: bool;
	let mut v1570: R<4>;
	let mut v1571: R<4>;
	let mut v1572: R<4>;
	let mut v1574: R<4>;
	let mut v1575: bool;
	let mut v1577: R<4>;
	let mut v1581: R<4>;
	let mut v1586: R<4>;
	let mut v1591: R<4>;
	let mut v1596: R<4>;
	let mut v1601: R<4>;
	let mut v1606: R<4>;
	let mut v1611: R<4>;
	let mut v1616: R<4>;
	let mut v1620: R<4>;
	let mut v1625: R<8>;
	let mut v1629: R<4>;
	let mut v1630: R<4>;
	let mut v1675: i32;
	let mut v670: R<4>;
	let mut v671: R<4>;
	let mut v672: R<4>;
	let mut v677: R<4>;
	let mut v679: R<4>;
	let mut v681: R<8>;
	let mut v683: R<8>;
	let mut v685: R<8>;
	let mut v686: R<4>;
	let mut v688: R<4>;
	let mut v689: R<4>;
	let mut v690: R<4>;
	let mut v692: R<4>;
	let mut v693: R<4>;
	let mut v694: R<4>;
	let mut v698: R<4>;
	let mut v700: R<4>;
	let mut v701: R<4>;
	let mut v702: R<4>;
	let mut v704: R<4>;
	let mut v705: R<4>;
	let mut v707: R<4>;
	let mut v712: R<4>;
	let mut v713: bool;
	let mut v911: R<4>;
	let mut v932: R<4>;
	let mut v934: R<8>;
	let mut v936: R<8>;
	let mut v937: u64;
	let mut v939: R<8>;
	let mut v940: R<4>;
	let mut v942: R<4>;
	let mut v943: R<4>;
	let mut v944: R<4>;
	let mut v946: R<4>;
	let mut v947: R<4>;
	let mut v948: R<4>;
	let mut v952: R<4>;
	let mut v954: R<4>;
	let mut v955: R<4>;
	let mut v956: R<4>;
	let mut v958: R<4>;
	let mut v959: R<4>;
	let mut v961: R<4>;
	let mut v966: R<4>;
	let mut v967: bool;
	let mut v1007: R<4>;
	let mut v1008: R<4>;
	let mut v1009: R<4>;
	let mut v1010: R<4>;
	let mut v1358: R<4>;
	let mut v1359: R<4>;
	let mut v1360: bool;
	let mut v1442: R<4>;
	let mut v1444: R<4>;
	let mut v1445: R<4>;
	let mut v1449: R<8>;
	let mut v1452: R<4>;
	let mut v1453: R<4>;
	let mut v1454: R<4>;
	let mut v1458: R<4>;
	let mut v1459: R<4>;
	let mut v1460: R<4>;
	let mut v1463: R<4>;
	let mut v1464: R<4>;
	let mut v1633: R<4>;
	let mut v1634: R<4>;
	let mut v1635: R<4>;
	let mut v1637: R<4>;
	let mut v1638: bool;
	let mut v1641: R<4>;
	let mut v253: u64;
	let mut v255: u32;
	let mut v257: R<4>;
	let mut v258: R<4>;
	let mut v261: R<4>;
	let mut v718: R<8>;
	let mut v720: R<4>;
	let mut v721: R<4>;
	let mut v722: R<4>;
	let mut v723: R<4>;
	let mut v728: R<4>;
	let mut v734: R<4>;
	let mut v737: R<4>;
	let mut v973: R<8>;
	let mut v975: R<4>;
	let mut v976: R<4>;
	let mut v977: R<4>;
	let mut v978: R<4>;
	let mut v983: R<4>;
	let mut v989: R<4>;
	let mut v992: R<4>;
	let mut v1011: bool;
	let mut v1363: R<4>;
	let mut v1365: R<8>;
	let mut v1367: R<8>;
	let mut v1368: u64;
	let mut v1370: R<8>;
	let mut v1371: R<4>;
	let mut v1373: R<4>;
	let mut v1374: R<4>;
	let mut v1375: R<4>;
	let mut v1377: R<4>;
	let mut v1378: R<4>;
	let mut v1379: R<4>;
	let mut v1383: R<4>;
	let mut v1385: R<4>;
	let mut v1386: R<4>;
	let mut v1387: R<4>;
	let mut v1389: R<4>;
	let mut v1390: R<4>;
	let mut v1392: R<4>;
	let mut v1397: R<4>;
	let mut v1398: bool;
	let mut v1465: R<4>;
	let mut v1466: R<4>;
	let mut v1467: bool;
	let mut v1654: R<8>;
	let mut v1656: R<4>;
	let mut v1657: R<4>;
	let mut v1658: R<4>;
	let mut v1659: R<4>;
	let mut v1664: R<4>;
	let mut v1670: R<4>;
	let mut v1642: R<4>;
	let mut v1643: R<4>;
	let mut v1644: R<4>;
	let mut v1649: R<4>;
	let mut v738: R<4>;
	let mut v739: R<4>;
	let mut v740: R<4>;
	let mut v745: R<4>;
	let mut v747: R<4>;
	let mut v749: R<8>;
	let mut v751: R<8>;
	let mut v753: R<8>;
	let mut v754: R<4>;
	let mut v756: R<4>;
	let mut v757: R<4>;
	let mut v758: R<4>;
	let mut v760: R<4>;
	let mut v761: R<4>;
	let mut v762: R<4>;
	let mut v766: R<4>;
	let mut v768: R<4>;
	let mut v769: R<4>;
	let mut v770: R<4>;
	let mut v772: R<4>;
	let mut v773: R<4>;
	let mut v775: R<4>;
	let mut v780: R<4>;
	let mut v781: bool;
	let mut v993: R<4>;
	let mut v994: R<4>;
	let mut v995: R<4>;
	let mut v1000: R<4>;
	let mut v1001: R<4>;
	let mut v1002: bool;
	let mut v1016: R<4>;
	let mut v1019: R<4>;
	let mut v1020: R<4>;
	let mut v1021: bool;
	let mut v1013: R<4>;
	let mut v1014: R<4>;
	let mut v1404: R<8>;
	let mut v1406: R<4>;
	let mut v1407: R<4>;
	let mut v1408: R<4>;
	let mut v1409: R<4>;
	let mut v1414: R<4>;
	let mut v1420: R<4>;
	let mut v1423: R<4>;
	let mut v1470: R<4>;
	let mut v271: R<4>;
	let mut v274: R<4>;
	let mut v786: R<8>;
	let mut v788: R<4>;
	let mut v789: R<4>;
	let mut v790: R<4>;
	let mut v791: R<4>;
	let mut v796: R<4>;
	let mut v802: R<4>;
	let mut v805: R<4>;
	let mut v1004: R<4>;
	let mut v1025: R<4>;
	let mut v1027: R<8>;
	let mut v1029: R<8>;
	let mut v1030: u64;
	let mut v1032: R<8>;
	let mut v1033: R<4>;
	let mut v1035: R<4>;
	let mut v1036: R<4>;
	let mut v1037: R<4>;
	let mut v1039: R<4>;
	let mut v1040: R<4>;
	let mut v1041: R<4>;
	let mut v1045: R<4>;
	let mut v1047: R<4>;
	let mut v1048: R<4>;
	let mut v1049: R<4>;
	let mut v1051: R<4>;
	let mut v1052: R<4>;
	let mut v1054: R<4>;
	let mut v1059: R<4>;
	let mut v1060: bool;
	let mut v1100: R<4>;
	let mut v1101: R<4>;
	let mut v1102: R<4>;
	let mut v1103: R<4>;
	let mut v1424: R<4>;
	let mut v1425: R<4>;
	let mut v1426: R<4>;
	let mut v1431: R<4>;
	let mut v1432: R<4>;
	let mut v1433: bool;
	let mut v275: R<4>;
	let mut v276: R<4>;
	let mut v277: R<4>;
	let mut v278: bool;
	let mut v806: R<4>;
	let mut v807: R<4>;
	let mut v808: R<4>;
	let mut v813: R<4>;
	let mut v814: R<4>;
	let mut v815: bool;
	let mut v1066: R<8>;
	let mut v1068: R<4>;
	let mut v1069: R<4>;
	let mut v1070: R<4>;
	let mut v1071: R<4>;
	let mut v1076: R<4>;
	let mut v1082: R<4>;
	let mut v1085: R<4>;
	let mut v1104: bool;
	let mut v1436: i32;
	let mut v280: R<4>;
	let mut v282: R<4>;
	let mut v284: R<4>;
	let mut v287: R<4>;
	let mut v289: R<4>;
	let mut v291: R<4>;
	let mut v294: R<4>;
	let mut v297: R<4>;
	let mut v298: R<4>;
	let mut v299: R<4>;
	let mut v818: R<4>;
	let mut v1086: R<4>;
	let mut v1087: R<4>;
	let mut v1088: R<4>;
	let mut v1093: R<4>;
	let mut v1094: R<4>;
	let mut v1095: bool;
	let mut v1126: R<4>;
	let mut v1129: R<4>;
	let mut v1130: R<4>;
	let mut v1131: bool;
	let mut v1106: R<4>;
	let mut v1107: R<4>;
	let mut v300: bool;
	let mut v1097: R<4>;
	let mut v1135: R<4>;
	let mut v1137: R<8>;
	let mut v1139: R<8>;
	let mut v1140: u64;
	let mut v1142: R<8>;
	let mut v1143: R<4>;
	let mut v1145: R<4>;
	let mut v1146: R<4>;
	let mut v1147: R<4>;
	let mut v1149: R<4>;
	let mut v1150: R<4>;
	let mut v1151: R<4>;
	let mut v1155: R<4>;
	let mut v1157: R<4>;
	let mut v1158: R<4>;
	let mut v1159: R<4>;
	let mut v1161: R<4>;
	let mut v1162: R<4>;
	let mut v1164: R<4>;
	let mut v1169: R<4>;
	let mut v1170: bool;
	let mut v1108: R<4>;
	let mut v1110: R<4>;
	let mut v1112: R<4>;
	let mut v1115: R<4>;
	let mut v1116: R<4>;
	let mut v1117: f32;
	let mut v1118: R<4>;
	let mut v1119: R<4>;
	let mut v1120: R<4>;
	let mut v1121: R<4>;
	let mut v1122: R<4>;
	let mut v1123: R<4>;
	let mut v1124: bool;
	let mut v304: R<4>;
	let mut v307: R<4>;
	let mut v310: R<4>;
	let mut v313: R<4>;
	let mut v1176: R<8>;
	let mut v1178: R<4>;
	let mut v1179: R<4>;
	let mut v1180: R<4>;
	let mut v1181: R<4>;
	let mut v1186: R<4>;
	let mut v1192: R<4>;
	let mut v1195: R<4>;
	let mut v1211: R<4>;
	let mut v1213: R<4>;
	let mut v1215: R<4>;
	let mut v1217: R<4>;
	let mut v1220: R<4>;
	let mut v1224: R<8>;
	let mut v1227: R<4>;
	let mut v1231: R<8>;
	let mut v1234: R<4>;
	let mut v1238: R<8>;
	let mut v1241: R<4>;
	let mut v1245: R<8>;
	let mut v1248: R<4>;
	let mut v1249: R<4>;
	let mut v1250: R<4>;
	let mut v1254: R<4>;
	let mut v1255: R<4>;
	let mut v1256: R<4>;
	let mut v1259: R<4>;
	let mut v1260: R<4>;
	let mut v1261: R<4>;
	let mut v1265: R<4>;
	let mut v1266: R<4>;
	let mut v1267: R<4>;
	let mut v1270: R<4>;
	let mut v1271: R<4>;
	let mut v1272: R<4>;
	let mut v1276: R<4>;
	let mut v1277: R<4>;
	let mut v1278: R<4>;
	let mut v1281: R<4>;
	let mut v1282: R<4>;
	let mut v1283: R<4>;
	let mut v1287: R<4>;
	let mut v1288: R<4>;
	let mut v1289: R<4>;
	let mut v1292: R<4>;
	let mut v1293: R<4>;
	let mut v1196: R<4>;
	let mut v1197: R<4>;
	let mut v1198: R<4>;
	let mut v1203: R<4>;
	let mut v1204: R<4>;
	let mut v1205: bool;
	let mut v1294: R<4>;
	let mut v1295: R<4>;
	let mut v1296: bool;
	let mut v323: u64;
	let mut v325: u32;
	let mut v327: R<4>;
	let mut v328: R<4>;
	let mut v331: R<4>;
	let mut v1207: R<4>;
	let mut v1298: R<4>;
	let mut v337: u64;
	let mut v339: u32;
	let mut v341: R<4>;
	let mut v342: R<4>;
	let mut v345: R<4>;
	let mut v351: u64;
	let mut v353: u32;
	let mut v355: R<4>;
	let mut v356: R<4>;
	let mut v359: R<4>;
	let mut v365: u64;
	let mut v367: u32;
	let mut v369: R<4>;
	let mut v370: R<4>;
	let mut v373: R<4>;
	let mut v379: u64;
	let mut v381: u32;
	let mut v383: R<4>;
	let mut v384: R<4>;
	let mut v387: R<4>;
	let mut v393: u64;
	let mut v395: u32;
	let mut v397: R<4>;
	let mut v398: R<4>;
	let mut v401: R<4>;
	let mut v407: u64;
	let mut v409: u32;
	let mut v411: R<4>;
	let mut v412: R<4>;
	let mut v415: R<4>;
	let mut v421: u64;
	let mut v423: u32;
	let mut v425: R<4>;
	let mut v426: R<4>;
	let mut v429: R<4>;
	let mut v432: R<4>;
	let mut v435: R<4>;
	let mut v438: R<4>;
	let mut v441: R<4>;
	'b5: {
		v17 = R([vdupq_n_u32(u32::MAX); 4]);
		v18 = (*cx.argv.add(0) as u64);
		v19 = (*cx.argv.add(1) as *const u64).read_unaligned();
		v20 = (*cx.argv.add(2) as *const u64).read_unaligned();
		v21 = (*cx.argv.add(3) as *const u64).read_unaligned();
		v22 = (*cx.argv.add(4) as *const u64).read_unaligned();
		v23 = (*cx.argv.add(5) as *const u64).read_unaligned();
		v24 = (*cx.argv.add(6) as *const u64).read_unaligned();
		v25 = (*cx.argv.add(7) as *const u64).read_unaligned();
		v26 = (*cx.argv.add(8) as *const u64).read_unaligned();
		v27 = (*cx.argv.add(9) as *const u64).read_unaligned();
		v28 = (*cx.argv.add(10) as *const u64).read_unaligned();
		v29 = (*cx.argv.add(11) as *const u32).read_unaligned();
		v35 = R([vdupq_n_u32(0); 4]);
		v59 = false;
		v61 = (((v18 as u64)) as *const u32).read_unaligned();
		v63 = (((v18.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
		v65 = (((v18.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
		v67 = (((v18.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
		v69 = (((v18.wrapping_add(20u64) as u64)) as *const u32).read_unaligned();
		if ((v28 != 0)) {
			v72 = (if (0u32 as usize) < 3 { cx.l.group[(0u32 as usize)] } else { 0 }) as u32;
			v76 = (((v28.wrapping_add((((v29 as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			if ((v72 >= v76)) {
				return;
			} else {
				v81 = (if (1u32 as usize) < 3 { cx.l.group[(1u32 as usize)] } else { 0 }) as u32;
				v86 = (((v28.wrapping_add((((v29.wrapping_add(1u32) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
				if ((v81 >= v86)) {
					return;
				} else {
					v90 = (if (2u32 as usize) < 3 { cx.l.group[(2u32 as usize)] } else { 0 }) as u32;
					v95 = (((v28.wrapping_add((((v29.wrapping_add(2u32) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
					if ((v90 >= v95)) {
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
	v100 = (if (0u32 as usize) < 3 { cx.l.group[(0u32 as usize)] } else { 0 }) as u32;
	v101 = iota(cx.lid0);
	v102 = (if (0u32 as usize) < 3 { cx.l.block[(0u32 as usize)] } else { 1 }) as u32;
	v103 = and_r(v101, splat(0xffff));
	v106 = v100.wrapping_mul(((((v102 as u16)) as u32)));
	v108 = add_r(splat(v106 as u32), v103);
	v110 = cge_r(v108, splat(v61 as u32));
	v111 = bic_r(v17, v110);
	v112 = any(&v111);
	if v112 {
		'b16: {
			v114 = v61.checked_div(v63).unwrap_or(0);
			v115 = { let w0 = words4(v108); let w1 = words4(splat(v114 as u32)); let mut _o = [0u32; 16]; let mut _m = bits(&v111); while _m != 0 { let j = _m.trailing_zeros() as usize; _m &= _m - 1; _o[j] = ((((w0[j] as u32)).checked_div(((w1[j] as u32))).unwrap_or(0)) as u32); } regs4(_o) };
			v117 = sub_r(v108, mul_r(v115, splat(v114 as u32)));
			v119 = add_r(mul_r(v117, splat(v63 as u32)), v115);
			v120 = (v65 <= 8u32);
			v121 = (v65 <= 16u32);
			if v121 {
				'b17: {
					if ((0u32 < v65)) {
						v155 = v19.wrapping_add((((0u32.wrapping_mul(v69) as u64)).wrapping_mul(4u64)));
						v157 = (((v20.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
						v159 = i9dba7304ac74db9f(cx, fp.wrapping_add(27136), v111[0], v111[1], v111[2], v111[3], v155, ((v157 as u16)), v117[0], v117[1], v117[2], v117[3]);
						v160 = v159;
						v163 = v160;
						break 'b17;
					} else {
						v163 = splat(0u32 as u32);
						break 'b17;
					}
				}
				'b24: {
					if ((1u32 < v65)) {
						v169 = v19.wrapping_add((((1u32.wrapping_mul(v69) as u64)).wrapping_mul(4u64)));
						v171 = (((v20.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
						v173 = i9dba7304ac74db9f(cx, fp.wrapping_add(27136), v111[0], v111[1], v111[2], v111[3], v169, ((v171 as u16)), v117[0], v117[1], v117[2], v117[3]);
						v174 = v173;
						v177 = v174;
						break 'b24;
					} else {
						v177 = splat(0u32 as u32);
						break 'b24;
					}
				}
				'b36: {
					if ((2u32 < v65)) {
						v183 = v19.wrapping_add((((2u32.wrapping_mul(v69) as u64)).wrapping_mul(4u64)));
						v185 = (((v20.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
						v187 = i9dba7304ac74db9f(cx, fp.wrapping_add(27136), v111[0], v111[1], v111[2], v111[3], v183, ((v185 as u16)), v117[0], v117[1], v117[2], v117[3]);
						v188 = v187;
						v191 = v188;
						break 'b36;
					} else {
						v191 = splat(0u32 as u32);
						break 'b36;
					}
				}
				'b52: {
					if ((3u32 < v65)) {
						v197 = v19.wrapping_add((((3u32.wrapping_mul(v69) as u64)).wrapping_mul(4u64)));
						v199 = (((v20.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
						v201 = i9dba7304ac74db9f(cx, fp.wrapping_add(27136), v111[0], v111[1], v111[2], v111[3], v197, ((v199 as u16)), v117[0], v117[1], v117[2], v117[3]);
						v202 = v201;
						v205 = v202;
						break 'b52;
					} else {
						v205 = splat(0u32 as u32);
						break 'b52;
					}
				}
				'b68: {
					if ((4u32 < v65)) {
						v211 = v19.wrapping_add((((4u32.wrapping_mul(v69) as u64)).wrapping_mul(4u64)));
						v213 = (((v20.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
						v215 = i9dba7304ac74db9f(cx, fp.wrapping_add(27136), v111[0], v111[1], v111[2], v111[3], v211, ((v213 as u16)), v117[0], v117[1], v117[2], v117[3]);
						v216 = v215;
						v219 = v216;
						break 'b68;
					} else {
						v219 = splat(0u32 as u32);
						break 'b68;
					}
				}
				'b91: {
					if ((5u32 < v65)) {
						v225 = v19.wrapping_add((((5u32.wrapping_mul(v69) as u64)).wrapping_mul(4u64)));
						v227 = (((v20.wrapping_add(20u64) as u64)) as *const u32).read_unaligned();
						v229 = i9dba7304ac74db9f(cx, fp.wrapping_add(27136), v111[0], v111[1], v111[2], v111[3], v225, ((v227 as u16)), v117[0], v117[1], v117[2], v117[3]);
						v230 = v229;
						v233 = v230;
						break 'b91;
					} else {
						v233 = splat(0u32 as u32);
						break 'b91;
					}
				}
				'b118: {
					if ((6u32 < v65)) {
						v239 = v19.wrapping_add((((6u32.wrapping_mul(v69) as u64)).wrapping_mul(4u64)));
						v241 = (((v20.wrapping_add(24u64) as u64)) as *const u32).read_unaligned();
						v243 = i9dba7304ac74db9f(cx, fp.wrapping_add(27136), v111[0], v111[1], v111[2], v111[3], v239, ((v241 as u16)), v117[0], v117[1], v117[2], v117[3]);
						v244 = v243;
						v247 = v244;
						break 'b118;
					} else {
						v247 = splat(0u32 as u32);
						break 'b118;
					}
				}
				'b147: {
					if ((7u32 < v65)) {
						v253 = v19.wrapping_add((((7u32.wrapping_mul(v69) as u64)).wrapping_mul(4u64)));
						v255 = (((v20.wrapping_add(28u64) as u64)) as *const u32).read_unaligned();
						v257 = i9dba7304ac74db9f(cx, fp.wrapping_add(27136), v111[0], v111[1], v111[2], v111[3], v253, ((v255 as u16)), v117[0], v117[1], v117[2], v117[3]);
						v258 = v257;
						v261 = v258;
						break 'b147;
					} else {
						v261 = splat(0u32 as u32);
						break 'b147;
					}
				}
				'b166: {
					if v120 {
						v271 = bsl_r(v111, clt_r(orr_r(orr_r(orr_r(orr_r(orr_r(orr_r(orr_r(v163, v177), v191), v205), v219), v233), v247), v261), splat(256u32 as u32)), splat(if v120 { u32::MAX } else { 0 }));
						v274 = v271;
						break 'b166;
					} else {
						v274 = splat(if v120 { u32::MAX } else { 0 });
						break 'b166;
					}
				}
				'b180: {
					v275 = v274;
					v276 = and_r(v111, v275);
					v277 = bic_r(v111, v275);
					v278 = any(&v276);
					if v278 {
						v280 = bsl_r(v276, splat(if true { u32::MAX } else { 0 }), splat(if false { u32::MAX } else { 0 }));
						v282 = orr_r(v163, ({ let mut _o = [Z; 4]; let mut r = 0usize; while r < 4 { _o[r] = vshlq_u32(v177.0[r], vdupq_n_s32((((8u32 as u32) % 32) as i32))); r += 1; } R(_o) }));
						v284 = orr_r(v282, ({ let mut _o = [Z; 4]; let mut r = 0usize; while r < 4 { _o[r] = vshlq_u32(v191.0[r], vdupq_n_s32((((16u32 as u32) % 32) as i32))); r += 1; } R(_o) }));
						v287 = bsl_r(v276, orr_r(v284, ({ let mut _o = [Z; 4]; let mut r = 0usize; while r < 4 { _o[r] = vshlq_u32(v205.0[r], vdupq_n_s32((((24u32 as u32) % 32) as i32))); r += 1; } R(_o) })), splat(0u32 as u32));
						v289 = orr_r(v219, ({ let mut _o = [Z; 4]; let mut r = 0usize; while r < 4 { _o[r] = vshlq_u32(v233.0[r], vdupq_n_s32((((8u32 as u32) % 32) as i32))); r += 1; } R(_o) }));
						v291 = orr_r(v289, ({ let mut _o = [Z; 4]; let mut r = 0usize; while r < 4 { _o[r] = vshlq_u32(v247.0[r], vdupq_n_s32((((16u32 as u32) % 32) as i32))); r += 1; } R(_o) }));
						v294 = bsl_r(v276, orr_r(v291, ({ let mut _o = [Z; 4]; let mut r = 0usize; while r < 4 { _o[r] = vshlq_u32(v261.0[r], vdupq_n_s32((((24u32 as u32) % 32) as i32))); r += 1; } R(_o) })), splat(0u32 as u32));
						(v297, v298, v299) = (v280, v287, v294);
						break 'b180;
					} else {
						(v297, v298, v299) = (splat(if false { u32::MAX } else { 0 }), splat(0u32 as u32), splat(0u32 as u32));
						break 'b180;
					}
				}
				v300 = any(&v277);
				if v300 {
					v304 = bsl_r(v277, orr_r(v163, ({ let mut _o = [Z; 4]; let mut r = 0usize; while r < 4 { _o[r] = vshlq_u32(v177.0[r], vdupq_n_s32((((16u32 as u32) % 32) as i32))); r += 1; } R(_o) })), splat(0u32 as u32));
					v307 = bsl_r(v277, orr_r(v191, ({ let mut _o = [Z; 4]; let mut r = 0usize; while r < 4 { _o[r] = vshlq_u32(v205.0[r], vdupq_n_s32((((16u32 as u32) % 32) as i32))); r += 1; } R(_o) })), splat(0u32 as u32));
					v310 = bsl_r(v277, orr_r(v219, ({ let mut _o = [Z; 4]; let mut r = 0usize; while r < 4 { _o[r] = vshlq_u32(v233.0[r], vdupq_n_s32((((16u32 as u32) % 32) as i32))); r += 1; } R(_o) })), splat(0u32 as u32));
					v313 = bsl_r(v277, orr_r(v247, ({ let mut _o = [Z; 4]; let mut r = 0usize; while r < 4 { _o[r] = vshlq_u32(v261.0[r], vdupq_n_s32((((16u32 as u32) % 32) as i32))); r += 1; } R(_o) })), splat(0u32 as u32));
					if ((!v120)) {
						'b202: {
							if ((8u32 < v65)) {
								v323 = v19.wrapping_add((((8u32.wrapping_mul(v69) as u64)).wrapping_mul(4u64)));
								v325 = (((v20.wrapping_add(32u64) as u64)) as *const u32).read_unaligned();
								v327 = i9dba7304ac74db9f(cx, fp.wrapping_add(27136), v277[0], v277[1], v277[2], v277[3], v323, ((v325 as u16)), v117[0], v117[1], v117[2], v117[3]);
								v328 = v327;
								v331 = v328;
								break 'b202;
							} else {
								v331 = splat(0u32 as u32);
								break 'b202;
							}
						}
						'b205: {
							if ((9u32 < v65)) {
								v337 = v19.wrapping_add((((9u32.wrapping_mul(v69) as u64)).wrapping_mul(4u64)));
								v339 = (((v20.wrapping_add(36u64) as u64)) as *const u32).read_unaligned();
								v341 = i9dba7304ac74db9f(cx, fp.wrapping_add(27136), v277[0], v277[1], v277[2], v277[3], v337, ((v339 as u16)), v117[0], v117[1], v117[2], v117[3]);
								v342 = v341;
								v345 = v342;
								break 'b205;
							} else {
								v345 = splat(0u32 as u32);
								break 'b205;
							}
						}
						'b208: {
							if ((10u32 < v65)) {
								v351 = v19.wrapping_add((((10u32.wrapping_mul(v69) as u64)).wrapping_mul(4u64)));
								v353 = (((v20.wrapping_add(40u64) as u64)) as *const u32).read_unaligned();
								v355 = i9dba7304ac74db9f(cx, fp.wrapping_add(27136), v277[0], v277[1], v277[2], v277[3], v351, ((v353 as u16)), v117[0], v117[1], v117[2], v117[3]);
								v356 = v355;
								v359 = v356;
								break 'b208;
							} else {
								v359 = splat(0u32 as u32);
								break 'b208;
							}
						}
						'b211: {
							if ((11u32 < v65)) {
								v365 = v19.wrapping_add((((11u32.wrapping_mul(v69) as u64)).wrapping_mul(4u64)));
								v367 = (((v20.wrapping_add(44u64) as u64)) as *const u32).read_unaligned();
								v369 = i9dba7304ac74db9f(cx, fp.wrapping_add(27136), v277[0], v277[1], v277[2], v277[3], v365, ((v367 as u16)), v117[0], v117[1], v117[2], v117[3]);
								v370 = v369;
								v373 = v370;
								break 'b211;
							} else {
								v373 = splat(0u32 as u32);
								break 'b211;
							}
						}
						'b214: {
							if ((12u32 < v65)) {
								v379 = v19.wrapping_add((((12u32.wrapping_mul(v69) as u64)).wrapping_mul(4u64)));
								v381 = (((v20.wrapping_add(48u64) as u64)) as *const u32).read_unaligned();
								v383 = i9dba7304ac74db9f(cx, fp.wrapping_add(27136), v277[0], v277[1], v277[2], v277[3], v379, ((v381 as u16)), v117[0], v117[1], v117[2], v117[3]);
								v384 = v383;
								v387 = v384;
								break 'b214;
							} else {
								v387 = splat(0u32 as u32);
								break 'b214;
							}
						}
						'b217: {
							if ((13u32 < v65)) {
								v393 = v19.wrapping_add((((13u32.wrapping_mul(v69) as u64)).wrapping_mul(4u64)));
								v395 = (((v20.wrapping_add(52u64) as u64)) as *const u32).read_unaligned();
								v397 = i9dba7304ac74db9f(cx, fp.wrapping_add(27136), v277[0], v277[1], v277[2], v277[3], v393, ((v395 as u16)), v117[0], v117[1], v117[2], v117[3]);
								v398 = v397;
								v401 = v398;
								break 'b217;
							} else {
								v401 = splat(0u32 as u32);
								break 'b217;
							}
						}
						'b220: {
							if ((14u32 < v65)) {
								v407 = v19.wrapping_add((((14u32.wrapping_mul(v69) as u64)).wrapping_mul(4u64)));
								v409 = (((v20.wrapping_add(56u64) as u64)) as *const u32).read_unaligned();
								v411 = i9dba7304ac74db9f(cx, fp.wrapping_add(27136), v277[0], v277[1], v277[2], v277[3], v407, ((v409 as u16)), v117[0], v117[1], v117[2], v117[3]);
								v412 = v411;
								v415 = v412;
								break 'b220;
							} else {
								v415 = splat(0u32 as u32);
								break 'b220;
							}
						}
						'b223: {
							if ((15u32 < v65)) {
								v421 = v19.wrapping_add((((15u32.wrapping_mul(v69) as u64)).wrapping_mul(4u64)));
								v423 = (((v20.wrapping_add(60u64) as u64)) as *const u32).read_unaligned();
								v425 = i9dba7304ac74db9f(cx, fp.wrapping_add(27136), v277[0], v277[1], v277[2], v277[3], v421, ((v423 as u16)), v117[0], v117[1], v117[2], v117[3]);
								v426 = v425;
								v429 = v426;
								break 'b223;
							} else {
								v429 = splat(0u32 as u32);
								break 'b223;
							}
						}
						v432 = bsl_r(v277, orr_r(v331, ({ let mut _o = [Z; 4]; let mut r = 0usize; while r < 4 { _o[r] = vshlq_u32(v345.0[r], vdupq_n_s32((((16u32 as u32) % 32) as i32))); r += 1; } R(_o) })), splat(0u32 as u32));
						v435 = bsl_r(v277, orr_r(v359, ({ let mut _o = [Z; 4]; let mut r = 0usize; while r < 4 { _o[r] = vshlq_u32(v373.0[r], vdupq_n_s32((((16u32 as u32) % 32) as i32))); r += 1; } R(_o) })), splat(0u32 as u32));
						v438 = bsl_r(v277, orr_r(v387, ({ let mut _o = [Z; 4]; let mut r = 0usize; while r < 4 { _o[r] = vshlq_u32(v401.0[r], vdupq_n_s32((((16u32 as u32) % 32) as i32))); r += 1; } R(_o) })), splat(0u32 as u32));
						v441 = bsl_r(v277, orr_r(v415, ({ let mut _o = [Z; 4]; let mut r = 0usize; while r < 4 { _o[r] = vshlq_u32(v429.0[r], vdupq_n_s32((((16u32 as u32) % 32) as i32))); r += 1; } R(_o) })), splat(0u32 as u32));
						(v127, v128, v129, v130, v131, v132, v133, v134, v135, v136, v137) = (v297, v298, v299, v304, v307, v310, v313, v432, v435, v438, v441);
						break 'b16;
					} else {
						(v127, v128, v129, v130, v131, v132, v133, v134, v135, v136, v137) = (v297, v298, v299, v304, v307, v310, v313, splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32));
						break 'b16;
					}
				} else {
					(v127, v128, v129, v130, v131, v132, v133, v134, v135, v136, v137) = (v297, v298, v299, splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32));
					break 'b16;
				}
			} else {
				(v127, v128, v129, v130, v131, v132, v133, v134, v135, v136, v137) = (splat(if false { u32::MAX } else { 0 }), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32));
				break 'b16;
			}
		}
		'b23: {
			v141 = ld_u32((0u64.wrapping_add((v23 as u64))) as *const u8, ix_on(v111, v115), 4);
			v142 = add_r(v115, splat(1u32 as u32));
			v146 = ld_u32((0u64.wrapping_add((v23 as u64))) as *const u8, ix_on(v111, v142), 4);
			v147 = v127;
			v148 = and_r(v111, v147);
			v149 = bic_r(v111, v147);
			v150 = any(&v148);
			if v150 {
				(v449, v450, v451, v452, v453, v454, v455, v456, v457, v458, v459, v460, v461, v462) = (v148, v141, v35, splat(if v59 { u32::MAX } else { 0 }), splat(if v59 { u32::MAX } else { 0 }), splat(if v59 { u32::MAX } else { 0 }), splat(if v59 { u32::MAX } else { 0 }), splat(if v59 { u32::MAX } else { 0 }), splat(if v59 { u32::MAX } else { 0 }), splat(if v59 { u32::MAX } else { 0 }), splat(if v59 { u32::MAX } else { 0 }), splat(f32::from_bits(0u32).to_bits()), splat(f32::from_bits(0u32).to_bits()), splat(if false { u32::MAX } else { 0 }));
				'l22: loop {
					'b33: {
						v463 = any(&v449);
						if v463 {
							v471 = add_r(v450, splat(4u32 as u32));
							v473 = cle_r(v471, v146);
							v474 = and_r(v449, v473);
							v475 = any(&v474);
							if v475 {
								v479 = mul64(cat_w(v450, R([vdupq_n_u32(0); 4])), splat64(4u64 as u64));
								v481 = ld_u32((0u64.wrapping_add((v24 as u64))) as *const u8, ix_on(v474, v450), 4);
								v482 = add_r(v450, splat(1u32 as u32));
								v484 = mul64(cat_w(v482, R([vdupq_n_u32(0); 4])), splat64(4u64 as u64));
								v486 = ld_u32((0u64.wrapping_add((v24 as u64))) as *const u8, ix_on(v474, v482), 4);
								v487 = add_r(v450, splat(2u32 as u32));
								v489 = mul64(cat_w(v487, R([vdupq_n_u32(0); 4])), splat64(4u64 as u64));
								v491 = ld_u32((0u64.wrapping_add((v24 as u64))) as *const u8, ix_on(v474, v487), 4);
								v492 = add_r(v450, splat(3u32 as u32));
								v494 = mul64(cat_w(v492, R([vdupq_n_u32(0); 4])), splat64(4u64 as u64));
								v496 = ld_u32((0u64.wrapping_add((v24 as u64))) as *const u8, ix_on(v474, v492), 4);
								(v499, v500, v501, v502, v503, v504, v505, v506, v507, v508) = (v474, splat(0u32 as u32), v481, v486, v491, v496, v452, v453, v454, v455);
								'l37: loop {
									'b55: {
										v509 = any(&v499);
										if v509 {
											'b61: {
												v522 = (words4(clt_r(v500, splat(v67 as u32)))[first(&v499) & 15] != 0);
												if v522 {
													v526 = bsl_r(v499, ({ let mut _o = [Z; 4]; let mut r = 0usize; while r < 4 { _o[r] = vcgeq_s32(vreinterpretq_s32_u32(v501.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r])); r += 1; } R(_o) }), splat(if v522 { u32::MAX } else { 0 }));
													v529 = v526;
													break 'b61;
												} else {
													v529 = splat(if v522 { u32::MAX } else { 0 });
													break 'b61;
												}
											}
											v531 = and_r(v529, ({ let mut _o = [Z; 4]; let mut r = 0usize; while r < 4 { _o[r] = vcgeq_s32(vreinterpretq_s32_u32(v502.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r])); r += 1; } R(_o) }));
											v533 = and_r(v531, ({ let mut _o = [Z; 4]; let mut r = 0usize; while r < 4 { _o[r] = vcgeq_s32(vreinterpretq_s32_u32(v503.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r])); r += 1; } R(_o) }));
											v536 = and_r(v533, ({ let mut _o = [Z; 4]; let mut r = 0usize; while r < 4 { _o[r] = vcgeq_s32(vreinterpretq_s32_u32(v504.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r])); r += 1; } R(_o) }));
											v537 = and_r(v499, v536);
											v538 = any(&v537);
											if v538 {
												'b92: {
													v541 = mul_r(v501, splat(2u32 as u32));
													v543 = mul64(cat_w(v541, R([vdupq_n_u32(0); 4])), splat64(8u64 as u64));
													v545 = ld_u64((0u64.wrapping_add((v21 as u64))) as *const u8, ix_on(v537, v541), 8);
													v546 = v21.wrapping_add(8u64);
													v548 = ld_u64((0u64.wrapping_add((v546 as u64))) as *const u8, ix_on(v537, v541), 8);
													v549 = lo::<4, 8>(v545);
													v551 = lo::<4, 8>(shr64(v545, (32u64 as u32) % 64));
													v552 = and_r(v549, splat(65535u32 as u32));
													v553 = { let mut _o = [Z; 4]; let mut r = 0usize; while r < 4 { _o[r] = vshlq_u32(v549.0[r], vdupq_n_s32(-(((24u32 as u32) % 32) as i32))); r += 1; } R(_o) };
													v555 = clt_r(v552, splat(4u32 as u32));
													v556 = bic_r(v537, v555);
													v557 = bsl_r(v556, v129, v128);
													v561 = and_r(({ let mut _o = [Z; 4]; let mut r = 0usize; while r < 4 { _o[r] = vshlq_u32(v557.0[r], vnegq_s32(vreinterpretq_s32_u32(vandq_u32(({ let mut _o = [Z; 4]; let mut r = 0usize; while r < 4 { _o[r] = vshlq_u32(and_r(v552, splat(3u32 as u32)).0[r], vdupq_n_s32((((3u32 as u32) % 32) as i32))); r += 1; } R(_o) }).0[r], vdupq_n_u32(31))))); r += 1; } R(_o) }), splat(255u32 as u32));
													v563 = clt_r(v553, splat(2u32 as u32));
													v564 = and_r(v537, v563);
													v565 = bic_r(v537, v563);
													v567 = ceq_r(v553, splat(1u32 as u32));
													v568 = bic_r(v564, v567);
													v570 = and_r(clt_r(v561, v551), splat(1));
													v575 = bsl_r(v564, cne_r(bsl_r(v568, and_r(ceq_r(v561, v551), splat(1)), v570), R([vdupq_n_u32(0); 4])), v505);
													v576 = any(&v565);
													if v576 {
														v582 = add64(splat64(v22 as u64), mul64(cat_w(mul_r(v551, splat(16u32 as u32)), R([vdupq_n_u32(0); 4])), splat64(4u64 as u64)));
														v584 = and_r(v561, splat(0xffff));
														v585 = clt_r(v584, splat(512u32 as u32));
														v586 = v585;
														v587 = and_r(v565, v586);
														v592 = lda_u32(add64(v582, mul64(cat_w(({ let mut _o = [Z; 4]; let mut r = 0usize; while r < 4 { _o[r] = vshlq_u32(v584.0[r], vdupq_n_s32(-(((5u32 as u32) % 32) as i32))); r += 1; } R(_o) }), R([vdupq_n_u32(0); 4])), splat64(4u64 as u64))), v587);
														v598 = bsl_r(v565, and_r(v585, cne_r(and_r(({ let mut _o = [Z; 4]; let mut r = 0usize; while r < 4 { _o[r] = vshlq_u32(v592.0[r], vnegq_s32(vreinterpretq_s32_u32(vandq_u32(and_r(v584, splat(31u32 as u32)).0[r], vdupq_n_u32(31))))); r += 1; } R(_o) }), splat(1u32 as u32)), splat(0u32 as u32))), v575);
														v601 = v598;
														break 'b92;
													} else {
														v601 = v575;
														break 'b92;
													}
												}
												'b119: {
													v602 = v601;
													v603 = bic_r(v537, v602);
													v604 = lo::<4, 8>(v548);
													v609 = bsl_r(v537, bsl_r(v603, (lo::<4, 8>(shr64(v548, (32u64 as u32) % 64))), v604), v501);
													v611 = mul_r(v502, splat(2u32 as u32));
													v613 = mul64(cat_w(v611, R([vdupq_n_u32(0); 4])), splat64(8u64 as u64));
													v615 = ld_u64((0u64.wrapping_add((v21 as u64))) as *const u8, ix_on(v537, v611), 8);
													v617 = ld_u64((0u64.wrapping_add((v546 as u64))) as *const u8, ix_on(v537, v611), 8);
													v618 = lo::<4, 8>(v615);
													v620 = lo::<4, 8>(shr64(v615, (32u64 as u32) % 64));
													v621 = and_r(v618, splat(65535u32 as u32));
													v622 = { let mut _o = [Z; 4]; let mut r = 0usize; while r < 4 { _o[r] = vshlq_u32(v618.0[r], vdupq_n_s32(-(((24u32 as u32) % 32) as i32))); r += 1; } R(_o) };
													v624 = clt_r(v621, splat(4u32 as u32));
													v625 = bic_r(v537, v624);
													v626 = bsl_r(v625, v129, v128);
													v630 = and_r(({ let mut _o = [Z; 4]; let mut r = 0usize; while r < 4 { _o[r] = vshlq_u32(v626.0[r], vnegq_s32(vreinterpretq_s32_u32(vandq_u32(({ let mut _o = [Z; 4]; let mut r = 0usize; while r < 4 { _o[r] = vshlq_u32(and_r(v621, splat(3u32 as u32)).0[r], vdupq_n_s32((((3u32 as u32) % 32) as i32))); r += 1; } R(_o) }).0[r], vdupq_n_u32(31))))); r += 1; } R(_o) }), splat(255u32 as u32));
													v632 = clt_r(v622, splat(2u32 as u32));
													v633 = and_r(v537, v632);
													v634 = bic_r(v537, v632);
													v636 = ceq_r(v622, splat(1u32 as u32));
													v637 = bic_r(v633, v636);
													v639 = and_r(clt_r(v630, v620), splat(1));
													v644 = bsl_r(v633, cne_r(bsl_r(v637, and_r(ceq_r(v630, v620), splat(1)), v639), R([vdupq_n_u32(0); 4])), v506);
													v645 = any(&v634);
													if v645 {
														v650 = add64(splat64(v22 as u64), mul64(cat_w(mul_r(v620, splat(16u32 as u32)), R([vdupq_n_u32(0); 4])), splat64(4u64 as u64)));
														v652 = and_r(v630, splat(0xffff));
														v653 = clt_r(v652, splat(512u32 as u32));
														v654 = v653;
														v655 = and_r(v634, v654);
														v660 = lda_u32(add64(v650, mul64(cat_w(({ let mut _o = [Z; 4]; let mut r = 0usize; while r < 4 { _o[r] = vshlq_u32(v652.0[r], vdupq_n_s32(-(((5u32 as u32) % 32) as i32))); r += 1; } R(_o) }), R([vdupq_n_u32(0); 4])), splat64(4u64 as u64))), v655);
														v666 = bsl_r(v634, and_r(v653, cne_r(and_r(({ let mut _o = [Z; 4]; let mut r = 0usize; while r < 4 { _o[r] = vshlq_u32(v660.0[r], vnegq_s32(vreinterpretq_s32_u32(vandq_u32(and_r(v652, splat(31u32 as u32)).0[r], vdupq_n_u32(31))))); r += 1; } R(_o) }), splat(1u32 as u32)), splat(0u32 as u32))), v644);
														v669 = v666;
														break 'b119;
													} else {
														v669 = v644;
														break 'b119;
													}
												}
												'b148: {
													v670 = v669;
													v671 = bic_r(v537, v670);
													v672 = lo::<4, 8>(v617);
													v677 = bsl_r(v537, bsl_r(v671, (lo::<4, 8>(shr64(v617, (32u64 as u32) % 64))), v672), v502);
													v679 = mul_r(v503, splat(2u32 as u32));
													v681 = mul64(cat_w(v679, R([vdupq_n_u32(0); 4])), splat64(8u64 as u64));
													v683 = ld_u64((0u64.wrapping_add((v21 as u64))) as *const u8, ix_on(v537, v679), 8);
													v685 = ld_u64((0u64.wrapping_add((v546 as u64))) as *const u8, ix_on(v537, v679), 8);
													v686 = lo::<4, 8>(v683);
													v688 = lo::<4, 8>(shr64(v683, (32u64 as u32) % 64));
													v689 = and_r(v686, splat(65535u32 as u32));
													v690 = { let mut _o = [Z; 4]; let mut r = 0usize; while r < 4 { _o[r] = vshlq_u32(v686.0[r], vdupq_n_s32(-(((24u32 as u32) % 32) as i32))); r += 1; } R(_o) };
													v692 = clt_r(v689, splat(4u32 as u32));
													v693 = bic_r(v537, v692);
													v694 = bsl_r(v693, v129, v128);
													v698 = and_r(({ let mut _o = [Z; 4]; let mut r = 0usize; while r < 4 { _o[r] = vshlq_u32(v694.0[r], vnegq_s32(vreinterpretq_s32_u32(vandq_u32(({ let mut _o = [Z; 4]; let mut r = 0usize; while r < 4 { _o[r] = vshlq_u32(and_r(v689, splat(3u32 as u32)).0[r], vdupq_n_s32((((3u32 as u32) % 32) as i32))); r += 1; } R(_o) }).0[r], vdupq_n_u32(31))))); r += 1; } R(_o) }), splat(255u32 as u32));
													v700 = clt_r(v690, splat(2u32 as u32));
													v701 = and_r(v537, v700);
													v702 = bic_r(v537, v700);
													v704 = ceq_r(v690, splat(1u32 as u32));
													v705 = bic_r(v701, v704);
													v707 = and_r(clt_r(v698, v688), splat(1));
													v712 = bsl_r(v701, cne_r(bsl_r(v705, and_r(ceq_r(v698, v688), splat(1)), v707), R([vdupq_n_u32(0); 4])), v507);
													v713 = any(&v702);
													if v713 {
														v718 = add64(splat64(v22 as u64), mul64(cat_w(mul_r(v688, splat(16u32 as u32)), R([vdupq_n_u32(0); 4])), splat64(4u64 as u64)));
														v720 = and_r(v698, splat(0xffff));
														v721 = clt_r(v720, splat(512u32 as u32));
														v722 = v721;
														v723 = and_r(v702, v722);
														v728 = lda_u32(add64(v718, mul64(cat_w(({ let mut _o = [Z; 4]; let mut r = 0usize; while r < 4 { _o[r] = vshlq_u32(v720.0[r], vdupq_n_s32(-(((5u32 as u32) % 32) as i32))); r += 1; } R(_o) }), R([vdupq_n_u32(0); 4])), splat64(4u64 as u64))), v723);
														v734 = bsl_r(v702, and_r(v721, cne_r(and_r(({ let mut _o = [Z; 4]; let mut r = 0usize; while r < 4 { _o[r] = vshlq_u32(v728.0[r], vnegq_s32(vreinterpretq_s32_u32(vandq_u32(and_r(v720, splat(31u32 as u32)).0[r], vdupq_n_u32(31))))); r += 1; } R(_o) }), splat(1u32 as u32)), splat(0u32 as u32))), v712);
														v737 = v734;
														break 'b148;
													} else {
														v737 = v712;
														break 'b148;
													}
												}
												'b167: {
													v738 = v737;
													v739 = bic_r(v537, v738);
													v740 = lo::<4, 8>(v685);
													v745 = bsl_r(v537, bsl_r(v739, (lo::<4, 8>(shr64(v685, (32u64 as u32) % 64))), v740), v503);
													v747 = mul_r(v504, splat(2u32 as u32));
													v749 = mul64(cat_w(v747, R([vdupq_n_u32(0); 4])), splat64(8u64 as u64));
													v751 = ld_u64((0u64.wrapping_add((v21 as u64))) as *const u8, ix_on(v537, v747), 8);
													v753 = ld_u64((0u64.wrapping_add((v546 as u64))) as *const u8, ix_on(v537, v747), 8);
													v754 = lo::<4, 8>(v751);
													v756 = lo::<4, 8>(shr64(v751, (32u64 as u32) % 64));
													v757 = and_r(v754, splat(65535u32 as u32));
													v758 = { let mut _o = [Z; 4]; let mut r = 0usize; while r < 4 { _o[r] = vshlq_u32(v754.0[r], vdupq_n_s32(-(((24u32 as u32) % 32) as i32))); r += 1; } R(_o) };
													v760 = clt_r(v757, splat(4u32 as u32));
													v761 = bic_r(v537, v760);
													v762 = bsl_r(v761, v129, v128);
													v766 = and_r(({ let mut _o = [Z; 4]; let mut r = 0usize; while r < 4 { _o[r] = vshlq_u32(v762.0[r], vnegq_s32(vreinterpretq_s32_u32(vandq_u32(({ let mut _o = [Z; 4]; let mut r = 0usize; while r < 4 { _o[r] = vshlq_u32(and_r(v757, splat(3u32 as u32)).0[r], vdupq_n_s32((((3u32 as u32) % 32) as i32))); r += 1; } R(_o) }).0[r], vdupq_n_u32(31))))); r += 1; } R(_o) }), splat(255u32 as u32));
													v768 = clt_r(v758, splat(2u32 as u32));
													v769 = and_r(v537, v768);
													v770 = bic_r(v537, v768);
													v772 = ceq_r(v758, splat(1u32 as u32));
													v773 = bic_r(v769, v772);
													v775 = and_r(clt_r(v766, v756), splat(1));
													v780 = bsl_r(v769, cne_r(bsl_r(v773, and_r(ceq_r(v766, v756), splat(1)), v775), R([vdupq_n_u32(0); 4])), v508);
													v781 = any(&v770);
													if v781 {
														v786 = add64(splat64(v22 as u64), mul64(cat_w(mul_r(v756, splat(16u32 as u32)), R([vdupq_n_u32(0); 4])), splat64(4u64 as u64)));
														v788 = and_r(v766, splat(0xffff));
														v789 = clt_r(v788, splat(512u32 as u32));
														v790 = v789;
														v791 = and_r(v770, v790);
														v796 = lda_u32(add64(v786, mul64(cat_w(({ let mut _o = [Z; 4]; let mut r = 0usize; while r < 4 { _o[r] = vshlq_u32(v788.0[r], vdupq_n_s32(-(((5u32 as u32) % 32) as i32))); r += 1; } R(_o) }), R([vdupq_n_u32(0); 4])), splat64(4u64 as u64))), v791);
														v802 = bsl_r(v770, and_r(v789, cne_r(and_r(({ let mut _o = [Z; 4]; let mut r = 0usize; while r < 4 { _o[r] = vshlq_u32(v796.0[r], vnegq_s32(vreinterpretq_s32_u32(vandq_u32(and_r(v788, splat(31u32 as u32)).0[r], vdupq_n_u32(31))))); r += 1; } R(_o) }), splat(1u32 as u32)), splat(0u32 as u32))), v780);
														v805 = v802;
														break 'b167;
													} else {
														v805 = v780;
														break 'b167;
													}
												}
												v806 = v805;
												v807 = bic_r(v537, v806);
												v808 = lo::<4, 8>(v753);
												v813 = bsl_r(v537, bsl_r(v807, (lo::<4, 8>(shr64(v753, (32u64 as u32) % 64))), v808), v504);
												v814 = bic_r(v537, v110);
												v815 = any(&v814);
												if v815 {
													v818 = bsl_r(v814, add_r(v500, splat(1u32 as u32)), v500);
													(v499, v500, v501, v502, v503, v504, v505, v506, v507, v508) = (v814, v818, v609, v677, v745, v813, v601, v669, v737, v805);
													continue 'l37;
												} else {
													(v511, v512, v513, v514, v515, v516, v517, v518) = (v609, v677, v745, v813, v601, v669, v737, v805);
													break 'b55;
												}
											} else {
												(v511, v512, v513, v514, v515, v516, v517, v518) = (v501, v502, v503, v504, v505, v506, v507, v508);
												break 'b55;
											}
										} else {
											(v511, v512, v513, v514, v515, v516, v517, v518) = (v501, v502, v503, v504, v505, v506, v507, v508);
											break 'b55;
										}
									}
									v519 = bic_r(v474, v110);
									(v821, v822, v823, v824) = (v519, v500, v511, v456);
									'l62: loop {
										'b84: {
											v825 = any(&v821);
											if v825 {
												v830 = clt_r(v822, splat(v67 as u32));
												v833 = and_r(v830, ({ let mut _o = [Z; 4]; let mut r = 0usize; while r < 4 { _o[r] = vcgeq_s32(vreinterpretq_s32_u32(v823.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r])); r += 1; } R(_o) }));
												v834 = and_r(v821, v833);
												v835 = any(&v834);
												if v835 {
													'b107: {
														v839 = mul_r(v823, splat(2u32 as u32));
														v841 = mul64(cat_w(v839, R([vdupq_n_u32(0); 4])), splat64(8u64 as u64));
														v843 = ld_u64((0u64.wrapping_add((v21 as u64))) as *const u8, ix_on(v834, v839), 8);
														v844 = v21.wrapping_add(8u64);
														v846 = ld_u64((0u64.wrapping_add((v844 as u64))) as *const u8, ix_on(v834, v839), 8);
														v847 = lo::<4, 8>(v843);
														v849 = lo::<4, 8>(shr64(v843, (32u64 as u32) % 64));
														v850 = and_r(v847, splat(65535u32 as u32));
														v851 = { let mut _o = [Z; 4]; let mut r = 0usize; while r < 4 { _o[r] = vshlq_u32(v847.0[r], vdupq_n_s32(-(((24u32 as u32) % 32) as i32))); r += 1; } R(_o) };
														v853 = clt_r(v850, splat(4u32 as u32));
														v854 = bic_r(v834, v853);
														v855 = bsl_r(v854, v129, v128);
														v859 = and_r(({ let mut _o = [Z; 4]; let mut r = 0usize; while r < 4 { _o[r] = vshlq_u32(v855.0[r], vnegq_s32(vreinterpretq_s32_u32(vandq_u32(({ let mut _o = [Z; 4]; let mut r = 0usize; while r < 4 { _o[r] = vshlq_u32(and_r(v850, splat(3u32 as u32)).0[r], vdupq_n_s32((((3u32 as u32) % 32) as i32))); r += 1; } R(_o) }).0[r], vdupq_n_u32(31))))); r += 1; } R(_o) }), splat(255u32 as u32));
														v861 = clt_r(v851, splat(2u32 as u32));
														v862 = and_r(v834, v861);
														v863 = bic_r(v834, v861);
														v865 = ceq_r(v851, splat(1u32 as u32));
														v866 = bic_r(v862, v865);
														v868 = and_r(clt_r(v859, v849), splat(1));
														v873 = bsl_r(v862, cne_r(bsl_r(v866, and_r(ceq_r(v859, v849), splat(1)), v868), R([vdupq_n_u32(0); 4])), v824);
														v874 = any(&v863);
														if v874 {
															v880 = add64(splat64(v22 as u64), mul64(cat_w(mul_r(v849, splat(16u32 as u32)), R([vdupq_n_u32(0); 4])), splat64(4u64 as u64)));
															v882 = and_r(v859, splat(0xffff));
															v883 = clt_r(v882, splat(512u32 as u32));
															v884 = v883;
															v885 = and_r(v863, v884);
															v890 = lda_u32(add64(v880, mul64(cat_w(({ let mut _o = [Z; 4]; let mut r = 0usize; while r < 4 { _o[r] = vshlq_u32(v882.0[r], vdupq_n_s32(-(((5u32 as u32) % 32) as i32))); r += 1; } R(_o) }), R([vdupq_n_u32(0); 4])), splat64(4u64 as u64))), v885);
															v896 = bsl_r(v863, and_r(v883, cne_r(and_r(({ let mut _o = [Z; 4]; let mut r = 0usize; while r < 4 { _o[r] = vshlq_u32(v890.0[r], vnegq_s32(vreinterpretq_s32_u32(vandq_u32(and_r(v882, splat(31u32 as u32)).0[r], vdupq_n_u32(31))))); r += 1; } R(_o) }), splat(1u32 as u32)), splat(0u32 as u32))), v873);
															v899 = v896;
															break 'b107;
														} else {
															v899 = v873;
															break 'b107;
														}
													}
													v900 = v899;
													v901 = bic_r(v834, v900);
													v902 = lo::<4, 8>(v846);
													v907 = bsl_r(v834, bsl_r(v901, (lo::<4, 8>(shr64(v846, (32u64 as u32) % 64))), v902), v823);
													v908 = bic_r(v834, v110);
													v909 = any(&v908);
													if v909 {
														v911 = add_r(v822, splat(1u32 as u32));
														(v821, v822, v823, v824) = (v908, v911, v907, v899);
														continue 'l62;
													} else {
														(v827, v828) = (v907, v899);
														break 'b84;
													}
												} else {
													(v827, v828) = (v823, v824);
													break 'b84;
												}
											} else {
												(v827, v828) = (v823, v824);
												break 'b84;
											}
										}
										(v914, v915, v916, v917) = (v519, v500, v512, v457);
										'l95: loop {
											'b124: {
												v918 = any(&v914);
												if v918 {
													v923 = clt_r(v915, splat(v67 as u32));
													v926 = and_r(v923, ({ let mut _o = [Z; 4]; let mut r = 0usize; while r < 4 { _o[r] = vcgeq_s32(vreinterpretq_s32_u32(v916.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r])); r += 1; } R(_o) }));
													v927 = and_r(v914, v926);
													v928 = any(&v927);
													if v928 {
														'b149: {
															v932 = mul_r(v916, splat(2u32 as u32));
															v934 = mul64(cat_w(v932, R([vdupq_n_u32(0); 4])), splat64(8u64 as u64));
															v936 = ld_u64((0u64.wrapping_add((v21 as u64))) as *const u8, ix_on(v927, v932), 8);
															v937 = v21.wrapping_add(8u64);
															v939 = ld_u64((0u64.wrapping_add((v937 as u64))) as *const u8, ix_on(v927, v932), 8);
															v940 = lo::<4, 8>(v936);
															v942 = lo::<4, 8>(shr64(v936, (32u64 as u32) % 64));
															v943 = and_r(v940, splat(65535u32 as u32));
															v944 = { let mut _o = [Z; 4]; let mut r = 0usize; while r < 4 { _o[r] = vshlq_u32(v940.0[r], vdupq_n_s32(-(((24u32 as u32) % 32) as i32))); r += 1; } R(_o) };
															v946 = clt_r(v943, splat(4u32 as u32));
															v947 = bic_r(v927, v946);
															v948 = bsl_r(v947, v129, v128);
															v952 = and_r(({ let mut _o = [Z; 4]; let mut r = 0usize; while r < 4 { _o[r] = vshlq_u32(v948.0[r], vnegq_s32(vreinterpretq_s32_u32(vandq_u32(({ let mut _o = [Z; 4]; let mut r = 0usize; while r < 4 { _o[r] = vshlq_u32(and_r(v943, splat(3u32 as u32)).0[r], vdupq_n_s32((((3u32 as u32) % 32) as i32))); r += 1; } R(_o) }).0[r], vdupq_n_u32(31))))); r += 1; } R(_o) }), splat(255u32 as u32));
															v954 = clt_r(v944, splat(2u32 as u32));
															v955 = and_r(v927, v954);
															v956 = bic_r(v927, v954);
															v958 = ceq_r(v944, splat(1u32 as u32));
															v959 = bic_r(v955, v958);
															v961 = and_r(clt_r(v952, v942), splat(1));
															v966 = bsl_r(v955, cne_r(bsl_r(v959, and_r(ceq_r(v952, v942), splat(1)), v961), R([vdupq_n_u32(0); 4])), v917);
															v967 = any(&v956);
															if v967 {
																v973 = add64(splat64(v22 as u64), mul64(cat_w(mul_r(v942, splat(16u32 as u32)), R([vdupq_n_u32(0); 4])), splat64(4u64 as u64)));
																v975 = and_r(v952, splat(0xffff));
																v976 = clt_r(v975, splat(512u32 as u32));
																v977 = v976;
																v978 = and_r(v956, v977);
																v983 = lda_u32(add64(v973, mul64(cat_w(({ let mut _o = [Z; 4]; let mut r = 0usize; while r < 4 { _o[r] = vshlq_u32(v975.0[r], vdupq_n_s32(-(((5u32 as u32) % 32) as i32))); r += 1; } R(_o) }), R([vdupq_n_u32(0); 4])), splat64(4u64 as u64))), v978);
																v989 = bsl_r(v956, and_r(v976, cne_r(and_r(({ let mut _o = [Z; 4]; let mut r = 0usize; while r < 4 { _o[r] = vshlq_u32(v983.0[r], vnegq_s32(vreinterpretq_s32_u32(vandq_u32(and_r(v975, splat(31u32 as u32)).0[r], vdupq_n_u32(31))))); r += 1; } R(_o) }), splat(1u32 as u32)), splat(0u32 as u32))), v966);
																v992 = v989;
																break 'b149;
															} else {
																v992 = v966;
																break 'b149;
															}
														}
														v993 = v992;
														v994 = bic_r(v927, v993);
														v995 = lo::<4, 8>(v939);
														v1000 = bsl_r(v927, bsl_r(v994, (lo::<4, 8>(shr64(v939, (32u64 as u32) % 64))), v995), v916);
														v1001 = bic_r(v927, v110);
														v1002 = any(&v1001);
														if v1002 {
															v1004 = add_r(v915, splat(1u32 as u32));
															(v914, v915, v916, v917) = (v1001, v1004, v1000, v992);
															continue 'l95;
														} else {
															(v920, v921) = (v1000, v992);
															break 'b124;
														}
													} else {
														(v920, v921) = (v916, v917);
														break 'b124;
													}
												} else {
													(v920, v921) = (v916, v917);
													break 'b124;
												}
											}
											(v1007, v1008, v1009, v1010) = (v519, v500, v513, v458);
											'l138: loop {
												'b164: {
													v1011 = any(&v1007);
													if v1011 {
														v1016 = clt_r(v1008, splat(v67 as u32));
														v1019 = and_r(v1016, ({ let mut _o = [Z; 4]; let mut r = 0usize; while r < 4 { _o[r] = vcgeq_s32(vreinterpretq_s32_u32(v1009.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r])); r += 1; } R(_o) }));
														v1020 = and_r(v1007, v1019);
														v1021 = any(&v1020);
														if v1021 {
															'b177: {
																v1025 = mul_r(v1009, splat(2u32 as u32));
																v1027 = mul64(cat_w(v1025, R([vdupq_n_u32(0); 4])), splat64(8u64 as u64));
																v1029 = ld_u64((0u64.wrapping_add((v21 as u64))) as *const u8, ix_on(v1020, v1025), 8);
																v1030 = v21.wrapping_add(8u64);
																v1032 = ld_u64((0u64.wrapping_add((v1030 as u64))) as *const u8, ix_on(v1020, v1025), 8);
																v1033 = lo::<4, 8>(v1029);
																v1035 = lo::<4, 8>(shr64(v1029, (32u64 as u32) % 64));
																v1036 = and_r(v1033, splat(65535u32 as u32));
																v1037 = { let mut _o = [Z; 4]; let mut r = 0usize; while r < 4 { _o[r] = vshlq_u32(v1033.0[r], vdupq_n_s32(-(((24u32 as u32) % 32) as i32))); r += 1; } R(_o) };
																v1039 = clt_r(v1036, splat(4u32 as u32));
																v1040 = bic_r(v1020, v1039);
																v1041 = bsl_r(v1040, v129, v128);
																v1045 = and_r(({ let mut _o = [Z; 4]; let mut r = 0usize; while r < 4 { _o[r] = vshlq_u32(v1041.0[r], vnegq_s32(vreinterpretq_s32_u32(vandq_u32(({ let mut _o = [Z; 4]; let mut r = 0usize; while r < 4 { _o[r] = vshlq_u32(and_r(v1036, splat(3u32 as u32)).0[r], vdupq_n_s32((((3u32 as u32) % 32) as i32))); r += 1; } R(_o) }).0[r], vdupq_n_u32(31))))); r += 1; } R(_o) }), splat(255u32 as u32));
																v1047 = clt_r(v1037, splat(2u32 as u32));
																v1048 = and_r(v1020, v1047);
																v1049 = bic_r(v1020, v1047);
																v1051 = ceq_r(v1037, splat(1u32 as u32));
																v1052 = bic_r(v1048, v1051);
																v1054 = and_r(clt_r(v1045, v1035), splat(1));
																v1059 = bsl_r(v1048, cne_r(bsl_r(v1052, and_r(ceq_r(v1045, v1035), splat(1)), v1054), R([vdupq_n_u32(0); 4])), v1010);
																v1060 = any(&v1049);
																if v1060 {
																	v1066 = add64(splat64(v22 as u64), mul64(cat_w(mul_r(v1035, splat(16u32 as u32)), R([vdupq_n_u32(0); 4])), splat64(4u64 as u64)));
																	v1068 = and_r(v1045, splat(0xffff));
																	v1069 = clt_r(v1068, splat(512u32 as u32));
																	v1070 = v1069;
																	v1071 = and_r(v1049, v1070);
																	v1076 = lda_u32(add64(v1066, mul64(cat_w(({ let mut _o = [Z; 4]; let mut r = 0usize; while r < 4 { _o[r] = vshlq_u32(v1068.0[r], vdupq_n_s32(-(((5u32 as u32) % 32) as i32))); r += 1; } R(_o) }), R([vdupq_n_u32(0); 4])), splat64(4u64 as u64))), v1071);
																	v1082 = bsl_r(v1049, and_r(v1069, cne_r(and_r(({ let mut _o = [Z; 4]; let mut r = 0usize; while r < 4 { _o[r] = vshlq_u32(v1076.0[r], vnegq_s32(vreinterpretq_s32_u32(vandq_u32(and_r(v1068, splat(31u32 as u32)).0[r], vdupq_n_u32(31))))); r += 1; } R(_o) }), splat(1u32 as u32)), splat(0u32 as u32))), v1059);
																	v1085 = v1082;
																	break 'b177;
																} else {
																	v1085 = v1059;
																	break 'b177;
																}
															}
															v1086 = v1085;
															v1087 = bic_r(v1020, v1086);
															v1088 = lo::<4, 8>(v1032);
															v1093 = bsl_r(v1020, bsl_r(v1087, (lo::<4, 8>(shr64(v1032, (32u64 as u32) % 64))), v1088), v1009);
															v1094 = bic_r(v1020, v110);
															v1095 = any(&v1094);
															if v1095 {
																v1097 = add_r(v1008, splat(1u32 as u32));
																(v1007, v1008, v1009, v1010) = (v1094, v1097, v1093, v1085);
																continue 'l138;
															} else {
																(v1013, v1014) = (v1093, v1085);
																break 'b164;
															}
														} else {
															(v1013, v1014) = (v1009, v1010);
															break 'b164;
														}
													} else {
														(v1013, v1014) = (v1009, v1010);
														break 'b164;
													}
												}
												(v1100, v1101, v1102, v1103) = (v519, v500, v514, v459);
												'l170: loop {
													'b185: {
														v1104 = any(&v1100);
														if v1104 {
															v1126 = clt_r(v1101, splat(v67 as u32));
															v1129 = and_r(v1126, ({ let mut _o = [Z; 4]; let mut r = 0usize; while r < 4 { _o[r] = vcgeq_s32(vreinterpretq_s32_u32(v1102.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r])); r += 1; } R(_o) }));
															v1130 = and_r(v1100, v1129);
															v1131 = any(&v1130);
															if v1131 {
																'b194: {
																	v1135 = mul_r(v1102, splat(2u32 as u32));
																	v1137 = mul64(cat_w(v1135, R([vdupq_n_u32(0); 4])), splat64(8u64 as u64));
																	v1139 = ld_u64((0u64.wrapping_add((v21 as u64))) as *const u8, ix_on(v1130, v1135), 8);
																	v1140 = v21.wrapping_add(8u64);
																	v1142 = ld_u64((0u64.wrapping_add((v1140 as u64))) as *const u8, ix_on(v1130, v1135), 8);
																	v1143 = lo::<4, 8>(v1139);
																	v1145 = lo::<4, 8>(shr64(v1139, (32u64 as u32) % 64));
																	v1146 = and_r(v1143, splat(65535u32 as u32));
																	v1147 = { let mut _o = [Z; 4]; let mut r = 0usize; while r < 4 { _o[r] = vshlq_u32(v1143.0[r], vdupq_n_s32(-(((24u32 as u32) % 32) as i32))); r += 1; } R(_o) };
																	v1149 = clt_r(v1146, splat(4u32 as u32));
																	v1150 = bic_r(v1130, v1149);
																	v1151 = bsl_r(v1150, v129, v128);
																	v1155 = and_r(({ let mut _o = [Z; 4]; let mut r = 0usize; while r < 4 { _o[r] = vshlq_u32(v1151.0[r], vnegq_s32(vreinterpretq_s32_u32(vandq_u32(({ let mut _o = [Z; 4]; let mut r = 0usize; while r < 4 { _o[r] = vshlq_u32(and_r(v1146, splat(3u32 as u32)).0[r], vdupq_n_s32((((3u32 as u32) % 32) as i32))); r += 1; } R(_o) }).0[r], vdupq_n_u32(31))))); r += 1; } R(_o) }), splat(255u32 as u32));
																	v1157 = clt_r(v1147, splat(2u32 as u32));
																	v1158 = and_r(v1130, v1157);
																	v1159 = bic_r(v1130, v1157);
																	v1161 = ceq_r(v1147, splat(1u32 as u32));
																	v1162 = bic_r(v1158, v1161);
																	v1164 = and_r(clt_r(v1155, v1145), splat(1));
																	v1169 = bsl_r(v1158, cne_r(bsl_r(v1162, and_r(ceq_r(v1155, v1145), splat(1)), v1164), R([vdupq_n_u32(0); 4])), v1103);
																	v1170 = any(&v1159);
																	if v1170 {
																		v1176 = add64(splat64(v22 as u64), mul64(cat_w(mul_r(v1145, splat(16u32 as u32)), R([vdupq_n_u32(0); 4])), splat64(4u64 as u64)));
																		v1178 = and_r(v1155, splat(0xffff));
																		v1179 = clt_r(v1178, splat(512u32 as u32));
																		v1180 = v1179;
																		v1181 = and_r(v1159, v1180);
																		v1186 = lda_u32(add64(v1176, mul64(cat_w(({ let mut _o = [Z; 4]; let mut r = 0usize; while r < 4 { _o[r] = vshlq_u32(v1178.0[r], vdupq_n_s32(-(((5u32 as u32) % 32) as i32))); r += 1; } R(_o) }), R([vdupq_n_u32(0); 4])), splat64(4u64 as u64))), v1181);
																		v1192 = bsl_r(v1159, and_r(v1179, cne_r(and_r(({ let mut _o = [Z; 4]; let mut r = 0usize; while r < 4 { _o[r] = vshlq_u32(v1186.0[r], vnegq_s32(vreinterpretq_s32_u32(vandq_u32(and_r(v1178, splat(31u32 as u32)).0[r], vdupq_n_u32(31))))); r += 1; } R(_o) }), splat(1u32 as u32)), splat(0u32 as u32))), v1169);
																		v1195 = v1192;
																		break 'b194;
																	} else {
																		v1195 = v1169;
																		break 'b194;
																	}
																}
																v1196 = v1195;
																v1197 = bic_r(v1130, v1196);
																v1198 = lo::<4, 8>(v1142);
																v1203 = bsl_r(v1130, bsl_r(v1197, (lo::<4, 8>(shr64(v1142, (32u64 as u32) % 64))), v1198), v1102);
																v1204 = bic_r(v1130, v110);
																v1205 = any(&v1204);
																if v1205 {
																	v1207 = add_r(v1101, splat(1u32 as u32));
																	(v1100, v1101, v1102, v1103) = (v1204, v1207, v1203, v1195);
																	continue 'l170;
																} else {
																	(v1106, v1107) = (v1203, v1195);
																	break 'b185;
																}
															} else {
																(v1106, v1107) = (v1102, v1103);
																break 'b185;
															}
														} else {
															(v1106, v1107) = (v1102, v1103);
															break 'b185;
														}
													}
													'b195: {
														v1108 = { let mut _o = [Z; 4]; let mut r = 0usize; while r < 4 { _o[r] = vcgeq_s32(vreinterpretq_s32_u32(v827.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r])); r += 1; } R(_o) };
														v1110 = orr_r(v1108, ({ let mut _o = [Z; 4]; let mut r = 0usize; while r < 4 { _o[r] = vcgeq_s32(vreinterpretq_s32_u32(v920.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r])); r += 1; } R(_o) }));
														v1112 = orr_r(v1110, ({ let mut _o = [Z; 4]; let mut r = 0usize; while r < 4 { _o[r] = vcgeq_s32(vreinterpretq_s32_u32(v1013.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r])); r += 1; } R(_o) }));
														v1115 = orr_r(v1112, ({ let mut _o = [Z; 4]; let mut r = 0usize; while r < 4 { _o[r] = vcgeq_s32(vreinterpretq_s32_u32(v1106.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r])); r += 1; } R(_o) }));
														v1116 = and_r(v519, v1115);
														v1117 = f32::from_bits(2143289344u32 as u32);
														v1118 = bsl_r(v1116, splat(v1117.to_bits()), v460);
														v1119 = bsl_r(v1116, splat(v1117.to_bits()), v461);
														v1120 = bsl_r(v1116, splat(if true { u32::MAX } else { 0 }), v462);
														v1121 = orr_r(v451, v1116);
														v1122 = bic_r(v519, v1121);
														v1123 = bic_r(v1122, v110);
														v1124 = any(&v1123);
														if v1124 {
															v1211 = ld_u32((0u64.wrapping_add((v25 as u64))) as *const u8, ix_on(v1123, v450), 4);
															v1213 = ld_u32((0u64.wrapping_add((v25 as u64))) as *const u8, ix_on(v1123, v482), 4);
															v1215 = ld_u32((0u64.wrapping_add((v25 as u64))) as *const u8, ix_on(v1123, v487), 4);
															v1217 = ld_u32((0u64.wrapping_add((v25 as u64))) as *const u8, ix_on(v1123, v492), 4);
															v1220 = sub_r(R([vdupq_n_u32(0); 4]), add_r(v827, splat((1i64 as i32) as u32)));
															v1224 = ld_u64((0u64.wrapping_add((v26 as u64))) as *const u8, ix_on(v1123, v1220), 8);
															v1227 = sub_r(R([vdupq_n_u32(0); 4]), add_r(v920, splat((1i64 as i32) as u32)));
															v1231 = ld_u64((0u64.wrapping_add((v26 as u64))) as *const u8, ix_on(v1123, v1227), 8);
															v1234 = sub_r(R([vdupq_n_u32(0); 4]), add_r(v1013, splat((1i64 as i32) as u32)));
															v1238 = ld_u64((0u64.wrapping_add((v26 as u64))) as *const u8, ix_on(v1123, v1234), 8);
															v1241 = sub_r(R([vdupq_n_u32(0); 4]), add_r(v1106, splat((1i64 as i32) as u32)));
															v1245 = ld_u64((0u64.wrapping_add((v26 as u64))) as *const u8, ix_on(v1123, v1241), 8);
															v1248 = ((lo::<4, 8>(v1224)));
															v1249 = { let mut _o = [Z; 4]; let mut r = 0usize; while r < 4 { _o[r] = vfmaq_f32_bits(v1211.0[r], v1248.0[r], v1119.0[r]); r += 1; } R(_o) };
															v1250 = bsl_r(v1123, v1249, v1119);
															v1254 = ((lo::<4, 8>(shr64(v1224, (32u64 as u32) % 64))));
															v1255 = { let mut _o = [Z; 4]; let mut r = 0usize; while r < 4 { _o[r] = vfmaq_f32_bits(v1211.0[r], v1254.0[r], v1118.0[r]); r += 1; } R(_o) };
															v1256 = bsl_r(v1123, v1255, v1118);
															v1259 = ((lo::<4, 8>(v1231)));
															v1260 = { let mut _o = [Z; 4]; let mut r = 0usize; while r < 4 { _o[r] = vfmaq_f32_bits(v1213.0[r], v1259.0[r], v1250.0[r]); r += 1; } R(_o) };
															v1261 = bsl_r(v1123, v1260, v1119);
															v1265 = ((lo::<4, 8>(shr64(v1231, (32u64 as u32) % 64))));
															v1266 = { let mut _o = [Z; 4]; let mut r = 0usize; while r < 4 { _o[r] = vfmaq_f32_bits(v1213.0[r], v1265.0[r], v1256.0[r]); r += 1; } R(_o) };
															v1267 = bsl_r(v1123, v1266, v1118);
															v1270 = ((lo::<4, 8>(v1238)));
															v1271 = { let mut _o = [Z; 4]; let mut r = 0usize; while r < 4 { _o[r] = vfmaq_f32_bits(v1215.0[r], v1270.0[r], v1261.0[r]); r += 1; } R(_o) };
															v1272 = bsl_r(v1123, v1271, v1119);
															v1276 = ((lo::<4, 8>(shr64(v1238, (32u64 as u32) % 64))));
															v1277 = { let mut _o = [Z; 4]; let mut r = 0usize; while r < 4 { _o[r] = vfmaq_f32_bits(v1215.0[r], v1276.0[r], v1267.0[r]); r += 1; } R(_o) };
															v1278 = bsl_r(v1123, v1277, v1118);
															v1281 = ((lo::<4, 8>(v1245)));
															v1282 = { let mut _o = [Z; 4]; let mut r = 0usize; while r < 4 { _o[r] = vfmaq_f32_bits(v1217.0[r], v1281.0[r], v1272.0[r]); r += 1; } R(_o) };
															v1283 = bsl_r(v1123, v1282, v1119);
															v1287 = ((lo::<4, 8>(shr64(v1245, (32u64 as u32) % 64))));
															v1288 = { let mut _o = [Z; 4]; let mut r = 0usize; while r < 4 { _o[r] = vfmaq_f32_bits(v1217.0[r], v1287.0[r], v1278.0[r]); r += 1; } R(_o) };
															v1289 = bsl_r(v1123, v1288, v1118);
															(v1292, v1293) = (v1289, v1283);
															break 'b195;
														} else {
															(v1292, v1293) = (v1118, v1119);
															break 'b195;
														}
													}
													v1294 = bic_r(v474, v1121);
													v1295 = bic_r(v1294, v110);
													v1296 = any(&v1295);
													if v1296 {
														v1298 = bsl_r(v1295, v471, v450);
														(v449, v450, v451, v452, v453, v454, v455, v456, v457, v458, v459, v460, v461, v462) = (v1295, v1298, v1121, v515, v516, v517, v518, v828, v921, v1014, v1107, v1292, v1293, v1120);
														continue 'l22;
													} else {
														(v465, v466, v467) = (v1120, v1292, v1293);
														break 'b33;
													}
												}
											}
										}
									}
								}
							} else {
								(v465, v466, v467) = (v462, v460, v461);
								break 'b33;
							}
						} else {
							(v465, v466, v467) = (v462, v460, v461);
							break 'b33;
						}
					}
					v468 = bic_r(v148, v110);
					v469 = any(&v468);
					if v469 {
						v1302 = ceq_r(v465, R([vdupq_n_u32(0); 4]));
						v1303 = and_r(v468, v1302);
						v1304 = any(&v1303);
						if v1304 {
							(v1309, v1310, v1311, v1312, v1313, v1314) = (v1303, v450, v35, splat(if v59 { u32::MAX } else { 0 }), v466, v467);
							'l56: loop {
								v1315 = any(&v1309);
								if v1315 {
									v1318 = clt_r(v1310, v146);
									v1319 = and_r(v1309, v1318);
									v1320 = any(&v1319);
									if v1320 {
										v1324 = mul64(cat_w(v1310, R([vdupq_n_u32(0); 4])), splat64(4u64 as u64));
										v1326 = ld_u32((0u64.wrapping_add((v24 as u64))) as *const u8, ix_on(v1319, v1310), 4);
										(v1329, v1330, v1331, v1332) = (v1319, (0i64 as i32), v1326, v1312);
										'l85: loop {
											'b112: {
												v1333 = any(&v1329);
												if v1333 {
													'b125: {
														v1349 = (v1330 as u32);
														v1350 = (v1349 < v67);
														if v1350 {
															v1354 = bsl_r(v1329, ({ let mut _o = [Z; 4]; let mut r = 0usize; while r < 4 { _o[r] = vcgeq_s32(vreinterpretq_s32_u32(v1331.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r])); r += 1; } R(_o) }), splat(if v1350 { u32::MAX } else { 0 }));
															v1357 = v1354;
															break 'b125;
														} else {
															v1357 = splat(if v1350 { u32::MAX } else { 0 });
															break 'b125;
														}
													}
													v1358 = v1357;
													v1359 = and_r(v1329, v1358);
													v1360 = any(&v1359);
													if v1360 {
														'b165: {
															v1363 = mul_r(v1331, splat(2u32 as u32));
															v1365 = mul64(cat_w(v1363, R([vdupq_n_u32(0); 4])), splat64(8u64 as u64));
															v1367 = ld_u64((0u64.wrapping_add((v21 as u64))) as *const u8, ix_on(v1359, v1363), 8);
															v1368 = v21.wrapping_add(8u64);
															v1370 = ld_u64((0u64.wrapping_add((v1368 as u64))) as *const u8, ix_on(v1359, v1363), 8);
															v1371 = lo::<4, 8>(v1367);
															v1373 = lo::<4, 8>(shr64(v1367, (32u64 as u32) % 64));
															v1374 = and_r(v1371, splat(65535u32 as u32));
															v1375 = { let mut _o = [Z; 4]; let mut r = 0usize; while r < 4 { _o[r] = vshlq_u32(v1371.0[r], vdupq_n_s32(-(((24u32 as u32) % 32) as i32))); r += 1; } R(_o) };
															v1377 = clt_r(v1374, splat(4u32 as u32));
															v1378 = bic_r(v1359, v1377);
															v1379 = bsl_r(v1378, v129, v128);
															v1383 = and_r(({ let mut _o = [Z; 4]; let mut r = 0usize; while r < 4 { _o[r] = vshlq_u32(v1379.0[r], vnegq_s32(vreinterpretq_s32_u32(vandq_u32(({ let mut _o = [Z; 4]; let mut r = 0usize; while r < 4 { _o[r] = vshlq_u32(and_r(v1374, splat(3u32 as u32)).0[r], vdupq_n_s32((((3u32 as u32) % 32) as i32))); r += 1; } R(_o) }).0[r], vdupq_n_u32(31))))); r += 1; } R(_o) }), splat(255u32 as u32));
															v1385 = clt_r(v1375, splat(2u32 as u32));
															v1386 = and_r(v1359, v1385);
															v1387 = bic_r(v1359, v1385);
															v1389 = ceq_r(v1375, splat(1u32 as u32));
															v1390 = bic_r(v1386, v1389);
															v1392 = and_r(clt_r(v1383, v1373), splat(1));
															v1397 = bsl_r(v1386, cne_r(bsl_r(v1390, and_r(ceq_r(v1383, v1373), splat(1)), v1392), R([vdupq_n_u32(0); 4])), v1332);
															v1398 = any(&v1387);
															if v1398 {
																v1404 = add64(splat64(v22 as u64), mul64(cat_w(mul_r(v1373, splat(16u32 as u32)), R([vdupq_n_u32(0); 4])), splat64(4u64 as u64)));
																v1406 = and_r(v1383, splat(0xffff));
																v1407 = clt_r(v1406, splat(512u32 as u32));
																v1408 = v1407;
																v1409 = and_r(v1387, v1408);
																v1414 = lda_u32(add64(v1404, mul64(cat_w(({ let mut _o = [Z; 4]; let mut r = 0usize; while r < 4 { _o[r] = vshlq_u32(v1406.0[r], vdupq_n_s32(-(((5u32 as u32) % 32) as i32))); r += 1; } R(_o) }), R([vdupq_n_u32(0); 4])), splat64(4u64 as u64))), v1409);
																v1420 = bsl_r(v1387, and_r(v1407, cne_r(and_r(({ let mut _o = [Z; 4]; let mut r = 0usize; while r < 4 { _o[r] = vshlq_u32(v1414.0[r], vnegq_s32(vreinterpretq_s32_u32(vandq_u32(and_r(v1406, splat(31u32 as u32)).0[r], vdupq_n_u32(31))))); r += 1; } R(_o) }), splat(1u32 as u32)), splat(0u32 as u32))), v1397);
																v1423 = v1420;
																break 'b165;
															} else {
																v1423 = v1397;
																break 'b165;
															}
														}
														v1424 = v1423;
														v1425 = bic_r(v1359, v1424);
														v1426 = lo::<4, 8>(v1370);
														v1431 = bsl_r(v1359, bsl_r(v1425, (lo::<4, 8>(shr64(v1370, (32u64 as u32) % 64))), v1426), v1331);
														v1432 = bic_r(v1359, v110);
														v1433 = any(&v1432);
														if v1433 {
															v1436 = (v1349.wrapping_add(1u32) as i32);
															(v1329, v1330, v1331, v1332) = (v1432, v1436, v1431, v1423);
															continue 'l85;
														} else {
															(v1335, v1336) = (v1431, v1423);
															break 'b112;
														}
													} else {
														(v1335, v1336) = (v1331, v1332);
														break 'b112;
													}
												} else {
													(v1335, v1336) = (v1331, v1332);
													break 'b112;
												}
											}
											'b141: {
												v1337 = bic_r(v1319, v110);
												v1339 = ({ let mut _o = [Z; 4]; let mut r = 0usize; while r < 4 { _o[r] = vcgeq_s32(vreinterpretq_s32_u32(v1335.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r])); r += 1; } R(_o) });
												v1340 = and_r(v1337, v1339);
												v1341 = f32::from_bits(2143289344u32 as u32);
												v1342 = bsl_r(v1340, splat(v1341.to_bits()), v1313);
												v1343 = bsl_r(v1340, splat(v1341.to_bits()), v1314);
												v1344 = orr_r(v1311, v1340);
												v1345 = bic_r(v1337, v1344);
												v1346 = bic_r(v1345, v110);
												v1347 = any(&v1346);
												if v1347 {
													v1442 = sub_r(R([vdupq_n_u32(0); 4]), add_r(v1335, splat((1i64 as i32) as u32)));
													v1444 = ld_u32((0u64.wrapping_add((v25 as u64))) as *const u8, ix_on(v1346, v1310), 4);
													v1445 = v1442;
													v1449 = ld_u64((0u64.wrapping_add((v26 as u64))) as *const u8, ix_on(v1346, v1445), 8);
													v1452 = ((lo::<4, 8>(v1449)));
													v1453 = { let mut _o = [Z; 4]; let mut r = 0usize; while r < 4 { _o[r] = vfmaq_f32_bits(v1444.0[r], v1452.0[r], v1343.0[r]); r += 1; } R(_o) };
													v1454 = bsl_r(v1346, v1453, v1343);
													v1458 = ((lo::<4, 8>(shr64(v1449, (32u64 as u32) % 64))));
													v1459 = { let mut _o = [Z; 4]; let mut r = 0usize; while r < 4 { _o[r] = vfmaq_f32_bits(v1444.0[r], v1458.0[r], v1342.0[r]); r += 1; } R(_o) };
													v1460 = bsl_r(v1346, v1459, v1342);
													(v1463, v1464) = (v1460, v1454);
													break 'b141;
												} else {
													(v1463, v1464) = (v1342, v1343);
													break 'b141;
												}
											}
											v1465 = bic_r(v1319, v1344);
											v1466 = bic_r(v1465, v110);
											v1467 = any(&v1466);
											if v1467 {
												v1470 = bsl_r(v1466, add_r(v1310, splat(1u32 as u32)), v1310);
												(v1309, v1310, v1311, v1312, v1313, v1314) = (v1466, v1470, v1344, v1336, v1463, v1464);
												continue 'l56;
											} else {
												(v445, v446) = (v1463, v1464);
												break 'b23;
											}
										}
									} else {
										(v445, v446) = (v1313, v1314);
										break 'b23;
									}
								} else {
									(v445, v446) = (v1313, v1314);
									break 'b23;
								}
							}
						} else {
							(v445, v446) = (v466, v467);
							break 'b23;
						}
					} else {
						(v445, v446) = (v466, v467);
						break 'b23;
					}
				}
			} else {
				(v445, v446) = (splat(f32::from_bits(0u32).to_bits()), splat(f32::from_bits(0u32).to_bits()));
				break 'b23;
			}
		}
		'b35: {
			v447 = any(&v149);
			if v447 {
				(v1478, v1479, v1480, v1481, v1482, v1483) = (v149, v141, v35, splat(if v59 { u32::MAX } else { 0 }), v445, v446);
				'l34: loop {
					v1484 = any(&v1478);
					if v1484 {
						v1487 = clt_r(v1479, v146);
						v1488 = and_r(v1478, v1487);
						v1489 = any(&v1488);
						if v1489 {
							'b67: {
								v1493 = mul64(cat_w(v1479, R([vdupq_n_u32(0); 4])), splat64(4u64 as u64));
								v1495 = ld_u32((0u64.wrapping_add((v24 as u64))) as *const u8, ix_on(v1488, v1479), 4);
								if v1489 {
									if ((0u32 < v67)) {
										(v1498, v1499, v1500, v1501, v1502) = (v1488, v1495, v35, v1481, (0i64 as i32));
										'l75: loop {
											'b100: {
												v1504 = ({ let mut _o = [Z; 4]; let mut r = 0usize; while r < 4 { _o[r] = vcltq_s32(vreinterpretq_s32_u32(v1499.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r])); r += 1; } R(_o) });
												v1505 = and_r(v1498, v1504);
												v1506 = orr_r(v1500, v1505);
												v1507 = bic_r(v1498, v1506);
												v1508 = bic_r(v1507, v110);
												v1509 = any(&v1508);
												if v1509 {
													'b113: {
														v1524 = mul_r(v1499, splat(2u32 as u32));
														v1526 = mul64(cat_w(v1524, R([vdupq_n_u32(0); 4])), splat64(8u64 as u64));
														v1528 = ld_u64((0u64.wrapping_add((v21 as u64))) as *const u8, ix_on(v1508, v1524), 8);
														v1529 = v21.wrapping_add(8u64);
														v1531 = ld_u64((0u64.wrapping_add((v1529 as u64))) as *const u8, ix_on(v1508, v1524), 8);
														v1532 = lo::<4, 8>(v1528);
														v1534 = lo::<4, 8>(shr64(v1528, (32u64 as u32) % 64));
														v1535 = and_r(v1532, splat(65535u32 as u32));
														v1536 = { let mut _o = [Z; 4]; let mut r = 0usize; while r < 4 { _o[r] = vshlq_u32(v1532.0[r], vdupq_n_s32(-(((24u32 as u32) % 32) as i32))); r += 1; } R(_o) };
														if v120 {
															v1542 = { let mut _o = [Z; 4]; let mut r = 0usize; while r < 4 { _o[r] = vshlq_u32(v1535.0[r], vdupq_n_s32(-(((1u32 as u32) % 32) as i32))); r += 1; } R(_o) };
															v1546 = and_r(sub_r(R([vdupq_n_u32(0); 4]), and_r(ceq_r(v1542, splat(0u32 as u32)), splat(1))), v130);
															v1551 = orr_r(v1546, and_r(sub_r(R([vdupq_n_u32(0); 4]), and_r(ceq_r(v1542, splat(1u32 as u32)), splat(1))), v131));
															v1556 = orr_r(v1551, and_r(sub_r(R([vdupq_n_u32(0); 4]), and_r(ceq_r(v1542, splat(2u32 as u32)), splat(1))), v132));
															v1561 = orr_r(v1556, and_r(sub_r(R([vdupq_n_u32(0); 4]), and_r(ceq_r(v1542, splat(3u32 as u32)), splat(1))), v133));
															v1565 = and_r(({ let mut _o = [Z; 4]; let mut r = 0usize; while r < 4 { _o[r] = vshlq_u32(v1561.0[r], vnegq_s32(vreinterpretq_s32_u32(vandq_u32(({ let mut _o = [Z; 4]; let mut r = 0usize; while r < 4 { _o[r] = vshlq_u32(and_r(v1535, splat(1u32 as u32)).0[r], vdupq_n_s32((((4u32 as u32) % 32) as i32))); r += 1; } R(_o) }).0[r], vdupq_n_u32(31))))); r += 1; } R(_o) }), splat(65535u32 as u32));
															v1568 = v1565;
															break 'b113;
														} else {
															if v121 {
																v1577 = { let mut _o = [Z; 4]; let mut r = 0usize; while r < 4 { _o[r] = vshlq_u32(v1535.0[r], vdupq_n_s32(-(((1u32 as u32) % 32) as i32))); r += 1; } R(_o) };
																v1581 = and_r(sub_r(R([vdupq_n_u32(0); 4]), and_r(ceq_r(v1577, splat(0u32 as u32)), splat(1))), v130);
																v1586 = orr_r(v1581, and_r(sub_r(R([vdupq_n_u32(0); 4]), and_r(ceq_r(v1577, splat(1u32 as u32)), splat(1))), v131));
																v1591 = orr_r(v1586, and_r(sub_r(R([vdupq_n_u32(0); 4]), and_r(ceq_r(v1577, splat(2u32 as u32)), splat(1))), v132));
																v1596 = orr_r(v1591, and_r(sub_r(R([vdupq_n_u32(0); 4]), and_r(ceq_r(v1577, splat(3u32 as u32)), splat(1))), v133));
																v1601 = orr_r(v1596, and_r(sub_r(R([vdupq_n_u32(0); 4]), and_r(ceq_r(v1577, splat(4u32 as u32)), splat(1))), v134));
																v1606 = orr_r(v1601, and_r(sub_r(R([vdupq_n_u32(0); 4]), and_r(ceq_r(v1577, splat(5u32 as u32)), splat(1))), v135));
																v1611 = orr_r(v1606, and_r(sub_r(R([vdupq_n_u32(0); 4]), and_r(ceq_r(v1577, splat(6u32 as u32)), splat(1))), v136));
																v1616 = orr_r(v1611, and_r(sub_r(R([vdupq_n_u32(0); 4]), and_r(ceq_r(v1577, splat(7u32 as u32)), splat(1))), v137));
																v1620 = and_r(({ let mut _o = [Z; 4]; let mut r = 0usize; while r < 4 { _o[r] = vshlq_u32(v1616.0[r], vnegq_s32(vreinterpretq_s32_u32(vandq_u32(({ let mut _o = [Z; 4]; let mut r = 0usize; while r < 4 { _o[r] = vshlq_u32(and_r(v1535, splat(1u32 as u32)).0[r], vdupq_n_s32((((4u32 as u32) % 32) as i32))); r += 1; } R(_o) }).0[r], vdupq_n_u32(31))))); r += 1; } R(_o) }), splat(65535u32 as u32));
																v1568 = v1620;
																break 'b113;
															} else {
																v1625 = add64(splat64(v19 as u64), mul64(cat_w(mul_r(v1535, splat(v69 as u32)), R([vdupq_n_u32(0); 4])), splat64(4u64 as u64)));
																v1629 = { let c0: R<4> = and_r(and_r(({ let mut _o = [Z; 4]; let mut r = 0usize; while r < 4 { _o[r] = vshlq_u32(v1532.0[r], vdupq_n_s32(-(((16u32 as u32) % 32) as i32))); r += 1; } R(_o) }), splat(255u32 as u32)), splat(0xffff)); i9a8a323ceb6ce8f7(cx, fp.wrapping_add(27136), v1508[0], v1508[1], v1508[2], v1508[3], v1625[0], v1625[1], v1625[2], v1625[3], v1625[4], v1625[5], v1625[6], v1625[7], c0[0], c0[1], c0[2], c0[3], v117[0], v117[1], v117[2], v117[3]) };
																v1630 = v1629;
																v1568 = v1630;
																break 'b113;
															}
														}
													}
													'b144: {
														v1570 = ceq_r(v1536, splat(1u32 as u32));
														v1571 = and_r(v1508, v1570);
														v1572 = bic_r(v1508, v1570);
														v1574 = bsl_r(v1571, clt_r(v1568, v1534), v1501);
														v1575 = any(&v1572);
														if v1575 {
															v1633 = ceq_r(v1536, splat(0u32 as u32));
															v1634 = and_r(v1572, v1633);
															v1635 = bic_r(v1572, v1633);
															v1637 = bsl_r(v1634, ceq_r(v1568, v1534), v1574);
															v1638 = any(&v1635);
															if v1638 {
																v1654 = add64(splat64(v22 as u64), mul64(cat_w(mul_r(v1534, splat(16u32 as u32)), R([vdupq_n_u32(0); 4])), splat64(4u64 as u64)));
																v1656 = and_r(v1568, splat(0xffff));
																v1657 = clt_r(v1656, splat(512u32 as u32));
																v1658 = v1657;
																v1659 = and_r(v1635, v1658);
																v1664 = lda_u32(add64(v1654, mul64(cat_w(({ let mut _o = [Z; 4]; let mut r = 0usize; while r < 4 { _o[r] = vshlq_u32(v1656.0[r], vdupq_n_s32(-(((5u32 as u32) % 32) as i32))); r += 1; } R(_o) }), R([vdupq_n_u32(0); 4])), splat64(4u64 as u64))), v1659);
																v1670 = bsl_r(v1635, and_r(v1657, cne_r(and_r(({ let mut _o = [Z; 4]; let mut r = 0usize; while r < 4 { _o[r] = vshlq_u32(v1664.0[r], vnegq_s32(vreinterpretq_s32_u32(vandq_u32(and_r(v1656, splat(31u32 as u32)).0[r], vdupq_n_u32(31))))); r += 1; } R(_o) }), splat(1u32 as u32)), splat(0u32 as u32))), v1637);
																v1641 = v1670;
																break 'b144;
															} else {
																v1641 = v1637;
																break 'b144;
															}
														} else {
															v1641 = v1574;
															break 'b144;
														}
													}
													v1642 = v1641;
													v1643 = bic_r(v1508, v1642);
													v1644 = lo::<4, 8>(v1531);
													v1649 = bsl_r(v1508, bsl_r(v1643, (lo::<4, 8>(shr64(v1531, (32u64 as u32) % 64))), v1644), v1499);
													(v1539, v1540) = (v1649, v1641);
													break 'b100;
												} else {
													(v1539, v1540) = (v1499, v1501);
													break 'b100;
												}
											}
											if v1509 {
												v1675 = ((((v1502 as u32)).wrapping_add(1u32)) as i32);
												if v1509 {
													if ((((v1675 as u32)) < v67)) {
														(v1498, v1499, v1500, v1501, v1502) = (v1508, v1539, v1506, v1540, v1675);
														continue 'l75;
													} else {
														(v1511, v1512) = (v1539, v1540);
														break 'b67;
													}
												} else {
													(v1511, v1512) = (v1539, v1540);
													break 'b67;
												}
											} else {
												(v1511, v1512) = (v1539, v1540);
												break 'b67;
											}
										}
									} else {
										(v1511, v1512) = (v1495, v1481);
										break 'b67;
									}
								} else {
									(v1511, v1512) = (v1495, v1481);
									break 'b67;
								}
							}
							'b90: {
								v1513 = bic_r(v1488, v110);
								v1514 = any(&v1513);
								if v1514 {
									v1685 = ({ let mut _o = [Z; 4]; let mut r = 0usize; while r < 4 { _o[r] = vcgeq_s32(vreinterpretq_s32_u32(v1511.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r])); r += 1; } R(_o) });
									v1686 = and_r(v1513, v1685);
									v1687 = f32::from_bits(2143289344u32 as u32);
									v1688 = bsl_r(v1686, splat(v1687.to_bits()), v1482);
									v1689 = bsl_r(v1686, splat(v1687.to_bits()), v1483);
									v1690 = orr_r(v1480, v1686);
									v1691 = bic_r(v1513, v1690);
									v1692 = bic_r(v1691, v110);
									v1693 = any(&v1692);
									if v1693 {
										v1706 = sub_r(R([vdupq_n_u32(0); 4]), add_r(v1511, splat((1i64 as i32) as u32)));
										v1708 = ld_u32((0u64.wrapping_add((v25 as u64))) as *const u8, ix_on(v1692, v1479), 4);
										v1709 = v1706;
										v1713 = ld_u64((0u64.wrapping_add((v26 as u64))) as *const u8, ix_on(v1692, v1709), 8);
										v1716 = ((lo::<4, 8>(v1713)));
										v1717 = { let mut _o = [Z; 4]; let mut r = 0usize; while r < 4 { _o[r] = vfmaq_f32_bits(v1708.0[r], v1716.0[r], v1689.0[r]); r += 1; } R(_o) };
										v1718 = bsl_r(v1692, v1717, v1689);
										v1722 = ((lo::<4, 8>(shr64(v1713, (32u64 as u32) % 64))));
										v1723 = { let mut _o = [Z; 4]; let mut r = 0usize; while r < 4 { _o[r] = vfmaq_f32_bits(v1708.0[r], v1722.0[r], v1688.0[r]); r += 1; } R(_o) };
										v1724 = bsl_r(v1692, v1723, v1688);
										(v1696, v1697, v1698) = (v1690, v1724, v1718);
										break 'b90;
									} else {
										(v1696, v1697, v1698) = (v1690, v1688, v1689);
										break 'b90;
									}
								} else {
									(v1696, v1697, v1698) = (v1480, v1482, v1483);
									break 'b90;
								}
							}
							v1699 = bic_r(v1488, v1696);
							v1700 = bic_r(v1699, v110);
							v1701 = any(&v1700);
							if v1701 {
								v1727 = add_r(v1479, splat(1u32 as u32));
								(v1478, v1479, v1480, v1481, v1482, v1483) = (v1700, v1727, v1696, v1512, v1697, v1698);
								continue 'l34;
							} else {
								(v1475, v1476) = (v1698, v1697);
								break 'b35;
							}
						} else {
							(v1475, v1476) = (v1483, v1482);
							break 'b35;
						}
					} else {
						(v1475, v1476) = (v1483, v1482);
						break 'b35;
					}
				}
			} else {
				(v1475, v1476) = (v446, v445);
				break 'b35;
			}
		}
		if v112 {
			v1730 = mul_r(splat(2u32 as u32), v119);
			{ let i = words4(v1730); stj_u32(v111, v1475, |j| ((0u64.wrapping_add((v27 as u64))).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
			v1735 = add_r(v1730, splat(1u32 as u32));
			{ let i = words4(v1735); stj_u32(v111, v1476, |j| ((0u64.wrapping_add((v27 as u64))).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
			return;
		} else {
			return;
		}
	} else {
		return;
	}
}

/// `predictValuesForestKernel`'s region 0 (Start) of a chunk of every lane: the region it runs next.
#[inline(never)]
pub(super) unsafe fn i7f100dd64983bfc5(cx: Cx, st: *mut u8) -> u32 {
	let (fp, cx) = (cx.fp, &cx);
	let mut v19: R<4>;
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
	let mut v30: u64;
	let mut v31: u64;
	let mut v32: u64;
	let mut v33: u64;
	let mut v34: u64;
	let mut v35: u32;
	let mut v42: R<4>;
	let mut v65: u32;
	let mut v67: u32;
	let mut v69: u32;
	let mut v71: u32;
	let mut v73: u32;
	let mut v76: u32;
	let mut v80: u32;
	let mut v85: u32;
	let mut v90: u32;
	let mut v104: u32;
	let mut v105: R<4>;
	let mut v106: u32;
	let mut v107: R<4>;
	let mut v110: u32;
	let mut v111: R<4>;
	let mut v112: R<4>;
	let mut v113: R<4>;
	let mut v115: R<4>;
	let mut v116: u32;
	let mut v117: R<4>;
	let mut v119: R<4>;
	let mut v121: R<4>;
	let mut v123: u32;
	let mut v124: R<4>;
	let mut v126: R<4>;
	let mut v127: R<4>;
	let mut v128: bool;
	let mut v94: u32;
	let mut v99: u32;
	let mut v130: bool;
	let mut v134: R<4>;
	let mut v135: R<4>;
	let mut v139: R<4>;
	let mut v142: R<4>;
	let mut v502: R<4>;
	let mut v146: R<4>;
	let mut v149: R<4>;
	let mut v153: R<4>;
	let mut v156: R<4>;
	let mut v160: R<4>;
	let mut v163: R<4>;
	let mut v167: R<4>;
	let mut v170: R<4>;
	let mut v174: R<4>;
	let mut v177: R<4>;
	let mut v181: R<4>;
	let mut v184: R<4>;
	let mut v188: R<4>;
	let mut v191: R<4>;
	let mut v193: R<4>;
	let mut v195: R<4>;
	let mut v197: R<4>;
	let mut v199: R<4>;
	let mut v205: R<4>;
	let mut v206: R<4>;
	let mut v207: R<4>;
	let mut v208: R<4>;
	let mut v221: R<4>;
	let mut v224: R<4>;
	let mut v209: R<4>;
	let mut v213: R<4>;
	let mut v217: R<4>;
	let mut v218: R<4>;
	let mut v283: R<4>;
	let mut v284: R<4>;
	let mut v285: R<4>;
	let mut v286: R<4>;
	let mut v287: R<4>;
	let mut v288: bool;
	let mut v228: R<4>;
	let mut v231: R<4>;
	let mut v291: R<4>;
	let mut v292: R<4>;
	let mut v293: bool;
	let mut v297: R<8>;
	let mut v299: R<4>;
	let mut v300: R<4>;
	let mut v303: R<4>;
	let mut v304: u32;
	let mut v305: R<4>;
	let mut v235: R<4>;
	let mut v238: R<4>;
	let mut v306: bool;
	let mut v320: bool;
	let mut v308: R<4>;
	let mut v242: R<4>;
	let mut v245: R<4>;
	let mut v325: R<4>;
	let mut v328: R<4>;
	let mut v309: R<4>;
	let mut v311: R<4>;
	let mut v312: R<4>;
	let mut v313: f32;
	let mut v314: R<4>;
	let mut v315: R<4>;
	let mut v316: R<4>;
	let mut v317: R<4>;
	let mut v318: bool;
	let mut v329: R<4>;
	let mut v330: R<4>;
	let mut v331: bool;
	let mut v476: R<4>;
	let mut v478: R<4>;
	let mut v479: R<4>;
	let mut v483: R<4>;
	let mut v484: R<4>;
	let mut v485: R<4>;
	let mut v486: R<4>;
	let mut v490: R<4>;
	let mut v491: R<4>;
	let mut v492: R<4>;
	let mut v495: R<4>;
	let mut v496: R<4>;
	let mut v249: R<4>;
	let mut v252: R<4>;
	let mut v335: R<4>;
	let mut v339: R<4>;
	let mut v340: R<4>;
	let mut v344: R<4>;
	let mut v345: R<4>;
	let mut v346: R<4>;
	let mut v349: R<4>;
	let mut v353: R<4>;
	let mut v358: R<4>;
	let mut v363: R<4>;
	let mut v368: R<4>;
	let mut v372: R<4>;
	let mut v419: R<4>;
	let mut v374: R<4>;
	let mut v378: R<4>;
	let mut v383: R<4>;
	let mut v388: R<4>;
	let mut v393: R<4>;
	let mut v398: R<4>;
	let mut v403: R<4>;
	let mut v408: R<4>;
	let mut v413: R<4>;
	let mut v417: R<4>;
	let mut v498: R<4>;
	let mut v256: R<4>;
	let mut v259: R<4>;
	let mut v420: R<4>;
	let mut v421: R<4>;
	let mut v422: R<4>;
	let mut v424: R<4>;
	let mut v425: R<4>;
	let mut v426: R<4>;
	let mut v427: R<4>;
	let mut v431: R<4>;
	let mut v433: R<4>;
	let mut v434: R<4>;
	let mut v435: bool;
	let mut v440: R<8>;
	let mut v442: R<4>;
	let mut v443: R<4>;
	let mut v444: R<4>;
	let mut v445: R<4>;
	let mut v450: R<4>;
	let mut v456: R<4>;
	let mut v459: R<4>;
	let mut v263: R<4>;
	let mut v266: R<4>;
	let mut v462: R<4>;
	let mut v466: R<4>;
	let mut v469: R<4>;
	let mut v471: u32;
	let mut v270: R<4>;
	let mut v273: R<4>;
	let mut v275: R<4>;
	let mut v277: R<4>;
	let mut v279: R<4>;
	let mut v281: R<4>;
	'b5: {
		v19 = R([vdupq_n_u32(u32::MAX); 4]);
		v20 = (*cx.argv.add(0) as u64);
		v21 = (*cx.argv.add(1) as *const u64).read_unaligned();
		v22 = (*cx.argv.add(2) as *const u64).read_unaligned();
		v23 = (*cx.argv.add(3) as *const u64).read_unaligned();
		v24 = (*cx.argv.add(4) as *const u64).read_unaligned();
		v25 = (*cx.argv.add(5) as *const u64).read_unaligned();
		v26 = (*cx.argv.add(6) as *const u64).read_unaligned();
		v27 = (*cx.argv.add(7) as *const u64).read_unaligned();
		v28 = (*cx.argv.add(8) as *const u64).read_unaligned();
		v29 = (*cx.argv.add(9) as *const u64).read_unaligned();
		v30 = (*cx.argv.add(10) as *const u64).read_unaligned();
		v31 = (*cx.argv.add(11) as *const u64).read_unaligned();
		v32 = (*cx.argv.add(12) as *const u64).read_unaligned();
		v33 = (*cx.argv.add(13) as *const u64).read_unaligned();
		v34 = (*cx.argv.add(14) as *const u64).read_unaligned();
		v35 = (*cx.argv.add(15) as *const u32).read_unaligned();
		v42 = R([vdupq_n_u32(0); 4]);
		v65 = (((v20 as u64)) as *const u32).read_unaligned();
		v67 = (((v20.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
		v69 = (((v20.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
		v71 = (((v20.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
		v73 = (((v20.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
		if ((v34 != 0)) {
			v76 = (if (0u32 as usize) < 3 { cx.l.group[(0u32 as usize)] } else { 0 }) as u32;
			v80 = (((v34.wrapping_add((((v35 as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			if ((v76 >= v80)) {
				return 4294967295;
			} else {
				v85 = (if (1u32 as usize) < 3 { cx.l.group[(1u32 as usize)] } else { 0 }) as u32;
				v90 = (((v34.wrapping_add((((v35.wrapping_add(1u32) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
				if ((v85 >= v90)) {
					return 4294967295;
				} else {
					v94 = (if (2u32 as usize) < 3 { cx.l.group[(2u32 as usize)] } else { 0 }) as u32;
					v99 = (((v34.wrapping_add((((v35.wrapping_add(2u32) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
					if ((v94 >= v99)) {
						return 4294967295;
					} else {
						break 'b5;
					}
				}
			}
		} else {
			break 'b5;
		}
	}
	'b14: {
		v104 = (if (0u32 as usize) < 3 { cx.l.group[(0u32 as usize)] } else { 0 }) as u32;
		v105 = iota(cx.lid0);
		v106 = (if (0u32 as usize) < 3 { cx.l.block[(0u32 as usize)] } else { 1 }) as u32;
		v107 = and_r(v105, splat(0xffff));
		v110 = ((((v106 as u16)) as u32)).checked_div(v73).unwrap_or(0);
		v111 = v107;
		v112 = { let w0 = words4(v111); let w1 = words4(splat(v110 as u32)); regs4({ let mut _o = [0u32; 16]; let mut j = 0usize; while j < 16 { _o[j] = ((((w0[j] as u32)).checked_rem(((w1[j] as u32))).unwrap_or(0)) as u32); j += 1; } _o }) };
		v113 = { let w0 = words4(v111); let w1 = words4(splat(v110 as u32)); regs4({ let mut _o = [0u32; 16]; let mut j = 0usize; while j < 16 { _o[j] = ((((w0[j] as u32)).checked_div(((w1[j] as u32))).unwrap_or(0)) as u32); j += 1; } _o }) };
		v115 = add_r(splat(v104.wrapping_mul(v110) as u32), v112);
		v116 = v65.checked_div(v67).unwrap_or(0);
		v117 = { let w0 = words4(v115); let w1 = words4(splat(v116 as u32)); regs4({ let mut _o = [0u32; 16]; let mut j = 0usize; while j < 16 { _o[j] = ((((w0[j] as u32)).checked_div(((w1[j] as u32))).unwrap_or(0)) as u32); j += 1; } _o }) };
		v119 = sub_r(v115, mul_r(v117, splat(v116 as u32)));
		v121 = add_r(mul_r(v119, splat(v67 as u32)), v117);
		v123 = (((v21.wrapping_add(28u64) as u64)) as *const u32).read_unaligned();
		v124 = clt_r(v115, splat(v65 as u32));
		v126 = and_r(v124, clt_r(v119, splat(v123 as u32)));
		v127 = v126;
		v128 = any(&v127);
		if v128 {
			'b15: {
				v130 = (v69 <= 8u32);
				if ((0u32 < v69)) {
					v139 = ifea9fe0be2ea660a(cx, fp.wrapping_add(27648), v127[0], v127[1], v127[2], v127[3], v21.wrapping_add(0u64), v119[0], v119[1], v119[2], v119[3]);
					v142 = v139;
					break 'b15;
				} else {
					v142 = splat(0u32 as u32);
					break 'b15;
				}
			}
			'b21: {
				if ((1u32 < v69)) {
					v146 = ifea9fe0be2ea660a(cx, fp.wrapping_add(27648), v127[0], v127[1], v127[2], v127[3], v21.wrapping_add(32u64), v119[0], v119[1], v119[2], v119[3]);
					v149 = v146;
					break 'b21;
				} else {
					v149 = splat(0u32 as u32);
					break 'b21;
				}
			}
			'b24: {
				if ((2u32 < v69)) {
					v153 = ifea9fe0be2ea660a(cx, fp.wrapping_add(27648), v127[0], v127[1], v127[2], v127[3], v21.wrapping_add(64u64), v119[0], v119[1], v119[2], v119[3]);
					v156 = v153;
					break 'b24;
				} else {
					v156 = splat(0u32 as u32);
					break 'b24;
				}
			}
			'b27: {
				if ((3u32 < v69)) {
					v160 = ifea9fe0be2ea660a(cx, fp.wrapping_add(27648), v127[0], v127[1], v127[2], v127[3], v21.wrapping_add(96u64), v119[0], v119[1], v119[2], v119[3]);
					v163 = v160;
					break 'b27;
				} else {
					v163 = splat(0u32 as u32);
					break 'b27;
				}
			}
			'b30: {
				if ((4u32 < v69)) {
					v167 = ifea9fe0be2ea660a(cx, fp.wrapping_add(27648), v127[0], v127[1], v127[2], v127[3], v21.wrapping_add(128u64), v119[0], v119[1], v119[2], v119[3]);
					v170 = v167;
					break 'b30;
				} else {
					v170 = splat(0u32 as u32);
					break 'b30;
				}
			}
			'b33: {
				if ((5u32 < v69)) {
					v174 = ifea9fe0be2ea660a(cx, fp.wrapping_add(27648), v127[0], v127[1], v127[2], v127[3], v21.wrapping_add(160u64), v119[0], v119[1], v119[2], v119[3]);
					v177 = v174;
					break 'b33;
				} else {
					v177 = splat(0u32 as u32);
					break 'b33;
				}
			}
			'b36: {
				if ((6u32 < v69)) {
					v181 = ifea9fe0be2ea660a(cx, fp.wrapping_add(27648), v127[0], v127[1], v127[2], v127[3], v21.wrapping_add(192u64), v119[0], v119[1], v119[2], v119[3]);
					v184 = v181;
					break 'b36;
				} else {
					v184 = splat(0u32 as u32);
					break 'b36;
				}
			}
			'b39: {
				if ((7u32 < v69)) {
					v188 = ifea9fe0be2ea660a(cx, fp.wrapping_add(27648), v127[0], v127[1], v127[2], v127[3], v21.wrapping_add(224u64), v119[0], v119[1], v119[2], v119[3]);
					v191 = v188;
					break 'b39;
				} else {
					v191 = splat(0u32 as u32);
					break 'b39;
				}
			}
			'b44: {
				v193 = orr_r(v142, ({ let mut _o = [Z; 4]; let mut r = 0usize; while r < 4 { _o[r] = vshlq_u32(v149.0[r], vdupq_n_s32((((16u32 as u32) % 32) as i32))); r += 1; } R(_o) }));
				v195 = orr_r(v156, ({ let mut _o = [Z; 4]; let mut r = 0usize; while r < 4 { _o[r] = vshlq_u32(v163.0[r], vdupq_n_s32((((16u32 as u32) % 32) as i32))); r += 1; } R(_o) }));
				v197 = orr_r(v170, ({ let mut _o = [Z; 4]; let mut r = 0usize; while r < 4 { _o[r] = vshlq_u32(v177.0[r], vdupq_n_s32((((16u32 as u32) % 32) as i32))); r += 1; } R(_o) }));
				v199 = orr_r(v184, ({ let mut _o = [Z; 4]; let mut r = 0usize; while r < 4 { _o[r] = vshlq_u32(v191.0[r], vdupq_n_s32((((16u32 as u32) % 32) as i32))); r += 1; } R(_o) }));
				if ((!v130)) {
					'b45: {
						if ((8u32 < v69)) {
							v221 = ifea9fe0be2ea660a(cx, fp.wrapping_add(27648), v127[0], v127[1], v127[2], v127[3], v21.wrapping_add(256u64), v119[0], v119[1], v119[2], v119[3]);
							v224 = v221;
							break 'b45;
						} else {
							v224 = splat(0u32 as u32);
							break 'b45;
						}
					}
					'b51: {
						if ((9u32 < v69)) {
							v228 = ifea9fe0be2ea660a(cx, fp.wrapping_add(27648), v127[0], v127[1], v127[2], v127[3], v21.wrapping_add(288u64), v119[0], v119[1], v119[2], v119[3]);
							v231 = v228;
							break 'b51;
						} else {
							v231 = splat(0u32 as u32);
							break 'b51;
						}
					}
					'b57: {
						if ((10u32 < v69)) {
							v235 = ifea9fe0be2ea660a(cx, fp.wrapping_add(27648), v127[0], v127[1], v127[2], v127[3], v21.wrapping_add(320u64), v119[0], v119[1], v119[2], v119[3]);
							v238 = v235;
							break 'b57;
						} else {
							v238 = splat(0u32 as u32);
							break 'b57;
						}
					}
					'b65: {
						if ((11u32 < v69)) {
							v242 = ifea9fe0be2ea660a(cx, fp.wrapping_add(27648), v127[0], v127[1], v127[2], v127[3], v21.wrapping_add(352u64), v119[0], v119[1], v119[2], v119[3]);
							v245 = v242;
							break 'b65;
						} else {
							v245 = splat(0u32 as u32);
							break 'b65;
						}
					}
					'b74: {
						if ((12u32 < v69)) {
							v249 = ifea9fe0be2ea660a(cx, fp.wrapping_add(27648), v127[0], v127[1], v127[2], v127[3], v21.wrapping_add(384u64), v119[0], v119[1], v119[2], v119[3]);
							v252 = v249;
							break 'b74;
						} else {
							v252 = splat(0u32 as u32);
							break 'b74;
						}
					}
					'b82: {
						if ((13u32 < v69)) {
							v256 = ifea9fe0be2ea660a(cx, fp.wrapping_add(27648), v127[0], v127[1], v127[2], v127[3], v21.wrapping_add(416u64), v119[0], v119[1], v119[2], v119[3]);
							v259 = v256;
							break 'b82;
						} else {
							v259 = splat(0u32 as u32);
							break 'b82;
						}
					}
					'b88: {
						if ((14u32 < v69)) {
							v263 = ifea9fe0be2ea660a(cx, fp.wrapping_add(27648), v127[0], v127[1], v127[2], v127[3], v21.wrapping_add(448u64), v119[0], v119[1], v119[2], v119[3]);
							v266 = v263;
							break 'b88;
						} else {
							v266 = splat(0u32 as u32);
							break 'b88;
						}
					}
					'b93: {
						if ((15u32 < v69)) {
							v270 = ifea9fe0be2ea660a(cx, fp.wrapping_add(27648), v127[0], v127[1], v127[2], v127[3], v21.wrapping_add(480u64), v119[0], v119[1], v119[2], v119[3]);
							v273 = v270;
							break 'b93;
						} else {
							v273 = splat(0u32 as u32);
							break 'b93;
						}
					}
					v275 = orr_r(v224, ({ let mut _o = [Z; 4]; let mut r = 0usize; while r < 4 { _o[r] = vshlq_u32(v231.0[r], vdupq_n_s32((((16u32 as u32) % 32) as i32))); r += 1; } R(_o) }));
					v277 = orr_r(v238, ({ let mut _o = [Z; 4]; let mut r = 0usize; while r < 4 { _o[r] = vshlq_u32(v245.0[r], vdupq_n_s32((((16u32 as u32) % 32) as i32))); r += 1; } R(_o) }));
					v279 = orr_r(v252, ({ let mut _o = [Z; 4]; let mut r = 0usize; while r < 4 { _o[r] = vshlq_u32(v259.0[r], vdupq_n_s32((((16u32 as u32) % 32) as i32))); r += 1; } R(_o) }));
					v281 = orr_r(v266, ({ let mut _o = [Z; 4]; let mut r = 0usize; while r < 4 { _o[r] = vshlq_u32(v273.0[r], vdupq_n_s32((((16u32 as u32) % 32) as i32))); r += 1; } R(_o) }));
					(v205, v206, v207, v208) = (v275, v277, v279, v281);
					break 'b44;
				} else {
					(v205, v206, v207, v208) = (splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32));
					break 'b44;
				}
			}
			v209 = add_r(v117, splat(1u32 as u32));
			v213 = ld_u32((0u64.wrapping_add((v28 as u64))) as *const u8, ix_on(v127, v209), 4);
			v217 = ld_u32((0u64.wrapping_add((v28 as u64))) as *const u8, ix_on(v127, v117), 4);
			v218 = add_r(v217, v113);
			(v283, v284, v285, v286, v287) = (v127, v218, v42, splat(f32::from_bits(0u32).to_bits()), splat(f32::from_bits(0u32).to_bits()));
			'l46: loop {
				v288 = any(&v283);
				if v288 {
					v291 = clt_r(v284, v213);
					v292 = and_r(v283, v291);
					v293 = any(&v292);
					if v293 {
						v297 = mul64(cat_w(v284, R([vdupq_n_u32(0); 4])), splat64(4u64 as u64));
						v299 = ld_u32((0u64.wrapping_add((v29 as u64))) as *const u8, ix_on(v292, v284), 4);
						v300 = v299;
						(v303, v304, v305) = (v292, 0u32, v300);
						'l56: loop {
							'b64: {
								v306 = any(&v303);
								if v306 {
									'b66: {
										v320 = (v304 < v71);
										if v320 {
											v325 = bsl_r(v303, ({ let mut _o = [Z; 4]; let mut r = 0usize; while r < 4 { _o[r] = vcgeq_s32(vreinterpretq_s32_u32(v305.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r])); r += 1; } R(_o) }), splat(if v320 { u32::MAX } else { 0 }));
											v328 = v325;
											break 'b66;
										} else {
											v328 = splat(if v320 { u32::MAX } else { 0 });
											break 'b66;
										}
									}
									v329 = v328;
									v330 = and_r(v303, v329);
									v331 = any(&v330);
									if v331 {
										'b81: {
											v335 = { let mut _o = [Z; 4]; let mut r = 0usize; while r < 4 { _o[r] = vshlq_u32(v305.0[r], vdupq_n_s32((((2u32 as u32) % 32) as i32))); r += 1; } R(_o) };
											v339 = ld_u32((0u64.wrapping_add((v26 as u64))) as *const u8, ix_on(v330, v335), 4);
											v340 = add_r(v335, splat(1u32 as u32));
											v344 = ld_u32((0u64.wrapping_add((v26 as u64))) as *const u8, ix_on(v330, v340), 4);
											v345 = and_r(v339, splat(65535u32 as u32));
											v346 = { let mut _o = [Z; 4]; let mut r = 0usize; while r < 4 { _o[r] = vshlq_u32(v339.0[r], vdupq_n_s32(-(((24u32 as u32) % 32) as i32))); r += 1; } R(_o) };
											if v130 {
												v349 = { let mut _o = [Z; 4]; let mut r = 0usize; while r < 4 { _o[r] = vshlq_u32(v345.0[r], vdupq_n_s32(-(((1u32 as u32) % 32) as i32))); r += 1; } R(_o) };
												v353 = and_r(sub_r(R([vdupq_n_u32(0); 4]), and_r(ceq_r(v349, splat(0u32 as u32)), splat(1))), v193);
												v358 = orr_r(v353, and_r(sub_r(R([vdupq_n_u32(0); 4]), and_r(ceq_r(v349, splat(1u32 as u32)), splat(1))), v195));
												v363 = orr_r(v358, and_r(sub_r(R([vdupq_n_u32(0); 4]), and_r(ceq_r(v349, splat(2u32 as u32)), splat(1))), v197));
												v368 = orr_r(v363, and_r(sub_r(R([vdupq_n_u32(0); 4]), and_r(ceq_r(v349, splat(3u32 as u32)), splat(1))), v199));
												v372 = and_r(({ let mut _o = [Z; 4]; let mut r = 0usize; while r < 4 { _o[r] = vshlq_u32(v368.0[r], vnegq_s32(vreinterpretq_s32_u32(vandq_u32(({ let mut _o = [Z; 4]; let mut r = 0usize; while r < 4 { _o[r] = vshlq_u32(and_r(v345, splat(1u32 as u32)).0[r], vdupq_n_s32((((4u32 as u32) % 32) as i32))); r += 1; } R(_o) }).0[r], vdupq_n_u32(31))))); r += 1; } R(_o) }), splat(65535u32 as u32));
												v419 = v372;
												break 'b81;
											} else {
												v374 = { let mut _o = [Z; 4]; let mut r = 0usize; while r < 4 { _o[r] = vshlq_u32(v345.0[r], vdupq_n_s32(-(((1u32 as u32) % 32) as i32))); r += 1; } R(_o) };
												v378 = and_r(sub_r(R([vdupq_n_u32(0); 4]), and_r(ceq_r(v374, splat(0u32 as u32)), splat(1))), v193);
												v383 = orr_r(v378, and_r(sub_r(R([vdupq_n_u32(0); 4]), and_r(ceq_r(v374, splat(1u32 as u32)), splat(1))), v195));
												v388 = orr_r(v383, and_r(sub_r(R([vdupq_n_u32(0); 4]), and_r(ceq_r(v374, splat(2u32 as u32)), splat(1))), v197));
												v393 = orr_r(v388, and_r(sub_r(R([vdupq_n_u32(0); 4]), and_r(ceq_r(v374, splat(3u32 as u32)), splat(1))), v199));
												v398 = orr_r(v393, and_r(sub_r(R([vdupq_n_u32(0); 4]), and_r(ceq_r(v374, splat(4u32 as u32)), splat(1))), v205));
												v403 = orr_r(v398, and_r(sub_r(R([vdupq_n_u32(0); 4]), and_r(ceq_r(v374, splat(5u32 as u32)), splat(1))), v206));
												v408 = orr_r(v403, and_r(sub_r(R([vdupq_n_u32(0); 4]), and_r(ceq_r(v374, splat(6u32 as u32)), splat(1))), v207));
												v413 = orr_r(v408, and_r(sub_r(R([vdupq_n_u32(0); 4]), and_r(ceq_r(v374, splat(7u32 as u32)), splat(1))), v208));
												v417 = and_r(({ let mut _o = [Z; 4]; let mut r = 0usize; while r < 4 { _o[r] = vshlq_u32(v413.0[r], vnegq_s32(vreinterpretq_s32_u32(vandq_u32(({ let mut _o = [Z; 4]; let mut r = 0usize; while r < 4 { _o[r] = vshlq_u32(and_r(v345, splat(1u32 as u32)).0[r], vdupq_n_s32((((4u32 as u32) % 32) as i32))); r += 1; } R(_o) }).0[r], vdupq_n_u32(31))))); r += 1; } R(_o) }), splat(65535u32 as u32));
												v419 = v417;
												break 'b81;
											}
										}
										'b87: {
											v420 = ceq_r(v346, splat(1u32 as u32));
											v421 = clt_r(v419, v344);
											v422 = and_r(v420, splat(1));
											v424 = and_r(v422, and_r(v421, splat(1)));
											v425 = ceq_r(v346, splat(0u32 as u32));
											v426 = ceq_r(v419, v344);
											v427 = and_r(v425, splat(1));
											v431 = cne_r(orr_r(v424, and_r(v427, and_r(v426, splat(1)))), R([vdupq_n_u32(0); 4]));
											v433 = ceq_r(v346, splat(2u32 as u32));
											v434 = and_r(v330, v433);
											v435 = any(&v434);
											if v435 {
												v440 = add64(splat64(v27 as u64), mul64(cat_w(mul_r(v344, splat(16u32 as u32)), R([vdupq_n_u32(0); 4])), splat64(4u64 as u64)));
												v442 = and_r(v419, splat(0xffff));
												v443 = clt_r(v442, splat(512u32 as u32));
												v444 = v443;
												v445 = and_r(v434, v444);
												v450 = lda_u32(add64(v440, mul64(cat_w(({ let mut _o = [Z; 4]; let mut r = 0usize; while r < 4 { _o[r] = vshlq_u32(v442.0[r], vdupq_n_s32(-(((5u32 as u32) % 32) as i32))); r += 1; } R(_o) }), R([vdupq_n_u32(0); 4])), splat64(4u64 as u64))), v445);
												v456 = bsl_r(v434, and_r(v443, cne_r(and_r(({ let mut _o = [Z; 4]; let mut r = 0usize; while r < 4 { _o[r] = vshlq_u32(v450.0[r], vnegq_s32(vreinterpretq_s32_u32(vandq_u32(and_r(v442, splat(31u32 as u32)).0[r], vdupq_n_u32(31))))); r += 1; } R(_o) }), splat(1u32 as u32)), splat(0u32 as u32))), v431);
												v459 = v456;
												break 'b87;
											} else {
												v459 = v431;
												break 'b87;
											}
										}
										v462 = add_r(v335, sub_r(splat(3u32 as u32), and_r(v459, splat(1))));
										v466 = ld_u32((0u64.wrapping_add((v26 as u64))) as *const u8, ix_on(v330, v462), 4);
										v469 = bsl_r(v330, v466, v305);
										if v331 {
											v471 = v304.wrapping_add(1u32);
											(v303, v304, v305) = (v330, v471, v469);
											continue 'l56;
										} else {
											v308 = v469;
											break 'b64;
										}
									} else {
										v308 = v305;
										break 'b64;
									}
								} else {
									v308 = v305;
									break 'b64;
								}
							}
							'b73: {
								v309 = v308;
								v311 = ({ let mut _o = [Z; 4]; let mut r = 0usize; while r < 4 { _o[r] = vcgeq_s32(vreinterpretq_s32_u32(v309.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r])); r += 1; } R(_o) });
								v312 = and_r(v292, v311);
								v313 = f32::from_bits(2143289344u32 as u32);
								v314 = bsl_r(v312, splat(v313.to_bits()), v286);
								v315 = bsl_r(v312, splat(v313.to_bits()), v287);
								v316 = orr_r(v285, v312);
								v317 = bic_r(v292, v316);
								v318 = any(&v317);
								if v318 {
									v476 = sub_r(R([vdupq_n_u32(0); 4]), add_r(v309, splat((1i64 as i32) as u32)));
									v478 = ld_u32((0u64.wrapping_add((v30 as u64))) as *const u8, ix_on(v317, v284), 4);
									v479 = mul_r(splat(2u32 as u32), v476);
									v483 = ld_u32((0u64.wrapping_add((v31 as u64))) as *const u8, ix_on(v317, v479), 4);
									v484 = { let mut _o = [Z; 4]; let mut r = 0usize; while r < 4 { _o[r] = vfmaq_f32_bits(v478.0[r], v483.0[r], v315.0[r]); r += 1; } R(_o) };
									v485 = bsl_r(v317, v484, v315);
									v486 = add_r(v479, splat(1u32 as u32));
									v490 = ld_u32((0u64.wrapping_add((v31 as u64))) as *const u8, ix_on(v317, v486), 4);
									v491 = { let mut _o = [Z; 4]; let mut r = 0usize; while r < 4 { _o[r] = vfmaq_f32_bits(v478.0[r], v490.0[r], v314.0[r]); r += 1; } R(_o) };
									v492 = bsl_r(v317, v491, v314);
									(v495, v496) = (v492, v485);
									break 'b73;
								} else {
									(v495, v496) = (v314, v315);
									break 'b73;
								}
							}
							if v318 {
								v498 = add_r(v284, splat(v73 as u32));
								(v283, v284, v285, v286, v287) = (v317, v498, v316, v495, v496);
								continue 'l46;
							} else {
								(v134, v135) = (v496, v495);
								break 'b14;
							}
						}
					} else {
						(v134, v135) = (v287, v286);
						break 'b14;
					}
				} else {
					(v134, v135) = (v287, v286);
					break 'b14;
				}
			}
		} else {
			(v134, v135) = (splat(f32::from_bits(0u32).to_bits()), splat(f32::from_bits(0u32).to_bits()));
			break 'b14;
		}
	}
	'b20: {
		if ((v73 != 1u32)) {
			v502 = mul_r(splat((2i64 as i32) as u32), v107);
			staf_u32(add64(splat64(v33 as u64), mul64(sx64(v502), splat64(4u64 as u64))), v134);
			staf_u32(add64(splat64(v33 as u64), mul64(sx64(add_r(v502, splat((1i64 as i32) as u32))), splat64(4u64 as u64))), v135);
			break 'b20;
		} else {
			break 'b20;
		}
	}
	(st.add(576) as *mut u32).write_unaligned(v73);
	(st.add(592) as *mut u32).write_unaligned(v110);
	(st.add(608) as *mut R<4>).write_unaligned(v112);
	(st.add(672) as *mut R<4>).write_unaligned(v113);
	(st.add(736) as *mut R<4>).write_unaligned(v121);
	(st.add(800) as *mut R<4>).write_unaligned(v126);
	(st.add(864) as *mut R<4>).write_unaligned(v127);
	(st.add(928) as *mut bool).write_unaligned(v128);
	(st.add(944) as *mut R<4>).write_unaligned(v134);
	(st.add(1008) as *mut R<4>).write_unaligned(v135);
	return 1;
}

/// `rootWeightsBatchKernel`'s region 1 (Split(156, 0)) of a chunk of some lanes: the region it runs next.
#[inline(never)]
pub(super) unsafe fn i8319a3b93c9eb26c(cx: Cx, k: R<4>, st: *mut u8) -> u32 {
	let (fp, cx) = (cx.fp, &cx);
	let mut v1: R<4>;
	let mut v79: u64;
	let mut v58: R<4>;
	let mut v57: u32;
	let mut v7: u64;
	let mut v158: R<4>;
	let mut v159: R<4>;
	let mut v160: bool;
	let mut v164: u64;
	let mut v165: u64;
	v58 = iota(cx.lid0);
	v57 = (if (0u32 as usize) < 3 { cx.l.group[(0u32 as usize)] } else { 0 }) as u32;
	v7 = (*cx.argv.add(5) as *const u64).read_unaligned();
	v1 = (st.add(16) as *const R<4>).read_unaligned();
	v79 = (st.add(80) as *const u64).read_unaligned();
	v158 = ceq_r(v58, splat(0u32 as u32));
	v159 = and_r(v1, v158);
	v160 = any(&v159);
	if v160 {
		v164 = v7.wrapping_add((((v57 as u64)).wrapping_mul(12u64)));
		v165 = v79.wrapping_add(0u64);
		core::ptr::copy((v165 as u64) as *const u8, (v164 as u64) as *mut u8, 12);
		return 4294967295;
	} else {
		return 4294967295;
	}
}

