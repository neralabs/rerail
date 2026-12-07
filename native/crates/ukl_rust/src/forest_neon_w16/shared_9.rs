//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, improper_ctypes_definitions, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use core::arch::aarch64::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::neon::w16::*;
use super::shared::*;

/// `predictValuesForest1LaneKernel`'s chunk of every lane.
pub(super) unsafe fn iba4b40aa082a11d7(cx: Cx) {
	let (fp, cx) = (cx.fp, &cx);
	let mut v22: R<4>;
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
	let mut v35: u64;
	let mut v36: u64;
	let mut v37: u32;
	let mut v43: R<4>;
	let mut v66: bool;
	let mut v68: u32;
	let mut v70: u32;
	let mut v72: u32;
	let mut v74: u32;
	let mut v77: u32;
	let mut v81: u32;
	let mut v86: u32;
	let mut v91: u32;
	let mut v105: u32;
	let mut v106: R<4>;
	let mut v107: u32;
	let mut v108: R<4>;
	let mut v111: u32;
	let mut v113: R<4>;
	let mut v115: u32;
	let mut v116: u32;
	let mut v117: R<4>;
	let mut v119: R<4>;
	let mut v120: R<4>;
	let mut v123: R<4>;
	let mut v124: R<4>;
	let mut v125: bool;
	let mut v95: u32;
	let mut v100: u32;
	let mut v128: R<4>;
	let mut v129: bool;
	let mut v134: R<4>;
	let mut v137: R<4>;
	let mut v141: R<4>;
	let mut v144: R<4>;
	let mut v148: R<4>;
	let mut v151: R<4>;
	let mut v155: R<4>;
	let mut v158: R<4>;
	let mut v162: R<4>;
	let mut v165: R<4>;
	let mut v169: R<4>;
	let mut v172: R<4>;
	let mut v176: R<4>;
	let mut v179: R<4>;
	let mut v183: R<4>;
	let mut v186: R<4>;
	let mut v196: R<4>;
	let mut v199: R<4>;
	let mut v200: R<4>;
	let mut v201: R<4>;
	let mut v202: R<4>;
	let mut v203: bool;
	let mut v206: R<4>;
	let mut v208: R<4>;
	let mut v211: R<4>;
	let mut v213: R<4>;
	let mut v215: R<4>;
	let mut v218: R<4>;
	let mut v221: R<4>;
	let mut v222: R<4>;
	let mut v223: bool;
	let mut v227: R<4>;
	let mut v230: R<4>;
	let mut v233: R<4>;
	let mut v236: R<4>;
	let mut v240: R<4>;
	let mut v241: R<4>;
	let mut v242: R<4>;
	let mut v243: R<4>;
	let mut v244: R<4>;
	let mut v245: R<4>;
	let mut v246: R<4>;
	let mut v247: R<4>;
	let mut v251: R<4>;
	let mut v252: R<4>;
	let mut v256: R<4>;
	let mut v262: R<4>;
	let mut v265: R<4>;
	let mut v333: R<4>;
	let mut v334: R<4>;
	let mut v335: R<4>;
	let mut v336: R<4>;
	let mut v337: R<4>;
	let mut v338: R<4>;
	let mut v339: R<4>;
	let mut v340: R<4>;
	let mut v341: R<4>;
	let mut v342: R<4>;
	let mut v343: R<4>;
	let mut v344: R<4>;
	let mut v345: R<4>;
	let mut v346: R<4>;
	let mut v330: R<4>;
	let mut v331: R<4>;
	let mut v347: bool;
	let mut v269: R<4>;
	let mut v272: R<4>;
	let mut v355: R<4>;
	let mut v357: R<4>;
	let mut v358: R<4>;
	let mut v359: bool;
	let mut v349: R<4>;
	let mut v350: R<4>;
	let mut v351: R<4>;
	let mut v1362: R<4>;
	let mut v1363: R<4>;
	let mut v1364: R<4>;
	let mut v1365: R<4>;
	let mut v1366: R<4>;
	let mut v1367: R<4>;
	let mut v1359: R<4>;
	let mut v1360: R<4>;
	let mut v363: R<8>;
	let mut v365: R<4>;
	let mut v366: R<4>;
	let mut v368: R<8>;
	let mut v370: R<4>;
	let mut v371: R<4>;
	let mut v373: R<8>;
	let mut v375: R<4>;
	let mut v376: R<4>;
	let mut v378: R<8>;
	let mut v380: R<4>;
	let mut v383: R<4>;
	let mut v384: R<4>;
	let mut v385: R<4>;
	let mut v386: R<4>;
	let mut v387: R<4>;
	let mut v388: R<4>;
	let mut v389: R<4>;
	let mut v390: R<4>;
	let mut v391: R<4>;
	let mut v392: R<4>;
	let mut v352: R<4>;
	let mut v353: bool;
	let mut v1368: bool;
	let mut v276: R<4>;
	let mut v279: R<4>;
	let mut v393: bool;
	let mut v1186: R<4>;
	let mut v1187: R<4>;
	let mut v1188: bool;
	let mut v1371: R<4>;
	let mut v1372: R<4>;
	let mut v1373: bool;
	let mut v1603: R<4>;
	let mut v1608: R<4>;
	let mut v406: bool;
	let mut v395: R<4>;
	let mut v396: R<4>;
	let mut v397: R<4>;
	let mut v398: R<4>;
	let mut v399: R<4>;
	let mut v400: R<4>;
	let mut v401: R<4>;
	let mut v402: R<4>;
	let mut v1193: R<4>;
	let mut v1194: R<4>;
	let mut v1195: R<4>;
	let mut v1196: R<4>;
	let mut v1197: R<4>;
	let mut v1198: R<4>;
	let mut v1377: R<8>;
	let mut v1379: R<4>;
	let mut v283: R<4>;
	let mut v286: R<4>;
	let mut v410: R<4>;
	let mut v413: R<4>;
	let mut v403: R<4>;
	let mut v705: R<4>;
	let mut v706: R<4>;
	let mut v707: R<4>;
	let mut v708: R<4>;
	let mut v1199: bool;
	let mut v1395: R<4>;
	let mut v1396: R<4>;
	let mut v415: R<4>;
	let mut v417: R<4>;
	let mut v420: R<4>;
	let mut v421: R<4>;
	let mut v422: bool;
	let mut v709: bool;
	let mut v1202: R<4>;
	let mut v1203: R<4>;
	let mut v1204: bool;
	let mut v1382: R<4>;
	let mut v1383: R<4>;
	let mut v1384: R<4>;
	let mut v1385: R<4>;
	let mut v1386: i32;
	let mut v1397: R<4>;
	let mut v1398: bool;
	let mut v290: R<4>;
	let mut v293: R<4>;
	let mut v425: R<4>;
	let mut v427: R<8>;
	let mut v429: R<8>;
	let mut v430: u64;
	let mut v432: R<8>;
	let mut v433: R<4>;
	let mut v435: R<4>;
	let mut v436: R<4>;
	let mut v437: R<4>;
	let mut v439: R<4>;
	let mut v440: R<4>;
	let mut v441: R<4>;
	let mut v445: R<4>;
	let mut v447: R<4>;
	let mut v448: R<4>;
	let mut v449: R<4>;
	let mut v451: R<4>;
	let mut v452: R<4>;
	let mut v454: R<4>;
	let mut v459: R<4>;
	let mut v460: bool;
	let mut v714: R<4>;
	let mut v717: R<4>;
	let mut v718: R<4>;
	let mut v719: bool;
	let mut v711: R<4>;
	let mut v712: R<4>;
	let mut v1208: R<8>;
	let mut v1210: R<4>;
	let mut v1213: R<4>;
	let mut v1214: i32;
	let mut v1215: R<4>;
	let mut v1216: R<4>;
	let mut v1388: R<4>;
	let mut v1389: R<4>;
	let mut v1390: R<4>;
	let mut v1391: R<4>;
	let mut v1392: R<4>;
	let mut v1393: bool;
	let mut v1558: R<4>;
	let mut v1559: R<4>;
	let mut v1560: f32;
	let mut v1561: R<4>;
	let mut v1562: R<4>;
	let mut v1563: R<4>;
	let mut v1564: R<4>;
	let mut v1565: R<4>;
	let mut v1566: bool;
	let mut v1569: R<4>;
	let mut v1570: R<4>;
	let mut v1571: R<4>;
	let mut v466: R<8>;
	let mut v468: R<4>;
	let mut v469: R<4>;
	let mut v470: R<4>;
	let mut v471: R<4>;
	let mut v476: R<4>;
	let mut v482: R<4>;
	let mut v485: R<4>;
	let mut v723: R<4>;
	let mut v725: R<8>;
	let mut v727: R<8>;
	let mut v728: u64;
	let mut v730: R<8>;
	let mut v731: R<4>;
	let mut v733: R<4>;
	let mut v734: R<4>;
	let mut v735: R<4>;
	let mut v737: R<4>;
	let mut v738: R<4>;
	let mut v739: R<4>;
	let mut v743: R<4>;
	let mut v745: R<4>;
	let mut v746: R<4>;
	let mut v747: R<4>;
	let mut v749: R<4>;
	let mut v750: R<4>;
	let mut v752: R<4>;
	let mut v757: R<4>;
	let mut v758: bool;
	let mut v798: R<4>;
	let mut v799: R<4>;
	let mut v800: R<4>;
	let mut v801: R<4>;
	let mut v1217: bool;
	let mut v1408: R<4>;
	let mut v1410: R<8>;
	let mut v1412: R<8>;
	let mut v1413: u64;
	let mut v1415: R<8>;
	let mut v1416: R<4>;
	let mut v1418: R<4>;
	let mut v1419: R<4>;
	let mut v1420: R<4>;
	let mut v1423: R<4>;
	let mut v1424: R<4>;
	let mut v1579: R<4>;
	let mut v1581: R<4>;
	let mut v1582: R<4>;
	let mut v1586: R<8>;
	let mut v1589: R<4>;
	let mut v1590: R<4>;
	let mut v1591: R<4>;
	let mut v1595: R<4>;
	let mut v1596: R<4>;
	let mut v1597: R<4>;
	let mut v1572: R<4>;
	let mut v1573: R<4>;
	let mut v1574: bool;
	let mut v297: R<4>;
	let mut v300: R<4>;
	let mut v486: R<4>;
	let mut v487: R<4>;
	let mut v488: R<4>;
	let mut v493: R<4>;
	let mut v495: R<4>;
	let mut v497: R<8>;
	let mut v499: R<8>;
	let mut v501: R<8>;
	let mut v502: R<4>;
	let mut v504: R<4>;
	let mut v505: R<4>;
	let mut v506: R<4>;
	let mut v508: R<4>;
	let mut v509: R<4>;
	let mut v510: R<4>;
	let mut v514: R<4>;
	let mut v516: R<4>;
	let mut v517: R<4>;
	let mut v518: R<4>;
	let mut v520: R<4>;
	let mut v521: R<4>;
	let mut v523: R<4>;
	let mut v528: R<4>;
	let mut v529: bool;
	let mut v764: R<8>;
	let mut v766: R<4>;
	let mut v767: R<4>;
	let mut v768: R<4>;
	let mut v769: R<4>;
	let mut v774: R<4>;
	let mut v780: R<4>;
	let mut v783: R<4>;
	let mut v802: bool;
	let mut v1233: u32;
	let mut v1234: bool;
	let mut v1219: R<4>;
	let mut v1220: R<4>;
	let mut v1426: R<4>;
	let mut v1430: R<4>;
	let mut v1435: R<4>;
	let mut v1440: R<4>;
	let mut v1445: R<4>;
	let mut v1449: R<4>;
	let mut v1496: R<4>;
	let mut v1451: R<4>;
	let mut v1455: R<4>;
	let mut v1460: R<4>;
	let mut v1465: R<4>;
	let mut v1470: R<4>;
	let mut v1475: R<4>;
	let mut v1480: R<4>;
	let mut v1485: R<4>;
	let mut v1490: R<4>;
	let mut v1494: R<4>;
	let mut v1600: R<4>;
	let mut v534: R<8>;
	let mut v536: R<4>;
	let mut v537: R<4>;
	let mut v538: R<4>;
	let mut v539: R<4>;
	let mut v544: R<4>;
	let mut v550: R<4>;
	let mut v553: R<4>;
	let mut v784: R<4>;
	let mut v785: R<4>;
	let mut v786: R<4>;
	let mut v791: R<4>;
	let mut v792: R<4>;
	let mut v793: bool;
	let mut v807: R<4>;
	let mut v810: R<4>;
	let mut v811: R<4>;
	let mut v812: bool;
	let mut v804: R<4>;
	let mut v805: R<4>;
	let mut v1238: R<4>;
	let mut v1241: R<4>;
	let mut v1221: R<4>;
	let mut v1223: R<4>;
	let mut v1224: R<4>;
	let mut v1225: f32;
	let mut v1226: R<4>;
	let mut v1227: R<4>;
	let mut v1228: R<4>;
	let mut v1229: R<4>;
	let mut v1230: R<4>;
	let mut v1231: bool;
	let mut v1498: R<4>;
	let mut v1499: R<4>;
	let mut v1500: R<4>;
	let mut v1502: R<4>;
	let mut v1503: bool;
	let mut v1548: i32;
	let mut v304: R<4>;
	let mut v307: R<4>;
	let mut v554: R<4>;
	let mut v555: R<4>;
	let mut v556: R<4>;
	let mut v561: R<4>;
	let mut v563: R<4>;
	let mut v565: R<8>;
	let mut v567: R<8>;
	let mut v569: R<8>;
	let mut v570: R<4>;
	let mut v572: R<4>;
	let mut v573: R<4>;
	let mut v574: R<4>;
	let mut v576: R<4>;
	let mut v577: R<4>;
	let mut v578: R<4>;
	let mut v582: R<4>;
	let mut v584: R<4>;
	let mut v585: R<4>;
	let mut v586: R<4>;
	let mut v588: R<4>;
	let mut v589: R<4>;
	let mut v591: R<4>;
	let mut v596: R<4>;
	let mut v597: bool;
	let mut v795: R<4>;
	let mut v816: R<4>;
	let mut v818: R<8>;
	let mut v820: R<8>;
	let mut v821: u64;
	let mut v823: R<8>;
	let mut v824: R<4>;
	let mut v826: R<4>;
	let mut v827: R<4>;
	let mut v828: R<4>;
	let mut v830: R<4>;
	let mut v831: R<4>;
	let mut v832: R<4>;
	let mut v836: R<4>;
	let mut v838: R<4>;
	let mut v839: R<4>;
	let mut v840: R<4>;
	let mut v842: R<4>;
	let mut v843: R<4>;
	let mut v845: R<4>;
	let mut v850: R<4>;
	let mut v851: bool;
	let mut v891: R<4>;
	let mut v892: R<4>;
	let mut v893: R<4>;
	let mut v894: R<4>;
	let mut v1242: R<4>;
	let mut v1243: R<4>;
	let mut v1244: bool;
	let mut v1326: R<4>;
	let mut v1328: R<4>;
	let mut v1329: R<4>;
	let mut v1333: R<8>;
	let mut v1336: R<4>;
	let mut v1337: R<4>;
	let mut v1338: R<4>;
	let mut v1342: R<4>;
	let mut v1343: R<4>;
	let mut v1344: R<4>;
	let mut v1347: R<4>;
	let mut v1348: R<4>;
	let mut v1506: R<4>;
	let mut v1507: R<4>;
	let mut v1508: R<4>;
	let mut v1510: R<4>;
	let mut v1511: bool;
	let mut v1514: R<4>;
	let mut v602: R<8>;
	let mut v604: R<4>;
	let mut v605: R<4>;
	let mut v606: R<4>;
	let mut v607: R<4>;
	let mut v612: R<4>;
	let mut v618: R<4>;
	let mut v621: R<4>;
	let mut v857: R<8>;
	let mut v859: R<4>;
	let mut v860: R<4>;
	let mut v861: R<4>;
	let mut v862: R<4>;
	let mut v867: R<4>;
	let mut v873: R<4>;
	let mut v876: R<4>;
	let mut v895: bool;
	let mut v1247: R<4>;
	let mut v1249: R<8>;
	let mut v1251: R<8>;
	let mut v1252: u64;
	let mut v1254: R<8>;
	let mut v1255: R<4>;
	let mut v1257: R<4>;
	let mut v1258: R<4>;
	let mut v1259: R<4>;
	let mut v1261: R<4>;
	let mut v1262: R<4>;
	let mut v1263: R<4>;
	let mut v1267: R<4>;
	let mut v1269: R<4>;
	let mut v1270: R<4>;
	let mut v1271: R<4>;
	let mut v1273: R<4>;
	let mut v1274: R<4>;
	let mut v1276: R<4>;
	let mut v1281: R<4>;
	let mut v1282: bool;
	let mut v1349: R<4>;
	let mut v1350: R<4>;
	let mut v1351: bool;
	let mut v1527: R<8>;
	let mut v1529: R<4>;
	let mut v1530: R<4>;
	let mut v1531: R<4>;
	let mut v1532: R<4>;
	let mut v1537: R<4>;
	let mut v1543: R<4>;
	let mut v1515: R<4>;
	let mut v1516: R<4>;
	let mut v1517: R<4>;
	let mut v1522: R<4>;
	let mut v311: R<4>;
	let mut v314: R<4>;
	let mut v622: R<4>;
	let mut v623: R<4>;
	let mut v624: R<4>;
	let mut v629: R<4>;
	let mut v631: R<4>;
	let mut v633: R<8>;
	let mut v635: R<8>;
	let mut v637: R<8>;
	let mut v638: R<4>;
	let mut v640: R<4>;
	let mut v641: R<4>;
	let mut v642: R<4>;
	let mut v644: R<4>;
	let mut v645: R<4>;
	let mut v646: R<4>;
	let mut v650: R<4>;
	let mut v652: R<4>;
	let mut v653: R<4>;
	let mut v654: R<4>;
	let mut v656: R<4>;
	let mut v657: R<4>;
	let mut v659: R<4>;
	let mut v664: R<4>;
	let mut v665: bool;
	let mut v877: R<4>;
	let mut v878: R<4>;
	let mut v879: R<4>;
	let mut v884: R<4>;
	let mut v885: R<4>;
	let mut v886: bool;
	let mut v900: R<4>;
	let mut v903: R<4>;
	let mut v904: R<4>;
	let mut v905: bool;
	let mut v897: R<4>;
	let mut v898: R<4>;
	let mut v1288: R<8>;
	let mut v1290: R<4>;
	let mut v1291: R<4>;
	let mut v1292: R<4>;
	let mut v1293: R<4>;
	let mut v1298: R<4>;
	let mut v1304: R<4>;
	let mut v1307: R<4>;
	let mut v1354: R<4>;
	let mut v317: R<4>;
	let mut v320: R<4>;
	let mut v323: R<4>;
	let mut v326: R<4>;
	let mut v670: R<8>;
	let mut v672: R<4>;
	let mut v673: R<4>;
	let mut v674: R<4>;
	let mut v675: R<4>;
	let mut v680: R<4>;
	let mut v686: R<4>;
	let mut v689: R<4>;
	let mut v888: R<4>;
	let mut v909: R<4>;
	let mut v911: R<8>;
	let mut v913: R<8>;
	let mut v914: u64;
	let mut v916: R<8>;
	let mut v917: R<4>;
	let mut v919: R<4>;
	let mut v920: R<4>;
	let mut v921: R<4>;
	let mut v923: R<4>;
	let mut v924: R<4>;
	let mut v925: R<4>;
	let mut v929: R<4>;
	let mut v931: R<4>;
	let mut v932: R<4>;
	let mut v933: R<4>;
	let mut v935: R<4>;
	let mut v936: R<4>;
	let mut v938: R<4>;
	let mut v943: R<4>;
	let mut v944: bool;
	let mut v984: R<4>;
	let mut v985: R<4>;
	let mut v986: R<4>;
	let mut v987: R<4>;
	let mut v1308: R<4>;
	let mut v1309: R<4>;
	let mut v1310: R<4>;
	let mut v1315: R<4>;
	let mut v1316: R<4>;
	let mut v1317: bool;
	let mut v690: R<4>;
	let mut v691: R<4>;
	let mut v692: R<4>;
	let mut v697: R<4>;
	let mut v698: R<4>;
	let mut v699: bool;
	let mut v950: R<8>;
	let mut v952: R<4>;
	let mut v953: R<4>;
	let mut v954: R<4>;
	let mut v955: R<4>;
	let mut v960: R<4>;
	let mut v966: R<4>;
	let mut v969: R<4>;
	let mut v988: bool;
	let mut v1320: i32;
	let mut v702: R<4>;
	let mut v970: R<4>;
	let mut v971: R<4>;
	let mut v972: R<4>;
	let mut v977: R<4>;
	let mut v978: R<4>;
	let mut v979: bool;
	let mut v1010: R<4>;
	let mut v1013: R<4>;
	let mut v1014: R<4>;
	let mut v1015: bool;
	let mut v990: R<4>;
	let mut v991: R<4>;
	let mut v981: R<4>;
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
	let mut v992: R<4>;
	let mut v994: R<4>;
	let mut v996: R<4>;
	let mut v999: R<4>;
	let mut v1000: R<4>;
	let mut v1001: f32;
	let mut v1002: R<4>;
	let mut v1003: R<4>;
	let mut v1004: R<4>;
	let mut v1005: R<4>;
	let mut v1006: R<4>;
	let mut v1007: R<4>;
	let mut v1008: bool;
	let mut v1060: R<8>;
	let mut v1062: R<4>;
	let mut v1063: R<4>;
	let mut v1064: R<4>;
	let mut v1065: R<4>;
	let mut v1070: R<4>;
	let mut v1076: R<4>;
	let mut v1079: R<4>;
	let mut v1095: R<4>;
	let mut v1097: R<4>;
	let mut v1099: R<4>;
	let mut v1101: R<4>;
	let mut v1104: R<4>;
	let mut v1108: R<8>;
	let mut v1111: R<4>;
	let mut v1115: R<8>;
	let mut v1118: R<4>;
	let mut v1122: R<8>;
	let mut v1125: R<4>;
	let mut v1129: R<8>;
	let mut v1132: R<4>;
	let mut v1133: R<4>;
	let mut v1134: R<4>;
	let mut v1138: R<4>;
	let mut v1139: R<4>;
	let mut v1140: R<4>;
	let mut v1143: R<4>;
	let mut v1144: R<4>;
	let mut v1145: R<4>;
	let mut v1149: R<4>;
	let mut v1150: R<4>;
	let mut v1151: R<4>;
	let mut v1154: R<4>;
	let mut v1155: R<4>;
	let mut v1156: R<4>;
	let mut v1160: R<4>;
	let mut v1161: R<4>;
	let mut v1162: R<4>;
	let mut v1165: R<4>;
	let mut v1166: R<4>;
	let mut v1167: R<4>;
	let mut v1171: R<4>;
	let mut v1172: R<4>;
	let mut v1173: R<4>;
	let mut v1176: R<4>;
	let mut v1177: R<4>;
	let mut v1080: R<4>;
	let mut v1081: R<4>;
	let mut v1082: R<4>;
	let mut v1087: R<4>;
	let mut v1088: R<4>;
	let mut v1089: bool;
	let mut v1178: R<4>;
	let mut v1179: R<4>;
	let mut v1180: bool;
	let mut v1091: R<4>;
	let mut v1182: R<4>;
	'b5: {
		v22 = R([vdupq_n_u32(u32::MAX); 4]);
		v23 = (*cx.argv.add(0) as u64);
		v24 = (*cx.argv.add(1) as *const u64).read_unaligned();
		v25 = (*cx.argv.add(2) as *const u64).read_unaligned();
		v26 = (*cx.argv.add(3) as *const u64).read_unaligned();
		v27 = (*cx.argv.add(4) as *const u64).read_unaligned();
		v28 = (*cx.argv.add(5) as *const u64).read_unaligned();
		v29 = (*cx.argv.add(6) as *const u64).read_unaligned();
		v30 = (*cx.argv.add(7) as *const u64).read_unaligned();
		v31 = (*cx.argv.add(8) as *const u64).read_unaligned();
		v32 = (*cx.argv.add(9) as *const u64).read_unaligned();
		v33 = (*cx.argv.add(10) as *const u64).read_unaligned();
		v34 = (*cx.argv.add(11) as *const u64).read_unaligned();
		v35 = (*cx.argv.add(12) as *const u64).read_unaligned();
		v36 = (*cx.argv.add(13) as *const u64).read_unaligned();
		v37 = (*cx.argv.add(14) as *const u32).read_unaligned();
		v43 = R([vdupq_n_u32(0); 4]);
		v66 = false;
		v68 = (((v23 as u64)) as *const u32).read_unaligned();
		v70 = (((v23.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
		v72 = (((v23.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
		v74 = (((v23.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
		if ((v36 != 0)) {
			v77 = (if (0u32 as usize) < 3 { cx.l.group[(0u32 as usize)] } else { 0 }) as u32;
			v81 = (((v36.wrapping_add((((v37 as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			if ((v77 >= v81)) {
				return;
			} else {
				v86 = (if (1u32 as usize) < 3 { cx.l.group[(1u32 as usize)] } else { 0 }) as u32;
				v91 = (((v36.wrapping_add((((v37.wrapping_add(1u32) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
				if ((v86 >= v91)) {
					return;
				} else {
					v95 = (if (2u32 as usize) < 3 { cx.l.group[(2u32 as usize)] } else { 0 }) as u32;
					v100 = (((v36.wrapping_add((((v37.wrapping_add(2u32) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
					if ((v95 >= v100)) {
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
	v105 = (if (0u32 as usize) < 3 { cx.l.group[(0u32 as usize)] } else { 0 }) as u32;
	v106 = iota(cx.lid0);
	v107 = (if (0u32 as usize) < 3 { cx.l.block[(0u32 as usize)] } else { 1 }) as u32;
	v108 = and_r(v106, splat(0xffff));
	v111 = v105.wrapping_mul(((((v107 as u16)) as u32)));
	v113 = add_r(splat(v111 as u32), v108);
	v115 = (((v24.wrapping_add(28u64) as u64)) as *const u32).read_unaligned();
	v116 = v68.checked_div(v70).unwrap_or(0);
	v117 = { let w0 = words4(v113); let w1 = words4(splat(v116 as u32)); regs4({ let mut _o = [0u32; 16]; let mut j = 0usize; while j < 16 { _o[j] = ((((w0[j] as u32)).checked_div(((w1[j] as u32))).unwrap_or(0)) as u32); j += 1; } _o }) };
	v119 = sub_r(v113, mul_r(v117, splat(v116 as u32)));
	v120 = cge_r(v113, splat(v68 as u32));
	v123 = orr_r(v120, cge_r(v119, splat(v115 as u32)));
	v124 = bic_r(v22, v123);
	v125 = any(&v124);
	if v125 {
		'b14: {
			v128 = add_r(mul_r(v119, splat(v70 as u32)), v117);
			v129 = (v72 <= 8u32);
			if ((0u32 < v72)) {
				v134 = ifea9fe0be2ea660a(cx, fp.wrapping_add(29184), v124[0], v124[1], v124[2], v124[3], v24.wrapping_add(0u64), v119[0], v119[1], v119[2], v119[3]);
				v137 = v134;
				break 'b14;
			} else {
				v137 = splat(0u32 as u32);
				break 'b14;
			}
		}
		'b17: {
			if ((1u32 < v72)) {
				v141 = ifea9fe0be2ea660a(cx, fp.wrapping_add(29184), v124[0], v124[1], v124[2], v124[3], v24.wrapping_add(32u64), v119[0], v119[1], v119[2], v119[3]);
				v144 = v141;
				break 'b17;
			} else {
				v144 = splat(0u32 as u32);
				break 'b17;
			}
		}
		'b20: {
			if ((2u32 < v72)) {
				v148 = ifea9fe0be2ea660a(cx, fp.wrapping_add(29184), v124[0], v124[1], v124[2], v124[3], v24.wrapping_add(64u64), v119[0], v119[1], v119[2], v119[3]);
				v151 = v148;
				break 'b20;
			} else {
				v151 = splat(0u32 as u32);
				break 'b20;
			}
		}
		'b23: {
			if ((3u32 < v72)) {
				v155 = ifea9fe0be2ea660a(cx, fp.wrapping_add(29184), v124[0], v124[1], v124[2], v124[3], v24.wrapping_add(96u64), v119[0], v119[1], v119[2], v119[3]);
				v158 = v155;
				break 'b23;
			} else {
				v158 = splat(0u32 as u32);
				break 'b23;
			}
		}
		'b26: {
			if ((4u32 < v72)) {
				v162 = ifea9fe0be2ea660a(cx, fp.wrapping_add(29184), v124[0], v124[1], v124[2], v124[3], v24.wrapping_add(128u64), v119[0], v119[1], v119[2], v119[3]);
				v165 = v162;
				break 'b26;
			} else {
				v165 = splat(0u32 as u32);
				break 'b26;
			}
		}
		'b29: {
			if ((5u32 < v72)) {
				v169 = ifea9fe0be2ea660a(cx, fp.wrapping_add(29184), v124[0], v124[1], v124[2], v124[3], v24.wrapping_add(160u64), v119[0], v119[1], v119[2], v119[3]);
				v172 = v169;
				break 'b29;
			} else {
				v172 = splat(0u32 as u32);
				break 'b29;
			}
		}
		'b32: {
			if ((6u32 < v72)) {
				v176 = ifea9fe0be2ea660a(cx, fp.wrapping_add(29184), v124[0], v124[1], v124[2], v124[3], v24.wrapping_add(192u64), v119[0], v119[1], v119[2], v119[3]);
				v179 = v176;
				break 'b32;
			} else {
				v179 = splat(0u32 as u32);
				break 'b32;
			}
		}
		'b35: {
			if ((7u32 < v72)) {
				v183 = ifea9fe0be2ea660a(cx, fp.wrapping_add(29184), v124[0], v124[1], v124[2], v124[3], v24.wrapping_add(224u64), v119[0], v119[1], v119[2], v119[3]);
				v186 = v183;
				break 'b35;
			} else {
				v186 = splat(0u32 as u32);
				break 'b35;
			}
		}
		'b38: {
			if v129 {
				v196 = bsl_r(v124, clt_r(orr_r(orr_r(orr_r(orr_r(orr_r(orr_r(orr_r(v137, v144), v151), v158), v165), v172), v179), v186), splat(256u32 as u32)), splat(if v129 { u32::MAX } else { 0 }));
				v199 = v196;
				break 'b38;
			} else {
				v199 = splat(if v129 { u32::MAX } else { 0 });
				break 'b38;
			}
		}
		'b41: {
			v200 = v199;
			v201 = and_r(v124, v200);
			v202 = bic_r(v124, v200);
			v203 = any(&v201);
			if v203 {
				v206 = orr_r(v137, ({ let mut _o = [Z; 4]; let mut r = 0usize; while r < 4 { _o[r] = vshlq_u32(v144.0[r], vdupq_n_s32((((8u32 as u32) % 32) as i32))); r += 1; } R(_o) }));
				v208 = orr_r(v206, ({ let mut _o = [Z; 4]; let mut r = 0usize; while r < 4 { _o[r] = vshlq_u32(v151.0[r], vdupq_n_s32((((16u32 as u32) % 32) as i32))); r += 1; } R(_o) }));
				v211 = bsl_r(v201, orr_r(v208, ({ let mut _o = [Z; 4]; let mut r = 0usize; while r < 4 { _o[r] = vshlq_u32(v158.0[r], vdupq_n_s32((((24u32 as u32) % 32) as i32))); r += 1; } R(_o) })), splat(0u32 as u32));
				v213 = orr_r(v165, ({ let mut _o = [Z; 4]; let mut r = 0usize; while r < 4 { _o[r] = vshlq_u32(v172.0[r], vdupq_n_s32((((8u32 as u32) % 32) as i32))); r += 1; } R(_o) }));
				v215 = orr_r(v213, ({ let mut _o = [Z; 4]; let mut r = 0usize; while r < 4 { _o[r] = vshlq_u32(v179.0[r], vdupq_n_s32((((16u32 as u32) % 32) as i32))); r += 1; } R(_o) }));
				v218 = bsl_r(v201, orr_r(v215, ({ let mut _o = [Z; 4]; let mut r = 0usize; while r < 4 { _o[r] = vshlq_u32(v186.0[r], vdupq_n_s32((((24u32 as u32) % 32) as i32))); r += 1; } R(_o) })), splat(0u32 as u32));
				(v221, v222) = (v211, v218);
				break 'b41;
			} else {
				(v221, v222) = (splat(0u32 as u32), splat(0u32 as u32));
				break 'b41;
			}
		}
		'b46: {
			v223 = any(&v202);
			if v223 {
				v227 = bsl_r(v202, orr_r(v137, ({ let mut _o = [Z; 4]; let mut r = 0usize; while r < 4 { _o[r] = vshlq_u32(v144.0[r], vdupq_n_s32((((16u32 as u32) % 32) as i32))); r += 1; } R(_o) })), splat(0u32 as u32));
				v230 = bsl_r(v202, orr_r(v151, ({ let mut _o = [Z; 4]; let mut r = 0usize; while r < 4 { _o[r] = vshlq_u32(v158.0[r], vdupq_n_s32((((16u32 as u32) % 32) as i32))); r += 1; } R(_o) })), splat(0u32 as u32));
				v233 = bsl_r(v202, orr_r(v165, ({ let mut _o = [Z; 4]; let mut r = 0usize; while r < 4 { _o[r] = vshlq_u32(v172.0[r], vdupq_n_s32((((16u32 as u32) % 32) as i32))); r += 1; } R(_o) })), splat(0u32 as u32));
				v236 = bsl_r(v202, orr_r(v179, ({ let mut _o = [Z; 4]; let mut r = 0usize; while r < 4 { _o[r] = vshlq_u32(v186.0[r], vdupq_n_s32((((16u32 as u32) % 32) as i32))); r += 1; } R(_o) })), splat(0u32 as u32));
				if ((!v129)) {
					'b51: {
						if ((8u32 < v72)) {
							v262 = ifea9fe0be2ea660a(cx, fp.wrapping_add(29184), v202[0], v202[1], v202[2], v202[3], v24.wrapping_add(256u64), v119[0], v119[1], v119[2], v119[3]);
							v265 = v262;
							break 'b51;
						} else {
							v265 = splat(0u32 as u32);
							break 'b51;
						}
					}
					'b60: {
						if ((9u32 < v72)) {
							v269 = ifea9fe0be2ea660a(cx, fp.wrapping_add(29184), v202[0], v202[1], v202[2], v202[3], v24.wrapping_add(288u64), v119[0], v119[1], v119[2], v119[3]);
							v272 = v269;
							break 'b60;
						} else {
							v272 = splat(0u32 as u32);
							break 'b60;
						}
					}
					'b75: {
						if ((10u32 < v72)) {
							v276 = ifea9fe0be2ea660a(cx, fp.wrapping_add(29184), v202[0], v202[1], v202[2], v202[3], v24.wrapping_add(320u64), v119[0], v119[1], v119[2], v119[3]);
							v279 = v276;
							break 'b75;
						} else {
							v279 = splat(0u32 as u32);
							break 'b75;
						}
					}
					'b90: {
						if ((11u32 < v72)) {
							v283 = ifea9fe0be2ea660a(cx, fp.wrapping_add(29184), v202[0], v202[1], v202[2], v202[3], v24.wrapping_add(352u64), v119[0], v119[1], v119[2], v119[3]);
							v286 = v283;
							break 'b90;
						} else {
							v286 = splat(0u32 as u32);
							break 'b90;
						}
					}
					'b109: {
						if ((12u32 < v72)) {
							v290 = ifea9fe0be2ea660a(cx, fp.wrapping_add(29184), v202[0], v202[1], v202[2], v202[3], v24.wrapping_add(384u64), v119[0], v119[1], v119[2], v119[3]);
							v293 = v290;
							break 'b109;
						} else {
							v293 = splat(0u32 as u32);
							break 'b109;
						}
					}
					'b134: {
						if ((13u32 < v72)) {
							v297 = ifea9fe0be2ea660a(cx, fp.wrapping_add(29184), v202[0], v202[1], v202[2], v202[3], v24.wrapping_add(416u64), v119[0], v119[1], v119[2], v119[3]);
							v300 = v297;
							break 'b134;
						} else {
							v300 = splat(0u32 as u32);
							break 'b134;
						}
					}
					'b161: {
						if ((14u32 < v72)) {
							v304 = ifea9fe0be2ea660a(cx, fp.wrapping_add(29184), v202[0], v202[1], v202[2], v202[3], v24.wrapping_add(448u64), v119[0], v119[1], v119[2], v119[3]);
							v307 = v304;
							break 'b161;
						} else {
							v307 = splat(0u32 as u32);
							break 'b161;
						}
					}
					'b185: {
						if ((15u32 < v72)) {
							v311 = ifea9fe0be2ea660a(cx, fp.wrapping_add(29184), v202[0], v202[1], v202[2], v202[3], v24.wrapping_add(480u64), v119[0], v119[1], v119[2], v119[3]);
							v314 = v311;
							break 'b185;
						} else {
							v314 = splat(0u32 as u32);
							break 'b185;
						}
					}
					v317 = bsl_r(v202, orr_r(v265, ({ let mut _o = [Z; 4]; let mut r = 0usize; while r < 4 { _o[r] = vshlq_u32(v272.0[r], vdupq_n_s32((((16u32 as u32) % 32) as i32))); r += 1; } R(_o) })), splat(0u32 as u32));
					v320 = bsl_r(v202, orr_r(v279, ({ let mut _o = [Z; 4]; let mut r = 0usize; while r < 4 { _o[r] = vshlq_u32(v286.0[r], vdupq_n_s32((((16u32 as u32) % 32) as i32))); r += 1; } R(_o) })), splat(0u32 as u32));
					v323 = bsl_r(v202, orr_r(v293, ({ let mut _o = [Z; 4]; let mut r = 0usize; while r < 4 { _o[r] = vshlq_u32(v300.0[r], vdupq_n_s32((((16u32 as u32) % 32) as i32))); r += 1; } R(_o) })), splat(0u32 as u32));
					v326 = bsl_r(v202, orr_r(v307, ({ let mut _o = [Z; 4]; let mut r = 0usize; while r < 4 { _o[r] = vshlq_u32(v314.0[r], vdupq_n_s32((((16u32 as u32) % 32) as i32))); r += 1; } R(_o) })), splat(0u32 as u32));
					(v240, v241, v242, v243, v244, v245, v246, v247) = (v227, v230, v233, v236, v317, v320, v323, v326);
					break 'b46;
				} else {
					(v240, v241, v242, v243, v244, v245, v246, v247) = (v227, v230, v233, v236, splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32));
					break 'b46;
				}
			} else {
				(v240, v241, v242, v243, v244, v245, v246, v247) = (splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32));
				break 'b46;
			}
		}
		'b53: {
			v251 = ld_u32((0u64.wrapping_add((v31 as u64))) as *const u8, ix_on(v124, v117), 4);
			v252 = add_r(v117, splat(1u32 as u32));
			v256 = ld_u32((0u64.wrapping_add((v31 as u64))) as *const u8, ix_on(v124, v252), 4);
			if v203 {
				(v333, v334, v335, v336, v337, v338, v339, v340, v341, v342, v343, v344, v345, v346) = (v201, v251, v43, splat(if v66 { u32::MAX } else { 0 }), splat(if v66 { u32::MAX } else { 0 }), splat(if v66 { u32::MAX } else { 0 }), splat(if v66 { u32::MAX } else { 0 }), splat(if v66 { u32::MAX } else { 0 }), splat(if v66 { u32::MAX } else { 0 }), splat(if v66 { u32::MAX } else { 0 }), splat(if v66 { u32::MAX } else { 0 }), splat(f32::from_bits(0u32).to_bits()), splat(f32::from_bits(0u32).to_bits()), splat(if false { u32::MAX } else { 0 }));
				'l52: loop {
					'b63: {
						v347 = any(&v333);
						if v347 {
							v355 = add_r(v334, splat(4u32 as u32));
							v357 = cle_r(v355, v256);
							v358 = and_r(v333, v357);
							v359 = any(&v358);
							if v359 {
								v363 = mul64(cat_w(v334, R([vdupq_n_u32(0); 4])), splat64(4u64 as u64));
								v365 = ld_u32((0u64.wrapping_add((v32 as u64))) as *const u8, ix_on(v358, v334), 4);
								v366 = add_r(v334, splat(1u32 as u32));
								v368 = mul64(cat_w(v366, R([vdupq_n_u32(0); 4])), splat64(4u64 as u64));
								v370 = ld_u32((0u64.wrapping_add((v32 as u64))) as *const u8, ix_on(v358, v366), 4);
								v371 = add_r(v334, splat(2u32 as u32));
								v373 = mul64(cat_w(v371, R([vdupq_n_u32(0); 4])), splat64(4u64 as u64));
								v375 = ld_u32((0u64.wrapping_add((v32 as u64))) as *const u8, ix_on(v358, v371), 4);
								v376 = add_r(v334, splat(3u32 as u32));
								v378 = mul64(cat_w(v376, R([vdupq_n_u32(0); 4])), splat64(4u64 as u64));
								v380 = ld_u32((0u64.wrapping_add((v32 as u64))) as *const u8, ix_on(v358, v376), 4);
								(v383, v384, v385, v386, v387, v388, v389, v390, v391, v392) = (v358, splat(0u32 as u32), v365, v370, v375, v380, v336, v337, v338, v339);
								'l68: loop {
									'b86: {
										v393 = any(&v383);
										if v393 {
											'b91: {
												v406 = (words4(clt_r(v384, splat(v74 as u32)))[first(&v383) & 15] != 0);
												if v406 {
													v410 = bsl_r(v383, ({ let mut _o = [Z; 4]; let mut r = 0usize; while r < 4 { _o[r] = vcgeq_s32(vreinterpretq_s32_u32(v385.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r])); r += 1; } R(_o) }), splat(if v406 { u32::MAX } else { 0 }));
													v413 = v410;
													break 'b91;
												} else {
													v413 = splat(if v406 { u32::MAX } else { 0 });
													break 'b91;
												}
											}
											v415 = and_r(v413, ({ let mut _o = [Z; 4]; let mut r = 0usize; while r < 4 { _o[r] = vcgeq_s32(vreinterpretq_s32_u32(v386.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r])); r += 1; } R(_o) }));
											v417 = and_r(v415, ({ let mut _o = [Z; 4]; let mut r = 0usize; while r < 4 { _o[r] = vcgeq_s32(vreinterpretq_s32_u32(v387.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r])); r += 1; } R(_o) }));
											v420 = and_r(v417, ({ let mut _o = [Z; 4]; let mut r = 0usize; while r < 4 { _o[r] = vcgeq_s32(vreinterpretq_s32_u32(v388.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r])); r += 1; } R(_o) }));
											v421 = and_r(v383, v420);
											v422 = any(&v421);
											if v422 {
												'b123: {
													v425 = mul_r(v385, splat(2u32 as u32));
													v427 = mul64(cat_w(v425, R([vdupq_n_u32(0); 4])), splat64(8u64 as u64));
													v429 = ld_u64((0u64.wrapping_add((v29 as u64))) as *const u8, ix_on(v421, v425), 8);
													v430 = v29.wrapping_add(8u64);
													v432 = ld_u64((0u64.wrapping_add((v430 as u64))) as *const u8, ix_on(v421, v425), 8);
													v433 = lo::<4, 8>(v429);
													v435 = lo::<4, 8>(shr64(v429, (32u64 as u32) % 64));
													v436 = and_r(v433, splat(65535u32 as u32));
													v437 = { let mut _o = [Z; 4]; let mut r = 0usize; while r < 4 { _o[r] = vshlq_u32(v433.0[r], vdupq_n_s32(-(((24u32 as u32) % 32) as i32))); r += 1; } R(_o) };
													v439 = clt_r(v436, splat(4u32 as u32));
													v440 = bic_r(v421, v439);
													v441 = bsl_r(v440, v222, v221);
													v445 = and_r(({ let mut _o = [Z; 4]; let mut r = 0usize; while r < 4 { _o[r] = vshlq_u32(v441.0[r], vnegq_s32(vreinterpretq_s32_u32(vandq_u32(({ let mut _o = [Z; 4]; let mut r = 0usize; while r < 4 { _o[r] = vshlq_u32(and_r(v436, splat(3u32 as u32)).0[r], vdupq_n_s32((((3u32 as u32) % 32) as i32))); r += 1; } R(_o) }).0[r], vdupq_n_u32(31))))); r += 1; } R(_o) }), splat(255u32 as u32));
													v447 = clt_r(v437, splat(2u32 as u32));
													v448 = and_r(v421, v447);
													v449 = bic_r(v421, v447);
													v451 = ceq_r(v437, splat(1u32 as u32));
													v452 = bic_r(v448, v451);
													v454 = and_r(clt_r(v445, v435), splat(1));
													v459 = bsl_r(v448, cne_r(bsl_r(v452, and_r(ceq_r(v445, v435), splat(1)), v454), R([vdupq_n_u32(0); 4])), v389);
													v460 = any(&v449);
													if v460 {
														v466 = add64(splat64(v30 as u64), mul64(cat_w(mul_r(v435, splat(16u32 as u32)), R([vdupq_n_u32(0); 4])), splat64(4u64 as u64)));
														v468 = and_r(v445, splat(0xffff));
														v469 = clt_r(v468, splat(512u32 as u32));
														v470 = v469;
														v471 = and_r(v449, v470);
														v476 = lda_u32(add64(v466, mul64(cat_w(({ let mut _o = [Z; 4]; let mut r = 0usize; while r < 4 { _o[r] = vshlq_u32(v468.0[r], vdupq_n_s32(-(((5u32 as u32) % 32) as i32))); r += 1; } R(_o) }), R([vdupq_n_u32(0); 4])), splat64(4u64 as u64))), v471);
														v482 = bsl_r(v449, and_r(v469, cne_r(and_r(({ let mut _o = [Z; 4]; let mut r = 0usize; while r < 4 { _o[r] = vshlq_u32(v476.0[r], vnegq_s32(vreinterpretq_s32_u32(vandq_u32(and_r(v468, splat(31u32 as u32)).0[r], vdupq_n_u32(31))))); r += 1; } R(_o) }), splat(1u32 as u32)), splat(0u32 as u32))), v459);
														v485 = v482;
														break 'b123;
													} else {
														v485 = v459;
														break 'b123;
													}
												}
												'b148: {
													v486 = v485;
													v487 = bic_r(v421, v486);
													v488 = lo::<4, 8>(v432);
													v493 = bsl_r(v421, bsl_r(v487, (lo::<4, 8>(shr64(v432, (32u64 as u32) % 64))), v488), v385);
													v495 = mul_r(v386, splat(2u32 as u32));
													v497 = mul64(cat_w(v495, R([vdupq_n_u32(0); 4])), splat64(8u64 as u64));
													v499 = ld_u64((0u64.wrapping_add((v29 as u64))) as *const u8, ix_on(v421, v495), 8);
													v501 = ld_u64((0u64.wrapping_add((v430 as u64))) as *const u8, ix_on(v421, v495), 8);
													v502 = lo::<4, 8>(v499);
													v504 = lo::<4, 8>(shr64(v499, (32u64 as u32) % 64));
													v505 = and_r(v502, splat(65535u32 as u32));
													v506 = { let mut _o = [Z; 4]; let mut r = 0usize; while r < 4 { _o[r] = vshlq_u32(v502.0[r], vdupq_n_s32(-(((24u32 as u32) % 32) as i32))); r += 1; } R(_o) };
													v508 = clt_r(v505, splat(4u32 as u32));
													v509 = bic_r(v421, v508);
													v510 = bsl_r(v509, v222, v221);
													v514 = and_r(({ let mut _o = [Z; 4]; let mut r = 0usize; while r < 4 { _o[r] = vshlq_u32(v510.0[r], vnegq_s32(vreinterpretq_s32_u32(vandq_u32(({ let mut _o = [Z; 4]; let mut r = 0usize; while r < 4 { _o[r] = vshlq_u32(and_r(v505, splat(3u32 as u32)).0[r], vdupq_n_s32((((3u32 as u32) % 32) as i32))); r += 1; } R(_o) }).0[r], vdupq_n_u32(31))))); r += 1; } R(_o) }), splat(255u32 as u32));
													v516 = clt_r(v506, splat(2u32 as u32));
													v517 = and_r(v421, v516);
													v518 = bic_r(v421, v516);
													v520 = ceq_r(v506, splat(1u32 as u32));
													v521 = bic_r(v517, v520);
													v523 = and_r(clt_r(v514, v504), splat(1));
													v528 = bsl_r(v517, cne_r(bsl_r(v521, and_r(ceq_r(v514, v504), splat(1)), v523), R([vdupq_n_u32(0); 4])), v390);
													v529 = any(&v518);
													if v529 {
														v534 = add64(splat64(v30 as u64), mul64(cat_w(mul_r(v504, splat(16u32 as u32)), R([vdupq_n_u32(0); 4])), splat64(4u64 as u64)));
														v536 = and_r(v514, splat(0xffff));
														v537 = clt_r(v536, splat(512u32 as u32));
														v538 = v537;
														v539 = and_r(v518, v538);
														v544 = lda_u32(add64(v534, mul64(cat_w(({ let mut _o = [Z; 4]; let mut r = 0usize; while r < 4 { _o[r] = vshlq_u32(v536.0[r], vdupq_n_s32(-(((5u32 as u32) % 32) as i32))); r += 1; } R(_o) }), R([vdupq_n_u32(0); 4])), splat64(4u64 as u64))), v539);
														v550 = bsl_r(v518, and_r(v537, cne_r(and_r(({ let mut _o = [Z; 4]; let mut r = 0usize; while r < 4 { _o[r] = vshlq_u32(v544.0[r], vnegq_s32(vreinterpretq_s32_u32(vandq_u32(and_r(v536, splat(31u32 as u32)).0[r], vdupq_n_u32(31))))); r += 1; } R(_o) }), splat(1u32 as u32)), splat(0u32 as u32))), v528);
														v553 = v550;
														break 'b148;
													} else {
														v553 = v528;
														break 'b148;
													}
												}
												'b177: {
													v554 = v553;
													v555 = bic_r(v421, v554);
													v556 = lo::<4, 8>(v501);
													v561 = bsl_r(v421, bsl_r(v555, (lo::<4, 8>(shr64(v501, (32u64 as u32) % 64))), v556), v386);
													v563 = mul_r(v387, splat(2u32 as u32));
													v565 = mul64(cat_w(v563, R([vdupq_n_u32(0); 4])), splat64(8u64 as u64));
													v567 = ld_u64((0u64.wrapping_add((v29 as u64))) as *const u8, ix_on(v421, v563), 8);
													v569 = ld_u64((0u64.wrapping_add((v430 as u64))) as *const u8, ix_on(v421, v563), 8);
													v570 = lo::<4, 8>(v567);
													v572 = lo::<4, 8>(shr64(v567, (32u64 as u32) % 64));
													v573 = and_r(v570, splat(65535u32 as u32));
													v574 = { let mut _o = [Z; 4]; let mut r = 0usize; while r < 4 { _o[r] = vshlq_u32(v570.0[r], vdupq_n_s32(-(((24u32 as u32) % 32) as i32))); r += 1; } R(_o) };
													v576 = clt_r(v573, splat(4u32 as u32));
													v577 = bic_r(v421, v576);
													v578 = bsl_r(v577, v222, v221);
													v582 = and_r(({ let mut _o = [Z; 4]; let mut r = 0usize; while r < 4 { _o[r] = vshlq_u32(v578.0[r], vnegq_s32(vreinterpretq_s32_u32(vandq_u32(({ let mut _o = [Z; 4]; let mut r = 0usize; while r < 4 { _o[r] = vshlq_u32(and_r(v573, splat(3u32 as u32)).0[r], vdupq_n_s32((((3u32 as u32) % 32) as i32))); r += 1; } R(_o) }).0[r], vdupq_n_u32(31))))); r += 1; } R(_o) }), splat(255u32 as u32));
													v584 = clt_r(v574, splat(2u32 as u32));
													v585 = and_r(v421, v584);
													v586 = bic_r(v421, v584);
													v588 = ceq_r(v574, splat(1u32 as u32));
													v589 = bic_r(v585, v588);
													v591 = and_r(clt_r(v582, v572), splat(1));
													v596 = bsl_r(v585, cne_r(bsl_r(v589, and_r(ceq_r(v582, v572), splat(1)), v591), R([vdupq_n_u32(0); 4])), v391);
													v597 = any(&v586);
													if v597 {
														v602 = add64(splat64(v30 as u64), mul64(cat_w(mul_r(v572, splat(16u32 as u32)), R([vdupq_n_u32(0); 4])), splat64(4u64 as u64)));
														v604 = and_r(v582, splat(0xffff));
														v605 = clt_r(v604, splat(512u32 as u32));
														v606 = v605;
														v607 = and_r(v586, v606);
														v612 = lda_u32(add64(v602, mul64(cat_w(({ let mut _o = [Z; 4]; let mut r = 0usize; while r < 4 { _o[r] = vshlq_u32(v604.0[r], vdupq_n_s32(-(((5u32 as u32) % 32) as i32))); r += 1; } R(_o) }), R([vdupq_n_u32(0); 4])), splat64(4u64 as u64))), v607);
														v618 = bsl_r(v586, and_r(v605, cne_r(and_r(({ let mut _o = [Z; 4]; let mut r = 0usize; while r < 4 { _o[r] = vshlq_u32(v612.0[r], vnegq_s32(vreinterpretq_s32_u32(vandq_u32(and_r(v604, splat(31u32 as u32)).0[r], vdupq_n_u32(31))))); r += 1; } R(_o) }), splat(1u32 as u32)), splat(0u32 as u32))), v596);
														v621 = v618;
														break 'b177;
													} else {
														v621 = v596;
														break 'b177;
													}
												}
												'b194: {
													v622 = v621;
													v623 = bic_r(v421, v622);
													v624 = lo::<4, 8>(v569);
													v629 = bsl_r(v421, bsl_r(v623, (lo::<4, 8>(shr64(v569, (32u64 as u32) % 64))), v624), v387);
													v631 = mul_r(v388, splat(2u32 as u32));
													v633 = mul64(cat_w(v631, R([vdupq_n_u32(0); 4])), splat64(8u64 as u64));
													v635 = ld_u64((0u64.wrapping_add((v29 as u64))) as *const u8, ix_on(v421, v631), 8);
													v637 = ld_u64((0u64.wrapping_add((v430 as u64))) as *const u8, ix_on(v421, v631), 8);
													v638 = lo::<4, 8>(v635);
													v640 = lo::<4, 8>(shr64(v635, (32u64 as u32) % 64));
													v641 = and_r(v638, splat(65535u32 as u32));
													v642 = { let mut _o = [Z; 4]; let mut r = 0usize; while r < 4 { _o[r] = vshlq_u32(v638.0[r], vdupq_n_s32(-(((24u32 as u32) % 32) as i32))); r += 1; } R(_o) };
													v644 = clt_r(v641, splat(4u32 as u32));
													v645 = bic_r(v421, v644);
													v646 = bsl_r(v645, v222, v221);
													v650 = and_r(({ let mut _o = [Z; 4]; let mut r = 0usize; while r < 4 { _o[r] = vshlq_u32(v646.0[r], vnegq_s32(vreinterpretq_s32_u32(vandq_u32(({ let mut _o = [Z; 4]; let mut r = 0usize; while r < 4 { _o[r] = vshlq_u32(and_r(v641, splat(3u32 as u32)).0[r], vdupq_n_s32((((3u32 as u32) % 32) as i32))); r += 1; } R(_o) }).0[r], vdupq_n_u32(31))))); r += 1; } R(_o) }), splat(255u32 as u32));
													v652 = clt_r(v642, splat(2u32 as u32));
													v653 = and_r(v421, v652);
													v654 = bic_r(v421, v652);
													v656 = ceq_r(v642, splat(1u32 as u32));
													v657 = bic_r(v653, v656);
													v659 = and_r(clt_r(v650, v640), splat(1));
													v664 = bsl_r(v653, cne_r(bsl_r(v657, and_r(ceq_r(v650, v640), splat(1)), v659), R([vdupq_n_u32(0); 4])), v392);
													v665 = any(&v654);
													if v665 {
														v670 = add64(splat64(v30 as u64), mul64(cat_w(mul_r(v640, splat(16u32 as u32)), R([vdupq_n_u32(0); 4])), splat64(4u64 as u64)));
														v672 = and_r(v650, splat(0xffff));
														v673 = clt_r(v672, splat(512u32 as u32));
														v674 = v673;
														v675 = and_r(v654, v674);
														v680 = lda_u32(add64(v670, mul64(cat_w(({ let mut _o = [Z; 4]; let mut r = 0usize; while r < 4 { _o[r] = vshlq_u32(v672.0[r], vdupq_n_s32(-(((5u32 as u32) % 32) as i32))); r += 1; } R(_o) }), R([vdupq_n_u32(0); 4])), splat64(4u64 as u64))), v675);
														v686 = bsl_r(v654, and_r(v673, cne_r(and_r(({ let mut _o = [Z; 4]; let mut r = 0usize; while r < 4 { _o[r] = vshlq_u32(v680.0[r], vnegq_s32(vreinterpretq_s32_u32(vandq_u32(and_r(v672, splat(31u32 as u32)).0[r], vdupq_n_u32(31))))); r += 1; } R(_o) }), splat(1u32 as u32)), splat(0u32 as u32))), v664);
														v689 = v686;
														break 'b194;
													} else {
														v689 = v664;
														break 'b194;
													}
												}
												v690 = v689;
												v691 = bic_r(v421, v690);
												v692 = lo::<4, 8>(v637);
												v697 = bsl_r(v421, bsl_r(v691, (lo::<4, 8>(shr64(v637, (32u64 as u32) % 64))), v692), v388);
												v698 = bic_r(v421, v123);
												v699 = any(&v698);
												if v699 {
													v702 = bsl_r(v698, add_r(v384, splat(1u32 as u32)), v384);
													(v383, v384, v385, v386, v387, v388, v389, v390, v391, v392) = (v698, v702, v493, v561, v629, v697, v485, v553, v621, v689);
													continue 'l68;
												} else {
													(v395, v396, v397, v398, v399, v400, v401, v402) = (v493, v561, v629, v697, v485, v553, v621, v689);
													break 'b86;
												}
											} else {
												(v395, v396, v397, v398, v399, v400, v401, v402) = (v385, v386, v387, v388, v389, v390, v391, v392);
												break 'b86;
											}
										} else {
											(v395, v396, v397, v398, v399, v400, v401, v402) = (v385, v386, v387, v388, v389, v390, v391, v392);
											break 'b86;
										}
									}
									v403 = bic_r(v358, v123);
									(v705, v706, v707, v708) = (v403, v384, v395, v340);
									'l92: loop {
										'b114: {
											v709 = any(&v705);
											if v709 {
												v714 = clt_r(v706, splat(v74 as u32));
												v717 = and_r(v714, ({ let mut _o = [Z; 4]; let mut r = 0usize; while r < 4 { _o[r] = vcgeq_s32(vreinterpretq_s32_u32(v707.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r])); r += 1; } R(_o) }));
												v718 = and_r(v705, v717);
												v719 = any(&v718);
												if v719 {
													'b137: {
														v723 = mul_r(v707, splat(2u32 as u32));
														v725 = mul64(cat_w(v723, R([vdupq_n_u32(0); 4])), splat64(8u64 as u64));
														v727 = ld_u64((0u64.wrapping_add((v29 as u64))) as *const u8, ix_on(v718, v723), 8);
														v728 = v29.wrapping_add(8u64);
														v730 = ld_u64((0u64.wrapping_add((v728 as u64))) as *const u8, ix_on(v718, v723), 8);
														v731 = lo::<4, 8>(v727);
														v733 = lo::<4, 8>(shr64(v727, (32u64 as u32) % 64));
														v734 = and_r(v731, splat(65535u32 as u32));
														v735 = { let mut _o = [Z; 4]; let mut r = 0usize; while r < 4 { _o[r] = vshlq_u32(v731.0[r], vdupq_n_s32(-(((24u32 as u32) % 32) as i32))); r += 1; } R(_o) };
														v737 = clt_r(v734, splat(4u32 as u32));
														v738 = bic_r(v718, v737);
														v739 = bsl_r(v738, v222, v221);
														v743 = and_r(({ let mut _o = [Z; 4]; let mut r = 0usize; while r < 4 { _o[r] = vshlq_u32(v739.0[r], vnegq_s32(vreinterpretq_s32_u32(vandq_u32(({ let mut _o = [Z; 4]; let mut r = 0usize; while r < 4 { _o[r] = vshlq_u32(and_r(v734, splat(3u32 as u32)).0[r], vdupq_n_s32((((3u32 as u32) % 32) as i32))); r += 1; } R(_o) }).0[r], vdupq_n_u32(31))))); r += 1; } R(_o) }), splat(255u32 as u32));
														v745 = clt_r(v735, splat(2u32 as u32));
														v746 = and_r(v718, v745);
														v747 = bic_r(v718, v745);
														v749 = ceq_r(v735, splat(1u32 as u32));
														v750 = bic_r(v746, v749);
														v752 = and_r(clt_r(v743, v733), splat(1));
														v757 = bsl_r(v746, cne_r(bsl_r(v750, and_r(ceq_r(v743, v733), splat(1)), v752), R([vdupq_n_u32(0); 4])), v708);
														v758 = any(&v747);
														if v758 {
															v764 = add64(splat64(v30 as u64), mul64(cat_w(mul_r(v733, splat(16u32 as u32)), R([vdupq_n_u32(0); 4])), splat64(4u64 as u64)));
															v766 = and_r(v743, splat(0xffff));
															v767 = clt_r(v766, splat(512u32 as u32));
															v768 = v767;
															v769 = and_r(v747, v768);
															v774 = lda_u32(add64(v764, mul64(cat_w(({ let mut _o = [Z; 4]; let mut r = 0usize; while r < 4 { _o[r] = vshlq_u32(v766.0[r], vdupq_n_s32(-(((5u32 as u32) % 32) as i32))); r += 1; } R(_o) }), R([vdupq_n_u32(0); 4])), splat64(4u64 as u64))), v769);
															v780 = bsl_r(v747, and_r(v767, cne_r(and_r(({ let mut _o = [Z; 4]; let mut r = 0usize; while r < 4 { _o[r] = vshlq_u32(v774.0[r], vnegq_s32(vreinterpretq_s32_u32(vandq_u32(and_r(v766, splat(31u32 as u32)).0[r], vdupq_n_u32(31))))); r += 1; } R(_o) }), splat(1u32 as u32)), splat(0u32 as u32))), v757);
															v783 = v780;
															break 'b137;
														} else {
															v783 = v757;
															break 'b137;
														}
													}
													v784 = v783;
													v785 = bic_r(v718, v784);
													v786 = lo::<4, 8>(v730);
													v791 = bsl_r(v718, bsl_r(v785, (lo::<4, 8>(shr64(v730, (32u64 as u32) % 64))), v786), v707);
													v792 = bic_r(v718, v123);
													v793 = any(&v792);
													if v793 {
														v795 = add_r(v706, splat(1u32 as u32));
														(v705, v706, v707, v708) = (v792, v795, v791, v783);
														continue 'l92;
													} else {
														(v711, v712) = (v791, v783);
														break 'b114;
													}
												} else {
													(v711, v712) = (v707, v708);
													break 'b114;
												}
											} else {
												(v711, v712) = (v707, v708);
												break 'b114;
											}
										}
										(v798, v799, v800, v801) = (v403, v384, v396, v341);
										'l126: loop {
											'b153: {
												v802 = any(&v798);
												if v802 {
													v807 = clt_r(v799, splat(v74 as u32));
													v810 = and_r(v807, ({ let mut _o = [Z; 4]; let mut r = 0usize; while r < 4 { _o[r] = vcgeq_s32(vreinterpretq_s32_u32(v800.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r])); r += 1; } R(_o) }));
													v811 = and_r(v798, v810);
													v812 = any(&v811);
													if v812 {
														'b178: {
															v816 = mul_r(v800, splat(2u32 as u32));
															v818 = mul64(cat_w(v816, R([vdupq_n_u32(0); 4])), splat64(8u64 as u64));
															v820 = ld_u64((0u64.wrapping_add((v29 as u64))) as *const u8, ix_on(v811, v816), 8);
															v821 = v29.wrapping_add(8u64);
															v823 = ld_u64((0u64.wrapping_add((v821 as u64))) as *const u8, ix_on(v811, v816), 8);
															v824 = lo::<4, 8>(v820);
															v826 = lo::<4, 8>(shr64(v820, (32u64 as u32) % 64));
															v827 = and_r(v824, splat(65535u32 as u32));
															v828 = { let mut _o = [Z; 4]; let mut r = 0usize; while r < 4 { _o[r] = vshlq_u32(v824.0[r], vdupq_n_s32(-(((24u32 as u32) % 32) as i32))); r += 1; } R(_o) };
															v830 = clt_r(v827, splat(4u32 as u32));
															v831 = bic_r(v811, v830);
															v832 = bsl_r(v831, v222, v221);
															v836 = and_r(({ let mut _o = [Z; 4]; let mut r = 0usize; while r < 4 { _o[r] = vshlq_u32(v832.0[r], vnegq_s32(vreinterpretq_s32_u32(vandq_u32(({ let mut _o = [Z; 4]; let mut r = 0usize; while r < 4 { _o[r] = vshlq_u32(and_r(v827, splat(3u32 as u32)).0[r], vdupq_n_s32((((3u32 as u32) % 32) as i32))); r += 1; } R(_o) }).0[r], vdupq_n_u32(31))))); r += 1; } R(_o) }), splat(255u32 as u32));
															v838 = clt_r(v828, splat(2u32 as u32));
															v839 = and_r(v811, v838);
															v840 = bic_r(v811, v838);
															v842 = ceq_r(v828, splat(1u32 as u32));
															v843 = bic_r(v839, v842);
															v845 = and_r(clt_r(v836, v826), splat(1));
															v850 = bsl_r(v839, cne_r(bsl_r(v843, and_r(ceq_r(v836, v826), splat(1)), v845), R([vdupq_n_u32(0); 4])), v801);
															v851 = any(&v840);
															if v851 {
																v857 = add64(splat64(v30 as u64), mul64(cat_w(mul_r(v826, splat(16u32 as u32)), R([vdupq_n_u32(0); 4])), splat64(4u64 as u64)));
																v859 = and_r(v836, splat(0xffff));
																v860 = clt_r(v859, splat(512u32 as u32));
																v861 = v860;
																v862 = and_r(v840, v861);
																v867 = lda_u32(add64(v857, mul64(cat_w(({ let mut _o = [Z; 4]; let mut r = 0usize; while r < 4 { _o[r] = vshlq_u32(v859.0[r], vdupq_n_s32(-(((5u32 as u32) % 32) as i32))); r += 1; } R(_o) }), R([vdupq_n_u32(0); 4])), splat64(4u64 as u64))), v862);
																v873 = bsl_r(v840, and_r(v860, cne_r(and_r(({ let mut _o = [Z; 4]; let mut r = 0usize; while r < 4 { _o[r] = vshlq_u32(v867.0[r], vnegq_s32(vreinterpretq_s32_u32(vandq_u32(and_r(v859, splat(31u32 as u32)).0[r], vdupq_n_u32(31))))); r += 1; } R(_o) }), splat(1u32 as u32)), splat(0u32 as u32))), v850);
																v876 = v873;
																break 'b178;
															} else {
																v876 = v850;
																break 'b178;
															}
														}
														v877 = v876;
														v878 = bic_r(v811, v877);
														v879 = lo::<4, 8>(v823);
														v884 = bsl_r(v811, bsl_r(v878, (lo::<4, 8>(shr64(v823, (32u64 as u32) % 64))), v879), v800);
														v885 = bic_r(v811, v123);
														v886 = any(&v885);
														if v886 {
															v888 = add_r(v799, splat(1u32 as u32));
															(v798, v799, v800, v801) = (v885, v888, v884, v876);
															continue 'l126;
														} else {
															(v804, v805) = (v884, v876);
															break 'b153;
														}
													} else {
														(v804, v805) = (v800, v801);
														break 'b153;
													}
												} else {
													(v804, v805) = (v800, v801);
													break 'b153;
												}
											}
											(v891, v892, v893, v894) = (v403, v384, v397, v342);
											'l166: loop {
												'b192: {
													v895 = any(&v891);
													if v895 {
														v900 = clt_r(v892, splat(v74 as u32));
														v903 = and_r(v900, ({ let mut _o = [Z; 4]; let mut r = 0usize; while r < 4 { _o[r] = vcgeq_s32(vreinterpretq_s32_u32(v893.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r])); r += 1; } R(_o) }));
														v904 = and_r(v891, v903);
														v905 = any(&v904);
														if v905 {
															'b202: {
																v909 = mul_r(v893, splat(2u32 as u32));
																v911 = mul64(cat_w(v909, R([vdupq_n_u32(0); 4])), splat64(8u64 as u64));
																v913 = ld_u64((0u64.wrapping_add((v29 as u64))) as *const u8, ix_on(v904, v909), 8);
																v914 = v29.wrapping_add(8u64);
																v916 = ld_u64((0u64.wrapping_add((v914 as u64))) as *const u8, ix_on(v904, v909), 8);
																v917 = lo::<4, 8>(v913);
																v919 = lo::<4, 8>(shr64(v913, (32u64 as u32) % 64));
																v920 = and_r(v917, splat(65535u32 as u32));
																v921 = { let mut _o = [Z; 4]; let mut r = 0usize; while r < 4 { _o[r] = vshlq_u32(v917.0[r], vdupq_n_s32(-(((24u32 as u32) % 32) as i32))); r += 1; } R(_o) };
																v923 = clt_r(v920, splat(4u32 as u32));
																v924 = bic_r(v904, v923);
																v925 = bsl_r(v924, v222, v221);
																v929 = and_r(({ let mut _o = [Z; 4]; let mut r = 0usize; while r < 4 { _o[r] = vshlq_u32(v925.0[r], vnegq_s32(vreinterpretq_s32_u32(vandq_u32(({ let mut _o = [Z; 4]; let mut r = 0usize; while r < 4 { _o[r] = vshlq_u32(and_r(v920, splat(3u32 as u32)).0[r], vdupq_n_s32((((3u32 as u32) % 32) as i32))); r += 1; } R(_o) }).0[r], vdupq_n_u32(31))))); r += 1; } R(_o) }), splat(255u32 as u32));
																v931 = clt_r(v921, splat(2u32 as u32));
																v932 = and_r(v904, v931);
																v933 = bic_r(v904, v931);
																v935 = ceq_r(v921, splat(1u32 as u32));
																v936 = bic_r(v932, v935);
																v938 = and_r(clt_r(v929, v919), splat(1));
																v943 = bsl_r(v932, cne_r(bsl_r(v936, and_r(ceq_r(v929, v919), splat(1)), v938), R([vdupq_n_u32(0); 4])), v894);
																v944 = any(&v933);
																if v944 {
																	v950 = add64(splat64(v30 as u64), mul64(cat_w(mul_r(v919, splat(16u32 as u32)), R([vdupq_n_u32(0); 4])), splat64(4u64 as u64)));
																	v952 = and_r(v929, splat(0xffff));
																	v953 = clt_r(v952, splat(512u32 as u32));
																	v954 = v953;
																	v955 = and_r(v933, v954);
																	v960 = lda_u32(add64(v950, mul64(cat_w(({ let mut _o = [Z; 4]; let mut r = 0usize; while r < 4 { _o[r] = vshlq_u32(v952.0[r], vdupq_n_s32(-(((5u32 as u32) % 32) as i32))); r += 1; } R(_o) }), R([vdupq_n_u32(0); 4])), splat64(4u64 as u64))), v955);
																	v966 = bsl_r(v933, and_r(v953, cne_r(and_r(({ let mut _o = [Z; 4]; let mut r = 0usize; while r < 4 { _o[r] = vshlq_u32(v960.0[r], vnegq_s32(vreinterpretq_s32_u32(vandq_u32(and_r(v952, splat(31u32 as u32)).0[r], vdupq_n_u32(31))))); r += 1; } R(_o) }), splat(1u32 as u32)), splat(0u32 as u32))), v943);
																	v969 = v966;
																	break 'b202;
																} else {
																	v969 = v943;
																	break 'b202;
																}
															}
															v970 = v969;
															v971 = bic_r(v904, v970);
															v972 = lo::<4, 8>(v916);
															v977 = bsl_r(v904, bsl_r(v971, (lo::<4, 8>(shr64(v916, (32u64 as u32) % 64))), v972), v893);
															v978 = bic_r(v904, v123);
															v979 = any(&v978);
															if v979 {
																v981 = add_r(v892, splat(1u32 as u32));
																(v891, v892, v893, v894) = (v978, v981, v977, v969);
																continue 'l166;
															} else {
																(v897, v898) = (v977, v969);
																break 'b192;
															}
														} else {
															(v897, v898) = (v893, v894);
															break 'b192;
														}
													} else {
														(v897, v898) = (v893, v894);
														break 'b192;
													}
												}
												(v984, v985, v986, v987) = (v403, v384, v398, v343);
												'l197: loop {
													'b209: {
														v988 = any(&v984);
														if v988 {
															v1010 = clt_r(v985, splat(v74 as u32));
															v1013 = and_r(v1010, ({ let mut _o = [Z; 4]; let mut r = 0usize; while r < 4 { _o[r] = vcgeq_s32(vreinterpretq_s32_u32(v986.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r])); r += 1; } R(_o) }));
															v1014 = and_r(v984, v1013);
															v1015 = any(&v1014);
															if v1015 {
																'b214: {
																	v1019 = mul_r(v986, splat(2u32 as u32));
																	v1021 = mul64(cat_w(v1019, R([vdupq_n_u32(0); 4])), splat64(8u64 as u64));
																	v1023 = ld_u64((0u64.wrapping_add((v29 as u64))) as *const u8, ix_on(v1014, v1019), 8);
																	v1024 = v29.wrapping_add(8u64);
																	v1026 = ld_u64((0u64.wrapping_add((v1024 as u64))) as *const u8, ix_on(v1014, v1019), 8);
																	v1027 = lo::<4, 8>(v1023);
																	v1029 = lo::<4, 8>(shr64(v1023, (32u64 as u32) % 64));
																	v1030 = and_r(v1027, splat(65535u32 as u32));
																	v1031 = { let mut _o = [Z; 4]; let mut r = 0usize; while r < 4 { _o[r] = vshlq_u32(v1027.0[r], vdupq_n_s32(-(((24u32 as u32) % 32) as i32))); r += 1; } R(_o) };
																	v1033 = clt_r(v1030, splat(4u32 as u32));
																	v1034 = bic_r(v1014, v1033);
																	v1035 = bsl_r(v1034, v222, v221);
																	v1039 = and_r(({ let mut _o = [Z; 4]; let mut r = 0usize; while r < 4 { _o[r] = vshlq_u32(v1035.0[r], vnegq_s32(vreinterpretq_s32_u32(vandq_u32(({ let mut _o = [Z; 4]; let mut r = 0usize; while r < 4 { _o[r] = vshlq_u32(and_r(v1030, splat(3u32 as u32)).0[r], vdupq_n_s32((((3u32 as u32) % 32) as i32))); r += 1; } R(_o) }).0[r], vdupq_n_u32(31))))); r += 1; } R(_o) }), splat(255u32 as u32));
																	v1041 = clt_r(v1031, splat(2u32 as u32));
																	v1042 = and_r(v1014, v1041);
																	v1043 = bic_r(v1014, v1041);
																	v1045 = ceq_r(v1031, splat(1u32 as u32));
																	v1046 = bic_r(v1042, v1045);
																	v1048 = and_r(clt_r(v1039, v1029), splat(1));
																	v1053 = bsl_r(v1042, cne_r(bsl_r(v1046, and_r(ceq_r(v1039, v1029), splat(1)), v1048), R([vdupq_n_u32(0); 4])), v987);
																	v1054 = any(&v1043);
																	if v1054 {
																		v1060 = add64(splat64(v30 as u64), mul64(cat_w(mul_r(v1029, splat(16u32 as u32)), R([vdupq_n_u32(0); 4])), splat64(4u64 as u64)));
																		v1062 = and_r(v1039, splat(0xffff));
																		v1063 = clt_r(v1062, splat(512u32 as u32));
																		v1064 = v1063;
																		v1065 = and_r(v1043, v1064);
																		v1070 = lda_u32(add64(v1060, mul64(cat_w(({ let mut _o = [Z; 4]; let mut r = 0usize; while r < 4 { _o[r] = vshlq_u32(v1062.0[r], vdupq_n_s32(-(((5u32 as u32) % 32) as i32))); r += 1; } R(_o) }), R([vdupq_n_u32(0); 4])), splat64(4u64 as u64))), v1065);
																		v1076 = bsl_r(v1043, and_r(v1063, cne_r(and_r(({ let mut _o = [Z; 4]; let mut r = 0usize; while r < 4 { _o[r] = vshlq_u32(v1070.0[r], vnegq_s32(vreinterpretq_s32_u32(vandq_u32(and_r(v1062, splat(31u32 as u32)).0[r], vdupq_n_u32(31))))); r += 1; } R(_o) }), splat(1u32 as u32)), splat(0u32 as u32))), v1053);
																		v1079 = v1076;
																		break 'b214;
																	} else {
																		v1079 = v1053;
																		break 'b214;
																	}
																}
																v1080 = v1079;
																v1081 = bic_r(v1014, v1080);
																v1082 = lo::<4, 8>(v1026);
																v1087 = bsl_r(v1014, bsl_r(v1081, (lo::<4, 8>(shr64(v1026, (32u64 as u32) % 64))), v1082), v986);
																v1088 = bic_r(v1014, v123);
																v1089 = any(&v1088);
																if v1089 {
																	v1091 = add_r(v985, splat(1u32 as u32));
																	(v984, v985, v986, v987) = (v1088, v1091, v1087, v1079);
																	continue 'l197;
																} else {
																	(v990, v991) = (v1087, v1079);
																	break 'b209;
																}
															} else {
																(v990, v991) = (v986, v987);
																break 'b209;
															}
														} else {
															(v990, v991) = (v986, v987);
															break 'b209;
														}
													}
													'b215: {
														v992 = { let mut _o = [Z; 4]; let mut r = 0usize; while r < 4 { _o[r] = vcgeq_s32(vreinterpretq_s32_u32(v711.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r])); r += 1; } R(_o) };
														v994 = orr_r(v992, ({ let mut _o = [Z; 4]; let mut r = 0usize; while r < 4 { _o[r] = vcgeq_s32(vreinterpretq_s32_u32(v804.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r])); r += 1; } R(_o) }));
														v996 = orr_r(v994, ({ let mut _o = [Z; 4]; let mut r = 0usize; while r < 4 { _o[r] = vcgeq_s32(vreinterpretq_s32_u32(v897.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r])); r += 1; } R(_o) }));
														v999 = orr_r(v996, ({ let mut _o = [Z; 4]; let mut r = 0usize; while r < 4 { _o[r] = vcgeq_s32(vreinterpretq_s32_u32(v990.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r])); r += 1; } R(_o) }));
														v1000 = and_r(v403, v999);
														v1001 = f32::from_bits(2143289344u32 as u32);
														v1002 = bsl_r(v1000, splat(v1001.to_bits()), v344);
														v1003 = bsl_r(v1000, splat(v1001.to_bits()), v345);
														v1004 = bsl_r(v1000, splat(if true { u32::MAX } else { 0 }), v346);
														v1005 = orr_r(v335, v1000);
														v1006 = bic_r(v403, v1005);
														v1007 = bic_r(v1006, v123);
														v1008 = any(&v1007);
														if v1008 {
															v1095 = ld_u32((0u64.wrapping_add((v33 as u64))) as *const u8, ix_on(v1007, v334), 4);
															v1097 = ld_u32((0u64.wrapping_add((v33 as u64))) as *const u8, ix_on(v1007, v366), 4);
															v1099 = ld_u32((0u64.wrapping_add((v33 as u64))) as *const u8, ix_on(v1007, v371), 4);
															v1101 = ld_u32((0u64.wrapping_add((v33 as u64))) as *const u8, ix_on(v1007, v376), 4);
															v1104 = sub_r(R([vdupq_n_u32(0); 4]), add_r(v711, splat((1i64 as i32) as u32)));
															v1108 = ld_u64((0u64.wrapping_add((v34 as u64))) as *const u8, ix_on(v1007, v1104), 8);
															v1111 = sub_r(R([vdupq_n_u32(0); 4]), add_r(v804, splat((1i64 as i32) as u32)));
															v1115 = ld_u64((0u64.wrapping_add((v34 as u64))) as *const u8, ix_on(v1007, v1111), 8);
															v1118 = sub_r(R([vdupq_n_u32(0); 4]), add_r(v897, splat((1i64 as i32) as u32)));
															v1122 = ld_u64((0u64.wrapping_add((v34 as u64))) as *const u8, ix_on(v1007, v1118), 8);
															v1125 = sub_r(R([vdupq_n_u32(0); 4]), add_r(v990, splat((1i64 as i32) as u32)));
															v1129 = ld_u64((0u64.wrapping_add((v34 as u64))) as *const u8, ix_on(v1007, v1125), 8);
															v1132 = ((lo::<4, 8>(v1108)));
															v1133 = { let mut _o = [Z; 4]; let mut r = 0usize; while r < 4 { _o[r] = vfmaq_f32_bits(v1095.0[r], v1132.0[r], v1003.0[r]); r += 1; } R(_o) };
															v1134 = bsl_r(v1007, v1133, v1003);
															v1138 = ((lo::<4, 8>(shr64(v1108, (32u64 as u32) % 64))));
															v1139 = { let mut _o = [Z; 4]; let mut r = 0usize; while r < 4 { _o[r] = vfmaq_f32_bits(v1095.0[r], v1138.0[r], v1002.0[r]); r += 1; } R(_o) };
															v1140 = bsl_r(v1007, v1139, v1002);
															v1143 = ((lo::<4, 8>(v1115)));
															v1144 = { let mut _o = [Z; 4]; let mut r = 0usize; while r < 4 { _o[r] = vfmaq_f32_bits(v1097.0[r], v1143.0[r], v1134.0[r]); r += 1; } R(_o) };
															v1145 = bsl_r(v1007, v1144, v1003);
															v1149 = ((lo::<4, 8>(shr64(v1115, (32u64 as u32) % 64))));
															v1150 = { let mut _o = [Z; 4]; let mut r = 0usize; while r < 4 { _o[r] = vfmaq_f32_bits(v1097.0[r], v1149.0[r], v1140.0[r]); r += 1; } R(_o) };
															v1151 = bsl_r(v1007, v1150, v1002);
															v1154 = ((lo::<4, 8>(v1122)));
															v1155 = { let mut _o = [Z; 4]; let mut r = 0usize; while r < 4 { _o[r] = vfmaq_f32_bits(v1099.0[r], v1154.0[r], v1145.0[r]); r += 1; } R(_o) };
															v1156 = bsl_r(v1007, v1155, v1003);
															v1160 = ((lo::<4, 8>(shr64(v1122, (32u64 as u32) % 64))));
															v1161 = { let mut _o = [Z; 4]; let mut r = 0usize; while r < 4 { _o[r] = vfmaq_f32_bits(v1099.0[r], v1160.0[r], v1151.0[r]); r += 1; } R(_o) };
															v1162 = bsl_r(v1007, v1161, v1002);
															v1165 = ((lo::<4, 8>(v1129)));
															v1166 = { let mut _o = [Z; 4]; let mut r = 0usize; while r < 4 { _o[r] = vfmaq_f32_bits(v1101.0[r], v1165.0[r], v1156.0[r]); r += 1; } R(_o) };
															v1167 = bsl_r(v1007, v1166, v1003);
															v1171 = ((lo::<4, 8>(shr64(v1129, (32u64 as u32) % 64))));
															v1172 = { let mut _o = [Z; 4]; let mut r = 0usize; while r < 4 { _o[r] = vfmaq_f32_bits(v1101.0[r], v1171.0[r], v1162.0[r]); r += 1; } R(_o) };
															v1173 = bsl_r(v1007, v1172, v1002);
															(v1176, v1177) = (v1173, v1167);
															break 'b215;
														} else {
															(v1176, v1177) = (v1002, v1003);
															break 'b215;
														}
													}
													v1178 = bic_r(v358, v1005);
													v1179 = bic_r(v1178, v123);
													v1180 = any(&v1179);
													if v1180 {
														v1182 = bsl_r(v1179, v355, v334);
														(v333, v334, v335, v336, v337, v338, v339, v340, v341, v342, v343, v344, v345, v346) = (v1179, v1182, v1005, v399, v400, v401, v402, v712, v805, v898, v991, v1176, v1177, v1004);
														continue 'l52;
													} else {
														(v349, v350, v351) = (v1004, v1176, v1177);
														break 'b63;
													}
												}
											}
										}
									}
								}
							} else {
								(v349, v350, v351) = (v346, v344, v345);
								break 'b63;
							}
						} else {
							(v349, v350, v351) = (v346, v344, v345);
							break 'b63;
						}
					}
					v352 = bic_r(v201, v123);
					v353 = any(&v352);
					if v353 {
						v1186 = ceq_r(v349, R([vdupq_n_u32(0); 4]));
						v1187 = and_r(v352, v1186);
						v1188 = any(&v1187);
						if v1188 {
							(v1193, v1194, v1195, v1196, v1197, v1198) = (v1187, v334, v43, splat(if v66 { u32::MAX } else { 0 }), v350, v351);
							'l87: loop {
								v1199 = any(&v1193);
								if v1199 {
									v1202 = clt_r(v1194, v256);
									v1203 = and_r(v1193, v1202);
									v1204 = any(&v1203);
									if v1204 {
										v1208 = mul64(cat_w(v1194, R([vdupq_n_u32(0); 4])), splat64(4u64 as u64));
										v1210 = ld_u32((0u64.wrapping_add((v32 as u64))) as *const u8, ix_on(v1203, v1194), 4);
										(v1213, v1214, v1215, v1216) = (v1203, (0i64 as i32), v1210, v1196);
										'l115: loop {
											'b142: {
												v1217 = any(&v1213);
												if v1217 {
													'b154: {
														v1233 = (v1214 as u32);
														v1234 = (v1233 < v74);
														if v1234 {
															v1238 = bsl_r(v1213, ({ let mut _o = [Z; 4]; let mut r = 0usize; while r < 4 { _o[r] = vcgeq_s32(vreinterpretq_s32_u32(v1215.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r])); r += 1; } R(_o) }), splat(if v1234 { u32::MAX } else { 0 }));
															v1241 = v1238;
															break 'b154;
														} else {
															v1241 = splat(if v1234 { u32::MAX } else { 0 });
															break 'b154;
														}
													}
													v1242 = v1241;
													v1243 = and_r(v1213, v1242);
													v1244 = any(&v1243);
													if v1244 {
														'b193: {
															v1247 = mul_r(v1215, splat(2u32 as u32));
															v1249 = mul64(cat_w(v1247, R([vdupq_n_u32(0); 4])), splat64(8u64 as u64));
															v1251 = ld_u64((0u64.wrapping_add((v29 as u64))) as *const u8, ix_on(v1243, v1247), 8);
															v1252 = v29.wrapping_add(8u64);
															v1254 = ld_u64((0u64.wrapping_add((v1252 as u64))) as *const u8, ix_on(v1243, v1247), 8);
															v1255 = lo::<4, 8>(v1251);
															v1257 = lo::<4, 8>(shr64(v1251, (32u64 as u32) % 64));
															v1258 = and_r(v1255, splat(65535u32 as u32));
															v1259 = { let mut _o = [Z; 4]; let mut r = 0usize; while r < 4 { _o[r] = vshlq_u32(v1255.0[r], vdupq_n_s32(-(((24u32 as u32) % 32) as i32))); r += 1; } R(_o) };
															v1261 = clt_r(v1258, splat(4u32 as u32));
															v1262 = bic_r(v1243, v1261);
															v1263 = bsl_r(v1262, v222, v221);
															v1267 = and_r(({ let mut _o = [Z; 4]; let mut r = 0usize; while r < 4 { _o[r] = vshlq_u32(v1263.0[r], vnegq_s32(vreinterpretq_s32_u32(vandq_u32(({ let mut _o = [Z; 4]; let mut r = 0usize; while r < 4 { _o[r] = vshlq_u32(and_r(v1258, splat(3u32 as u32)).0[r], vdupq_n_s32((((3u32 as u32) % 32) as i32))); r += 1; } R(_o) }).0[r], vdupq_n_u32(31))))); r += 1; } R(_o) }), splat(255u32 as u32));
															v1269 = clt_r(v1259, splat(2u32 as u32));
															v1270 = and_r(v1243, v1269);
															v1271 = bic_r(v1243, v1269);
															v1273 = ceq_r(v1259, splat(1u32 as u32));
															v1274 = bic_r(v1270, v1273);
															v1276 = and_r(clt_r(v1267, v1257), splat(1));
															v1281 = bsl_r(v1270, cne_r(bsl_r(v1274, and_r(ceq_r(v1267, v1257), splat(1)), v1276), R([vdupq_n_u32(0); 4])), v1216);
															v1282 = any(&v1271);
															if v1282 {
																v1288 = add64(splat64(v30 as u64), mul64(cat_w(mul_r(v1257, splat(16u32 as u32)), R([vdupq_n_u32(0); 4])), splat64(4u64 as u64)));
																v1290 = and_r(v1267, splat(0xffff));
																v1291 = clt_r(v1290, splat(512u32 as u32));
																v1292 = v1291;
																v1293 = and_r(v1271, v1292);
																v1298 = lda_u32(add64(v1288, mul64(cat_w(({ let mut _o = [Z; 4]; let mut r = 0usize; while r < 4 { _o[r] = vshlq_u32(v1290.0[r], vdupq_n_s32(-(((5u32 as u32) % 32) as i32))); r += 1; } R(_o) }), R([vdupq_n_u32(0); 4])), splat64(4u64 as u64))), v1293);
																v1304 = bsl_r(v1271, and_r(v1291, cne_r(and_r(({ let mut _o = [Z; 4]; let mut r = 0usize; while r < 4 { _o[r] = vshlq_u32(v1298.0[r], vnegq_s32(vreinterpretq_s32_u32(vandq_u32(and_r(v1290, splat(31u32 as u32)).0[r], vdupq_n_u32(31))))); r += 1; } R(_o) }), splat(1u32 as u32)), splat(0u32 as u32))), v1281);
																v1307 = v1304;
																break 'b193;
															} else {
																v1307 = v1281;
																break 'b193;
															}
														}
														v1308 = v1307;
														v1309 = bic_r(v1243, v1308);
														v1310 = lo::<4, 8>(v1254);
														v1315 = bsl_r(v1243, bsl_r(v1309, (lo::<4, 8>(shr64(v1254, (32u64 as u32) % 64))), v1310), v1215);
														v1316 = bic_r(v1243, v123);
														v1317 = any(&v1316);
														if v1317 {
															v1320 = (v1233.wrapping_add(1u32) as i32);
															(v1213, v1214, v1215, v1216) = (v1316, v1320, v1315, v1307);
															continue 'l115;
														} else {
															(v1219, v1220) = (v1315, v1307);
															break 'b142;
														}
													} else {
														(v1219, v1220) = (v1215, v1216);
														break 'b142;
													}
												} else {
													(v1219, v1220) = (v1215, v1216);
													break 'b142;
												}
											}
											'b169: {
												v1221 = bic_r(v1203, v123);
												v1223 = ({ let mut _o = [Z; 4]; let mut r = 0usize; while r < 4 { _o[r] = vcgeq_s32(vreinterpretq_s32_u32(v1219.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r])); r += 1; } R(_o) });
												v1224 = and_r(v1221, v1223);
												v1225 = f32::from_bits(2143289344u32 as u32);
												v1226 = bsl_r(v1224, splat(v1225.to_bits()), v1197);
												v1227 = bsl_r(v1224, splat(v1225.to_bits()), v1198);
												v1228 = orr_r(v1195, v1224);
												v1229 = bic_r(v1221, v1228);
												v1230 = bic_r(v1229, v123);
												v1231 = any(&v1230);
												if v1231 {
													v1326 = sub_r(R([vdupq_n_u32(0); 4]), add_r(v1219, splat((1i64 as i32) as u32)));
													v1328 = ld_u32((0u64.wrapping_add((v33 as u64))) as *const u8, ix_on(v1230, v1194), 4);
													v1329 = v1326;
													v1333 = ld_u64((0u64.wrapping_add((v34 as u64))) as *const u8, ix_on(v1230, v1329), 8);
													v1336 = ((lo::<4, 8>(v1333)));
													v1337 = { let mut _o = [Z; 4]; let mut r = 0usize; while r < 4 { _o[r] = vfmaq_f32_bits(v1328.0[r], v1336.0[r], v1227.0[r]); r += 1; } R(_o) };
													v1338 = bsl_r(v1230, v1337, v1227);
													v1342 = ((lo::<4, 8>(shr64(v1333, (32u64 as u32) % 64))));
													v1343 = { let mut _o = [Z; 4]; let mut r = 0usize; while r < 4 { _o[r] = vfmaq_f32_bits(v1328.0[r], v1342.0[r], v1226.0[r]); r += 1; } R(_o) };
													v1344 = bsl_r(v1230, v1343, v1226);
													(v1347, v1348) = (v1344, v1338);
													break 'b169;
												} else {
													(v1347, v1348) = (v1226, v1227);
													break 'b169;
												}
											}
											v1349 = bic_r(v1203, v1228);
											v1350 = bic_r(v1349, v123);
											v1351 = any(&v1350);
											if v1351 {
												v1354 = bsl_r(v1350, add_r(v1194, splat(1u32 as u32)), v1194);
												(v1193, v1194, v1195, v1196, v1197, v1198) = (v1350, v1354, v1228, v1220, v1347, v1348);
												continue 'l87;
											} else {
												(v330, v331) = (v1347, v1348);
												break 'b53;
											}
										}
									} else {
										(v330, v331) = (v1197, v1198);
										break 'b53;
									}
								} else {
									(v330, v331) = (v1197, v1198);
									break 'b53;
								}
							}
						} else {
							(v330, v331) = (v350, v351);
							break 'b53;
						}
					} else {
						(v330, v331) = (v350, v351);
						break 'b53;
					}
				}
			} else {
				(v330, v331) = (splat(f32::from_bits(0u32).to_bits()), splat(f32::from_bits(0u32).to_bits()));
				break 'b53;
			}
		}
		'b65: {
			if v223 {
				(v1362, v1363, v1364, v1365, v1366, v1367) = (v202, v251, v43, splat(if v66 { u32::MAX } else { 0 }), v330, v331);
				'l64: loop {
					v1368 = any(&v1362);
					if v1368 {
						v1371 = clt_r(v1363, v256);
						v1372 = and_r(v1362, v1371);
						v1373 = any(&v1372);
						if v1373 {
							'b97: {
								v1377 = mul64(cat_w(v1363, R([vdupq_n_u32(0); 4])), splat64(4u64 as u64));
								v1379 = ld_u32((0u64.wrapping_add((v32 as u64))) as *const u8, ix_on(v1372, v1363), 4);
								if v1373 {
									if ((0u32 < v74)) {
										(v1382, v1383, v1384, v1385, v1386) = (v1372, v1379, v43, v1365, (0i64 as i32));
										'l106: loop {
											'b131: {
												v1388 = ({ let mut _o = [Z; 4]; let mut r = 0usize; while r < 4 { _o[r] = vcltq_s32(vreinterpretq_s32_u32(v1383.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r])); r += 1; } R(_o) });
												v1389 = and_r(v1382, v1388);
												v1390 = orr_r(v1384, v1389);
												v1391 = bic_r(v1382, v1390);
												v1392 = bic_r(v1391, v123);
												v1393 = any(&v1392);
												if v1393 {
													'b143: {
														v1408 = mul_r(v1383, splat(2u32 as u32));
														v1410 = mul64(cat_w(v1408, R([vdupq_n_u32(0); 4])), splat64(8u64 as u64));
														v1412 = ld_u64((0u64.wrapping_add((v29 as u64))) as *const u8, ix_on(v1392, v1408), 8);
														v1413 = v29.wrapping_add(8u64);
														v1415 = ld_u64((0u64.wrapping_add((v1413 as u64))) as *const u8, ix_on(v1392, v1408), 8);
														v1416 = lo::<4, 8>(v1412);
														v1418 = lo::<4, 8>(shr64(v1412, (32u64 as u32) % 64));
														v1419 = and_r(v1416, splat(65535u32 as u32));
														v1420 = { let mut _o = [Z; 4]; let mut r = 0usize; while r < 4 { _o[r] = vshlq_u32(v1416.0[r], vdupq_n_s32(-(((24u32 as u32) % 32) as i32))); r += 1; } R(_o) };
														if v129 {
															v1426 = { let mut _o = [Z; 4]; let mut r = 0usize; while r < 4 { _o[r] = vshlq_u32(v1419.0[r], vdupq_n_s32(-(((1u32 as u32) % 32) as i32))); r += 1; } R(_o) };
															v1430 = and_r(sub_r(R([vdupq_n_u32(0); 4]), and_r(ceq_r(v1426, splat(0u32 as u32)), splat(1))), v240);
															v1435 = orr_r(v1430, and_r(sub_r(R([vdupq_n_u32(0); 4]), and_r(ceq_r(v1426, splat(1u32 as u32)), splat(1))), v241));
															v1440 = orr_r(v1435, and_r(sub_r(R([vdupq_n_u32(0); 4]), and_r(ceq_r(v1426, splat(2u32 as u32)), splat(1))), v242));
															v1445 = orr_r(v1440, and_r(sub_r(R([vdupq_n_u32(0); 4]), and_r(ceq_r(v1426, splat(3u32 as u32)), splat(1))), v243));
															v1449 = and_r(({ let mut _o = [Z; 4]; let mut r = 0usize; while r < 4 { _o[r] = vshlq_u32(v1445.0[r], vnegq_s32(vreinterpretq_s32_u32(vandq_u32(({ let mut _o = [Z; 4]; let mut r = 0usize; while r < 4 { _o[r] = vshlq_u32(and_r(v1419, splat(1u32 as u32)).0[r], vdupq_n_s32((((4u32 as u32) % 32) as i32))); r += 1; } R(_o) }).0[r], vdupq_n_u32(31))))); r += 1; } R(_o) }), splat(65535u32 as u32));
															v1496 = v1449;
															break 'b143;
														} else {
															v1451 = { let mut _o = [Z; 4]; let mut r = 0usize; while r < 4 { _o[r] = vshlq_u32(v1419.0[r], vdupq_n_s32(-(((1u32 as u32) % 32) as i32))); r += 1; } R(_o) };
															v1455 = and_r(sub_r(R([vdupq_n_u32(0); 4]), and_r(ceq_r(v1451, splat(0u32 as u32)), splat(1))), v240);
															v1460 = orr_r(v1455, and_r(sub_r(R([vdupq_n_u32(0); 4]), and_r(ceq_r(v1451, splat(1u32 as u32)), splat(1))), v241));
															v1465 = orr_r(v1460, and_r(sub_r(R([vdupq_n_u32(0); 4]), and_r(ceq_r(v1451, splat(2u32 as u32)), splat(1))), v242));
															v1470 = orr_r(v1465, and_r(sub_r(R([vdupq_n_u32(0); 4]), and_r(ceq_r(v1451, splat(3u32 as u32)), splat(1))), v243));
															v1475 = orr_r(v1470, and_r(sub_r(R([vdupq_n_u32(0); 4]), and_r(ceq_r(v1451, splat(4u32 as u32)), splat(1))), v244));
															v1480 = orr_r(v1475, and_r(sub_r(R([vdupq_n_u32(0); 4]), and_r(ceq_r(v1451, splat(5u32 as u32)), splat(1))), v245));
															v1485 = orr_r(v1480, and_r(sub_r(R([vdupq_n_u32(0); 4]), and_r(ceq_r(v1451, splat(6u32 as u32)), splat(1))), v246));
															v1490 = orr_r(v1485, and_r(sub_r(R([vdupq_n_u32(0); 4]), and_r(ceq_r(v1451, splat(7u32 as u32)), splat(1))), v247));
															v1494 = and_r(({ let mut _o = [Z; 4]; let mut r = 0usize; while r < 4 { _o[r] = vshlq_u32(v1490.0[r], vnegq_s32(vreinterpretq_s32_u32(vandq_u32(({ let mut _o = [Z; 4]; let mut r = 0usize; while r < 4 { _o[r] = vshlq_u32(and_r(v1419, splat(1u32 as u32)).0[r], vdupq_n_s32((((4u32 as u32) % 32) as i32))); r += 1; } R(_o) }).0[r], vdupq_n_u32(31))))); r += 1; } R(_o) }), splat(65535u32 as u32));
															v1496 = v1494;
															break 'b143;
														}
													}
													'b172: {
														v1498 = ceq_r(v1420, splat(1u32 as u32));
														v1499 = and_r(v1392, v1498);
														v1500 = bic_r(v1392, v1498);
														v1502 = bsl_r(v1499, clt_r(v1496, v1418), v1385);
														v1503 = any(&v1500);
														if v1503 {
															v1506 = ceq_r(v1420, splat(0u32 as u32));
															v1507 = and_r(v1500, v1506);
															v1508 = bic_r(v1500, v1506);
															v1510 = bsl_r(v1507, ceq_r(v1496, v1418), v1502);
															v1511 = any(&v1508);
															if v1511 {
																v1527 = add64(splat64(v30 as u64), mul64(cat_w(mul_r(v1418, splat(16u32 as u32)), R([vdupq_n_u32(0); 4])), splat64(4u64 as u64)));
																v1529 = and_r(v1496, splat(0xffff));
																v1530 = clt_r(v1529, splat(512u32 as u32));
																v1531 = v1530;
																v1532 = and_r(v1508, v1531);
																v1537 = lda_u32(add64(v1527, mul64(cat_w(({ let mut _o = [Z; 4]; let mut r = 0usize; while r < 4 { _o[r] = vshlq_u32(v1529.0[r], vdupq_n_s32(-(((5u32 as u32) % 32) as i32))); r += 1; } R(_o) }), R([vdupq_n_u32(0); 4])), splat64(4u64 as u64))), v1532);
																v1543 = bsl_r(v1508, and_r(v1530, cne_r(and_r(({ let mut _o = [Z; 4]; let mut r = 0usize; while r < 4 { _o[r] = vshlq_u32(v1537.0[r], vnegq_s32(vreinterpretq_s32_u32(vandq_u32(and_r(v1529, splat(31u32 as u32)).0[r], vdupq_n_u32(31))))); r += 1; } R(_o) }), splat(1u32 as u32)), splat(0u32 as u32))), v1510);
																v1514 = v1543;
																break 'b172;
															} else {
																v1514 = v1510;
																break 'b172;
															}
														} else {
															v1514 = v1502;
															break 'b172;
														}
													}
													v1515 = v1514;
													v1516 = bic_r(v1392, v1515);
													v1517 = lo::<4, 8>(v1415);
													v1522 = bsl_r(v1392, bsl_r(v1516, (lo::<4, 8>(shr64(v1415, (32u64 as u32) % 64))), v1517), v1383);
													(v1423, v1424) = (v1522, v1514);
													break 'b131;
												} else {
													(v1423, v1424) = (v1383, v1385);
													break 'b131;
												}
											}
											if v1393 {
												v1548 = ((((v1386 as u32)).wrapping_add(1u32)) as i32);
												if v1393 {
													if ((((v1548 as u32)) < v74)) {
														(v1382, v1383, v1384, v1385, v1386) = (v1392, v1423, v1390, v1424, v1548);
														continue 'l106;
													} else {
														(v1395, v1396) = (v1423, v1424);
														break 'b97;
													}
												} else {
													(v1395, v1396) = (v1423, v1424);
													break 'b97;
												}
											} else {
												(v1395, v1396) = (v1423, v1424);
												break 'b97;
											}
										}
									} else {
										(v1395, v1396) = (v1379, v1365);
										break 'b97;
									}
								} else {
									(v1395, v1396) = (v1379, v1365);
									break 'b97;
								}
							}
							'b120: {
								v1397 = bic_r(v1372, v123);
								v1398 = any(&v1397);
								if v1398 {
									v1558 = ({ let mut _o = [Z; 4]; let mut r = 0usize; while r < 4 { _o[r] = vcgeq_s32(vreinterpretq_s32_u32(v1395.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r])); r += 1; } R(_o) });
									v1559 = and_r(v1397, v1558);
									v1560 = f32::from_bits(2143289344u32 as u32);
									v1561 = bsl_r(v1559, splat(v1560.to_bits()), v1366);
									v1562 = bsl_r(v1559, splat(v1560.to_bits()), v1367);
									v1563 = orr_r(v1364, v1559);
									v1564 = bic_r(v1397, v1563);
									v1565 = bic_r(v1564, v123);
									v1566 = any(&v1565);
									if v1566 {
										v1579 = sub_r(R([vdupq_n_u32(0); 4]), add_r(v1395, splat((1i64 as i32) as u32)));
										v1581 = ld_u32((0u64.wrapping_add((v33 as u64))) as *const u8, ix_on(v1565, v1363), 4);
										v1582 = v1579;
										v1586 = ld_u64((0u64.wrapping_add((v34 as u64))) as *const u8, ix_on(v1565, v1582), 8);
										v1589 = ((lo::<4, 8>(v1586)));
										v1590 = { let mut _o = [Z; 4]; let mut r = 0usize; while r < 4 { _o[r] = vfmaq_f32_bits(v1581.0[r], v1589.0[r], v1562.0[r]); r += 1; } R(_o) };
										v1591 = bsl_r(v1565, v1590, v1562);
										v1595 = ((lo::<4, 8>(shr64(v1586, (32u64 as u32) % 64))));
										v1596 = { let mut _o = [Z; 4]; let mut r = 0usize; while r < 4 { _o[r] = vfmaq_f32_bits(v1581.0[r], v1595.0[r], v1561.0[r]); r += 1; } R(_o) };
										v1597 = bsl_r(v1565, v1596, v1561);
										(v1569, v1570, v1571) = (v1563, v1597, v1591);
										break 'b120;
									} else {
										(v1569, v1570, v1571) = (v1563, v1561, v1562);
										break 'b120;
									}
								} else {
									(v1569, v1570, v1571) = (v1364, v1366, v1367);
									break 'b120;
								}
							}
							v1572 = bic_r(v1372, v1569);
							v1573 = bic_r(v1572, v123);
							v1574 = any(&v1573);
							if v1574 {
								v1600 = add_r(v1363, splat(1u32 as u32));
								(v1362, v1363, v1364, v1365, v1366, v1367) = (v1573, v1600, v1569, v1396, v1570, v1571);
								continue 'l64;
							} else {
								(v1359, v1360) = (v1571, v1570);
								break 'b65;
							}
						} else {
							(v1359, v1360) = (v1367, v1366);
							break 'b65;
						}
					} else {
						(v1359, v1360) = (v1367, v1366);
						break 'b65;
					}
				}
			} else {
				(v1359, v1360) = (v331, v330);
				break 'b65;
			}
		}
		if v125 {
			v1603 = mul_r(splat(2u32 as u32), v128);
			{ let i = words4(v1603); stj_u32(v124, v1359, |j| ((0u64.wrapping_add((v35 as u64))).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
			v1608 = add_r(v1603, splat(1u32 as u32));
			{ let i = words4(v1608); stj_u32(v124, v1360, |j| ((0u64.wrapping_add((v35 as u64))).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
			return;
		} else {
			return;
		}
	} else {
		return;
	}
}

/// `rowBucketsKernel`'s chunk of every lane.
pub(super) unsafe fn ic206d1db65d22943(cx: Cx) {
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
	let mut v61: bool;
	let mut v46: u32;
	let mut v51: u32;
	let mut v63: R<4>;
	let mut v65: R<4>;
	let mut v68: R<8>;
	let mut v70: R<4>;
	let mut v72: R<4>;
	let mut v74: R<4>;
	let mut v75: R<4>;
	let mut v76: bool;
	let mut v79: R<4>;
	let mut v80: R<4>;
	let mut v83: R<4>;
	let mut v85: R<4>;
	let mut v86: u32;
	let mut v87: R<4>;
	let mut v88: R<4>;
	let mut v89: R<4>;
	let mut v90: R<4>;
	let mut v91: R<4>;
	let mut v95: R<4>;
	let mut v96: R<4>;
	let mut v97: R<4>;
	let mut v98: R<4>;
	let mut v99: R<4>;
	let mut v100: bool;
	let mut v104: R<4>;
	let mut v106: R<4>;
	let mut v107: R<4>;
	let mut v109: R<4>;
	let mut v110: R<4>;
	let mut v112: R<4>;
	let mut v118: R<4>;
	let mut v121: R<4>;
	let mut v123: u32;
	'b5: {
		v5 = R([vdupq_n_u32(u32::MAX); 4]);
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
	v60 = bic_r(v5, v59);
	v61 = any(&v60);
	if v61 {
		'b16: {
			v63 = { let w0 = words4(v56); let w1 = words4(splat(v25 as u32)); let mut _o = [0u32; 16]; let mut _m = bits(&v60); while _m != 0 { let j = _m.trailing_zeros() as usize; _m &= _m - 1; _o[j] = ((((w0[j] as u32)).checked_rem(((w1[j] as u32))).unwrap_or(0)) as u32); } regs4(_o) };
			v65 = mul_r(({ let w0 = words4(v56); let w1 = words4(splat(v25 as u32)); let mut _o = [0u32; 16]; let mut _m = bits(&v60); while _m != 0 { let j = _m.trailing_zeros() as usize; _m &= _m - 1; _o[j] = ((((w0[j] as u32)).checked_div(((w1[j] as u32))).unwrap_or(0)) as u32); } regs4(_o) }), splat(8u32 as u32));
			v68 = add64(splat64(v7 as u64), mul64(cat_w(v65, R([vdupq_n_u32(0); 4])), splat64(4u64 as u64)));
			v70 = ld_u32((0u64.wrapping_add((v7 as u64)).wrapping_add(4u64)) as *const u8, ix_on(v60, v65), 4);
			v72 = ld_u32((0u64.wrapping_add((v7 as u64)).wrapping_add(28u64)) as *const u8, ix_on(v60, v65), 4);
			v74 = clt_r(v63, v72);
			v75 = and_r(v60, v74);
			v76 = any(&v75);
			if v76 {
				v79 = mul_r(splat(32u32 as u32), v63);
				v80 = { let w0 = words4(v79); let w1 = words4(v70); let mut _o = [0u32; 16]; let mut _m = bits(&v75); while _m != 0 { let j = _m.trailing_zeros() as usize; _m &= _m - 1; _o[j] = ((((w0[j] as u32)).checked_div(((w1[j] as u32))).unwrap_or(0)) as u32); } regs4(_o) };
				if v76 {
					(v85, v86, v87, v88) = (v75, 0u32, v19, splat(0u32 as u32));
					'l17: loop {
						'b22: {
							v89 = add_r(v80, splat(v86 as u32));
							v90 = cge_r(v89, splat(v21 as u32));
							v91 = mul_r(v89, v70);
							v95 = orr_r(v90, cge_r(v91, add_r(v79, splat(32u32 as u32))));
							v96 = and_r(v85, v95);
							v97 = orr_r(v87, v96);
							v98 = bic_r(v85, v97);
							v99 = bic_r(v98, v59);
							v100 = any(&v99);
							if v100 {
								v104 = v91;
								v106 = sub_r(v104, v79);
								v107 = ife5de00772a740f1(cx, fp.wrapping_add(11264), v99[0], v99[1], v99[2], v99[3], v68[0], v68[1], v68[2], v68[3], v68[4], v68[5], v68[6], v68[7], v89[0], v89[1], v89[2], v89[3]);
								v109 = ({ let mut _o = [Z; 4]; let mut r = 0usize; while r < 4 { _o[r] = vcgeq_s32(vreinterpretq_s32_u32(v106.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r])); r += 1; } R(_o) });
								v110 = bic_r(v99, v109);
								v112 = { let mut _o = [Z; 4]; let mut r = 0usize; while r < 4 { _o[r] = vshlq_u32(v107.0[r], vreinterpretq_s32_u32(vandq_u32(v106.0[r], vdupq_n_u32(31)))); r += 1; } R(_o) };
								v118 = bsl_r(v99, orr_r(v88, bsl_r(v110, ({ let mut _o = [Z; 4]; let mut r = 0usize; while r < 4 { _o[r] = vshlq_u32(v107.0[r], vnegq_s32(vreinterpretq_s32_u32(vandq_u32(sub_r(R([vdupq_n_u32(0); 4]), v106).0[r], vdupq_n_u32(31))))); r += 1; } R(_o) }), v112)), v88);
								v121 = v118;
								break 'b22;
							} else {
								v121 = v88;
								break 'b22;
							}
						}
						if v100 {
							v123 = v86.wrapping_add(1u32);
							if v100 {
								if ((v123 < 34u32)) {
									(v85, v86, v87, v88) = (v99, v123, v97, v121);
									continue 'l17;
								} else {
									v83 = v121;
									break 'b16;
								}
							} else {
								v83 = v121;
								break 'b16;
							}
						} else {
							v83 = v121;
							break 'b16;
						}
					}
				} else {
					v83 = splat(0u32 as u32);
					break 'b16;
				}
			} else {
				v83 = splat(0u32 as u32);
				break 'b16;
			}
		}
		if v61 {
			stj_u32(v60, v83, |j| ((0u64.wrapping_add((v12 as u64))).wrapping_add(((((cx.lid0.wrapping_add(cx.l.group[0].wrapping_mul(cx.l.block[0])) as u64)) as u32).wrapping_add(j as u32 * 1) as u64) * 4)) as *mut u8);
			return;
		} else {
			return;
		}
	} else {
		return;
	}
}

/// `packBucketsKernel`'s chunk of some lanes.
pub(super) unsafe fn ic7c7de6cef11ae23(cx: Cx, k: R<4>) {
	let (fp, cx) = (cx.fp, &cx);
	let mut v3: R<4>;
	let mut v4: u64;
	let mut v5: u64;
	let mut v6: u64;
	let mut v7: u64;
	let mut v8: u32;
	let mut v13: R<4>;
	let mut v15: u32;
	let mut v17: u32;
	let mut v19: u32;
	let mut v22: u32;
	let mut v26: u32;
	let mut v31: u32;
	let mut v36: u32;
	let mut v50: R<4>;
	let mut v52: R<4>;
	let mut v53: R<4>;
	let mut v54: R<4>;
	let mut v55: bool;
	let mut v40: u32;
	let mut v45: u32;
	let mut v57: R<4>;
	let mut v58: R<4>;
	let mut v61: R<4>;
	let mut v62: u32;
	let mut v63: R<4>;
	let mut v64: R<4>;
	let mut v78: R<4>;
	let mut v65: R<4>;
	let mut v66: R<4>;
	let mut v67: R<4>;
	let mut v71: R<4>;
	let mut v72: R<4>;
	let mut v73: R<4>;
	let mut v74: R<4>;
	let mut v75: R<4>;
	let mut v76: bool;
	let mut v82: R<4>;
	let mut v84: R<4>;
	let mut v88: R<4>;
	let mut v90: R<4>;
	let mut v91: R<4>;
	let mut v93: R<4>;
	let mut v99: R<4>;
	let mut v102: R<4>;
	let mut v104: u32;
	'b5: {
		v3 = k;
		v4 = (*cx.argv.add(0) as u64);
		v5 = (*cx.argv.add(1) as *const u64).read_unaligned();
		v6 = (*cx.argv.add(2) as *const u64).read_unaligned();
		v7 = (*cx.argv.add(3) as *const u64).read_unaligned();
		v8 = (*cx.argv.add(4) as *const u32).read_unaligned();
		v13 = R([vdupq_n_u32(0); 4]);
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
			v58 = { let w0 = words4(v57); let w1 = words4(splat(v17 as u32)); let mut _o = [0u32; 16]; let mut _m = bits(&v54); while _m != 0 { let j = _m.trailing_zeros() as usize; _m &= _m - 1; _o[j] = ((((w0[j] as u32)).checked_div(((w1[j] as u32))).unwrap_or(0)) as u32); } regs4(_o) };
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
							v88 = ld_u32((0u64.wrapping_add((v5 as u64))) as *const u8, ix_on(v75, v65), 4);
							v90 = ({ let mut _o = [Z; 4]; let mut r = 0usize; while r < 4 { _o[r] = vcgeq_s32(vreinterpretq_s32_u32(v84.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r])); r += 1; } R(_o) });
							v91 = bic_r(v75, v90);
							v93 = { let mut _o = [Z; 4]; let mut r = 0usize; while r < 4 { _o[r] = vshlq_u32(v88.0[r], vreinterpretq_s32_u32(vandq_u32(v84.0[r], vdupq_n_u32(31)))); r += 1; } R(_o) };
							v99 = bsl_r(v75, orr_r(v64, bsl_r(v91, ({ let mut _o = [Z; 4]; let mut r = 0usize; while r < 4 { _o[r] = vshlq_u32(v88.0[r], vnegq_s32(vreinterpretq_s32_u32(vandq_u32(sub_r(R([vdupq_n_u32(0); 4]), v84).0[r], vdupq_n_u32(31))))); r += 1; } R(_o) }), v93)), v64);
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
			stj_u32(v54, v78, |j| ((0u64.wrapping_add((v6 as u64))).wrapping_add(((((cx.lid0.wrapping_add(cx.l.group[0].wrapping_mul(cx.l.block[0])) as u64)) as u32).wrapping_add(j as u32 * 1) as u64) * 4)) as *mut u8);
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

