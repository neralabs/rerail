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
pub(super) unsafe fn if1a6891c7ff38422(cx: Cx, k: R<2>) {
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
	let mut v443: R<2>;
	let mut v444: R<2>;
	let mut v445: R<2>;
	let mut v446: R<2>;
	let mut v447: R<2>;
	let mut v448: R<2>;
	let mut v449: R<2>;
	let mut v450: R<2>;
	let mut v451: R<2>;
	let mut v452: R<2>;
	let mut v453: R<2>;
	let mut v454: R<2>;
	let mut v455: R<2>;
	let mut v456: R<2>;
	let mut v439: R<2>;
	let mut v440: R<2>;
	let mut v170: u64;
	let mut v172: u32;
	let mut v174: R<2>;
	let mut v175: R<2>;
	let mut v178: R<2>;
	let mut v457: bool;
	let mut v441: bool;
	let mut v465: R<2>;
	let mut v467: R<2>;
	let mut v468: R<2>;
	let mut v469: bool;
	let mut v459: R<2>;
	let mut v460: R<2>;
	let mut v461: R<2>;
	let mut v1472: R<2>;
	let mut v1473: R<2>;
	let mut v1474: R<2>;
	let mut v1475: R<2>;
	let mut v1476: R<2>;
	let mut v1477: R<2>;
	let mut v1469: R<2>;
	let mut v1470: R<2>;
	let mut v184: u64;
	let mut v186: u32;
	let mut v188: R<2>;
	let mut v189: R<2>;
	let mut v192: R<2>;
	let mut v473: R<4>;
	let mut v475: R<2>;
	let mut v476: R<2>;
	let mut v478: R<4>;
	let mut v480: R<2>;
	let mut v481: R<2>;
	let mut v483: R<4>;
	let mut v485: R<2>;
	let mut v486: R<2>;
	let mut v488: R<4>;
	let mut v490: R<2>;
	let mut v493: R<2>;
	let mut v494: R<2>;
	let mut v495: R<2>;
	let mut v496: R<2>;
	let mut v497: R<2>;
	let mut v498: R<2>;
	let mut v499: R<2>;
	let mut v500: R<2>;
	let mut v501: R<2>;
	let mut v502: R<2>;
	let mut v462: R<2>;
	let mut v463: bool;
	let mut v1478: bool;
	let mut v503: bool;
	let mut v1296: R<2>;
	let mut v1297: R<2>;
	let mut v1298: bool;
	let mut v1481: R<2>;
	let mut v1482: R<2>;
	let mut v1483: bool;
	let mut v1724: R<2>;
	let mut v1729: R<2>;
	let mut v198: u64;
	let mut v200: u32;
	let mut v202: R<2>;
	let mut v203: R<2>;
	let mut v206: R<2>;
	let mut v516: bool;
	let mut v505: R<2>;
	let mut v506: R<2>;
	let mut v507: R<2>;
	let mut v508: R<2>;
	let mut v509: R<2>;
	let mut v510: R<2>;
	let mut v511: R<2>;
	let mut v512: R<2>;
	let mut v1303: R<2>;
	let mut v1304: R<2>;
	let mut v1305: R<2>;
	let mut v1306: R<2>;
	let mut v1307: R<2>;
	let mut v1308: R<2>;
	let mut v1487: R<4>;
	let mut v1489: R<2>;
	let mut v520: R<2>;
	let mut v523: R<2>;
	let mut v513: R<2>;
	let mut v815: R<2>;
	let mut v816: R<2>;
	let mut v817: R<2>;
	let mut v818: R<2>;
	let mut v1309: bool;
	let mut v1505: R<2>;
	let mut v1506: R<2>;
	let mut v212: u64;
	let mut v214: u32;
	let mut v216: R<2>;
	let mut v217: R<2>;
	let mut v220: R<2>;
	let mut v525: R<2>;
	let mut v527: R<2>;
	let mut v530: R<2>;
	let mut v531: R<2>;
	let mut v532: bool;
	let mut v819: bool;
	let mut v1312: R<2>;
	let mut v1313: R<2>;
	let mut v1314: bool;
	let mut v1492: R<2>;
	let mut v1493: R<2>;
	let mut v1494: R<2>;
	let mut v1495: R<2>;
	let mut v1496: i32;
	let mut v1507: R<2>;
	let mut v1508: bool;
	let mut v535: R<2>;
	let mut v537: R<4>;
	let mut v539: R<4>;
	let mut v540: u64;
	let mut v542: R<4>;
	let mut v543: R<2>;
	let mut v545: R<2>;
	let mut v546: R<2>;
	let mut v547: R<2>;
	let mut v549: R<2>;
	let mut v550: R<2>;
	let mut v551: R<2>;
	let mut v555: R<2>;
	let mut v557: R<2>;
	let mut v558: R<2>;
	let mut v559: R<2>;
	let mut v561: R<2>;
	let mut v562: R<2>;
	let mut v564: R<2>;
	let mut v569: R<2>;
	let mut v570: bool;
	let mut v824: R<2>;
	let mut v827: R<2>;
	let mut v828: R<2>;
	let mut v829: bool;
	let mut v821: R<2>;
	let mut v822: R<2>;
	let mut v1318: R<4>;
	let mut v1320: R<2>;
	let mut v1323: R<2>;
	let mut v1324: i32;
	let mut v1325: R<2>;
	let mut v1326: R<2>;
	let mut v1498: R<2>;
	let mut v1499: R<2>;
	let mut v1500: R<2>;
	let mut v1501: R<2>;
	let mut v1502: R<2>;
	let mut v1503: bool;
	let mut v1679: R<2>;
	let mut v1680: R<2>;
	let mut v1681: f32;
	let mut v1682: R<2>;
	let mut v1683: R<2>;
	let mut v1684: R<2>;
	let mut v1685: R<2>;
	let mut v1686: R<2>;
	let mut v1687: bool;
	let mut v1690: R<2>;
	let mut v1691: R<2>;
	let mut v1692: R<2>;
	let mut v226: u64;
	let mut v228: u32;
	let mut v230: R<2>;
	let mut v231: R<2>;
	let mut v234: R<2>;
	let mut v576: R<4>;
	let mut v578: R<2>;
	let mut v579: R<2>;
	let mut v580: R<2>;
	let mut v581: R<2>;
	let mut v586: R<2>;
	let mut v592: R<2>;
	let mut v595: R<2>;
	let mut v833: R<2>;
	let mut v835: R<4>;
	let mut v837: R<4>;
	let mut v838: u64;
	let mut v840: R<4>;
	let mut v841: R<2>;
	let mut v843: R<2>;
	let mut v844: R<2>;
	let mut v845: R<2>;
	let mut v847: R<2>;
	let mut v848: R<2>;
	let mut v849: R<2>;
	let mut v853: R<2>;
	let mut v855: R<2>;
	let mut v856: R<2>;
	let mut v857: R<2>;
	let mut v859: R<2>;
	let mut v860: R<2>;
	let mut v862: R<2>;
	let mut v867: R<2>;
	let mut v868: bool;
	let mut v908: R<2>;
	let mut v909: R<2>;
	let mut v910: R<2>;
	let mut v911: R<2>;
	let mut v1327: bool;
	let mut v1518: R<2>;
	let mut v1520: R<4>;
	let mut v1522: R<4>;
	let mut v1523: u64;
	let mut v1525: R<4>;
	let mut v1526: R<2>;
	let mut v1528: R<2>;
	let mut v1529: R<2>;
	let mut v1530: R<2>;
	let mut v1533: R<2>;
	let mut v1534: R<2>;
	let mut v1700: R<2>;
	let mut v1702: R<2>;
	let mut v1703: R<2>;
	let mut v1707: R<4>;
	let mut v1710: R<2>;
	let mut v1711: R<2>;
	let mut v1712: R<2>;
	let mut v1716: R<2>;
	let mut v1717: R<2>;
	let mut v1718: R<2>;
	let mut v1693: R<2>;
	let mut v1694: R<2>;
	let mut v1695: bool;
	let mut v596: R<2>;
	let mut v597: R<2>;
	let mut v598: R<2>;
	let mut v603: R<2>;
	let mut v605: R<2>;
	let mut v607: R<4>;
	let mut v609: R<4>;
	let mut v611: R<4>;
	let mut v612: R<2>;
	let mut v614: R<2>;
	let mut v615: R<2>;
	let mut v616: R<2>;
	let mut v618: R<2>;
	let mut v619: R<2>;
	let mut v620: R<2>;
	let mut v624: R<2>;
	let mut v626: R<2>;
	let mut v627: R<2>;
	let mut v628: R<2>;
	let mut v630: R<2>;
	let mut v631: R<2>;
	let mut v633: R<2>;
	let mut v638: R<2>;
	let mut v639: bool;
	let mut v874: R<4>;
	let mut v876: R<2>;
	let mut v877: R<2>;
	let mut v878: R<2>;
	let mut v879: R<2>;
	let mut v884: R<2>;
	let mut v890: R<2>;
	let mut v893: R<2>;
	let mut v912: bool;
	let mut v1343: u32;
	let mut v1344: bool;
	let mut v1329: R<2>;
	let mut v1330: R<2>;
	let mut v1536: R<2>;
	let mut v1540: R<2>;
	let mut v1545: R<2>;
	let mut v1550: R<2>;
	let mut v1555: R<2>;
	let mut v1559: R<2>;
	let mut v1562: R<2>;
	let mut v1721: R<2>;
	let mut v240: u64;
	let mut v242: u32;
	let mut v244: R<2>;
	let mut v245: R<2>;
	let mut v248: R<2>;
	let mut v644: R<4>;
	let mut v646: R<2>;
	let mut v647: R<2>;
	let mut v648: R<2>;
	let mut v649: R<2>;
	let mut v654: R<2>;
	let mut v660: R<2>;
	let mut v663: R<2>;
	let mut v894: R<2>;
	let mut v895: R<2>;
	let mut v896: R<2>;
	let mut v901: R<2>;
	let mut v902: R<2>;
	let mut v903: bool;
	let mut v917: R<2>;
	let mut v920: R<2>;
	let mut v921: R<2>;
	let mut v922: bool;
	let mut v914: R<2>;
	let mut v915: R<2>;
	let mut v1348: R<2>;
	let mut v1351: R<2>;
	let mut v1331: R<2>;
	let mut v1333: R<2>;
	let mut v1334: R<2>;
	let mut v1335: f32;
	let mut v1336: R<2>;
	let mut v1337: R<2>;
	let mut v1338: R<2>;
	let mut v1339: R<2>;
	let mut v1340: R<2>;
	let mut v1341: bool;
	let mut v1564: R<2>;
	let mut v1565: R<2>;
	let mut v1566: R<2>;
	let mut v1568: R<2>;
	let mut v1569: bool;
	let mut v1571: R<2>;
	let mut v1575: R<2>;
	let mut v1580: R<2>;
	let mut v1585: R<2>;
	let mut v1590: R<2>;
	let mut v1595: R<2>;
	let mut v1600: R<2>;
	let mut v1605: R<2>;
	let mut v1610: R<2>;
	let mut v1614: R<2>;
	let mut v1619: R<4>;
	let mut v1623: R<2>;
	let mut v1624: R<2>;
	let mut v1669: i32;
	let mut v664: R<2>;
	let mut v665: R<2>;
	let mut v666: R<2>;
	let mut v671: R<2>;
	let mut v673: R<2>;
	let mut v675: R<4>;
	let mut v677: R<4>;
	let mut v679: R<4>;
	let mut v680: R<2>;
	let mut v682: R<2>;
	let mut v683: R<2>;
	let mut v684: R<2>;
	let mut v686: R<2>;
	let mut v687: R<2>;
	let mut v688: R<2>;
	let mut v692: R<2>;
	let mut v694: R<2>;
	let mut v695: R<2>;
	let mut v696: R<2>;
	let mut v698: R<2>;
	let mut v699: R<2>;
	let mut v701: R<2>;
	let mut v706: R<2>;
	let mut v707: bool;
	let mut v905: R<2>;
	let mut v926: R<2>;
	let mut v928: R<4>;
	let mut v930: R<4>;
	let mut v931: u64;
	let mut v933: R<4>;
	let mut v934: R<2>;
	let mut v936: R<2>;
	let mut v937: R<2>;
	let mut v938: R<2>;
	let mut v940: R<2>;
	let mut v941: R<2>;
	let mut v942: R<2>;
	let mut v946: R<2>;
	let mut v948: R<2>;
	let mut v949: R<2>;
	let mut v950: R<2>;
	let mut v952: R<2>;
	let mut v953: R<2>;
	let mut v955: R<2>;
	let mut v960: R<2>;
	let mut v961: bool;
	let mut v1001: R<2>;
	let mut v1002: R<2>;
	let mut v1003: R<2>;
	let mut v1004: R<2>;
	let mut v1352: R<2>;
	let mut v1353: R<2>;
	let mut v1354: bool;
	let mut v1436: R<2>;
	let mut v1438: R<2>;
	let mut v1439: R<2>;
	let mut v1443: R<4>;
	let mut v1446: R<2>;
	let mut v1447: R<2>;
	let mut v1448: R<2>;
	let mut v1452: R<2>;
	let mut v1453: R<2>;
	let mut v1454: R<2>;
	let mut v1457: R<2>;
	let mut v1458: R<2>;
	let mut v1627: R<2>;
	let mut v1628: R<2>;
	let mut v1629: R<2>;
	let mut v1631: R<2>;
	let mut v1632: bool;
	let mut v1635: R<2>;
	let mut v254: u64;
	let mut v256: u32;
	let mut v258: R<2>;
	let mut v259: R<2>;
	let mut v262: R<2>;
	let mut v712: R<4>;
	let mut v714: R<2>;
	let mut v715: R<2>;
	let mut v716: R<2>;
	let mut v717: R<2>;
	let mut v722: R<2>;
	let mut v728: R<2>;
	let mut v731: R<2>;
	let mut v967: R<4>;
	let mut v969: R<2>;
	let mut v970: R<2>;
	let mut v971: R<2>;
	let mut v972: R<2>;
	let mut v977: R<2>;
	let mut v983: R<2>;
	let mut v986: R<2>;
	let mut v1005: bool;
	let mut v1357: R<2>;
	let mut v1359: R<4>;
	let mut v1361: R<4>;
	let mut v1362: u64;
	let mut v1364: R<4>;
	let mut v1365: R<2>;
	let mut v1367: R<2>;
	let mut v1368: R<2>;
	let mut v1369: R<2>;
	let mut v1371: R<2>;
	let mut v1372: R<2>;
	let mut v1373: R<2>;
	let mut v1377: R<2>;
	let mut v1379: R<2>;
	let mut v1380: R<2>;
	let mut v1381: R<2>;
	let mut v1383: R<2>;
	let mut v1384: R<2>;
	let mut v1386: R<2>;
	let mut v1391: R<2>;
	let mut v1392: bool;
	let mut v1459: R<2>;
	let mut v1460: R<2>;
	let mut v1461: bool;
	let mut v1648: R<4>;
	let mut v1650: R<2>;
	let mut v1651: R<2>;
	let mut v1652: R<2>;
	let mut v1653: R<2>;
	let mut v1658: R<2>;
	let mut v1664: R<2>;
	let mut v1636: R<2>;
	let mut v1637: R<2>;
	let mut v1638: R<2>;
	let mut v1643: R<2>;
	let mut v732: R<2>;
	let mut v733: R<2>;
	let mut v734: R<2>;
	let mut v739: R<2>;
	let mut v741: R<2>;
	let mut v743: R<4>;
	let mut v745: R<4>;
	let mut v747: R<4>;
	let mut v748: R<2>;
	let mut v750: R<2>;
	let mut v751: R<2>;
	let mut v752: R<2>;
	let mut v754: R<2>;
	let mut v755: R<2>;
	let mut v756: R<2>;
	let mut v760: R<2>;
	let mut v762: R<2>;
	let mut v763: R<2>;
	let mut v764: R<2>;
	let mut v766: R<2>;
	let mut v767: R<2>;
	let mut v769: R<2>;
	let mut v774: R<2>;
	let mut v775: bool;
	let mut v987: R<2>;
	let mut v988: R<2>;
	let mut v989: R<2>;
	let mut v994: R<2>;
	let mut v995: R<2>;
	let mut v996: bool;
	let mut v1010: R<2>;
	let mut v1013: R<2>;
	let mut v1014: R<2>;
	let mut v1015: bool;
	let mut v1007: R<2>;
	let mut v1008: R<2>;
	let mut v1398: R<4>;
	let mut v1400: R<2>;
	let mut v1401: R<2>;
	let mut v1402: R<2>;
	let mut v1403: R<2>;
	let mut v1408: R<2>;
	let mut v1414: R<2>;
	let mut v1417: R<2>;
	let mut v1464: R<2>;
	let mut v272: R<2>;
	let mut v275: R<2>;
	let mut v780: R<4>;
	let mut v782: R<2>;
	let mut v783: R<2>;
	let mut v784: R<2>;
	let mut v785: R<2>;
	let mut v790: R<2>;
	let mut v796: R<2>;
	let mut v799: R<2>;
	let mut v998: R<2>;
	let mut v1019: R<2>;
	let mut v1021: R<4>;
	let mut v1023: R<4>;
	let mut v1024: u64;
	let mut v1026: R<4>;
	let mut v1027: R<2>;
	let mut v1029: R<2>;
	let mut v1030: R<2>;
	let mut v1031: R<2>;
	let mut v1033: R<2>;
	let mut v1034: R<2>;
	let mut v1035: R<2>;
	let mut v1039: R<2>;
	let mut v1041: R<2>;
	let mut v1042: R<2>;
	let mut v1043: R<2>;
	let mut v1045: R<2>;
	let mut v1046: R<2>;
	let mut v1048: R<2>;
	let mut v1053: R<2>;
	let mut v1054: bool;
	let mut v1094: R<2>;
	let mut v1095: R<2>;
	let mut v1096: R<2>;
	let mut v1097: R<2>;
	let mut v1418: R<2>;
	let mut v1419: R<2>;
	let mut v1420: R<2>;
	let mut v1425: R<2>;
	let mut v1426: R<2>;
	let mut v1427: bool;
	let mut v276: R<2>;
	let mut v277: R<2>;
	let mut v278: R<2>;
	let mut v279: R<2>;
	let mut v281: R<2>;
	let mut v283: R<2>;
	let mut v286: R<2>;
	let mut v288: R<2>;
	let mut v290: R<2>;
	let mut v293: R<2>;
	let mut v294: bool;
	let mut v800: R<2>;
	let mut v801: R<2>;
	let mut v802: R<2>;
	let mut v807: R<2>;
	let mut v808: R<2>;
	let mut v809: bool;
	let mut v1060: R<4>;
	let mut v1062: R<2>;
	let mut v1063: R<2>;
	let mut v1064: R<2>;
	let mut v1065: R<2>;
	let mut v1070: R<2>;
	let mut v1076: R<2>;
	let mut v1079: R<2>;
	let mut v1098: bool;
	let mut v1430: i32;
	let mut v298: R<2>;
	let mut v301: R<2>;
	let mut v304: R<2>;
	let mut v307: R<2>;
	let mut v812: R<2>;
	let mut v1080: R<2>;
	let mut v1081: R<2>;
	let mut v1082: R<2>;
	let mut v1087: R<2>;
	let mut v1088: R<2>;
	let mut v1089: bool;
	let mut v1120: R<2>;
	let mut v1123: R<2>;
	let mut v1124: R<2>;
	let mut v1125: bool;
	let mut v1100: R<2>;
	let mut v1101: R<2>;
	let mut v1091: R<2>;
	let mut v1129: R<2>;
	let mut v1131: R<4>;
	let mut v1133: R<4>;
	let mut v1134: u64;
	let mut v1136: R<4>;
	let mut v1137: R<2>;
	let mut v1139: R<2>;
	let mut v1140: R<2>;
	let mut v1141: R<2>;
	let mut v1143: R<2>;
	let mut v1144: R<2>;
	let mut v1145: R<2>;
	let mut v1149: R<2>;
	let mut v1151: R<2>;
	let mut v1152: R<2>;
	let mut v1153: R<2>;
	let mut v1155: R<2>;
	let mut v1156: R<2>;
	let mut v1158: R<2>;
	let mut v1163: R<2>;
	let mut v1164: bool;
	let mut v1102: R<2>;
	let mut v1104: R<2>;
	let mut v1106: R<2>;
	let mut v1109: R<2>;
	let mut v1110: R<2>;
	let mut v1111: f32;
	let mut v1112: R<2>;
	let mut v1113: R<2>;
	let mut v1114: R<2>;
	let mut v1115: R<2>;
	let mut v1116: R<2>;
	let mut v1117: R<2>;
	let mut v1118: bool;
	let mut v317: u64;
	let mut v319: u32;
	let mut v321: R<2>;
	let mut v322: R<2>;
	let mut v325: R<2>;
	let mut v1170: R<4>;
	let mut v1172: R<2>;
	let mut v1173: R<2>;
	let mut v1174: R<2>;
	let mut v1175: R<2>;
	let mut v1180: R<2>;
	let mut v1186: R<2>;
	let mut v1189: R<2>;
	let mut v1205: R<2>;
	let mut v1207: R<2>;
	let mut v1209: R<2>;
	let mut v1211: R<2>;
	let mut v1214: R<2>;
	let mut v1218: R<4>;
	let mut v1221: R<2>;
	let mut v1225: R<4>;
	let mut v1228: R<2>;
	let mut v1232: R<4>;
	let mut v1235: R<2>;
	let mut v1239: R<4>;
	let mut v1242: R<2>;
	let mut v1243: R<2>;
	let mut v1244: R<2>;
	let mut v1248: R<2>;
	let mut v1249: R<2>;
	let mut v1250: R<2>;
	let mut v1253: R<2>;
	let mut v1254: R<2>;
	let mut v1255: R<2>;
	let mut v1259: R<2>;
	let mut v1260: R<2>;
	let mut v1261: R<2>;
	let mut v1264: R<2>;
	let mut v1265: R<2>;
	let mut v1266: R<2>;
	let mut v1270: R<2>;
	let mut v1271: R<2>;
	let mut v1272: R<2>;
	let mut v1275: R<2>;
	let mut v1276: R<2>;
	let mut v1277: R<2>;
	let mut v1281: R<2>;
	let mut v1282: R<2>;
	let mut v1283: R<2>;
	let mut v1286: R<2>;
	let mut v1287: R<2>;
	let mut v1190: R<2>;
	let mut v1191: R<2>;
	let mut v1192: R<2>;
	let mut v1197: R<2>;
	let mut v1198: R<2>;
	let mut v1199: bool;
	let mut v1288: R<2>;
	let mut v1289: R<2>;
	let mut v1290: bool;
	let mut v331: u64;
	let mut v333: u32;
	let mut v335: R<2>;
	let mut v336: R<2>;
	let mut v339: R<2>;
	let mut v1201: R<2>;
	let mut v1292: R<2>;
	let mut v345: u64;
	let mut v347: u32;
	let mut v349: R<2>;
	let mut v350: R<2>;
	let mut v353: R<2>;
	let mut v359: u64;
	let mut v361: u32;
	let mut v363: R<2>;
	let mut v364: R<2>;
	let mut v367: R<2>;
	let mut v373: u64;
	let mut v375: u32;
	let mut v377: R<2>;
	let mut v378: R<2>;
	let mut v381: R<2>;
	let mut v387: u64;
	let mut v389: u32;
	let mut v391: R<2>;
	let mut v392: R<2>;
	let mut v395: R<2>;
	let mut v401: u64;
	let mut v403: u32;
	let mut v405: R<2>;
	let mut v406: R<2>;
	let mut v409: R<2>;
	let mut v415: u64;
	let mut v417: u32;
	let mut v419: R<2>;
	let mut v420: R<2>;
	let mut v423: R<2>;
	let mut v426: R<2>;
	let mut v429: R<2>;
	let mut v432: R<2>;
	let mut v435: R<2>;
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
			v116 = bsl_r(v112, { let w0 = words2(v108); let w1 = words2(splat(v115 as u32)); regs2({ let mut _o = [0u32; 8]; let mut j = 0usize; while j < 8 { _o[j] = ((((w0[j] as u32)).checked_div(((w1[j] as u32))).unwrap_or(0)) as u32); j += 1; } _o }) }, R([vdupq_n_u32(0); 2]));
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
				v276 = v275;
				v277 = and_r(v112, v276);
				v278 = bic_r(v112, v276);
				v279 = bsl_r(v277, splat(if true { u32::MAX } else { 0 }), splat(if false { u32::MAX } else { 0 }));
				v281 = orr_r(v164, ({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(v178.0[r], vdupq_n_s32((((8u32 as u32) % 32) as i32))); r += 1; } R(_o) }));
				v283 = orr_r(v281, ({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(v192.0[r], vdupq_n_s32((((16u32 as u32) % 32) as i32))); r += 1; } R(_o) }));
				v286 = bsl_r(v277, orr_r(v283, ({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(v206.0[r], vdupq_n_s32((((24u32 as u32) % 32) as i32))); r += 1; } R(_o) })), splat(0u32 as u32));
				v288 = orr_r(v220, ({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(v234.0[r], vdupq_n_s32((((8u32 as u32) % 32) as i32))); r += 1; } R(_o) }));
				v290 = orr_r(v288, ({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(v248.0[r], vdupq_n_s32((((16u32 as u32) % 32) as i32))); r += 1; } R(_o) }));
				v293 = bsl_r(v277, orr_r(v290, ({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(v262.0[r], vdupq_n_s32((((24u32 as u32) % 32) as i32))); r += 1; } R(_o) })), splat(0u32 as u32));
				v294 = any(&v278);
				if v294 {
					v298 = bsl_r(v278, orr_r(v164, ({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(v178.0[r], vdupq_n_s32((((16u32 as u32) % 32) as i32))); r += 1; } R(_o) })), splat(0u32 as u32));
					v301 = bsl_r(v278, orr_r(v192, ({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(v206.0[r], vdupq_n_s32((((16u32 as u32) % 32) as i32))); r += 1; } R(_o) })), splat(0u32 as u32));
					v304 = bsl_r(v278, orr_r(v220, ({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(v234.0[r], vdupq_n_s32((((16u32 as u32) % 32) as i32))); r += 1; } R(_o) })), splat(0u32 as u32));
					v307 = bsl_r(v278, orr_r(v248, ({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(v262.0[r], vdupq_n_s32((((16u32 as u32) % 32) as i32))); r += 1; } R(_o) })), splat(0u32 as u32));
					if ((!v121)) {
						'b193: {
							if ((8u32 < v65)) {
								v317 = v19.wrapping_add((((8u32.wrapping_mul(v69) as u64)).wrapping_mul(4u64)));
								v319 = (((v20.wrapping_add(32u64) as u64)) as *const u32).read_unaligned();
								v321 = i701a6fdf991dc019(cx, fp.wrapping_add(27136), v278, v317, ((v319 as u16)), v118);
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
								v335 = i701a6fdf991dc019(cx, fp.wrapping_add(27136), v278, v331, ((v333 as u16)), v118);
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
								v349 = i701a6fdf991dc019(cx, fp.wrapping_add(27136), v278, v345, ((v347 as u16)), v118);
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
								v363 = i701a6fdf991dc019(cx, fp.wrapping_add(27136), v278, v359, ((v361 as u16)), v118);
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
								v377 = i701a6fdf991dc019(cx, fp.wrapping_add(27136), v278, v373, ((v375 as u16)), v118);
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
								v391 = i701a6fdf991dc019(cx, fp.wrapping_add(27136), v278, v387, ((v389 as u16)), v118);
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
								v405 = i701a6fdf991dc019(cx, fp.wrapping_add(27136), v278, v401, ((v403 as u16)), v118);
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
								v419 = i701a6fdf991dc019(cx, fp.wrapping_add(27136), v278, v415, ((v417 as u16)), v118);
								v420 = v419;
								v423 = v420;
								break 'b220;
							} else {
								v423 = splat(0u32 as u32);
								break 'b220;
							}
						}
						v426 = bsl_r(v278, orr_r(v325, ({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(v339.0[r], vdupq_n_s32((((16u32 as u32) % 32) as i32))); r += 1; } R(_o) })), splat(0u32 as u32));
						v429 = bsl_r(v278, orr_r(v353, ({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(v367.0[r], vdupq_n_s32((((16u32 as u32) % 32) as i32))); r += 1; } R(_o) })), splat(0u32 as u32));
						v432 = bsl_r(v278, orr_r(v381, ({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(v395.0[r], vdupq_n_s32((((16u32 as u32) % 32) as i32))); r += 1; } R(_o) })), splat(0u32 as u32));
						v435 = bsl_r(v278, orr_r(v409, ({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(v423.0[r], vdupq_n_s32((((16u32 as u32) % 32) as i32))); r += 1; } R(_o) })), splat(0u32 as u32));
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
			v142 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = gather_u32((0u64.wrapping_add((v23 as u64))) as *const u32, v116.0[r], v112.0[r]); r += 1; } R(_o) };
			v143 = add_r(v116, splat(1u32 as u32));
			v147 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = gather_u32((0u64.wrapping_add((v23 as u64))) as *const u32, v143.0[r], v112.0[r]); r += 1; } R(_o) };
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
								v473 = mul64(cat_w(v444, R([vdupq_n_u32(0); 2])), splat64(4u64 as u64));
								v475 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = gather_u32((0u64.wrapping_add((v24 as u64))) as *const u32, v444.0[r], v468.0[r]); r += 1; } R(_o) };
								v476 = add_r(v444, splat(1u32 as u32));
								v478 = mul64(cat_w(v476, R([vdupq_n_u32(0); 2])), splat64(4u64 as u64));
								v480 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = gather_u32((0u64.wrapping_add((v24 as u64))) as *const u32, v476.0[r], v468.0[r]); r += 1; } R(_o) };
								v481 = add_r(v444, splat(2u32 as u32));
								v483 = mul64(cat_w(v481, R([vdupq_n_u32(0); 2])), splat64(4u64 as u64));
								v485 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = gather_u32((0u64.wrapping_add((v24 as u64))) as *const u32, v481.0[r], v468.0[r]); r += 1; } R(_o) };
								v486 = add_r(v444, splat(3u32 as u32));
								v488 = mul64(cat_w(v486, R([vdupq_n_u32(0); 2])), splat64(4u64 as u64));
								v490 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = gather_u32((0u64.wrapping_add((v24 as u64))) as *const u32, v486.0[r], v468.0[r]); r += 1; } R(_o) };
								(v493, v494, v495, v496, v497, v498, v499, v500, v501, v502) = (v468, splat(0u32 as u32), v475, v480, v485, v490, v446, v447, v448, v449);
								'l37: loop {
									'b55: {
										v503 = any(&v493);
										if v503 {
											'b61: {
												v516 = (words2(clt_r(v494, splat(v67 as u32)))[first(&v493) & 7] != 0);
												if v516 {
													v520 = bsl_r(v493, ({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vcgeq_s32(vreinterpretq_s32_u32(v495.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r])); r += 1; } R(_o) }), splat(if v516 { u32::MAX } else { 0 }));
													v523 = v520;
													break 'b61;
												} else {
													v523 = splat(if v516 { u32::MAX } else { 0 });
													break 'b61;
												}
											}
											v525 = and_r(v523, ({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vcgeq_s32(vreinterpretq_s32_u32(v496.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r])); r += 1; } R(_o) }));
											v527 = and_r(v525, ({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vcgeq_s32(vreinterpretq_s32_u32(v497.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r])); r += 1; } R(_o) }));
											v530 = and_r(v527, ({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vcgeq_s32(vreinterpretq_s32_u32(v498.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r])); r += 1; } R(_o) }));
											v531 = and_r(v493, v530);
											v532 = any(&v531);
											if v532 {
												'b92: {
													v535 = mul_r(v495, splat(2u32 as u32));
													v537 = mul64(cat_w(v535, R([vdupq_n_u32(0); 2])), splat64(8u64 as u64));
													v539 = ld_u64((0u64.wrapping_add((v21 as u64))) as *const u8, ix_on(v531, v535), 8);
													v540 = v21.wrapping_add(8u64);
													v542 = ld_u64((0u64.wrapping_add((v540 as u64))) as *const u8, ix_on(v531, v535), 8);
													v543 = lo::<2, 4>(v539);
													v545 = lo::<2, 4>(shr64(v539, (32u64 as u32) % 64));
													v546 = and_r(v543, splat(65535u32 as u32));
													v547 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(v543.0[r], vdupq_n_s32(-(((24u32 as u32) % 32) as i32))); r += 1; } R(_o) };
													v549 = clt_r(v546, splat(4u32 as u32));
													v550 = bic_r(v531, v549);
													v551 = bsl_r(v550, v130, v129);
													v555 = and_r(({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(v551.0[r], vnegq_s32(vreinterpretq_s32_u32(vandq_u32(({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(and_r(v546, splat(3u32 as u32)).0[r], vdupq_n_s32((((3u32 as u32) % 32) as i32))); r += 1; } R(_o) }).0[r], vdupq_n_u32(31))))); r += 1; } R(_o) }), splat(255u32 as u32));
													v557 = clt_r(v547, splat(2u32 as u32));
													v558 = and_r(v531, v557);
													v559 = bic_r(v531, v557);
													v561 = ceq_r(v547, splat(1u32 as u32));
													v562 = bic_r(v558, v561);
													v564 = and_r(clt_r(v555, v545), splat(1));
													v569 = bsl_r(v558, cne_r(bsl_r(v562, and_r(ceq_r(v555, v545), splat(1)), v564), R([vdupq_n_u32(0); 2])), v499);
													v570 = any(&v559);
													if v570 {
														v576 = add64(splat64(v22 as u64), mul64(cat_w(mul_r(v545, splat(16u32 as u32)), R([vdupq_n_u32(0); 2])), splat64(4u64 as u64)));
														v578 = and_r(v555, splat(0xffff));
														v579 = clt_r(v578, splat(512u32 as u32));
														v580 = v579;
														v581 = and_r(v559, v580);
														v586 = lda_u32(add64(v576, mul64(cat_w(({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(v578.0[r], vdupq_n_s32(-(((5u32 as u32) % 32) as i32))); r += 1; } R(_o) }), R([vdupq_n_u32(0); 2])), splat64(4u64 as u64))), v581);
														v592 = bsl_r(v559, and_r(v579, cne_r(and_r(({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(v586.0[r], vnegq_s32(vreinterpretq_s32_u32(vandq_u32(and_r(v578, splat(31u32 as u32)).0[r], vdupq_n_u32(31))))); r += 1; } R(_o) }), splat(1u32 as u32)), splat(0u32 as u32))), v569);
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
													v598 = lo::<2, 4>(v542);
													v603 = bsl_r(v531, bsl_r(v597, (lo::<2, 4>(shr64(v542, (32u64 as u32) % 64))), v598), v495);
													v605 = mul_r(v496, splat(2u32 as u32));
													v607 = mul64(cat_w(v605, R([vdupq_n_u32(0); 2])), splat64(8u64 as u64));
													v609 = ld_u64((0u64.wrapping_add((v21 as u64))) as *const u8, ix_on(v531, v605), 8);
													v611 = ld_u64((0u64.wrapping_add((v540 as u64))) as *const u8, ix_on(v531, v605), 8);
													v612 = lo::<2, 4>(v609);
													v614 = lo::<2, 4>(shr64(v609, (32u64 as u32) % 64));
													v615 = and_r(v612, splat(65535u32 as u32));
													v616 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(v612.0[r], vdupq_n_s32(-(((24u32 as u32) % 32) as i32))); r += 1; } R(_o) };
													v618 = clt_r(v615, splat(4u32 as u32));
													v619 = bic_r(v531, v618);
													v620 = bsl_r(v619, v130, v129);
													v624 = and_r(({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(v620.0[r], vnegq_s32(vreinterpretq_s32_u32(vandq_u32(({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(and_r(v615, splat(3u32 as u32)).0[r], vdupq_n_s32((((3u32 as u32) % 32) as i32))); r += 1; } R(_o) }).0[r], vdupq_n_u32(31))))); r += 1; } R(_o) }), splat(255u32 as u32));
													v626 = clt_r(v616, splat(2u32 as u32));
													v627 = and_r(v531, v626);
													v628 = bic_r(v531, v626);
													v630 = ceq_r(v616, splat(1u32 as u32));
													v631 = bic_r(v627, v630);
													v633 = and_r(clt_r(v624, v614), splat(1));
													v638 = bsl_r(v627, cne_r(bsl_r(v631, and_r(ceq_r(v624, v614), splat(1)), v633), R([vdupq_n_u32(0); 2])), v500);
													v639 = any(&v628);
													if v639 {
														v644 = add64(splat64(v22 as u64), mul64(cat_w(mul_r(v614, splat(16u32 as u32)), R([vdupq_n_u32(0); 2])), splat64(4u64 as u64)));
														v646 = and_r(v624, splat(0xffff));
														v647 = clt_r(v646, splat(512u32 as u32));
														v648 = v647;
														v649 = and_r(v628, v648);
														v654 = lda_u32(add64(v644, mul64(cat_w(({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(v646.0[r], vdupq_n_s32(-(((5u32 as u32) % 32) as i32))); r += 1; } R(_o) }), R([vdupq_n_u32(0); 2])), splat64(4u64 as u64))), v649);
														v660 = bsl_r(v628, and_r(v647, cne_r(and_r(({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(v654.0[r], vnegq_s32(vreinterpretq_s32_u32(vandq_u32(and_r(v646, splat(31u32 as u32)).0[r], vdupq_n_u32(31))))); r += 1; } R(_o) }), splat(1u32 as u32)), splat(0u32 as u32))), v638);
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
													v666 = lo::<2, 4>(v611);
													v671 = bsl_r(v531, bsl_r(v665, (lo::<2, 4>(shr64(v611, (32u64 as u32) % 64))), v666), v496);
													v673 = mul_r(v497, splat(2u32 as u32));
													v675 = mul64(cat_w(v673, R([vdupq_n_u32(0); 2])), splat64(8u64 as u64));
													v677 = ld_u64((0u64.wrapping_add((v21 as u64))) as *const u8, ix_on(v531, v673), 8);
													v679 = ld_u64((0u64.wrapping_add((v540 as u64))) as *const u8, ix_on(v531, v673), 8);
													v680 = lo::<2, 4>(v677);
													v682 = lo::<2, 4>(shr64(v677, (32u64 as u32) % 64));
													v683 = and_r(v680, splat(65535u32 as u32));
													v684 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(v680.0[r], vdupq_n_s32(-(((24u32 as u32) % 32) as i32))); r += 1; } R(_o) };
													v686 = clt_r(v683, splat(4u32 as u32));
													v687 = bic_r(v531, v686);
													v688 = bsl_r(v687, v130, v129);
													v692 = and_r(({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(v688.0[r], vnegq_s32(vreinterpretq_s32_u32(vandq_u32(({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(and_r(v683, splat(3u32 as u32)).0[r], vdupq_n_s32((((3u32 as u32) % 32) as i32))); r += 1; } R(_o) }).0[r], vdupq_n_u32(31))))); r += 1; } R(_o) }), splat(255u32 as u32));
													v694 = clt_r(v684, splat(2u32 as u32));
													v695 = and_r(v531, v694);
													v696 = bic_r(v531, v694);
													v698 = ceq_r(v684, splat(1u32 as u32));
													v699 = bic_r(v695, v698);
													v701 = and_r(clt_r(v692, v682), splat(1));
													v706 = bsl_r(v695, cne_r(bsl_r(v699, and_r(ceq_r(v692, v682), splat(1)), v701), R([vdupq_n_u32(0); 2])), v501);
													v707 = any(&v696);
													if v707 {
														v712 = add64(splat64(v22 as u64), mul64(cat_w(mul_r(v682, splat(16u32 as u32)), R([vdupq_n_u32(0); 2])), splat64(4u64 as u64)));
														v714 = and_r(v692, splat(0xffff));
														v715 = clt_r(v714, splat(512u32 as u32));
														v716 = v715;
														v717 = and_r(v696, v716);
														v722 = lda_u32(add64(v712, mul64(cat_w(({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(v714.0[r], vdupq_n_s32(-(((5u32 as u32) % 32) as i32))); r += 1; } R(_o) }), R([vdupq_n_u32(0); 2])), splat64(4u64 as u64))), v717);
														v728 = bsl_r(v696, and_r(v715, cne_r(and_r(({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(v722.0[r], vnegq_s32(vreinterpretq_s32_u32(vandq_u32(and_r(v714, splat(31u32 as u32)).0[r], vdupq_n_u32(31))))); r += 1; } R(_o) }), splat(1u32 as u32)), splat(0u32 as u32))), v706);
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
													v734 = lo::<2, 4>(v679);
													v739 = bsl_r(v531, bsl_r(v733, (lo::<2, 4>(shr64(v679, (32u64 as u32) % 64))), v734), v497);
													v741 = mul_r(v498, splat(2u32 as u32));
													v743 = mul64(cat_w(v741, R([vdupq_n_u32(0); 2])), splat64(8u64 as u64));
													v745 = ld_u64((0u64.wrapping_add((v21 as u64))) as *const u8, ix_on(v531, v741), 8);
													v747 = ld_u64((0u64.wrapping_add((v540 as u64))) as *const u8, ix_on(v531, v741), 8);
													v748 = lo::<2, 4>(v745);
													v750 = lo::<2, 4>(shr64(v745, (32u64 as u32) % 64));
													v751 = and_r(v748, splat(65535u32 as u32));
													v752 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(v748.0[r], vdupq_n_s32(-(((24u32 as u32) % 32) as i32))); r += 1; } R(_o) };
													v754 = clt_r(v751, splat(4u32 as u32));
													v755 = bic_r(v531, v754);
													v756 = bsl_r(v755, v130, v129);
													v760 = and_r(({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(v756.0[r], vnegq_s32(vreinterpretq_s32_u32(vandq_u32(({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(and_r(v751, splat(3u32 as u32)).0[r], vdupq_n_s32((((3u32 as u32) % 32) as i32))); r += 1; } R(_o) }).0[r], vdupq_n_u32(31))))); r += 1; } R(_o) }), splat(255u32 as u32));
													v762 = clt_r(v752, splat(2u32 as u32));
													v763 = and_r(v531, v762);
													v764 = bic_r(v531, v762);
													v766 = ceq_r(v752, splat(1u32 as u32));
													v767 = bic_r(v763, v766);
													v769 = and_r(clt_r(v760, v750), splat(1));
													v774 = bsl_r(v763, cne_r(bsl_r(v767, and_r(ceq_r(v760, v750), splat(1)), v769), R([vdupq_n_u32(0); 2])), v502);
													v775 = any(&v764);
													if v775 {
														v780 = add64(splat64(v22 as u64), mul64(cat_w(mul_r(v750, splat(16u32 as u32)), R([vdupq_n_u32(0); 2])), splat64(4u64 as u64)));
														v782 = and_r(v760, splat(0xffff));
														v783 = clt_r(v782, splat(512u32 as u32));
														v784 = v783;
														v785 = and_r(v764, v784);
														v790 = lda_u32(add64(v780, mul64(cat_w(({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(v782.0[r], vdupq_n_s32(-(((5u32 as u32) % 32) as i32))); r += 1; } R(_o) }), R([vdupq_n_u32(0); 2])), splat64(4u64 as u64))), v785);
														v796 = bsl_r(v764, and_r(v783, cne_r(and_r(({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(v790.0[r], vnegq_s32(vreinterpretq_s32_u32(vandq_u32(and_r(v782, splat(31u32 as u32)).0[r], vdupq_n_u32(31))))); r += 1; } R(_o) }), splat(1u32 as u32)), splat(0u32 as u32))), v774);
														v799 = v796;
														break 'b167;
													} else {
														v799 = v774;
														break 'b167;
													}
												}
												v800 = v799;
												v801 = bic_r(v531, v800);
												v802 = lo::<2, 4>(v747);
												v807 = bsl_r(v531, bsl_r(v801, (lo::<2, 4>(shr64(v747, (32u64 as u32) % 64))), v802), v498);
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
												v827 = and_r(v824, ({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vcgeq_s32(vreinterpretq_s32_u32(v817.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r])); r += 1; } R(_o) }));
												v828 = and_r(v815, v827);
												v829 = any(&v828);
												if v829 {
													'b107: {
														v833 = mul_r(v817, splat(2u32 as u32));
														v835 = mul64(cat_w(v833, R([vdupq_n_u32(0); 2])), splat64(8u64 as u64));
														v837 = ld_u64((0u64.wrapping_add((v21 as u64))) as *const u8, ix_on(v828, v833), 8);
														v838 = v21.wrapping_add(8u64);
														v840 = ld_u64((0u64.wrapping_add((v838 as u64))) as *const u8, ix_on(v828, v833), 8);
														v841 = lo::<2, 4>(v837);
														v843 = lo::<2, 4>(shr64(v837, (32u64 as u32) % 64));
														v844 = and_r(v841, splat(65535u32 as u32));
														v845 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(v841.0[r], vdupq_n_s32(-(((24u32 as u32) % 32) as i32))); r += 1; } R(_o) };
														v847 = clt_r(v844, splat(4u32 as u32));
														v848 = bic_r(v828, v847);
														v849 = bsl_r(v848, v130, v129);
														v853 = and_r(({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(v849.0[r], vnegq_s32(vreinterpretq_s32_u32(vandq_u32(({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(and_r(v844, splat(3u32 as u32)).0[r], vdupq_n_s32((((3u32 as u32) % 32) as i32))); r += 1; } R(_o) }).0[r], vdupq_n_u32(31))))); r += 1; } R(_o) }), splat(255u32 as u32));
														v855 = clt_r(v845, splat(2u32 as u32));
														v856 = and_r(v828, v855);
														v857 = bic_r(v828, v855);
														v859 = ceq_r(v845, splat(1u32 as u32));
														v860 = bic_r(v856, v859);
														v862 = and_r(clt_r(v853, v843), splat(1));
														v867 = bsl_r(v856, cne_r(bsl_r(v860, and_r(ceq_r(v853, v843), splat(1)), v862), R([vdupq_n_u32(0); 2])), v818);
														v868 = any(&v857);
														if v868 {
															v874 = add64(splat64(v22 as u64), mul64(cat_w(mul_r(v843, splat(16u32 as u32)), R([vdupq_n_u32(0); 2])), splat64(4u64 as u64)));
															v876 = and_r(v853, splat(0xffff));
															v877 = clt_r(v876, splat(512u32 as u32));
															v878 = v877;
															v879 = and_r(v857, v878);
															v884 = lda_u32(add64(v874, mul64(cat_w(({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(v876.0[r], vdupq_n_s32(-(((5u32 as u32) % 32) as i32))); r += 1; } R(_o) }), R([vdupq_n_u32(0); 2])), splat64(4u64 as u64))), v879);
															v890 = bsl_r(v857, and_r(v877, cne_r(and_r(({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(v884.0[r], vnegq_s32(vreinterpretq_s32_u32(vandq_u32(and_r(v876, splat(31u32 as u32)).0[r], vdupq_n_u32(31))))); r += 1; } R(_o) }), splat(1u32 as u32)), splat(0u32 as u32))), v867);
															v893 = v890;
															break 'b107;
														} else {
															v893 = v867;
															break 'b107;
														}
													}
													v894 = v893;
													v895 = bic_r(v828, v894);
													v896 = lo::<2, 4>(v840);
													v901 = bsl_r(v828, bsl_r(v895, (lo::<2, 4>(shr64(v840, (32u64 as u32) % 64))), v896), v817);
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
													v920 = and_r(v917, ({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vcgeq_s32(vreinterpretq_s32_u32(v910.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r])); r += 1; } R(_o) }));
													v921 = and_r(v908, v920);
													v922 = any(&v921);
													if v922 {
														'b149: {
															v926 = mul_r(v910, splat(2u32 as u32));
															v928 = mul64(cat_w(v926, R([vdupq_n_u32(0); 2])), splat64(8u64 as u64));
															v930 = ld_u64((0u64.wrapping_add((v21 as u64))) as *const u8, ix_on(v921, v926), 8);
															v931 = v21.wrapping_add(8u64);
															v933 = ld_u64((0u64.wrapping_add((v931 as u64))) as *const u8, ix_on(v921, v926), 8);
															v934 = lo::<2, 4>(v930);
															v936 = lo::<2, 4>(shr64(v930, (32u64 as u32) % 64));
															v937 = and_r(v934, splat(65535u32 as u32));
															v938 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(v934.0[r], vdupq_n_s32(-(((24u32 as u32) % 32) as i32))); r += 1; } R(_o) };
															v940 = clt_r(v937, splat(4u32 as u32));
															v941 = bic_r(v921, v940);
															v942 = bsl_r(v941, v130, v129);
															v946 = and_r(({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(v942.0[r], vnegq_s32(vreinterpretq_s32_u32(vandq_u32(({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(and_r(v937, splat(3u32 as u32)).0[r], vdupq_n_s32((((3u32 as u32) % 32) as i32))); r += 1; } R(_o) }).0[r], vdupq_n_u32(31))))); r += 1; } R(_o) }), splat(255u32 as u32));
															v948 = clt_r(v938, splat(2u32 as u32));
															v949 = and_r(v921, v948);
															v950 = bic_r(v921, v948);
															v952 = ceq_r(v938, splat(1u32 as u32));
															v953 = bic_r(v949, v952);
															v955 = and_r(clt_r(v946, v936), splat(1));
															v960 = bsl_r(v949, cne_r(bsl_r(v953, and_r(ceq_r(v946, v936), splat(1)), v955), R([vdupq_n_u32(0); 2])), v911);
															v961 = any(&v950);
															if v961 {
																v967 = add64(splat64(v22 as u64), mul64(cat_w(mul_r(v936, splat(16u32 as u32)), R([vdupq_n_u32(0); 2])), splat64(4u64 as u64)));
																v969 = and_r(v946, splat(0xffff));
																v970 = clt_r(v969, splat(512u32 as u32));
																v971 = v970;
																v972 = and_r(v950, v971);
																v977 = lda_u32(add64(v967, mul64(cat_w(({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(v969.0[r], vdupq_n_s32(-(((5u32 as u32) % 32) as i32))); r += 1; } R(_o) }), R([vdupq_n_u32(0); 2])), splat64(4u64 as u64))), v972);
																v983 = bsl_r(v950, and_r(v970, cne_r(and_r(({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(v977.0[r], vnegq_s32(vreinterpretq_s32_u32(vandq_u32(and_r(v969, splat(31u32 as u32)).0[r], vdupq_n_u32(31))))); r += 1; } R(_o) }), splat(1u32 as u32)), splat(0u32 as u32))), v960);
																v986 = v983;
																break 'b149;
															} else {
																v986 = v960;
																break 'b149;
															}
														}
														v987 = v986;
														v988 = bic_r(v921, v987);
														v989 = lo::<2, 4>(v933);
														v994 = bsl_r(v921, bsl_r(v988, (lo::<2, 4>(shr64(v933, (32u64 as u32) % 64))), v989), v910);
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
														v1013 = and_r(v1010, ({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vcgeq_s32(vreinterpretq_s32_u32(v1003.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r])); r += 1; } R(_o) }));
														v1014 = and_r(v1001, v1013);
														v1015 = any(&v1014);
														if v1015 {
															'b177: {
																v1019 = mul_r(v1003, splat(2u32 as u32));
																v1021 = mul64(cat_w(v1019, R([vdupq_n_u32(0); 2])), splat64(8u64 as u64));
																v1023 = ld_u64((0u64.wrapping_add((v21 as u64))) as *const u8, ix_on(v1014, v1019), 8);
																v1024 = v21.wrapping_add(8u64);
																v1026 = ld_u64((0u64.wrapping_add((v1024 as u64))) as *const u8, ix_on(v1014, v1019), 8);
																v1027 = lo::<2, 4>(v1023);
																v1029 = lo::<2, 4>(shr64(v1023, (32u64 as u32) % 64));
																v1030 = and_r(v1027, splat(65535u32 as u32));
																v1031 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(v1027.0[r], vdupq_n_s32(-(((24u32 as u32) % 32) as i32))); r += 1; } R(_o) };
																v1033 = clt_r(v1030, splat(4u32 as u32));
																v1034 = bic_r(v1014, v1033);
																v1035 = bsl_r(v1034, v130, v129);
																v1039 = and_r(({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(v1035.0[r], vnegq_s32(vreinterpretq_s32_u32(vandq_u32(({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(and_r(v1030, splat(3u32 as u32)).0[r], vdupq_n_s32((((3u32 as u32) % 32) as i32))); r += 1; } R(_o) }).0[r], vdupq_n_u32(31))))); r += 1; } R(_o) }), splat(255u32 as u32));
																v1041 = clt_r(v1031, splat(2u32 as u32));
																v1042 = and_r(v1014, v1041);
																v1043 = bic_r(v1014, v1041);
																v1045 = ceq_r(v1031, splat(1u32 as u32));
																v1046 = bic_r(v1042, v1045);
																v1048 = and_r(clt_r(v1039, v1029), splat(1));
																v1053 = bsl_r(v1042, cne_r(bsl_r(v1046, and_r(ceq_r(v1039, v1029), splat(1)), v1048), R([vdupq_n_u32(0); 2])), v1004);
																v1054 = any(&v1043);
																if v1054 {
																	v1060 = add64(splat64(v22 as u64), mul64(cat_w(mul_r(v1029, splat(16u32 as u32)), R([vdupq_n_u32(0); 2])), splat64(4u64 as u64)));
																	v1062 = and_r(v1039, splat(0xffff));
																	v1063 = clt_r(v1062, splat(512u32 as u32));
																	v1064 = v1063;
																	v1065 = and_r(v1043, v1064);
																	v1070 = lda_u32(add64(v1060, mul64(cat_w(({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(v1062.0[r], vdupq_n_s32(-(((5u32 as u32) % 32) as i32))); r += 1; } R(_o) }), R([vdupq_n_u32(0); 2])), splat64(4u64 as u64))), v1065);
																	v1076 = bsl_r(v1043, and_r(v1063, cne_r(and_r(({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(v1070.0[r], vnegq_s32(vreinterpretq_s32_u32(vandq_u32(and_r(v1062, splat(31u32 as u32)).0[r], vdupq_n_u32(31))))); r += 1; } R(_o) }), splat(1u32 as u32)), splat(0u32 as u32))), v1053);
																	v1079 = v1076;
																	break 'b177;
																} else {
																	v1079 = v1053;
																	break 'b177;
																}
															}
															v1080 = v1079;
															v1081 = bic_r(v1014, v1080);
															v1082 = lo::<2, 4>(v1026);
															v1087 = bsl_r(v1014, bsl_r(v1081, (lo::<2, 4>(shr64(v1026, (32u64 as u32) % 64))), v1082), v1003);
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
															v1123 = and_r(v1120, ({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vcgeq_s32(vreinterpretq_s32_u32(v1096.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r])); r += 1; } R(_o) }));
															v1124 = and_r(v1094, v1123);
															v1125 = any(&v1124);
															if v1125 {
																'b194: {
																	v1129 = mul_r(v1096, splat(2u32 as u32));
																	v1131 = mul64(cat_w(v1129, R([vdupq_n_u32(0); 2])), splat64(8u64 as u64));
																	v1133 = ld_u64((0u64.wrapping_add((v21 as u64))) as *const u8, ix_on(v1124, v1129), 8);
																	v1134 = v21.wrapping_add(8u64);
																	v1136 = ld_u64((0u64.wrapping_add((v1134 as u64))) as *const u8, ix_on(v1124, v1129), 8);
																	v1137 = lo::<2, 4>(v1133);
																	v1139 = lo::<2, 4>(shr64(v1133, (32u64 as u32) % 64));
																	v1140 = and_r(v1137, splat(65535u32 as u32));
																	v1141 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(v1137.0[r], vdupq_n_s32(-(((24u32 as u32) % 32) as i32))); r += 1; } R(_o) };
																	v1143 = clt_r(v1140, splat(4u32 as u32));
																	v1144 = bic_r(v1124, v1143);
																	v1145 = bsl_r(v1144, v130, v129);
																	v1149 = and_r(({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(v1145.0[r], vnegq_s32(vreinterpretq_s32_u32(vandq_u32(({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(and_r(v1140, splat(3u32 as u32)).0[r], vdupq_n_s32((((3u32 as u32) % 32) as i32))); r += 1; } R(_o) }).0[r], vdupq_n_u32(31))))); r += 1; } R(_o) }), splat(255u32 as u32));
																	v1151 = clt_r(v1141, splat(2u32 as u32));
																	v1152 = and_r(v1124, v1151);
																	v1153 = bic_r(v1124, v1151);
																	v1155 = ceq_r(v1141, splat(1u32 as u32));
																	v1156 = bic_r(v1152, v1155);
																	v1158 = and_r(clt_r(v1149, v1139), splat(1));
																	v1163 = bsl_r(v1152, cne_r(bsl_r(v1156, and_r(ceq_r(v1149, v1139), splat(1)), v1158), R([vdupq_n_u32(0); 2])), v1097);
																	v1164 = any(&v1153);
																	if v1164 {
																		v1170 = add64(splat64(v22 as u64), mul64(cat_w(mul_r(v1139, splat(16u32 as u32)), R([vdupq_n_u32(0); 2])), splat64(4u64 as u64)));
																		v1172 = and_r(v1149, splat(0xffff));
																		v1173 = clt_r(v1172, splat(512u32 as u32));
																		v1174 = v1173;
																		v1175 = and_r(v1153, v1174);
																		v1180 = lda_u32(add64(v1170, mul64(cat_w(({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(v1172.0[r], vdupq_n_s32(-(((5u32 as u32) % 32) as i32))); r += 1; } R(_o) }), R([vdupq_n_u32(0); 2])), splat64(4u64 as u64))), v1175);
																		v1186 = bsl_r(v1153, and_r(v1173, cne_r(and_r(({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(v1180.0[r], vnegq_s32(vreinterpretq_s32_u32(vandq_u32(and_r(v1172, splat(31u32 as u32)).0[r], vdupq_n_u32(31))))); r += 1; } R(_o) }), splat(1u32 as u32)), splat(0u32 as u32))), v1163);
																		v1189 = v1186;
																		break 'b194;
																	} else {
																		v1189 = v1163;
																		break 'b194;
																	}
																}
																v1190 = v1189;
																v1191 = bic_r(v1124, v1190);
																v1192 = lo::<2, 4>(v1136);
																v1197 = bsl_r(v1124, bsl_r(v1191, (lo::<2, 4>(shr64(v1136, (32u64 as u32) % 64))), v1192), v1096);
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
														v1102 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vcgeq_s32(vreinterpretq_s32_u32(v821.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r])); r += 1; } R(_o) };
														v1104 = orr_r(v1102, ({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vcgeq_s32(vreinterpretq_s32_u32(v914.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r])); r += 1; } R(_o) }));
														v1106 = orr_r(v1104, ({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vcgeq_s32(vreinterpretq_s32_u32(v1007.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r])); r += 1; } R(_o) }));
														v1109 = orr_r(v1106, ({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vcgeq_s32(vreinterpretq_s32_u32(v1100.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r])); r += 1; } R(_o) }));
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
															v1205 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = gather_u32((0u64.wrapping_add((v25 as u64))) as *const u32, v444.0[r], v1117.0[r]); r += 1; } R(_o) };
															v1207 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = gather_u32((0u64.wrapping_add((v25 as u64))) as *const u32, v476.0[r], v1117.0[r]); r += 1; } R(_o) };
															v1209 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = gather_u32((0u64.wrapping_add((v25 as u64))) as *const u32, v481.0[r], v1117.0[r]); r += 1; } R(_o) };
															v1211 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = gather_u32((0u64.wrapping_add((v25 as u64))) as *const u32, v486.0[r], v1117.0[r]); r += 1; } R(_o) };
															v1214 = sub_r(R([vdupq_n_u32(0); 2]), add_r(v821, splat((1i64 as i32) as u32)));
															v1218 = ld_u64((0u64.wrapping_add((v26 as u64))) as *const u8, ix_on(v1117, v1214), 8);
															v1221 = sub_r(R([vdupq_n_u32(0); 2]), add_r(v914, splat((1i64 as i32) as u32)));
															v1225 = ld_u64((0u64.wrapping_add((v26 as u64))) as *const u8, ix_on(v1117, v1221), 8);
															v1228 = sub_r(R([vdupq_n_u32(0); 2]), add_r(v1007, splat((1i64 as i32) as u32)));
															v1232 = ld_u64((0u64.wrapping_add((v26 as u64))) as *const u8, ix_on(v1117, v1228), 8);
															v1235 = sub_r(R([vdupq_n_u32(0); 2]), add_r(v1100, splat((1i64 as i32) as u32)));
															v1239 = ld_u64((0u64.wrapping_add((v26 as u64))) as *const u8, ix_on(v1117, v1235), 8);
															v1242 = ((lo::<2, 4>(v1218)));
															v1243 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vfmaq_f32_bits(v1205.0[r], v1242.0[r], v1113.0[r]); r += 1; } R(_o) };
															v1244 = bsl_r(v1117, v1243, v1113);
															v1248 = ((lo::<2, 4>(shr64(v1218, (32u64 as u32) % 64))));
															v1249 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vfmaq_f32_bits(v1205.0[r], v1248.0[r], v1112.0[r]); r += 1; } R(_o) };
															v1250 = bsl_r(v1117, v1249, v1112);
															v1253 = ((lo::<2, 4>(v1225)));
															v1254 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vfmaq_f32_bits(v1207.0[r], v1253.0[r], v1244.0[r]); r += 1; } R(_o) };
															v1255 = bsl_r(v1117, v1254, v1113);
															v1259 = ((lo::<2, 4>(shr64(v1225, (32u64 as u32) % 64))));
															v1260 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vfmaq_f32_bits(v1207.0[r], v1259.0[r], v1250.0[r]); r += 1; } R(_o) };
															v1261 = bsl_r(v1117, v1260, v1112);
															v1264 = ((lo::<2, 4>(v1232)));
															v1265 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vfmaq_f32_bits(v1209.0[r], v1264.0[r], v1255.0[r]); r += 1; } R(_o) };
															v1266 = bsl_r(v1117, v1265, v1113);
															v1270 = ((lo::<2, 4>(shr64(v1232, (32u64 as u32) % 64))));
															v1271 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vfmaq_f32_bits(v1209.0[r], v1270.0[r], v1261.0[r]); r += 1; } R(_o) };
															v1272 = bsl_r(v1117, v1271, v1112);
															v1275 = ((lo::<2, 4>(v1239)));
															v1276 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vfmaq_f32_bits(v1211.0[r], v1275.0[r], v1266.0[r]); r += 1; } R(_o) };
															v1277 = bsl_r(v1117, v1276, v1113);
															v1281 = ((lo::<2, 4>(shr64(v1239, (32u64 as u32) % 64))));
															v1282 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vfmaq_f32_bits(v1211.0[r], v1281.0[r], v1272.0[r]); r += 1; } R(_o) };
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
						v1296 = ceq_r(v459, R([vdupq_n_u32(0); 2]));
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
										v1318 = mul64(cat_w(v1304, R([vdupq_n_u32(0); 2])), splat64(4u64 as u64));
										v1320 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = gather_u32((0u64.wrapping_add((v24 as u64))) as *const u32, v1304.0[r], v1313.0[r]); r += 1; } R(_o) };
										(v1323, v1324, v1325, v1326) = (v1313, (0i64 as i32), v1320, v1306);
										'l85: loop {
											'b112: {
												v1327 = any(&v1323);
												if v1327 {
													'b125: {
														v1343 = (v1324 as u32);
														v1344 = (v1343 < v67);
														if v1344 {
															v1348 = bsl_r(v1323, ({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vcgeq_s32(vreinterpretq_s32_u32(v1325.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r])); r += 1; } R(_o) }), splat(if v1344 { u32::MAX } else { 0 }));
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
															v1359 = mul64(cat_w(v1357, R([vdupq_n_u32(0); 2])), splat64(8u64 as u64));
															v1361 = ld_u64((0u64.wrapping_add((v21 as u64))) as *const u8, ix_on(v1353, v1357), 8);
															v1362 = v21.wrapping_add(8u64);
															v1364 = ld_u64((0u64.wrapping_add((v1362 as u64))) as *const u8, ix_on(v1353, v1357), 8);
															v1365 = lo::<2, 4>(v1361);
															v1367 = lo::<2, 4>(shr64(v1361, (32u64 as u32) % 64));
															v1368 = and_r(v1365, splat(65535u32 as u32));
															v1369 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(v1365.0[r], vdupq_n_s32(-(((24u32 as u32) % 32) as i32))); r += 1; } R(_o) };
															v1371 = clt_r(v1368, splat(4u32 as u32));
															v1372 = bic_r(v1353, v1371);
															v1373 = bsl_r(v1372, v130, v129);
															v1377 = and_r(({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(v1373.0[r], vnegq_s32(vreinterpretq_s32_u32(vandq_u32(({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(and_r(v1368, splat(3u32 as u32)).0[r], vdupq_n_s32((((3u32 as u32) % 32) as i32))); r += 1; } R(_o) }).0[r], vdupq_n_u32(31))))); r += 1; } R(_o) }), splat(255u32 as u32));
															v1379 = clt_r(v1369, splat(2u32 as u32));
															v1380 = and_r(v1353, v1379);
															v1381 = bic_r(v1353, v1379);
															v1383 = ceq_r(v1369, splat(1u32 as u32));
															v1384 = bic_r(v1380, v1383);
															v1386 = and_r(clt_r(v1377, v1367), splat(1));
															v1391 = bsl_r(v1380, cne_r(bsl_r(v1384, and_r(ceq_r(v1377, v1367), splat(1)), v1386), R([vdupq_n_u32(0); 2])), v1326);
															v1392 = any(&v1381);
															if v1392 {
																v1398 = add64(splat64(v22 as u64), mul64(cat_w(mul_r(v1367, splat(16u32 as u32)), R([vdupq_n_u32(0); 2])), splat64(4u64 as u64)));
																v1400 = and_r(v1377, splat(0xffff));
																v1401 = clt_r(v1400, splat(512u32 as u32));
																v1402 = v1401;
																v1403 = and_r(v1381, v1402);
																v1408 = lda_u32(add64(v1398, mul64(cat_w(({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(v1400.0[r], vdupq_n_s32(-(((5u32 as u32) % 32) as i32))); r += 1; } R(_o) }), R([vdupq_n_u32(0); 2])), splat64(4u64 as u64))), v1403);
																v1414 = bsl_r(v1381, and_r(v1401, cne_r(and_r(({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(v1408.0[r], vnegq_s32(vreinterpretq_s32_u32(vandq_u32(and_r(v1400, splat(31u32 as u32)).0[r], vdupq_n_u32(31))))); r += 1; } R(_o) }), splat(1u32 as u32)), splat(0u32 as u32))), v1391);
																v1417 = v1414;
																break 'b165;
															} else {
																v1417 = v1391;
																break 'b165;
															}
														}
														v1418 = v1417;
														v1419 = bic_r(v1353, v1418);
														v1420 = lo::<2, 4>(v1364);
														v1425 = bsl_r(v1353, bsl_r(v1419, (lo::<2, 4>(shr64(v1364, (32u64 as u32) % 64))), v1420), v1325);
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
												v1333 = ({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vcgeq_s32(vreinterpretq_s32_u32(v1329.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r])); r += 1; } R(_o) });
												v1334 = and_r(v1331, v1333);
												v1335 = f32::from_bits(2143289344u32 as u32);
												v1336 = bsl_r(v1334, splat(v1335.to_bits()), v1307);
												v1337 = bsl_r(v1334, splat(v1335.to_bits()), v1308);
												v1338 = orr_r(v1305, v1334);
												v1339 = bic_r(v1331, v1338);
												v1340 = bic_r(v1339, v111);
												v1341 = any(&v1340);
												if v1341 {
													v1436 = sub_r(R([vdupq_n_u32(0); 2]), add_r(v1329, splat((1i64 as i32) as u32)));
													v1438 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = gather_u32((0u64.wrapping_add((v25 as u64))) as *const u32, v1304.0[r], v1340.0[r]); r += 1; } R(_o) };
													v1439 = v1436;
													v1443 = ld_u64((0u64.wrapping_add((v26 as u64))) as *const u8, ix_on(v1340, v1439), 8);
													v1446 = ((lo::<2, 4>(v1443)));
													v1447 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vfmaq_f32_bits(v1438.0[r], v1446.0[r], v1337.0[r]); r += 1; } R(_o) };
													v1448 = bsl_r(v1340, v1447, v1337);
													v1452 = ((lo::<2, 4>(shr64(v1443, (32u64 as u32) % 64))));
													v1453 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vfmaq_f32_bits(v1438.0[r], v1452.0[r], v1336.0[r]); r += 1; } R(_o) };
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
								v1487 = mul64(cat_w(v1473, R([vdupq_n_u32(0); 2])), splat64(4u64 as u64));
								v1489 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = gather_u32((0u64.wrapping_add((v24 as u64))) as *const u32, v1473.0[r], v1482.0[r]); r += 1; } R(_o) };
								if v1483 {
									if ((0u32 < v67)) {
										(v1492, v1493, v1494, v1495, v1496) = (v1482, v1489, v35, v1475, (0i64 as i32));
										'l75: loop {
											'b100: {
												v1498 = ({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vcltq_s32(vreinterpretq_s32_u32(v1493.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r])); r += 1; } R(_o) });
												v1499 = and_r(v1492, v1498);
												v1500 = orr_r(v1494, v1499);
												v1501 = bic_r(v1492, v1500);
												v1502 = bic_r(v1501, v111);
												v1503 = any(&v1502);
												if v1503 {
													'b113: {
														v1518 = mul_r(v1493, splat(2u32 as u32));
														v1520 = mul64(cat_w(v1518, R([vdupq_n_u32(0); 2])), splat64(8u64 as u64));
														v1522 = ld_u64((0u64.wrapping_add((v21 as u64))) as *const u8, ix_on(v1502, v1518), 8);
														v1523 = v21.wrapping_add(8u64);
														v1525 = ld_u64((0u64.wrapping_add((v1523 as u64))) as *const u8, ix_on(v1502, v1518), 8);
														v1526 = lo::<2, 4>(v1522);
														v1528 = lo::<2, 4>(shr64(v1522, (32u64 as u32) % 64));
														v1529 = and_r(v1526, splat(65535u32 as u32));
														v1530 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(v1526.0[r], vdupq_n_s32(-(((24u32 as u32) % 32) as i32))); r += 1; } R(_o) };
														if v121 {
															v1536 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(v1529.0[r], vdupq_n_s32(-(((1u32 as u32) % 32) as i32))); r += 1; } R(_o) };
															v1540 = and_r(sub_r(R([vdupq_n_u32(0); 2]), and_r(ceq_r(v1536, splat(0u32 as u32)), splat(1))), v131);
															v1545 = orr_r(v1540, and_r(sub_r(R([vdupq_n_u32(0); 2]), and_r(ceq_r(v1536, splat(1u32 as u32)), splat(1))), v132));
															v1550 = orr_r(v1545, and_r(sub_r(R([vdupq_n_u32(0); 2]), and_r(ceq_r(v1536, splat(2u32 as u32)), splat(1))), v133));
															v1555 = orr_r(v1550, and_r(sub_r(R([vdupq_n_u32(0); 2]), and_r(ceq_r(v1536, splat(3u32 as u32)), splat(1))), v134));
															v1559 = and_r(({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(v1555.0[r], vnegq_s32(vreinterpretq_s32_u32(vandq_u32(({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(and_r(v1529, splat(1u32 as u32)).0[r], vdupq_n_s32((((4u32 as u32) % 32) as i32))); r += 1; } R(_o) }).0[r], vdupq_n_u32(31))))); r += 1; } R(_o) }), splat(65535u32 as u32));
															v1562 = v1559;
															break 'b113;
														} else {
															if v122 {
																v1571 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(v1529.0[r], vdupq_n_s32(-(((1u32 as u32) % 32) as i32))); r += 1; } R(_o) };
																v1575 = and_r(sub_r(R([vdupq_n_u32(0); 2]), and_r(ceq_r(v1571, splat(0u32 as u32)), splat(1))), v131);
																v1580 = orr_r(v1575, and_r(sub_r(R([vdupq_n_u32(0); 2]), and_r(ceq_r(v1571, splat(1u32 as u32)), splat(1))), v132));
																v1585 = orr_r(v1580, and_r(sub_r(R([vdupq_n_u32(0); 2]), and_r(ceq_r(v1571, splat(2u32 as u32)), splat(1))), v133));
																v1590 = orr_r(v1585, and_r(sub_r(R([vdupq_n_u32(0); 2]), and_r(ceq_r(v1571, splat(3u32 as u32)), splat(1))), v134));
																v1595 = orr_r(v1590, and_r(sub_r(R([vdupq_n_u32(0); 2]), and_r(ceq_r(v1571, splat(4u32 as u32)), splat(1))), v135));
																v1600 = orr_r(v1595, and_r(sub_r(R([vdupq_n_u32(0); 2]), and_r(ceq_r(v1571, splat(5u32 as u32)), splat(1))), v136));
																v1605 = orr_r(v1600, and_r(sub_r(R([vdupq_n_u32(0); 2]), and_r(ceq_r(v1571, splat(6u32 as u32)), splat(1))), v137));
																v1610 = orr_r(v1605, and_r(sub_r(R([vdupq_n_u32(0); 2]), and_r(ceq_r(v1571, splat(7u32 as u32)), splat(1))), v138));
																v1614 = and_r(({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(v1610.0[r], vnegq_s32(vreinterpretq_s32_u32(vandq_u32(({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(and_r(v1529, splat(1u32 as u32)).0[r], vdupq_n_s32((((4u32 as u32) % 32) as i32))); r += 1; } R(_o) }).0[r], vdupq_n_u32(31))))); r += 1; } R(_o) }), splat(65535u32 as u32));
																v1562 = v1614;
																break 'b113;
															} else {
																v1619 = add64(splat64(v19 as u64), mul64(cat_w(mul_r(v1529, splat(v69 as u32)), R([vdupq_n_u32(0); 2])), splat64(4u64 as u64)));
																v1623 = ifca963d18bbb8363(cx, fp.wrapping_add(27136), v1502, v1619, and_r(and_r(({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(v1526.0[r], vdupq_n_s32(-(((16u32 as u32) % 32) as i32))); r += 1; } R(_o) }), splat(255u32 as u32)), splat(0xffff)), v118);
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
																v1648 = add64(splat64(v22 as u64), mul64(cat_w(mul_r(v1528, splat(16u32 as u32)), R([vdupq_n_u32(0); 2])), splat64(4u64 as u64)));
																v1650 = and_r(v1562, splat(0xffff));
																v1651 = clt_r(v1650, splat(512u32 as u32));
																v1652 = v1651;
																v1653 = and_r(v1629, v1652);
																v1658 = lda_u32(add64(v1648, mul64(cat_w(({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(v1650.0[r], vdupq_n_s32(-(((5u32 as u32) % 32) as i32))); r += 1; } R(_o) }), R([vdupq_n_u32(0); 2])), splat64(4u64 as u64))), v1653);
																v1664 = bsl_r(v1629, and_r(v1651, cne_r(and_r(({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(v1658.0[r], vnegq_s32(vreinterpretq_s32_u32(vandq_u32(and_r(v1650, splat(31u32 as u32)).0[r], vdupq_n_u32(31))))); r += 1; } R(_o) }), splat(1u32 as u32)), splat(0u32 as u32))), v1631);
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
													v1638 = lo::<2, 4>(v1525);
													v1643 = bsl_r(v1502, bsl_r(v1637, (lo::<2, 4>(shr64(v1525, (32u64 as u32) % 64))), v1638), v1493);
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
									v1679 = ({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vcgeq_s32(vreinterpretq_s32_u32(v1505.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r])); r += 1; } R(_o) });
									v1680 = and_r(v1507, v1679);
									v1681 = f32::from_bits(2143289344u32 as u32);
									v1682 = bsl_r(v1680, splat(v1681.to_bits()), v1476);
									v1683 = bsl_r(v1680, splat(v1681.to_bits()), v1477);
									v1684 = orr_r(v1474, v1680);
									v1685 = bic_r(v1507, v1684);
									v1686 = bic_r(v1685, v111);
									v1687 = any(&v1686);
									if v1687 {
										v1700 = sub_r(R([vdupq_n_u32(0); 2]), add_r(v1505, splat((1i64 as i32) as u32)));
										v1702 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = gather_u32((0u64.wrapping_add((v25 as u64))) as *const u32, v1473.0[r], v1686.0[r]); r += 1; } R(_o) };
										v1703 = v1700;
										v1707 = ld_u64((0u64.wrapping_add((v26 as u64))) as *const u8, ix_on(v1686, v1703), 8);
										v1710 = ((lo::<2, 4>(v1707)));
										v1711 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vfmaq_f32_bits(v1702.0[r], v1710.0[r], v1683.0[r]); r += 1; } R(_o) };
										v1712 = bsl_r(v1686, v1711, v1683);
										v1716 = ((lo::<2, 4>(shr64(v1707, (32u64 as u32) % 64))));
										v1717 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vfmaq_f32_bits(v1702.0[r], v1716.0[r], v1682.0[r]); r += 1; } R(_o) };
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
			{ let (v, ix, km): (R<2>, R<2>, R<2>) = (v1469, v1724, v112); for r in 0..2 { scatter_u32((0u64.wrapping_add((v27 as u64))) as *mut u32, ix.0[r], v.0[r], km.0[r]); } }
			v1729 = add_r(v1724, splat(1u32 as u32));
			{ let (v, ix, km): (R<2>, R<2>, R<2>) = (v1470, v1729, v112); for r in 0..2 { scatter_u32((0u64.wrapping_add((v27 as u64))) as *mut u32, ix.0[r], v.0[r], km.0[r]); } }
			return;
		} else {
			return;
		}
	} else {
		return;
	}
}

/// `packBucketsKernel`'s chunk of some lanes.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn if5edfb64ac82cc2c(cx: Cx, k: R<2>) {
	let (fp, cx) = (cx.fp, &cx);
	let mut v3: R<2>;
	let mut v4: u64;
	let mut v5: u64;
	let mut v6: u64;
	let mut v7: u64;
	let mut v8: u32;
	let mut v13: R<2>;
	let mut v15: u32;
	let mut v17: u32;
	let mut v19: u32;
	let mut v22: u32;
	let mut v26: u32;
	let mut v31: u32;
	let mut v36: u32;
	let mut v50: R<2>;
	let mut v52: R<2>;
	let mut v53: R<2>;
	let mut v54: R<2>;
	let mut v55: bool;
	let mut v40: u32;
	let mut v45: u32;
	let mut v57: R<2>;
	let mut v58: R<2>;
	let mut v61: R<2>;
	let mut v62: u32;
	let mut v63: R<2>;
	let mut v64: R<2>;
	let mut v78: R<2>;
	let mut v65: R<2>;
	let mut v66: R<2>;
	let mut v67: R<2>;
	let mut v71: R<2>;
	let mut v72: R<2>;
	let mut v73: R<2>;
	let mut v74: R<2>;
	let mut v75: R<2>;
	let mut v76: bool;
	let mut v82: R<2>;
	let mut v84: R<2>;
	let mut v88: R<2>;
	let mut v90: R<2>;
	let mut v91: R<2>;
	let mut v93: R<2>;
	let mut v99: R<2>;
	let mut v102: R<2>;
	let mut v104: u32;
	'b5: {
		v3 = k;
		v4 = (*cx.argv.add(0) as u64);
		v5 = (*cx.argv.add(1) as *const u64).read_unaligned();
		v6 = (*cx.argv.add(2) as *const u64).read_unaligned();
		v7 = (*cx.argv.add(3) as *const u64).read_unaligned();
		v8 = (*cx.argv.add(4) as *const u32).read_unaligned();
		v13 = R([vdupq_n_u32(0); 2]);
		v15 = (((v4 as u64)) as *const u32).read_unaligned();
		v17 = (((v4.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
		v19 = (((v4.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
		if ((v7 != 0)) {
			v22 = (if (0u32 as usize) < 3 { cx.l.group[(0u32 as usize)] } else { 0 }) as u32;
			v26 = (((v7.wrapping_add((((v8 as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			if ((v22 >= v26)) {
				return;
			} else {
				v31 = (if (1u32 as usize) < 3 { cx.l.group[(1u32 as usize)] } else { 0 }) as u32;
				v36 = (((v7.wrapping_add((((v8.wrapping_add(1u32) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
				if ((v31 >= v36)) {
					return;
				} else {
					v40 = (if (2u32 as usize) < 3 { cx.l.group[(2u32 as usize)] } else { 0 }) as u32;
					v45 = (((v7.wrapping_add((((v8.wrapping_add(2u32) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
					if ((v40 >= v45)) {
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
	v50 = iota(cx.lid0.wrapping_add(cx.l.group[0].wrapping_mul(cx.l.block[0])));
	v52 = cge_r(v50, splat(v19 as u32));
	v53 = and_r(v3, v52);
	v54 = bic_r(v3, v53);
	v55 = any(&v54);
	if v55 {
		'b15: {
			v57 = mul_r(splat(32u32 as u32), v50);
			v58 = bsl_r(v54, { let w0 = words2(v57); let w1 = words2(splat(v17 as u32)); regs2({ let mut _o = [0u32; 8]; let mut j = 0usize; while j < 8 { _o[j] = ((((w0[j] as u32)).checked_div(((w1[j] as u32))).unwrap_or(0)) as u32); j += 1; } _o }) }, R([vdupq_n_u32(0); 2]));
			if v55 {
				(v61, v62, v63, v64) = (v54, 0u32, v13, splat(0u32 as u32));
				'l14: loop {
					'b20: {
						v65 = add_r(v58, splat(v62 as u32));
						v66 = cge_r(v65, splat(v15 as u32));
						v67 = mul_r(v65, splat(v17 as u32));
						v71 = orr_r(v66, cge_r(v67, add_r(v57, splat(32u32 as u32))));
						v72 = and_r(v61, v71);
						v73 = orr_r(v63, v72);
						v74 = bic_r(v61, v73);
						v75 = bic_r(v74, v53);
						v76 = any(&v75);
						if v76 {
							v82 = v67;
							v84 = sub_r(v82, v57);
							v88 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = gather_u32((0u64.wrapping_add((v5 as u64))) as *const u32, v65.0[r], v75.0[r]); r += 1; } R(_o) };
							v90 = ({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vcgeq_s32(vreinterpretq_s32_u32(v84.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r])); r += 1; } R(_o) });
							v91 = bic_r(v75, v90);
							v93 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(v88.0[r], vreinterpretq_s32_u32(vandq_u32(v84.0[r], vdupq_n_u32(31)))); r += 1; } R(_o) };
							v99 = bsl_r(v75, orr_r(v64, bsl_r(v91, ({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(v88.0[r], vnegq_s32(vreinterpretq_s32_u32(vandq_u32(sub_r(R([vdupq_n_u32(0); 2]), v84).0[r], vdupq_n_u32(31))))); r += 1; } R(_o) }), v93)), v64);
							v102 = v99;
							break 'b20;
						} else {
							v102 = v64;
							break 'b20;
						}
					}
					if v76 {
						v104 = v62.wrapping_add(1u32);
						if v76 {
							if ((v104 < 34u32)) {
								(v61, v62, v63, v64) = (v75, v104, v73, v102);
								continue 'l14;
							} else {
								v78 = v102;
								break 'b15;
							}
						} else {
							v78 = v102;
							break 'b15;
						}
					} else {
						v78 = v102;
						break 'b15;
					}
				}
			} else {
				v78 = splat(0u32 as u32);
				break 'b15;
			}
		}
		if v55 {
			{ let v: R<2> = v78; for r in 0..2 { store_masked_u32(((0u64.wrapping_add((v6 as u64)).wrapping_add((cx.lid0.wrapping_add(cx.l.group[0].wrapping_mul(cx.l.block[0])) as u64).wrapping_mul(4))) as *mut u32).add(4 * r), v.0[r], v54.0[r]); } }
			return;
		} else {
			return;
		}
	} else {
		return;
	}
}

/// `rootWeightsBatchKernel`'s region 0 (Start) of a chunk of every lane: the region it runs next.
#[inline(never)]
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn if5f86bc595b3d0ba(cx: Cx, st: *mut u8) -> u32 {
	let (fp, cx) = (cx.fp, &cx);
	let mut v1: R<2>;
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
	let mut v58: R<2>;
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
	let mut v86: R<2>;
	let mut v88: R<2>;
	let mut v89: R<2>;
	let mut v90: R<2>;
	let mut v91: R<2>;
	let mut v92: R<2>;
	let mut v93: bool;
	let mut v106: u32;
	let mut v108: R<2>;
	let mut v109: R<2>;
	let mut v110: bool;
	let mut v95: R<2>;
	let mut v96: R<2>;
	let mut v97: R<2>;
	let mut v115: R<4>;
	let mut v117: R<2>;
	let mut v119: R<2>;
	let mut v121: R<2>;
	let mut v123: R<2>;
	let mut v125: R<2>;
	let mut v127: R<2>;
	let mut v99: R<2>;
	let mut v100: bool;
	let mut v130: R<2>;
	let mut v134: R<2>;
	let mut v138: R<2>;
	let mut v139: bool;
	let mut v142: R<2>;
	let mut v146: R<2>;
	let mut v147: bool;
	let mut v150: R<2>;
	let mut v155: R<2>;
	let mut v156: bool;
	'b5: {
		v1 = R([vdupq_n_u32(u32::MAX); 2]);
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
					v106 = (((v67.wrapping_add((((v81.wrapping_add(1u32) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
					v108 = clt_r(v89, splat(v106 as u32));
					v109 = and_r(v88, v108);
					v110 = any(&v109);
					if v110 {
						v115 = add64(splat64(v76 as u64), mul64(cat_w(v89, R([vdupq_n_u32(0); 2])), splat64(12u64 as u64)));
						v117 = ld_u32((0u64.wrapping_add((v76 as u64)).wrapping_add(0u64)) as *const u8, ix_on(v109, v89), 12);
						v119 = bsl_r(v109, add_r(v90, v117), v90);
						v121 = ld_u32((0u64.wrapping_add((v76 as u64)).wrapping_add(4u64)) as *const u8, ix_on(v109, v89), 12);
						v123 = bsl_r(v109, add_r(v91, v121), v91);
						v125 = ld_u32((0u64.wrapping_add((v76 as u64)).wrapping_add(8u64)) as *const u8, ix_on(v109, v89), 12);
						v127 = bsl_r(v109, add_r(v92, v125), v92);
						if v110 {
							v130 = add_r(v89, splat(v59 as u32));
							(v88, v89, v90, v91, v92) = (v109, v130, v119, v123, v127);
							continue 'l12;
						} else {
							(v95, v96, v97) = (v119, v123, v127);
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
				v100 = any(&v99);
				if v100 {
					{ let mut b = bits(&v99); if b != 0 { let a = [(v79.wrapping_add(0u64) as u64); 8]; let xs = words2(v95);  while b != 0 { let j = b.trailing_zeros() as usize; b &= b - 1; let _ = AtomicU32::from_ptr(a[j] as *mut u32).fetch_add((xs[j] as u32), Relaxed); } } }
					break 'b22;
				} else {
					break 'b22;
				}
			}
			'b25: {
				v138 = cne_r(v96, splat((0i64 as i32) as u32));
				v139 = any(&v138);
				if v139 {
					{ let mut b = bits(&v138); if b != 0 { let a = [(v79.wrapping_add(4u64) as u64); 8]; let xs = words2(v96);  while b != 0 { let j = b.trailing_zeros() as usize; b &= b - 1; let _ = AtomicU32::from_ptr(a[j] as *mut u32).fetch_add((xs[j] as u32), Relaxed); } } }
					break 'b25;
				} else {
					break 'b25;
				}
			}
			'b28: {
				v146 = cne_r(v97, splat((0i64 as i32) as u32));
				v147 = any(&v146);
				if v147 {
					{ let mut b = bits(&v146); if b != 0 { let a = [(v79.wrapping_add(8u64) as u64); 8]; let xs = words2(v97);  while b != 0 { let j = b.trailing_zeros() as usize; b &= b - 1; let _ = AtomicU32::from_ptr(a[j] as *mut u32).fetch_add((xs[j] as u32), Relaxed); } } }
					break 'b28;
				} else {
					break 'b28;
				}
			}
			(st.add(64) as *mut u64).write_unaligned(v79);
			return 1;
		}
	}
}

/// `fixupBucketsBatchKernel`'s chunk of some lanes.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn if7f0161ed01a6c9d(cx: Cx, k: R<2>) {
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
	let mut v12: u32;
	let mut v26: u32;
	let mut v28: u32;
	let mut v30: u32;
	let mut v32: u32;
	let mut v33: bool;
	let mut v35: u32;
	let mut v39: u32;
	let mut v44: u32;
	let mut v49: u32;
	let mut v63: R<2>;
	let mut v64: u32;
	let mut v53: u32;
	let mut v58: u32;
	let mut v70: u32;
	let mut v71: u32;
	let mut v72: u32;
	let mut v76: u32;
	let mut v74: u32;
	let mut v77: u32;
	let mut v81: u64;
	let mut v82: u64;
	let mut v83: u64;
	let mut v85: u32;
	let mut v90: u32;
	let mut v96: u32;
	let mut v102: u32;
	let mut v104: R<2>;
	let mut v105: R<2>;
	let mut v106: R<2>;
	let mut v107: bool;
	let mut v109: u32;
	let mut v113: u64;
	let mut v114: u64;
	let mut v116: u64;
	let mut v120: u64;
	let mut v121: u64;
	let mut v122: u64;
	let mut v123: u64;
	let mut v124: R<2>;
	let mut v125: R<2>;
	let mut v127: R<2>;
	let mut v130: u32;
	let mut v132: u64;
	let mut v134: u16;
	let mut v135: u32;
	let mut v137: u16;
	let mut v138: u32;
	let mut v140: R<2>;
	let mut v141: R<2>;
	let mut v142: bool;
	let mut v150: R<4>;
	let mut v157: u64;
	let mut v158: u64;
	let mut v159: R<2>;
	let mut v160: i32;
	let mut v161: i32;
	let mut v164: u64;
	let mut v165: R<4>;
	let mut v166: R<2>;
	let mut v167: i32;
	let mut v168: i32;
	let mut v171: u64;
	let mut v172: R<4>;
	let mut v173: R<2>;
	let mut v174: i32;
	let mut v175: i32;
	let mut v180: u32;
	let mut v181: R<2>;
	let mut v185: R<2>;
	let mut v188: R<2>;
	let mut v189: R<2>;
	let mut v190: R<2>;
	let mut v191: R<2>;
	let mut v192: bool;
	let mut v194: R<4>;
	let mut v196: R<2>;
	let mut v201: R<4>;
	let mut v202: R<2>;
	let mut v204: R<2>;
	let mut v205: R<2>;
	let mut v206: bool;
	let mut v212: u64;
	let mut v215: R<4>;
	let mut v216: R<4>;
	let mut v217: R<2>;
	let mut v218: R<2>;
	let mut v221: R<4>;
	let mut v222: R<4>;
	let mut v223: R<2>;
	let mut v224: R<2>;
	let mut v227: R<4>;
	let mut v228: R<2>;
	let mut v229: R<2>;
	let mut v234: u32;
	'b5: {
		v1 = k;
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
		v12 = (*cx.argv.add(10) as *const u32).read_unaligned();
		v26 = (((v2 as u64)) as *const u32).read_unaligned();
		v28 = (((v2.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
		v30 = (((v2.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
		v32 = (((v2.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
		v33 = (v11 != 0);
		if v33 {
			v35 = (if (0u32 as usize) < 3 { cx.l.group[(0u32 as usize)] } else { 0 }) as u32;
			v39 = (((v11.wrapping_add((((v12 as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			if ((v35 >= v39)) {
				return;
			} else {
				v44 = (if (1u32 as usize) < 3 { cx.l.group[(1u32 as usize)] } else { 0 }) as u32;
				v49 = (((v11.wrapping_add((((v12.wrapping_add(1u32) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
				if ((v44 >= v49)) {
					return;
				} else {
					v53 = (if (2u32 as usize) < 3 { cx.l.group[(2u32 as usize)] } else { 0 }) as u32;
					v58 = (((v11.wrapping_add((((v12.wrapping_add(2u32) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
					if ((v53 >= v58)) {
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
		v63 = iota(cx.lid0.wrapping_add(cx.l.group[0].wrapping_mul(cx.l.block[0])));
		v64 = (if (1u32 as usize) < 3 { cx.l.group[(1u32 as usize)] } else { 0 }) as u32;
		if v33 {
			v70 = (((v11.wrapping_add((((v12.wrapping_add(1u32) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v71 = (if (1u32 as usize) < 3 { cx.l.block[(1u32 as usize)] } else { 1 }) as u32;
			v72 = v70.wrapping_mul(v71);
			v76 = v72;
			break 'b12;
		} else {
			v74 = (if (1u32 as usize) < 3 { cx.l.groups[(1u32 as usize)].wrapping_mul(cx.l.block[(1u32 as usize)]) } else { 1 }) as u32;
			v76 = v74;
			break 'b12;
		}
	}
	v77 = (if (2u32 as usize) < 3 { cx.l.group[(2u32 as usize)] } else { 0 }) as u32;
	if ((v77 >= v26)) {
		return;
	} else {
		v81 = (v77 as u64);
		v82 = v81.wrapping_mul(28u64);
		v83 = v4.wrapping_add(v82);
		v85 = (((v83.wrapping_add(24u64) as u64)) as *const u32).read_unaligned();
		if ((v85 != 0u32)) {
			return;
		} else {
			v90 = (((v83.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
			if ((v90 == 0u32)) {
				return;
			} else {
				v96 = (((v7.wrapping_add(v81.wrapping_mul(4u64)) as u64)) as *const u32).read_unaligned();
				if ((v96 == 0u32)) {
					return;
				} else {
					v102 = (((v3.wrapping_add(v82).wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
					v104 = cge_r(v63, splat(v102 as u32));
					v105 = and_r(v1, v104);
					v106 = bic_r(v1, v105);
					v107 = any(&v106);
					if v107 {
						v109 = v77.wrapping_mul(v30);
						v113 = v8.wrapping_add((((v109.wrapping_mul(v28) as u64)).wrapping_mul(12u64)));
						v114 = (v109 as u64);
						v116 = v9.wrapping_add(v114.wrapping_mul(12u64));
						v120 = v10.wrapping_add((((v109.wrapping_mul(v32) as u64)).wrapping_mul(4u64)));
						v121 = v114.wrapping_mul(2u64);
						v122 = v5.wrapping_add(v121);
						v123 = v6.wrapping_add(v121);
						v124 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(v63.0[r], vdupq_n_s32(-(((5u32 as u32) % 32) as i32))); r += 1; } R(_o) };
						v125 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(v124.0[r], vdupq_n_s32(-(((5u32 as u32) % 32) as i32))); r += 1; } R(_o) };
						v127 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(splat(1u32 as u32).0[r], vreinterpretq_s32_u32(vandq_u32(and_r(v124, splat(31u32 as u32)).0[r], vdupq_n_u32(31)))); r += 1; } R(_o) };
						if v107 {
							if ((v64 < v96)) {
								v130 = v64;
								'l27: loop {
									'b30: {
										v132 = ((v130 as u64)).wrapping_mul(2u64);
										v134 = (((v122.wrapping_add(v132) as u64)) as *const u16).read_unaligned();
										v135 = (v134 as u32);
										v137 = (((v123.wrapping_add(v132) as u64)) as *const u16).read_unaligned();
										v138 = (v137 as u32);
										v140 = ceq_r(v63, splat(0u32 as u32));
										v141 = and_r(v106, v140);
										v142 = any(&v141);
										if v142 {
											v150 = fla((fp as u64).wrapping_add(14848), 12);
											cpy(at((fp as u64).wrapping_add(14848), iota(0), 12), [(v116.wrapping_add((((v134 as u64)).wrapping_mul(12u64))) as u64); 8], &v141, 12);
											v157 = v116.wrapping_add((((v137 as u64)).wrapping_mul(12u64)));
											v158 = v157.wrapping_add(0u64);
											v159 = ld_u32(((fp as u64).wrapping_add(14848)) as *const u8, iota(0), 12);
											v160 = (((fp as u64).wrapping_add(14848).wrapping_add(first(&v141) as u64 * 12)) as *const i32).read_unaligned();
											v161 = (((v158 as u64)) as *const i32).read_unaligned();
											(((v158 as u64)) as *mut i32).write_unaligned(v161.wrapping_sub(v160));
											v164 = v157.wrapping_add(4u64);
											v165 = fla((fp as u64).wrapping_add(14852), 12);
											v166 = ld_u32(((fp as u64).wrapping_add(14852)) as *const u8, iota(0), 12);
											v167 = (((fp as u64).wrapping_add(14852).wrapping_add(first(&v141) as u64 * 12)) as *const i32).read_unaligned();
											v168 = (((v164 as u64)) as *const i32).read_unaligned();
											(((v164 as u64)) as *mut i32).write_unaligned(v168.wrapping_sub(v167));
											v171 = v157.wrapping_add(8u64);
											v172 = fla((fp as u64).wrapping_add(14856), 12);
											v173 = ld_u32(((fp as u64).wrapping_add(14856)) as *const u8, iota(0), 12);
											v174 = (((fp as u64).wrapping_add(14856).wrapping_add(first(&v141) as u64 * 12)) as *const i32).read_unaligned();
											v175 = (((v171 as u64)) as *const i32).read_unaligned();
											(((v171 as u64)) as *mut i32).write_unaligned(v175.wrapping_sub(v174));
											break 'b30;
										} else {
											break 'b30;
										}
									}
									'b35: {
										v180 = v135.wrapping_mul(v32);
										v181 = add_r(splat(v180 as u32), v125);
										v185 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = gather_u32((0u64.wrapping_add((v120 as u64))) as *const u32, v181.0[r], v106.0[r]); r += 1; } R(_o) };
										v188 = ceq_r(and_r(v185, v127), splat(0u32 as u32));
										v189 = and_r(v106, v188);
										v190 = bic_r(v106, v189);
										v191 = bic_r(v190, v105);
										v192 = any(&v191);
										if v192 {
											v194 = fla((fp as u64).wrapping_add(14848), 12);
											v196 = add_r(splat(v135.wrapping_mul(v102) as u32), v63);
											cpy(at((fp as u64).wrapping_add(14848), iota(0), 12), at(0u64.wrapping_add((v113 as u64)), v196, 12), &v191, 12);
											v201 = fla((fp as u64).wrapping_add(14856), 12);
											v202 = ld_u32(((fp as u64).wrapping_add(14856)) as *const u8, iota(0), 12);
											v204 = cne_r(v202, splat((0i64 as i32) as u32));
											v205 = and_r(v191, v204);
											v206 = any(&v205);
											if v206 {
												v212 = v113.wrapping_add((((v138.wrapping_mul(v102) as u64)).wrapping_mul(12u64)));
												v215 = add64(splat64(v212 as u64), mul64(cat_w(v63, R([vdupq_n_u32(0); 2])), splat64(12u64 as u64)));
												v216 = add64(v215, splat64(0u64 as u64));
												v217 = ld_u32(((fp as u64).wrapping_add(14848)) as *const u8, iota(0), 12);
												v218 = ld_u32((0u64.wrapping_add((v212 as u64)).wrapping_add(0u64)) as *const u8, ix_on(v205, v63), 12);
												stj_u32(v205, sub_r(v218, v217), |j| ((0u64.wrapping_add((v212 as u64)).wrapping_add(0u64)).wrapping_add(((((cx.lid0.wrapping_add(cx.l.group[0].wrapping_mul(cx.l.block[0])) as u64)) as u32).wrapping_add(j as u32 * 1) as u64) * 12)) as *mut u8);
												v221 = add64(v215, splat64(4u64 as u64));
												v222 = fla((fp as u64).wrapping_add(14852), 12);
												v223 = ld_u32(((fp as u64).wrapping_add(14852)) as *const u8, iota(0), 12);
												v224 = ld_u32((0u64.wrapping_add((v212 as u64)).wrapping_add(4u64)) as *const u8, ix_on(v205, v63), 12);
												stj_u32(v205, sub_r(v224, v223), |j| ((0u64.wrapping_add((v212 as u64)).wrapping_add(4u64)).wrapping_add(((((cx.lid0.wrapping_add(cx.l.group[0].wrapping_mul(cx.l.block[0])) as u64)) as u32).wrapping_add(j as u32 * 1) as u64) * 12)) as *mut u8);
												v227 = add64(v215, splat64(8u64 as u64));
												v228 = ld_u32(((fp as u64).wrapping_add(14856)) as *const u8, iota(0), 12);
												v229 = ld_u32((0u64.wrapping_add((v212 as u64)).wrapping_add(8u64)) as *const u8, ix_on(v205, v63), 12);
												stj_u32(v205, sub_r(v229, v228), |j| ((0u64.wrapping_add((v212 as u64)).wrapping_add(8u64)).wrapping_add(((((cx.lid0.wrapping_add(cx.l.group[0].wrapping_mul(cx.l.block[0])) as u64)) as u32).wrapping_add(j as u32 * 1) as u64) * 12)) as *mut u8);
												break 'b35;
											} else {
												break 'b35;
											}
										} else {
											break 'b35;
										}
									}
									if v107 {
										v234 = v130.wrapping_add(v76);
										if v107 {
											if ((v234 < v96)) {
												v130 = v234;
												continue 'l27;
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
	}
}

