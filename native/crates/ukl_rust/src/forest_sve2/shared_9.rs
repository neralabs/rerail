//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, improper_ctypes_definitions, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use rerail_ukl_lanes::sve2::sve2::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::sve2::w8::*;
use super::shared::*;

/// `predictForest1LaneKernel`'s chunk of some lanes.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn iec30ff506ff60b9c(cx: Cx, k: R<2>) {
	let (fp, cx) = (cx.fp, &cx);
	let mut v17: R<2>;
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
	let mut v35: R<2>;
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
	let mut v101: R<2>;
	let mut v102: u32;
	let mut v103: R<2>;
	let mut v106: u32;
	let mut v108: R<2>;
	let mut v110: R<2>;
	let mut v111: R<2>;
	let mut v112: R<2>;
	let mut v113: bool;
	let mut v90: u32;
	let mut v95: u32;
	let mut v115: u32;
	let mut v116: R<2>;
	let mut v118: R<2>;
	let mut v120: R<2>;
	let mut v121: bool;
	let mut v122: bool;
	let mut v128: R<2>;
	let mut v129: R<2>;
	let mut v130: R<2>;
	let mut v131: R<2>;
	let mut v132: R<2>;
	let mut v133: R<2>;
	let mut v134: R<2>;
	let mut v135: R<2>;
	let mut v136: R<2>;
	let mut v137: R<2>;
	let mut v138: R<2>;
	let mut v156: u64;
	let mut v158: u32;
	let mut v160: R<2>;
	let mut v161: R<2>;
	let mut v164: R<2>;
	let mut v142: R<2>;
	let mut v143: R<2>;
	let mut v147: R<2>;
	let mut v148: R<2>;
	let mut v149: R<2>;
	let mut v150: R<2>;
	let mut v151: bool;
	let mut v450: R<2>;
	let mut v451: R<2>;
	let mut v452: R<2>;
	let mut v453: R<2>;
	let mut v454: R<2>;
	let mut v455: R<2>;
	let mut v456: R<2>;
	let mut v457: R<2>;
	let mut v458: R<2>;
	let mut v459: R<2>;
	let mut v460: R<2>;
	let mut v461: R<2>;
	let mut v462: R<2>;
	let mut v463: R<2>;
	let mut v446: R<2>;
	let mut v447: R<2>;
	let mut v170: u64;
	let mut v172: u32;
	let mut v174: R<2>;
	let mut v175: R<2>;
	let mut v178: R<2>;
	let mut v464: bool;
	let mut v448: bool;
	let mut v472: R<2>;
	let mut v474: R<2>;
	let mut v475: R<2>;
	let mut v476: bool;
	let mut v466: R<2>;
	let mut v467: R<2>;
	let mut v468: R<2>;
	let mut v1479: R<2>;
	let mut v1480: R<2>;
	let mut v1481: R<2>;
	let mut v1482: R<2>;
	let mut v1483: R<2>;
	let mut v1484: R<2>;
	let mut v1476: R<2>;
	let mut v1477: R<2>;
	let mut v184: u64;
	let mut v186: u32;
	let mut v188: R<2>;
	let mut v189: R<2>;
	let mut v192: R<2>;
	let mut v480: R<4>;
	let mut v482: R<2>;
	let mut v483: R<2>;
	let mut v485: R<4>;
	let mut v487: R<2>;
	let mut v488: R<2>;
	let mut v490: R<4>;
	let mut v492: R<2>;
	let mut v493: R<2>;
	let mut v495: R<4>;
	let mut v497: R<2>;
	let mut v500: R<2>;
	let mut v501: R<2>;
	let mut v502: R<2>;
	let mut v503: R<2>;
	let mut v504: R<2>;
	let mut v505: R<2>;
	let mut v506: R<2>;
	let mut v507: R<2>;
	let mut v508: R<2>;
	let mut v509: R<2>;
	let mut v469: R<2>;
	let mut v470: bool;
	let mut v1485: bool;
	let mut v510: bool;
	let mut v1303: R<2>;
	let mut v1304: R<2>;
	let mut v1305: bool;
	let mut v1488: R<2>;
	let mut v1489: R<2>;
	let mut v1490: bool;
	let mut v1731: R<2>;
	let mut v1736: R<2>;
	let mut v198: u64;
	let mut v200: u32;
	let mut v202: R<2>;
	let mut v203: R<2>;
	let mut v206: R<2>;
	let mut v523: bool;
	let mut v512: R<2>;
	let mut v513: R<2>;
	let mut v514: R<2>;
	let mut v515: R<2>;
	let mut v516: R<2>;
	let mut v517: R<2>;
	let mut v518: R<2>;
	let mut v519: R<2>;
	let mut v1310: R<2>;
	let mut v1311: R<2>;
	let mut v1312: R<2>;
	let mut v1313: R<2>;
	let mut v1314: R<2>;
	let mut v1315: R<2>;
	let mut v1494: R<4>;
	let mut v1496: R<2>;
	let mut v527: R<2>;
	let mut v530: R<2>;
	let mut v520: R<2>;
	let mut v822: R<2>;
	let mut v823: R<2>;
	let mut v824: R<2>;
	let mut v825: R<2>;
	let mut v1316: bool;
	let mut v1512: R<2>;
	let mut v1513: R<2>;
	let mut v212: u64;
	let mut v214: u32;
	let mut v216: R<2>;
	let mut v217: R<2>;
	let mut v220: R<2>;
	let mut v532: R<2>;
	let mut v534: R<2>;
	let mut v537: R<2>;
	let mut v538: R<2>;
	let mut v539: bool;
	let mut v826: bool;
	let mut v1319: R<2>;
	let mut v1320: R<2>;
	let mut v1321: bool;
	let mut v1499: R<2>;
	let mut v1500: R<2>;
	let mut v1501: R<2>;
	let mut v1502: R<2>;
	let mut v1503: i32;
	let mut v1514: R<2>;
	let mut v1515: bool;
	let mut v542: R<2>;
	let mut v544: R<4>;
	let mut v546: R<4>;
	let mut v547: u64;
	let mut v549: R<4>;
	let mut v550: R<2>;
	let mut v552: R<2>;
	let mut v553: R<2>;
	let mut v554: R<2>;
	let mut v556: R<2>;
	let mut v557: R<2>;
	let mut v558: R<2>;
	let mut v562: R<2>;
	let mut v564: R<2>;
	let mut v565: R<2>;
	let mut v566: R<2>;
	let mut v568: R<2>;
	let mut v569: R<2>;
	let mut v571: R<2>;
	let mut v576: R<2>;
	let mut v577: bool;
	let mut v831: R<2>;
	let mut v834: R<2>;
	let mut v835: R<2>;
	let mut v836: bool;
	let mut v828: R<2>;
	let mut v829: R<2>;
	let mut v1325: R<4>;
	let mut v1327: R<2>;
	let mut v1330: R<2>;
	let mut v1331: i32;
	let mut v1332: R<2>;
	let mut v1333: R<2>;
	let mut v1505: R<2>;
	let mut v1506: R<2>;
	let mut v1507: R<2>;
	let mut v1508: R<2>;
	let mut v1509: R<2>;
	let mut v1510: bool;
	let mut v1686: R<2>;
	let mut v1687: R<2>;
	let mut v1688: f32;
	let mut v1689: R<2>;
	let mut v1690: R<2>;
	let mut v1691: R<2>;
	let mut v1692: R<2>;
	let mut v1693: R<2>;
	let mut v1694: bool;
	let mut v1697: R<2>;
	let mut v1698: R<2>;
	let mut v1699: R<2>;
	let mut v226: u64;
	let mut v228: u32;
	let mut v230: R<2>;
	let mut v231: R<2>;
	let mut v234: R<2>;
	let mut v583: R<4>;
	let mut v585: R<2>;
	let mut v586: R<2>;
	let mut v587: R<2>;
	let mut v588: R<2>;
	let mut v593: R<2>;
	let mut v599: R<2>;
	let mut v602: R<2>;
	let mut v840: R<2>;
	let mut v842: R<4>;
	let mut v844: R<4>;
	let mut v845: u64;
	let mut v847: R<4>;
	let mut v848: R<2>;
	let mut v850: R<2>;
	let mut v851: R<2>;
	let mut v852: R<2>;
	let mut v854: R<2>;
	let mut v855: R<2>;
	let mut v856: R<2>;
	let mut v860: R<2>;
	let mut v862: R<2>;
	let mut v863: R<2>;
	let mut v864: R<2>;
	let mut v866: R<2>;
	let mut v867: R<2>;
	let mut v869: R<2>;
	let mut v874: R<2>;
	let mut v875: bool;
	let mut v915: R<2>;
	let mut v916: R<2>;
	let mut v917: R<2>;
	let mut v918: R<2>;
	let mut v1334: bool;
	let mut v1525: R<2>;
	let mut v1527: R<4>;
	let mut v1529: R<4>;
	let mut v1530: u64;
	let mut v1532: R<4>;
	let mut v1533: R<2>;
	let mut v1535: R<2>;
	let mut v1536: R<2>;
	let mut v1537: R<2>;
	let mut v1540: R<2>;
	let mut v1541: R<2>;
	let mut v1707: R<2>;
	let mut v1709: R<2>;
	let mut v1710: R<2>;
	let mut v1714: R<4>;
	let mut v1717: R<2>;
	let mut v1718: R<2>;
	let mut v1719: R<2>;
	let mut v1723: R<2>;
	let mut v1724: R<2>;
	let mut v1725: R<2>;
	let mut v1700: R<2>;
	let mut v1701: R<2>;
	let mut v1702: bool;
	let mut v603: R<2>;
	let mut v604: R<2>;
	let mut v605: R<2>;
	let mut v610: R<2>;
	let mut v612: R<2>;
	let mut v614: R<4>;
	let mut v616: R<4>;
	let mut v618: R<4>;
	let mut v619: R<2>;
	let mut v621: R<2>;
	let mut v622: R<2>;
	let mut v623: R<2>;
	let mut v625: R<2>;
	let mut v626: R<2>;
	let mut v627: R<2>;
	let mut v631: R<2>;
	let mut v633: R<2>;
	let mut v634: R<2>;
	let mut v635: R<2>;
	let mut v637: R<2>;
	let mut v638: R<2>;
	let mut v640: R<2>;
	let mut v645: R<2>;
	let mut v646: bool;
	let mut v881: R<4>;
	let mut v883: R<2>;
	let mut v884: R<2>;
	let mut v885: R<2>;
	let mut v886: R<2>;
	let mut v891: R<2>;
	let mut v897: R<2>;
	let mut v900: R<2>;
	let mut v919: bool;
	let mut v1350: u32;
	let mut v1351: bool;
	let mut v1336: R<2>;
	let mut v1337: R<2>;
	let mut v1543: R<2>;
	let mut v1547: R<2>;
	let mut v1552: R<2>;
	let mut v1557: R<2>;
	let mut v1562: R<2>;
	let mut v1566: R<2>;
	let mut v1569: R<2>;
	let mut v1728: R<2>;
	let mut v240: u64;
	let mut v242: u32;
	let mut v244: R<2>;
	let mut v245: R<2>;
	let mut v248: R<2>;
	let mut v651: R<4>;
	let mut v653: R<2>;
	let mut v654: R<2>;
	let mut v655: R<2>;
	let mut v656: R<2>;
	let mut v661: R<2>;
	let mut v667: R<2>;
	let mut v670: R<2>;
	let mut v901: R<2>;
	let mut v902: R<2>;
	let mut v903: R<2>;
	let mut v908: R<2>;
	let mut v909: R<2>;
	let mut v910: bool;
	let mut v924: R<2>;
	let mut v927: R<2>;
	let mut v928: R<2>;
	let mut v929: bool;
	let mut v921: R<2>;
	let mut v922: R<2>;
	let mut v1355: R<2>;
	let mut v1358: R<2>;
	let mut v1338: R<2>;
	let mut v1340: R<2>;
	let mut v1341: R<2>;
	let mut v1342: f32;
	let mut v1343: R<2>;
	let mut v1344: R<2>;
	let mut v1345: R<2>;
	let mut v1346: R<2>;
	let mut v1347: R<2>;
	let mut v1348: bool;
	let mut v1571: R<2>;
	let mut v1572: R<2>;
	let mut v1573: R<2>;
	let mut v1575: R<2>;
	let mut v1576: bool;
	let mut v1578: R<2>;
	let mut v1582: R<2>;
	let mut v1587: R<2>;
	let mut v1592: R<2>;
	let mut v1597: R<2>;
	let mut v1602: R<2>;
	let mut v1607: R<2>;
	let mut v1612: R<2>;
	let mut v1617: R<2>;
	let mut v1621: R<2>;
	let mut v1626: R<4>;
	let mut v1630: R<2>;
	let mut v1631: R<2>;
	let mut v1676: i32;
	let mut v671: R<2>;
	let mut v672: R<2>;
	let mut v673: R<2>;
	let mut v678: R<2>;
	let mut v680: R<2>;
	let mut v682: R<4>;
	let mut v684: R<4>;
	let mut v686: R<4>;
	let mut v687: R<2>;
	let mut v689: R<2>;
	let mut v690: R<2>;
	let mut v691: R<2>;
	let mut v693: R<2>;
	let mut v694: R<2>;
	let mut v695: R<2>;
	let mut v699: R<2>;
	let mut v701: R<2>;
	let mut v702: R<2>;
	let mut v703: R<2>;
	let mut v705: R<2>;
	let mut v706: R<2>;
	let mut v708: R<2>;
	let mut v713: R<2>;
	let mut v714: bool;
	let mut v912: R<2>;
	let mut v933: R<2>;
	let mut v935: R<4>;
	let mut v937: R<4>;
	let mut v938: u64;
	let mut v940: R<4>;
	let mut v941: R<2>;
	let mut v943: R<2>;
	let mut v944: R<2>;
	let mut v945: R<2>;
	let mut v947: R<2>;
	let mut v948: R<2>;
	let mut v949: R<2>;
	let mut v953: R<2>;
	let mut v955: R<2>;
	let mut v956: R<2>;
	let mut v957: R<2>;
	let mut v959: R<2>;
	let mut v960: R<2>;
	let mut v962: R<2>;
	let mut v967: R<2>;
	let mut v968: bool;
	let mut v1008: R<2>;
	let mut v1009: R<2>;
	let mut v1010: R<2>;
	let mut v1011: R<2>;
	let mut v1359: R<2>;
	let mut v1360: R<2>;
	let mut v1361: bool;
	let mut v1443: R<2>;
	let mut v1445: R<2>;
	let mut v1446: R<2>;
	let mut v1450: R<4>;
	let mut v1453: R<2>;
	let mut v1454: R<2>;
	let mut v1455: R<2>;
	let mut v1459: R<2>;
	let mut v1460: R<2>;
	let mut v1461: R<2>;
	let mut v1464: R<2>;
	let mut v1465: R<2>;
	let mut v1634: R<2>;
	let mut v1635: R<2>;
	let mut v1636: R<2>;
	let mut v1638: R<2>;
	let mut v1639: bool;
	let mut v1642: R<2>;
	let mut v254: u64;
	let mut v256: u32;
	let mut v258: R<2>;
	let mut v259: R<2>;
	let mut v262: R<2>;
	let mut v719: R<4>;
	let mut v721: R<2>;
	let mut v722: R<2>;
	let mut v723: R<2>;
	let mut v724: R<2>;
	let mut v729: R<2>;
	let mut v735: R<2>;
	let mut v738: R<2>;
	let mut v974: R<4>;
	let mut v976: R<2>;
	let mut v977: R<2>;
	let mut v978: R<2>;
	let mut v979: R<2>;
	let mut v984: R<2>;
	let mut v990: R<2>;
	let mut v993: R<2>;
	let mut v1012: bool;
	let mut v1364: R<2>;
	let mut v1366: R<4>;
	let mut v1368: R<4>;
	let mut v1369: u64;
	let mut v1371: R<4>;
	let mut v1372: R<2>;
	let mut v1374: R<2>;
	let mut v1375: R<2>;
	let mut v1376: R<2>;
	let mut v1378: R<2>;
	let mut v1379: R<2>;
	let mut v1380: R<2>;
	let mut v1384: R<2>;
	let mut v1386: R<2>;
	let mut v1387: R<2>;
	let mut v1388: R<2>;
	let mut v1390: R<2>;
	let mut v1391: R<2>;
	let mut v1393: R<2>;
	let mut v1398: R<2>;
	let mut v1399: bool;
	let mut v1466: R<2>;
	let mut v1467: R<2>;
	let mut v1468: bool;
	let mut v1655: R<4>;
	let mut v1657: R<2>;
	let mut v1658: R<2>;
	let mut v1659: R<2>;
	let mut v1660: R<2>;
	let mut v1665: R<2>;
	let mut v1671: R<2>;
	let mut v1643: R<2>;
	let mut v1644: R<2>;
	let mut v1645: R<2>;
	let mut v1650: R<2>;
	let mut v739: R<2>;
	let mut v740: R<2>;
	let mut v741: R<2>;
	let mut v746: R<2>;
	let mut v748: R<2>;
	let mut v750: R<4>;
	let mut v752: R<4>;
	let mut v754: R<4>;
	let mut v755: R<2>;
	let mut v757: R<2>;
	let mut v758: R<2>;
	let mut v759: R<2>;
	let mut v761: R<2>;
	let mut v762: R<2>;
	let mut v763: R<2>;
	let mut v767: R<2>;
	let mut v769: R<2>;
	let mut v770: R<2>;
	let mut v771: R<2>;
	let mut v773: R<2>;
	let mut v774: R<2>;
	let mut v776: R<2>;
	let mut v781: R<2>;
	let mut v782: bool;
	let mut v994: R<2>;
	let mut v995: R<2>;
	let mut v996: R<2>;
	let mut v1001: R<2>;
	let mut v1002: R<2>;
	let mut v1003: bool;
	let mut v1017: R<2>;
	let mut v1020: R<2>;
	let mut v1021: R<2>;
	let mut v1022: bool;
	let mut v1014: R<2>;
	let mut v1015: R<2>;
	let mut v1405: R<4>;
	let mut v1407: R<2>;
	let mut v1408: R<2>;
	let mut v1409: R<2>;
	let mut v1410: R<2>;
	let mut v1415: R<2>;
	let mut v1421: R<2>;
	let mut v1424: R<2>;
	let mut v1471: R<2>;
	let mut v272: R<2>;
	let mut v275: R<2>;
	let mut v787: R<4>;
	let mut v789: R<2>;
	let mut v790: R<2>;
	let mut v791: R<2>;
	let mut v792: R<2>;
	let mut v797: R<2>;
	let mut v803: R<2>;
	let mut v806: R<2>;
	let mut v1005: R<2>;
	let mut v1026: R<2>;
	let mut v1028: R<4>;
	let mut v1030: R<4>;
	let mut v1031: u64;
	let mut v1033: R<4>;
	let mut v1034: R<2>;
	let mut v1036: R<2>;
	let mut v1037: R<2>;
	let mut v1038: R<2>;
	let mut v1040: R<2>;
	let mut v1041: R<2>;
	let mut v1042: R<2>;
	let mut v1046: R<2>;
	let mut v1048: R<2>;
	let mut v1049: R<2>;
	let mut v1050: R<2>;
	let mut v1052: R<2>;
	let mut v1053: R<2>;
	let mut v1055: R<2>;
	let mut v1060: R<2>;
	let mut v1061: bool;
	let mut v1101: R<2>;
	let mut v1102: R<2>;
	let mut v1103: R<2>;
	let mut v1104: R<2>;
	let mut v1425: R<2>;
	let mut v1426: R<2>;
	let mut v1427: R<2>;
	let mut v1432: R<2>;
	let mut v1433: R<2>;
	let mut v1434: bool;
	let mut v276: R<2>;
	let mut v277: R<2>;
	let mut v278: R<2>;
	let mut v279: bool;
	let mut v807: R<2>;
	let mut v808: R<2>;
	let mut v809: R<2>;
	let mut v814: R<2>;
	let mut v815: R<2>;
	let mut v816: bool;
	let mut v1067: R<4>;
	let mut v1069: R<2>;
	let mut v1070: R<2>;
	let mut v1071: R<2>;
	let mut v1072: R<2>;
	let mut v1077: R<2>;
	let mut v1083: R<2>;
	let mut v1086: R<2>;
	let mut v1105: bool;
	let mut v1437: i32;
	let mut v281: R<2>;
	let mut v283: R<2>;
	let mut v285: R<2>;
	let mut v288: R<2>;
	let mut v290: R<2>;
	let mut v292: R<2>;
	let mut v295: R<2>;
	let mut v298: R<2>;
	let mut v299: R<2>;
	let mut v300: R<2>;
	let mut v819: R<2>;
	let mut v1087: R<2>;
	let mut v1088: R<2>;
	let mut v1089: R<2>;
	let mut v1094: R<2>;
	let mut v1095: R<2>;
	let mut v1096: bool;
	let mut v1127: R<2>;
	let mut v1130: R<2>;
	let mut v1131: R<2>;
	let mut v1132: bool;
	let mut v1107: R<2>;
	let mut v1108: R<2>;
	let mut v301: bool;
	let mut v1098: R<2>;
	let mut v1136: R<2>;
	let mut v1138: R<4>;
	let mut v1140: R<4>;
	let mut v1141: u64;
	let mut v1143: R<4>;
	let mut v1144: R<2>;
	let mut v1146: R<2>;
	let mut v1147: R<2>;
	let mut v1148: R<2>;
	let mut v1150: R<2>;
	let mut v1151: R<2>;
	let mut v1152: R<2>;
	let mut v1156: R<2>;
	let mut v1158: R<2>;
	let mut v1159: R<2>;
	let mut v1160: R<2>;
	let mut v1162: R<2>;
	let mut v1163: R<2>;
	let mut v1165: R<2>;
	let mut v1170: R<2>;
	let mut v1171: bool;
	let mut v1109: R<2>;
	let mut v1111: R<2>;
	let mut v1113: R<2>;
	let mut v1116: R<2>;
	let mut v1117: R<2>;
	let mut v1118: f32;
	let mut v1119: R<2>;
	let mut v1120: R<2>;
	let mut v1121: R<2>;
	let mut v1122: R<2>;
	let mut v1123: R<2>;
	let mut v1124: R<2>;
	let mut v1125: bool;
	let mut v305: R<2>;
	let mut v308: R<2>;
	let mut v311: R<2>;
	let mut v314: R<2>;
	let mut v1177: R<4>;
	let mut v1179: R<2>;
	let mut v1180: R<2>;
	let mut v1181: R<2>;
	let mut v1182: R<2>;
	let mut v1187: R<2>;
	let mut v1193: R<2>;
	let mut v1196: R<2>;
	let mut v1212: R<2>;
	let mut v1214: R<2>;
	let mut v1216: R<2>;
	let mut v1218: R<2>;
	let mut v1221: R<2>;
	let mut v1225: R<4>;
	let mut v1228: R<2>;
	let mut v1232: R<4>;
	let mut v1235: R<2>;
	let mut v1239: R<4>;
	let mut v1242: R<2>;
	let mut v1246: R<4>;
	let mut v1249: R<2>;
	let mut v1250: R<2>;
	let mut v1251: R<2>;
	let mut v1255: R<2>;
	let mut v1256: R<2>;
	let mut v1257: R<2>;
	let mut v1260: R<2>;
	let mut v1261: R<2>;
	let mut v1262: R<2>;
	let mut v1266: R<2>;
	let mut v1267: R<2>;
	let mut v1268: R<2>;
	let mut v1271: R<2>;
	let mut v1272: R<2>;
	let mut v1273: R<2>;
	let mut v1277: R<2>;
	let mut v1278: R<2>;
	let mut v1279: R<2>;
	let mut v1282: R<2>;
	let mut v1283: R<2>;
	let mut v1284: R<2>;
	let mut v1288: R<2>;
	let mut v1289: R<2>;
	let mut v1290: R<2>;
	let mut v1293: R<2>;
	let mut v1294: R<2>;
	let mut v1197: R<2>;
	let mut v1198: R<2>;
	let mut v1199: R<2>;
	let mut v1204: R<2>;
	let mut v1205: R<2>;
	let mut v1206: bool;
	let mut v1295: R<2>;
	let mut v1296: R<2>;
	let mut v1297: bool;
	let mut v324: u64;
	let mut v326: u32;
	let mut v328: R<2>;
	let mut v329: R<2>;
	let mut v332: R<2>;
	let mut v1208: R<2>;
	let mut v1299: R<2>;
	let mut v338: u64;
	let mut v340: u32;
	let mut v342: R<2>;
	let mut v343: R<2>;
	let mut v346: R<2>;
	let mut v352: u64;
	let mut v354: u32;
	let mut v356: R<2>;
	let mut v357: R<2>;
	let mut v360: R<2>;
	let mut v366: u64;
	let mut v368: u32;
	let mut v370: R<2>;
	let mut v371: R<2>;
	let mut v374: R<2>;
	let mut v380: u64;
	let mut v382: u32;
	let mut v384: R<2>;
	let mut v385: R<2>;
	let mut v388: R<2>;
	let mut v394: u64;
	let mut v396: u32;
	let mut v398: R<2>;
	let mut v399: R<2>;
	let mut v402: R<2>;
	let mut v408: u64;
	let mut v410: u32;
	let mut v412: R<2>;
	let mut v413: R<2>;
	let mut v416: R<2>;
	let mut v422: u64;
	let mut v424: u32;
	let mut v426: R<2>;
	let mut v427: R<2>;
	let mut v430: R<2>;
	let mut v433: R<2>;
	let mut v436: R<2>;
	let mut v439: R<2>;
	let mut v442: R<2>;
	'b5: {
		v17 = k;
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
		v35 = R([vdupq_n_u32(0); 2]);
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
	v111 = and_r(v17, v110);
	v112 = bic_r(v17, v111);
	v113 = any(&v112);
	if v113 {
		'b16: {
			v115 = v61.checked_div(v63).unwrap_or(0);
			v116 = { let w0 = words2(v108); let w1 = words2(splat(v115 as u32)); let mut _o = [0u32; 8]; let mut _m = bits(&v112); while _m != 0 { let j = _m.trailing_zeros() as usize; _m &= _m - 1; _o[j] = ((((w0[j] as u32)).checked_div(((w1[j] as u32))).unwrap_or(0)) as u32); } regs2(_o) };
			v118 = sub_r(v108, mul_r(v116, splat(v115 as u32)));
			v120 = add_r(mul_r(v118, splat(v63 as u32)), v116);
			v121 = (v65 <= 8u32);
			v122 = (v65 <= 16u32);
			if v122 {
				'b17: {
					if ((0u32 < v65)) {
						v156 = v19.wrapping_add((((0u32.wrapping_mul(v69) as u64)).wrapping_mul(4u64)));
						v158 = (((v20.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
						v160 = i701a6fdf991dc019(cx, fp.wrapping_add(27136), v112, v156, ((v158 as u16)), v118);
						v161 = v160;
						v164 = v161;
						break 'b17;
					} else {
						v164 = splat(0u32 as u32);
						break 'b17;
					}
				}
				'b24: {
					if ((1u32 < v65)) {
						v170 = v19.wrapping_add((((1u32.wrapping_mul(v69) as u64)).wrapping_mul(4u64)));
						v172 = (((v20.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
						v174 = i701a6fdf991dc019(cx, fp.wrapping_add(27136), v112, v170, ((v172 as u16)), v118);
						v175 = v174;
						v178 = v175;
						break 'b24;
					} else {
						v178 = splat(0u32 as u32);
						break 'b24;
					}
				}
				'b36: {
					if ((2u32 < v65)) {
						v184 = v19.wrapping_add((((2u32.wrapping_mul(v69) as u64)).wrapping_mul(4u64)));
						v186 = (((v20.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
						v188 = i701a6fdf991dc019(cx, fp.wrapping_add(27136), v112, v184, ((v186 as u16)), v118);
						v189 = v188;
						v192 = v189;
						break 'b36;
					} else {
						v192 = splat(0u32 as u32);
						break 'b36;
					}
				}
				'b52: {
					if ((3u32 < v65)) {
						v198 = v19.wrapping_add((((3u32.wrapping_mul(v69) as u64)).wrapping_mul(4u64)));
						v200 = (((v20.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
						v202 = i701a6fdf991dc019(cx, fp.wrapping_add(27136), v112, v198, ((v200 as u16)), v118);
						v203 = v202;
						v206 = v203;
						break 'b52;
					} else {
						v206 = splat(0u32 as u32);
						break 'b52;
					}
				}
				'b68: {
					if ((4u32 < v65)) {
						v212 = v19.wrapping_add((((4u32.wrapping_mul(v69) as u64)).wrapping_mul(4u64)));
						v214 = (((v20.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
						v216 = i701a6fdf991dc019(cx, fp.wrapping_add(27136), v112, v212, ((v214 as u16)), v118);
						v217 = v216;
						v220 = v217;
						break 'b68;
					} else {
						v220 = splat(0u32 as u32);
						break 'b68;
					}
				}
				'b91: {
					if ((5u32 < v65)) {
						v226 = v19.wrapping_add((((5u32.wrapping_mul(v69) as u64)).wrapping_mul(4u64)));
						v228 = (((v20.wrapping_add(20u64) as u64)) as *const u32).read_unaligned();
						v230 = i701a6fdf991dc019(cx, fp.wrapping_add(27136), v112, v226, ((v228 as u16)), v118);
						v231 = v230;
						v234 = v231;
						break 'b91;
					} else {
						v234 = splat(0u32 as u32);
						break 'b91;
					}
				}
				'b118: {
					if ((6u32 < v65)) {
						v240 = v19.wrapping_add((((6u32.wrapping_mul(v69) as u64)).wrapping_mul(4u64)));
						v242 = (((v20.wrapping_add(24u64) as u64)) as *const u32).read_unaligned();
						v244 = i701a6fdf991dc019(cx, fp.wrapping_add(27136), v112, v240, ((v242 as u16)), v118);
						v245 = v244;
						v248 = v245;
						break 'b118;
					} else {
						v248 = splat(0u32 as u32);
						break 'b118;
					}
				}
				'b147: {
					if ((7u32 < v65)) {
						v254 = v19.wrapping_add((((7u32.wrapping_mul(v69) as u64)).wrapping_mul(4u64)));
						v256 = (((v20.wrapping_add(28u64) as u64)) as *const u32).read_unaligned();
						v258 = i701a6fdf991dc019(cx, fp.wrapping_add(27136), v112, v254, ((v256 as u16)), v118);
						v259 = v258;
						v262 = v259;
						break 'b147;
					} else {
						v262 = splat(0u32 as u32);
						break 'b147;
					}
				}
				'b166: {
					if v121 {
						v272 = bsl_r(v112, clt_r(orr_r(orr_r(orr_r(orr_r(orr_r(orr_r(orr_r(v164, v178), v192), v206), v220), v234), v248), v262), splat(256u32 as u32)), splat(if v121 { u32::MAX } else { 0 }));
						v275 = v272;
						break 'b166;
					} else {
						v275 = splat(if v121 { u32::MAX } else { 0 });
						break 'b166;
					}
				}
				'b180: {
					v276 = v275;
					v277 = and_r(v112, v276);
					v278 = bic_r(v112, v276);
					v279 = any(&v277);
					if v279 {
						v281 = bsl_r(v277, splat(if true { u32::MAX } else { 0 }), splat(if false { u32::MAX } else { 0 }));
						v283 = orr_r(v164, ({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(v178.0[r], vdupq_n_s32((((8u32 as u32) % 32) as i32))); r += 1; } R(_o) }));
						v285 = orr_r(v283, ({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(v192.0[r], vdupq_n_s32((((16u32 as u32) % 32) as i32))); r += 1; } R(_o) }));
						v288 = bsl_r(v277, orr_r(v285, ({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(v206.0[r], vdupq_n_s32((((24u32 as u32) % 32) as i32))); r += 1; } R(_o) })), splat(0u32 as u32));
						v290 = orr_r(v220, ({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(v234.0[r], vdupq_n_s32((((8u32 as u32) % 32) as i32))); r += 1; } R(_o) }));
						v292 = orr_r(v290, ({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(v248.0[r], vdupq_n_s32((((16u32 as u32) % 32) as i32))); r += 1; } R(_o) }));
						v295 = bsl_r(v277, orr_r(v292, ({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(v262.0[r], vdupq_n_s32((((24u32 as u32) % 32) as i32))); r += 1; } R(_o) })), splat(0u32 as u32));
						(v298, v299, v300) = (v281, v288, v295);
						break 'b180;
					} else {
						(v298, v299, v300) = (splat(if false { u32::MAX } else { 0 }), splat(0u32 as u32), splat(0u32 as u32));
						break 'b180;
					}
				}
				v301 = any(&v278);
				if v301 {
					v305 = bsl_r(v278, orr_r(v164, ({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(v178.0[r], vdupq_n_s32((((16u32 as u32) % 32) as i32))); r += 1; } R(_o) })), splat(0u32 as u32));
					v308 = bsl_r(v278, orr_r(v192, ({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(v206.0[r], vdupq_n_s32((((16u32 as u32) % 32) as i32))); r += 1; } R(_o) })), splat(0u32 as u32));
					v311 = bsl_r(v278, orr_r(v220, ({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(v234.0[r], vdupq_n_s32((((16u32 as u32) % 32) as i32))); r += 1; } R(_o) })), splat(0u32 as u32));
					v314 = bsl_r(v278, orr_r(v248, ({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(v262.0[r], vdupq_n_s32((((16u32 as u32) % 32) as i32))); r += 1; } R(_o) })), splat(0u32 as u32));
					if ((!v121)) {
						'b202: {
							if ((8u32 < v65)) {
								v324 = v19.wrapping_add((((8u32.wrapping_mul(v69) as u64)).wrapping_mul(4u64)));
								v326 = (((v20.wrapping_add(32u64) as u64)) as *const u32).read_unaligned();
								v328 = i701a6fdf991dc019(cx, fp.wrapping_add(27136), v278, v324, ((v326 as u16)), v118);
								v329 = v328;
								v332 = v329;
								break 'b202;
							} else {
								v332 = splat(0u32 as u32);
								break 'b202;
							}
						}
						'b205: {
							if ((9u32 < v65)) {
								v338 = v19.wrapping_add((((9u32.wrapping_mul(v69) as u64)).wrapping_mul(4u64)));
								v340 = (((v20.wrapping_add(36u64) as u64)) as *const u32).read_unaligned();
								v342 = i701a6fdf991dc019(cx, fp.wrapping_add(27136), v278, v338, ((v340 as u16)), v118);
								v343 = v342;
								v346 = v343;
								break 'b205;
							} else {
								v346 = splat(0u32 as u32);
								break 'b205;
							}
						}
						'b208: {
							if ((10u32 < v65)) {
								v352 = v19.wrapping_add((((10u32.wrapping_mul(v69) as u64)).wrapping_mul(4u64)));
								v354 = (((v20.wrapping_add(40u64) as u64)) as *const u32).read_unaligned();
								v356 = i701a6fdf991dc019(cx, fp.wrapping_add(27136), v278, v352, ((v354 as u16)), v118);
								v357 = v356;
								v360 = v357;
								break 'b208;
							} else {
								v360 = splat(0u32 as u32);
								break 'b208;
							}
						}
						'b211: {
							if ((11u32 < v65)) {
								v366 = v19.wrapping_add((((11u32.wrapping_mul(v69) as u64)).wrapping_mul(4u64)));
								v368 = (((v20.wrapping_add(44u64) as u64)) as *const u32).read_unaligned();
								v370 = i701a6fdf991dc019(cx, fp.wrapping_add(27136), v278, v366, ((v368 as u16)), v118);
								v371 = v370;
								v374 = v371;
								break 'b211;
							} else {
								v374 = splat(0u32 as u32);
								break 'b211;
							}
						}
						'b214: {
							if ((12u32 < v65)) {
								v380 = v19.wrapping_add((((12u32.wrapping_mul(v69) as u64)).wrapping_mul(4u64)));
								v382 = (((v20.wrapping_add(48u64) as u64)) as *const u32).read_unaligned();
								v384 = i701a6fdf991dc019(cx, fp.wrapping_add(27136), v278, v380, ((v382 as u16)), v118);
								v385 = v384;
								v388 = v385;
								break 'b214;
							} else {
								v388 = splat(0u32 as u32);
								break 'b214;
							}
						}
						'b217: {
							if ((13u32 < v65)) {
								v394 = v19.wrapping_add((((13u32.wrapping_mul(v69) as u64)).wrapping_mul(4u64)));
								v396 = (((v20.wrapping_add(52u64) as u64)) as *const u32).read_unaligned();
								v398 = i701a6fdf991dc019(cx, fp.wrapping_add(27136), v278, v394, ((v396 as u16)), v118);
								v399 = v398;
								v402 = v399;
								break 'b217;
							} else {
								v402 = splat(0u32 as u32);
								break 'b217;
							}
						}
						'b220: {
							if ((14u32 < v65)) {
								v408 = v19.wrapping_add((((14u32.wrapping_mul(v69) as u64)).wrapping_mul(4u64)));
								v410 = (((v20.wrapping_add(56u64) as u64)) as *const u32).read_unaligned();
								v412 = i701a6fdf991dc019(cx, fp.wrapping_add(27136), v278, v408, ((v410 as u16)), v118);
								v413 = v412;
								v416 = v413;
								break 'b220;
							} else {
								v416 = splat(0u32 as u32);
								break 'b220;
							}
						}
						'b223: {
							if ((15u32 < v65)) {
								v422 = v19.wrapping_add((((15u32.wrapping_mul(v69) as u64)).wrapping_mul(4u64)));
								v424 = (((v20.wrapping_add(60u64) as u64)) as *const u32).read_unaligned();
								v426 = i701a6fdf991dc019(cx, fp.wrapping_add(27136), v278, v422, ((v424 as u16)), v118);
								v427 = v426;
								v430 = v427;
								break 'b223;
							} else {
								v430 = splat(0u32 as u32);
								break 'b223;
							}
						}
						v433 = bsl_r(v278, orr_r(v332, ({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(v346.0[r], vdupq_n_s32((((16u32 as u32) % 32) as i32))); r += 1; } R(_o) })), splat(0u32 as u32));
						v436 = bsl_r(v278, orr_r(v360, ({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(v374.0[r], vdupq_n_s32((((16u32 as u32) % 32) as i32))); r += 1; } R(_o) })), splat(0u32 as u32));
						v439 = bsl_r(v278, orr_r(v388, ({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(v402.0[r], vdupq_n_s32((((16u32 as u32) % 32) as i32))); r += 1; } R(_o) })), splat(0u32 as u32));
						v442 = bsl_r(v278, orr_r(v416, ({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(v430.0[r], vdupq_n_s32((((16u32 as u32) % 32) as i32))); r += 1; } R(_o) })), splat(0u32 as u32));
						(v128, v129, v130, v131, v132, v133, v134, v135, v136, v137, v138) = (v298, v299, v300, v305, v308, v311, v314, v433, v436, v439, v442);
						break 'b16;
					} else {
						(v128, v129, v130, v131, v132, v133, v134, v135, v136, v137, v138) = (v298, v299, v300, v305, v308, v311, v314, splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32));
						break 'b16;
					}
				} else {
					(v128, v129, v130, v131, v132, v133, v134, v135, v136, v137, v138) = (v298, v299, v300, splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32));
					break 'b16;
				}
			} else {
				(v128, v129, v130, v131, v132, v133, v134, v135, v136, v137, v138) = (splat(if false { u32::MAX } else { 0 }), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32));
				break 'b16;
			}
		}
		'b23: {
			v142 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = gather_u32((0u64.wrapping_add((v23 as u64))) as *const u32, v116.0[r], v112.0[r]); r += 1; } R(_o) };
			v143 = add_r(v116, splat(1u32 as u32));
			v147 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = gather_u32((0u64.wrapping_add((v23 as u64))) as *const u32, v143.0[r], v112.0[r]); r += 1; } R(_o) };
			v148 = v128;
			v149 = and_r(v112, v148);
			v150 = bic_r(v112, v148);
			v151 = any(&v149);
			if v151 {
				(v450, v451, v452, v453, v454, v455, v456, v457, v458, v459, v460, v461, v462, v463) = (v149, v142, v35, splat(if v59 { u32::MAX } else { 0 }), splat(if v59 { u32::MAX } else { 0 }), splat(if v59 { u32::MAX } else { 0 }), splat(if v59 { u32::MAX } else { 0 }), splat(if v59 { u32::MAX } else { 0 }), splat(if v59 { u32::MAX } else { 0 }), splat(if v59 { u32::MAX } else { 0 }), splat(if v59 { u32::MAX } else { 0 }), splat(f32::from_bits(0u32).to_bits()), splat(f32::from_bits(0u32).to_bits()), splat(if false { u32::MAX } else { 0 }));
				'l22: loop {
					'b33: {
						v464 = any(&v450);
						if v464 {
							v472 = add_r(v451, splat(4u32 as u32));
							v474 = cle_r(v472, v147);
							v475 = and_r(v450, v474);
							v476 = any(&v475);
							if v476 {
								v480 = mul64(cat_w(v451, R([vdupq_n_u32(0); 2])), splat64(4u64 as u64));
								v482 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = gather_u32((0u64.wrapping_add((v24 as u64))) as *const u32, v451.0[r], v475.0[r]); r += 1; } R(_o) };
								v483 = add_r(v451, splat(1u32 as u32));
								v485 = mul64(cat_w(v483, R([vdupq_n_u32(0); 2])), splat64(4u64 as u64));
								v487 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = gather_u32((0u64.wrapping_add((v24 as u64))) as *const u32, v483.0[r], v475.0[r]); r += 1; } R(_o) };
								v488 = add_r(v451, splat(2u32 as u32));
								v490 = mul64(cat_w(v488, R([vdupq_n_u32(0); 2])), splat64(4u64 as u64));
								v492 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = gather_u32((0u64.wrapping_add((v24 as u64))) as *const u32, v488.0[r], v475.0[r]); r += 1; } R(_o) };
								v493 = add_r(v451, splat(3u32 as u32));
								v495 = mul64(cat_w(v493, R([vdupq_n_u32(0); 2])), splat64(4u64 as u64));
								v497 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = gather_u32((0u64.wrapping_add((v24 as u64))) as *const u32, v493.0[r], v475.0[r]); r += 1; } R(_o) };
								(v500, v501, v502, v503, v504, v505, v506, v507, v508, v509) = (v475, splat(0u32 as u32), v482, v487, v492, v497, v453, v454, v455, v456);
								'l37: loop {
									'b55: {
										v510 = any(&v500);
										if v510 {
											'b61: {
												v523 = (words2(clt_r(v501, splat(v67 as u32)))[first(&v500) & 7] != 0);
												if v523 {
													v527 = bsl_r(v500, ({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vcgeq_s32(vreinterpretq_s32_u32(v502.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r])); r += 1; } R(_o) }), splat(if v523 { u32::MAX } else { 0 }));
													v530 = v527;
													break 'b61;
												} else {
													v530 = splat(if v523 { u32::MAX } else { 0 });
													break 'b61;
												}
											}
											v532 = and_r(v530, ({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vcgeq_s32(vreinterpretq_s32_u32(v503.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r])); r += 1; } R(_o) }));
											v534 = and_r(v532, ({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vcgeq_s32(vreinterpretq_s32_u32(v504.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r])); r += 1; } R(_o) }));
											v537 = and_r(v534, ({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vcgeq_s32(vreinterpretq_s32_u32(v505.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r])); r += 1; } R(_o) }));
											v538 = and_r(v500, v537);
											v539 = any(&v538);
											if v539 {
												'b92: {
													v542 = mul_r(v502, splat(2u32 as u32));
													v544 = mul64(cat_w(v542, R([vdupq_n_u32(0); 2])), splat64(8u64 as u64));
													v546 = ld_u64((0u64.wrapping_add((v21 as u64))) as *const u8, ix_on(v538, v542), 8);
													v547 = v21.wrapping_add(8u64);
													v549 = ld_u64((0u64.wrapping_add((v547 as u64))) as *const u8, ix_on(v538, v542), 8);
													v550 = lo::<2, 4>(v546);
													v552 = lo::<2, 4>(shr64(v546, (32u64 as u32) % 64));
													v553 = and_r(v550, splat(65535u32 as u32));
													v554 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(v550.0[r], vdupq_n_s32(-(((24u32 as u32) % 32) as i32))); r += 1; } R(_o) };
													v556 = clt_r(v553, splat(4u32 as u32));
													v557 = bic_r(v538, v556);
													v558 = bsl_r(v557, v130, v129);
													v562 = and_r(({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(v558.0[r], vnegq_s32(vreinterpretq_s32_u32(vandq_u32(({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(and_r(v553, splat(3u32 as u32)).0[r], vdupq_n_s32((((3u32 as u32) % 32) as i32))); r += 1; } R(_o) }).0[r], vdupq_n_u32(31))))); r += 1; } R(_o) }), splat(255u32 as u32));
													v564 = clt_r(v554, splat(2u32 as u32));
													v565 = and_r(v538, v564);
													v566 = bic_r(v538, v564);
													v568 = ceq_r(v554, splat(1u32 as u32));
													v569 = bic_r(v565, v568);
													v571 = and_r(clt_r(v562, v552), splat(1));
													v576 = bsl_r(v565, cne_r(bsl_r(v569, and_r(ceq_r(v562, v552), splat(1)), v571), R([vdupq_n_u32(0); 2])), v506);
													v577 = any(&v566);
													if v577 {
														v583 = add64(splat64(v22 as u64), mul64(cat_w(mul_r(v552, splat(16u32 as u32)), R([vdupq_n_u32(0); 2])), splat64(4u64 as u64)));
														v585 = and_r(v562, splat(0xffff));
														v586 = clt_r(v585, splat(512u32 as u32));
														v587 = v586;
														v588 = and_r(v566, v587);
														v593 = lda_u32(add64(v583, mul64(cat_w(({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(v585.0[r], vdupq_n_s32(-(((5u32 as u32) % 32) as i32))); r += 1; } R(_o) }), R([vdupq_n_u32(0); 2])), splat64(4u64 as u64))), v588);
														v599 = bsl_r(v566, and_r(v586, cne_r(and_r(({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(v593.0[r], vnegq_s32(vreinterpretq_s32_u32(vandq_u32(and_r(v585, splat(31u32 as u32)).0[r], vdupq_n_u32(31))))); r += 1; } R(_o) }), splat(1u32 as u32)), splat(0u32 as u32))), v576);
														v602 = v599;
														break 'b92;
													} else {
														v602 = v576;
														break 'b92;
													}
												}
												'b119: {
													v603 = v602;
													v604 = bic_r(v538, v603);
													v605 = lo::<2, 4>(v549);
													v610 = bsl_r(v538, bsl_r(v604, (lo::<2, 4>(shr64(v549, (32u64 as u32) % 64))), v605), v502);
													v612 = mul_r(v503, splat(2u32 as u32));
													v614 = mul64(cat_w(v612, R([vdupq_n_u32(0); 2])), splat64(8u64 as u64));
													v616 = ld_u64((0u64.wrapping_add((v21 as u64))) as *const u8, ix_on(v538, v612), 8);
													v618 = ld_u64((0u64.wrapping_add((v547 as u64))) as *const u8, ix_on(v538, v612), 8);
													v619 = lo::<2, 4>(v616);
													v621 = lo::<2, 4>(shr64(v616, (32u64 as u32) % 64));
													v622 = and_r(v619, splat(65535u32 as u32));
													v623 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(v619.0[r], vdupq_n_s32(-(((24u32 as u32) % 32) as i32))); r += 1; } R(_o) };
													v625 = clt_r(v622, splat(4u32 as u32));
													v626 = bic_r(v538, v625);
													v627 = bsl_r(v626, v130, v129);
													v631 = and_r(({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(v627.0[r], vnegq_s32(vreinterpretq_s32_u32(vandq_u32(({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(and_r(v622, splat(3u32 as u32)).0[r], vdupq_n_s32((((3u32 as u32) % 32) as i32))); r += 1; } R(_o) }).0[r], vdupq_n_u32(31))))); r += 1; } R(_o) }), splat(255u32 as u32));
													v633 = clt_r(v623, splat(2u32 as u32));
													v634 = and_r(v538, v633);
													v635 = bic_r(v538, v633);
													v637 = ceq_r(v623, splat(1u32 as u32));
													v638 = bic_r(v634, v637);
													v640 = and_r(clt_r(v631, v621), splat(1));
													v645 = bsl_r(v634, cne_r(bsl_r(v638, and_r(ceq_r(v631, v621), splat(1)), v640), R([vdupq_n_u32(0); 2])), v507);
													v646 = any(&v635);
													if v646 {
														v651 = add64(splat64(v22 as u64), mul64(cat_w(mul_r(v621, splat(16u32 as u32)), R([vdupq_n_u32(0); 2])), splat64(4u64 as u64)));
														v653 = and_r(v631, splat(0xffff));
														v654 = clt_r(v653, splat(512u32 as u32));
														v655 = v654;
														v656 = and_r(v635, v655);
														v661 = lda_u32(add64(v651, mul64(cat_w(({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(v653.0[r], vdupq_n_s32(-(((5u32 as u32) % 32) as i32))); r += 1; } R(_o) }), R([vdupq_n_u32(0); 2])), splat64(4u64 as u64))), v656);
														v667 = bsl_r(v635, and_r(v654, cne_r(and_r(({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(v661.0[r], vnegq_s32(vreinterpretq_s32_u32(vandq_u32(and_r(v653, splat(31u32 as u32)).0[r], vdupq_n_u32(31))))); r += 1; } R(_o) }), splat(1u32 as u32)), splat(0u32 as u32))), v645);
														v670 = v667;
														break 'b119;
													} else {
														v670 = v645;
														break 'b119;
													}
												}
												'b148: {
													v671 = v670;
													v672 = bic_r(v538, v671);
													v673 = lo::<2, 4>(v618);
													v678 = bsl_r(v538, bsl_r(v672, (lo::<2, 4>(shr64(v618, (32u64 as u32) % 64))), v673), v503);
													v680 = mul_r(v504, splat(2u32 as u32));
													v682 = mul64(cat_w(v680, R([vdupq_n_u32(0); 2])), splat64(8u64 as u64));
													v684 = ld_u64((0u64.wrapping_add((v21 as u64))) as *const u8, ix_on(v538, v680), 8);
													v686 = ld_u64((0u64.wrapping_add((v547 as u64))) as *const u8, ix_on(v538, v680), 8);
													v687 = lo::<2, 4>(v684);
													v689 = lo::<2, 4>(shr64(v684, (32u64 as u32) % 64));
													v690 = and_r(v687, splat(65535u32 as u32));
													v691 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(v687.0[r], vdupq_n_s32(-(((24u32 as u32) % 32) as i32))); r += 1; } R(_o) };
													v693 = clt_r(v690, splat(4u32 as u32));
													v694 = bic_r(v538, v693);
													v695 = bsl_r(v694, v130, v129);
													v699 = and_r(({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(v695.0[r], vnegq_s32(vreinterpretq_s32_u32(vandq_u32(({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(and_r(v690, splat(3u32 as u32)).0[r], vdupq_n_s32((((3u32 as u32) % 32) as i32))); r += 1; } R(_o) }).0[r], vdupq_n_u32(31))))); r += 1; } R(_o) }), splat(255u32 as u32));
													v701 = clt_r(v691, splat(2u32 as u32));
													v702 = and_r(v538, v701);
													v703 = bic_r(v538, v701);
													v705 = ceq_r(v691, splat(1u32 as u32));
													v706 = bic_r(v702, v705);
													v708 = and_r(clt_r(v699, v689), splat(1));
													v713 = bsl_r(v702, cne_r(bsl_r(v706, and_r(ceq_r(v699, v689), splat(1)), v708), R([vdupq_n_u32(0); 2])), v508);
													v714 = any(&v703);
													if v714 {
														v719 = add64(splat64(v22 as u64), mul64(cat_w(mul_r(v689, splat(16u32 as u32)), R([vdupq_n_u32(0); 2])), splat64(4u64 as u64)));
														v721 = and_r(v699, splat(0xffff));
														v722 = clt_r(v721, splat(512u32 as u32));
														v723 = v722;
														v724 = and_r(v703, v723);
														v729 = lda_u32(add64(v719, mul64(cat_w(({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(v721.0[r], vdupq_n_s32(-(((5u32 as u32) % 32) as i32))); r += 1; } R(_o) }), R([vdupq_n_u32(0); 2])), splat64(4u64 as u64))), v724);
														v735 = bsl_r(v703, and_r(v722, cne_r(and_r(({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(v729.0[r], vnegq_s32(vreinterpretq_s32_u32(vandq_u32(and_r(v721, splat(31u32 as u32)).0[r], vdupq_n_u32(31))))); r += 1; } R(_o) }), splat(1u32 as u32)), splat(0u32 as u32))), v713);
														v738 = v735;
														break 'b148;
													} else {
														v738 = v713;
														break 'b148;
													}
												}
												'b167: {
													v739 = v738;
													v740 = bic_r(v538, v739);
													v741 = lo::<2, 4>(v686);
													v746 = bsl_r(v538, bsl_r(v740, (lo::<2, 4>(shr64(v686, (32u64 as u32) % 64))), v741), v504);
													v748 = mul_r(v505, splat(2u32 as u32));
													v750 = mul64(cat_w(v748, R([vdupq_n_u32(0); 2])), splat64(8u64 as u64));
													v752 = ld_u64((0u64.wrapping_add((v21 as u64))) as *const u8, ix_on(v538, v748), 8);
													v754 = ld_u64((0u64.wrapping_add((v547 as u64))) as *const u8, ix_on(v538, v748), 8);
													v755 = lo::<2, 4>(v752);
													v757 = lo::<2, 4>(shr64(v752, (32u64 as u32) % 64));
													v758 = and_r(v755, splat(65535u32 as u32));
													v759 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(v755.0[r], vdupq_n_s32(-(((24u32 as u32) % 32) as i32))); r += 1; } R(_o) };
													v761 = clt_r(v758, splat(4u32 as u32));
													v762 = bic_r(v538, v761);
													v763 = bsl_r(v762, v130, v129);
													v767 = and_r(({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(v763.0[r], vnegq_s32(vreinterpretq_s32_u32(vandq_u32(({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(and_r(v758, splat(3u32 as u32)).0[r], vdupq_n_s32((((3u32 as u32) % 32) as i32))); r += 1; } R(_o) }).0[r], vdupq_n_u32(31))))); r += 1; } R(_o) }), splat(255u32 as u32));
													v769 = clt_r(v759, splat(2u32 as u32));
													v770 = and_r(v538, v769);
													v771 = bic_r(v538, v769);
													v773 = ceq_r(v759, splat(1u32 as u32));
													v774 = bic_r(v770, v773);
													v776 = and_r(clt_r(v767, v757), splat(1));
													v781 = bsl_r(v770, cne_r(bsl_r(v774, and_r(ceq_r(v767, v757), splat(1)), v776), R([vdupq_n_u32(0); 2])), v509);
													v782 = any(&v771);
													if v782 {
														v787 = add64(splat64(v22 as u64), mul64(cat_w(mul_r(v757, splat(16u32 as u32)), R([vdupq_n_u32(0); 2])), splat64(4u64 as u64)));
														v789 = and_r(v767, splat(0xffff));
														v790 = clt_r(v789, splat(512u32 as u32));
														v791 = v790;
														v792 = and_r(v771, v791);
														v797 = lda_u32(add64(v787, mul64(cat_w(({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(v789.0[r], vdupq_n_s32(-(((5u32 as u32) % 32) as i32))); r += 1; } R(_o) }), R([vdupq_n_u32(0); 2])), splat64(4u64 as u64))), v792);
														v803 = bsl_r(v771, and_r(v790, cne_r(and_r(({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(v797.0[r], vnegq_s32(vreinterpretq_s32_u32(vandq_u32(and_r(v789, splat(31u32 as u32)).0[r], vdupq_n_u32(31))))); r += 1; } R(_o) }), splat(1u32 as u32)), splat(0u32 as u32))), v781);
														v806 = v803;
														break 'b167;
													} else {
														v806 = v781;
														break 'b167;
													}
												}
												v807 = v806;
												v808 = bic_r(v538, v807);
												v809 = lo::<2, 4>(v754);
												v814 = bsl_r(v538, bsl_r(v808, (lo::<2, 4>(shr64(v754, (32u64 as u32) % 64))), v809), v505);
												v815 = bic_r(v538, v111);
												v816 = any(&v815);
												if v816 {
													v819 = bsl_r(v815, add_r(v501, splat(1u32 as u32)), v501);
													(v500, v501, v502, v503, v504, v505, v506, v507, v508, v509) = (v815, v819, v610, v678, v746, v814, v602, v670, v738, v806);
													continue 'l37;
												} else {
													(v512, v513, v514, v515, v516, v517, v518, v519) = (v610, v678, v746, v814, v602, v670, v738, v806);
													break 'b55;
												}
											} else {
												(v512, v513, v514, v515, v516, v517, v518, v519) = (v502, v503, v504, v505, v506, v507, v508, v509);
												break 'b55;
											}
										} else {
											(v512, v513, v514, v515, v516, v517, v518, v519) = (v502, v503, v504, v505, v506, v507, v508, v509);
											break 'b55;
										}
									}
									v520 = bic_r(v475, v111);
									(v822, v823, v824, v825) = (v520, v501, v512, v457);
									'l62: loop {
										'b84: {
											v826 = any(&v822);
											if v826 {
												v831 = clt_r(v823, splat(v67 as u32));
												v834 = and_r(v831, ({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vcgeq_s32(vreinterpretq_s32_u32(v824.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r])); r += 1; } R(_o) }));
												v835 = and_r(v822, v834);
												v836 = any(&v835);
												if v836 {
													'b107: {
														v840 = mul_r(v824, splat(2u32 as u32));
														v842 = mul64(cat_w(v840, R([vdupq_n_u32(0); 2])), splat64(8u64 as u64));
														v844 = ld_u64((0u64.wrapping_add((v21 as u64))) as *const u8, ix_on(v835, v840), 8);
														v845 = v21.wrapping_add(8u64);
														v847 = ld_u64((0u64.wrapping_add((v845 as u64))) as *const u8, ix_on(v835, v840), 8);
														v848 = lo::<2, 4>(v844);
														v850 = lo::<2, 4>(shr64(v844, (32u64 as u32) % 64));
														v851 = and_r(v848, splat(65535u32 as u32));
														v852 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(v848.0[r], vdupq_n_s32(-(((24u32 as u32) % 32) as i32))); r += 1; } R(_o) };
														v854 = clt_r(v851, splat(4u32 as u32));
														v855 = bic_r(v835, v854);
														v856 = bsl_r(v855, v130, v129);
														v860 = and_r(({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(v856.0[r], vnegq_s32(vreinterpretq_s32_u32(vandq_u32(({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(and_r(v851, splat(3u32 as u32)).0[r], vdupq_n_s32((((3u32 as u32) % 32) as i32))); r += 1; } R(_o) }).0[r], vdupq_n_u32(31))))); r += 1; } R(_o) }), splat(255u32 as u32));
														v862 = clt_r(v852, splat(2u32 as u32));
														v863 = and_r(v835, v862);
														v864 = bic_r(v835, v862);
														v866 = ceq_r(v852, splat(1u32 as u32));
														v867 = bic_r(v863, v866);
														v869 = and_r(clt_r(v860, v850), splat(1));
														v874 = bsl_r(v863, cne_r(bsl_r(v867, and_r(ceq_r(v860, v850), splat(1)), v869), R([vdupq_n_u32(0); 2])), v825);
														v875 = any(&v864);
														if v875 {
															v881 = add64(splat64(v22 as u64), mul64(cat_w(mul_r(v850, splat(16u32 as u32)), R([vdupq_n_u32(0); 2])), splat64(4u64 as u64)));
															v883 = and_r(v860, splat(0xffff));
															v884 = clt_r(v883, splat(512u32 as u32));
															v885 = v884;
															v886 = and_r(v864, v885);
															v891 = lda_u32(add64(v881, mul64(cat_w(({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(v883.0[r], vdupq_n_s32(-(((5u32 as u32) % 32) as i32))); r += 1; } R(_o) }), R([vdupq_n_u32(0); 2])), splat64(4u64 as u64))), v886);
															v897 = bsl_r(v864, and_r(v884, cne_r(and_r(({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(v891.0[r], vnegq_s32(vreinterpretq_s32_u32(vandq_u32(and_r(v883, splat(31u32 as u32)).0[r], vdupq_n_u32(31))))); r += 1; } R(_o) }), splat(1u32 as u32)), splat(0u32 as u32))), v874);
															v900 = v897;
															break 'b107;
														} else {
															v900 = v874;
															break 'b107;
														}
													}
													v901 = v900;
													v902 = bic_r(v835, v901);
													v903 = lo::<2, 4>(v847);
													v908 = bsl_r(v835, bsl_r(v902, (lo::<2, 4>(shr64(v847, (32u64 as u32) % 64))), v903), v824);
													v909 = bic_r(v835, v111);
													v910 = any(&v909);
													if v910 {
														v912 = add_r(v823, splat(1u32 as u32));
														(v822, v823, v824, v825) = (v909, v912, v908, v900);
														continue 'l62;
													} else {
														(v828, v829) = (v908, v900);
														break 'b84;
													}
												} else {
													(v828, v829) = (v824, v825);
													break 'b84;
												}
											} else {
												(v828, v829) = (v824, v825);
												break 'b84;
											}
										}
										(v915, v916, v917, v918) = (v520, v501, v513, v458);
										'l95: loop {
											'b124: {
												v919 = any(&v915);
												if v919 {
													v924 = clt_r(v916, splat(v67 as u32));
													v927 = and_r(v924, ({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vcgeq_s32(vreinterpretq_s32_u32(v917.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r])); r += 1; } R(_o) }));
													v928 = and_r(v915, v927);
													v929 = any(&v928);
													if v929 {
														'b149: {
															v933 = mul_r(v917, splat(2u32 as u32));
															v935 = mul64(cat_w(v933, R([vdupq_n_u32(0); 2])), splat64(8u64 as u64));
															v937 = ld_u64((0u64.wrapping_add((v21 as u64))) as *const u8, ix_on(v928, v933), 8);
															v938 = v21.wrapping_add(8u64);
															v940 = ld_u64((0u64.wrapping_add((v938 as u64))) as *const u8, ix_on(v928, v933), 8);
															v941 = lo::<2, 4>(v937);
															v943 = lo::<2, 4>(shr64(v937, (32u64 as u32) % 64));
															v944 = and_r(v941, splat(65535u32 as u32));
															v945 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(v941.0[r], vdupq_n_s32(-(((24u32 as u32) % 32) as i32))); r += 1; } R(_o) };
															v947 = clt_r(v944, splat(4u32 as u32));
															v948 = bic_r(v928, v947);
															v949 = bsl_r(v948, v130, v129);
															v953 = and_r(({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(v949.0[r], vnegq_s32(vreinterpretq_s32_u32(vandq_u32(({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(and_r(v944, splat(3u32 as u32)).0[r], vdupq_n_s32((((3u32 as u32) % 32) as i32))); r += 1; } R(_o) }).0[r], vdupq_n_u32(31))))); r += 1; } R(_o) }), splat(255u32 as u32));
															v955 = clt_r(v945, splat(2u32 as u32));
															v956 = and_r(v928, v955);
															v957 = bic_r(v928, v955);
															v959 = ceq_r(v945, splat(1u32 as u32));
															v960 = bic_r(v956, v959);
															v962 = and_r(clt_r(v953, v943), splat(1));
															v967 = bsl_r(v956, cne_r(bsl_r(v960, and_r(ceq_r(v953, v943), splat(1)), v962), R([vdupq_n_u32(0); 2])), v918);
															v968 = any(&v957);
															if v968 {
																v974 = add64(splat64(v22 as u64), mul64(cat_w(mul_r(v943, splat(16u32 as u32)), R([vdupq_n_u32(0); 2])), splat64(4u64 as u64)));
																v976 = and_r(v953, splat(0xffff));
																v977 = clt_r(v976, splat(512u32 as u32));
																v978 = v977;
																v979 = and_r(v957, v978);
																v984 = lda_u32(add64(v974, mul64(cat_w(({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(v976.0[r], vdupq_n_s32(-(((5u32 as u32) % 32) as i32))); r += 1; } R(_o) }), R([vdupq_n_u32(0); 2])), splat64(4u64 as u64))), v979);
																v990 = bsl_r(v957, and_r(v977, cne_r(and_r(({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(v984.0[r], vnegq_s32(vreinterpretq_s32_u32(vandq_u32(and_r(v976, splat(31u32 as u32)).0[r], vdupq_n_u32(31))))); r += 1; } R(_o) }), splat(1u32 as u32)), splat(0u32 as u32))), v967);
																v993 = v990;
																break 'b149;
															} else {
																v993 = v967;
																break 'b149;
															}
														}
														v994 = v993;
														v995 = bic_r(v928, v994);
														v996 = lo::<2, 4>(v940);
														v1001 = bsl_r(v928, bsl_r(v995, (lo::<2, 4>(shr64(v940, (32u64 as u32) % 64))), v996), v917);
														v1002 = bic_r(v928, v111);
														v1003 = any(&v1002);
														if v1003 {
															v1005 = add_r(v916, splat(1u32 as u32));
															(v915, v916, v917, v918) = (v1002, v1005, v1001, v993);
															continue 'l95;
														} else {
															(v921, v922) = (v1001, v993);
															break 'b124;
														}
													} else {
														(v921, v922) = (v917, v918);
														break 'b124;
													}
												} else {
													(v921, v922) = (v917, v918);
													break 'b124;
												}
											}
											(v1008, v1009, v1010, v1011) = (v520, v501, v514, v459);
											'l138: loop {
												'b164: {
													v1012 = any(&v1008);
													if v1012 {
														v1017 = clt_r(v1009, splat(v67 as u32));
														v1020 = and_r(v1017, ({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vcgeq_s32(vreinterpretq_s32_u32(v1010.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r])); r += 1; } R(_o) }));
														v1021 = and_r(v1008, v1020);
														v1022 = any(&v1021);
														if v1022 {
															'b177: {
																v1026 = mul_r(v1010, splat(2u32 as u32));
																v1028 = mul64(cat_w(v1026, R([vdupq_n_u32(0); 2])), splat64(8u64 as u64));
																v1030 = ld_u64((0u64.wrapping_add((v21 as u64))) as *const u8, ix_on(v1021, v1026), 8);
																v1031 = v21.wrapping_add(8u64);
																v1033 = ld_u64((0u64.wrapping_add((v1031 as u64))) as *const u8, ix_on(v1021, v1026), 8);
																v1034 = lo::<2, 4>(v1030);
																v1036 = lo::<2, 4>(shr64(v1030, (32u64 as u32) % 64));
																v1037 = and_r(v1034, splat(65535u32 as u32));
																v1038 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(v1034.0[r], vdupq_n_s32(-(((24u32 as u32) % 32) as i32))); r += 1; } R(_o) };
																v1040 = clt_r(v1037, splat(4u32 as u32));
																v1041 = bic_r(v1021, v1040);
																v1042 = bsl_r(v1041, v130, v129);
																v1046 = and_r(({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(v1042.0[r], vnegq_s32(vreinterpretq_s32_u32(vandq_u32(({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(and_r(v1037, splat(3u32 as u32)).0[r], vdupq_n_s32((((3u32 as u32) % 32) as i32))); r += 1; } R(_o) }).0[r], vdupq_n_u32(31))))); r += 1; } R(_o) }), splat(255u32 as u32));
																v1048 = clt_r(v1038, splat(2u32 as u32));
																v1049 = and_r(v1021, v1048);
																v1050 = bic_r(v1021, v1048);
																v1052 = ceq_r(v1038, splat(1u32 as u32));
																v1053 = bic_r(v1049, v1052);
																v1055 = and_r(clt_r(v1046, v1036), splat(1));
																v1060 = bsl_r(v1049, cne_r(bsl_r(v1053, and_r(ceq_r(v1046, v1036), splat(1)), v1055), R([vdupq_n_u32(0); 2])), v1011);
																v1061 = any(&v1050);
																if v1061 {
																	v1067 = add64(splat64(v22 as u64), mul64(cat_w(mul_r(v1036, splat(16u32 as u32)), R([vdupq_n_u32(0); 2])), splat64(4u64 as u64)));
																	v1069 = and_r(v1046, splat(0xffff));
																	v1070 = clt_r(v1069, splat(512u32 as u32));
																	v1071 = v1070;
																	v1072 = and_r(v1050, v1071);
																	v1077 = lda_u32(add64(v1067, mul64(cat_w(({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(v1069.0[r], vdupq_n_s32(-(((5u32 as u32) % 32) as i32))); r += 1; } R(_o) }), R([vdupq_n_u32(0); 2])), splat64(4u64 as u64))), v1072);
																	v1083 = bsl_r(v1050, and_r(v1070, cne_r(and_r(({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(v1077.0[r], vnegq_s32(vreinterpretq_s32_u32(vandq_u32(and_r(v1069, splat(31u32 as u32)).0[r], vdupq_n_u32(31))))); r += 1; } R(_o) }), splat(1u32 as u32)), splat(0u32 as u32))), v1060);
																	v1086 = v1083;
																	break 'b177;
																} else {
																	v1086 = v1060;
																	break 'b177;
																}
															}
															v1087 = v1086;
															v1088 = bic_r(v1021, v1087);
															v1089 = lo::<2, 4>(v1033);
															v1094 = bsl_r(v1021, bsl_r(v1088, (lo::<2, 4>(shr64(v1033, (32u64 as u32) % 64))), v1089), v1010);
															v1095 = bic_r(v1021, v111);
															v1096 = any(&v1095);
															if v1096 {
																v1098 = add_r(v1009, splat(1u32 as u32));
																(v1008, v1009, v1010, v1011) = (v1095, v1098, v1094, v1086);
																continue 'l138;
															} else {
																(v1014, v1015) = (v1094, v1086);
																break 'b164;
															}
														} else {
															(v1014, v1015) = (v1010, v1011);
															break 'b164;
														}
													} else {
														(v1014, v1015) = (v1010, v1011);
														break 'b164;
													}
												}
												(v1101, v1102, v1103, v1104) = (v520, v501, v515, v460);
												'l170: loop {
													'b185: {
														v1105 = any(&v1101);
														if v1105 {
															v1127 = clt_r(v1102, splat(v67 as u32));
															v1130 = and_r(v1127, ({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vcgeq_s32(vreinterpretq_s32_u32(v1103.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r])); r += 1; } R(_o) }));
															v1131 = and_r(v1101, v1130);
															v1132 = any(&v1131);
															if v1132 {
																'b194: {
																	v1136 = mul_r(v1103, splat(2u32 as u32));
																	v1138 = mul64(cat_w(v1136, R([vdupq_n_u32(0); 2])), splat64(8u64 as u64));
																	v1140 = ld_u64((0u64.wrapping_add((v21 as u64))) as *const u8, ix_on(v1131, v1136), 8);
																	v1141 = v21.wrapping_add(8u64);
																	v1143 = ld_u64((0u64.wrapping_add((v1141 as u64))) as *const u8, ix_on(v1131, v1136), 8);
																	v1144 = lo::<2, 4>(v1140);
																	v1146 = lo::<2, 4>(shr64(v1140, (32u64 as u32) % 64));
																	v1147 = and_r(v1144, splat(65535u32 as u32));
																	v1148 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(v1144.0[r], vdupq_n_s32(-(((24u32 as u32) % 32) as i32))); r += 1; } R(_o) };
																	v1150 = clt_r(v1147, splat(4u32 as u32));
																	v1151 = bic_r(v1131, v1150);
																	v1152 = bsl_r(v1151, v130, v129);
																	v1156 = and_r(({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(v1152.0[r], vnegq_s32(vreinterpretq_s32_u32(vandq_u32(({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(and_r(v1147, splat(3u32 as u32)).0[r], vdupq_n_s32((((3u32 as u32) % 32) as i32))); r += 1; } R(_o) }).0[r], vdupq_n_u32(31))))); r += 1; } R(_o) }), splat(255u32 as u32));
																	v1158 = clt_r(v1148, splat(2u32 as u32));
																	v1159 = and_r(v1131, v1158);
																	v1160 = bic_r(v1131, v1158);
																	v1162 = ceq_r(v1148, splat(1u32 as u32));
																	v1163 = bic_r(v1159, v1162);
																	v1165 = and_r(clt_r(v1156, v1146), splat(1));
																	v1170 = bsl_r(v1159, cne_r(bsl_r(v1163, and_r(ceq_r(v1156, v1146), splat(1)), v1165), R([vdupq_n_u32(0); 2])), v1104);
																	v1171 = any(&v1160);
																	if v1171 {
																		v1177 = add64(splat64(v22 as u64), mul64(cat_w(mul_r(v1146, splat(16u32 as u32)), R([vdupq_n_u32(0); 2])), splat64(4u64 as u64)));
																		v1179 = and_r(v1156, splat(0xffff));
																		v1180 = clt_r(v1179, splat(512u32 as u32));
																		v1181 = v1180;
																		v1182 = and_r(v1160, v1181);
																		v1187 = lda_u32(add64(v1177, mul64(cat_w(({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(v1179.0[r], vdupq_n_s32(-(((5u32 as u32) % 32) as i32))); r += 1; } R(_o) }), R([vdupq_n_u32(0); 2])), splat64(4u64 as u64))), v1182);
																		v1193 = bsl_r(v1160, and_r(v1180, cne_r(and_r(({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(v1187.0[r], vnegq_s32(vreinterpretq_s32_u32(vandq_u32(and_r(v1179, splat(31u32 as u32)).0[r], vdupq_n_u32(31))))); r += 1; } R(_o) }), splat(1u32 as u32)), splat(0u32 as u32))), v1170);
																		v1196 = v1193;
																		break 'b194;
																	} else {
																		v1196 = v1170;
																		break 'b194;
																	}
																}
																v1197 = v1196;
																v1198 = bic_r(v1131, v1197);
																v1199 = lo::<2, 4>(v1143);
																v1204 = bsl_r(v1131, bsl_r(v1198, (lo::<2, 4>(shr64(v1143, (32u64 as u32) % 64))), v1199), v1103);
																v1205 = bic_r(v1131, v111);
																v1206 = any(&v1205);
																if v1206 {
																	v1208 = add_r(v1102, splat(1u32 as u32));
																	(v1101, v1102, v1103, v1104) = (v1205, v1208, v1204, v1196);
																	continue 'l170;
																} else {
																	(v1107, v1108) = (v1204, v1196);
																	break 'b185;
																}
															} else {
																(v1107, v1108) = (v1103, v1104);
																break 'b185;
															}
														} else {
															(v1107, v1108) = (v1103, v1104);
															break 'b185;
														}
													}
													'b195: {
														v1109 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vcgeq_s32(vreinterpretq_s32_u32(v828.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r])); r += 1; } R(_o) };
														v1111 = orr_r(v1109, ({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vcgeq_s32(vreinterpretq_s32_u32(v921.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r])); r += 1; } R(_o) }));
														v1113 = orr_r(v1111, ({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vcgeq_s32(vreinterpretq_s32_u32(v1014.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r])); r += 1; } R(_o) }));
														v1116 = orr_r(v1113, ({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vcgeq_s32(vreinterpretq_s32_u32(v1107.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r])); r += 1; } R(_o) }));
														v1117 = and_r(v520, v1116);
														v1118 = f32::from_bits(2143289344u32 as u32);
														v1119 = bsl_r(v1117, splat(v1118.to_bits()), v461);
														v1120 = bsl_r(v1117, splat(v1118.to_bits()), v462);
														v1121 = bsl_r(v1117, splat(if true { u32::MAX } else { 0 }), v463);
														v1122 = orr_r(v452, v1117);
														v1123 = bic_r(v520, v1122);
														v1124 = bic_r(v1123, v111);
														v1125 = any(&v1124);
														if v1125 {
															v1212 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = gather_u32((0u64.wrapping_add((v25 as u64))) as *const u32, v451.0[r], v1124.0[r]); r += 1; } R(_o) };
															v1214 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = gather_u32((0u64.wrapping_add((v25 as u64))) as *const u32, v483.0[r], v1124.0[r]); r += 1; } R(_o) };
															v1216 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = gather_u32((0u64.wrapping_add((v25 as u64))) as *const u32, v488.0[r], v1124.0[r]); r += 1; } R(_o) };
															v1218 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = gather_u32((0u64.wrapping_add((v25 as u64))) as *const u32, v493.0[r], v1124.0[r]); r += 1; } R(_o) };
															v1221 = sub_r(R([vdupq_n_u32(0); 2]), add_r(v828, splat((1i64 as i32) as u32)));
															v1225 = ld_u64((0u64.wrapping_add((v26 as u64))) as *const u8, ix_on(v1124, v1221), 8);
															v1228 = sub_r(R([vdupq_n_u32(0); 2]), add_r(v921, splat((1i64 as i32) as u32)));
															v1232 = ld_u64((0u64.wrapping_add((v26 as u64))) as *const u8, ix_on(v1124, v1228), 8);
															v1235 = sub_r(R([vdupq_n_u32(0); 2]), add_r(v1014, splat((1i64 as i32) as u32)));
															v1239 = ld_u64((0u64.wrapping_add((v26 as u64))) as *const u8, ix_on(v1124, v1235), 8);
															v1242 = sub_r(R([vdupq_n_u32(0); 2]), add_r(v1107, splat((1i64 as i32) as u32)));
															v1246 = ld_u64((0u64.wrapping_add((v26 as u64))) as *const u8, ix_on(v1124, v1242), 8);
															v1249 = ((lo::<2, 4>(v1225)));
															v1250 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vfmaq_f32_bits(v1212.0[r], v1249.0[r], v1120.0[r]); r += 1; } R(_o) };
															v1251 = bsl_r(v1124, v1250, v1120);
															v1255 = ((lo::<2, 4>(shr64(v1225, (32u64 as u32) % 64))));
															v1256 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vfmaq_f32_bits(v1212.0[r], v1255.0[r], v1119.0[r]); r += 1; } R(_o) };
															v1257 = bsl_r(v1124, v1256, v1119);
															v1260 = ((lo::<2, 4>(v1232)));
															v1261 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vfmaq_f32_bits(v1214.0[r], v1260.0[r], v1251.0[r]); r += 1; } R(_o) };
															v1262 = bsl_r(v1124, v1261, v1120);
															v1266 = ((lo::<2, 4>(shr64(v1232, (32u64 as u32) % 64))));
															v1267 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vfmaq_f32_bits(v1214.0[r], v1266.0[r], v1257.0[r]); r += 1; } R(_o) };
															v1268 = bsl_r(v1124, v1267, v1119);
															v1271 = ((lo::<2, 4>(v1239)));
															v1272 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vfmaq_f32_bits(v1216.0[r], v1271.0[r], v1262.0[r]); r += 1; } R(_o) };
															v1273 = bsl_r(v1124, v1272, v1120);
															v1277 = ((lo::<2, 4>(shr64(v1239, (32u64 as u32) % 64))));
															v1278 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vfmaq_f32_bits(v1216.0[r], v1277.0[r], v1268.0[r]); r += 1; } R(_o) };
															v1279 = bsl_r(v1124, v1278, v1119);
															v1282 = ((lo::<2, 4>(v1246)));
															v1283 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vfmaq_f32_bits(v1218.0[r], v1282.0[r], v1273.0[r]); r += 1; } R(_o) };
															v1284 = bsl_r(v1124, v1283, v1120);
															v1288 = ((lo::<2, 4>(shr64(v1246, (32u64 as u32) % 64))));
															v1289 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vfmaq_f32_bits(v1218.0[r], v1288.0[r], v1279.0[r]); r += 1; } R(_o) };
															v1290 = bsl_r(v1124, v1289, v1119);
															(v1293, v1294) = (v1290, v1284);
															break 'b195;
														} else {
															(v1293, v1294) = (v1119, v1120);
															break 'b195;
														}
													}
													v1295 = bic_r(v475, v1122);
													v1296 = bic_r(v1295, v111);
													v1297 = any(&v1296);
													if v1297 {
														v1299 = bsl_r(v1296, v472, v451);
														(v450, v451, v452, v453, v454, v455, v456, v457, v458, v459, v460, v461, v462, v463) = (v1296, v1299, v1122, v516, v517, v518, v519, v829, v922, v1015, v1108, v1293, v1294, v1121);
														continue 'l22;
													} else {
														(v466, v467, v468) = (v1121, v1293, v1294);
														break 'b33;
													}
												}
											}
										}
									}
								}
							} else {
								(v466, v467, v468) = (v463, v461, v462);
								break 'b33;
							}
						} else {
							(v466, v467, v468) = (v463, v461, v462);
							break 'b33;
						}
					}
					v469 = bic_r(v149, v111);
					v470 = any(&v469);
					if v470 {
						v1303 = ceq_r(v466, R([vdupq_n_u32(0); 2]));
						v1304 = and_r(v469, v1303);
						v1305 = any(&v1304);
						if v1305 {
							(v1310, v1311, v1312, v1313, v1314, v1315) = (v1304, v451, v35, splat(if v59 { u32::MAX } else { 0 }), v467, v468);
							'l56: loop {
								v1316 = any(&v1310);
								if v1316 {
									v1319 = clt_r(v1311, v147);
									v1320 = and_r(v1310, v1319);
									v1321 = any(&v1320);
									if v1321 {
										v1325 = mul64(cat_w(v1311, R([vdupq_n_u32(0); 2])), splat64(4u64 as u64));
										v1327 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = gather_u32((0u64.wrapping_add((v24 as u64))) as *const u32, v1311.0[r], v1320.0[r]); r += 1; } R(_o) };
										(v1330, v1331, v1332, v1333) = (v1320, (0i64 as i32), v1327, v1313);
										'l85: loop {
											'b112: {
												v1334 = any(&v1330);
												if v1334 {
													'b125: {
														v1350 = (v1331 as u32);
														v1351 = (v1350 < v67);
														if v1351 {
															v1355 = bsl_r(v1330, ({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vcgeq_s32(vreinterpretq_s32_u32(v1332.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r])); r += 1; } R(_o) }), splat(if v1351 { u32::MAX } else { 0 }));
															v1358 = v1355;
															break 'b125;
														} else {
															v1358 = splat(if v1351 { u32::MAX } else { 0 });
															break 'b125;
														}
													}
													v1359 = v1358;
													v1360 = and_r(v1330, v1359);
													v1361 = any(&v1360);
													if v1361 {
														'b165: {
															v1364 = mul_r(v1332, splat(2u32 as u32));
															v1366 = mul64(cat_w(v1364, R([vdupq_n_u32(0); 2])), splat64(8u64 as u64));
															v1368 = ld_u64((0u64.wrapping_add((v21 as u64))) as *const u8, ix_on(v1360, v1364), 8);
															v1369 = v21.wrapping_add(8u64);
															v1371 = ld_u64((0u64.wrapping_add((v1369 as u64))) as *const u8, ix_on(v1360, v1364), 8);
															v1372 = lo::<2, 4>(v1368);
															v1374 = lo::<2, 4>(shr64(v1368, (32u64 as u32) % 64));
															v1375 = and_r(v1372, splat(65535u32 as u32));
															v1376 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(v1372.0[r], vdupq_n_s32(-(((24u32 as u32) % 32) as i32))); r += 1; } R(_o) };
															v1378 = clt_r(v1375, splat(4u32 as u32));
															v1379 = bic_r(v1360, v1378);
															v1380 = bsl_r(v1379, v130, v129);
															v1384 = and_r(({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(v1380.0[r], vnegq_s32(vreinterpretq_s32_u32(vandq_u32(({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(and_r(v1375, splat(3u32 as u32)).0[r], vdupq_n_s32((((3u32 as u32) % 32) as i32))); r += 1; } R(_o) }).0[r], vdupq_n_u32(31))))); r += 1; } R(_o) }), splat(255u32 as u32));
															v1386 = clt_r(v1376, splat(2u32 as u32));
															v1387 = and_r(v1360, v1386);
															v1388 = bic_r(v1360, v1386);
															v1390 = ceq_r(v1376, splat(1u32 as u32));
															v1391 = bic_r(v1387, v1390);
															v1393 = and_r(clt_r(v1384, v1374), splat(1));
															v1398 = bsl_r(v1387, cne_r(bsl_r(v1391, and_r(ceq_r(v1384, v1374), splat(1)), v1393), R([vdupq_n_u32(0); 2])), v1333);
															v1399 = any(&v1388);
															if v1399 {
																v1405 = add64(splat64(v22 as u64), mul64(cat_w(mul_r(v1374, splat(16u32 as u32)), R([vdupq_n_u32(0); 2])), splat64(4u64 as u64)));
																v1407 = and_r(v1384, splat(0xffff));
																v1408 = clt_r(v1407, splat(512u32 as u32));
																v1409 = v1408;
																v1410 = and_r(v1388, v1409);
																v1415 = lda_u32(add64(v1405, mul64(cat_w(({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(v1407.0[r], vdupq_n_s32(-(((5u32 as u32) % 32) as i32))); r += 1; } R(_o) }), R([vdupq_n_u32(0); 2])), splat64(4u64 as u64))), v1410);
																v1421 = bsl_r(v1388, and_r(v1408, cne_r(and_r(({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(v1415.0[r], vnegq_s32(vreinterpretq_s32_u32(vandq_u32(and_r(v1407, splat(31u32 as u32)).0[r], vdupq_n_u32(31))))); r += 1; } R(_o) }), splat(1u32 as u32)), splat(0u32 as u32))), v1398);
																v1424 = v1421;
																break 'b165;
															} else {
																v1424 = v1398;
																break 'b165;
															}
														}
														v1425 = v1424;
														v1426 = bic_r(v1360, v1425);
														v1427 = lo::<2, 4>(v1371);
														v1432 = bsl_r(v1360, bsl_r(v1426, (lo::<2, 4>(shr64(v1371, (32u64 as u32) % 64))), v1427), v1332);
														v1433 = bic_r(v1360, v111);
														v1434 = any(&v1433);
														if v1434 {
															v1437 = (v1350.wrapping_add(1u32) as i32);
															(v1330, v1331, v1332, v1333) = (v1433, v1437, v1432, v1424);
															continue 'l85;
														} else {
															(v1336, v1337) = (v1432, v1424);
															break 'b112;
														}
													} else {
														(v1336, v1337) = (v1332, v1333);
														break 'b112;
													}
												} else {
													(v1336, v1337) = (v1332, v1333);
													break 'b112;
												}
											}
											'b141: {
												v1338 = bic_r(v1320, v111);
												v1340 = ({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vcgeq_s32(vreinterpretq_s32_u32(v1336.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r])); r += 1; } R(_o) });
												v1341 = and_r(v1338, v1340);
												v1342 = f32::from_bits(2143289344u32 as u32);
												v1343 = bsl_r(v1341, splat(v1342.to_bits()), v1314);
												v1344 = bsl_r(v1341, splat(v1342.to_bits()), v1315);
												v1345 = orr_r(v1312, v1341);
												v1346 = bic_r(v1338, v1345);
												v1347 = bic_r(v1346, v111);
												v1348 = any(&v1347);
												if v1348 {
													v1443 = sub_r(R([vdupq_n_u32(0); 2]), add_r(v1336, splat((1i64 as i32) as u32)));
													v1445 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = gather_u32((0u64.wrapping_add((v25 as u64))) as *const u32, v1311.0[r], v1347.0[r]); r += 1; } R(_o) };
													v1446 = v1443;
													v1450 = ld_u64((0u64.wrapping_add((v26 as u64))) as *const u8, ix_on(v1347, v1446), 8);
													v1453 = ((lo::<2, 4>(v1450)));
													v1454 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vfmaq_f32_bits(v1445.0[r], v1453.0[r], v1344.0[r]); r += 1; } R(_o) };
													v1455 = bsl_r(v1347, v1454, v1344);
													v1459 = ((lo::<2, 4>(shr64(v1450, (32u64 as u32) % 64))));
													v1460 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vfmaq_f32_bits(v1445.0[r], v1459.0[r], v1343.0[r]); r += 1; } R(_o) };
													v1461 = bsl_r(v1347, v1460, v1343);
													(v1464, v1465) = (v1461, v1455);
													break 'b141;
												} else {
													(v1464, v1465) = (v1343, v1344);
													break 'b141;
												}
											}
											v1466 = bic_r(v1320, v1345);
											v1467 = bic_r(v1466, v111);
											v1468 = any(&v1467);
											if v1468 {
												v1471 = bsl_r(v1467, add_r(v1311, splat(1u32 as u32)), v1311);
												(v1310, v1311, v1312, v1313, v1314, v1315) = (v1467, v1471, v1345, v1337, v1464, v1465);
												continue 'l56;
											} else {
												(v446, v447) = (v1464, v1465);
												break 'b23;
											}
										}
									} else {
										(v446, v447) = (v1314, v1315);
										break 'b23;
									}
								} else {
									(v446, v447) = (v1314, v1315);
									break 'b23;
								}
							}
						} else {
							(v446, v447) = (v467, v468);
							break 'b23;
						}
					} else {
						(v446, v447) = (v467, v468);
						break 'b23;
					}
				}
			} else {
				(v446, v447) = (splat(f32::from_bits(0u32).to_bits()), splat(f32::from_bits(0u32).to_bits()));
				break 'b23;
			}
		}
		'b35: {
			v448 = any(&v150);
			if v448 {
				(v1479, v1480, v1481, v1482, v1483, v1484) = (v150, v142, v35, splat(if v59 { u32::MAX } else { 0 }), v446, v447);
				'l34: loop {
					v1485 = any(&v1479);
					if v1485 {
						v1488 = clt_r(v1480, v147);
						v1489 = and_r(v1479, v1488);
						v1490 = any(&v1489);
						if v1490 {
							'b67: {
								v1494 = mul64(cat_w(v1480, R([vdupq_n_u32(0); 2])), splat64(4u64 as u64));
								v1496 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = gather_u32((0u64.wrapping_add((v24 as u64))) as *const u32, v1480.0[r], v1489.0[r]); r += 1; } R(_o) };
								if v1490 {
									if ((0u32 < v67)) {
										(v1499, v1500, v1501, v1502, v1503) = (v1489, v1496, v35, v1482, (0i64 as i32));
										'l75: loop {
											'b100: {
												v1505 = ({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vcltq_s32(vreinterpretq_s32_u32(v1500.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r])); r += 1; } R(_o) });
												v1506 = and_r(v1499, v1505);
												v1507 = orr_r(v1501, v1506);
												v1508 = bic_r(v1499, v1507);
												v1509 = bic_r(v1508, v111);
												v1510 = any(&v1509);
												if v1510 {
													'b113: {
														v1525 = mul_r(v1500, splat(2u32 as u32));
														v1527 = mul64(cat_w(v1525, R([vdupq_n_u32(0); 2])), splat64(8u64 as u64));
														v1529 = ld_u64((0u64.wrapping_add((v21 as u64))) as *const u8, ix_on(v1509, v1525), 8);
														v1530 = v21.wrapping_add(8u64);
														v1532 = ld_u64((0u64.wrapping_add((v1530 as u64))) as *const u8, ix_on(v1509, v1525), 8);
														v1533 = lo::<2, 4>(v1529);
														v1535 = lo::<2, 4>(shr64(v1529, (32u64 as u32) % 64));
														v1536 = and_r(v1533, splat(65535u32 as u32));
														v1537 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(v1533.0[r], vdupq_n_s32(-(((24u32 as u32) % 32) as i32))); r += 1; } R(_o) };
														if v121 {
															v1543 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(v1536.0[r], vdupq_n_s32(-(((1u32 as u32) % 32) as i32))); r += 1; } R(_o) };
															v1547 = and_r(sub_r(R([vdupq_n_u32(0); 2]), and_r(ceq_r(v1543, splat(0u32 as u32)), splat(1))), v131);
															v1552 = orr_r(v1547, and_r(sub_r(R([vdupq_n_u32(0); 2]), and_r(ceq_r(v1543, splat(1u32 as u32)), splat(1))), v132));
															v1557 = orr_r(v1552, and_r(sub_r(R([vdupq_n_u32(0); 2]), and_r(ceq_r(v1543, splat(2u32 as u32)), splat(1))), v133));
															v1562 = orr_r(v1557, and_r(sub_r(R([vdupq_n_u32(0); 2]), and_r(ceq_r(v1543, splat(3u32 as u32)), splat(1))), v134));
															v1566 = and_r(({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(v1562.0[r], vnegq_s32(vreinterpretq_s32_u32(vandq_u32(({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(and_r(v1536, splat(1u32 as u32)).0[r], vdupq_n_s32((((4u32 as u32) % 32) as i32))); r += 1; } R(_o) }).0[r], vdupq_n_u32(31))))); r += 1; } R(_o) }), splat(65535u32 as u32));
															v1569 = v1566;
															break 'b113;
														} else {
															if v122 {
																v1578 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(v1536.0[r], vdupq_n_s32(-(((1u32 as u32) % 32) as i32))); r += 1; } R(_o) };
																v1582 = and_r(sub_r(R([vdupq_n_u32(0); 2]), and_r(ceq_r(v1578, splat(0u32 as u32)), splat(1))), v131);
																v1587 = orr_r(v1582, and_r(sub_r(R([vdupq_n_u32(0); 2]), and_r(ceq_r(v1578, splat(1u32 as u32)), splat(1))), v132));
																v1592 = orr_r(v1587, and_r(sub_r(R([vdupq_n_u32(0); 2]), and_r(ceq_r(v1578, splat(2u32 as u32)), splat(1))), v133));
																v1597 = orr_r(v1592, and_r(sub_r(R([vdupq_n_u32(0); 2]), and_r(ceq_r(v1578, splat(3u32 as u32)), splat(1))), v134));
																v1602 = orr_r(v1597, and_r(sub_r(R([vdupq_n_u32(0); 2]), and_r(ceq_r(v1578, splat(4u32 as u32)), splat(1))), v135));
																v1607 = orr_r(v1602, and_r(sub_r(R([vdupq_n_u32(0); 2]), and_r(ceq_r(v1578, splat(5u32 as u32)), splat(1))), v136));
																v1612 = orr_r(v1607, and_r(sub_r(R([vdupq_n_u32(0); 2]), and_r(ceq_r(v1578, splat(6u32 as u32)), splat(1))), v137));
																v1617 = orr_r(v1612, and_r(sub_r(R([vdupq_n_u32(0); 2]), and_r(ceq_r(v1578, splat(7u32 as u32)), splat(1))), v138));
																v1621 = and_r(({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(v1617.0[r], vnegq_s32(vreinterpretq_s32_u32(vandq_u32(({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(and_r(v1536, splat(1u32 as u32)).0[r], vdupq_n_s32((((4u32 as u32) % 32) as i32))); r += 1; } R(_o) }).0[r], vdupq_n_u32(31))))); r += 1; } R(_o) }), splat(65535u32 as u32));
																v1569 = v1621;
																break 'b113;
															} else {
																v1626 = add64(splat64(v19 as u64), mul64(cat_w(mul_r(v1536, splat(v69 as u32)), R([vdupq_n_u32(0); 2])), splat64(4u64 as u64)));
																v1630 = ifca963d18bbb8363(cx, fp.wrapping_add(27136), v1509, v1626, and_r(and_r(({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(v1533.0[r], vdupq_n_s32(-(((16u32 as u32) % 32) as i32))); r += 1; } R(_o) }), splat(255u32 as u32)), splat(0xffff)), v118);
																v1631 = v1630;
																v1569 = v1631;
																break 'b113;
															}
														}
													}
													'b144: {
														v1571 = ceq_r(v1537, splat(1u32 as u32));
														v1572 = and_r(v1509, v1571);
														v1573 = bic_r(v1509, v1571);
														v1575 = bsl_r(v1572, clt_r(v1569, v1535), v1502);
														v1576 = any(&v1573);
														if v1576 {
															v1634 = ceq_r(v1537, splat(0u32 as u32));
															v1635 = and_r(v1573, v1634);
															v1636 = bic_r(v1573, v1634);
															v1638 = bsl_r(v1635, ceq_r(v1569, v1535), v1575);
															v1639 = any(&v1636);
															if v1639 {
																v1655 = add64(splat64(v22 as u64), mul64(cat_w(mul_r(v1535, splat(16u32 as u32)), R([vdupq_n_u32(0); 2])), splat64(4u64 as u64)));
																v1657 = and_r(v1569, splat(0xffff));
																v1658 = clt_r(v1657, splat(512u32 as u32));
																v1659 = v1658;
																v1660 = and_r(v1636, v1659);
																v1665 = lda_u32(add64(v1655, mul64(cat_w(({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(v1657.0[r], vdupq_n_s32(-(((5u32 as u32) % 32) as i32))); r += 1; } R(_o) }), R([vdupq_n_u32(0); 2])), splat64(4u64 as u64))), v1660);
																v1671 = bsl_r(v1636, and_r(v1658, cne_r(and_r(({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(v1665.0[r], vnegq_s32(vreinterpretq_s32_u32(vandq_u32(and_r(v1657, splat(31u32 as u32)).0[r], vdupq_n_u32(31))))); r += 1; } R(_o) }), splat(1u32 as u32)), splat(0u32 as u32))), v1638);
																v1642 = v1671;
																break 'b144;
															} else {
																v1642 = v1638;
																break 'b144;
															}
														} else {
															v1642 = v1575;
															break 'b144;
														}
													}
													v1643 = v1642;
													v1644 = bic_r(v1509, v1643);
													v1645 = lo::<2, 4>(v1532);
													v1650 = bsl_r(v1509, bsl_r(v1644, (lo::<2, 4>(shr64(v1532, (32u64 as u32) % 64))), v1645), v1500);
													(v1540, v1541) = (v1650, v1642);
													break 'b100;
												} else {
													(v1540, v1541) = (v1500, v1502);
													break 'b100;
												}
											}
											if v1510 {
												v1676 = ((((v1503 as u32)).wrapping_add(1u32)) as i32);
												if v1510 {
													if ((((v1676 as u32)) < v67)) {
														(v1499, v1500, v1501, v1502, v1503) = (v1509, v1540, v1507, v1541, v1676);
														continue 'l75;
													} else {
														(v1512, v1513) = (v1540, v1541);
														break 'b67;
													}
												} else {
													(v1512, v1513) = (v1540, v1541);
													break 'b67;
												}
											} else {
												(v1512, v1513) = (v1540, v1541);
												break 'b67;
											}
										}
									} else {
										(v1512, v1513) = (v1496, v1482);
										break 'b67;
									}
								} else {
									(v1512, v1513) = (v1496, v1482);
									break 'b67;
								}
							}
							'b90: {
								v1514 = bic_r(v1489, v111);
								v1515 = any(&v1514);
								if v1515 {
									v1686 = ({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vcgeq_s32(vreinterpretq_s32_u32(v1512.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r])); r += 1; } R(_o) });
									v1687 = and_r(v1514, v1686);
									v1688 = f32::from_bits(2143289344u32 as u32);
									v1689 = bsl_r(v1687, splat(v1688.to_bits()), v1483);
									v1690 = bsl_r(v1687, splat(v1688.to_bits()), v1484);
									v1691 = orr_r(v1481, v1687);
									v1692 = bic_r(v1514, v1691);
									v1693 = bic_r(v1692, v111);
									v1694 = any(&v1693);
									if v1694 {
										v1707 = sub_r(R([vdupq_n_u32(0); 2]), add_r(v1512, splat((1i64 as i32) as u32)));
										v1709 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = gather_u32((0u64.wrapping_add((v25 as u64))) as *const u32, v1480.0[r], v1693.0[r]); r += 1; } R(_o) };
										v1710 = v1707;
										v1714 = ld_u64((0u64.wrapping_add((v26 as u64))) as *const u8, ix_on(v1693, v1710), 8);
										v1717 = ((lo::<2, 4>(v1714)));
										v1718 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vfmaq_f32_bits(v1709.0[r], v1717.0[r], v1690.0[r]); r += 1; } R(_o) };
										v1719 = bsl_r(v1693, v1718, v1690);
										v1723 = ((lo::<2, 4>(shr64(v1714, (32u64 as u32) % 64))));
										v1724 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vfmaq_f32_bits(v1709.0[r], v1723.0[r], v1689.0[r]); r += 1; } R(_o) };
										v1725 = bsl_r(v1693, v1724, v1689);
										(v1697, v1698, v1699) = (v1691, v1725, v1719);
										break 'b90;
									} else {
										(v1697, v1698, v1699) = (v1691, v1689, v1690);
										break 'b90;
									}
								} else {
									(v1697, v1698, v1699) = (v1481, v1483, v1484);
									break 'b90;
								}
							}
							v1700 = bic_r(v1489, v1697);
							v1701 = bic_r(v1700, v111);
							v1702 = any(&v1701);
							if v1702 {
								v1728 = add_r(v1480, splat(1u32 as u32));
								(v1479, v1480, v1481, v1482, v1483, v1484) = (v1701, v1728, v1697, v1513, v1698, v1699);
								continue 'l34;
							} else {
								(v1476, v1477) = (v1699, v1698);
								break 'b35;
							}
						} else {
							(v1476, v1477) = (v1484, v1483);
							break 'b35;
						}
					} else {
						(v1476, v1477) = (v1484, v1483);
						break 'b35;
					}
				}
			} else {
				(v1476, v1477) = (v447, v446);
				break 'b35;
			}
		}
		if v113 {
			v1731 = mul_r(splat(2u32 as u32), v120);
			{ let (v, ix, km): (R<2>, R<2>, R<2>) = (v1476, v1731, v112); for r in 0..2 { scatter_u32((0u64.wrapping_add((v27 as u64))) as *mut u32, ix.0[r], v.0[r], km.0[r]); } }
			v1736 = add_r(v1731, splat(1u32 as u32));
			{ let (v, ix, km): (R<2>, R<2>, R<2>) = (v1477, v1736, v112); for r in 0..2 { scatter_u32((0u64.wrapping_add((v27 as u64))) as *mut u32, ix.0[r], v.0[r], km.0[r]); } }
			return;
		} else {
			return;
		}
	} else {
		return;
	}
}

/// `decompressRowsKernel`'s chunk of some lanes.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn iecdf42b89a548071(cx: Cx, k: R<2>) {
	let (fp, cx) = (cx.fp, &cx);
	let mut v7: R<2>;
	let mut v8: u64;
	let mut v9: u64;
	let mut v10: u64;
	let mut v11: u64;
	let mut v12: u64;
	let mut v13: u64;
	let mut v14: u32;
	let mut v27: f32;
	let mut v32: u32;
	let mut v33: bool;
	let mut v34: u32;
	let mut v36: u16;
	let mut v38: u16;
	let mut v40: u32;
	let mut v42: i32;
	let mut v44: f32;
	let mut v46: u32;
	let mut v47: bool;
	let mut v49: u32;
	let mut v53: u32;
	let mut v58: u32;
	let mut v63: u32;
	let mut v77: R<2>;
	let mut v67: u32;
	let mut v72: u32;
	let mut v82: u32;
	let mut v83: u32;
	let mut v84: u32;
	let mut v88: u32;
	let mut v86: u32;
	let mut v89: i32;
	let mut v91: i32;
	let mut v93: u32;
	let mut v96: u64;
	let mut v102: u64;
	let mut v100: u64;
	let mut v103: u32;
	let mut v106: u32;
	let mut v111: u32;
	let mut v109: u32;
	let mut v112: u32;
	let mut v115: u32;
	let mut v120: u32;
	let mut v118: u32;
	let mut v122: u64;
	let mut v124: R<2>;
	let mut v125: R<2>;
	let mut v126: R<2>;
	let mut v127: R<2>;
	let mut v128: R<2>;
	let mut v129: R<2>;
	let mut v130: R<2>;
	let mut v131: R<2>;
	let mut v132: bool;
	let mut v135: R<2>;
	let mut v136: R<2>;
	let mut v137: bool;
	let mut v140: i64;
	let mut v142: R<4>;
	let mut v144: R<2>;
	let mut v148: R<2>;
	let mut v150: R<2>;
	let mut v151: R<2>;
	let mut v152: R<2>;
	let mut v153: bool;
	let mut v157: R<2>;
	let mut v158: R<2>;
	let mut v162: R<4>;
	let mut v164: R<4>;
	let mut v166: R<2>;
	let mut v167: R<2>;
	let mut v168: bool;
	let mut v171: R<4>;
	let mut v174: R<2>;
	let mut v178: R<4>;
	let mut v182: R<4>;
	let mut v185: R<4>;
	let mut v187: R<4>;
	let mut v189: R<4>;
	let mut v194: R<4>;
	let mut v192: R<4>;
	let mut v196: R<2>;
	let mut v197: u64;
	let mut v198: R<4>;
	let mut v201: R<2>;
	let mut v205: R<2>;
	let mut v209: R<2>;
	let mut v210: R<2>;
	let mut v213: R<2>;
	let mut v214: R<4>;
	let mut v221: R<4>;
	let mut v224: R<2>;
	let mut v226: R<2>;
	let mut v228: R<2>;
	let mut v229: R<2>;
	let mut v230: R<2>;
	let mut v231: R<2>;
	let mut v235: R<2>;
	let mut v249: R<2>;
	let mut v255: R<2>;
	let mut v251: R<2>;
	let mut v252: R<2>;
	let mut v253: R<2>;
	let mut v242: R<2>;
	let mut v244: f32;
	let mut v256: R<2>;
	let mut v259: R<4>;
	let mut v261: R<2>;
	let mut v263: R<2>;
	let mut v266: R<4>;
	let mut v270: R<2>;
	'b5: {
		v7 = k;
		v8 = (*cx.argv.add(0) as u64);
		v9 = (*cx.argv.add(1) as *const u64).read_unaligned();
		v10 = (*cx.argv.add(2) as *const u64).read_unaligned();
		v11 = (*cx.argv.add(3) as *const u64).read_unaligned();
		v12 = (*cx.argv.add(4) as *const u64).read_unaligned();
		v13 = (*cx.argv.add(5) as *const u64).read_unaligned();
		v14 = (*cx.argv.add(6) as *const u32).read_unaligned();
		v27 = 0.0f32;
		v32 = 0u32;
		v33 = false;
		v34 = (((v8 as u64)) as *const u32).read_unaligned();
		v36 = (((v8.wrapping_add(4u64) as u64)) as *const u16).read_unaligned();
		v38 = (((v8.wrapping_add(6u64) as u64)) as *const u16).read_unaligned();
		v40 = (((v8.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
		v42 = (((v8.wrapping_add(12u64) as u64)) as *const i32).read_unaligned();
		v44 = (((v8.wrapping_add(16u64) as u64)) as *const f32).read_unaligned();
		v46 = (((v8.wrapping_add(20u64) as u64)) as *const u32).read_unaligned();
		v47 = (v13 != 0);
		if v47 {
			v49 = (if (0u32 as usize) < 3 { cx.l.group[(0u32 as usize)] } else { 0 }) as u32;
			v53 = (((v13.wrapping_add((((v14 as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			if ((v49 >= v53)) {
				return;
			} else {
				v58 = (if (1u32 as usize) < 3 { cx.l.group[(1u32 as usize)] } else { 0 }) as u32;
				v63 = (((v13.wrapping_add((((v14.wrapping_add(1u32) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
				if ((v58 >= v63)) {
					return;
				} else {
					v67 = (if (2u32 as usize) < 3 { cx.l.group[(2u32 as usize)] } else { 0 }) as u32;
					v72 = (((v13.wrapping_add((((v14.wrapping_add(2u32) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
					if ((v67 >= v72)) {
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
	'b12: {
		v77 = iota(cx.lid0.wrapping_add(cx.l.group[0].wrapping_mul(cx.l.block[0])));
		if v47 {
			v82 = (((v13.wrapping_add((((v14 as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v83 = (if (0u32 as usize) < 3 { cx.l.block[(0u32 as usize)] } else { 1 }) as u32;
			v84 = v82.wrapping_mul(v83);
			v88 = v84;
			break 'b12;
		} else {
			v86 = (if (0u32 as usize) < 3 { cx.l.groups[(0u32 as usize)].wrapping_mul(cx.l.block[(0u32 as usize)]) } else { 1 }) as u32;
			v88 = v86;
			break 'b12;
		}
	}
	'b15: {
		v89 = (v36 as i32);
		v91 = v89.wrapping_add(((v38 as i32)));
		v93 = (v91.wrapping_add((1i64 as i32)) as u32);
		if ((v93 >= 64u32)) {
			v96 = ((-1i64 as i32) as u64);
			v102 = v96;
			break 'b15;
		} else {
			v100 = 1u64.wrapping_shl(((v93 as u64)) as u32).wrapping_sub(1u64);
			v102 = v100;
			break 'b15;
		}
	}
	'b18: {
		v103 = (v38 as u32);
		if ((v103 >= 32u32)) {
			v106 = ((-1i64 as i32) as u32);
			v111 = v106;
			break 'b18;
		} else {
			v109 = 1u32.wrapping_shl(v103 as u32).wrapping_sub(1u32);
			v111 = v109;
			break 'b18;
		}
	}
	'b21: {
		v112 = (v36 as u32);
		if ((v112 >= 32u32)) {
			v115 = ((-1i64 as i32) as u32);
			v120 = v115;
			break 'b21;
		} else {
			v118 = 1u32.wrapping_shl(v112 as u32).wrapping_sub(1u32);
			v120 = v118;
			break 'b21;
		}
	}
	v122 = 1u64.wrapping_shl(((v91 as u64)) as u32);
	(v124, v125, v126, v127, v128, v129, v130, v131) = (v7, v77, splat(v32 as u32), splat(v27.to_bits()), splat(if v33 { u32::MAX } else { 0 }), splat(v32 as u32), splat(v27.to_bits()), splat(if v33 { u32::MAX } else { 0 }));
	'l22: loop {
		v132 = any(&v124);
		if v132 {
			v135 = clt_r(v125, splat(v40 as u32));
			v136 = and_r(v124, v135);
			v137 = any(&v136);
			if v137 {
				'b31: {
					v140 = (v93 as i64);
					v142 = mul64(splat64(v140 as u64), cat_w(v125, R([vdupq_n_u32(0); 2])));
					v144 = lo::<2, 4>(sar64(v142, ((6i64 as i64) as u32) % 64));
					v148 = lo::<2, 4>(sub64(v142, cat_w(({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(v144.0[r], vdupq_n_s32((((6u32 as u32) % 32) as i32))); r += 1; } R(_o) }), R([vdupq_n_u32(0); 2]))));
					v150 = cge_r(v144, splat(v34 as u32));
					v151 = and_r(v136, v150);
					v152 = bic_r(v136, v151);
					v153 = any(&v152);
					if v153 {
						'b32: {
							v157 = min_r(splat(v93 as u32), sub_r(splat(64u32 as u32), v148));
							v158 = sub_r(splat(v93 as u32), v157);
							v162 = ld_u64((0u64.wrapping_add((v9 as u64))) as *const u8, ix_on(v152, v144), 8);
							v164 = shrv64(v162, and_r(lo::<2, 4>(cat_w(v148, R([vdupq_n_u32(0); 2]))), splat(63)));
							v166 = cgt_r(v158, splat(0u32 as u32));
							v167 = and_r(v152, v166);
							v168 = any(&v167);
							if v168 {
								v174 = add_r(v144, splat(1u32 as u32));
								v178 = ld_u64((0u64.wrapping_add((v9 as u64))) as *const u8, ix_on(v167, v174), 8);
								v182 = bsl_w(v167, orr_r(v164, shlv64(v178, and_r(lo::<2, 4>(cat_w(v157, R([vdupq_n_u32(0); 2]))), splat(63)))), v164);
								v185 = v182;
								break 'b32;
							} else {
								v185 = v164;
								break 'b32;
							}
						}
						v187 = bsl_w(v152, and_r(v185, splat64(v102 as u64)), splat64(0u64 as u64));
						v171 = v187;
						break 'b31;
					} else {
						v171 = splat64(0u64 as u64);
						break 'b31;
					}
				}
				'b35: {
					if ((v103 == 0u32)) {
						v189 = cat_w(v125, R([vdupq_n_u32(0); 2]));
						v194 = v189;
						break 'b35;
					} else {
						v192 = and_r(v171, splat64(((v111 as u64)) as u64));
						v194 = v192;
						break 'b35;
					}
				}
				'b38: {
					v196 = bsl_r(v136, (lo::<2, 4>(v194)), v126);
					v197 = (v38 as u64);
					v198 = shr64(v171, (v197 as u32) % 64);
					v201 = lo::<2, 4>(and_r(v198, splat64(((v120 as u64)) as u64)));
					if ((v42 == (0i64 as i32))) {
						v205 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vfmulq_f32_bits(({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vcvtq_f32_u32_bits(v201.0[r]); r += 1; } R(_o) }).0[r], splat(v44.to_bits()).0[r]); r += 1; } R(_o) };
						v209 = v205;
						break 'b38;
					} else {
						if ((v42 == (2i64 as i32))) {
							v235 = v201;
							v209 = v235;
							break 'b38;
						} else {
							if ((v42 == (1i64 as i32))) {
								v242 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = gather_u32((0u64.wrapping_add((v10 as u64))) as *const u32, v201.0[r], v136.0[r]); r += 1; } R(_o) };
								v209 = v242;
								break 'b38;
							} else {
								v244 = f32::from_bits(2139095040u32 as u32);
								v209 = splat(v244.to_bits());
								break 'b38;
							}
						}
					}
				}
				'b45: {
					v210 = bsl_r(v136, v209, v127);
					v213 = bsl_r(v136, ne64(and_r(v171, splat64(v122 as u64)), splat64(0u64 as u64)), v128);
					v214 = fla((fp as u64).wrapping_add(16896), 4);
					{ let v = v196; { let o: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(16896).wrapping_add(0u64)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let w: R<2> = bsl_r(v136, v, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(16896).wrapping_add(0u64)).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } }
					{ let v = v210; { let o: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(16896).wrapping_add(128u64)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let w: R<2> = bsl_r(v136, v, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(16896).wrapping_add(128u64)).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } }
					{ let v = and_r(v213, splat(1)); stj_u8(v136, v, |j| (((fp as u64).wrapping_add(16896).wrapping_add(256u64)).wrapping_add(0).wrapping_add(j as u64 * 4)) as *mut u8); }
					v221 = fla((fp as u64).wrapping_add(11008), 4);
					cpyw((fp as u64).wrapping_add(11008), (fp as u64).wrapping_add(16896), &v136, 12);
					v224 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(11008).wrapping_add(0u64)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) };
					v226 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(11008).wrapping_add(128u64)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) };
					v228 = cne_r(ld_u8((((fp as u64).wrapping_add(11008).wrapping_add(256u64)).wrapping_add(0)) as *const u8, iota(0), 4), R([vdupq_n_u32(0); 2]));
					v229 = bsl_r(v136, v224, v129);
					v230 = bsl_r(v136, v226, v130);
					v231 = bsl_r(v136, v228, v131);
					if ((v46 != 0u32)) {
						v249 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = gather_u32((0u64.wrapping_add((v11 as u64))) as *const u32, v229.0[r], v136.0[r]); r += 1; } R(_o) };
						v255 = v249;
						break 'b45;
					} else {
						v251 = v231;
						v252 = bic_r(v136, v251);
						v253 = bsl_r(v252, splat(f32::from_bits(0u32).to_bits()), splat(f32::from_bits(1065353216u32).to_bits()));
						v255 = v253;
						break 'b45;
					}
				}
				v256 = mul_r(splat(2u32 as u32), v125);
				v259 = add64(splat64(v12 as u64), mul64(cat_w(v256, R([vdupq_n_u32(0); 2])), splat64(4u64 as u64)));
				v261 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vfmaq_f32_bits(eor_r(v230, splat(0x8000_0000u32)).0[r], v255.0[r], v230.0[r]); r += 1; } R(_o) };
				{ let (v, ix, km): (R<2>, R<2>, R<2>) = (v261, v256, v136); for r in 0..2 { scatter_u32((0u64.wrapping_add((v12 as u64))) as *mut u32, ix.0[r], v.0[r], km.0[r]); } }
				v263 = add_r(v256, splat(1u32 as u32));
				v266 = add64(splat64(v12 as u64), mul64(cat_w(v263, R([vdupq_n_u32(0); 2])), splat64(4u64 as u64)));
				{ let (v, ix, km): (R<2>, R<2>, R<2>) = (({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vfmulq_f32_bits(v230.0[r], v255.0[r]); r += 1; } R(_o) }), v263, v136); for r in 0..2 { scatter_u32((0u64.wrapping_add((v12 as u64))) as *mut u32, ix.0[r], v.0[r], km.0[r]); } }
				if v137 {
					v270 = add_r(v125, splat(v88 as u32));
					(v124, v125, v126, v127, v128, v129, v130, v131) = (v136, v270, v196, v210, v213, v229, v230, v231);
					continue 'l22;
				} else {
					return;
				}
			} else {
				return;
			}
		} else {
			return;
		}
	}
}

/// `initBatchTreesKernel`'s chunk of every lane.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn iedf93d35d26ee94d(cx: Cx) {
	let (fp, cx) = (cx.fp, &cx);
	let mut v1: R<2>;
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
	let mut v15: u32;
	let mut v28: u32;
	let mut v30: u32;
	let mut v32: u32;
	let mut v34: u32;
	let mut v36: u32;
	let mut v38: u32;
	let mut v40: u32;
	let mut v43: u32;
	let mut v47: u32;
	let mut v52: u32;
	let mut v57: u32;
	let mut v71: R<2>;
	let mut v72: u32;
	let mut v61: u32;
	let mut v66: u32;
	let mut v76: R<4>;
	let mut v80: R<4>;
	let mut v82: R<4>;
	let mut v84: u64;
	let mut v85: u64;
	let mut v88: u32;
	let mut v90: R<2>;
	let mut v91: bool;
	let mut v92: R<2>;
	let mut v93: bool;
	let mut v266: u32;
	let mut v268: R<2>;
	let mut v275: R<2>;
	let mut v276: bool;
	let mut v97: R<2>;
	let mut v188: u32;
	let mut v106: R<2>;
	let mut v107: bool;
	let mut v197: R<2>;
	let mut v198: bool;
	let mut v110: u32;
	let mut v200: u32;
	let mut v119: R<2>;
	let mut v120: bool;
	let mut v209: R<2>;
	let mut v210: bool;
	let mut v122: u32;
	let mut v131: R<2>;
	let mut v132: bool;
	let mut v219: R<4>;
	let mut v217: u64;
	let mut v222: u64;
	let mut v225: u64;
	let mut v230: R<4>;
	let mut v232: R<4>;
	let mut v234: R<4>;
	let mut v236: R<4>;
	let mut v238: R<4>;
	let mut v240: R<4>;
	let mut v242: R<4>;
	let mut v244: u64;
	let mut v141: R<4>;
	let mut v139: u64;
	let mut v248: u64;
	let mut v145: u64;
	let mut v148: u64;
	let mut v153: R<4>;
	let mut v155: R<4>;
	let mut v157: R<4>;
	let mut v159: R<4>;
	let mut v161: R<4>;
	let mut v163: R<4>;
	let mut v165: R<4>;
	let mut v167: u64;
	let mut v259: u64;
	let mut v171: u64;
	let mut v182: u64;
	'b5: {
		v1 = R([vdupq_n_u32(u32::MAX); 2]);
		v2 = (*cx.argv.add(0) as u64);
		v3 = (*cx.argv.add(1) as *const u64).read_unaligned();
		v4 = (*cx.argv.add(2) as *const u64).read_unaligned();
		v5 = (*cx.argv.add(3) as *const u64).read_unaligned();
		v6 = (*cx.argv.add(4) as *const u64).read_unaligned();
		v7 = (*cx.argv.add(5) as *const u64).read_unaligned();
		v8 = (*cx.argv.add(6) as *const u64).read_unaligned();
		v9 = (*cx.argv.add(7) as *const u64).read_unaligned();
		v10 = (*cx.argv.add(8) as *const u64).read_unaligned();
		v11 = (*cx.argv.add(9) as *const u64).read_unaligned();
		v12 = (*cx.argv.add(10) as *const u64).read_unaligned();
		v13 = (*cx.argv.add(11) as *const u64).read_unaligned();
		v14 = (*cx.argv.add(12) as *const u64).read_unaligned();
		v15 = (*cx.argv.add(13) as *const u32).read_unaligned();
		v28 = (((v2 as u64)) as *const u32).read_unaligned();
		v30 = (((v2.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
		v32 = (((v2.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
		v34 = (((v2.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
		v36 = (((v2.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
		v38 = (((v2.wrapping_add(20u64) as u64)) as *const u32).read_unaligned();
		v40 = (((v2.wrapping_add(24u64) as u64)) as *const u32).read_unaligned();
		if ((v14 != 0)) {
			v43 = (if (0u32 as usize) < 3 { cx.l.group[(0u32 as usize)] } else { 0 }) as u32;
			v47 = (((v14.wrapping_add((((v15 as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			if ((v43 >= v47)) {
				return;
			} else {
				v52 = (if (1u32 as usize) < 3 { cx.l.group[(1u32 as usize)] } else { 0 }) as u32;
				v57 = (((v14.wrapping_add((((v15.wrapping_add(1u32) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
				if ((v52 >= v57)) {
					return;
				} else {
					v61 = (if (2u32 as usize) < 3 { cx.l.group[(2u32 as usize)] } else { 0 }) as u32;
					v66 = (((v14.wrapping_add((((v15.wrapping_add(2u32) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
					if ((v61 >= v66)) {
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
	v71 = iota(cx.lid0.wrapping_add(cx.l.group[0].wrapping_mul(cx.l.block[0])));
	v72 = ((if (1u32 as usize) == 0 { cx.lid0 } else { 0u32 }).wrapping_add(if (1u32 as usize) < 3 { cx.l.group[1u32 as usize].wrapping_mul(cx.l.block[1u32 as usize]) } else { 0 })) as u32;
	if ((v72 >= v28)) {
		return;
	} else {
		v76 = fla((fp as u64).wrapping_add(14848), 12);
		zrob((fp as u64).wrapping_add(14848), &v1, 12);
		zro(at((fp as u64).wrapping_add(14848), iota(0), 12), &v1, 8);
		{ let i = words2(iota(0)); stjf_u32(splat((0i64 as i32) as u32), |j| (((fp as u64).wrapping_add(14848)).wrapping_add(i[j] as u64 * 12)) as *mut u8); }
		v80 = fla((fp as u64).wrapping_add(14852), 12);
		{ let i = words2(iota(0)); stjf_u32(splat((0i64 as i32) as u32), |j| (((fp as u64).wrapping_add(14852)).wrapping_add(i[j] as u64 * 12)) as *mut u8); }
		v82 = fla((fp as u64).wrapping_add(14856), 12);
		{ let i = words2(iota(0)); stjf_u32(splat((0i64 as i32) as u32), |j| (((fp as u64).wrapping_add(14856)).wrapping_add(i[j] as u64 * 12)) as *mut u8); }
		v84 = (v72 as u64);
		v85 = v84.wrapping_mul(28u64);
		v88 = (((v3.wrapping_add(v85).wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
		v90 = clt_r(v71, splat(v88 as u32));
		v91 = any(&v90);
		v92 = bic_r(v1, v90);
		v93 = any(&v92);
		if v93 {
			'b18: {
				if v91 {
					v97 = add_r(splat(v72.wrapping_mul(v34).wrapping_mul(v32) as u32), v71);
					cpy(at(0u64.wrapping_add((v5 as u64)), v97, 12), at((fp as u64).wrapping_add(14848), iota(0), 12), &v90, 12);
					break 'b18;
				} else {
					break 'b18;
				}
			}
			'b24: {
				v106 = clt_r(v71, splat(v34.wrapping_mul(v36) as u32));
				v107 = any(&v106);
				if v107 {
					v110 = v72.wrapping_mul(v34).wrapping_mul(v36);
					{ let v: R<2> = splat(4294967295u32 as u32); for r in 0..2 { store_masked_u32(((0u64.wrapping_add((v7 as u64)).wrapping_add((v110 as u64).wrapping_add((cx.lid0.wrapping_add(cx.l.group[0].wrapping_mul(cx.l.block[0])) as u64)).wrapping_mul(4))) as *mut u32).add(4 * r), v.0[r], v106.0[r]); } }
					break 'b24;
				} else {
					break 'b24;
				}
			}
			'b30: {
				v119 = clt_r(v71, splat(v38 as u32));
				v120 = any(&v119);
				if v120 {
					v122 = v72.wrapping_mul(v38);
					{ let v: R<2> = splat(4294967295u32 as u32); for r in 0..2 { store_masked_u32(((0u64.wrapping_add((v8 as u64)).wrapping_add((v122 as u64).wrapping_add((cx.lid0.wrapping_add(cx.l.group[0].wrapping_mul(cx.l.block[0])) as u64)).wrapping_mul(4))) as *mut u32).add(4 * r), v.0[r], v119.0[r]); } }
					break 'b30;
				} else {
					break 'b30;
				}
			}
			v131 = ceq_r(v71, splat(0u32 as u32));
			v132 = any(&v131);
			if v132 {
				'b40: {
					if ((v40 != 0u32)) {
						v141 = v76;
						break 'b40;
					} else {
						v139 = v4.wrapping_add(v84.wrapping_mul(12u64));
						v141 = splat64(v139 as u64);
						break 'b40;
					}
				}
				v145 = v6.wrapping_add((((v72.wrapping_mul(v34) as u64)).wrapping_mul(12u64)));
				{ let f = l64(v141); core::ptr::copy(f[first(&v131) & 7] as *const u8, (v145 as u64) as *mut u8, 12); }
				v148 = v11.wrapping_add(v84.wrapping_mul(12u64));
				{ let f = l64(v141); core::ptr::copy(f[first(&v131) & 7] as *const u8, (v148 as u64) as *mut u8, 12); }
				(((v9.wrapping_add(v84.wrapping_mul(4u64)) as u64)) as *mut u32).write_unaligned(0u32);
				v153 = fla((fp as u64).wrapping_add(16128), 28);
				{ let i = words2(iota(0)); stj_u32(v131, splat(0u32 as u32), |j| (((fp as u64).wrapping_add(16128)).wrapping_add(i[j] as u64 * 28)) as *mut u8); }
				v155 = fla((fp as u64).wrapping_add(16132), 28);
				{ let i = words2(iota(0)); stj_u32(v131, splat(0u32 as u32), |j| (((fp as u64).wrapping_add(16132)).wrapping_add(i[j] as u64 * 28)) as *mut u8); }
				v157 = fla((fp as u64).wrapping_add(16136), 28);
				{ let i = words2(iota(0)); stj_u32(v131, splat(0u32 as u32), |j| (((fp as u64).wrapping_add(16136)).wrapping_add(i[j] as u64 * 28)) as *mut u8); }
				v159 = fla((fp as u64).wrapping_add(16140), 28);
				{ let i = words2(iota(0)); stj_u32(v131, splat(0u32 as u32), |j| (((fp as u64).wrapping_add(16140)).wrapping_add(i[j] as u64 * 28)) as *mut u8); }
				v161 = fla((fp as u64).wrapping_add(16144), 28);
				{ let i = words2(iota(0)); stj_u32(v131, splat(1u32 as u32), |j| (((fp as u64).wrapping_add(16144)).wrapping_add(i[j] as u64 * 28)) as *mut u8); }
				v163 = fla((fp as u64).wrapping_add(16148), 28);
				{ let i = words2(iota(0)); stj_u32(v131, splat(0u32 as u32), |j| (((fp as u64).wrapping_add(16148)).wrapping_add(i[j] as u64 * 28)) as *mut u8); }
				v165 = fla((fp as u64).wrapping_add(16152), 28);
				{ let i = words2(iota(0)); stj_u32(v131, splat(0u32 as u32), |j| (((fp as u64).wrapping_add(16152)).wrapping_add(i[j] as u64 * 28)) as *mut u8); }
				v167 = v10.wrapping_add(v85);
				{ let f = at((fp as u64).wrapping_add(16128), iota(0), 28); core::ptr::copy(f[first(&v131) & 7] as *const u8, (v167 as u64) as *mut u8, 28); }
				if ((v72 == 0u32)) {
					v171 = v12.wrapping_add(0u64);
					(((v171 as u64)) as *mut u32).write_unaligned(1u32);
					(((v171.wrapping_add(4u64) as u64)) as *mut u32).write_unaligned(1u32);
					(((v171.wrapping_add(8u64) as u64)) as *mut u32).write_unaligned(1u32);
					(((v171.wrapping_add(12u64) as u64)) as *mut u32).write_unaligned(1u32);
					if ((v30 == 0u32)) {
						v182 = v13.wrapping_add(0u64);
						(((v182 as u64)) as *mut u32).write_unaligned(0u32);
						(((v182.wrapping_add(4u64) as u64)) as *mut u32).write_unaligned(0u32);
						return;
					} else {
						return;
					}
				} else {
					return;
				}
			} else {
				return;
			}
		} else {
			'b19: {
				v266 = v72.wrapping_mul(v34);
				v268 = add_r(splat(v266.wrapping_mul(v32) as u32), v71);
				cpy(at(0u64.wrapping_add((v5 as u64)), v268, 12), at((fp as u64).wrapping_add(14848), iota(0), 12), &v1, 12);
				v275 = clt_r(v71, splat(v34.wrapping_mul(v36) as u32));
				v276 = any(&v275);
				if v276 {
					v188 = v266.wrapping_mul(v36);
					{ let v: R<2> = splat(4294967295u32 as u32); for r in 0..2 { store_masked_u32(((0u64.wrapping_add((v7 as u64)).wrapping_add((v188 as u64).wrapping_add((cx.lid0.wrapping_add(cx.l.group[0].wrapping_mul(cx.l.block[0])) as u64)).wrapping_mul(4))) as *mut u32).add(4 * r), v.0[r], v275.0[r]); } }
					break 'b19;
				} else {
					break 'b19;
				}
			}
			'b25: {
				v197 = clt_r(v71, splat(v38 as u32));
				v198 = any(&v197);
				if v198 {
					v200 = v72.wrapping_mul(v38);
					{ let v: R<2> = splat(4294967295u32 as u32); for r in 0..2 { store_masked_u32(((0u64.wrapping_add((v8 as u64)).wrapping_add((v200 as u64).wrapping_add((cx.lid0.wrapping_add(cx.l.group[0].wrapping_mul(cx.l.block[0])) as u64)).wrapping_mul(4))) as *mut u32).add(4 * r), v.0[r], v197.0[r]); } }
					break 'b25;
				} else {
					break 'b25;
				}
			}
			v209 = ceq_r(v71, splat(0u32 as u32));
			v210 = any(&v209);
			if v210 {
				'b35: {
					if ((v40 != 0u32)) {
						v219 = v76;
						break 'b35;
					} else {
						v217 = v4.wrapping_add(v84.wrapping_mul(12u64));
						v219 = splat64(v217 as u64);
						break 'b35;
					}
				}
				v222 = v6.wrapping_add((((v266 as u64)).wrapping_mul(12u64)));
				{ let f = l64(v219); core::ptr::copy(f[first(&v209) & 7] as *const u8, (v222 as u64) as *mut u8, 12); }
				v225 = v11.wrapping_add(v84.wrapping_mul(12u64));
				{ let f = l64(v219); core::ptr::copy(f[first(&v209) & 7] as *const u8, (v225 as u64) as *mut u8, 12); }
				(((v9.wrapping_add(v84.wrapping_mul(4u64)) as u64)) as *mut u32).write_unaligned(0u32);
				v230 = fla((fp as u64).wrapping_add(16128), 28);
				{ let i = words2(iota(0)); stj_u32(v209, splat(0u32 as u32), |j| (((fp as u64).wrapping_add(16128)).wrapping_add(i[j] as u64 * 28)) as *mut u8); }
				v232 = fla((fp as u64).wrapping_add(16132), 28);
				{ let i = words2(iota(0)); stj_u32(v209, splat(0u32 as u32), |j| (((fp as u64).wrapping_add(16132)).wrapping_add(i[j] as u64 * 28)) as *mut u8); }
				v234 = fla((fp as u64).wrapping_add(16136), 28);
				{ let i = words2(iota(0)); stj_u32(v209, splat(0u32 as u32), |j| (((fp as u64).wrapping_add(16136)).wrapping_add(i[j] as u64 * 28)) as *mut u8); }
				v236 = fla((fp as u64).wrapping_add(16140), 28);
				{ let i = words2(iota(0)); stj_u32(v209, splat(0u32 as u32), |j| (((fp as u64).wrapping_add(16140)).wrapping_add(i[j] as u64 * 28)) as *mut u8); }
				v238 = fla((fp as u64).wrapping_add(16144), 28);
				{ let i = words2(iota(0)); stj_u32(v209, splat(1u32 as u32), |j| (((fp as u64).wrapping_add(16144)).wrapping_add(i[j] as u64 * 28)) as *mut u8); }
				v240 = fla((fp as u64).wrapping_add(16148), 28);
				{ let i = words2(iota(0)); stj_u32(v209, splat(0u32 as u32), |j| (((fp as u64).wrapping_add(16148)).wrapping_add(i[j] as u64 * 28)) as *mut u8); }
				v242 = fla((fp as u64).wrapping_add(16152), 28);
				{ let i = words2(iota(0)); stj_u32(v209, splat(0u32 as u32), |j| (((fp as u64).wrapping_add(16152)).wrapping_add(i[j] as u64 * 28)) as *mut u8); }
				v244 = v10.wrapping_add(v85);
				{ let f = at((fp as u64).wrapping_add(16128), iota(0), 28); core::ptr::copy(f[first(&v209) & 7] as *const u8, (v244 as u64) as *mut u8, 28); }
				if ((v72 == 0u32)) {
					v248 = v12.wrapping_add(0u64);
					(((v248 as u64)) as *mut u32).write_unaligned(1u32);
					(((v248.wrapping_add(4u64) as u64)) as *mut u32).write_unaligned(1u32);
					(((v248.wrapping_add(8u64) as u64)) as *mut u32).write_unaligned(1u32);
					(((v248.wrapping_add(12u64) as u64)) as *mut u32).write_unaligned(1u32);
					if ((v30 == 0u32)) {
						v259 = v13.wrapping_add(0u64);
						(((v259 as u64)) as *mut u32).write_unaligned(0u32);
						(((v259.wrapping_add(4u64) as u64)) as *mut u32).write_unaligned(0u32);
						return;
					} else {
						return;
					}
				} else {
					return;
				}
			} else {
				return;
			}
		}
	}
}

