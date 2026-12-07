//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, improper_ctypes_definitions, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use core::arch::aarch64::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::neon::w16::*;
use super::shared::*;

/// `predictForest1LaneKernel`'s chunk of some lanes.
pub(super) unsafe fn ic13afe1394468efd(cx: Cx, k: R<4>) {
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
	let mut v112: R<4>;
	let mut v113: bool;
	let mut v90: u32;
	let mut v95: u32;
	let mut v115: u32;
	let mut v116: R<4>;
	let mut v118: R<4>;
	let mut v120: R<4>;
	let mut v121: bool;
	let mut v122: bool;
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
	let mut v138: R<4>;
	let mut v156: u64;
	let mut v158: u32;
	let mut v160: R<4>;
	let mut v161: R<4>;
	let mut v164: R<4>;
	let mut v142: R<4>;
	let mut v143: R<4>;
	let mut v147: R<4>;
	let mut v148: R<4>;
	let mut v149: R<4>;
	let mut v150: R<4>;
	let mut v151: bool;
	let mut v443: R<4>;
	let mut v444: R<4>;
	let mut v445: R<4>;
	let mut v446: R<4>;
	let mut v447: R<4>;
	let mut v448: R<4>;
	let mut v449: R<4>;
	let mut v450: R<4>;
	let mut v451: R<4>;
	let mut v452: R<4>;
	let mut v453: R<4>;
	let mut v454: R<4>;
	let mut v455: R<4>;
	let mut v456: R<4>;
	let mut v439: R<4>;
	let mut v440: R<4>;
	let mut v170: u64;
	let mut v172: u32;
	let mut v174: R<4>;
	let mut v175: R<4>;
	let mut v178: R<4>;
	let mut v457: bool;
	let mut v441: bool;
	let mut v465: R<4>;
	let mut v467: R<4>;
	let mut v468: R<4>;
	let mut v469: bool;
	let mut v459: R<4>;
	let mut v460: R<4>;
	let mut v461: R<4>;
	let mut v1472: R<4>;
	let mut v1473: R<4>;
	let mut v1474: R<4>;
	let mut v1475: R<4>;
	let mut v1476: R<4>;
	let mut v1477: R<4>;
	let mut v1469: R<4>;
	let mut v1470: R<4>;
	let mut v184: u64;
	let mut v186: u32;
	let mut v188: R<4>;
	let mut v189: R<4>;
	let mut v192: R<4>;
	let mut v473: R<8>;
	let mut v475: R<4>;
	let mut v476: R<4>;
	let mut v478: R<8>;
	let mut v480: R<4>;
	let mut v481: R<4>;
	let mut v483: R<8>;
	let mut v485: R<4>;
	let mut v486: R<4>;
	let mut v488: R<8>;
	let mut v490: R<4>;
	let mut v493: R<4>;
	let mut v494: R<4>;
	let mut v495: R<4>;
	let mut v496: R<4>;
	let mut v497: R<4>;
	let mut v498: R<4>;
	let mut v499: R<4>;
	let mut v500: R<4>;
	let mut v501: R<4>;
	let mut v502: R<4>;
	let mut v462: R<4>;
	let mut v463: bool;
	let mut v1478: bool;
	let mut v503: bool;
	let mut v1296: R<4>;
	let mut v1297: R<4>;
	let mut v1298: bool;
	let mut v1481: R<4>;
	let mut v1482: R<4>;
	let mut v1483: bool;
	let mut v1724: R<4>;
	let mut v1729: R<4>;
	let mut v198: u64;
	let mut v200: u32;
	let mut v202: R<4>;
	let mut v203: R<4>;
	let mut v206: R<4>;
	let mut v516: bool;
	let mut v505: R<4>;
	let mut v506: R<4>;
	let mut v507: R<4>;
	let mut v508: R<4>;
	let mut v509: R<4>;
	let mut v510: R<4>;
	let mut v511: R<4>;
	let mut v512: R<4>;
	let mut v1303: R<4>;
	let mut v1304: R<4>;
	let mut v1305: R<4>;
	let mut v1306: R<4>;
	let mut v1307: R<4>;
	let mut v1308: R<4>;
	let mut v1487: R<8>;
	let mut v1489: R<4>;
	let mut v520: R<4>;
	let mut v523: R<4>;
	let mut v513: R<4>;
	let mut v815: R<4>;
	let mut v816: R<4>;
	let mut v817: R<4>;
	let mut v818: R<4>;
	let mut v1309: bool;
	let mut v1505: R<4>;
	let mut v1506: R<4>;
	let mut v212: u64;
	let mut v214: u32;
	let mut v216: R<4>;
	let mut v217: R<4>;
	let mut v220: R<4>;
	let mut v525: R<4>;
	let mut v527: R<4>;
	let mut v530: R<4>;
	let mut v531: R<4>;
	let mut v532: bool;
	let mut v819: bool;
	let mut v1312: R<4>;
	let mut v1313: R<4>;
	let mut v1314: bool;
	let mut v1492: R<4>;
	let mut v1493: R<4>;
	let mut v1494: R<4>;
	let mut v1495: R<4>;
	let mut v1496: i32;
	let mut v1507: R<4>;
	let mut v1508: bool;
	let mut v535: R<4>;
	let mut v537: R<8>;
	let mut v539: R<8>;
	let mut v540: u64;
	let mut v542: R<8>;
	let mut v543: R<4>;
	let mut v545: R<4>;
	let mut v546: R<4>;
	let mut v547: R<4>;
	let mut v549: R<4>;
	let mut v550: R<4>;
	let mut v551: R<4>;
	let mut v555: R<4>;
	let mut v557: R<4>;
	let mut v558: R<4>;
	let mut v559: R<4>;
	let mut v561: R<4>;
	let mut v562: R<4>;
	let mut v564: R<4>;
	let mut v569: R<4>;
	let mut v570: bool;
	let mut v824: R<4>;
	let mut v827: R<4>;
	let mut v828: R<4>;
	let mut v829: bool;
	let mut v821: R<4>;
	let mut v822: R<4>;
	let mut v1318: R<8>;
	let mut v1320: R<4>;
	let mut v1323: R<4>;
	let mut v1324: i32;
	let mut v1325: R<4>;
	let mut v1326: R<4>;
	let mut v1498: R<4>;
	let mut v1499: R<4>;
	let mut v1500: R<4>;
	let mut v1501: R<4>;
	let mut v1502: R<4>;
	let mut v1503: bool;
	let mut v1679: R<4>;
	let mut v1680: R<4>;
	let mut v1681: f32;
	let mut v1682: R<4>;
	let mut v1683: R<4>;
	let mut v1684: R<4>;
	let mut v1685: R<4>;
	let mut v1686: R<4>;
	let mut v1687: bool;
	let mut v1690: R<4>;
	let mut v1691: R<4>;
	let mut v1692: R<4>;
	let mut v226: u64;
	let mut v228: u32;
	let mut v230: R<4>;
	let mut v231: R<4>;
	let mut v234: R<4>;
	let mut v576: R<8>;
	let mut v578: R<4>;
	let mut v579: R<4>;
	let mut v580: R<4>;
	let mut v581: R<4>;
	let mut v586: R<4>;
	let mut v592: R<4>;
	let mut v595: R<4>;
	let mut v833: R<4>;
	let mut v835: R<8>;
	let mut v837: R<8>;
	let mut v838: u64;
	let mut v840: R<8>;
	let mut v841: R<4>;
	let mut v843: R<4>;
	let mut v844: R<4>;
	let mut v845: R<4>;
	let mut v847: R<4>;
	let mut v848: R<4>;
	let mut v849: R<4>;
	let mut v853: R<4>;
	let mut v855: R<4>;
	let mut v856: R<4>;
	let mut v857: R<4>;
	let mut v859: R<4>;
	let mut v860: R<4>;
	let mut v862: R<4>;
	let mut v867: R<4>;
	let mut v868: bool;
	let mut v908: R<4>;
	let mut v909: R<4>;
	let mut v910: R<4>;
	let mut v911: R<4>;
	let mut v1327: bool;
	let mut v1518: R<4>;
	let mut v1520: R<8>;
	let mut v1522: R<8>;
	let mut v1523: u64;
	let mut v1525: R<8>;
	let mut v1526: R<4>;
	let mut v1528: R<4>;
	let mut v1529: R<4>;
	let mut v1530: R<4>;
	let mut v1533: R<4>;
	let mut v1534: R<4>;
	let mut v1700: R<4>;
	let mut v1702: R<4>;
	let mut v1703: R<4>;
	let mut v1707: R<8>;
	let mut v1710: R<4>;
	let mut v1711: R<4>;
	let mut v1712: R<4>;
	let mut v1716: R<4>;
	let mut v1717: R<4>;
	let mut v1718: R<4>;
	let mut v1693: R<4>;
	let mut v1694: R<4>;
	let mut v1695: bool;
	let mut v596: R<4>;
	let mut v597: R<4>;
	let mut v598: R<4>;
	let mut v603: R<4>;
	let mut v605: R<4>;
	let mut v607: R<8>;
	let mut v609: R<8>;
	let mut v611: R<8>;
	let mut v612: R<4>;
	let mut v614: R<4>;
	let mut v615: R<4>;
	let mut v616: R<4>;
	let mut v618: R<4>;
	let mut v619: R<4>;
	let mut v620: R<4>;
	let mut v624: R<4>;
	let mut v626: R<4>;
	let mut v627: R<4>;
	let mut v628: R<4>;
	let mut v630: R<4>;
	let mut v631: R<4>;
	let mut v633: R<4>;
	let mut v638: R<4>;
	let mut v639: bool;
	let mut v874: R<8>;
	let mut v876: R<4>;
	let mut v877: R<4>;
	let mut v878: R<4>;
	let mut v879: R<4>;
	let mut v884: R<4>;
	let mut v890: R<4>;
	let mut v893: R<4>;
	let mut v912: bool;
	let mut v1343: u32;
	let mut v1344: bool;
	let mut v1329: R<4>;
	let mut v1330: R<4>;
	let mut v1536: R<4>;
	let mut v1540: R<4>;
	let mut v1545: R<4>;
	let mut v1550: R<4>;
	let mut v1555: R<4>;
	let mut v1559: R<4>;
	let mut v1562: R<4>;
	let mut v1721: R<4>;
	let mut v240: u64;
	let mut v242: u32;
	let mut v244: R<4>;
	let mut v245: R<4>;
	let mut v248: R<4>;
	let mut v644: R<8>;
	let mut v646: R<4>;
	let mut v647: R<4>;
	let mut v648: R<4>;
	let mut v649: R<4>;
	let mut v654: R<4>;
	let mut v660: R<4>;
	let mut v663: R<4>;
	let mut v894: R<4>;
	let mut v895: R<4>;
	let mut v896: R<4>;
	let mut v901: R<4>;
	let mut v902: R<4>;
	let mut v903: bool;
	let mut v917: R<4>;
	let mut v920: R<4>;
	let mut v921: R<4>;
	let mut v922: bool;
	let mut v914: R<4>;
	let mut v915: R<4>;
	let mut v1348: R<4>;
	let mut v1351: R<4>;
	let mut v1331: R<4>;
	let mut v1333: R<4>;
	let mut v1334: R<4>;
	let mut v1335: f32;
	let mut v1336: R<4>;
	let mut v1337: R<4>;
	let mut v1338: R<4>;
	let mut v1339: R<4>;
	let mut v1340: R<4>;
	let mut v1341: bool;
	let mut v1564: R<4>;
	let mut v1565: R<4>;
	let mut v1566: R<4>;
	let mut v1568: R<4>;
	let mut v1569: bool;
	let mut v1571: R<4>;
	let mut v1575: R<4>;
	let mut v1580: R<4>;
	let mut v1585: R<4>;
	let mut v1590: R<4>;
	let mut v1595: R<4>;
	let mut v1600: R<4>;
	let mut v1605: R<4>;
	let mut v1610: R<4>;
	let mut v1614: R<4>;
	let mut v1619: R<8>;
	let mut v1623: R<4>;
	let mut v1624: R<4>;
	let mut v1669: i32;
	let mut v664: R<4>;
	let mut v665: R<4>;
	let mut v666: R<4>;
	let mut v671: R<4>;
	let mut v673: R<4>;
	let mut v675: R<8>;
	let mut v677: R<8>;
	let mut v679: R<8>;
	let mut v680: R<4>;
	let mut v682: R<4>;
	let mut v683: R<4>;
	let mut v684: R<4>;
	let mut v686: R<4>;
	let mut v687: R<4>;
	let mut v688: R<4>;
	let mut v692: R<4>;
	let mut v694: R<4>;
	let mut v695: R<4>;
	let mut v696: R<4>;
	let mut v698: R<4>;
	let mut v699: R<4>;
	let mut v701: R<4>;
	let mut v706: R<4>;
	let mut v707: bool;
	let mut v905: R<4>;
	let mut v926: R<4>;
	let mut v928: R<8>;
	let mut v930: R<8>;
	let mut v931: u64;
	let mut v933: R<8>;
	let mut v934: R<4>;
	let mut v936: R<4>;
	let mut v937: R<4>;
	let mut v938: R<4>;
	let mut v940: R<4>;
	let mut v941: R<4>;
	let mut v942: R<4>;
	let mut v946: R<4>;
	let mut v948: R<4>;
	let mut v949: R<4>;
	let mut v950: R<4>;
	let mut v952: R<4>;
	let mut v953: R<4>;
	let mut v955: R<4>;
	let mut v960: R<4>;
	let mut v961: bool;
	let mut v1001: R<4>;
	let mut v1002: R<4>;
	let mut v1003: R<4>;
	let mut v1004: R<4>;
	let mut v1352: R<4>;
	let mut v1353: R<4>;
	let mut v1354: bool;
	let mut v1436: R<4>;
	let mut v1438: R<4>;
	let mut v1439: R<4>;
	let mut v1443: R<8>;
	let mut v1446: R<4>;
	let mut v1447: R<4>;
	let mut v1448: R<4>;
	let mut v1452: R<4>;
	let mut v1453: R<4>;
	let mut v1454: R<4>;
	let mut v1457: R<4>;
	let mut v1458: R<4>;
	let mut v1627: R<4>;
	let mut v1628: R<4>;
	let mut v1629: R<4>;
	let mut v1631: R<4>;
	let mut v1632: bool;
	let mut v1635: R<4>;
	let mut v254: u64;
	let mut v256: u32;
	let mut v258: R<4>;
	let mut v259: R<4>;
	let mut v262: R<4>;
	let mut v712: R<8>;
	let mut v714: R<4>;
	let mut v715: R<4>;
	let mut v716: R<4>;
	let mut v717: R<4>;
	let mut v722: R<4>;
	let mut v728: R<4>;
	let mut v731: R<4>;
	let mut v967: R<8>;
	let mut v969: R<4>;
	let mut v970: R<4>;
	let mut v971: R<4>;
	let mut v972: R<4>;
	let mut v977: R<4>;
	let mut v983: R<4>;
	let mut v986: R<4>;
	let mut v1005: bool;
	let mut v1357: R<4>;
	let mut v1359: R<8>;
	let mut v1361: R<8>;
	let mut v1362: u64;
	let mut v1364: R<8>;
	let mut v1365: R<4>;
	let mut v1367: R<4>;
	let mut v1368: R<4>;
	let mut v1369: R<4>;
	let mut v1371: R<4>;
	let mut v1372: R<4>;
	let mut v1373: R<4>;
	let mut v1377: R<4>;
	let mut v1379: R<4>;
	let mut v1380: R<4>;
	let mut v1381: R<4>;
	let mut v1383: R<4>;
	let mut v1384: R<4>;
	let mut v1386: R<4>;
	let mut v1391: R<4>;
	let mut v1392: bool;
	let mut v1459: R<4>;
	let mut v1460: R<4>;
	let mut v1461: bool;
	let mut v1648: R<8>;
	let mut v1650: R<4>;
	let mut v1651: R<4>;
	let mut v1652: R<4>;
	let mut v1653: R<4>;
	let mut v1658: R<4>;
	let mut v1664: R<4>;
	let mut v1636: R<4>;
	let mut v1637: R<4>;
	let mut v1638: R<4>;
	let mut v1643: R<4>;
	let mut v732: R<4>;
	let mut v733: R<4>;
	let mut v734: R<4>;
	let mut v739: R<4>;
	let mut v741: R<4>;
	let mut v743: R<8>;
	let mut v745: R<8>;
	let mut v747: R<8>;
	let mut v748: R<4>;
	let mut v750: R<4>;
	let mut v751: R<4>;
	let mut v752: R<4>;
	let mut v754: R<4>;
	let mut v755: R<4>;
	let mut v756: R<4>;
	let mut v760: R<4>;
	let mut v762: R<4>;
	let mut v763: R<4>;
	let mut v764: R<4>;
	let mut v766: R<4>;
	let mut v767: R<4>;
	let mut v769: R<4>;
	let mut v774: R<4>;
	let mut v775: bool;
	let mut v987: R<4>;
	let mut v988: R<4>;
	let mut v989: R<4>;
	let mut v994: R<4>;
	let mut v995: R<4>;
	let mut v996: bool;
	let mut v1010: R<4>;
	let mut v1013: R<4>;
	let mut v1014: R<4>;
	let mut v1015: bool;
	let mut v1007: R<4>;
	let mut v1008: R<4>;
	let mut v1398: R<8>;
	let mut v1400: R<4>;
	let mut v1401: R<4>;
	let mut v1402: R<4>;
	let mut v1403: R<4>;
	let mut v1408: R<4>;
	let mut v1414: R<4>;
	let mut v1417: R<4>;
	let mut v1464: R<4>;
	let mut v272: R<4>;
	let mut v275: R<4>;
	let mut v780: R<8>;
	let mut v782: R<4>;
	let mut v783: R<4>;
	let mut v784: R<4>;
	let mut v785: R<4>;
	let mut v790: R<4>;
	let mut v796: R<4>;
	let mut v799: R<4>;
	let mut v998: R<4>;
	let mut v1019: R<4>;
	let mut v1021: R<8>;
	let mut v1023: R<8>;
	let mut v1024: u64;
	let mut v1026: R<8>;
	let mut v1027: R<4>;
	let mut v1029: R<4>;
	let mut v1030: R<4>;
	let mut v1031: R<4>;
	let mut v1033: R<4>;
	let mut v1034: R<4>;
	let mut v1035: R<4>;
	let mut v1039: R<4>;
	let mut v1041: R<4>;
	let mut v1042: R<4>;
	let mut v1043: R<4>;
	let mut v1045: R<4>;
	let mut v1046: R<4>;
	let mut v1048: R<4>;
	let mut v1053: R<4>;
	let mut v1054: bool;
	let mut v1094: R<4>;
	let mut v1095: R<4>;
	let mut v1096: R<4>;
	let mut v1097: R<4>;
	let mut v1418: R<4>;
	let mut v1419: R<4>;
	let mut v1420: R<4>;
	let mut v1425: R<4>;
	let mut v1426: R<4>;
	let mut v1427: bool;
	let mut v276: R<4>;
	let mut v277: R<4>;
	let mut v278: R<4>;
	let mut v279: R<4>;
	let mut v281: R<4>;
	let mut v283: R<4>;
	let mut v286: R<4>;
	let mut v288: R<4>;
	let mut v290: R<4>;
	let mut v293: R<4>;
	let mut v294: bool;
	let mut v800: R<4>;
	let mut v801: R<4>;
	let mut v802: R<4>;
	let mut v807: R<4>;
	let mut v808: R<4>;
	let mut v809: bool;
	let mut v1060: R<8>;
	let mut v1062: R<4>;
	let mut v1063: R<4>;
	let mut v1064: R<4>;
	let mut v1065: R<4>;
	let mut v1070: R<4>;
	let mut v1076: R<4>;
	let mut v1079: R<4>;
	let mut v1098: bool;
	let mut v1430: i32;
	let mut v298: R<4>;
	let mut v301: R<4>;
	let mut v304: R<4>;
	let mut v307: R<4>;
	let mut v812: R<4>;
	let mut v1080: R<4>;
	let mut v1081: R<4>;
	let mut v1082: R<4>;
	let mut v1087: R<4>;
	let mut v1088: R<4>;
	let mut v1089: bool;
	let mut v1120: R<4>;
	let mut v1123: R<4>;
	let mut v1124: R<4>;
	let mut v1125: bool;
	let mut v1100: R<4>;
	let mut v1101: R<4>;
	let mut v1091: R<4>;
	let mut v1129: R<4>;
	let mut v1131: R<8>;
	let mut v1133: R<8>;
	let mut v1134: u64;
	let mut v1136: R<8>;
	let mut v1137: R<4>;
	let mut v1139: R<4>;
	let mut v1140: R<4>;
	let mut v1141: R<4>;
	let mut v1143: R<4>;
	let mut v1144: R<4>;
	let mut v1145: R<4>;
	let mut v1149: R<4>;
	let mut v1151: R<4>;
	let mut v1152: R<4>;
	let mut v1153: R<4>;
	let mut v1155: R<4>;
	let mut v1156: R<4>;
	let mut v1158: R<4>;
	let mut v1163: R<4>;
	let mut v1164: bool;
	let mut v1102: R<4>;
	let mut v1104: R<4>;
	let mut v1106: R<4>;
	let mut v1109: R<4>;
	let mut v1110: R<4>;
	let mut v1111: f32;
	let mut v1112: R<4>;
	let mut v1113: R<4>;
	let mut v1114: R<4>;
	let mut v1115: R<4>;
	let mut v1116: R<4>;
	let mut v1117: R<4>;
	let mut v1118: bool;
	let mut v317: u64;
	let mut v319: u32;
	let mut v321: R<4>;
	let mut v322: R<4>;
	let mut v325: R<4>;
	let mut v1170: R<8>;
	let mut v1172: R<4>;
	let mut v1173: R<4>;
	let mut v1174: R<4>;
	let mut v1175: R<4>;
	let mut v1180: R<4>;
	let mut v1186: R<4>;
	let mut v1189: R<4>;
	let mut v1205: R<4>;
	let mut v1207: R<4>;
	let mut v1209: R<4>;
	let mut v1211: R<4>;
	let mut v1214: R<4>;
	let mut v1218: R<8>;
	let mut v1221: R<4>;
	let mut v1225: R<8>;
	let mut v1228: R<4>;
	let mut v1232: R<8>;
	let mut v1235: R<4>;
	let mut v1239: R<8>;
	let mut v1242: R<4>;
	let mut v1243: R<4>;
	let mut v1244: R<4>;
	let mut v1248: R<4>;
	let mut v1249: R<4>;
	let mut v1250: R<4>;
	let mut v1253: R<4>;
	let mut v1254: R<4>;
	let mut v1255: R<4>;
	let mut v1259: R<4>;
	let mut v1260: R<4>;
	let mut v1261: R<4>;
	let mut v1264: R<4>;
	let mut v1265: R<4>;
	let mut v1266: R<4>;
	let mut v1270: R<4>;
	let mut v1271: R<4>;
	let mut v1272: R<4>;
	let mut v1275: R<4>;
	let mut v1276: R<4>;
	let mut v1277: R<4>;
	let mut v1281: R<4>;
	let mut v1282: R<4>;
	let mut v1283: R<4>;
	let mut v1286: R<4>;
	let mut v1287: R<4>;
	let mut v1190: R<4>;
	let mut v1191: R<4>;
	let mut v1192: R<4>;
	let mut v1197: R<4>;
	let mut v1198: R<4>;
	let mut v1199: bool;
	let mut v1288: R<4>;
	let mut v1289: R<4>;
	let mut v1290: bool;
	let mut v331: u64;
	let mut v333: u32;
	let mut v335: R<4>;
	let mut v336: R<4>;
	let mut v339: R<4>;
	let mut v1201: R<4>;
	let mut v1292: R<4>;
	let mut v345: u64;
	let mut v347: u32;
	let mut v349: R<4>;
	let mut v350: R<4>;
	let mut v353: R<4>;
	let mut v359: u64;
	let mut v361: u32;
	let mut v363: R<4>;
	let mut v364: R<4>;
	let mut v367: R<4>;
	let mut v373: u64;
	let mut v375: u32;
	let mut v377: R<4>;
	let mut v378: R<4>;
	let mut v381: R<4>;
	let mut v387: u64;
	let mut v389: u32;
	let mut v391: R<4>;
	let mut v392: R<4>;
	let mut v395: R<4>;
	let mut v401: u64;
	let mut v403: u32;
	let mut v405: R<4>;
	let mut v406: R<4>;
	let mut v409: R<4>;
	let mut v415: u64;
	let mut v417: u32;
	let mut v419: R<4>;
	let mut v420: R<4>;
	let mut v423: R<4>;
	let mut v426: R<4>;
	let mut v429: R<4>;
	let mut v432: R<4>;
	let mut v435: R<4>;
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
	v111 = and_r(v17, v110);
	v112 = bic_r(v17, v111);
	v113 = any(&v112);
	if v113 {
		'b16: {
			v115 = v61.checked_div(v63).unwrap_or(0);
			v116 = bsl_r(v112, { let w0 = words4(v108); let w1 = words4(splat(v115 as u32)); regs4({ let mut _o = [0u32; 16]; let mut j = 0usize; while j < 16 { _o[j] = ((((w0[j] as u32)).checked_div(((w1[j] as u32))).unwrap_or(0)) as u32); j += 1; } _o }) }, R([vdupq_n_u32(0); 4]));
			v118 = sub_r(v108, mul_r(v116, splat(v115 as u32)));
			v120 = add_r(mul_r(v118, splat(v63 as u32)), v116);
			v121 = (v65 <= 8u32);
			v122 = (v65 <= 16u32);
			if v122 {
				'b17: {
					if ((0u32 < v65)) {
						v156 = v19.wrapping_add((((0u32.wrapping_mul(v69) as u64)).wrapping_mul(4u64)));
						v158 = (((v20.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
						v160 = i9dba7304ac74db9f(cx, fp.wrapping_add(27136), v112[0], v112[1], v112[2], v112[3], v156, ((v158 as u16)), v118[0], v118[1], v118[2], v118[3]);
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
						v174 = i9dba7304ac74db9f(cx, fp.wrapping_add(27136), v112[0], v112[1], v112[2], v112[3], v170, ((v172 as u16)), v118[0], v118[1], v118[2], v118[3]);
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
						v188 = i9dba7304ac74db9f(cx, fp.wrapping_add(27136), v112[0], v112[1], v112[2], v112[3], v184, ((v186 as u16)), v118[0], v118[1], v118[2], v118[3]);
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
						v202 = i9dba7304ac74db9f(cx, fp.wrapping_add(27136), v112[0], v112[1], v112[2], v112[3], v198, ((v200 as u16)), v118[0], v118[1], v118[2], v118[3]);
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
						v216 = i9dba7304ac74db9f(cx, fp.wrapping_add(27136), v112[0], v112[1], v112[2], v112[3], v212, ((v214 as u16)), v118[0], v118[1], v118[2], v118[3]);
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
						v230 = i9dba7304ac74db9f(cx, fp.wrapping_add(27136), v112[0], v112[1], v112[2], v112[3], v226, ((v228 as u16)), v118[0], v118[1], v118[2], v118[3]);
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
						v244 = i9dba7304ac74db9f(cx, fp.wrapping_add(27136), v112[0], v112[1], v112[2], v112[3], v240, ((v242 as u16)), v118[0], v118[1], v118[2], v118[3]);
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
						v258 = i9dba7304ac74db9f(cx, fp.wrapping_add(27136), v112[0], v112[1], v112[2], v112[3], v254, ((v256 as u16)), v118[0], v118[1], v118[2], v118[3]);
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
				v276 = v275;
				v277 = and_r(v112, v276);
				v278 = bic_r(v112, v276);
				v279 = bsl_r(v277, splat(if true { u32::MAX } else { 0 }), splat(if false { u32::MAX } else { 0 }));
				v281 = orr_r(v164, ({ let mut _o = [Z; 4]; let mut r = 0usize; while r < 4 { _o[r] = vshlq_u32(v178.0[r], vdupq_n_s32((((8u32 as u32) % 32) as i32))); r += 1; } R(_o) }));
				v283 = orr_r(v281, ({ let mut _o = [Z; 4]; let mut r = 0usize; while r < 4 { _o[r] = vshlq_u32(v192.0[r], vdupq_n_s32((((16u32 as u32) % 32) as i32))); r += 1; } R(_o) }));
				v286 = bsl_r(v277, orr_r(v283, ({ let mut _o = [Z; 4]; let mut r = 0usize; while r < 4 { _o[r] = vshlq_u32(v206.0[r], vdupq_n_s32((((24u32 as u32) % 32) as i32))); r += 1; } R(_o) })), splat(0u32 as u32));
				v288 = orr_r(v220, ({ let mut _o = [Z; 4]; let mut r = 0usize; while r < 4 { _o[r] = vshlq_u32(v234.0[r], vdupq_n_s32((((8u32 as u32) % 32) as i32))); r += 1; } R(_o) }));
				v290 = orr_r(v288, ({ let mut _o = [Z; 4]; let mut r = 0usize; while r < 4 { _o[r] = vshlq_u32(v248.0[r], vdupq_n_s32((((16u32 as u32) % 32) as i32))); r += 1; } R(_o) }));
				v293 = bsl_r(v277, orr_r(v290, ({ let mut _o = [Z; 4]; let mut r = 0usize; while r < 4 { _o[r] = vshlq_u32(v262.0[r], vdupq_n_s32((((24u32 as u32) % 32) as i32))); r += 1; } R(_o) })), splat(0u32 as u32));
				v294 = any(&v278);
				if v294 {
					v298 = bsl_r(v278, orr_r(v164, ({ let mut _o = [Z; 4]; let mut r = 0usize; while r < 4 { _o[r] = vshlq_u32(v178.0[r], vdupq_n_s32((((16u32 as u32) % 32) as i32))); r += 1; } R(_o) })), splat(0u32 as u32));
					v301 = bsl_r(v278, orr_r(v192, ({ let mut _o = [Z; 4]; let mut r = 0usize; while r < 4 { _o[r] = vshlq_u32(v206.0[r], vdupq_n_s32((((16u32 as u32) % 32) as i32))); r += 1; } R(_o) })), splat(0u32 as u32));
					v304 = bsl_r(v278, orr_r(v220, ({ let mut _o = [Z; 4]; let mut r = 0usize; while r < 4 { _o[r] = vshlq_u32(v234.0[r], vdupq_n_s32((((16u32 as u32) % 32) as i32))); r += 1; } R(_o) })), splat(0u32 as u32));
					v307 = bsl_r(v278, orr_r(v248, ({ let mut _o = [Z; 4]; let mut r = 0usize; while r < 4 { _o[r] = vshlq_u32(v262.0[r], vdupq_n_s32((((16u32 as u32) % 32) as i32))); r += 1; } R(_o) })), splat(0u32 as u32));
					if ((!v121)) {
						'b193: {
							if ((8u32 < v65)) {
								v317 = v19.wrapping_add((((8u32.wrapping_mul(v69) as u64)).wrapping_mul(4u64)));
								v319 = (((v20.wrapping_add(32u64) as u64)) as *const u32).read_unaligned();
								v321 = i9dba7304ac74db9f(cx, fp.wrapping_add(27136), v278[0], v278[1], v278[2], v278[3], v317, ((v319 as u16)), v118[0], v118[1], v118[2], v118[3]);
								v322 = v321;
								v325 = v322;
								break 'b193;
							} else {
								v325 = splat(0u32 as u32);
								break 'b193;
							}
						}
						'b202: {
							if ((9u32 < v65)) {
								v331 = v19.wrapping_add((((9u32.wrapping_mul(v69) as u64)).wrapping_mul(4u64)));
								v333 = (((v20.wrapping_add(36u64) as u64)) as *const u32).read_unaligned();
								v335 = i9dba7304ac74db9f(cx, fp.wrapping_add(27136), v278[0], v278[1], v278[2], v278[3], v331, ((v333 as u16)), v118[0], v118[1], v118[2], v118[3]);
								v336 = v335;
								v339 = v336;
								break 'b202;
							} else {
								v339 = splat(0u32 as u32);
								break 'b202;
							}
						}
						'b205: {
							if ((10u32 < v65)) {
								v345 = v19.wrapping_add((((10u32.wrapping_mul(v69) as u64)).wrapping_mul(4u64)));
								v347 = (((v20.wrapping_add(40u64) as u64)) as *const u32).read_unaligned();
								v349 = i9dba7304ac74db9f(cx, fp.wrapping_add(27136), v278[0], v278[1], v278[2], v278[3], v345, ((v347 as u16)), v118[0], v118[1], v118[2], v118[3]);
								v350 = v349;
								v353 = v350;
								break 'b205;
							} else {
								v353 = splat(0u32 as u32);
								break 'b205;
							}
						}
						'b208: {
							if ((11u32 < v65)) {
								v359 = v19.wrapping_add((((11u32.wrapping_mul(v69) as u64)).wrapping_mul(4u64)));
								v361 = (((v20.wrapping_add(44u64) as u64)) as *const u32).read_unaligned();
								v363 = i9dba7304ac74db9f(cx, fp.wrapping_add(27136), v278[0], v278[1], v278[2], v278[3], v359, ((v361 as u16)), v118[0], v118[1], v118[2], v118[3]);
								v364 = v363;
								v367 = v364;
								break 'b208;
							} else {
								v367 = splat(0u32 as u32);
								break 'b208;
							}
						}
						'b211: {
							if ((12u32 < v65)) {
								v373 = v19.wrapping_add((((12u32.wrapping_mul(v69) as u64)).wrapping_mul(4u64)));
								v375 = (((v20.wrapping_add(48u64) as u64)) as *const u32).read_unaligned();
								v377 = i9dba7304ac74db9f(cx, fp.wrapping_add(27136), v278[0], v278[1], v278[2], v278[3], v373, ((v375 as u16)), v118[0], v118[1], v118[2], v118[3]);
								v378 = v377;
								v381 = v378;
								break 'b211;
							} else {
								v381 = splat(0u32 as u32);
								break 'b211;
							}
						}
						'b214: {
							if ((13u32 < v65)) {
								v387 = v19.wrapping_add((((13u32.wrapping_mul(v69) as u64)).wrapping_mul(4u64)));
								v389 = (((v20.wrapping_add(52u64) as u64)) as *const u32).read_unaligned();
								v391 = i9dba7304ac74db9f(cx, fp.wrapping_add(27136), v278[0], v278[1], v278[2], v278[3], v387, ((v389 as u16)), v118[0], v118[1], v118[2], v118[3]);
								v392 = v391;
								v395 = v392;
								break 'b214;
							} else {
								v395 = splat(0u32 as u32);
								break 'b214;
							}
						}
						'b217: {
							if ((14u32 < v65)) {
								v401 = v19.wrapping_add((((14u32.wrapping_mul(v69) as u64)).wrapping_mul(4u64)));
								v403 = (((v20.wrapping_add(56u64) as u64)) as *const u32).read_unaligned();
								v405 = i9dba7304ac74db9f(cx, fp.wrapping_add(27136), v278[0], v278[1], v278[2], v278[3], v401, ((v403 as u16)), v118[0], v118[1], v118[2], v118[3]);
								v406 = v405;
								v409 = v406;
								break 'b217;
							} else {
								v409 = splat(0u32 as u32);
								break 'b217;
							}
						}
						'b220: {
							if ((15u32 < v65)) {
								v415 = v19.wrapping_add((((15u32.wrapping_mul(v69) as u64)).wrapping_mul(4u64)));
								v417 = (((v20.wrapping_add(60u64) as u64)) as *const u32).read_unaligned();
								v419 = i9dba7304ac74db9f(cx, fp.wrapping_add(27136), v278[0], v278[1], v278[2], v278[3], v415, ((v417 as u16)), v118[0], v118[1], v118[2], v118[3]);
								v420 = v419;
								v423 = v420;
								break 'b220;
							} else {
								v423 = splat(0u32 as u32);
								break 'b220;
							}
						}
						v426 = bsl_r(v278, orr_r(v325, ({ let mut _o = [Z; 4]; let mut r = 0usize; while r < 4 { _o[r] = vshlq_u32(v339.0[r], vdupq_n_s32((((16u32 as u32) % 32) as i32))); r += 1; } R(_o) })), splat(0u32 as u32));
						v429 = bsl_r(v278, orr_r(v353, ({ let mut _o = [Z; 4]; let mut r = 0usize; while r < 4 { _o[r] = vshlq_u32(v367.0[r], vdupq_n_s32((((16u32 as u32) % 32) as i32))); r += 1; } R(_o) })), splat(0u32 as u32));
						v432 = bsl_r(v278, orr_r(v381, ({ let mut _o = [Z; 4]; let mut r = 0usize; while r < 4 { _o[r] = vshlq_u32(v395.0[r], vdupq_n_s32((((16u32 as u32) % 32) as i32))); r += 1; } R(_o) })), splat(0u32 as u32));
						v435 = bsl_r(v278, orr_r(v409, ({ let mut _o = [Z; 4]; let mut r = 0usize; while r < 4 { _o[r] = vshlq_u32(v423.0[r], vdupq_n_s32((((16u32 as u32) % 32) as i32))); r += 1; } R(_o) })), splat(0u32 as u32));
						(v128, v129, v130, v131, v132, v133, v134, v135, v136, v137, v138) = (v279, v286, v293, v298, v301, v304, v307, v426, v429, v432, v435);
						break 'b16;
					} else {
						(v128, v129, v130, v131, v132, v133, v134, v135, v136, v137, v138) = (v279, v286, v293, v298, v301, v304, v307, splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32));
						break 'b16;
					}
				} else {
					(v128, v129, v130, v131, v132, v133, v134, v135, v136, v137, v138) = (v279, v286, v293, splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32));
					break 'b16;
				}
			} else {
				(v128, v129, v130, v131, v132, v133, v134, v135, v136, v137, v138) = (splat(if false { u32::MAX } else { 0 }), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32));
				break 'b16;
			}
		}
		'b23: {
			v142 = ld_u32((0u64.wrapping_add((v23 as u64))) as *const u8, ix_on(v112, v116), 4);
			v143 = add_r(v116, splat(1u32 as u32));
			v147 = ld_u32((0u64.wrapping_add((v23 as u64))) as *const u8, ix_on(v112, v143), 4);
			v148 = v128;
			v149 = and_r(v112, v148);
			v150 = bic_r(v112, v148);
			v151 = any(&v149);
			if v151 {
				(v443, v444, v445, v446, v447, v448, v449, v450, v451, v452, v453, v454, v455, v456) = (v149, v142, v35, splat(if v59 { u32::MAX } else { 0 }), splat(if v59 { u32::MAX } else { 0 }), splat(if v59 { u32::MAX } else { 0 }), splat(if v59 { u32::MAX } else { 0 }), splat(if v59 { u32::MAX } else { 0 }), splat(if v59 { u32::MAX } else { 0 }), splat(if v59 { u32::MAX } else { 0 }), splat(if v59 { u32::MAX } else { 0 }), splat(f32::from_bits(0u32).to_bits()), splat(f32::from_bits(0u32).to_bits()), splat(if false { u32::MAX } else { 0 }));
				'l22: loop {
					'b33: {
						v457 = any(&v443);
						if v457 {
							v465 = add_r(v444, splat(4u32 as u32));
							v467 = cle_r(v465, v147);
							v468 = and_r(v443, v467);
							v469 = any(&v468);
							if v469 {
								v473 = mul64(cat_w(v444, R([vdupq_n_u32(0); 4])), splat64(4u64 as u64));
								v475 = ld_u32((0u64.wrapping_add((v24 as u64))) as *const u8, ix_on(v468, v444), 4);
								v476 = add_r(v444, splat(1u32 as u32));
								v478 = mul64(cat_w(v476, R([vdupq_n_u32(0); 4])), splat64(4u64 as u64));
								v480 = ld_u32((0u64.wrapping_add((v24 as u64))) as *const u8, ix_on(v468, v476), 4);
								v481 = add_r(v444, splat(2u32 as u32));
								v483 = mul64(cat_w(v481, R([vdupq_n_u32(0); 4])), splat64(4u64 as u64));
								v485 = ld_u32((0u64.wrapping_add((v24 as u64))) as *const u8, ix_on(v468, v481), 4);
								v486 = add_r(v444, splat(3u32 as u32));
								v488 = mul64(cat_w(v486, R([vdupq_n_u32(0); 4])), splat64(4u64 as u64));
								v490 = ld_u32((0u64.wrapping_add((v24 as u64))) as *const u8, ix_on(v468, v486), 4);
								(v493, v494, v495, v496, v497, v498, v499, v500, v501, v502) = (v468, splat(0u32 as u32), v475, v480, v485, v490, v446, v447, v448, v449);
								'l37: loop {
									'b55: {
										v503 = any(&v493);
										if v503 {
											'b61: {
												v516 = (words4(clt_r(v494, splat(v67 as u32)))[first(&v493) & 15] != 0);
												if v516 {
													v520 = bsl_r(v493, ({ let mut _o = [Z; 4]; let mut r = 0usize; while r < 4 { _o[r] = vcgeq_s32(vreinterpretq_s32_u32(v495.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r])); r += 1; } R(_o) }), splat(if v516 { u32::MAX } else { 0 }));
													v523 = v520;
													break 'b61;
												} else {
													v523 = splat(if v516 { u32::MAX } else { 0 });
													break 'b61;
												}
											}
											v525 = and_r(v523, ({ let mut _o = [Z; 4]; let mut r = 0usize; while r < 4 { _o[r] = vcgeq_s32(vreinterpretq_s32_u32(v496.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r])); r += 1; } R(_o) }));
											v527 = and_r(v525, ({ let mut _o = [Z; 4]; let mut r = 0usize; while r < 4 { _o[r] = vcgeq_s32(vreinterpretq_s32_u32(v497.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r])); r += 1; } R(_o) }));
											v530 = and_r(v527, ({ let mut _o = [Z; 4]; let mut r = 0usize; while r < 4 { _o[r] = vcgeq_s32(vreinterpretq_s32_u32(v498.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r])); r += 1; } R(_o) }));
											v531 = and_r(v493, v530);
											v532 = any(&v531);
											if v532 {
												'b92: {
													v535 = mul_r(v495, splat(2u32 as u32));
													v537 = mul64(cat_w(v535, R([vdupq_n_u32(0); 4])), splat64(8u64 as u64));
													v539 = ld_u64((0u64.wrapping_add((v21 as u64))) as *const u8, ix_on(v531, v535), 8);
													v540 = v21.wrapping_add(8u64);
													v542 = ld_u64((0u64.wrapping_add((v540 as u64))) as *const u8, ix_on(v531, v535), 8);
													v543 = lo::<4, 8>(v539);
													v545 = lo::<4, 8>(shr64(v539, (32u64 as u32) % 64));
													v546 = and_r(v543, splat(65535u32 as u32));
													v547 = { let mut _o = [Z; 4]; let mut r = 0usize; while r < 4 { _o[r] = vshlq_u32(v543.0[r], vdupq_n_s32(-(((24u32 as u32) % 32) as i32))); r += 1; } R(_o) };
													v549 = clt_r(v546, splat(4u32 as u32));
													v550 = bic_r(v531, v549);
													v551 = bsl_r(v550, v130, v129);
													v555 = and_r(({ let mut _o = [Z; 4]; let mut r = 0usize; while r < 4 { _o[r] = vshlq_u32(v551.0[r], vnegq_s32(vreinterpretq_s32_u32(vandq_u32(({ let mut _o = [Z; 4]; let mut r = 0usize; while r < 4 { _o[r] = vshlq_u32(and_r(v546, splat(3u32 as u32)).0[r], vdupq_n_s32((((3u32 as u32) % 32) as i32))); r += 1; } R(_o) }).0[r], vdupq_n_u32(31))))); r += 1; } R(_o) }), splat(255u32 as u32));
													v557 = clt_r(v547, splat(2u32 as u32));
													v558 = and_r(v531, v557);
													v559 = bic_r(v531, v557);
													v561 = ceq_r(v547, splat(1u32 as u32));
													v562 = bic_r(v558, v561);
													v564 = and_r(clt_r(v555, v545), splat(1));
													v569 = bsl_r(v558, cne_r(bsl_r(v562, and_r(ceq_r(v555, v545), splat(1)), v564), R([vdupq_n_u32(0); 4])), v499);
													v570 = any(&v559);
													if v570 {
														v576 = add64(splat64(v22 as u64), mul64(cat_w(mul_r(v545, splat(16u32 as u32)), R([vdupq_n_u32(0); 4])), splat64(4u64 as u64)));
														v578 = and_r(v555, splat(0xffff));
														v579 = clt_r(v578, splat(512u32 as u32));
														v580 = v579;
														v581 = and_r(v559, v580);
														v586 = lda_u32(add64(v576, mul64(cat_w(({ let mut _o = [Z; 4]; let mut r = 0usize; while r < 4 { _o[r] = vshlq_u32(v578.0[r], vdupq_n_s32(-(((5u32 as u32) % 32) as i32))); r += 1; } R(_o) }), R([vdupq_n_u32(0); 4])), splat64(4u64 as u64))), v581);
														v592 = bsl_r(v559, and_r(v579, cne_r(and_r(({ let mut _o = [Z; 4]; let mut r = 0usize; while r < 4 { _o[r] = vshlq_u32(v586.0[r], vnegq_s32(vreinterpretq_s32_u32(vandq_u32(and_r(v578, splat(31u32 as u32)).0[r], vdupq_n_u32(31))))); r += 1; } R(_o) }), splat(1u32 as u32)), splat(0u32 as u32))), v569);
														v595 = v592;
														break 'b92;
													} else {
														v595 = v569;
														break 'b92;
													}
												}
												'b119: {
													v596 = v595;
													v597 = bic_r(v531, v596);
													v598 = lo::<4, 8>(v542);
													v603 = bsl_r(v531, bsl_r(v597, (lo::<4, 8>(shr64(v542, (32u64 as u32) % 64))), v598), v495);
													v605 = mul_r(v496, splat(2u32 as u32));
													v607 = mul64(cat_w(v605, R([vdupq_n_u32(0); 4])), splat64(8u64 as u64));
													v609 = ld_u64((0u64.wrapping_add((v21 as u64))) as *const u8, ix_on(v531, v605), 8);
													v611 = ld_u64((0u64.wrapping_add((v540 as u64))) as *const u8, ix_on(v531, v605), 8);
													v612 = lo::<4, 8>(v609);
													v614 = lo::<4, 8>(shr64(v609, (32u64 as u32) % 64));
													v615 = and_r(v612, splat(65535u32 as u32));
													v616 = { let mut _o = [Z; 4]; let mut r = 0usize; while r < 4 { _o[r] = vshlq_u32(v612.0[r], vdupq_n_s32(-(((24u32 as u32) % 32) as i32))); r += 1; } R(_o) };
													v618 = clt_r(v615, splat(4u32 as u32));
													v619 = bic_r(v531, v618);
													v620 = bsl_r(v619, v130, v129);
													v624 = and_r(({ let mut _o = [Z; 4]; let mut r = 0usize; while r < 4 { _o[r] = vshlq_u32(v620.0[r], vnegq_s32(vreinterpretq_s32_u32(vandq_u32(({ let mut _o = [Z; 4]; let mut r = 0usize; while r < 4 { _o[r] = vshlq_u32(and_r(v615, splat(3u32 as u32)).0[r], vdupq_n_s32((((3u32 as u32) % 32) as i32))); r += 1; } R(_o) }).0[r], vdupq_n_u32(31))))); r += 1; } R(_o) }), splat(255u32 as u32));
													v626 = clt_r(v616, splat(2u32 as u32));
													v627 = and_r(v531, v626);
													v628 = bic_r(v531, v626);
													v630 = ceq_r(v616, splat(1u32 as u32));
													v631 = bic_r(v627, v630);
													v633 = and_r(clt_r(v624, v614), splat(1));
													v638 = bsl_r(v627, cne_r(bsl_r(v631, and_r(ceq_r(v624, v614), splat(1)), v633), R([vdupq_n_u32(0); 4])), v500);
													v639 = any(&v628);
													if v639 {
														v644 = add64(splat64(v22 as u64), mul64(cat_w(mul_r(v614, splat(16u32 as u32)), R([vdupq_n_u32(0); 4])), splat64(4u64 as u64)));
														v646 = and_r(v624, splat(0xffff));
														v647 = clt_r(v646, splat(512u32 as u32));
														v648 = v647;
														v649 = and_r(v628, v648);
														v654 = lda_u32(add64(v644, mul64(cat_w(({ let mut _o = [Z; 4]; let mut r = 0usize; while r < 4 { _o[r] = vshlq_u32(v646.0[r], vdupq_n_s32(-(((5u32 as u32) % 32) as i32))); r += 1; } R(_o) }), R([vdupq_n_u32(0); 4])), splat64(4u64 as u64))), v649);
														v660 = bsl_r(v628, and_r(v647, cne_r(and_r(({ let mut _o = [Z; 4]; let mut r = 0usize; while r < 4 { _o[r] = vshlq_u32(v654.0[r], vnegq_s32(vreinterpretq_s32_u32(vandq_u32(and_r(v646, splat(31u32 as u32)).0[r], vdupq_n_u32(31))))); r += 1; } R(_o) }), splat(1u32 as u32)), splat(0u32 as u32))), v638);
														v663 = v660;
														break 'b119;
													} else {
														v663 = v638;
														break 'b119;
													}
												}
												'b148: {
													v664 = v663;
													v665 = bic_r(v531, v664);
													v666 = lo::<4, 8>(v611);
													v671 = bsl_r(v531, bsl_r(v665, (lo::<4, 8>(shr64(v611, (32u64 as u32) % 64))), v666), v496);
													v673 = mul_r(v497, splat(2u32 as u32));
													v675 = mul64(cat_w(v673, R([vdupq_n_u32(0); 4])), splat64(8u64 as u64));
													v677 = ld_u64((0u64.wrapping_add((v21 as u64))) as *const u8, ix_on(v531, v673), 8);
													v679 = ld_u64((0u64.wrapping_add((v540 as u64))) as *const u8, ix_on(v531, v673), 8);
													v680 = lo::<4, 8>(v677);
													v682 = lo::<4, 8>(shr64(v677, (32u64 as u32) % 64));
													v683 = and_r(v680, splat(65535u32 as u32));
													v684 = { let mut _o = [Z; 4]; let mut r = 0usize; while r < 4 { _o[r] = vshlq_u32(v680.0[r], vdupq_n_s32(-(((24u32 as u32) % 32) as i32))); r += 1; } R(_o) };
													v686 = clt_r(v683, splat(4u32 as u32));
													v687 = bic_r(v531, v686);
													v688 = bsl_r(v687, v130, v129);
													v692 = and_r(({ let mut _o = [Z; 4]; let mut r = 0usize; while r < 4 { _o[r] = vshlq_u32(v688.0[r], vnegq_s32(vreinterpretq_s32_u32(vandq_u32(({ let mut _o = [Z; 4]; let mut r = 0usize; while r < 4 { _o[r] = vshlq_u32(and_r(v683, splat(3u32 as u32)).0[r], vdupq_n_s32((((3u32 as u32) % 32) as i32))); r += 1; } R(_o) }).0[r], vdupq_n_u32(31))))); r += 1; } R(_o) }), splat(255u32 as u32));
													v694 = clt_r(v684, splat(2u32 as u32));
													v695 = and_r(v531, v694);
													v696 = bic_r(v531, v694);
													v698 = ceq_r(v684, splat(1u32 as u32));
													v699 = bic_r(v695, v698);
													v701 = and_r(clt_r(v692, v682), splat(1));
													v706 = bsl_r(v695, cne_r(bsl_r(v699, and_r(ceq_r(v692, v682), splat(1)), v701), R([vdupq_n_u32(0); 4])), v501);
													v707 = any(&v696);
													if v707 {
														v712 = add64(splat64(v22 as u64), mul64(cat_w(mul_r(v682, splat(16u32 as u32)), R([vdupq_n_u32(0); 4])), splat64(4u64 as u64)));
														v714 = and_r(v692, splat(0xffff));
														v715 = clt_r(v714, splat(512u32 as u32));
														v716 = v715;
														v717 = and_r(v696, v716);
														v722 = lda_u32(add64(v712, mul64(cat_w(({ let mut _o = [Z; 4]; let mut r = 0usize; while r < 4 { _o[r] = vshlq_u32(v714.0[r], vdupq_n_s32(-(((5u32 as u32) % 32) as i32))); r += 1; } R(_o) }), R([vdupq_n_u32(0); 4])), splat64(4u64 as u64))), v717);
														v728 = bsl_r(v696, and_r(v715, cne_r(and_r(({ let mut _o = [Z; 4]; let mut r = 0usize; while r < 4 { _o[r] = vshlq_u32(v722.0[r], vnegq_s32(vreinterpretq_s32_u32(vandq_u32(and_r(v714, splat(31u32 as u32)).0[r], vdupq_n_u32(31))))); r += 1; } R(_o) }), splat(1u32 as u32)), splat(0u32 as u32))), v706);
														v731 = v728;
														break 'b148;
													} else {
														v731 = v706;
														break 'b148;
													}
												}
												'b167: {
													v732 = v731;
													v733 = bic_r(v531, v732);
													v734 = lo::<4, 8>(v679);
													v739 = bsl_r(v531, bsl_r(v733, (lo::<4, 8>(shr64(v679, (32u64 as u32) % 64))), v734), v497);
													v741 = mul_r(v498, splat(2u32 as u32));
													v743 = mul64(cat_w(v741, R([vdupq_n_u32(0); 4])), splat64(8u64 as u64));
													v745 = ld_u64((0u64.wrapping_add((v21 as u64))) as *const u8, ix_on(v531, v741), 8);
													v747 = ld_u64((0u64.wrapping_add((v540 as u64))) as *const u8, ix_on(v531, v741), 8);
													v748 = lo::<4, 8>(v745);
													v750 = lo::<4, 8>(shr64(v745, (32u64 as u32) % 64));
													v751 = and_r(v748, splat(65535u32 as u32));
													v752 = { let mut _o = [Z; 4]; let mut r = 0usize; while r < 4 { _o[r] = vshlq_u32(v748.0[r], vdupq_n_s32(-(((24u32 as u32) % 32) as i32))); r += 1; } R(_o) };
													v754 = clt_r(v751, splat(4u32 as u32));
													v755 = bic_r(v531, v754);
													v756 = bsl_r(v755, v130, v129);
													v760 = and_r(({ let mut _o = [Z; 4]; let mut r = 0usize; while r < 4 { _o[r] = vshlq_u32(v756.0[r], vnegq_s32(vreinterpretq_s32_u32(vandq_u32(({ let mut _o = [Z; 4]; let mut r = 0usize; while r < 4 { _o[r] = vshlq_u32(and_r(v751, splat(3u32 as u32)).0[r], vdupq_n_s32((((3u32 as u32) % 32) as i32))); r += 1; } R(_o) }).0[r], vdupq_n_u32(31))))); r += 1; } R(_o) }), splat(255u32 as u32));
													v762 = clt_r(v752, splat(2u32 as u32));
													v763 = and_r(v531, v762);
													v764 = bic_r(v531, v762);
													v766 = ceq_r(v752, splat(1u32 as u32));
													v767 = bic_r(v763, v766);
													v769 = and_r(clt_r(v760, v750), splat(1));
													v774 = bsl_r(v763, cne_r(bsl_r(v767, and_r(ceq_r(v760, v750), splat(1)), v769), R([vdupq_n_u32(0); 4])), v502);
													v775 = any(&v764);
													if v775 {
														v780 = add64(splat64(v22 as u64), mul64(cat_w(mul_r(v750, splat(16u32 as u32)), R([vdupq_n_u32(0); 4])), splat64(4u64 as u64)));
														v782 = and_r(v760, splat(0xffff));
														v783 = clt_r(v782, splat(512u32 as u32));
														v784 = v783;
														v785 = and_r(v764, v784);
														v790 = lda_u32(add64(v780, mul64(cat_w(({ let mut _o = [Z; 4]; let mut r = 0usize; while r < 4 { _o[r] = vshlq_u32(v782.0[r], vdupq_n_s32(-(((5u32 as u32) % 32) as i32))); r += 1; } R(_o) }), R([vdupq_n_u32(0); 4])), splat64(4u64 as u64))), v785);
														v796 = bsl_r(v764, and_r(v783, cne_r(and_r(({ let mut _o = [Z; 4]; let mut r = 0usize; while r < 4 { _o[r] = vshlq_u32(v790.0[r], vnegq_s32(vreinterpretq_s32_u32(vandq_u32(and_r(v782, splat(31u32 as u32)).0[r], vdupq_n_u32(31))))); r += 1; } R(_o) }), splat(1u32 as u32)), splat(0u32 as u32))), v774);
														v799 = v796;
														break 'b167;
													} else {
														v799 = v774;
														break 'b167;
													}
												}
												v800 = v799;
												v801 = bic_r(v531, v800);
												v802 = lo::<4, 8>(v747);
												v807 = bsl_r(v531, bsl_r(v801, (lo::<4, 8>(shr64(v747, (32u64 as u32) % 64))), v802), v498);
												v808 = bic_r(v531, v111);
												v809 = any(&v808);
												if v809 {
													v812 = bsl_r(v808, add_r(v494, splat(1u32 as u32)), v494);
													(v493, v494, v495, v496, v497, v498, v499, v500, v501, v502) = (v808, v812, v603, v671, v739, v807, v595, v663, v731, v799);
													continue 'l37;
												} else {
													(v505, v506, v507, v508, v509, v510, v511, v512) = (v603, v671, v739, v807, v595, v663, v731, v799);
													break 'b55;
												}
											} else {
												(v505, v506, v507, v508, v509, v510, v511, v512) = (v495, v496, v497, v498, v499, v500, v501, v502);
												break 'b55;
											}
										} else {
											(v505, v506, v507, v508, v509, v510, v511, v512) = (v495, v496, v497, v498, v499, v500, v501, v502);
											break 'b55;
										}
									}
									v513 = bic_r(v468, v111);
									(v815, v816, v817, v818) = (v513, v494, v505, v450);
									'l62: loop {
										'b84: {
											v819 = any(&v815);
											if v819 {
												v824 = clt_r(v816, splat(v67 as u32));
												v827 = and_r(v824, ({ let mut _o = [Z; 4]; let mut r = 0usize; while r < 4 { _o[r] = vcgeq_s32(vreinterpretq_s32_u32(v817.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r])); r += 1; } R(_o) }));
												v828 = and_r(v815, v827);
												v829 = any(&v828);
												if v829 {
													'b107: {
														v833 = mul_r(v817, splat(2u32 as u32));
														v835 = mul64(cat_w(v833, R([vdupq_n_u32(0); 4])), splat64(8u64 as u64));
														v837 = ld_u64((0u64.wrapping_add((v21 as u64))) as *const u8, ix_on(v828, v833), 8);
														v838 = v21.wrapping_add(8u64);
														v840 = ld_u64((0u64.wrapping_add((v838 as u64))) as *const u8, ix_on(v828, v833), 8);
														v841 = lo::<4, 8>(v837);
														v843 = lo::<4, 8>(shr64(v837, (32u64 as u32) % 64));
														v844 = and_r(v841, splat(65535u32 as u32));
														v845 = { let mut _o = [Z; 4]; let mut r = 0usize; while r < 4 { _o[r] = vshlq_u32(v841.0[r], vdupq_n_s32(-(((24u32 as u32) % 32) as i32))); r += 1; } R(_o) };
														v847 = clt_r(v844, splat(4u32 as u32));
														v848 = bic_r(v828, v847);
														v849 = bsl_r(v848, v130, v129);
														v853 = and_r(({ let mut _o = [Z; 4]; let mut r = 0usize; while r < 4 { _o[r] = vshlq_u32(v849.0[r], vnegq_s32(vreinterpretq_s32_u32(vandq_u32(({ let mut _o = [Z; 4]; let mut r = 0usize; while r < 4 { _o[r] = vshlq_u32(and_r(v844, splat(3u32 as u32)).0[r], vdupq_n_s32((((3u32 as u32) % 32) as i32))); r += 1; } R(_o) }).0[r], vdupq_n_u32(31))))); r += 1; } R(_o) }), splat(255u32 as u32));
														v855 = clt_r(v845, splat(2u32 as u32));
														v856 = and_r(v828, v855);
														v857 = bic_r(v828, v855);
														v859 = ceq_r(v845, splat(1u32 as u32));
														v860 = bic_r(v856, v859);
														v862 = and_r(clt_r(v853, v843), splat(1));
														v867 = bsl_r(v856, cne_r(bsl_r(v860, and_r(ceq_r(v853, v843), splat(1)), v862), R([vdupq_n_u32(0); 4])), v818);
														v868 = any(&v857);
														if v868 {
															v874 = add64(splat64(v22 as u64), mul64(cat_w(mul_r(v843, splat(16u32 as u32)), R([vdupq_n_u32(0); 4])), splat64(4u64 as u64)));
															v876 = and_r(v853, splat(0xffff));
															v877 = clt_r(v876, splat(512u32 as u32));
															v878 = v877;
															v879 = and_r(v857, v878);
															v884 = lda_u32(add64(v874, mul64(cat_w(({ let mut _o = [Z; 4]; let mut r = 0usize; while r < 4 { _o[r] = vshlq_u32(v876.0[r], vdupq_n_s32(-(((5u32 as u32) % 32) as i32))); r += 1; } R(_o) }), R([vdupq_n_u32(0); 4])), splat64(4u64 as u64))), v879);
															v890 = bsl_r(v857, and_r(v877, cne_r(and_r(({ let mut _o = [Z; 4]; let mut r = 0usize; while r < 4 { _o[r] = vshlq_u32(v884.0[r], vnegq_s32(vreinterpretq_s32_u32(vandq_u32(and_r(v876, splat(31u32 as u32)).0[r], vdupq_n_u32(31))))); r += 1; } R(_o) }), splat(1u32 as u32)), splat(0u32 as u32))), v867);
															v893 = v890;
															break 'b107;
														} else {
															v893 = v867;
															break 'b107;
														}
													}
													v894 = v893;
													v895 = bic_r(v828, v894);
													v896 = lo::<4, 8>(v840);
													v901 = bsl_r(v828, bsl_r(v895, (lo::<4, 8>(shr64(v840, (32u64 as u32) % 64))), v896), v817);
													v902 = bic_r(v828, v111);
													v903 = any(&v902);
													if v903 {
														v905 = add_r(v816, splat(1u32 as u32));
														(v815, v816, v817, v818) = (v902, v905, v901, v893);
														continue 'l62;
													} else {
														(v821, v822) = (v901, v893);
														break 'b84;
													}
												} else {
													(v821, v822) = (v817, v818);
													break 'b84;
												}
											} else {
												(v821, v822) = (v817, v818);
												break 'b84;
											}
										}
										(v908, v909, v910, v911) = (v513, v494, v506, v451);
										'l95: loop {
											'b124: {
												v912 = any(&v908);
												if v912 {
													v917 = clt_r(v909, splat(v67 as u32));
													v920 = and_r(v917, ({ let mut _o = [Z; 4]; let mut r = 0usize; while r < 4 { _o[r] = vcgeq_s32(vreinterpretq_s32_u32(v910.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r])); r += 1; } R(_o) }));
													v921 = and_r(v908, v920);
													v922 = any(&v921);
													if v922 {
														'b149: {
															v926 = mul_r(v910, splat(2u32 as u32));
															v928 = mul64(cat_w(v926, R([vdupq_n_u32(0); 4])), splat64(8u64 as u64));
															v930 = ld_u64((0u64.wrapping_add((v21 as u64))) as *const u8, ix_on(v921, v926), 8);
															v931 = v21.wrapping_add(8u64);
															v933 = ld_u64((0u64.wrapping_add((v931 as u64))) as *const u8, ix_on(v921, v926), 8);
															v934 = lo::<4, 8>(v930);
															v936 = lo::<4, 8>(shr64(v930, (32u64 as u32) % 64));
															v937 = and_r(v934, splat(65535u32 as u32));
															v938 = { let mut _o = [Z; 4]; let mut r = 0usize; while r < 4 { _o[r] = vshlq_u32(v934.0[r], vdupq_n_s32(-(((24u32 as u32) % 32) as i32))); r += 1; } R(_o) };
															v940 = clt_r(v937, splat(4u32 as u32));
															v941 = bic_r(v921, v940);
															v942 = bsl_r(v941, v130, v129);
															v946 = and_r(({ let mut _o = [Z; 4]; let mut r = 0usize; while r < 4 { _o[r] = vshlq_u32(v942.0[r], vnegq_s32(vreinterpretq_s32_u32(vandq_u32(({ let mut _o = [Z; 4]; let mut r = 0usize; while r < 4 { _o[r] = vshlq_u32(and_r(v937, splat(3u32 as u32)).0[r], vdupq_n_s32((((3u32 as u32) % 32) as i32))); r += 1; } R(_o) }).0[r], vdupq_n_u32(31))))); r += 1; } R(_o) }), splat(255u32 as u32));
															v948 = clt_r(v938, splat(2u32 as u32));
															v949 = and_r(v921, v948);
															v950 = bic_r(v921, v948);
															v952 = ceq_r(v938, splat(1u32 as u32));
															v953 = bic_r(v949, v952);
															v955 = and_r(clt_r(v946, v936), splat(1));
															v960 = bsl_r(v949, cne_r(bsl_r(v953, and_r(ceq_r(v946, v936), splat(1)), v955), R([vdupq_n_u32(0); 4])), v911);
															v961 = any(&v950);
															if v961 {
																v967 = add64(splat64(v22 as u64), mul64(cat_w(mul_r(v936, splat(16u32 as u32)), R([vdupq_n_u32(0); 4])), splat64(4u64 as u64)));
																v969 = and_r(v946, splat(0xffff));
																v970 = clt_r(v969, splat(512u32 as u32));
																v971 = v970;
																v972 = and_r(v950, v971);
																v977 = lda_u32(add64(v967, mul64(cat_w(({ let mut _o = [Z; 4]; let mut r = 0usize; while r < 4 { _o[r] = vshlq_u32(v969.0[r], vdupq_n_s32(-(((5u32 as u32) % 32) as i32))); r += 1; } R(_o) }), R([vdupq_n_u32(0); 4])), splat64(4u64 as u64))), v972);
																v983 = bsl_r(v950, and_r(v970, cne_r(and_r(({ let mut _o = [Z; 4]; let mut r = 0usize; while r < 4 { _o[r] = vshlq_u32(v977.0[r], vnegq_s32(vreinterpretq_s32_u32(vandq_u32(and_r(v969, splat(31u32 as u32)).0[r], vdupq_n_u32(31))))); r += 1; } R(_o) }), splat(1u32 as u32)), splat(0u32 as u32))), v960);
																v986 = v983;
																break 'b149;
															} else {
																v986 = v960;
																break 'b149;
															}
														}
														v987 = v986;
														v988 = bic_r(v921, v987);
														v989 = lo::<4, 8>(v933);
														v994 = bsl_r(v921, bsl_r(v988, (lo::<4, 8>(shr64(v933, (32u64 as u32) % 64))), v989), v910);
														v995 = bic_r(v921, v111);
														v996 = any(&v995);
														if v996 {
															v998 = add_r(v909, splat(1u32 as u32));
															(v908, v909, v910, v911) = (v995, v998, v994, v986);
															continue 'l95;
														} else {
															(v914, v915) = (v994, v986);
															break 'b124;
														}
													} else {
														(v914, v915) = (v910, v911);
														break 'b124;
													}
												} else {
													(v914, v915) = (v910, v911);
													break 'b124;
												}
											}
											(v1001, v1002, v1003, v1004) = (v513, v494, v507, v452);
											'l138: loop {
												'b164: {
													v1005 = any(&v1001);
													if v1005 {
														v1010 = clt_r(v1002, splat(v67 as u32));
														v1013 = and_r(v1010, ({ let mut _o = [Z; 4]; let mut r = 0usize; while r < 4 { _o[r] = vcgeq_s32(vreinterpretq_s32_u32(v1003.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r])); r += 1; } R(_o) }));
														v1014 = and_r(v1001, v1013);
														v1015 = any(&v1014);
														if v1015 {
															'b177: {
																v1019 = mul_r(v1003, splat(2u32 as u32));
																v1021 = mul64(cat_w(v1019, R([vdupq_n_u32(0); 4])), splat64(8u64 as u64));
																v1023 = ld_u64((0u64.wrapping_add((v21 as u64))) as *const u8, ix_on(v1014, v1019), 8);
																v1024 = v21.wrapping_add(8u64);
																v1026 = ld_u64((0u64.wrapping_add((v1024 as u64))) as *const u8, ix_on(v1014, v1019), 8);
																v1027 = lo::<4, 8>(v1023);
																v1029 = lo::<4, 8>(shr64(v1023, (32u64 as u32) % 64));
																v1030 = and_r(v1027, splat(65535u32 as u32));
																v1031 = { let mut _o = [Z; 4]; let mut r = 0usize; while r < 4 { _o[r] = vshlq_u32(v1027.0[r], vdupq_n_s32(-(((24u32 as u32) % 32) as i32))); r += 1; } R(_o) };
																v1033 = clt_r(v1030, splat(4u32 as u32));
																v1034 = bic_r(v1014, v1033);
																v1035 = bsl_r(v1034, v130, v129);
																v1039 = and_r(({ let mut _o = [Z; 4]; let mut r = 0usize; while r < 4 { _o[r] = vshlq_u32(v1035.0[r], vnegq_s32(vreinterpretq_s32_u32(vandq_u32(({ let mut _o = [Z; 4]; let mut r = 0usize; while r < 4 { _o[r] = vshlq_u32(and_r(v1030, splat(3u32 as u32)).0[r], vdupq_n_s32((((3u32 as u32) % 32) as i32))); r += 1; } R(_o) }).0[r], vdupq_n_u32(31))))); r += 1; } R(_o) }), splat(255u32 as u32));
																v1041 = clt_r(v1031, splat(2u32 as u32));
																v1042 = and_r(v1014, v1041);
																v1043 = bic_r(v1014, v1041);
																v1045 = ceq_r(v1031, splat(1u32 as u32));
																v1046 = bic_r(v1042, v1045);
																v1048 = and_r(clt_r(v1039, v1029), splat(1));
																v1053 = bsl_r(v1042, cne_r(bsl_r(v1046, and_r(ceq_r(v1039, v1029), splat(1)), v1048), R([vdupq_n_u32(0); 4])), v1004);
																v1054 = any(&v1043);
																if v1054 {
																	v1060 = add64(splat64(v22 as u64), mul64(cat_w(mul_r(v1029, splat(16u32 as u32)), R([vdupq_n_u32(0); 4])), splat64(4u64 as u64)));
																	v1062 = and_r(v1039, splat(0xffff));
																	v1063 = clt_r(v1062, splat(512u32 as u32));
																	v1064 = v1063;
																	v1065 = and_r(v1043, v1064);
																	v1070 = lda_u32(add64(v1060, mul64(cat_w(({ let mut _o = [Z; 4]; let mut r = 0usize; while r < 4 { _o[r] = vshlq_u32(v1062.0[r], vdupq_n_s32(-(((5u32 as u32) % 32) as i32))); r += 1; } R(_o) }), R([vdupq_n_u32(0); 4])), splat64(4u64 as u64))), v1065);
																	v1076 = bsl_r(v1043, and_r(v1063, cne_r(and_r(({ let mut _o = [Z; 4]; let mut r = 0usize; while r < 4 { _o[r] = vshlq_u32(v1070.0[r], vnegq_s32(vreinterpretq_s32_u32(vandq_u32(and_r(v1062, splat(31u32 as u32)).0[r], vdupq_n_u32(31))))); r += 1; } R(_o) }), splat(1u32 as u32)), splat(0u32 as u32))), v1053);
																	v1079 = v1076;
																	break 'b177;
																} else {
																	v1079 = v1053;
																	break 'b177;
																}
															}
															v1080 = v1079;
															v1081 = bic_r(v1014, v1080);
															v1082 = lo::<4, 8>(v1026);
															v1087 = bsl_r(v1014, bsl_r(v1081, (lo::<4, 8>(shr64(v1026, (32u64 as u32) % 64))), v1082), v1003);
															v1088 = bic_r(v1014, v111);
															v1089 = any(&v1088);
															if v1089 {
																v1091 = add_r(v1002, splat(1u32 as u32));
																(v1001, v1002, v1003, v1004) = (v1088, v1091, v1087, v1079);
																continue 'l138;
															} else {
																(v1007, v1008) = (v1087, v1079);
																break 'b164;
															}
														} else {
															(v1007, v1008) = (v1003, v1004);
															break 'b164;
														}
													} else {
														(v1007, v1008) = (v1003, v1004);
														break 'b164;
													}
												}
												(v1094, v1095, v1096, v1097) = (v513, v494, v508, v453);
												'l170: loop {
													'b186: {
														v1098 = any(&v1094);
														if v1098 {
															v1120 = clt_r(v1095, splat(v67 as u32));
															v1123 = and_r(v1120, ({ let mut _o = [Z; 4]; let mut r = 0usize; while r < 4 { _o[r] = vcgeq_s32(vreinterpretq_s32_u32(v1096.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r])); r += 1; } R(_o) }));
															v1124 = and_r(v1094, v1123);
															v1125 = any(&v1124);
															if v1125 {
																'b194: {
																	v1129 = mul_r(v1096, splat(2u32 as u32));
																	v1131 = mul64(cat_w(v1129, R([vdupq_n_u32(0); 4])), splat64(8u64 as u64));
																	v1133 = ld_u64((0u64.wrapping_add((v21 as u64))) as *const u8, ix_on(v1124, v1129), 8);
																	v1134 = v21.wrapping_add(8u64);
																	v1136 = ld_u64((0u64.wrapping_add((v1134 as u64))) as *const u8, ix_on(v1124, v1129), 8);
																	v1137 = lo::<4, 8>(v1133);
																	v1139 = lo::<4, 8>(shr64(v1133, (32u64 as u32) % 64));
																	v1140 = and_r(v1137, splat(65535u32 as u32));
																	v1141 = { let mut _o = [Z; 4]; let mut r = 0usize; while r < 4 { _o[r] = vshlq_u32(v1137.0[r], vdupq_n_s32(-(((24u32 as u32) % 32) as i32))); r += 1; } R(_o) };
																	v1143 = clt_r(v1140, splat(4u32 as u32));
																	v1144 = bic_r(v1124, v1143);
																	v1145 = bsl_r(v1144, v130, v129);
																	v1149 = and_r(({ let mut _o = [Z; 4]; let mut r = 0usize; while r < 4 { _o[r] = vshlq_u32(v1145.0[r], vnegq_s32(vreinterpretq_s32_u32(vandq_u32(({ let mut _o = [Z; 4]; let mut r = 0usize; while r < 4 { _o[r] = vshlq_u32(and_r(v1140, splat(3u32 as u32)).0[r], vdupq_n_s32((((3u32 as u32) % 32) as i32))); r += 1; } R(_o) }).0[r], vdupq_n_u32(31))))); r += 1; } R(_o) }), splat(255u32 as u32));
																	v1151 = clt_r(v1141, splat(2u32 as u32));
																	v1152 = and_r(v1124, v1151);
																	v1153 = bic_r(v1124, v1151);
																	v1155 = ceq_r(v1141, splat(1u32 as u32));
																	v1156 = bic_r(v1152, v1155);
																	v1158 = and_r(clt_r(v1149, v1139), splat(1));
																	v1163 = bsl_r(v1152, cne_r(bsl_r(v1156, and_r(ceq_r(v1149, v1139), splat(1)), v1158), R([vdupq_n_u32(0); 4])), v1097);
																	v1164 = any(&v1153);
																	if v1164 {
																		v1170 = add64(splat64(v22 as u64), mul64(cat_w(mul_r(v1139, splat(16u32 as u32)), R([vdupq_n_u32(0); 4])), splat64(4u64 as u64)));
																		v1172 = and_r(v1149, splat(0xffff));
																		v1173 = clt_r(v1172, splat(512u32 as u32));
																		v1174 = v1173;
																		v1175 = and_r(v1153, v1174);
																		v1180 = lda_u32(add64(v1170, mul64(cat_w(({ let mut _o = [Z; 4]; let mut r = 0usize; while r < 4 { _o[r] = vshlq_u32(v1172.0[r], vdupq_n_s32(-(((5u32 as u32) % 32) as i32))); r += 1; } R(_o) }), R([vdupq_n_u32(0); 4])), splat64(4u64 as u64))), v1175);
																		v1186 = bsl_r(v1153, and_r(v1173, cne_r(and_r(({ let mut _o = [Z; 4]; let mut r = 0usize; while r < 4 { _o[r] = vshlq_u32(v1180.0[r], vnegq_s32(vreinterpretq_s32_u32(vandq_u32(and_r(v1172, splat(31u32 as u32)).0[r], vdupq_n_u32(31))))); r += 1; } R(_o) }), splat(1u32 as u32)), splat(0u32 as u32))), v1163);
																		v1189 = v1186;
																		break 'b194;
																	} else {
																		v1189 = v1163;
																		break 'b194;
																	}
																}
																v1190 = v1189;
																v1191 = bic_r(v1124, v1190);
																v1192 = lo::<4, 8>(v1136);
																v1197 = bsl_r(v1124, bsl_r(v1191, (lo::<4, 8>(shr64(v1136, (32u64 as u32) % 64))), v1192), v1096);
																v1198 = bic_r(v1124, v111);
																v1199 = any(&v1198);
																if v1199 {
																	v1201 = add_r(v1095, splat(1u32 as u32));
																	(v1094, v1095, v1096, v1097) = (v1198, v1201, v1197, v1189);
																	continue 'l170;
																} else {
																	(v1100, v1101) = (v1197, v1189);
																	break 'b186;
																}
															} else {
																(v1100, v1101) = (v1096, v1097);
																break 'b186;
															}
														} else {
															(v1100, v1101) = (v1096, v1097);
															break 'b186;
														}
													}
													'b195: {
														v1102 = { let mut _o = [Z; 4]; let mut r = 0usize; while r < 4 { _o[r] = vcgeq_s32(vreinterpretq_s32_u32(v821.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r])); r += 1; } R(_o) };
														v1104 = orr_r(v1102, ({ let mut _o = [Z; 4]; let mut r = 0usize; while r < 4 { _o[r] = vcgeq_s32(vreinterpretq_s32_u32(v914.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r])); r += 1; } R(_o) }));
														v1106 = orr_r(v1104, ({ let mut _o = [Z; 4]; let mut r = 0usize; while r < 4 { _o[r] = vcgeq_s32(vreinterpretq_s32_u32(v1007.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r])); r += 1; } R(_o) }));
														v1109 = orr_r(v1106, ({ let mut _o = [Z; 4]; let mut r = 0usize; while r < 4 { _o[r] = vcgeq_s32(vreinterpretq_s32_u32(v1100.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r])); r += 1; } R(_o) }));
														v1110 = and_r(v513, v1109);
														v1111 = f32::from_bits(2143289344u32 as u32);
														v1112 = bsl_r(v1110, splat(v1111.to_bits()), v454);
														v1113 = bsl_r(v1110, splat(v1111.to_bits()), v455);
														v1114 = bsl_r(v1110, splat(if true { u32::MAX } else { 0 }), v456);
														v1115 = orr_r(v445, v1110);
														v1116 = bic_r(v513, v1115);
														v1117 = bic_r(v1116, v111);
														v1118 = any(&v1117);
														if v1118 {
															v1205 = ld_u32((0u64.wrapping_add((v25 as u64))) as *const u8, ix_on(v1117, v444), 4);
															v1207 = ld_u32((0u64.wrapping_add((v25 as u64))) as *const u8, ix_on(v1117, v476), 4);
															v1209 = ld_u32((0u64.wrapping_add((v25 as u64))) as *const u8, ix_on(v1117, v481), 4);
															v1211 = ld_u32((0u64.wrapping_add((v25 as u64))) as *const u8, ix_on(v1117, v486), 4);
															v1214 = sub_r(R([vdupq_n_u32(0); 4]), add_r(v821, splat((1i64 as i32) as u32)));
															v1218 = ld_u64((0u64.wrapping_add((v26 as u64))) as *const u8, ix_on(v1117, v1214), 8);
															v1221 = sub_r(R([vdupq_n_u32(0); 4]), add_r(v914, splat((1i64 as i32) as u32)));
															v1225 = ld_u64((0u64.wrapping_add((v26 as u64))) as *const u8, ix_on(v1117, v1221), 8);
															v1228 = sub_r(R([vdupq_n_u32(0); 4]), add_r(v1007, splat((1i64 as i32) as u32)));
															v1232 = ld_u64((0u64.wrapping_add((v26 as u64))) as *const u8, ix_on(v1117, v1228), 8);
															v1235 = sub_r(R([vdupq_n_u32(0); 4]), add_r(v1100, splat((1i64 as i32) as u32)));
															v1239 = ld_u64((0u64.wrapping_add((v26 as u64))) as *const u8, ix_on(v1117, v1235), 8);
															v1242 = ((lo::<4, 8>(v1218)));
															v1243 = { let mut _o = [Z; 4]; let mut r = 0usize; while r < 4 { _o[r] = vfmaq_f32_bits(v1205.0[r], v1242.0[r], v1113.0[r]); r += 1; } R(_o) };
															v1244 = bsl_r(v1117, v1243, v1113);
															v1248 = ((lo::<4, 8>(shr64(v1218, (32u64 as u32) % 64))));
															v1249 = { let mut _o = [Z; 4]; let mut r = 0usize; while r < 4 { _o[r] = vfmaq_f32_bits(v1205.0[r], v1248.0[r], v1112.0[r]); r += 1; } R(_o) };
															v1250 = bsl_r(v1117, v1249, v1112);
															v1253 = ((lo::<4, 8>(v1225)));
															v1254 = { let mut _o = [Z; 4]; let mut r = 0usize; while r < 4 { _o[r] = vfmaq_f32_bits(v1207.0[r], v1253.0[r], v1244.0[r]); r += 1; } R(_o) };
															v1255 = bsl_r(v1117, v1254, v1113);
															v1259 = ((lo::<4, 8>(shr64(v1225, (32u64 as u32) % 64))));
															v1260 = { let mut _o = [Z; 4]; let mut r = 0usize; while r < 4 { _o[r] = vfmaq_f32_bits(v1207.0[r], v1259.0[r], v1250.0[r]); r += 1; } R(_o) };
															v1261 = bsl_r(v1117, v1260, v1112);
															v1264 = ((lo::<4, 8>(v1232)));
															v1265 = { let mut _o = [Z; 4]; let mut r = 0usize; while r < 4 { _o[r] = vfmaq_f32_bits(v1209.0[r], v1264.0[r], v1255.0[r]); r += 1; } R(_o) };
															v1266 = bsl_r(v1117, v1265, v1113);
															v1270 = ((lo::<4, 8>(shr64(v1232, (32u64 as u32) % 64))));
															v1271 = { let mut _o = [Z; 4]; let mut r = 0usize; while r < 4 { _o[r] = vfmaq_f32_bits(v1209.0[r], v1270.0[r], v1261.0[r]); r += 1; } R(_o) };
															v1272 = bsl_r(v1117, v1271, v1112);
															v1275 = ((lo::<4, 8>(v1239)));
															v1276 = { let mut _o = [Z; 4]; let mut r = 0usize; while r < 4 { _o[r] = vfmaq_f32_bits(v1211.0[r], v1275.0[r], v1266.0[r]); r += 1; } R(_o) };
															v1277 = bsl_r(v1117, v1276, v1113);
															v1281 = ((lo::<4, 8>(shr64(v1239, (32u64 as u32) % 64))));
															v1282 = { let mut _o = [Z; 4]; let mut r = 0usize; while r < 4 { _o[r] = vfmaq_f32_bits(v1211.0[r], v1281.0[r], v1272.0[r]); r += 1; } R(_o) };
															v1283 = bsl_r(v1117, v1282, v1112);
															(v1286, v1287) = (v1283, v1277);
															break 'b195;
														} else {
															(v1286, v1287) = (v1112, v1113);
															break 'b195;
														}
													}
													v1288 = bic_r(v468, v1115);
													v1289 = bic_r(v1288, v111);
													v1290 = any(&v1289);
													if v1290 {
														v1292 = bsl_r(v1289, v465, v444);
														(v443, v444, v445, v446, v447, v448, v449, v450, v451, v452, v453, v454, v455, v456) = (v1289, v1292, v1115, v509, v510, v511, v512, v822, v915, v1008, v1101, v1286, v1287, v1114);
														continue 'l22;
													} else {
														(v459, v460, v461) = (v1114, v1286, v1287);
														break 'b33;
													}
												}
											}
										}
									}
								}
							} else {
								(v459, v460, v461) = (v456, v454, v455);
								break 'b33;
							}
						} else {
							(v459, v460, v461) = (v456, v454, v455);
							break 'b33;
						}
					}
					v462 = bic_r(v149, v111);
					v463 = any(&v462);
					if v463 {
						v1296 = ceq_r(v459, R([vdupq_n_u32(0); 4]));
						v1297 = and_r(v462, v1296);
						v1298 = any(&v1297);
						if v1298 {
							(v1303, v1304, v1305, v1306, v1307, v1308) = (v1297, v444, v35, splat(if v59 { u32::MAX } else { 0 }), v460, v461);
							'l56: loop {
								v1309 = any(&v1303);
								if v1309 {
									v1312 = clt_r(v1304, v147);
									v1313 = and_r(v1303, v1312);
									v1314 = any(&v1313);
									if v1314 {
										v1318 = mul64(cat_w(v1304, R([vdupq_n_u32(0); 4])), splat64(4u64 as u64));
										v1320 = ld_u32((0u64.wrapping_add((v24 as u64))) as *const u8, ix_on(v1313, v1304), 4);
										(v1323, v1324, v1325, v1326) = (v1313, (0i64 as i32), v1320, v1306);
										'l85: loop {
											'b112: {
												v1327 = any(&v1323);
												if v1327 {
													'b125: {
														v1343 = (v1324 as u32);
														v1344 = (v1343 < v67);
														if v1344 {
															v1348 = bsl_r(v1323, ({ let mut _o = [Z; 4]; let mut r = 0usize; while r < 4 { _o[r] = vcgeq_s32(vreinterpretq_s32_u32(v1325.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r])); r += 1; } R(_o) }), splat(if v1344 { u32::MAX } else { 0 }));
															v1351 = v1348;
															break 'b125;
														} else {
															v1351 = splat(if v1344 { u32::MAX } else { 0 });
															break 'b125;
														}
													}
													v1352 = v1351;
													v1353 = and_r(v1323, v1352);
													v1354 = any(&v1353);
													if v1354 {
														'b165: {
															v1357 = mul_r(v1325, splat(2u32 as u32));
															v1359 = mul64(cat_w(v1357, R([vdupq_n_u32(0); 4])), splat64(8u64 as u64));
															v1361 = ld_u64((0u64.wrapping_add((v21 as u64))) as *const u8, ix_on(v1353, v1357), 8);
															v1362 = v21.wrapping_add(8u64);
															v1364 = ld_u64((0u64.wrapping_add((v1362 as u64))) as *const u8, ix_on(v1353, v1357), 8);
															v1365 = lo::<4, 8>(v1361);
															v1367 = lo::<4, 8>(shr64(v1361, (32u64 as u32) % 64));
															v1368 = and_r(v1365, splat(65535u32 as u32));
															v1369 = { let mut _o = [Z; 4]; let mut r = 0usize; while r < 4 { _o[r] = vshlq_u32(v1365.0[r], vdupq_n_s32(-(((24u32 as u32) % 32) as i32))); r += 1; } R(_o) };
															v1371 = clt_r(v1368, splat(4u32 as u32));
															v1372 = bic_r(v1353, v1371);
															v1373 = bsl_r(v1372, v130, v129);
															v1377 = and_r(({ let mut _o = [Z; 4]; let mut r = 0usize; while r < 4 { _o[r] = vshlq_u32(v1373.0[r], vnegq_s32(vreinterpretq_s32_u32(vandq_u32(({ let mut _o = [Z; 4]; let mut r = 0usize; while r < 4 { _o[r] = vshlq_u32(and_r(v1368, splat(3u32 as u32)).0[r], vdupq_n_s32((((3u32 as u32) % 32) as i32))); r += 1; } R(_o) }).0[r], vdupq_n_u32(31))))); r += 1; } R(_o) }), splat(255u32 as u32));
															v1379 = clt_r(v1369, splat(2u32 as u32));
															v1380 = and_r(v1353, v1379);
															v1381 = bic_r(v1353, v1379);
															v1383 = ceq_r(v1369, splat(1u32 as u32));
															v1384 = bic_r(v1380, v1383);
															v1386 = and_r(clt_r(v1377, v1367), splat(1));
															v1391 = bsl_r(v1380, cne_r(bsl_r(v1384, and_r(ceq_r(v1377, v1367), splat(1)), v1386), R([vdupq_n_u32(0); 4])), v1326);
															v1392 = any(&v1381);
															if v1392 {
																v1398 = add64(splat64(v22 as u64), mul64(cat_w(mul_r(v1367, splat(16u32 as u32)), R([vdupq_n_u32(0); 4])), splat64(4u64 as u64)));
																v1400 = and_r(v1377, splat(0xffff));
																v1401 = clt_r(v1400, splat(512u32 as u32));
																v1402 = v1401;
																v1403 = and_r(v1381, v1402);
																v1408 = lda_u32(add64(v1398, mul64(cat_w(({ let mut _o = [Z; 4]; let mut r = 0usize; while r < 4 { _o[r] = vshlq_u32(v1400.0[r], vdupq_n_s32(-(((5u32 as u32) % 32) as i32))); r += 1; } R(_o) }), R([vdupq_n_u32(0); 4])), splat64(4u64 as u64))), v1403);
																v1414 = bsl_r(v1381, and_r(v1401, cne_r(and_r(({ let mut _o = [Z; 4]; let mut r = 0usize; while r < 4 { _o[r] = vshlq_u32(v1408.0[r], vnegq_s32(vreinterpretq_s32_u32(vandq_u32(and_r(v1400, splat(31u32 as u32)).0[r], vdupq_n_u32(31))))); r += 1; } R(_o) }), splat(1u32 as u32)), splat(0u32 as u32))), v1391);
																v1417 = v1414;
																break 'b165;
															} else {
																v1417 = v1391;
																break 'b165;
															}
														}
														v1418 = v1417;
														v1419 = bic_r(v1353, v1418);
														v1420 = lo::<4, 8>(v1364);
														v1425 = bsl_r(v1353, bsl_r(v1419, (lo::<4, 8>(shr64(v1364, (32u64 as u32) % 64))), v1420), v1325);
														v1426 = bic_r(v1353, v111);
														v1427 = any(&v1426);
														if v1427 {
															v1430 = (v1343.wrapping_add(1u32) as i32);
															(v1323, v1324, v1325, v1326) = (v1426, v1430, v1425, v1417);
															continue 'l85;
														} else {
															(v1329, v1330) = (v1425, v1417);
															break 'b112;
														}
													} else {
														(v1329, v1330) = (v1325, v1326);
														break 'b112;
													}
												} else {
													(v1329, v1330) = (v1325, v1326);
													break 'b112;
												}
											}
											'b141: {
												v1331 = bic_r(v1313, v111);
												v1333 = ({ let mut _o = [Z; 4]; let mut r = 0usize; while r < 4 { _o[r] = vcgeq_s32(vreinterpretq_s32_u32(v1329.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r])); r += 1; } R(_o) });
												v1334 = and_r(v1331, v1333);
												v1335 = f32::from_bits(2143289344u32 as u32);
												v1336 = bsl_r(v1334, splat(v1335.to_bits()), v1307);
												v1337 = bsl_r(v1334, splat(v1335.to_bits()), v1308);
												v1338 = orr_r(v1305, v1334);
												v1339 = bic_r(v1331, v1338);
												v1340 = bic_r(v1339, v111);
												v1341 = any(&v1340);
												if v1341 {
													v1436 = sub_r(R([vdupq_n_u32(0); 4]), add_r(v1329, splat((1i64 as i32) as u32)));
													v1438 = ld_u32((0u64.wrapping_add((v25 as u64))) as *const u8, ix_on(v1340, v1304), 4);
													v1439 = v1436;
													v1443 = ld_u64((0u64.wrapping_add((v26 as u64))) as *const u8, ix_on(v1340, v1439), 8);
													v1446 = ((lo::<4, 8>(v1443)));
													v1447 = { let mut _o = [Z; 4]; let mut r = 0usize; while r < 4 { _o[r] = vfmaq_f32_bits(v1438.0[r], v1446.0[r], v1337.0[r]); r += 1; } R(_o) };
													v1448 = bsl_r(v1340, v1447, v1337);
													v1452 = ((lo::<4, 8>(shr64(v1443, (32u64 as u32) % 64))));
													v1453 = { let mut _o = [Z; 4]; let mut r = 0usize; while r < 4 { _o[r] = vfmaq_f32_bits(v1438.0[r], v1452.0[r], v1336.0[r]); r += 1; } R(_o) };
													v1454 = bsl_r(v1340, v1453, v1336);
													(v1457, v1458) = (v1454, v1448);
													break 'b141;
												} else {
													(v1457, v1458) = (v1336, v1337);
													break 'b141;
												}
											}
											v1459 = bic_r(v1313, v1338);
											v1460 = bic_r(v1459, v111);
											v1461 = any(&v1460);
											if v1461 {
												v1464 = bsl_r(v1460, add_r(v1304, splat(1u32 as u32)), v1304);
												(v1303, v1304, v1305, v1306, v1307, v1308) = (v1460, v1464, v1338, v1330, v1457, v1458);
												continue 'l56;
											} else {
												(v439, v440) = (v1457, v1458);
												break 'b23;
											}
										}
									} else {
										(v439, v440) = (v1307, v1308);
										break 'b23;
									}
								} else {
									(v439, v440) = (v1307, v1308);
									break 'b23;
								}
							}
						} else {
							(v439, v440) = (v460, v461);
							break 'b23;
						}
					} else {
						(v439, v440) = (v460, v461);
						break 'b23;
					}
				}
			} else {
				(v439, v440) = (splat(f32::from_bits(0u32).to_bits()), splat(f32::from_bits(0u32).to_bits()));
				break 'b23;
			}
		}
		'b35: {
			v441 = any(&v150);
			if v441 {
				(v1472, v1473, v1474, v1475, v1476, v1477) = (v150, v142, v35, splat(if v59 { u32::MAX } else { 0 }), v439, v440);
				'l34: loop {
					v1478 = any(&v1472);
					if v1478 {
						v1481 = clt_r(v1473, v147);
						v1482 = and_r(v1472, v1481);
						v1483 = any(&v1482);
						if v1483 {
							'b67: {
								v1487 = mul64(cat_w(v1473, R([vdupq_n_u32(0); 4])), splat64(4u64 as u64));
								v1489 = ld_u32((0u64.wrapping_add((v24 as u64))) as *const u8, ix_on(v1482, v1473), 4);
								if v1483 {
									if ((0u32 < v67)) {
										(v1492, v1493, v1494, v1495, v1496) = (v1482, v1489, v35, v1475, (0i64 as i32));
										'l75: loop {
											'b100: {
												v1498 = ({ let mut _o = [Z; 4]; let mut r = 0usize; while r < 4 { _o[r] = vcltq_s32(vreinterpretq_s32_u32(v1493.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r])); r += 1; } R(_o) });
												v1499 = and_r(v1492, v1498);
												v1500 = orr_r(v1494, v1499);
												v1501 = bic_r(v1492, v1500);
												v1502 = bic_r(v1501, v111);
												v1503 = any(&v1502);
												if v1503 {
													'b113: {
														v1518 = mul_r(v1493, splat(2u32 as u32));
														v1520 = mul64(cat_w(v1518, R([vdupq_n_u32(0); 4])), splat64(8u64 as u64));
														v1522 = ld_u64((0u64.wrapping_add((v21 as u64))) as *const u8, ix_on(v1502, v1518), 8);
														v1523 = v21.wrapping_add(8u64);
														v1525 = ld_u64((0u64.wrapping_add((v1523 as u64))) as *const u8, ix_on(v1502, v1518), 8);
														v1526 = lo::<4, 8>(v1522);
														v1528 = lo::<4, 8>(shr64(v1522, (32u64 as u32) % 64));
														v1529 = and_r(v1526, splat(65535u32 as u32));
														v1530 = { let mut _o = [Z; 4]; let mut r = 0usize; while r < 4 { _o[r] = vshlq_u32(v1526.0[r], vdupq_n_s32(-(((24u32 as u32) % 32) as i32))); r += 1; } R(_o) };
														if v121 {
															v1536 = { let mut _o = [Z; 4]; let mut r = 0usize; while r < 4 { _o[r] = vshlq_u32(v1529.0[r], vdupq_n_s32(-(((1u32 as u32) % 32) as i32))); r += 1; } R(_o) };
															v1540 = and_r(sub_r(R([vdupq_n_u32(0); 4]), and_r(ceq_r(v1536, splat(0u32 as u32)), splat(1))), v131);
															v1545 = orr_r(v1540, and_r(sub_r(R([vdupq_n_u32(0); 4]), and_r(ceq_r(v1536, splat(1u32 as u32)), splat(1))), v132));
															v1550 = orr_r(v1545, and_r(sub_r(R([vdupq_n_u32(0); 4]), and_r(ceq_r(v1536, splat(2u32 as u32)), splat(1))), v133));
															v1555 = orr_r(v1550, and_r(sub_r(R([vdupq_n_u32(0); 4]), and_r(ceq_r(v1536, splat(3u32 as u32)), splat(1))), v134));
															v1559 = and_r(({ let mut _o = [Z; 4]; let mut r = 0usize; while r < 4 { _o[r] = vshlq_u32(v1555.0[r], vnegq_s32(vreinterpretq_s32_u32(vandq_u32(({ let mut _o = [Z; 4]; let mut r = 0usize; while r < 4 { _o[r] = vshlq_u32(and_r(v1529, splat(1u32 as u32)).0[r], vdupq_n_s32((((4u32 as u32) % 32) as i32))); r += 1; } R(_o) }).0[r], vdupq_n_u32(31))))); r += 1; } R(_o) }), splat(65535u32 as u32));
															v1562 = v1559;
															break 'b113;
														} else {
															if v122 {
																v1571 = { let mut _o = [Z; 4]; let mut r = 0usize; while r < 4 { _o[r] = vshlq_u32(v1529.0[r], vdupq_n_s32(-(((1u32 as u32) % 32) as i32))); r += 1; } R(_o) };
																v1575 = and_r(sub_r(R([vdupq_n_u32(0); 4]), and_r(ceq_r(v1571, splat(0u32 as u32)), splat(1))), v131);
																v1580 = orr_r(v1575, and_r(sub_r(R([vdupq_n_u32(0); 4]), and_r(ceq_r(v1571, splat(1u32 as u32)), splat(1))), v132));
																v1585 = orr_r(v1580, and_r(sub_r(R([vdupq_n_u32(0); 4]), and_r(ceq_r(v1571, splat(2u32 as u32)), splat(1))), v133));
																v1590 = orr_r(v1585, and_r(sub_r(R([vdupq_n_u32(0); 4]), and_r(ceq_r(v1571, splat(3u32 as u32)), splat(1))), v134));
																v1595 = orr_r(v1590, and_r(sub_r(R([vdupq_n_u32(0); 4]), and_r(ceq_r(v1571, splat(4u32 as u32)), splat(1))), v135));
																v1600 = orr_r(v1595, and_r(sub_r(R([vdupq_n_u32(0); 4]), and_r(ceq_r(v1571, splat(5u32 as u32)), splat(1))), v136));
																v1605 = orr_r(v1600, and_r(sub_r(R([vdupq_n_u32(0); 4]), and_r(ceq_r(v1571, splat(6u32 as u32)), splat(1))), v137));
																v1610 = orr_r(v1605, and_r(sub_r(R([vdupq_n_u32(0); 4]), and_r(ceq_r(v1571, splat(7u32 as u32)), splat(1))), v138));
																v1614 = and_r(({ let mut _o = [Z; 4]; let mut r = 0usize; while r < 4 { _o[r] = vshlq_u32(v1610.0[r], vnegq_s32(vreinterpretq_s32_u32(vandq_u32(({ let mut _o = [Z; 4]; let mut r = 0usize; while r < 4 { _o[r] = vshlq_u32(and_r(v1529, splat(1u32 as u32)).0[r], vdupq_n_s32((((4u32 as u32) % 32) as i32))); r += 1; } R(_o) }).0[r], vdupq_n_u32(31))))); r += 1; } R(_o) }), splat(65535u32 as u32));
																v1562 = v1614;
																break 'b113;
															} else {
																v1619 = add64(splat64(v19 as u64), mul64(cat_w(mul_r(v1529, splat(v69 as u32)), R([vdupq_n_u32(0); 4])), splat64(4u64 as u64)));
																v1623 = { let c0: R<4> = and_r(and_r(({ let mut _o = [Z; 4]; let mut r = 0usize; while r < 4 { _o[r] = vshlq_u32(v1526.0[r], vdupq_n_s32(-(((16u32 as u32) % 32) as i32))); r += 1; } R(_o) }), splat(255u32 as u32)), splat(0xffff)); i9a8a323ceb6ce8f7(cx, fp.wrapping_add(27136), v1502[0], v1502[1], v1502[2], v1502[3], v1619[0], v1619[1], v1619[2], v1619[3], v1619[4], v1619[5], v1619[6], v1619[7], c0[0], c0[1], c0[2], c0[3], v118[0], v118[1], v118[2], v118[3]) };
																v1624 = v1623;
																v1562 = v1624;
																break 'b113;
															}
														}
													}
													'b144: {
														v1564 = ceq_r(v1530, splat(1u32 as u32));
														v1565 = and_r(v1502, v1564);
														v1566 = bic_r(v1502, v1564);
														v1568 = bsl_r(v1565, clt_r(v1562, v1528), v1495);
														v1569 = any(&v1566);
														if v1569 {
															v1627 = ceq_r(v1530, splat(0u32 as u32));
															v1628 = and_r(v1566, v1627);
															v1629 = bic_r(v1566, v1627);
															v1631 = bsl_r(v1628, ceq_r(v1562, v1528), v1568);
															v1632 = any(&v1629);
															if v1632 {
																v1648 = add64(splat64(v22 as u64), mul64(cat_w(mul_r(v1528, splat(16u32 as u32)), R([vdupq_n_u32(0); 4])), splat64(4u64 as u64)));
																v1650 = and_r(v1562, splat(0xffff));
																v1651 = clt_r(v1650, splat(512u32 as u32));
																v1652 = v1651;
																v1653 = and_r(v1629, v1652);
																v1658 = lda_u32(add64(v1648, mul64(cat_w(({ let mut _o = [Z; 4]; let mut r = 0usize; while r < 4 { _o[r] = vshlq_u32(v1650.0[r], vdupq_n_s32(-(((5u32 as u32) % 32) as i32))); r += 1; } R(_o) }), R([vdupq_n_u32(0); 4])), splat64(4u64 as u64))), v1653);
																v1664 = bsl_r(v1629, and_r(v1651, cne_r(and_r(({ let mut _o = [Z; 4]; let mut r = 0usize; while r < 4 { _o[r] = vshlq_u32(v1658.0[r], vnegq_s32(vreinterpretq_s32_u32(vandq_u32(and_r(v1650, splat(31u32 as u32)).0[r], vdupq_n_u32(31))))); r += 1; } R(_o) }), splat(1u32 as u32)), splat(0u32 as u32))), v1631);
																v1635 = v1664;
																break 'b144;
															} else {
																v1635 = v1631;
																break 'b144;
															}
														} else {
															v1635 = v1568;
															break 'b144;
														}
													}
													v1636 = v1635;
													v1637 = bic_r(v1502, v1636);
													v1638 = lo::<4, 8>(v1525);
													v1643 = bsl_r(v1502, bsl_r(v1637, (lo::<4, 8>(shr64(v1525, (32u64 as u32) % 64))), v1638), v1493);
													(v1533, v1534) = (v1643, v1635);
													break 'b100;
												} else {
													(v1533, v1534) = (v1493, v1495);
													break 'b100;
												}
											}
											if v1503 {
												v1669 = ((((v1496 as u32)).wrapping_add(1u32)) as i32);
												if v1503 {
													if ((((v1669 as u32)) < v67)) {
														(v1492, v1493, v1494, v1495, v1496) = (v1502, v1533, v1500, v1534, v1669);
														continue 'l75;
													} else {
														(v1505, v1506) = (v1533, v1534);
														break 'b67;
													}
												} else {
													(v1505, v1506) = (v1533, v1534);
													break 'b67;
												}
											} else {
												(v1505, v1506) = (v1533, v1534);
												break 'b67;
											}
										}
									} else {
										(v1505, v1506) = (v1489, v1475);
										break 'b67;
									}
								} else {
									(v1505, v1506) = (v1489, v1475);
									break 'b67;
								}
							}
							'b90: {
								v1507 = bic_r(v1482, v111);
								v1508 = any(&v1507);
								if v1508 {
									v1679 = ({ let mut _o = [Z; 4]; let mut r = 0usize; while r < 4 { _o[r] = vcgeq_s32(vreinterpretq_s32_u32(v1505.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r])); r += 1; } R(_o) });
									v1680 = and_r(v1507, v1679);
									v1681 = f32::from_bits(2143289344u32 as u32);
									v1682 = bsl_r(v1680, splat(v1681.to_bits()), v1476);
									v1683 = bsl_r(v1680, splat(v1681.to_bits()), v1477);
									v1684 = orr_r(v1474, v1680);
									v1685 = bic_r(v1507, v1684);
									v1686 = bic_r(v1685, v111);
									v1687 = any(&v1686);
									if v1687 {
										v1700 = sub_r(R([vdupq_n_u32(0); 4]), add_r(v1505, splat((1i64 as i32) as u32)));
										v1702 = ld_u32((0u64.wrapping_add((v25 as u64))) as *const u8, ix_on(v1686, v1473), 4);
										v1703 = v1700;
										v1707 = ld_u64((0u64.wrapping_add((v26 as u64))) as *const u8, ix_on(v1686, v1703), 8);
										v1710 = ((lo::<4, 8>(v1707)));
										v1711 = { let mut _o = [Z; 4]; let mut r = 0usize; while r < 4 { _o[r] = vfmaq_f32_bits(v1702.0[r], v1710.0[r], v1683.0[r]); r += 1; } R(_o) };
										v1712 = bsl_r(v1686, v1711, v1683);
										v1716 = ((lo::<4, 8>(shr64(v1707, (32u64 as u32) % 64))));
										v1717 = { let mut _o = [Z; 4]; let mut r = 0usize; while r < 4 { _o[r] = vfmaq_f32_bits(v1702.0[r], v1716.0[r], v1682.0[r]); r += 1; } R(_o) };
										v1718 = bsl_r(v1686, v1717, v1682);
										(v1690, v1691, v1692) = (v1684, v1718, v1712);
										break 'b90;
									} else {
										(v1690, v1691, v1692) = (v1684, v1682, v1683);
										break 'b90;
									}
								} else {
									(v1690, v1691, v1692) = (v1474, v1476, v1477);
									break 'b90;
								}
							}
							v1693 = bic_r(v1482, v1690);
							v1694 = bic_r(v1693, v111);
							v1695 = any(&v1694);
							if v1695 {
								v1721 = add_r(v1473, splat(1u32 as u32));
								(v1472, v1473, v1474, v1475, v1476, v1477) = (v1694, v1721, v1690, v1506, v1691, v1692);
								continue 'l34;
							} else {
								(v1469, v1470) = (v1692, v1691);
								break 'b35;
							}
						} else {
							(v1469, v1470) = (v1477, v1476);
							break 'b35;
						}
					} else {
						(v1469, v1470) = (v1477, v1476);
						break 'b35;
					}
				}
			} else {
				(v1469, v1470) = (v440, v439);
				break 'b35;
			}
		}
		if v113 {
			v1724 = mul_r(splat(2u32 as u32), v120);
			{ let i = words4(v1724); stj_u32(v112, v1469, |j| ((0u64.wrapping_add((v27 as u64))).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
			v1729 = add_r(v1724, splat(1u32 as u32));
			{ let i = words4(v1729); stj_u32(v112, v1470, |j| ((0u64.wrapping_add((v27 as u64))).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
			return;
		} else {
			return;
		}
	} else {
		return;
	}
}

/// `rowBucketsKernel`'s chunk of some lanes.
pub(super) unsafe fn icb921e76ce26ff1d(cx: Cx, k: R<4>) {
	let (fp, cx) = (cx.fp, &cx);
	let mut v5: R<4>;
	let mut v6: u64;
	let mut v7: u64;
	let mut v8: u64;
	let mut v9: u64;
	let mut v10: u64;
	let mut v11: u64;
	let mut v12: u64;
	let mut v13: u64;
	let mut v14: u32;
	let mut v19: R<4>;
	let mut v21: u32;
	let mut v23: u32;
	let mut v25: u32;
	let mut v28: u32;
	let mut v32: u32;
	let mut v37: u32;
	let mut v42: u32;
	let mut v56: R<4>;
	let mut v59: R<4>;
	let mut v60: R<4>;
	let mut v61: R<4>;
	let mut v62: bool;
	let mut v46: u32;
	let mut v51: u32;
	let mut v64: R<4>;
	let mut v66: R<4>;
	let mut v69: R<8>;
	let mut v71: R<4>;
	let mut v73: R<4>;
	let mut v75: R<4>;
	let mut v76: R<4>;
	let mut v77: bool;
	let mut v80: R<4>;
	let mut v81: R<4>;
	let mut v84: R<4>;
	let mut v86: R<4>;
	let mut v87: u32;
	let mut v88: R<4>;
	let mut v89: R<4>;
	let mut v90: R<4>;
	let mut v91: R<4>;
	let mut v92: R<4>;
	let mut v96: R<4>;
	let mut v97: R<4>;
	let mut v98: R<4>;
	let mut v99: R<4>;
	let mut v100: R<4>;
	let mut v101: bool;
	let mut v105: R<4>;
	let mut v107: R<4>;
	let mut v108: R<4>;
	let mut v110: R<4>;
	let mut v111: R<4>;
	let mut v113: R<4>;
	let mut v119: R<4>;
	let mut v122: R<4>;
	let mut v124: u32;
	'b5: {
		v5 = k;
		v6 = (*cx.argv.add(0) as u64);
		v7 = (*cx.argv.add(1) as *const u64).read_unaligned();
		v8 = (*cx.argv.add(2) as *const u64).read_unaligned();
		v9 = (*cx.argv.add(3) as *const u64).read_unaligned();
		v10 = (*cx.argv.add(4) as *const u64).read_unaligned();
		v11 = (*cx.argv.add(5) as *const u64).read_unaligned();
		v12 = (*cx.argv.add(6) as *const u64).read_unaligned();
		v13 = (*cx.argv.add(7) as *const u64).read_unaligned();
		v14 = (*cx.argv.add(8) as *const u32).read_unaligned();
		v19 = R([vdupq_n_u32(0); 4]);
		v21 = (((v6 as u64)) as *const u32).read_unaligned();
		v23 = (((v6.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
		v25 = (((v6.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
		if ((v13 != 0)) {
			v28 = (if (0u32 as usize) < 3 { cx.l.group[(0u32 as usize)] } else { 0 }) as u32;
			v32 = (((v13.wrapping_add((((v14 as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			if ((v28 >= v32)) {
				return;
			} else {
				v37 = (if (1u32 as usize) < 3 { cx.l.group[(1u32 as usize)] } else { 0 }) as u32;
				v42 = (((v13.wrapping_add((((v14.wrapping_add(1u32) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
				if ((v37 >= v42)) {
					return;
				} else {
					v46 = (if (2u32 as usize) < 3 { cx.l.group[(2u32 as usize)] } else { 0 }) as u32;
					v51 = (((v13.wrapping_add((((v14.wrapping_add(2u32) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
					if ((v46 >= v51)) {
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
	v56 = iota(cx.lid0.wrapping_add(cx.l.group[0].wrapping_mul(cx.l.block[0])));
	v59 = cge_r(v56, splat(v23.wrapping_mul(v25) as u32));
	v60 = and_r(v5, v59);
	v61 = bic_r(v5, v60);
	v62 = any(&v61);
	if v62 {
		'b16: {
			v64 = bsl_r(v61, { let w0 = words4(v56); let w1 = words4(splat(v25 as u32)); regs4({ let mut _o = [0u32; 16]; let mut j = 0usize; while j < 16 { _o[j] = ((((w0[j] as u32)).checked_rem(((w1[j] as u32))).unwrap_or(0)) as u32); j += 1; } _o }) }, R([vdupq_n_u32(0); 4]));
			v66 = mul_r(bsl_r(v61, { let w0 = words4(v56); let w1 = words4(splat(v25 as u32)); regs4({ let mut _o = [0u32; 16]; let mut j = 0usize; while j < 16 { _o[j] = ((((w0[j] as u32)).checked_div(((w1[j] as u32))).unwrap_or(0)) as u32); j += 1; } _o }) }, R([vdupq_n_u32(0); 4])), splat(8u32 as u32));
			v69 = add64(splat64(v7 as u64), mul64(cat_w(v66, R([vdupq_n_u32(0); 4])), splat64(4u64 as u64)));
			v71 = ld_u32((0u64.wrapping_add((v7 as u64)).wrapping_add(4u64)) as *const u8, ix_on(v61, v66), 4);
			v73 = ld_u32((0u64.wrapping_add((v7 as u64)).wrapping_add(28u64)) as *const u8, ix_on(v61, v66), 4);
			v75 = clt_r(v64, v73);
			v76 = and_r(v61, v75);
			v77 = any(&v76);
			if v77 {
				v80 = mul_r(splat(32u32 as u32), v64);
				v81 = bsl_r(v76, { let w0 = words4(v80); let w1 = words4(v71); regs4({ let mut _o = [0u32; 16]; let mut j = 0usize; while j < 16 { _o[j] = ((((w0[j] as u32)).checked_div(((w1[j] as u32))).unwrap_or(0)) as u32); j += 1; } _o }) }, R([vdupq_n_u32(0); 4]));
				if v77 {
					(v86, v87, v88, v89) = (v76, 0u32, v19, splat(0u32 as u32));
					'l17: loop {
						'b22: {
							v90 = add_r(v81, splat(v87 as u32));
							v91 = cge_r(v90, splat(v21 as u32));
							v92 = mul_r(v90, v71);
							v96 = orr_r(v91, cge_r(v92, add_r(v80, splat(32u32 as u32))));
							v97 = and_r(v86, v96);
							v98 = orr_r(v88, v97);
							v99 = bic_r(v86, v98);
							v100 = bic_r(v99, v60);
							v101 = any(&v100);
							if v101 {
								v105 = v92;
								v107 = sub_r(v105, v80);
								v108 = i5d7bbc7b9872cbd1(cx, fp.wrapping_add(11264), v100[0], v100[1], v100[2], v100[3], v69[0], v69[1], v69[2], v69[3], v69[4], v69[5], v69[6], v69[7], v90[0], v90[1], v90[2], v90[3]);
								v110 = ({ let mut _o = [Z; 4]; let mut r = 0usize; while r < 4 { _o[r] = vcgeq_s32(vreinterpretq_s32_u32(v107.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r])); r += 1; } R(_o) });
								v111 = bic_r(v100, v110);
								v113 = { let mut _o = [Z; 4]; let mut r = 0usize; while r < 4 { _o[r] = vshlq_u32(v108.0[r], vreinterpretq_s32_u32(vandq_u32(v107.0[r], vdupq_n_u32(31)))); r += 1; } R(_o) };
								v119 = bsl_r(v100, orr_r(v89, bsl_r(v111, ({ let mut _o = [Z; 4]; let mut r = 0usize; while r < 4 { _o[r] = vshlq_u32(v108.0[r], vnegq_s32(vreinterpretq_s32_u32(vandq_u32(sub_r(R([vdupq_n_u32(0); 4]), v107).0[r], vdupq_n_u32(31))))); r += 1; } R(_o) }), v113)), v89);
								v122 = v119;
								break 'b22;
							} else {
								v122 = v89;
								break 'b22;
							}
						}
						if v101 {
							v124 = v87.wrapping_add(1u32);
							if v101 {
								if ((v124 < 34u32)) {
									(v86, v87, v88, v89) = (v100, v124, v98, v122);
									continue 'l17;
								} else {
									v84 = v122;
									break 'b16;
								}
							} else {
								v84 = v122;
								break 'b16;
							}
						} else {
							v84 = v122;
							break 'b16;
						}
					}
				} else {
					v84 = splat(0u32 as u32);
					break 'b16;
				}
			} else {
				v84 = splat(0u32 as u32);
				break 'b16;
			}
		}
		if v62 {
			stj_u32(v61, v84, |j| ((0u64.wrapping_add((v12 as u64))).wrapping_add(((((cx.lid0.wrapping_add(cx.l.group[0].wrapping_mul(cx.l.block[0])) as u64)) as u32).wrapping_add(j as u32 * 1) as u64) * 4)) as *mut u8);
			return;
		} else {
			return;
		}
	} else {
		return;
	}
}

/// `numericBucketsKernel`'s chunk of every lane.
pub(super) unsafe fn id364d44e0b2278d3(cx: Cx) {
	let (fp, cx) = (cx.fp, &cx);
	let mut v2: R<4>;
	let mut v3: u64;
	let mut v4: u64;
	let mut v5: u64;
	let mut v6: u64;
	let mut v7: u64;
	let mut v8: u32;
	let mut v14: u32;
	let mut v16: u32;
	let mut v18: u32;
	let mut v21: u32;
	let mut v25: u32;
	let mut v30: u32;
	let mut v35: u32;
	let mut v49: R<4>;
	let mut v51: R<4>;
	let mut v52: R<4>;
	let mut v53: bool;
	let mut v39: u32;
	let mut v44: u32;
	let mut v55: R<8>;
	let mut v58: R<8>;
	let mut v60: R<8>;
	let mut v63: R<4>;
	let mut v64: R<4>;
	let mut v65: bool;
	let mut v73: R<4>;
	let mut v74: u32;
	let mut v75: R<4>;
	let mut v76: R<4>;
	let mut v70: R<4>;
	let mut v77: bool;
	let mut v83: bool;
	let mut v79: R<4>;
	let mut v87: R<4>;
	let mut v90: R<4>;
	let mut v81: R<4>;
	let mut v91: R<4>;
	let mut v92: R<4>;
	let mut v93: bool;
	let mut v96: R<4>;
	let mut v100: R<8>;
	let mut v102: R<4>;
	let mut v103: R<4>;
	let mut v104: R<4>;
	let mut v106: R<4>;
	let mut v107: R<4>;
	let mut v110: u32;
	'b5: {
		v2 = R([vdupq_n_u32(u32::MAX); 4]);
		v3 = (*cx.argv.add(0) as u64);
		v4 = (*cx.argv.add(1) as *const u64).read_unaligned();
		v5 = (*cx.argv.add(2) as *const u64).read_unaligned();
		v6 = (*cx.argv.add(3) as *const u64).read_unaligned();
		v7 = (*cx.argv.add(4) as *const u64).read_unaligned();
		v8 = (*cx.argv.add(5) as *const u32).read_unaligned();
		v14 = (((v3 as u64)) as *const u32).read_unaligned();
		v16 = (((v3.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
		v18 = (((v3.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
		if ((v7 != 0)) {
			v21 = (if (0u32 as usize) < 3 { cx.l.group[(0u32 as usize)] } else { 0 }) as u32;
			v25 = (((v7.wrapping_add((((v8 as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			if ((v21 >= v25)) {
				return;
			} else {
				v30 = (if (1u32 as usize) < 3 { cx.l.group[(1u32 as usize)] } else { 0 }) as u32;
				v35 = (((v7.wrapping_add((((v8.wrapping_add(1u32) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
				if ((v30 >= v35)) {
					return;
				} else {
					v39 = (if (2u32 as usize) < 3 { cx.l.group[(2u32 as usize)] } else { 0 }) as u32;
					v44 = (((v7.wrapping_add((((v8.wrapping_add(2u32) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
					if ((v39 >= v44)) {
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
	v49 = iota(cx.lid0.wrapping_add(cx.l.group[0].wrapping_mul(cx.l.block[0])));
	v51 = cge_r(v49, splat(v14 as u32));
	v52 = bic_r(v2, v51);
	v53 = any(&v52);
	if v53 {
		'b15: {
			v55 = cat_w(v49, R([vdupq_n_u32(0); 4]));
			v58 = ld_u64((0u64.wrapping_add((v4 as u64))) as *const u8, ix_on(v52, v49), 8);
			v60 = add64(splat64(v6 as u64), mul64(v55, splat64(4u64 as u64)));
			v63 = eq64(v58, splat64(((9223372036854775808u64 as i64)) as u64));
			v64 = bic_r(v52, v63);
			v65 = any(&v64);
			if v65 {
				(v73, v74, v75, v76) = (v64, 0u32, splat(0u32 as u32), splat(v16 as u32));
				'l14: loop {
					'b20: {
						v77 = any(&v73);
						if v77 {
							'b21: {
								v83 = (v74 < 32u32);
								if v83 {
									v87 = bsl_r(v73, clt_r(v75, v76), splat(if v83 { u32::MAX } else { 0 }));
									v90 = v87;
									break 'b21;
								} else {
									v90 = splat(if v83 { u32::MAX } else { 0 });
									break 'b21;
								}
							}
							v91 = v90;
							v92 = and_r(v73, v91);
							v93 = any(&v92);
							if v93 {
								v96 = { let mut _o = [Z; 4]; let mut r = 0usize; while r < 4 { _o[r] = vshlq_u32(add_r(v75, v76).0[r], vdupq_n_s32(-1)); r += 1; } R(_o) };
								v100 = ld_u64((0u64.wrapping_add((v5 as u64))) as *const u8, ix_on(v92, v96), 8);
								v102 = lt64s(v100, v58);
								v103 = and_r(v92, v102);
								v104 = bic_r(v92, v102);
								v106 = bsl_r(v103, add_r(v96, splat(1u32 as u32)), v75);
								v107 = bsl_r(v104, v96, v76);
								if v93 {
									v110 = v74.wrapping_add(1u32);
									(v73, v74, v75, v76) = (v92, v110, v106, v107);
									continue 'l14;
								} else {
									v79 = v106;
									break 'b20;
								}
							} else {
								v79 = v75;
								break 'b20;
							}
						} else {
							v79 = v75;
							break 'b20;
						}
					}
					v81 = bsl_r(v64, add_r(splat(v18 as u32), v79), splat(0u32 as u32));
					v70 = v81;
					break 'b15;
				}
			} else {
				v70 = splat(0u32 as u32);
				break 'b15;
			}
		}
		stj_u32(v52, v70, |j| ((0u64.wrapping_add((v6 as u64))).wrapping_add(((((cx.lid0.wrapping_add(cx.l.group[0].wrapping_mul(cx.l.block[0])) as u64)) as u32).wrapping_add(j as u32 * 1) as u64) * 4)) as *mut u8);
		return;
	} else {
		return;
	}
}

/// `extract16BitRange32`, called.
#[inline]
pub(super) unsafe extern "C" fn idf4586624a147342(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, k_2: uint32x4_t, k_3: uint32x4_t, a0: u64, a1_0: uint32x4_t, a1_1: uint32x4_t, a1_2: uint32x4_t, a1_3: uint32x4_t, a2_0: uint32x4_t, a2_1: uint32x4_t, a2_2: uint32x4_t, a2_3: uint32x4_t) -> R<4> {
	let k = R([k_0, k_1, k_2, k_3]);
	let a1 = R([a1_0, a1_1, a1_2, a1_3]);
	let a2 = R([a2_0, a2_1, a2_2, a2_3]);
	let mut v1: R<4>;
	let mut v11: u16;
	let mut v13: R<4>;
	let mut v14: R<4>;
	let mut v16: R<4>;
	let mut v17: R<4>;
	let mut v22: R<4>;
	let mut v23: R<4>;
	let mut v26: R<4>;
	let mut v29: R<4>;
	let mut v30: R<4>;
	let mut v31: R<4>;
	let mut v32: bool;
	let mut v37: R<4>;
	let mut v38: R<4>;
	let mut v40: R<4>;
	let mut v42: R<4>;
	let mut v43: R<4>;
	let mut v48: R<4>;
	let mut v51: R<4>;
	let mut v52: bool;
	let mut v57: R<4>;
	let mut v58: R<4>;
	let mut v60: R<4>;
	let mut v62: R<4>;
	let mut v63: R<4>;
	let mut v69: R<4>;
	let mut v70: R<4>;
	let mut v74: R<4>;
	let mut v75: R<4>;
	let mut v76: R<4>;
	let mut v78: R<4>;
	let mut v79: R<4>;
	let mut v87: R<4>;
	let mut v90: R<4>;
	'b3: {
		v1 = k;
		v11 = 0u16;
		v13 = mul_r(a1, a2);
		v14 = { let mut _o = [Z; 4]; let mut r = 0usize; while r < 4 { _o[r] = vshlq_u32(v13.0[r], vdupq_n_s32(-5)); r += 1; } R(_o) };
		v16 = and_r(and_r(v13, splat(31)), splat(0xffff));
		v17 = a1;
		v22 = { let (_a, _b) = (v17, and_r(sub_r(splat((32i64 as i32) as u32), v16), splat(0xffff))); { let mut _o = [Z; 4]; let mut r = 0usize; while r < 4 { _o[r] = vbslq_u32(vcltq_s32(vreinterpretq_s32_u32(_a.0[r]), vreinterpretq_s32_u32(_b.0[r])), _a.0[r], _b.0[r]); r += 1; } R(_o) } };
		v23 = and_r(v22, splat(0xffff));
		v26 = and_r(sub_r(v17, v23), splat(0xffff));
		v29 = ceq_r(v26, splat((0i64 as i32) as u32));
		v30 = and_r(v1, v29);
		v31 = bic_r(v1, v29);
		v32 = any(&v30);
		if v32 {
			v37 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v30, v14), 4);
			v38 = v23;
			v40 = { let mut _o = [Z; 4]; let mut r = 0usize; while r < 4 { _o[r] = vshlq_u32(v37.0[r], vnegq_s32(vreinterpretq_s32_u32(vandq_u32(v16.0[r], vdupq_n_u32(31))))); r += 1; } R(_o) };
			v42 = cge_r(v38, splat(32u32 as u32));
			v43 = bic_r(v30, v42);
			v48 = and_r(and_r(v40, bsl_r(v43, sub_r(({ let mut _o = [Z; 4]; let mut r = 0usize; while r < 4 { _o[r] = vshlq_u32(splat(1u32 as u32).0[r], vreinterpretq_s32_u32(vandq_u32(v38.0[r], vdupq_n_u32(31)))); r += 1; } R(_o) }), splat(1u32 as u32)), splat(4294967295u32 as u32))), splat(0xffff));
			v51 = v48;
			break 'b3;
		} else {
			v51 = splat(v11 as u32);
			break 'b3;
		}
	}
	'b6: {
		v52 = any(&v31);
		if v52 {
			v57 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v31, v14), 4);
			v58 = v23;
			v60 = { let mut _o = [Z; 4]; let mut r = 0usize; while r < 4 { _o[r] = vshlq_u32(v57.0[r], vnegq_s32(vreinterpretq_s32_u32(vandq_u32(v16.0[r], vdupq_n_u32(31))))); r += 1; } R(_o) };
			v62 = cge_r(v58, splat(32u32 as u32));
			v63 = bic_r(v31, v62);
			v69 = and_r(and_r(v60, bsl_r(v63, sub_r(({ let mut _o = [Z; 4]; let mut r = 0usize; while r < 4 { _o[r] = vshlq_u32(splat(1u32 as u32).0[r], vreinterpretq_s32_u32(vandq_u32(v58.0[r], vdupq_n_u32(31)))); r += 1; } R(_o) }), splat(1u32 as u32)), splat(4294967295u32 as u32))), splat(0xffff));
			v70 = add_r(v14, splat(1u32 as u32));
			v74 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v31, v70), 4);
			v75 = v26;
			v76 = { let mut _o = [Z; 4]; let mut r = 0usize; while r < 4 { _o[r] = vshlq_u32(v74.0[r], vdupq_n_s32(-(((0u32 as u32) % 32) as i32))); r += 1; } R(_o) };
			v78 = cge_r(v75, splat(32u32 as u32));
			v79 = bic_r(v31, v78);
			v87 = bsl_r(v31, and_r(orr_r(v69, ({ let mut _o = [Z; 4]; let mut r = 0usize; while r < 4 { _o[r] = vshlq_u32(and_r(v76, bsl_r(v79, sub_r(({ let mut _o = [Z; 4]; let mut r = 0usize; while r < 4 { _o[r] = vshlq_u32(splat(1u32 as u32).0[r], vreinterpretq_s32_u32(vandq_u32(v75.0[r], vdupq_n_u32(31)))); r += 1; } R(_o) }), splat(1u32 as u32)), splat(4294967295u32 as u32))).0[r], vreinterpretq_s32_u32(vandq_u32(v58.0[r], vdupq_n_u32(31)))); r += 1; } R(_o) })), splat(0xffff)), v51);
			v90 = v87;
			break 'b6;
		} else {
			v90 = v51;
			break 'b6;
		}
	}
	return v90;
}

/// `rootWeightsBatchKernel`'s chunk of every lane: its next region.
pub(super) unsafe fn ie3617739173d8d8e(cx: Cx, st: *mut u8) -> u32 {
	match (st as *const u32).read() {
		0 => i2c6630d3846b2152(cx, st),
		1 => i30ac6ed0e39cc8cb(cx, st),
		_ => 4294967295,
	}
}

/// `rootWeightsBatchKernel`'s region 0 (Start) of a chunk of some lanes: the region it runs next.
#[inline(never)]
pub(super) unsafe fn ie67f5f71cb42a8cd(cx: Cx, k: R<4>, st: *mut u8) -> u32 {
	let (fp, cx) = (cx.fp, &cx);
	let mut v1: R<4>;
	let mut v2: u64;
	let mut v3: u64;
	let mut v4: u64;
	let mut v5: u64;
	let mut v6: u64;
	let mut v7: u64;
	let mut v8: u64;
	let mut v9: u32;
	let mut v18: u32;
	let mut v20: u32;
	let mut v22: u32;
	let mut v24: u32;
	let mut v26: u32;
	let mut v29: u32;
	let mut v33: u32;
	let mut v38: u32;
	let mut v43: u32;
	let mut v57: u32;
	let mut v58: R<4>;
	let mut v59: u32;
	let mut v47: u32;
	let mut v52: u32;
	let mut v67: u64;
	let mut v71: u64;
	let mut v72: u32;
	let mut v76: u64;
	let mut v79: u64;
	let mut v81: u32;
	let mut v85: u32;
	let mut v86: R<4>;
	let mut v88: R<4>;
	let mut v89: R<4>;
	let mut v90: R<4>;
	let mut v91: R<4>;
	let mut v92: R<4>;
	let mut v93: bool;
	let mut v107: u32;
	let mut v109: R<4>;
	let mut v110: R<4>;
	let mut v111: bool;
	let mut v95: R<4>;
	let mut v96: R<4>;
	let mut v97: R<4>;
	let mut v116: R<8>;
	let mut v118: R<4>;
	let mut v120: R<4>;
	let mut v122: R<4>;
	let mut v124: R<4>;
	let mut v126: R<4>;
	let mut v128: R<4>;
	let mut v99: R<4>;
	let mut v100: R<4>;
	let mut v101: bool;
	let mut v131: R<4>;
	let mut v135: R<4>;
	let mut v139: R<4>;
	let mut v140: R<4>;
	let mut v141: bool;
	let mut v144: R<4>;
	let mut v148: R<4>;
	let mut v149: R<4>;
	let mut v150: bool;
	let mut v153: R<4>;
	let mut v158: R<4>;
	let mut v159: R<4>;
	let mut v160: bool;
	'b5: {
		v1 = k;
		v2 = (*cx.argv.add(0) as u64);
		v3 = (*cx.argv.add(1) as *const u64).read_unaligned();
		v4 = (*cx.argv.add(2) as *const u64).read_unaligned();
		v5 = (*cx.argv.add(3) as *const u64).read_unaligned();
		v6 = (*cx.argv.add(4) as *const u64).read_unaligned();
		v7 = (*cx.argv.add(5) as *const u64).read_unaligned();
		v8 = (*cx.argv.add(6) as *const u64).read_unaligned();
		v9 = (*cx.argv.add(7) as *const u32).read_unaligned();
		v18 = (((v2 as u64)) as *const u32).read_unaligned();
		v20 = (((v2.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
		v22 = (((v2.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
		v24 = (((v2.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
		v26 = (((v2.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
		if ((v8 != 0)) {
			v29 = (if (0u32 as usize) < 3 { cx.l.group[(0u32 as usize)] } else { 0 }) as u32;
			v33 = (((v8.wrapping_add((((v9 as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			if ((v29 >= v33)) {
				return 4294967295;
			} else {
				v38 = (if (1u32 as usize) < 3 { cx.l.group[(1u32 as usize)] } else { 0 }) as u32;
				v43 = (((v8.wrapping_add((((v9.wrapping_add(1u32) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
				if ((v38 >= v43)) {
					return 4294967295;
				} else {
					v47 = (if (2u32 as usize) < 3 { cx.l.group[(2u32 as usize)] } else { 0 }) as u32;
					v52 = (((v8.wrapping_add((((v9.wrapping_add(2u32) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
					if ((v47 >= v52)) {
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
	v57 = (if (0u32 as usize) < 3 { cx.l.group[(0u32 as usize)] } else { 0 }) as u32;
	v58 = iota(cx.lid0);
	v59 = (if (0u32 as usize) < 3 { cx.l.block[(0u32 as usize)] } else { 1 }) as u32;
	if ((v57 >= v18)) {
		return 4294967295;
	} else {
		v67 = v3.wrapping_add((((v57.wrapping_mul(v20.wrapping_add(1u32)) as u64)).wrapping_mul(4u64)));
		v71 = v4.wrapping_add((((v57.wrapping_mul(v22) as u64)).wrapping_mul(4u64)));
		v72 = v57.wrapping_mul(v26);
		v76 = v5.wrapping_add((((v72.wrapping_mul(v24) as u64)).wrapping_mul(12u64)));
		v79 = v6.wrapping_add((((v72 as u64)).wrapping_mul(12u64)));
		v81 = (((v71.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
		v85 = (((v67.wrapping_add((((v81 as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
		v86 = add_r(splat(v85 as u32), v58);
		(v88, v89, v90, v91, v92) = (v1, v86, splat((0i64 as i32) as u32), splat((0i64 as i32) as u32), splat((0i64 as i32) as u32));
		'l12: loop {
			'b17: {
				v93 = any(&v88);
				if v93 {
					v107 = (((v67.wrapping_add((((v81.wrapping_add(1u32) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
					v109 = clt_r(v89, splat(v107 as u32));
					v110 = and_r(v88, v109);
					v111 = any(&v110);
					if v111 {
						v116 = add64(splat64(v76 as u64), mul64(cat_w(v89, R([vdupq_n_u32(0); 4])), splat64(12u64 as u64)));
						v118 = ld_u32((0u64.wrapping_add((v76 as u64)).wrapping_add(0u64)) as *const u8, ix_on(v110, v89), 12);
						v120 = bsl_r(v110, add_r(v90, v118), v90);
						v122 = ld_u32((0u64.wrapping_add((v76 as u64)).wrapping_add(4u64)) as *const u8, ix_on(v110, v89), 12);
						v124 = bsl_r(v110, add_r(v91, v122), v91);
						v126 = ld_u32((0u64.wrapping_add((v76 as u64)).wrapping_add(8u64)) as *const u8, ix_on(v110, v89), 12);
						v128 = bsl_r(v110, add_r(v92, v126), v92);
						if v111 {
							v131 = add_r(v89, splat(v59 as u32));
							(v88, v89, v90, v91, v92) = (v110, v131, v120, v124, v128);
							continue 'l12;
						} else {
							(v95, v96, v97) = (v120, v124, v128);
							break 'b17;
						}
					} else {
						(v95, v96, v97) = (v90, v91, v92);
						break 'b17;
					}
				} else {
					(v95, v96, v97) = (v90, v91, v92);
					break 'b17;
				}
			}
			'b22: {
				v99 = cne_r(v95, splat((0i64 as i32) as u32));
				v100 = and_r(v1, v99);
				v101 = any(&v100);
				if v101 {
					{ let mut b = bits(&v100); if b != 0 { let a = [(v79.wrapping_add(0u64) as u64); 16]; let xs = words4(v95);  while b != 0 { let j = b.trailing_zeros() as usize; b &= b - 1; let _ = AtomicU32::from_ptr(a[j] as *mut u32).fetch_add((xs[j] as u32), Relaxed); } } }
					break 'b22;
				} else {
					break 'b22;
				}
			}
			'b25: {
				v139 = cne_r(v96, splat((0i64 as i32) as u32));
				v140 = and_r(v1, v139);
				v141 = any(&v140);
				if v141 {
					{ let mut b = bits(&v140); if b != 0 { let a = [(v79.wrapping_add(4u64) as u64); 16]; let xs = words4(v96);  while b != 0 { let j = b.trailing_zeros() as usize; b &= b - 1; let _ = AtomicU32::from_ptr(a[j] as *mut u32).fetch_add((xs[j] as u32), Relaxed); } } }
					break 'b25;
				} else {
					break 'b25;
				}
			}
			'b28: {
				v148 = cne_r(v97, splat((0i64 as i32) as u32));
				v149 = and_r(v1, v148);
				v150 = any(&v149);
				if v150 {
					{ let mut b = bits(&v149); if b != 0 { let a = [(v79.wrapping_add(8u64) as u64); 16]; let xs = words4(v97);  while b != 0 { let j = b.trailing_zeros() as usize; b &= b - 1; let _ = AtomicU32::from_ptr(a[j] as *mut u32).fetch_add((xs[j] as u32), Relaxed); } } }
					break 'b28;
				} else {
					break 'b28;
				}
			}
			(st.add(16) as *mut R<4>).write_unaligned(v1);
			(st.add(80) as *mut u64).write_unaligned(v79);
			return 1;
		}
	}
}

/// `predictValuesForestKernel`'s chunk of some lanes: its next region.
pub(super) unsafe fn ie7c71f58fa89603e(cx: Cx, k: R<4>, st: *mut u8) -> u32 {
	match (st as *const u32).read() {
		0 => ie7d0ac231ce611ec(cx, k, st),
		1 => i481d328545c32647(cx, k, st),
		_ => 4294967295,
	}
}

