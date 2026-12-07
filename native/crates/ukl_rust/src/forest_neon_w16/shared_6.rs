//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, improper_ctypes_definitions, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use core::arch::aarch64::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::neon::w16::*;
use super::shared::*;

/// `predictValuesForest1LaneKernel`'s chunk of every lane.
pub(super) unsafe fn ib50aabec6b4d2b2d(cx: Cx) {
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
	let mut v204: R<4>;
	let mut v206: R<4>;
	let mut v209: R<4>;
	let mut v211: R<4>;
	let mut v213: R<4>;
	let mut v216: R<4>;
	let mut v217: bool;
	let mut v221: R<4>;
	let mut v224: R<4>;
	let mut v227: R<4>;
	let mut v230: R<4>;
	let mut v234: R<4>;
	let mut v235: R<4>;
	let mut v236: R<4>;
	let mut v237: R<4>;
	let mut v238: R<4>;
	let mut v239: R<4>;
	let mut v240: R<4>;
	let mut v241: R<4>;
	let mut v245: R<4>;
	let mut v246: R<4>;
	let mut v250: R<4>;
	let mut v251: bool;
	let mut v257: R<4>;
	let mut v260: R<4>;
	let mut v328: R<4>;
	let mut v329: R<4>;
	let mut v330: R<4>;
	let mut v331: R<4>;
	let mut v332: R<4>;
	let mut v333: R<4>;
	let mut v334: R<4>;
	let mut v335: R<4>;
	let mut v336: R<4>;
	let mut v337: R<4>;
	let mut v338: R<4>;
	let mut v339: R<4>;
	let mut v340: R<4>;
	let mut v341: R<4>;
	let mut v325: R<4>;
	let mut v326: R<4>;
	let mut v342: bool;
	let mut v264: R<4>;
	let mut v267: R<4>;
	let mut v350: R<4>;
	let mut v352: R<4>;
	let mut v353: R<4>;
	let mut v354: bool;
	let mut v344: R<4>;
	let mut v345: R<4>;
	let mut v346: R<4>;
	let mut v1357: R<4>;
	let mut v1358: R<4>;
	let mut v1359: R<4>;
	let mut v1360: R<4>;
	let mut v1361: R<4>;
	let mut v1362: R<4>;
	let mut v1354: R<4>;
	let mut v1355: R<4>;
	let mut v358: R<8>;
	let mut v360: R<4>;
	let mut v361: R<4>;
	let mut v363: R<8>;
	let mut v365: R<4>;
	let mut v366: R<4>;
	let mut v368: R<8>;
	let mut v370: R<4>;
	let mut v371: R<4>;
	let mut v373: R<8>;
	let mut v375: R<4>;
	let mut v378: R<4>;
	let mut v379: R<4>;
	let mut v380: R<4>;
	let mut v381: R<4>;
	let mut v382: R<4>;
	let mut v383: R<4>;
	let mut v384: R<4>;
	let mut v385: R<4>;
	let mut v386: R<4>;
	let mut v387: R<4>;
	let mut v347: R<4>;
	let mut v348: bool;
	let mut v1363: bool;
	let mut v271: R<4>;
	let mut v274: R<4>;
	let mut v388: bool;
	let mut v1181: R<4>;
	let mut v1182: R<4>;
	let mut v1183: bool;
	let mut v1366: R<4>;
	let mut v1367: R<4>;
	let mut v1368: bool;
	let mut v1598: R<4>;
	let mut v1603: R<4>;
	let mut v401: bool;
	let mut v390: R<4>;
	let mut v391: R<4>;
	let mut v392: R<4>;
	let mut v393: R<4>;
	let mut v394: R<4>;
	let mut v395: R<4>;
	let mut v396: R<4>;
	let mut v397: R<4>;
	let mut v1188: R<4>;
	let mut v1189: R<4>;
	let mut v1190: R<4>;
	let mut v1191: R<4>;
	let mut v1192: R<4>;
	let mut v1193: R<4>;
	let mut v1372: R<8>;
	let mut v1374: R<4>;
	let mut v278: R<4>;
	let mut v281: R<4>;
	let mut v405: R<4>;
	let mut v408: R<4>;
	let mut v398: R<4>;
	let mut v700: R<4>;
	let mut v701: R<4>;
	let mut v702: R<4>;
	let mut v703: R<4>;
	let mut v1194: bool;
	let mut v1390: R<4>;
	let mut v1391: R<4>;
	let mut v410: R<4>;
	let mut v412: R<4>;
	let mut v415: R<4>;
	let mut v416: R<4>;
	let mut v417: bool;
	let mut v704: bool;
	let mut v1197: R<4>;
	let mut v1198: R<4>;
	let mut v1199: bool;
	let mut v1377: R<4>;
	let mut v1378: R<4>;
	let mut v1379: R<4>;
	let mut v1380: R<4>;
	let mut v1381: i32;
	let mut v1392: R<4>;
	let mut v1393: bool;
	let mut v285: R<4>;
	let mut v288: R<4>;
	let mut v420: R<4>;
	let mut v422: R<8>;
	let mut v424: R<8>;
	let mut v425: u64;
	let mut v427: R<8>;
	let mut v428: R<4>;
	let mut v430: R<4>;
	let mut v431: R<4>;
	let mut v432: R<4>;
	let mut v434: R<4>;
	let mut v435: R<4>;
	let mut v436: R<4>;
	let mut v440: R<4>;
	let mut v442: R<4>;
	let mut v443: R<4>;
	let mut v444: R<4>;
	let mut v446: R<4>;
	let mut v447: R<4>;
	let mut v449: R<4>;
	let mut v454: R<4>;
	let mut v455: bool;
	let mut v709: R<4>;
	let mut v712: R<4>;
	let mut v713: R<4>;
	let mut v714: bool;
	let mut v706: R<4>;
	let mut v707: R<4>;
	let mut v1203: R<8>;
	let mut v1205: R<4>;
	let mut v1208: R<4>;
	let mut v1209: i32;
	let mut v1210: R<4>;
	let mut v1211: R<4>;
	let mut v1383: R<4>;
	let mut v1384: R<4>;
	let mut v1385: R<4>;
	let mut v1386: R<4>;
	let mut v1387: R<4>;
	let mut v1388: bool;
	let mut v1553: R<4>;
	let mut v1554: R<4>;
	let mut v1555: f32;
	let mut v1556: R<4>;
	let mut v1557: R<4>;
	let mut v1558: R<4>;
	let mut v1559: R<4>;
	let mut v1560: R<4>;
	let mut v1561: bool;
	let mut v1564: R<4>;
	let mut v1565: R<4>;
	let mut v1566: R<4>;
	let mut v461: R<8>;
	let mut v463: R<4>;
	let mut v464: R<4>;
	let mut v465: R<4>;
	let mut v466: R<4>;
	let mut v471: R<4>;
	let mut v477: R<4>;
	let mut v480: R<4>;
	let mut v718: R<4>;
	let mut v720: R<8>;
	let mut v722: R<8>;
	let mut v723: u64;
	let mut v725: R<8>;
	let mut v726: R<4>;
	let mut v728: R<4>;
	let mut v729: R<4>;
	let mut v730: R<4>;
	let mut v732: R<4>;
	let mut v733: R<4>;
	let mut v734: R<4>;
	let mut v738: R<4>;
	let mut v740: R<4>;
	let mut v741: R<4>;
	let mut v742: R<4>;
	let mut v744: R<4>;
	let mut v745: R<4>;
	let mut v747: R<4>;
	let mut v752: R<4>;
	let mut v753: bool;
	let mut v793: R<4>;
	let mut v794: R<4>;
	let mut v795: R<4>;
	let mut v796: R<4>;
	let mut v1212: bool;
	let mut v1403: R<4>;
	let mut v1405: R<8>;
	let mut v1407: R<8>;
	let mut v1408: u64;
	let mut v1410: R<8>;
	let mut v1411: R<4>;
	let mut v1413: R<4>;
	let mut v1414: R<4>;
	let mut v1415: R<4>;
	let mut v1418: R<4>;
	let mut v1419: R<4>;
	let mut v1574: R<4>;
	let mut v1576: R<4>;
	let mut v1577: R<4>;
	let mut v1581: R<8>;
	let mut v1584: R<4>;
	let mut v1585: R<4>;
	let mut v1586: R<4>;
	let mut v1590: R<4>;
	let mut v1591: R<4>;
	let mut v1592: R<4>;
	let mut v1567: R<4>;
	let mut v1568: R<4>;
	let mut v1569: bool;
	let mut v292: R<4>;
	let mut v295: R<4>;
	let mut v481: R<4>;
	let mut v482: R<4>;
	let mut v483: R<4>;
	let mut v488: R<4>;
	let mut v490: R<4>;
	let mut v492: R<8>;
	let mut v494: R<8>;
	let mut v496: R<8>;
	let mut v497: R<4>;
	let mut v499: R<4>;
	let mut v500: R<4>;
	let mut v501: R<4>;
	let mut v503: R<4>;
	let mut v504: R<4>;
	let mut v505: R<4>;
	let mut v509: R<4>;
	let mut v511: R<4>;
	let mut v512: R<4>;
	let mut v513: R<4>;
	let mut v515: R<4>;
	let mut v516: R<4>;
	let mut v518: R<4>;
	let mut v523: R<4>;
	let mut v524: bool;
	let mut v759: R<8>;
	let mut v761: R<4>;
	let mut v762: R<4>;
	let mut v763: R<4>;
	let mut v764: R<4>;
	let mut v769: R<4>;
	let mut v775: R<4>;
	let mut v778: R<4>;
	let mut v797: bool;
	let mut v1228: u32;
	let mut v1229: bool;
	let mut v1214: R<4>;
	let mut v1215: R<4>;
	let mut v1421: R<4>;
	let mut v1425: R<4>;
	let mut v1430: R<4>;
	let mut v1435: R<4>;
	let mut v1440: R<4>;
	let mut v1444: R<4>;
	let mut v1491: R<4>;
	let mut v1446: R<4>;
	let mut v1450: R<4>;
	let mut v1455: R<4>;
	let mut v1460: R<4>;
	let mut v1465: R<4>;
	let mut v1470: R<4>;
	let mut v1475: R<4>;
	let mut v1480: R<4>;
	let mut v1485: R<4>;
	let mut v1489: R<4>;
	let mut v1595: R<4>;
	let mut v529: R<8>;
	let mut v531: R<4>;
	let mut v532: R<4>;
	let mut v533: R<4>;
	let mut v534: R<4>;
	let mut v539: R<4>;
	let mut v545: R<4>;
	let mut v548: R<4>;
	let mut v779: R<4>;
	let mut v780: R<4>;
	let mut v781: R<4>;
	let mut v786: R<4>;
	let mut v787: R<4>;
	let mut v788: bool;
	let mut v802: R<4>;
	let mut v805: R<4>;
	let mut v806: R<4>;
	let mut v807: bool;
	let mut v799: R<4>;
	let mut v800: R<4>;
	let mut v1233: R<4>;
	let mut v1236: R<4>;
	let mut v1216: R<4>;
	let mut v1218: R<4>;
	let mut v1219: R<4>;
	let mut v1220: f32;
	let mut v1221: R<4>;
	let mut v1222: R<4>;
	let mut v1223: R<4>;
	let mut v1224: R<4>;
	let mut v1225: R<4>;
	let mut v1226: bool;
	let mut v1493: R<4>;
	let mut v1494: R<4>;
	let mut v1495: R<4>;
	let mut v1497: R<4>;
	let mut v1498: bool;
	let mut v1543: i32;
	let mut v299: R<4>;
	let mut v302: R<4>;
	let mut v549: R<4>;
	let mut v550: R<4>;
	let mut v551: R<4>;
	let mut v556: R<4>;
	let mut v558: R<4>;
	let mut v560: R<8>;
	let mut v562: R<8>;
	let mut v564: R<8>;
	let mut v565: R<4>;
	let mut v567: R<4>;
	let mut v568: R<4>;
	let mut v569: R<4>;
	let mut v571: R<4>;
	let mut v572: R<4>;
	let mut v573: R<4>;
	let mut v577: R<4>;
	let mut v579: R<4>;
	let mut v580: R<4>;
	let mut v581: R<4>;
	let mut v583: R<4>;
	let mut v584: R<4>;
	let mut v586: R<4>;
	let mut v591: R<4>;
	let mut v592: bool;
	let mut v790: R<4>;
	let mut v811: R<4>;
	let mut v813: R<8>;
	let mut v815: R<8>;
	let mut v816: u64;
	let mut v818: R<8>;
	let mut v819: R<4>;
	let mut v821: R<4>;
	let mut v822: R<4>;
	let mut v823: R<4>;
	let mut v825: R<4>;
	let mut v826: R<4>;
	let mut v827: R<4>;
	let mut v831: R<4>;
	let mut v833: R<4>;
	let mut v834: R<4>;
	let mut v835: R<4>;
	let mut v837: R<4>;
	let mut v838: R<4>;
	let mut v840: R<4>;
	let mut v845: R<4>;
	let mut v846: bool;
	let mut v886: R<4>;
	let mut v887: R<4>;
	let mut v888: R<4>;
	let mut v889: R<4>;
	let mut v1237: R<4>;
	let mut v1238: R<4>;
	let mut v1239: bool;
	let mut v1321: R<4>;
	let mut v1323: R<4>;
	let mut v1324: R<4>;
	let mut v1328: R<8>;
	let mut v1331: R<4>;
	let mut v1332: R<4>;
	let mut v1333: R<4>;
	let mut v1337: R<4>;
	let mut v1338: R<4>;
	let mut v1339: R<4>;
	let mut v1342: R<4>;
	let mut v1343: R<4>;
	let mut v1501: R<4>;
	let mut v1502: R<4>;
	let mut v1503: R<4>;
	let mut v1505: R<4>;
	let mut v1506: bool;
	let mut v1509: R<4>;
	let mut v597: R<8>;
	let mut v599: R<4>;
	let mut v600: R<4>;
	let mut v601: R<4>;
	let mut v602: R<4>;
	let mut v607: R<4>;
	let mut v613: R<4>;
	let mut v616: R<4>;
	let mut v852: R<8>;
	let mut v854: R<4>;
	let mut v855: R<4>;
	let mut v856: R<4>;
	let mut v857: R<4>;
	let mut v862: R<4>;
	let mut v868: R<4>;
	let mut v871: R<4>;
	let mut v890: bool;
	let mut v1242: R<4>;
	let mut v1244: R<8>;
	let mut v1246: R<8>;
	let mut v1247: u64;
	let mut v1249: R<8>;
	let mut v1250: R<4>;
	let mut v1252: R<4>;
	let mut v1253: R<4>;
	let mut v1254: R<4>;
	let mut v1256: R<4>;
	let mut v1257: R<4>;
	let mut v1258: R<4>;
	let mut v1262: R<4>;
	let mut v1264: R<4>;
	let mut v1265: R<4>;
	let mut v1266: R<4>;
	let mut v1268: R<4>;
	let mut v1269: R<4>;
	let mut v1271: R<4>;
	let mut v1276: R<4>;
	let mut v1277: bool;
	let mut v1344: R<4>;
	let mut v1345: R<4>;
	let mut v1346: bool;
	let mut v1522: R<8>;
	let mut v1524: R<4>;
	let mut v1525: R<4>;
	let mut v1526: R<4>;
	let mut v1527: R<4>;
	let mut v1532: R<4>;
	let mut v1538: R<4>;
	let mut v1510: R<4>;
	let mut v1511: R<4>;
	let mut v1512: R<4>;
	let mut v1517: R<4>;
	let mut v306: R<4>;
	let mut v309: R<4>;
	let mut v617: R<4>;
	let mut v618: R<4>;
	let mut v619: R<4>;
	let mut v624: R<4>;
	let mut v626: R<4>;
	let mut v628: R<8>;
	let mut v630: R<8>;
	let mut v632: R<8>;
	let mut v633: R<4>;
	let mut v635: R<4>;
	let mut v636: R<4>;
	let mut v637: R<4>;
	let mut v639: R<4>;
	let mut v640: R<4>;
	let mut v641: R<4>;
	let mut v645: R<4>;
	let mut v647: R<4>;
	let mut v648: R<4>;
	let mut v649: R<4>;
	let mut v651: R<4>;
	let mut v652: R<4>;
	let mut v654: R<4>;
	let mut v659: R<4>;
	let mut v660: bool;
	let mut v872: R<4>;
	let mut v873: R<4>;
	let mut v874: R<4>;
	let mut v879: R<4>;
	let mut v880: R<4>;
	let mut v881: bool;
	let mut v895: R<4>;
	let mut v898: R<4>;
	let mut v899: R<4>;
	let mut v900: bool;
	let mut v892: R<4>;
	let mut v893: R<4>;
	let mut v1283: R<8>;
	let mut v1285: R<4>;
	let mut v1286: R<4>;
	let mut v1287: R<4>;
	let mut v1288: R<4>;
	let mut v1293: R<4>;
	let mut v1299: R<4>;
	let mut v1302: R<4>;
	let mut v1349: R<4>;
	let mut v312: R<4>;
	let mut v315: R<4>;
	let mut v318: R<4>;
	let mut v321: R<4>;
	let mut v665: R<8>;
	let mut v667: R<4>;
	let mut v668: R<4>;
	let mut v669: R<4>;
	let mut v670: R<4>;
	let mut v675: R<4>;
	let mut v681: R<4>;
	let mut v684: R<4>;
	let mut v883: R<4>;
	let mut v904: R<4>;
	let mut v906: R<8>;
	let mut v908: R<8>;
	let mut v909: u64;
	let mut v911: R<8>;
	let mut v912: R<4>;
	let mut v914: R<4>;
	let mut v915: R<4>;
	let mut v916: R<4>;
	let mut v918: R<4>;
	let mut v919: R<4>;
	let mut v920: R<4>;
	let mut v924: R<4>;
	let mut v926: R<4>;
	let mut v927: R<4>;
	let mut v928: R<4>;
	let mut v930: R<4>;
	let mut v931: R<4>;
	let mut v933: R<4>;
	let mut v938: R<4>;
	let mut v939: bool;
	let mut v979: R<4>;
	let mut v980: R<4>;
	let mut v981: R<4>;
	let mut v982: R<4>;
	let mut v1303: R<4>;
	let mut v1304: R<4>;
	let mut v1305: R<4>;
	let mut v1310: R<4>;
	let mut v1311: R<4>;
	let mut v1312: bool;
	let mut v685: R<4>;
	let mut v686: R<4>;
	let mut v687: R<4>;
	let mut v692: R<4>;
	let mut v693: R<4>;
	let mut v694: bool;
	let mut v945: R<8>;
	let mut v947: R<4>;
	let mut v948: R<4>;
	let mut v949: R<4>;
	let mut v950: R<4>;
	let mut v955: R<4>;
	let mut v961: R<4>;
	let mut v964: R<4>;
	let mut v983: bool;
	let mut v1315: i32;
	let mut v697: R<4>;
	let mut v965: R<4>;
	let mut v966: R<4>;
	let mut v967: R<4>;
	let mut v972: R<4>;
	let mut v973: R<4>;
	let mut v974: bool;
	let mut v1005: R<4>;
	let mut v1008: R<4>;
	let mut v1009: R<4>;
	let mut v1010: bool;
	let mut v985: R<4>;
	let mut v986: R<4>;
	let mut v976: R<4>;
	let mut v1014: R<4>;
	let mut v1016: R<8>;
	let mut v1018: R<8>;
	let mut v1019: u64;
	let mut v1021: R<8>;
	let mut v1022: R<4>;
	let mut v1024: R<4>;
	let mut v1025: R<4>;
	let mut v1026: R<4>;
	let mut v1028: R<4>;
	let mut v1029: R<4>;
	let mut v1030: R<4>;
	let mut v1034: R<4>;
	let mut v1036: R<4>;
	let mut v1037: R<4>;
	let mut v1038: R<4>;
	let mut v1040: R<4>;
	let mut v1041: R<4>;
	let mut v1043: R<4>;
	let mut v1048: R<4>;
	let mut v1049: bool;
	let mut v987: R<4>;
	let mut v989: R<4>;
	let mut v991: R<4>;
	let mut v994: R<4>;
	let mut v995: R<4>;
	let mut v996: f32;
	let mut v997: R<4>;
	let mut v998: R<4>;
	let mut v999: R<4>;
	let mut v1000: R<4>;
	let mut v1001: R<4>;
	let mut v1002: R<4>;
	let mut v1003: bool;
	let mut v1055: R<8>;
	let mut v1057: R<4>;
	let mut v1058: R<4>;
	let mut v1059: R<4>;
	let mut v1060: R<4>;
	let mut v1065: R<4>;
	let mut v1071: R<4>;
	let mut v1074: R<4>;
	let mut v1090: R<4>;
	let mut v1092: R<4>;
	let mut v1094: R<4>;
	let mut v1096: R<4>;
	let mut v1099: R<4>;
	let mut v1103: R<8>;
	let mut v1106: R<4>;
	let mut v1110: R<8>;
	let mut v1113: R<4>;
	let mut v1117: R<8>;
	let mut v1120: R<4>;
	let mut v1124: R<8>;
	let mut v1127: R<4>;
	let mut v1128: R<4>;
	let mut v1129: R<4>;
	let mut v1133: R<4>;
	let mut v1134: R<4>;
	let mut v1135: R<4>;
	let mut v1138: R<4>;
	let mut v1139: R<4>;
	let mut v1140: R<4>;
	let mut v1144: R<4>;
	let mut v1145: R<4>;
	let mut v1146: R<4>;
	let mut v1149: R<4>;
	let mut v1150: R<4>;
	let mut v1151: R<4>;
	let mut v1155: R<4>;
	let mut v1156: R<4>;
	let mut v1157: R<4>;
	let mut v1160: R<4>;
	let mut v1161: R<4>;
	let mut v1162: R<4>;
	let mut v1166: R<4>;
	let mut v1167: R<4>;
	let mut v1168: R<4>;
	let mut v1171: R<4>;
	let mut v1172: R<4>;
	let mut v1075: R<4>;
	let mut v1076: R<4>;
	let mut v1077: R<4>;
	let mut v1082: R<4>;
	let mut v1083: R<4>;
	let mut v1084: bool;
	let mut v1173: R<4>;
	let mut v1174: R<4>;
	let mut v1175: bool;
	let mut v1086: R<4>;
	let mut v1177: R<4>;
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
				v134 = i2ac269fc46db248c(cx, fp.wrapping_add(29184), v124[0], v124[1], v124[2], v124[3], v24.wrapping_add(0u64), v119[0], v119[1], v119[2], v119[3]);
				v137 = v134;
				break 'b14;
			} else {
				v137 = splat(0u32 as u32);
				break 'b14;
			}
		}
		'b17: {
			if ((1u32 < v72)) {
				v141 = i2ac269fc46db248c(cx, fp.wrapping_add(29184), v124[0], v124[1], v124[2], v124[3], v24.wrapping_add(32u64), v119[0], v119[1], v119[2], v119[3]);
				v144 = v141;
				break 'b17;
			} else {
				v144 = splat(0u32 as u32);
				break 'b17;
			}
		}
		'b20: {
			if ((2u32 < v72)) {
				v148 = i2ac269fc46db248c(cx, fp.wrapping_add(29184), v124[0], v124[1], v124[2], v124[3], v24.wrapping_add(64u64), v119[0], v119[1], v119[2], v119[3]);
				v151 = v148;
				break 'b20;
			} else {
				v151 = splat(0u32 as u32);
				break 'b20;
			}
		}
		'b23: {
			if ((3u32 < v72)) {
				v155 = i2ac269fc46db248c(cx, fp.wrapping_add(29184), v124[0], v124[1], v124[2], v124[3], v24.wrapping_add(96u64), v119[0], v119[1], v119[2], v119[3]);
				v158 = v155;
				break 'b23;
			} else {
				v158 = splat(0u32 as u32);
				break 'b23;
			}
		}
		'b26: {
			if ((4u32 < v72)) {
				v162 = i2ac269fc46db248c(cx, fp.wrapping_add(29184), v124[0], v124[1], v124[2], v124[3], v24.wrapping_add(128u64), v119[0], v119[1], v119[2], v119[3]);
				v165 = v162;
				break 'b26;
			} else {
				v165 = splat(0u32 as u32);
				break 'b26;
			}
		}
		'b29: {
			if ((5u32 < v72)) {
				v169 = i2ac269fc46db248c(cx, fp.wrapping_add(29184), v124[0], v124[1], v124[2], v124[3], v24.wrapping_add(160u64), v119[0], v119[1], v119[2], v119[3]);
				v172 = v169;
				break 'b29;
			} else {
				v172 = splat(0u32 as u32);
				break 'b29;
			}
		}
		'b32: {
			if ((6u32 < v72)) {
				v176 = i2ac269fc46db248c(cx, fp.wrapping_add(29184), v124[0], v124[1], v124[2], v124[3], v24.wrapping_add(192u64), v119[0], v119[1], v119[2], v119[3]);
				v179 = v176;
				break 'b32;
			} else {
				v179 = splat(0u32 as u32);
				break 'b32;
			}
		}
		'b35: {
			if ((7u32 < v72)) {
				v183 = i2ac269fc46db248c(cx, fp.wrapping_add(29184), v124[0], v124[1], v124[2], v124[3], v24.wrapping_add(224u64), v119[0], v119[1], v119[2], v119[3]);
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
		'b43: {
			v200 = v199;
			v201 = and_r(v124, v200);
			v202 = bic_r(v124, v200);
			v204 = orr_r(v137, ({ let mut _o = [Z; 4]; let mut r = 0usize; while r < 4 { _o[r] = vshlq_u32(v144.0[r], vdupq_n_s32((((8u32 as u32) % 32) as i32))); r += 1; } R(_o) }));
			v206 = orr_r(v204, ({ let mut _o = [Z; 4]; let mut r = 0usize; while r < 4 { _o[r] = vshlq_u32(v151.0[r], vdupq_n_s32((((16u32 as u32) % 32) as i32))); r += 1; } R(_o) }));
			v209 = bsl_r(v201, orr_r(v206, ({ let mut _o = [Z; 4]; let mut r = 0usize; while r < 4 { _o[r] = vshlq_u32(v158.0[r], vdupq_n_s32((((24u32 as u32) % 32) as i32))); r += 1; } R(_o) })), splat(0u32 as u32));
			v211 = orr_r(v165, ({ let mut _o = [Z; 4]; let mut r = 0usize; while r < 4 { _o[r] = vshlq_u32(v172.0[r], vdupq_n_s32((((8u32 as u32) % 32) as i32))); r += 1; } R(_o) }));
			v213 = orr_r(v211, ({ let mut _o = [Z; 4]; let mut r = 0usize; while r < 4 { _o[r] = vshlq_u32(v179.0[r], vdupq_n_s32((((16u32 as u32) % 32) as i32))); r += 1; } R(_o) }));
			v216 = bsl_r(v201, orr_r(v213, ({ let mut _o = [Z; 4]; let mut r = 0usize; while r < 4 { _o[r] = vshlq_u32(v186.0[r], vdupq_n_s32((((24u32 as u32) % 32) as i32))); r += 1; } R(_o) })), splat(0u32 as u32));
			v217 = any(&v202);
			if v217 {
				v221 = bsl_r(v202, orr_r(v137, ({ let mut _o = [Z; 4]; let mut r = 0usize; while r < 4 { _o[r] = vshlq_u32(v144.0[r], vdupq_n_s32((((16u32 as u32) % 32) as i32))); r += 1; } R(_o) })), splat(0u32 as u32));
				v224 = bsl_r(v202, orr_r(v151, ({ let mut _o = [Z; 4]; let mut r = 0usize; while r < 4 { _o[r] = vshlq_u32(v158.0[r], vdupq_n_s32((((16u32 as u32) % 32) as i32))); r += 1; } R(_o) })), splat(0u32 as u32));
				v227 = bsl_r(v202, orr_r(v165, ({ let mut _o = [Z; 4]; let mut r = 0usize; while r < 4 { _o[r] = vshlq_u32(v172.0[r], vdupq_n_s32((((16u32 as u32) % 32) as i32))); r += 1; } R(_o) })), splat(0u32 as u32));
				v230 = bsl_r(v202, orr_r(v179, ({ let mut _o = [Z; 4]; let mut r = 0usize; while r < 4 { _o[r] = vshlq_u32(v186.0[r], vdupq_n_s32((((16u32 as u32) % 32) as i32))); r += 1; } R(_o) })), splat(0u32 as u32));
				if ((!v129)) {
					'b48: {
						if ((8u32 < v72)) {
							v257 = i2ac269fc46db248c(cx, fp.wrapping_add(29184), v202[0], v202[1], v202[2], v202[3], v24.wrapping_add(256u64), v119[0], v119[1], v119[2], v119[3]);
							v260 = v257;
							break 'b48;
						} else {
							v260 = splat(0u32 as u32);
							break 'b48;
						}
					}
					'b57: {
						if ((9u32 < v72)) {
							v264 = i2ac269fc46db248c(cx, fp.wrapping_add(29184), v202[0], v202[1], v202[2], v202[3], v24.wrapping_add(288u64), v119[0], v119[1], v119[2], v119[3]);
							v267 = v264;
							break 'b57;
						} else {
							v267 = splat(0u32 as u32);
							break 'b57;
						}
					}
					'b72: {
						if ((10u32 < v72)) {
							v271 = i2ac269fc46db248c(cx, fp.wrapping_add(29184), v202[0], v202[1], v202[2], v202[3], v24.wrapping_add(320u64), v119[0], v119[1], v119[2], v119[3]);
							v274 = v271;
							break 'b72;
						} else {
							v274 = splat(0u32 as u32);
							break 'b72;
						}
					}
					'b87: {
						if ((11u32 < v72)) {
							v278 = i2ac269fc46db248c(cx, fp.wrapping_add(29184), v202[0], v202[1], v202[2], v202[3], v24.wrapping_add(352u64), v119[0], v119[1], v119[2], v119[3]);
							v281 = v278;
							break 'b87;
						} else {
							v281 = splat(0u32 as u32);
							break 'b87;
						}
					}
					'b106: {
						if ((12u32 < v72)) {
							v285 = i2ac269fc46db248c(cx, fp.wrapping_add(29184), v202[0], v202[1], v202[2], v202[3], v24.wrapping_add(384u64), v119[0], v119[1], v119[2], v119[3]);
							v288 = v285;
							break 'b106;
						} else {
							v288 = splat(0u32 as u32);
							break 'b106;
						}
					}
					'b131: {
						if ((13u32 < v72)) {
							v292 = i2ac269fc46db248c(cx, fp.wrapping_add(29184), v202[0], v202[1], v202[2], v202[3], v24.wrapping_add(416u64), v119[0], v119[1], v119[2], v119[3]);
							v295 = v292;
							break 'b131;
						} else {
							v295 = splat(0u32 as u32);
							break 'b131;
						}
					}
					'b158: {
						if ((14u32 < v72)) {
							v299 = i2ac269fc46db248c(cx, fp.wrapping_add(29184), v202[0], v202[1], v202[2], v202[3], v24.wrapping_add(448u64), v119[0], v119[1], v119[2], v119[3]);
							v302 = v299;
							break 'b158;
						} else {
							v302 = splat(0u32 as u32);
							break 'b158;
						}
					}
					'b182: {
						if ((15u32 < v72)) {
							v306 = i2ac269fc46db248c(cx, fp.wrapping_add(29184), v202[0], v202[1], v202[2], v202[3], v24.wrapping_add(480u64), v119[0], v119[1], v119[2], v119[3]);
							v309 = v306;
							break 'b182;
						} else {
							v309 = splat(0u32 as u32);
							break 'b182;
						}
					}
					v312 = bsl_r(v202, orr_r(v260, ({ let mut _o = [Z; 4]; let mut r = 0usize; while r < 4 { _o[r] = vshlq_u32(v267.0[r], vdupq_n_s32((((16u32 as u32) % 32) as i32))); r += 1; } R(_o) })), splat(0u32 as u32));
					v315 = bsl_r(v202, orr_r(v274, ({ let mut _o = [Z; 4]; let mut r = 0usize; while r < 4 { _o[r] = vshlq_u32(v281.0[r], vdupq_n_s32((((16u32 as u32) % 32) as i32))); r += 1; } R(_o) })), splat(0u32 as u32));
					v318 = bsl_r(v202, orr_r(v288, ({ let mut _o = [Z; 4]; let mut r = 0usize; while r < 4 { _o[r] = vshlq_u32(v295.0[r], vdupq_n_s32((((16u32 as u32) % 32) as i32))); r += 1; } R(_o) })), splat(0u32 as u32));
					v321 = bsl_r(v202, orr_r(v302, ({ let mut _o = [Z; 4]; let mut r = 0usize; while r < 4 { _o[r] = vshlq_u32(v309.0[r], vdupq_n_s32((((16u32 as u32) % 32) as i32))); r += 1; } R(_o) })), splat(0u32 as u32));
					(v234, v235, v236, v237, v238, v239, v240, v241) = (v221, v224, v227, v230, v312, v315, v318, v321);
					break 'b43;
				} else {
					(v234, v235, v236, v237, v238, v239, v240, v241) = (v221, v224, v227, v230, splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32));
					break 'b43;
				}
			} else {
				(v234, v235, v236, v237, v238, v239, v240, v241) = (splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32));
				break 'b43;
			}
		}
		'b50: {
			v245 = ld_u32((0u64.wrapping_add((v31 as u64))) as *const u8, ix_on(v124, v117), 4);
			v246 = add_r(v117, splat(1u32 as u32));
			v250 = ld_u32((0u64.wrapping_add((v31 as u64))) as *const u8, ix_on(v124, v246), 4);
			v251 = any(&v201);
			if v251 {
				(v328, v329, v330, v331, v332, v333, v334, v335, v336, v337, v338, v339, v340, v341) = (v201, v245, v43, splat(if v66 { u32::MAX } else { 0 }), splat(if v66 { u32::MAX } else { 0 }), splat(if v66 { u32::MAX } else { 0 }), splat(if v66 { u32::MAX } else { 0 }), splat(if v66 { u32::MAX } else { 0 }), splat(if v66 { u32::MAX } else { 0 }), splat(if v66 { u32::MAX } else { 0 }), splat(if v66 { u32::MAX } else { 0 }), splat(f32::from_bits(0u32).to_bits()), splat(f32::from_bits(0u32).to_bits()), splat(if false { u32::MAX } else { 0 }));
				'l49: loop {
					'b60: {
						v342 = any(&v328);
						if v342 {
							v350 = add_r(v329, splat(4u32 as u32));
							v352 = cle_r(v350, v250);
							v353 = and_r(v328, v352);
							v354 = any(&v353);
							if v354 {
								v358 = mul64(cat_w(v329, R([vdupq_n_u32(0); 4])), splat64(4u64 as u64));
								v360 = ld_u32((0u64.wrapping_add((v32 as u64))) as *const u8, ix_on(v353, v329), 4);
								v361 = add_r(v329, splat(1u32 as u32));
								v363 = mul64(cat_w(v361, R([vdupq_n_u32(0); 4])), splat64(4u64 as u64));
								v365 = ld_u32((0u64.wrapping_add((v32 as u64))) as *const u8, ix_on(v353, v361), 4);
								v366 = add_r(v329, splat(2u32 as u32));
								v368 = mul64(cat_w(v366, R([vdupq_n_u32(0); 4])), splat64(4u64 as u64));
								v370 = ld_u32((0u64.wrapping_add((v32 as u64))) as *const u8, ix_on(v353, v366), 4);
								v371 = add_r(v329, splat(3u32 as u32));
								v373 = mul64(cat_w(v371, R([vdupq_n_u32(0); 4])), splat64(4u64 as u64));
								v375 = ld_u32((0u64.wrapping_add((v32 as u64))) as *const u8, ix_on(v353, v371), 4);
								(v378, v379, v380, v381, v382, v383, v384, v385, v386, v387) = (v353, splat(0u32 as u32), v360, v365, v370, v375, v331, v332, v333, v334);
								'l65: loop {
									'b83: {
										v388 = any(&v378);
										if v388 {
											'b88: {
												v401 = (words4(clt_r(v379, splat(v74 as u32)))[first(&v378) & 15] != 0);
												if v401 {
													v405 = bsl_r(v378, ({ let mut _o = [Z; 4]; let mut r = 0usize; while r < 4 { _o[r] = vcgeq_s32(vreinterpretq_s32_u32(v380.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r])); r += 1; } R(_o) }), splat(if v401 { u32::MAX } else { 0 }));
													v408 = v405;
													break 'b88;
												} else {
													v408 = splat(if v401 { u32::MAX } else { 0 });
													break 'b88;
												}
											}
											v410 = and_r(v408, ({ let mut _o = [Z; 4]; let mut r = 0usize; while r < 4 { _o[r] = vcgeq_s32(vreinterpretq_s32_u32(v381.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r])); r += 1; } R(_o) }));
											v412 = and_r(v410, ({ let mut _o = [Z; 4]; let mut r = 0usize; while r < 4 { _o[r] = vcgeq_s32(vreinterpretq_s32_u32(v382.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r])); r += 1; } R(_o) }));
											v415 = and_r(v412, ({ let mut _o = [Z; 4]; let mut r = 0usize; while r < 4 { _o[r] = vcgeq_s32(vreinterpretq_s32_u32(v383.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r])); r += 1; } R(_o) }));
											v416 = and_r(v378, v415);
											v417 = any(&v416);
											if v417 {
												'b120: {
													v420 = mul_r(v380, splat(2u32 as u32));
													v422 = mul64(cat_w(v420, R([vdupq_n_u32(0); 4])), splat64(8u64 as u64));
													v424 = ld_u64((0u64.wrapping_add((v29 as u64))) as *const u8, ix_on(v416, v420), 8);
													v425 = v29.wrapping_add(8u64);
													v427 = ld_u64((0u64.wrapping_add((v425 as u64))) as *const u8, ix_on(v416, v420), 8);
													v428 = lo::<4, 8>(v424);
													v430 = lo::<4, 8>(shr64(v424, (32u64 as u32) % 64));
													v431 = and_r(v428, splat(65535u32 as u32));
													v432 = { let mut _o = [Z; 4]; let mut r = 0usize; while r < 4 { _o[r] = vshlq_u32(v428.0[r], vdupq_n_s32(-(((24u32 as u32) % 32) as i32))); r += 1; } R(_o) };
													v434 = clt_r(v431, splat(4u32 as u32));
													v435 = bic_r(v416, v434);
													v436 = bsl_r(v435, v216, v209);
													v440 = and_r(({ let mut _o = [Z; 4]; let mut r = 0usize; while r < 4 { _o[r] = vshlq_u32(v436.0[r], vnegq_s32(vreinterpretq_s32_u32(vandq_u32(({ let mut _o = [Z; 4]; let mut r = 0usize; while r < 4 { _o[r] = vshlq_u32(and_r(v431, splat(3u32 as u32)).0[r], vdupq_n_s32((((3u32 as u32) % 32) as i32))); r += 1; } R(_o) }).0[r], vdupq_n_u32(31))))); r += 1; } R(_o) }), splat(255u32 as u32));
													v442 = clt_r(v432, splat(2u32 as u32));
													v443 = and_r(v416, v442);
													v444 = bic_r(v416, v442);
													v446 = ceq_r(v432, splat(1u32 as u32));
													v447 = bic_r(v443, v446);
													v449 = and_r(clt_r(v440, v430), splat(1));
													v454 = bsl_r(v443, cne_r(bsl_r(v447, and_r(ceq_r(v440, v430), splat(1)), v449), R([vdupq_n_u32(0); 4])), v384);
													v455 = any(&v444);
													if v455 {
														v461 = add64(splat64(v30 as u64), mul64(cat_w(mul_r(v430, splat(16u32 as u32)), R([vdupq_n_u32(0); 4])), splat64(4u64 as u64)));
														v463 = and_r(v440, splat(0xffff));
														v464 = clt_r(v463, splat(512u32 as u32));
														v465 = v464;
														v466 = and_r(v444, v465);
														v471 = lda_u32(add64(v461, mul64(cat_w(({ let mut _o = [Z; 4]; let mut r = 0usize; while r < 4 { _o[r] = vshlq_u32(v463.0[r], vdupq_n_s32(-(((5u32 as u32) % 32) as i32))); r += 1; } R(_o) }), R([vdupq_n_u32(0); 4])), splat64(4u64 as u64))), v466);
														v477 = bsl_r(v444, and_r(v464, cne_r(and_r(({ let mut _o = [Z; 4]; let mut r = 0usize; while r < 4 { _o[r] = vshlq_u32(v471.0[r], vnegq_s32(vreinterpretq_s32_u32(vandq_u32(and_r(v463, splat(31u32 as u32)).0[r], vdupq_n_u32(31))))); r += 1; } R(_o) }), splat(1u32 as u32)), splat(0u32 as u32))), v454);
														v480 = v477;
														break 'b120;
													} else {
														v480 = v454;
														break 'b120;
													}
												}
												'b145: {
													v481 = v480;
													v482 = bic_r(v416, v481);
													v483 = lo::<4, 8>(v427);
													v488 = bsl_r(v416, bsl_r(v482, (lo::<4, 8>(shr64(v427, (32u64 as u32) % 64))), v483), v380);
													v490 = mul_r(v381, splat(2u32 as u32));
													v492 = mul64(cat_w(v490, R([vdupq_n_u32(0); 4])), splat64(8u64 as u64));
													v494 = ld_u64((0u64.wrapping_add((v29 as u64))) as *const u8, ix_on(v416, v490), 8);
													v496 = ld_u64((0u64.wrapping_add((v425 as u64))) as *const u8, ix_on(v416, v490), 8);
													v497 = lo::<4, 8>(v494);
													v499 = lo::<4, 8>(shr64(v494, (32u64 as u32) % 64));
													v500 = and_r(v497, splat(65535u32 as u32));
													v501 = { let mut _o = [Z; 4]; let mut r = 0usize; while r < 4 { _o[r] = vshlq_u32(v497.0[r], vdupq_n_s32(-(((24u32 as u32) % 32) as i32))); r += 1; } R(_o) };
													v503 = clt_r(v500, splat(4u32 as u32));
													v504 = bic_r(v416, v503);
													v505 = bsl_r(v504, v216, v209);
													v509 = and_r(({ let mut _o = [Z; 4]; let mut r = 0usize; while r < 4 { _o[r] = vshlq_u32(v505.0[r], vnegq_s32(vreinterpretq_s32_u32(vandq_u32(({ let mut _o = [Z; 4]; let mut r = 0usize; while r < 4 { _o[r] = vshlq_u32(and_r(v500, splat(3u32 as u32)).0[r], vdupq_n_s32((((3u32 as u32) % 32) as i32))); r += 1; } R(_o) }).0[r], vdupq_n_u32(31))))); r += 1; } R(_o) }), splat(255u32 as u32));
													v511 = clt_r(v501, splat(2u32 as u32));
													v512 = and_r(v416, v511);
													v513 = bic_r(v416, v511);
													v515 = ceq_r(v501, splat(1u32 as u32));
													v516 = bic_r(v512, v515);
													v518 = and_r(clt_r(v509, v499), splat(1));
													v523 = bsl_r(v512, cne_r(bsl_r(v516, and_r(ceq_r(v509, v499), splat(1)), v518), R([vdupq_n_u32(0); 4])), v385);
													v524 = any(&v513);
													if v524 {
														v529 = add64(splat64(v30 as u64), mul64(cat_w(mul_r(v499, splat(16u32 as u32)), R([vdupq_n_u32(0); 4])), splat64(4u64 as u64)));
														v531 = and_r(v509, splat(0xffff));
														v532 = clt_r(v531, splat(512u32 as u32));
														v533 = v532;
														v534 = and_r(v513, v533);
														v539 = lda_u32(add64(v529, mul64(cat_w(({ let mut _o = [Z; 4]; let mut r = 0usize; while r < 4 { _o[r] = vshlq_u32(v531.0[r], vdupq_n_s32(-(((5u32 as u32) % 32) as i32))); r += 1; } R(_o) }), R([vdupq_n_u32(0); 4])), splat64(4u64 as u64))), v534);
														v545 = bsl_r(v513, and_r(v532, cne_r(and_r(({ let mut _o = [Z; 4]; let mut r = 0usize; while r < 4 { _o[r] = vshlq_u32(v539.0[r], vnegq_s32(vreinterpretq_s32_u32(vandq_u32(and_r(v531, splat(31u32 as u32)).0[r], vdupq_n_u32(31))))); r += 1; } R(_o) }), splat(1u32 as u32)), splat(0u32 as u32))), v523);
														v548 = v545;
														break 'b145;
													} else {
														v548 = v523;
														break 'b145;
													}
												}
												'b174: {
													v549 = v548;
													v550 = bic_r(v416, v549);
													v551 = lo::<4, 8>(v496);
													v556 = bsl_r(v416, bsl_r(v550, (lo::<4, 8>(shr64(v496, (32u64 as u32) % 64))), v551), v381);
													v558 = mul_r(v382, splat(2u32 as u32));
													v560 = mul64(cat_w(v558, R([vdupq_n_u32(0); 4])), splat64(8u64 as u64));
													v562 = ld_u64((0u64.wrapping_add((v29 as u64))) as *const u8, ix_on(v416, v558), 8);
													v564 = ld_u64((0u64.wrapping_add((v425 as u64))) as *const u8, ix_on(v416, v558), 8);
													v565 = lo::<4, 8>(v562);
													v567 = lo::<4, 8>(shr64(v562, (32u64 as u32) % 64));
													v568 = and_r(v565, splat(65535u32 as u32));
													v569 = { let mut _o = [Z; 4]; let mut r = 0usize; while r < 4 { _o[r] = vshlq_u32(v565.0[r], vdupq_n_s32(-(((24u32 as u32) % 32) as i32))); r += 1; } R(_o) };
													v571 = clt_r(v568, splat(4u32 as u32));
													v572 = bic_r(v416, v571);
													v573 = bsl_r(v572, v216, v209);
													v577 = and_r(({ let mut _o = [Z; 4]; let mut r = 0usize; while r < 4 { _o[r] = vshlq_u32(v573.0[r], vnegq_s32(vreinterpretq_s32_u32(vandq_u32(({ let mut _o = [Z; 4]; let mut r = 0usize; while r < 4 { _o[r] = vshlq_u32(and_r(v568, splat(3u32 as u32)).0[r], vdupq_n_s32((((3u32 as u32) % 32) as i32))); r += 1; } R(_o) }).0[r], vdupq_n_u32(31))))); r += 1; } R(_o) }), splat(255u32 as u32));
													v579 = clt_r(v569, splat(2u32 as u32));
													v580 = and_r(v416, v579);
													v581 = bic_r(v416, v579);
													v583 = ceq_r(v569, splat(1u32 as u32));
													v584 = bic_r(v580, v583);
													v586 = and_r(clt_r(v577, v567), splat(1));
													v591 = bsl_r(v580, cne_r(bsl_r(v584, and_r(ceq_r(v577, v567), splat(1)), v586), R([vdupq_n_u32(0); 4])), v386);
													v592 = any(&v581);
													if v592 {
														v597 = add64(splat64(v30 as u64), mul64(cat_w(mul_r(v567, splat(16u32 as u32)), R([vdupq_n_u32(0); 4])), splat64(4u64 as u64)));
														v599 = and_r(v577, splat(0xffff));
														v600 = clt_r(v599, splat(512u32 as u32));
														v601 = v600;
														v602 = and_r(v581, v601);
														v607 = lda_u32(add64(v597, mul64(cat_w(({ let mut _o = [Z; 4]; let mut r = 0usize; while r < 4 { _o[r] = vshlq_u32(v599.0[r], vdupq_n_s32(-(((5u32 as u32) % 32) as i32))); r += 1; } R(_o) }), R([vdupq_n_u32(0); 4])), splat64(4u64 as u64))), v602);
														v613 = bsl_r(v581, and_r(v600, cne_r(and_r(({ let mut _o = [Z; 4]; let mut r = 0usize; while r < 4 { _o[r] = vshlq_u32(v607.0[r], vnegq_s32(vreinterpretq_s32_u32(vandq_u32(and_r(v599, splat(31u32 as u32)).0[r], vdupq_n_u32(31))))); r += 1; } R(_o) }), splat(1u32 as u32)), splat(0u32 as u32))), v591);
														v616 = v613;
														break 'b174;
													} else {
														v616 = v591;
														break 'b174;
													}
												}
												'b191: {
													v617 = v616;
													v618 = bic_r(v416, v617);
													v619 = lo::<4, 8>(v564);
													v624 = bsl_r(v416, bsl_r(v618, (lo::<4, 8>(shr64(v564, (32u64 as u32) % 64))), v619), v382);
													v626 = mul_r(v383, splat(2u32 as u32));
													v628 = mul64(cat_w(v626, R([vdupq_n_u32(0); 4])), splat64(8u64 as u64));
													v630 = ld_u64((0u64.wrapping_add((v29 as u64))) as *const u8, ix_on(v416, v626), 8);
													v632 = ld_u64((0u64.wrapping_add((v425 as u64))) as *const u8, ix_on(v416, v626), 8);
													v633 = lo::<4, 8>(v630);
													v635 = lo::<4, 8>(shr64(v630, (32u64 as u32) % 64));
													v636 = and_r(v633, splat(65535u32 as u32));
													v637 = { let mut _o = [Z; 4]; let mut r = 0usize; while r < 4 { _o[r] = vshlq_u32(v633.0[r], vdupq_n_s32(-(((24u32 as u32) % 32) as i32))); r += 1; } R(_o) };
													v639 = clt_r(v636, splat(4u32 as u32));
													v640 = bic_r(v416, v639);
													v641 = bsl_r(v640, v216, v209);
													v645 = and_r(({ let mut _o = [Z; 4]; let mut r = 0usize; while r < 4 { _o[r] = vshlq_u32(v641.0[r], vnegq_s32(vreinterpretq_s32_u32(vandq_u32(({ let mut _o = [Z; 4]; let mut r = 0usize; while r < 4 { _o[r] = vshlq_u32(and_r(v636, splat(3u32 as u32)).0[r], vdupq_n_s32((((3u32 as u32) % 32) as i32))); r += 1; } R(_o) }).0[r], vdupq_n_u32(31))))); r += 1; } R(_o) }), splat(255u32 as u32));
													v647 = clt_r(v637, splat(2u32 as u32));
													v648 = and_r(v416, v647);
													v649 = bic_r(v416, v647);
													v651 = ceq_r(v637, splat(1u32 as u32));
													v652 = bic_r(v648, v651);
													v654 = and_r(clt_r(v645, v635), splat(1));
													v659 = bsl_r(v648, cne_r(bsl_r(v652, and_r(ceq_r(v645, v635), splat(1)), v654), R([vdupq_n_u32(0); 4])), v387);
													v660 = any(&v649);
													if v660 {
														v665 = add64(splat64(v30 as u64), mul64(cat_w(mul_r(v635, splat(16u32 as u32)), R([vdupq_n_u32(0); 4])), splat64(4u64 as u64)));
														v667 = and_r(v645, splat(0xffff));
														v668 = clt_r(v667, splat(512u32 as u32));
														v669 = v668;
														v670 = and_r(v649, v669);
														v675 = lda_u32(add64(v665, mul64(cat_w(({ let mut _o = [Z; 4]; let mut r = 0usize; while r < 4 { _o[r] = vshlq_u32(v667.0[r], vdupq_n_s32(-(((5u32 as u32) % 32) as i32))); r += 1; } R(_o) }), R([vdupq_n_u32(0); 4])), splat64(4u64 as u64))), v670);
														v681 = bsl_r(v649, and_r(v668, cne_r(and_r(({ let mut _o = [Z; 4]; let mut r = 0usize; while r < 4 { _o[r] = vshlq_u32(v675.0[r], vnegq_s32(vreinterpretq_s32_u32(vandq_u32(and_r(v667, splat(31u32 as u32)).0[r], vdupq_n_u32(31))))); r += 1; } R(_o) }), splat(1u32 as u32)), splat(0u32 as u32))), v659);
														v684 = v681;
														break 'b191;
													} else {
														v684 = v659;
														break 'b191;
													}
												}
												v685 = v684;
												v686 = bic_r(v416, v685);
												v687 = lo::<4, 8>(v632);
												v692 = bsl_r(v416, bsl_r(v686, (lo::<4, 8>(shr64(v632, (32u64 as u32) % 64))), v687), v383);
												v693 = bic_r(v416, v123);
												v694 = any(&v693);
												if v694 {
													v697 = bsl_r(v693, add_r(v379, splat(1u32 as u32)), v379);
													(v378, v379, v380, v381, v382, v383, v384, v385, v386, v387) = (v693, v697, v488, v556, v624, v692, v480, v548, v616, v684);
													continue 'l65;
												} else {
													(v390, v391, v392, v393, v394, v395, v396, v397) = (v488, v556, v624, v692, v480, v548, v616, v684);
													break 'b83;
												}
											} else {
												(v390, v391, v392, v393, v394, v395, v396, v397) = (v380, v381, v382, v383, v384, v385, v386, v387);
												break 'b83;
											}
										} else {
											(v390, v391, v392, v393, v394, v395, v396, v397) = (v380, v381, v382, v383, v384, v385, v386, v387);
											break 'b83;
										}
									}
									v398 = bic_r(v353, v123);
									(v700, v701, v702, v703) = (v398, v379, v390, v335);
									'l89: loop {
										'b111: {
											v704 = any(&v700);
											if v704 {
												v709 = clt_r(v701, splat(v74 as u32));
												v712 = and_r(v709, ({ let mut _o = [Z; 4]; let mut r = 0usize; while r < 4 { _o[r] = vcgeq_s32(vreinterpretq_s32_u32(v702.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r])); r += 1; } R(_o) }));
												v713 = and_r(v700, v712);
												v714 = any(&v713);
												if v714 {
													'b134: {
														v718 = mul_r(v702, splat(2u32 as u32));
														v720 = mul64(cat_w(v718, R([vdupq_n_u32(0); 4])), splat64(8u64 as u64));
														v722 = ld_u64((0u64.wrapping_add((v29 as u64))) as *const u8, ix_on(v713, v718), 8);
														v723 = v29.wrapping_add(8u64);
														v725 = ld_u64((0u64.wrapping_add((v723 as u64))) as *const u8, ix_on(v713, v718), 8);
														v726 = lo::<4, 8>(v722);
														v728 = lo::<4, 8>(shr64(v722, (32u64 as u32) % 64));
														v729 = and_r(v726, splat(65535u32 as u32));
														v730 = { let mut _o = [Z; 4]; let mut r = 0usize; while r < 4 { _o[r] = vshlq_u32(v726.0[r], vdupq_n_s32(-(((24u32 as u32) % 32) as i32))); r += 1; } R(_o) };
														v732 = clt_r(v729, splat(4u32 as u32));
														v733 = bic_r(v713, v732);
														v734 = bsl_r(v733, v216, v209);
														v738 = and_r(({ let mut _o = [Z; 4]; let mut r = 0usize; while r < 4 { _o[r] = vshlq_u32(v734.0[r], vnegq_s32(vreinterpretq_s32_u32(vandq_u32(({ let mut _o = [Z; 4]; let mut r = 0usize; while r < 4 { _o[r] = vshlq_u32(and_r(v729, splat(3u32 as u32)).0[r], vdupq_n_s32((((3u32 as u32) % 32) as i32))); r += 1; } R(_o) }).0[r], vdupq_n_u32(31))))); r += 1; } R(_o) }), splat(255u32 as u32));
														v740 = clt_r(v730, splat(2u32 as u32));
														v741 = and_r(v713, v740);
														v742 = bic_r(v713, v740);
														v744 = ceq_r(v730, splat(1u32 as u32));
														v745 = bic_r(v741, v744);
														v747 = and_r(clt_r(v738, v728), splat(1));
														v752 = bsl_r(v741, cne_r(bsl_r(v745, and_r(ceq_r(v738, v728), splat(1)), v747), R([vdupq_n_u32(0); 4])), v703);
														v753 = any(&v742);
														if v753 {
															v759 = add64(splat64(v30 as u64), mul64(cat_w(mul_r(v728, splat(16u32 as u32)), R([vdupq_n_u32(0); 4])), splat64(4u64 as u64)));
															v761 = and_r(v738, splat(0xffff));
															v762 = clt_r(v761, splat(512u32 as u32));
															v763 = v762;
															v764 = and_r(v742, v763);
															v769 = lda_u32(add64(v759, mul64(cat_w(({ let mut _o = [Z; 4]; let mut r = 0usize; while r < 4 { _o[r] = vshlq_u32(v761.0[r], vdupq_n_s32(-(((5u32 as u32) % 32) as i32))); r += 1; } R(_o) }), R([vdupq_n_u32(0); 4])), splat64(4u64 as u64))), v764);
															v775 = bsl_r(v742, and_r(v762, cne_r(and_r(({ let mut _o = [Z; 4]; let mut r = 0usize; while r < 4 { _o[r] = vshlq_u32(v769.0[r], vnegq_s32(vreinterpretq_s32_u32(vandq_u32(and_r(v761, splat(31u32 as u32)).0[r], vdupq_n_u32(31))))); r += 1; } R(_o) }), splat(1u32 as u32)), splat(0u32 as u32))), v752);
															v778 = v775;
															break 'b134;
														} else {
															v778 = v752;
															break 'b134;
														}
													}
													v779 = v778;
													v780 = bic_r(v713, v779);
													v781 = lo::<4, 8>(v725);
													v786 = bsl_r(v713, bsl_r(v780, (lo::<4, 8>(shr64(v725, (32u64 as u32) % 64))), v781), v702);
													v787 = bic_r(v713, v123);
													v788 = any(&v787);
													if v788 {
														v790 = add_r(v701, splat(1u32 as u32));
														(v700, v701, v702, v703) = (v787, v790, v786, v778);
														continue 'l89;
													} else {
														(v706, v707) = (v786, v778);
														break 'b111;
													}
												} else {
													(v706, v707) = (v702, v703);
													break 'b111;
												}
											} else {
												(v706, v707) = (v702, v703);
												break 'b111;
											}
										}
										(v793, v794, v795, v796) = (v398, v379, v391, v336);
										'l123: loop {
											'b150: {
												v797 = any(&v793);
												if v797 {
													v802 = clt_r(v794, splat(v74 as u32));
													v805 = and_r(v802, ({ let mut _o = [Z; 4]; let mut r = 0usize; while r < 4 { _o[r] = vcgeq_s32(vreinterpretq_s32_u32(v795.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r])); r += 1; } R(_o) }));
													v806 = and_r(v793, v805);
													v807 = any(&v806);
													if v807 {
														'b175: {
															v811 = mul_r(v795, splat(2u32 as u32));
															v813 = mul64(cat_w(v811, R([vdupq_n_u32(0); 4])), splat64(8u64 as u64));
															v815 = ld_u64((0u64.wrapping_add((v29 as u64))) as *const u8, ix_on(v806, v811), 8);
															v816 = v29.wrapping_add(8u64);
															v818 = ld_u64((0u64.wrapping_add((v816 as u64))) as *const u8, ix_on(v806, v811), 8);
															v819 = lo::<4, 8>(v815);
															v821 = lo::<4, 8>(shr64(v815, (32u64 as u32) % 64));
															v822 = and_r(v819, splat(65535u32 as u32));
															v823 = { let mut _o = [Z; 4]; let mut r = 0usize; while r < 4 { _o[r] = vshlq_u32(v819.0[r], vdupq_n_s32(-(((24u32 as u32) % 32) as i32))); r += 1; } R(_o) };
															v825 = clt_r(v822, splat(4u32 as u32));
															v826 = bic_r(v806, v825);
															v827 = bsl_r(v826, v216, v209);
															v831 = and_r(({ let mut _o = [Z; 4]; let mut r = 0usize; while r < 4 { _o[r] = vshlq_u32(v827.0[r], vnegq_s32(vreinterpretq_s32_u32(vandq_u32(({ let mut _o = [Z; 4]; let mut r = 0usize; while r < 4 { _o[r] = vshlq_u32(and_r(v822, splat(3u32 as u32)).0[r], vdupq_n_s32((((3u32 as u32) % 32) as i32))); r += 1; } R(_o) }).0[r], vdupq_n_u32(31))))); r += 1; } R(_o) }), splat(255u32 as u32));
															v833 = clt_r(v823, splat(2u32 as u32));
															v834 = and_r(v806, v833);
															v835 = bic_r(v806, v833);
															v837 = ceq_r(v823, splat(1u32 as u32));
															v838 = bic_r(v834, v837);
															v840 = and_r(clt_r(v831, v821), splat(1));
															v845 = bsl_r(v834, cne_r(bsl_r(v838, and_r(ceq_r(v831, v821), splat(1)), v840), R([vdupq_n_u32(0); 4])), v796);
															v846 = any(&v835);
															if v846 {
																v852 = add64(splat64(v30 as u64), mul64(cat_w(mul_r(v821, splat(16u32 as u32)), R([vdupq_n_u32(0); 4])), splat64(4u64 as u64)));
																v854 = and_r(v831, splat(0xffff));
																v855 = clt_r(v854, splat(512u32 as u32));
																v856 = v855;
																v857 = and_r(v835, v856);
																v862 = lda_u32(add64(v852, mul64(cat_w(({ let mut _o = [Z; 4]; let mut r = 0usize; while r < 4 { _o[r] = vshlq_u32(v854.0[r], vdupq_n_s32(-(((5u32 as u32) % 32) as i32))); r += 1; } R(_o) }), R([vdupq_n_u32(0); 4])), splat64(4u64 as u64))), v857);
																v868 = bsl_r(v835, and_r(v855, cne_r(and_r(({ let mut _o = [Z; 4]; let mut r = 0usize; while r < 4 { _o[r] = vshlq_u32(v862.0[r], vnegq_s32(vreinterpretq_s32_u32(vandq_u32(and_r(v854, splat(31u32 as u32)).0[r], vdupq_n_u32(31))))); r += 1; } R(_o) }), splat(1u32 as u32)), splat(0u32 as u32))), v845);
																v871 = v868;
																break 'b175;
															} else {
																v871 = v845;
																break 'b175;
															}
														}
														v872 = v871;
														v873 = bic_r(v806, v872);
														v874 = lo::<4, 8>(v818);
														v879 = bsl_r(v806, bsl_r(v873, (lo::<4, 8>(shr64(v818, (32u64 as u32) % 64))), v874), v795);
														v880 = bic_r(v806, v123);
														v881 = any(&v880);
														if v881 {
															v883 = add_r(v794, splat(1u32 as u32));
															(v793, v794, v795, v796) = (v880, v883, v879, v871);
															continue 'l123;
														} else {
															(v799, v800) = (v879, v871);
															break 'b150;
														}
													} else {
														(v799, v800) = (v795, v796);
														break 'b150;
													}
												} else {
													(v799, v800) = (v795, v796);
													break 'b150;
												}
											}
											(v886, v887, v888, v889) = (v398, v379, v392, v337);
											'l163: loop {
												'b189: {
													v890 = any(&v886);
													if v890 {
														v895 = clt_r(v887, splat(v74 as u32));
														v898 = and_r(v895, ({ let mut _o = [Z; 4]; let mut r = 0usize; while r < 4 { _o[r] = vcgeq_s32(vreinterpretq_s32_u32(v888.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r])); r += 1; } R(_o) }));
														v899 = and_r(v886, v898);
														v900 = any(&v899);
														if v900 {
															'b199: {
																v904 = mul_r(v888, splat(2u32 as u32));
																v906 = mul64(cat_w(v904, R([vdupq_n_u32(0); 4])), splat64(8u64 as u64));
																v908 = ld_u64((0u64.wrapping_add((v29 as u64))) as *const u8, ix_on(v899, v904), 8);
																v909 = v29.wrapping_add(8u64);
																v911 = ld_u64((0u64.wrapping_add((v909 as u64))) as *const u8, ix_on(v899, v904), 8);
																v912 = lo::<4, 8>(v908);
																v914 = lo::<4, 8>(shr64(v908, (32u64 as u32) % 64));
																v915 = and_r(v912, splat(65535u32 as u32));
																v916 = { let mut _o = [Z; 4]; let mut r = 0usize; while r < 4 { _o[r] = vshlq_u32(v912.0[r], vdupq_n_s32(-(((24u32 as u32) % 32) as i32))); r += 1; } R(_o) };
																v918 = clt_r(v915, splat(4u32 as u32));
																v919 = bic_r(v899, v918);
																v920 = bsl_r(v919, v216, v209);
																v924 = and_r(({ let mut _o = [Z; 4]; let mut r = 0usize; while r < 4 { _o[r] = vshlq_u32(v920.0[r], vnegq_s32(vreinterpretq_s32_u32(vandq_u32(({ let mut _o = [Z; 4]; let mut r = 0usize; while r < 4 { _o[r] = vshlq_u32(and_r(v915, splat(3u32 as u32)).0[r], vdupq_n_s32((((3u32 as u32) % 32) as i32))); r += 1; } R(_o) }).0[r], vdupq_n_u32(31))))); r += 1; } R(_o) }), splat(255u32 as u32));
																v926 = clt_r(v916, splat(2u32 as u32));
																v927 = and_r(v899, v926);
																v928 = bic_r(v899, v926);
																v930 = ceq_r(v916, splat(1u32 as u32));
																v931 = bic_r(v927, v930);
																v933 = and_r(clt_r(v924, v914), splat(1));
																v938 = bsl_r(v927, cne_r(bsl_r(v931, and_r(ceq_r(v924, v914), splat(1)), v933), R([vdupq_n_u32(0); 4])), v889);
																v939 = any(&v928);
																if v939 {
																	v945 = add64(splat64(v30 as u64), mul64(cat_w(mul_r(v914, splat(16u32 as u32)), R([vdupq_n_u32(0); 4])), splat64(4u64 as u64)));
																	v947 = and_r(v924, splat(0xffff));
																	v948 = clt_r(v947, splat(512u32 as u32));
																	v949 = v948;
																	v950 = and_r(v928, v949);
																	v955 = lda_u32(add64(v945, mul64(cat_w(({ let mut _o = [Z; 4]; let mut r = 0usize; while r < 4 { _o[r] = vshlq_u32(v947.0[r], vdupq_n_s32(-(((5u32 as u32) % 32) as i32))); r += 1; } R(_o) }), R([vdupq_n_u32(0); 4])), splat64(4u64 as u64))), v950);
																	v961 = bsl_r(v928, and_r(v948, cne_r(and_r(({ let mut _o = [Z; 4]; let mut r = 0usize; while r < 4 { _o[r] = vshlq_u32(v955.0[r], vnegq_s32(vreinterpretq_s32_u32(vandq_u32(and_r(v947, splat(31u32 as u32)).0[r], vdupq_n_u32(31))))); r += 1; } R(_o) }), splat(1u32 as u32)), splat(0u32 as u32))), v938);
																	v964 = v961;
																	break 'b199;
																} else {
																	v964 = v938;
																	break 'b199;
																}
															}
															v965 = v964;
															v966 = bic_r(v899, v965);
															v967 = lo::<4, 8>(v911);
															v972 = bsl_r(v899, bsl_r(v966, (lo::<4, 8>(shr64(v911, (32u64 as u32) % 64))), v967), v888);
															v973 = bic_r(v899, v123);
															v974 = any(&v973);
															if v974 {
																v976 = add_r(v887, splat(1u32 as u32));
																(v886, v887, v888, v889) = (v973, v976, v972, v964);
																continue 'l163;
															} else {
																(v892, v893) = (v972, v964);
																break 'b189;
															}
														} else {
															(v892, v893) = (v888, v889);
															break 'b189;
														}
													} else {
														(v892, v893) = (v888, v889);
														break 'b189;
													}
												}
												(v979, v980, v981, v982) = (v398, v379, v393, v338);
												'l194: loop {
													'b206: {
														v983 = any(&v979);
														if v983 {
															v1005 = clt_r(v980, splat(v74 as u32));
															v1008 = and_r(v1005, ({ let mut _o = [Z; 4]; let mut r = 0usize; while r < 4 { _o[r] = vcgeq_s32(vreinterpretq_s32_u32(v981.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r])); r += 1; } R(_o) }));
															v1009 = and_r(v979, v1008);
															v1010 = any(&v1009);
															if v1010 {
																'b211: {
																	v1014 = mul_r(v981, splat(2u32 as u32));
																	v1016 = mul64(cat_w(v1014, R([vdupq_n_u32(0); 4])), splat64(8u64 as u64));
																	v1018 = ld_u64((0u64.wrapping_add((v29 as u64))) as *const u8, ix_on(v1009, v1014), 8);
																	v1019 = v29.wrapping_add(8u64);
																	v1021 = ld_u64((0u64.wrapping_add((v1019 as u64))) as *const u8, ix_on(v1009, v1014), 8);
																	v1022 = lo::<4, 8>(v1018);
																	v1024 = lo::<4, 8>(shr64(v1018, (32u64 as u32) % 64));
																	v1025 = and_r(v1022, splat(65535u32 as u32));
																	v1026 = { let mut _o = [Z; 4]; let mut r = 0usize; while r < 4 { _o[r] = vshlq_u32(v1022.0[r], vdupq_n_s32(-(((24u32 as u32) % 32) as i32))); r += 1; } R(_o) };
																	v1028 = clt_r(v1025, splat(4u32 as u32));
																	v1029 = bic_r(v1009, v1028);
																	v1030 = bsl_r(v1029, v216, v209);
																	v1034 = and_r(({ let mut _o = [Z; 4]; let mut r = 0usize; while r < 4 { _o[r] = vshlq_u32(v1030.0[r], vnegq_s32(vreinterpretq_s32_u32(vandq_u32(({ let mut _o = [Z; 4]; let mut r = 0usize; while r < 4 { _o[r] = vshlq_u32(and_r(v1025, splat(3u32 as u32)).0[r], vdupq_n_s32((((3u32 as u32) % 32) as i32))); r += 1; } R(_o) }).0[r], vdupq_n_u32(31))))); r += 1; } R(_o) }), splat(255u32 as u32));
																	v1036 = clt_r(v1026, splat(2u32 as u32));
																	v1037 = and_r(v1009, v1036);
																	v1038 = bic_r(v1009, v1036);
																	v1040 = ceq_r(v1026, splat(1u32 as u32));
																	v1041 = bic_r(v1037, v1040);
																	v1043 = and_r(clt_r(v1034, v1024), splat(1));
																	v1048 = bsl_r(v1037, cne_r(bsl_r(v1041, and_r(ceq_r(v1034, v1024), splat(1)), v1043), R([vdupq_n_u32(0); 4])), v982);
																	v1049 = any(&v1038);
																	if v1049 {
																		v1055 = add64(splat64(v30 as u64), mul64(cat_w(mul_r(v1024, splat(16u32 as u32)), R([vdupq_n_u32(0); 4])), splat64(4u64 as u64)));
																		v1057 = and_r(v1034, splat(0xffff));
																		v1058 = clt_r(v1057, splat(512u32 as u32));
																		v1059 = v1058;
																		v1060 = and_r(v1038, v1059);
																		v1065 = lda_u32(add64(v1055, mul64(cat_w(({ let mut _o = [Z; 4]; let mut r = 0usize; while r < 4 { _o[r] = vshlq_u32(v1057.0[r], vdupq_n_s32(-(((5u32 as u32) % 32) as i32))); r += 1; } R(_o) }), R([vdupq_n_u32(0); 4])), splat64(4u64 as u64))), v1060);
																		v1071 = bsl_r(v1038, and_r(v1058, cne_r(and_r(({ let mut _o = [Z; 4]; let mut r = 0usize; while r < 4 { _o[r] = vshlq_u32(v1065.0[r], vnegq_s32(vreinterpretq_s32_u32(vandq_u32(and_r(v1057, splat(31u32 as u32)).0[r], vdupq_n_u32(31))))); r += 1; } R(_o) }), splat(1u32 as u32)), splat(0u32 as u32))), v1048);
																		v1074 = v1071;
																		break 'b211;
																	} else {
																		v1074 = v1048;
																		break 'b211;
																	}
																}
																v1075 = v1074;
																v1076 = bic_r(v1009, v1075);
																v1077 = lo::<4, 8>(v1021);
																v1082 = bsl_r(v1009, bsl_r(v1076, (lo::<4, 8>(shr64(v1021, (32u64 as u32) % 64))), v1077), v981);
																v1083 = bic_r(v1009, v123);
																v1084 = any(&v1083);
																if v1084 {
																	v1086 = add_r(v980, splat(1u32 as u32));
																	(v979, v980, v981, v982) = (v1083, v1086, v1082, v1074);
																	continue 'l194;
																} else {
																	(v985, v986) = (v1082, v1074);
																	break 'b206;
																}
															} else {
																(v985, v986) = (v981, v982);
																break 'b206;
															}
														} else {
															(v985, v986) = (v981, v982);
															break 'b206;
														}
													}
													'b212: {
														v987 = { let mut _o = [Z; 4]; let mut r = 0usize; while r < 4 { _o[r] = vcgeq_s32(vreinterpretq_s32_u32(v706.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r])); r += 1; } R(_o) };
														v989 = orr_r(v987, ({ let mut _o = [Z; 4]; let mut r = 0usize; while r < 4 { _o[r] = vcgeq_s32(vreinterpretq_s32_u32(v799.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r])); r += 1; } R(_o) }));
														v991 = orr_r(v989, ({ let mut _o = [Z; 4]; let mut r = 0usize; while r < 4 { _o[r] = vcgeq_s32(vreinterpretq_s32_u32(v892.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r])); r += 1; } R(_o) }));
														v994 = orr_r(v991, ({ let mut _o = [Z; 4]; let mut r = 0usize; while r < 4 { _o[r] = vcgeq_s32(vreinterpretq_s32_u32(v985.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r])); r += 1; } R(_o) }));
														v995 = and_r(v398, v994);
														v996 = f32::from_bits(2143289344u32 as u32);
														v997 = bsl_r(v995, splat(v996.to_bits()), v339);
														v998 = bsl_r(v995, splat(v996.to_bits()), v340);
														v999 = bsl_r(v995, splat(if true { u32::MAX } else { 0 }), v341);
														v1000 = orr_r(v330, v995);
														v1001 = bic_r(v398, v1000);
														v1002 = bic_r(v1001, v123);
														v1003 = any(&v1002);
														if v1003 {
															v1090 = ld_u32((0u64.wrapping_add((v33 as u64))) as *const u8, ix_on(v1002, v329), 4);
															v1092 = ld_u32((0u64.wrapping_add((v33 as u64))) as *const u8, ix_on(v1002, v361), 4);
															v1094 = ld_u32((0u64.wrapping_add((v33 as u64))) as *const u8, ix_on(v1002, v366), 4);
															v1096 = ld_u32((0u64.wrapping_add((v33 as u64))) as *const u8, ix_on(v1002, v371), 4);
															v1099 = sub_r(R([vdupq_n_u32(0); 4]), add_r(v706, splat((1i64 as i32) as u32)));
															v1103 = ld_u64((0u64.wrapping_add((v34 as u64))) as *const u8, ix_on(v1002, v1099), 8);
															v1106 = sub_r(R([vdupq_n_u32(0); 4]), add_r(v799, splat((1i64 as i32) as u32)));
															v1110 = ld_u64((0u64.wrapping_add((v34 as u64))) as *const u8, ix_on(v1002, v1106), 8);
															v1113 = sub_r(R([vdupq_n_u32(0); 4]), add_r(v892, splat((1i64 as i32) as u32)));
															v1117 = ld_u64((0u64.wrapping_add((v34 as u64))) as *const u8, ix_on(v1002, v1113), 8);
															v1120 = sub_r(R([vdupq_n_u32(0); 4]), add_r(v985, splat((1i64 as i32) as u32)));
															v1124 = ld_u64((0u64.wrapping_add((v34 as u64))) as *const u8, ix_on(v1002, v1120), 8);
															v1127 = ((lo::<4, 8>(v1103)));
															v1128 = { let mut _o = [Z; 4]; let mut r = 0usize; while r < 4 { _o[r] = vfmaq_f32_bits(v1090.0[r], v1127.0[r], v998.0[r]); r += 1; } R(_o) };
															v1129 = bsl_r(v1002, v1128, v998);
															v1133 = ((lo::<4, 8>(shr64(v1103, (32u64 as u32) % 64))));
															v1134 = { let mut _o = [Z; 4]; let mut r = 0usize; while r < 4 { _o[r] = vfmaq_f32_bits(v1090.0[r], v1133.0[r], v997.0[r]); r += 1; } R(_o) };
															v1135 = bsl_r(v1002, v1134, v997);
															v1138 = ((lo::<4, 8>(v1110)));
															v1139 = { let mut _o = [Z; 4]; let mut r = 0usize; while r < 4 { _o[r] = vfmaq_f32_bits(v1092.0[r], v1138.0[r], v1129.0[r]); r += 1; } R(_o) };
															v1140 = bsl_r(v1002, v1139, v998);
															v1144 = ((lo::<4, 8>(shr64(v1110, (32u64 as u32) % 64))));
															v1145 = { let mut _o = [Z; 4]; let mut r = 0usize; while r < 4 { _o[r] = vfmaq_f32_bits(v1092.0[r], v1144.0[r], v1135.0[r]); r += 1; } R(_o) };
															v1146 = bsl_r(v1002, v1145, v997);
															v1149 = ((lo::<4, 8>(v1117)));
															v1150 = { let mut _o = [Z; 4]; let mut r = 0usize; while r < 4 { _o[r] = vfmaq_f32_bits(v1094.0[r], v1149.0[r], v1140.0[r]); r += 1; } R(_o) };
															v1151 = bsl_r(v1002, v1150, v998);
															v1155 = ((lo::<4, 8>(shr64(v1117, (32u64 as u32) % 64))));
															v1156 = { let mut _o = [Z; 4]; let mut r = 0usize; while r < 4 { _o[r] = vfmaq_f32_bits(v1094.0[r], v1155.0[r], v1146.0[r]); r += 1; } R(_o) };
															v1157 = bsl_r(v1002, v1156, v997);
															v1160 = ((lo::<4, 8>(v1124)));
															v1161 = { let mut _o = [Z; 4]; let mut r = 0usize; while r < 4 { _o[r] = vfmaq_f32_bits(v1096.0[r], v1160.0[r], v1151.0[r]); r += 1; } R(_o) };
															v1162 = bsl_r(v1002, v1161, v998);
															v1166 = ((lo::<4, 8>(shr64(v1124, (32u64 as u32) % 64))));
															v1167 = { let mut _o = [Z; 4]; let mut r = 0usize; while r < 4 { _o[r] = vfmaq_f32_bits(v1096.0[r], v1166.0[r], v1157.0[r]); r += 1; } R(_o) };
															v1168 = bsl_r(v1002, v1167, v997);
															(v1171, v1172) = (v1168, v1162);
															break 'b212;
														} else {
															(v1171, v1172) = (v997, v998);
															break 'b212;
														}
													}
													v1173 = bic_r(v353, v1000);
													v1174 = bic_r(v1173, v123);
													v1175 = any(&v1174);
													if v1175 {
														v1177 = bsl_r(v1174, v350, v329);
														(v328, v329, v330, v331, v332, v333, v334, v335, v336, v337, v338, v339, v340, v341) = (v1174, v1177, v1000, v394, v395, v396, v397, v707, v800, v893, v986, v1171, v1172, v999);
														continue 'l49;
													} else {
														(v344, v345, v346) = (v999, v1171, v1172);
														break 'b60;
													}
												}
											}
										}
									}
								}
							} else {
								(v344, v345, v346) = (v341, v339, v340);
								break 'b60;
							}
						} else {
							(v344, v345, v346) = (v341, v339, v340);
							break 'b60;
						}
					}
					v347 = bic_r(v201, v123);
					v348 = any(&v347);
					if v348 {
						v1181 = ceq_r(v344, R([vdupq_n_u32(0); 4]));
						v1182 = and_r(v347, v1181);
						v1183 = any(&v1182);
						if v1183 {
							(v1188, v1189, v1190, v1191, v1192, v1193) = (v1182, v329, v43, splat(if v66 { u32::MAX } else { 0 }), v345, v346);
							'l84: loop {
								v1194 = any(&v1188);
								if v1194 {
									v1197 = clt_r(v1189, v250);
									v1198 = and_r(v1188, v1197);
									v1199 = any(&v1198);
									if v1199 {
										v1203 = mul64(cat_w(v1189, R([vdupq_n_u32(0); 4])), splat64(4u64 as u64));
										v1205 = ld_u32((0u64.wrapping_add((v32 as u64))) as *const u8, ix_on(v1198, v1189), 4);
										(v1208, v1209, v1210, v1211) = (v1198, (0i64 as i32), v1205, v1191);
										'l112: loop {
											'b139: {
												v1212 = any(&v1208);
												if v1212 {
													'b151: {
														v1228 = (v1209 as u32);
														v1229 = (v1228 < v74);
														if v1229 {
															v1233 = bsl_r(v1208, ({ let mut _o = [Z; 4]; let mut r = 0usize; while r < 4 { _o[r] = vcgeq_s32(vreinterpretq_s32_u32(v1210.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r])); r += 1; } R(_o) }), splat(if v1229 { u32::MAX } else { 0 }));
															v1236 = v1233;
															break 'b151;
														} else {
															v1236 = splat(if v1229 { u32::MAX } else { 0 });
															break 'b151;
														}
													}
													v1237 = v1236;
													v1238 = and_r(v1208, v1237);
													v1239 = any(&v1238);
													if v1239 {
														'b190: {
															v1242 = mul_r(v1210, splat(2u32 as u32));
															v1244 = mul64(cat_w(v1242, R([vdupq_n_u32(0); 4])), splat64(8u64 as u64));
															v1246 = ld_u64((0u64.wrapping_add((v29 as u64))) as *const u8, ix_on(v1238, v1242), 8);
															v1247 = v29.wrapping_add(8u64);
															v1249 = ld_u64((0u64.wrapping_add((v1247 as u64))) as *const u8, ix_on(v1238, v1242), 8);
															v1250 = lo::<4, 8>(v1246);
															v1252 = lo::<4, 8>(shr64(v1246, (32u64 as u32) % 64));
															v1253 = and_r(v1250, splat(65535u32 as u32));
															v1254 = { let mut _o = [Z; 4]; let mut r = 0usize; while r < 4 { _o[r] = vshlq_u32(v1250.0[r], vdupq_n_s32(-(((24u32 as u32) % 32) as i32))); r += 1; } R(_o) };
															v1256 = clt_r(v1253, splat(4u32 as u32));
															v1257 = bic_r(v1238, v1256);
															v1258 = bsl_r(v1257, v216, v209);
															v1262 = and_r(({ let mut _o = [Z; 4]; let mut r = 0usize; while r < 4 { _o[r] = vshlq_u32(v1258.0[r], vnegq_s32(vreinterpretq_s32_u32(vandq_u32(({ let mut _o = [Z; 4]; let mut r = 0usize; while r < 4 { _o[r] = vshlq_u32(and_r(v1253, splat(3u32 as u32)).0[r], vdupq_n_s32((((3u32 as u32) % 32) as i32))); r += 1; } R(_o) }).0[r], vdupq_n_u32(31))))); r += 1; } R(_o) }), splat(255u32 as u32));
															v1264 = clt_r(v1254, splat(2u32 as u32));
															v1265 = and_r(v1238, v1264);
															v1266 = bic_r(v1238, v1264);
															v1268 = ceq_r(v1254, splat(1u32 as u32));
															v1269 = bic_r(v1265, v1268);
															v1271 = and_r(clt_r(v1262, v1252), splat(1));
															v1276 = bsl_r(v1265, cne_r(bsl_r(v1269, and_r(ceq_r(v1262, v1252), splat(1)), v1271), R([vdupq_n_u32(0); 4])), v1211);
															v1277 = any(&v1266);
															if v1277 {
																v1283 = add64(splat64(v30 as u64), mul64(cat_w(mul_r(v1252, splat(16u32 as u32)), R([vdupq_n_u32(0); 4])), splat64(4u64 as u64)));
																v1285 = and_r(v1262, splat(0xffff));
																v1286 = clt_r(v1285, splat(512u32 as u32));
																v1287 = v1286;
																v1288 = and_r(v1266, v1287);
																v1293 = lda_u32(add64(v1283, mul64(cat_w(({ let mut _o = [Z; 4]; let mut r = 0usize; while r < 4 { _o[r] = vshlq_u32(v1285.0[r], vdupq_n_s32(-(((5u32 as u32) % 32) as i32))); r += 1; } R(_o) }), R([vdupq_n_u32(0); 4])), splat64(4u64 as u64))), v1288);
																v1299 = bsl_r(v1266, and_r(v1286, cne_r(and_r(({ let mut _o = [Z; 4]; let mut r = 0usize; while r < 4 { _o[r] = vshlq_u32(v1293.0[r], vnegq_s32(vreinterpretq_s32_u32(vandq_u32(and_r(v1285, splat(31u32 as u32)).0[r], vdupq_n_u32(31))))); r += 1; } R(_o) }), splat(1u32 as u32)), splat(0u32 as u32))), v1276);
																v1302 = v1299;
																break 'b190;
															} else {
																v1302 = v1276;
																break 'b190;
															}
														}
														v1303 = v1302;
														v1304 = bic_r(v1238, v1303);
														v1305 = lo::<4, 8>(v1249);
														v1310 = bsl_r(v1238, bsl_r(v1304, (lo::<4, 8>(shr64(v1249, (32u64 as u32) % 64))), v1305), v1210);
														v1311 = bic_r(v1238, v123);
														v1312 = any(&v1311);
														if v1312 {
															v1315 = (v1228.wrapping_add(1u32) as i32);
															(v1208, v1209, v1210, v1211) = (v1311, v1315, v1310, v1302);
															continue 'l112;
														} else {
															(v1214, v1215) = (v1310, v1302);
															break 'b139;
														}
													} else {
														(v1214, v1215) = (v1210, v1211);
														break 'b139;
													}
												} else {
													(v1214, v1215) = (v1210, v1211);
													break 'b139;
												}
											}
											'b166: {
												v1216 = bic_r(v1198, v123);
												v1218 = ({ let mut _o = [Z; 4]; let mut r = 0usize; while r < 4 { _o[r] = vcgeq_s32(vreinterpretq_s32_u32(v1214.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r])); r += 1; } R(_o) });
												v1219 = and_r(v1216, v1218);
												v1220 = f32::from_bits(2143289344u32 as u32);
												v1221 = bsl_r(v1219, splat(v1220.to_bits()), v1192);
												v1222 = bsl_r(v1219, splat(v1220.to_bits()), v1193);
												v1223 = orr_r(v1190, v1219);
												v1224 = bic_r(v1216, v1223);
												v1225 = bic_r(v1224, v123);
												v1226 = any(&v1225);
												if v1226 {
													v1321 = sub_r(R([vdupq_n_u32(0); 4]), add_r(v1214, splat((1i64 as i32) as u32)));
													v1323 = ld_u32((0u64.wrapping_add((v33 as u64))) as *const u8, ix_on(v1225, v1189), 4);
													v1324 = v1321;
													v1328 = ld_u64((0u64.wrapping_add((v34 as u64))) as *const u8, ix_on(v1225, v1324), 8);
													v1331 = ((lo::<4, 8>(v1328)));
													v1332 = { let mut _o = [Z; 4]; let mut r = 0usize; while r < 4 { _o[r] = vfmaq_f32_bits(v1323.0[r], v1331.0[r], v1222.0[r]); r += 1; } R(_o) };
													v1333 = bsl_r(v1225, v1332, v1222);
													v1337 = ((lo::<4, 8>(shr64(v1328, (32u64 as u32) % 64))));
													v1338 = { let mut _o = [Z; 4]; let mut r = 0usize; while r < 4 { _o[r] = vfmaq_f32_bits(v1323.0[r], v1337.0[r], v1221.0[r]); r += 1; } R(_o) };
													v1339 = bsl_r(v1225, v1338, v1221);
													(v1342, v1343) = (v1339, v1333);
													break 'b166;
												} else {
													(v1342, v1343) = (v1221, v1222);
													break 'b166;
												}
											}
											v1344 = bic_r(v1198, v1223);
											v1345 = bic_r(v1344, v123);
											v1346 = any(&v1345);
											if v1346 {
												v1349 = bsl_r(v1345, add_r(v1189, splat(1u32 as u32)), v1189);
												(v1188, v1189, v1190, v1191, v1192, v1193) = (v1345, v1349, v1223, v1215, v1342, v1343);
												continue 'l84;
											} else {
												(v325, v326) = (v1342, v1343);
												break 'b50;
											}
										}
									} else {
										(v325, v326) = (v1192, v1193);
										break 'b50;
									}
								} else {
									(v325, v326) = (v1192, v1193);
									break 'b50;
								}
							}
						} else {
							(v325, v326) = (v345, v346);
							break 'b50;
						}
					} else {
						(v325, v326) = (v345, v346);
						break 'b50;
					}
				}
			} else {
				(v325, v326) = (splat(f32::from_bits(0u32).to_bits()), splat(f32::from_bits(0u32).to_bits()));
				break 'b50;
			}
		}
		'b62: {
			if v217 {
				(v1357, v1358, v1359, v1360, v1361, v1362) = (v202, v245, v43, splat(if v66 { u32::MAX } else { 0 }), v325, v326);
				'l61: loop {
					v1363 = any(&v1357);
					if v1363 {
						v1366 = clt_r(v1358, v250);
						v1367 = and_r(v1357, v1366);
						v1368 = any(&v1367);
						if v1368 {
							'b94: {
								v1372 = mul64(cat_w(v1358, R([vdupq_n_u32(0); 4])), splat64(4u64 as u64));
								v1374 = ld_u32((0u64.wrapping_add((v32 as u64))) as *const u8, ix_on(v1367, v1358), 4);
								if v1368 {
									if ((0u32 < v74)) {
										(v1377, v1378, v1379, v1380, v1381) = (v1367, v1374, v43, v1360, (0i64 as i32));
										'l103: loop {
											'b128: {
												v1383 = ({ let mut _o = [Z; 4]; let mut r = 0usize; while r < 4 { _o[r] = vcltq_s32(vreinterpretq_s32_u32(v1378.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r])); r += 1; } R(_o) });
												v1384 = and_r(v1377, v1383);
												v1385 = orr_r(v1379, v1384);
												v1386 = bic_r(v1377, v1385);
												v1387 = bic_r(v1386, v123);
												v1388 = any(&v1387);
												if v1388 {
													'b140: {
														v1403 = mul_r(v1378, splat(2u32 as u32));
														v1405 = mul64(cat_w(v1403, R([vdupq_n_u32(0); 4])), splat64(8u64 as u64));
														v1407 = ld_u64((0u64.wrapping_add((v29 as u64))) as *const u8, ix_on(v1387, v1403), 8);
														v1408 = v29.wrapping_add(8u64);
														v1410 = ld_u64((0u64.wrapping_add((v1408 as u64))) as *const u8, ix_on(v1387, v1403), 8);
														v1411 = lo::<4, 8>(v1407);
														v1413 = lo::<4, 8>(shr64(v1407, (32u64 as u32) % 64));
														v1414 = and_r(v1411, splat(65535u32 as u32));
														v1415 = { let mut _o = [Z; 4]; let mut r = 0usize; while r < 4 { _o[r] = vshlq_u32(v1411.0[r], vdupq_n_s32(-(((24u32 as u32) % 32) as i32))); r += 1; } R(_o) };
														if v129 {
															v1421 = { let mut _o = [Z; 4]; let mut r = 0usize; while r < 4 { _o[r] = vshlq_u32(v1414.0[r], vdupq_n_s32(-(((1u32 as u32) % 32) as i32))); r += 1; } R(_o) };
															v1425 = and_r(sub_r(R([vdupq_n_u32(0); 4]), and_r(ceq_r(v1421, splat(0u32 as u32)), splat(1))), v234);
															v1430 = orr_r(v1425, and_r(sub_r(R([vdupq_n_u32(0); 4]), and_r(ceq_r(v1421, splat(1u32 as u32)), splat(1))), v235));
															v1435 = orr_r(v1430, and_r(sub_r(R([vdupq_n_u32(0); 4]), and_r(ceq_r(v1421, splat(2u32 as u32)), splat(1))), v236));
															v1440 = orr_r(v1435, and_r(sub_r(R([vdupq_n_u32(0); 4]), and_r(ceq_r(v1421, splat(3u32 as u32)), splat(1))), v237));
															v1444 = and_r(({ let mut _o = [Z; 4]; let mut r = 0usize; while r < 4 { _o[r] = vshlq_u32(v1440.0[r], vnegq_s32(vreinterpretq_s32_u32(vandq_u32(({ let mut _o = [Z; 4]; let mut r = 0usize; while r < 4 { _o[r] = vshlq_u32(and_r(v1414, splat(1u32 as u32)).0[r], vdupq_n_s32((((4u32 as u32) % 32) as i32))); r += 1; } R(_o) }).0[r], vdupq_n_u32(31))))); r += 1; } R(_o) }), splat(65535u32 as u32));
															v1491 = v1444;
															break 'b140;
														} else {
															v1446 = { let mut _o = [Z; 4]; let mut r = 0usize; while r < 4 { _o[r] = vshlq_u32(v1414.0[r], vdupq_n_s32(-(((1u32 as u32) % 32) as i32))); r += 1; } R(_o) };
															v1450 = and_r(sub_r(R([vdupq_n_u32(0); 4]), and_r(ceq_r(v1446, splat(0u32 as u32)), splat(1))), v234);
															v1455 = orr_r(v1450, and_r(sub_r(R([vdupq_n_u32(0); 4]), and_r(ceq_r(v1446, splat(1u32 as u32)), splat(1))), v235));
															v1460 = orr_r(v1455, and_r(sub_r(R([vdupq_n_u32(0); 4]), and_r(ceq_r(v1446, splat(2u32 as u32)), splat(1))), v236));
															v1465 = orr_r(v1460, and_r(sub_r(R([vdupq_n_u32(0); 4]), and_r(ceq_r(v1446, splat(3u32 as u32)), splat(1))), v237));
															v1470 = orr_r(v1465, and_r(sub_r(R([vdupq_n_u32(0); 4]), and_r(ceq_r(v1446, splat(4u32 as u32)), splat(1))), v238));
															v1475 = orr_r(v1470, and_r(sub_r(R([vdupq_n_u32(0); 4]), and_r(ceq_r(v1446, splat(5u32 as u32)), splat(1))), v239));
															v1480 = orr_r(v1475, and_r(sub_r(R([vdupq_n_u32(0); 4]), and_r(ceq_r(v1446, splat(6u32 as u32)), splat(1))), v240));
															v1485 = orr_r(v1480, and_r(sub_r(R([vdupq_n_u32(0); 4]), and_r(ceq_r(v1446, splat(7u32 as u32)), splat(1))), v241));
															v1489 = and_r(({ let mut _o = [Z; 4]; let mut r = 0usize; while r < 4 { _o[r] = vshlq_u32(v1485.0[r], vnegq_s32(vreinterpretq_s32_u32(vandq_u32(({ let mut _o = [Z; 4]; let mut r = 0usize; while r < 4 { _o[r] = vshlq_u32(and_r(v1414, splat(1u32 as u32)).0[r], vdupq_n_s32((((4u32 as u32) % 32) as i32))); r += 1; } R(_o) }).0[r], vdupq_n_u32(31))))); r += 1; } R(_o) }), splat(65535u32 as u32));
															v1491 = v1489;
															break 'b140;
														}
													}
													'b169: {
														v1493 = ceq_r(v1415, splat(1u32 as u32));
														v1494 = and_r(v1387, v1493);
														v1495 = bic_r(v1387, v1493);
														v1497 = bsl_r(v1494, clt_r(v1491, v1413), v1380);
														v1498 = any(&v1495);
														if v1498 {
															v1501 = ceq_r(v1415, splat(0u32 as u32));
															v1502 = and_r(v1495, v1501);
															v1503 = bic_r(v1495, v1501);
															v1505 = bsl_r(v1502, ceq_r(v1491, v1413), v1497);
															v1506 = any(&v1503);
															if v1506 {
																v1522 = add64(splat64(v30 as u64), mul64(cat_w(mul_r(v1413, splat(16u32 as u32)), R([vdupq_n_u32(0); 4])), splat64(4u64 as u64)));
																v1524 = and_r(v1491, splat(0xffff));
																v1525 = clt_r(v1524, splat(512u32 as u32));
																v1526 = v1525;
																v1527 = and_r(v1503, v1526);
																v1532 = lda_u32(add64(v1522, mul64(cat_w(({ let mut _o = [Z; 4]; let mut r = 0usize; while r < 4 { _o[r] = vshlq_u32(v1524.0[r], vdupq_n_s32(-(((5u32 as u32) % 32) as i32))); r += 1; } R(_o) }), R([vdupq_n_u32(0); 4])), splat64(4u64 as u64))), v1527);
																v1538 = bsl_r(v1503, and_r(v1525, cne_r(and_r(({ let mut _o = [Z; 4]; let mut r = 0usize; while r < 4 { _o[r] = vshlq_u32(v1532.0[r], vnegq_s32(vreinterpretq_s32_u32(vandq_u32(and_r(v1524, splat(31u32 as u32)).0[r], vdupq_n_u32(31))))); r += 1; } R(_o) }), splat(1u32 as u32)), splat(0u32 as u32))), v1505);
																v1509 = v1538;
																break 'b169;
															} else {
																v1509 = v1505;
																break 'b169;
															}
														} else {
															v1509 = v1497;
															break 'b169;
														}
													}
													v1510 = v1509;
													v1511 = bic_r(v1387, v1510);
													v1512 = lo::<4, 8>(v1410);
													v1517 = bsl_r(v1387, bsl_r(v1511, (lo::<4, 8>(shr64(v1410, (32u64 as u32) % 64))), v1512), v1378);
													(v1418, v1419) = (v1517, v1509);
													break 'b128;
												} else {
													(v1418, v1419) = (v1378, v1380);
													break 'b128;
												}
											}
											if v1388 {
												v1543 = ((((v1381 as u32)).wrapping_add(1u32)) as i32);
												if v1388 {
													if ((((v1543 as u32)) < v74)) {
														(v1377, v1378, v1379, v1380, v1381) = (v1387, v1418, v1385, v1419, v1543);
														continue 'l103;
													} else {
														(v1390, v1391) = (v1418, v1419);
														break 'b94;
													}
												} else {
													(v1390, v1391) = (v1418, v1419);
													break 'b94;
												}
											} else {
												(v1390, v1391) = (v1418, v1419);
												break 'b94;
											}
										}
									} else {
										(v1390, v1391) = (v1374, v1360);
										break 'b94;
									}
								} else {
									(v1390, v1391) = (v1374, v1360);
									break 'b94;
								}
							}
							'b117: {
								v1392 = bic_r(v1367, v123);
								v1393 = any(&v1392);
								if v1393 {
									v1553 = ({ let mut _o = [Z; 4]; let mut r = 0usize; while r < 4 { _o[r] = vcgeq_s32(vreinterpretq_s32_u32(v1390.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r])); r += 1; } R(_o) });
									v1554 = and_r(v1392, v1553);
									v1555 = f32::from_bits(2143289344u32 as u32);
									v1556 = bsl_r(v1554, splat(v1555.to_bits()), v1361);
									v1557 = bsl_r(v1554, splat(v1555.to_bits()), v1362);
									v1558 = orr_r(v1359, v1554);
									v1559 = bic_r(v1392, v1558);
									v1560 = bic_r(v1559, v123);
									v1561 = any(&v1560);
									if v1561 {
										v1574 = sub_r(R([vdupq_n_u32(0); 4]), add_r(v1390, splat((1i64 as i32) as u32)));
										v1576 = ld_u32((0u64.wrapping_add((v33 as u64))) as *const u8, ix_on(v1560, v1358), 4);
										v1577 = v1574;
										v1581 = ld_u64((0u64.wrapping_add((v34 as u64))) as *const u8, ix_on(v1560, v1577), 8);
										v1584 = ((lo::<4, 8>(v1581)));
										v1585 = { let mut _o = [Z; 4]; let mut r = 0usize; while r < 4 { _o[r] = vfmaq_f32_bits(v1576.0[r], v1584.0[r], v1557.0[r]); r += 1; } R(_o) };
										v1586 = bsl_r(v1560, v1585, v1557);
										v1590 = ((lo::<4, 8>(shr64(v1581, (32u64 as u32) % 64))));
										v1591 = { let mut _o = [Z; 4]; let mut r = 0usize; while r < 4 { _o[r] = vfmaq_f32_bits(v1576.0[r], v1590.0[r], v1556.0[r]); r += 1; } R(_o) };
										v1592 = bsl_r(v1560, v1591, v1556);
										(v1564, v1565, v1566) = (v1558, v1592, v1586);
										break 'b117;
									} else {
										(v1564, v1565, v1566) = (v1558, v1556, v1557);
										break 'b117;
									}
								} else {
									(v1564, v1565, v1566) = (v1359, v1361, v1362);
									break 'b117;
								}
							}
							v1567 = bic_r(v1367, v1564);
							v1568 = bic_r(v1567, v123);
							v1569 = any(&v1568);
							if v1569 {
								v1595 = add_r(v1358, splat(1u32 as u32));
								(v1357, v1358, v1359, v1360, v1361, v1362) = (v1568, v1595, v1564, v1391, v1565, v1566);
								continue 'l61;
							} else {
								(v1354, v1355) = (v1566, v1565);
								break 'b62;
							}
						} else {
							(v1354, v1355) = (v1362, v1361);
							break 'b62;
						}
					} else {
						(v1354, v1355) = (v1362, v1361);
						break 'b62;
					}
				}
			} else {
				(v1354, v1355) = (v326, v325);
				break 'b62;
			}
		}
		if v125 {
			v1598 = mul_r(splat(2u32 as u32), v128);
			{ let i = words4(v1598); stj_u32(v124, v1354, |j| ((0u64.wrapping_add((v35 as u64))).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
			v1603 = add_r(v1598, splat(1u32 as u32));
			{ let i = words4(v1603); stj_u32(v124, v1355, |j| ((0u64.wrapping_add((v35 as u64))).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
			return;
		} else {
			return;
		}
	} else {
		return;
	}
}

/// `predictForestKernel`'s region 0 (Start) of a chunk of every lane: the region it runs next.
#[inline(never)]
pub(super) unsafe fn ib85685d97c6438f2(cx: Cx, st: *mut u8) -> u32 {
	let (fp, cx) = (cx.fp, &cx);
	let mut v13: R<4>;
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
	let mut v26: u32;
	let mut v33: R<4>;
	let mut v58: u32;
	let mut v60: u32;
	let mut v62: u32;
	let mut v64: u32;
	let mut v66: u32;
	let mut v68: u32;
	let mut v71: u32;
	let mut v75: u32;
	let mut v80: u32;
	let mut v85: u32;
	let mut v99: u32;
	let mut v100: R<4>;
	let mut v101: u32;
	let mut v102: R<4>;
	let mut v105: u32;
	let mut v106: R<4>;
	let mut v107: R<4>;
	let mut v108: R<4>;
	let mut v110: R<4>;
	let mut v111: u32;
	let mut v112: R<4>;
	let mut v114: R<4>;
	let mut v116: R<4>;
	let mut v117: R<4>;
	let mut v118: R<4>;
	let mut v119: bool;
	let mut v89: u32;
	let mut v94: u32;
	let mut v121: bool;
	let mut v122: bool;
	let mut v125: R<4>;
	let mut v126: R<4>;
	let mut v132: R<4>;
	let mut v133: R<4>;
	let mut v134: R<4>;
	let mut v135: R<4>;
	let mut v136: R<4>;
	let mut v137: R<4>;
	let mut v138: R<4>;
	let mut v139: R<4>;
	let mut v154: u64;
	let mut v156: u32;
	let mut v158: R<4>;
	let mut v159: R<4>;
	let mut v162: R<4>;
	let mut v140: R<4>;
	let mut v144: R<4>;
	let mut v148: R<4>;
	let mut v149: R<4>;
	let mut v393: R<4>;
	let mut v394: R<4>;
	let mut v395: R<4>;
	let mut v396: R<4>;
	let mut v397: R<4>;
	let mut v623: R<4>;
	let mut v398: bool;
	let mut v168: u64;
	let mut v170: u32;
	let mut v172: R<4>;
	let mut v173: R<4>;
	let mut v176: R<4>;
	let mut v401: R<4>;
	let mut v402: R<4>;
	let mut v403: bool;
	let mut v407: R<8>;
	let mut v409: R<4>;
	let mut v410: R<4>;
	let mut v413: R<4>;
	let mut v414: u32;
	let mut v415: R<4>;
	let mut v182: u64;
	let mut v184: u32;
	let mut v186: R<4>;
	let mut v187: R<4>;
	let mut v190: R<4>;
	let mut v416: bool;
	let mut v430: bool;
	let mut v418: R<4>;
	let mut v196: u64;
	let mut v198: u32;
	let mut v200: R<4>;
	let mut v201: R<4>;
	let mut v204: R<4>;
	let mut v435: R<4>;
	let mut v438: R<4>;
	let mut v419: R<4>;
	let mut v421: R<4>;
	let mut v422: R<4>;
	let mut v423: f32;
	let mut v424: R<4>;
	let mut v425: R<4>;
	let mut v426: R<4>;
	let mut v427: R<4>;
	let mut v428: bool;
	let mut v439: R<4>;
	let mut v440: R<4>;
	let mut v441: bool;
	let mut v597: R<4>;
	let mut v599: R<4>;
	let mut v600: R<4>;
	let mut v604: R<4>;
	let mut v605: R<4>;
	let mut v606: R<4>;
	let mut v607: R<4>;
	let mut v611: R<4>;
	let mut v612: R<4>;
	let mut v613: R<4>;
	let mut v616: R<4>;
	let mut v617: R<4>;
	let mut v210: u64;
	let mut v212: u32;
	let mut v214: R<4>;
	let mut v215: R<4>;
	let mut v218: R<4>;
	let mut v445: R<4>;
	let mut v449: R<4>;
	let mut v450: R<4>;
	let mut v454: R<4>;
	let mut v455: R<4>;
	let mut v456: R<4>;
	let mut v459: R<4>;
	let mut v463: R<4>;
	let mut v468: R<4>;
	let mut v473: R<4>;
	let mut v478: R<4>;
	let mut v482: R<4>;
	let mut v485: R<4>;
	let mut v619: R<4>;
	let mut v224: u64;
	let mut v226: u32;
	let mut v228: R<4>;
	let mut v229: R<4>;
	let mut v232: R<4>;
	let mut v486: R<4>;
	let mut v487: R<4>;
	let mut v488: R<4>;
	let mut v490: R<4>;
	let mut v491: R<4>;
	let mut v492: R<4>;
	let mut v493: R<4>;
	let mut v497: R<4>;
	let mut v499: R<4>;
	let mut v500: R<4>;
	let mut v501: bool;
	let mut v503: R<4>;
	let mut v507: R<4>;
	let mut v512: R<4>;
	let mut v517: R<4>;
	let mut v522: R<4>;
	let mut v527: R<4>;
	let mut v532: R<4>;
	let mut v537: R<4>;
	let mut v542: R<4>;
	let mut v546: R<4>;
	let mut v551: R<8>;
	let mut v555: R<4>;
	let mut v556: R<4>;
	let mut v561: R<8>;
	let mut v563: R<4>;
	let mut v564: R<4>;
	let mut v565: R<4>;
	let mut v566: R<4>;
	let mut v571: R<4>;
	let mut v577: R<4>;
	let mut v580: R<4>;
	let mut v238: u64;
	let mut v240: u32;
	let mut v242: R<4>;
	let mut v243: R<4>;
	let mut v246: R<4>;
	let mut v583: R<4>;
	let mut v587: R<4>;
	let mut v590: R<4>;
	let mut v592: u32;
	let mut v252: u64;
	let mut v254: u32;
	let mut v256: R<4>;
	let mut v257: R<4>;
	let mut v260: R<4>;
	let mut v262: R<4>;
	let mut v264: R<4>;
	let mut v266: R<4>;
	let mut v268: R<4>;
	let mut v277: u64;
	let mut v279: u32;
	let mut v281: R<4>;
	let mut v282: R<4>;
	let mut v285: R<4>;
	let mut v291: u64;
	let mut v293: u32;
	let mut v295: R<4>;
	let mut v296: R<4>;
	let mut v299: R<4>;
	let mut v305: u64;
	let mut v307: u32;
	let mut v309: R<4>;
	let mut v310: R<4>;
	let mut v313: R<4>;
	let mut v319: u64;
	let mut v321: u32;
	let mut v323: R<4>;
	let mut v324: R<4>;
	let mut v327: R<4>;
	let mut v333: u64;
	let mut v335: u32;
	let mut v337: R<4>;
	let mut v338: R<4>;
	let mut v341: R<4>;
	let mut v347: u64;
	let mut v349: u32;
	let mut v351: R<4>;
	let mut v352: R<4>;
	let mut v355: R<4>;
	let mut v361: u64;
	let mut v363: u32;
	let mut v365: R<4>;
	let mut v366: R<4>;
	let mut v369: R<4>;
	let mut v375: u64;
	let mut v377: u32;
	let mut v379: R<4>;
	let mut v380: R<4>;
	let mut v383: R<4>;
	let mut v385: R<4>;
	let mut v387: R<4>;
	let mut v389: R<4>;
	let mut v391: R<4>;
	'b5: {
		v13 = R([vdupq_n_u32(u32::MAX); 4]);
		v14 = (*cx.argv.add(0) as u64);
		v15 = (*cx.argv.add(1) as *const u64).read_unaligned();
		v16 = (*cx.argv.add(2) as *const u64).read_unaligned();
		v17 = (*cx.argv.add(3) as *const u64).read_unaligned();
		v18 = (*cx.argv.add(4) as *const u64).read_unaligned();
		v19 = (*cx.argv.add(5) as *const u64).read_unaligned();
		v20 = (*cx.argv.add(6) as *const u64).read_unaligned();
		v21 = (*cx.argv.add(7) as *const u64).read_unaligned();
		v22 = (*cx.argv.add(8) as *const u64).read_unaligned();
		v23 = (*cx.argv.add(9) as *const u64).read_unaligned();
		v24 = (*cx.argv.add(10) as *const u64).read_unaligned();
		v25 = (*cx.argv.add(11) as *const u64).read_unaligned();
		v26 = (*cx.argv.add(12) as *const u32).read_unaligned();
		v33 = R([vdupq_n_u32(0); 4]);
		v58 = (((v14 as u64)) as *const u32).read_unaligned();
		v60 = (((v14.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
		v62 = (((v14.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
		v64 = (((v14.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
		v66 = (((v14.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
		v68 = (((v14.wrapping_add(20u64) as u64)) as *const u32).read_unaligned();
		if ((v25 != 0)) {
			v71 = (if (0u32 as usize) < 3 { cx.l.group[(0u32 as usize)] } else { 0 }) as u32;
			v75 = (((v25.wrapping_add((((v26 as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			if ((v71 >= v75)) {
				return 4294967295;
			} else {
				v80 = (if (1u32 as usize) < 3 { cx.l.group[(1u32 as usize)] } else { 0 }) as u32;
				v85 = (((v25.wrapping_add((((v26.wrapping_add(1u32) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
				if ((v80 >= v85)) {
					return 4294967295;
				} else {
					v89 = (if (2u32 as usize) < 3 { cx.l.group[(2u32 as usize)] } else { 0 }) as u32;
					v94 = (((v25.wrapping_add((((v26.wrapping_add(2u32) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
					if ((v89 >= v94)) {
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
		v99 = (if (0u32 as usize) < 3 { cx.l.group[(0u32 as usize)] } else { 0 }) as u32;
		v100 = iota(cx.lid0);
		v101 = (if (0u32 as usize) < 3 { cx.l.block[(0u32 as usize)] } else { 1 }) as u32;
		v102 = and_r(v100, splat(0xffff));
		v105 = ((((v101 as u16)) as u32)).checked_div(v66).unwrap_or(0);
		v106 = v102;
		v107 = { let w0 = words4(v106); let w1 = words4(splat(v105 as u32)); regs4({ let mut _o = [0u32; 16]; let mut j = 0usize; while j < 16 { _o[j] = ((((w0[j] as u32)).checked_rem(((w1[j] as u32))).unwrap_or(0)) as u32); j += 1; } _o }) };
		v108 = { let w0 = words4(v106); let w1 = words4(splat(v105 as u32)); regs4({ let mut _o = [0u32; 16]; let mut j = 0usize; while j < 16 { _o[j] = ((((w0[j] as u32)).checked_div(((w1[j] as u32))).unwrap_or(0)) as u32); j += 1; } _o }) };
		v110 = add_r(splat(v99.wrapping_mul(v105) as u32), v107);
		v111 = v58.checked_div(v60).unwrap_or(0);
		v112 = { let w0 = words4(v110); let w1 = words4(splat(v111 as u32)); regs4({ let mut _o = [0u32; 16]; let mut j = 0usize; while j < 16 { _o[j] = ((((w0[j] as u32)).checked_div(((w1[j] as u32))).unwrap_or(0)) as u32); j += 1; } _o }) };
		v114 = sub_r(v110, mul_r(v112, splat(v111 as u32)));
		v116 = add_r(mul_r(v114, splat(v60 as u32)), v112);
		v117 = clt_r(v110, splat(v58 as u32));
		v118 = v117;
		v119 = any(&v118);
		if v119 {
			'b17: {
				v121 = (v62 <= 8u32);
				v122 = (v62 <= 16u32);
				if v122 {
					'b20: {
						if ((0u32 < v62)) {
							v154 = v15.wrapping_add((((0u32.wrapping_mul(v68) as u64)).wrapping_mul(4u64)));
							v156 = (((v16.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
							v158 = i9dba7304ac74db9f(cx, fp.wrapping_add(24576), v118[0], v118[1], v118[2], v118[3], v154, ((v156 as u16)), v114[0], v114[1], v114[2], v114[3]);
							v159 = v158;
							v162 = v159;
							break 'b20;
						} else {
							v162 = splat(0u32 as u32);
							break 'b20;
						}
					}
					'b27: {
						if ((1u32 < v62)) {
							v168 = v15.wrapping_add((((1u32.wrapping_mul(v68) as u64)).wrapping_mul(4u64)));
							v170 = (((v16.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
							v172 = i9dba7304ac74db9f(cx, fp.wrapping_add(24576), v118[0], v118[1], v118[2], v118[3], v168, ((v170 as u16)), v114[0], v114[1], v114[2], v114[3]);
							v173 = v172;
							v176 = v173;
							break 'b27;
						} else {
							v176 = splat(0u32 as u32);
							break 'b27;
						}
					}
					'b33: {
						if ((2u32 < v62)) {
							v182 = v15.wrapping_add((((2u32.wrapping_mul(v68) as u64)).wrapping_mul(4u64)));
							v184 = (((v16.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
							v186 = i9dba7304ac74db9f(cx, fp.wrapping_add(24576), v118[0], v118[1], v118[2], v118[3], v182, ((v184 as u16)), v114[0], v114[1], v114[2], v114[3]);
							v187 = v186;
							v190 = v187;
							break 'b33;
						} else {
							v190 = splat(0u32 as u32);
							break 'b33;
						}
					}
					'b41: {
						if ((3u32 < v62)) {
							v196 = v15.wrapping_add((((3u32.wrapping_mul(v68) as u64)).wrapping_mul(4u64)));
							v198 = (((v16.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
							v200 = i9dba7304ac74db9f(cx, fp.wrapping_add(24576), v118[0], v118[1], v118[2], v118[3], v196, ((v198 as u16)), v114[0], v114[1], v114[2], v114[3]);
							v201 = v200;
							v204 = v201;
							break 'b41;
						} else {
							v204 = splat(0u32 as u32);
							break 'b41;
						}
					}
					'b50: {
						if ((4u32 < v62)) {
							v210 = v15.wrapping_add((((4u32.wrapping_mul(v68) as u64)).wrapping_mul(4u64)));
							v212 = (((v16.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
							v214 = i9dba7304ac74db9f(cx, fp.wrapping_add(24576), v118[0], v118[1], v118[2], v118[3], v210, ((v212 as u16)), v114[0], v114[1], v114[2], v114[3]);
							v215 = v214;
							v218 = v215;
							break 'b50;
						} else {
							v218 = splat(0u32 as u32);
							break 'b50;
						}
					}
					'b60: {
						if ((5u32 < v62)) {
							v224 = v15.wrapping_add((((5u32.wrapping_mul(v68) as u64)).wrapping_mul(4u64)));
							v226 = (((v16.wrapping_add(20u64) as u64)) as *const u32).read_unaligned();
							v228 = i9dba7304ac74db9f(cx, fp.wrapping_add(24576), v118[0], v118[1], v118[2], v118[3], v224, ((v226 as u16)), v114[0], v114[1], v114[2], v114[3]);
							v229 = v228;
							v232 = v229;
							break 'b60;
						} else {
							v232 = splat(0u32 as u32);
							break 'b60;
						}
					}
					'b66: {
						if ((6u32 < v62)) {
							v238 = v15.wrapping_add((((6u32.wrapping_mul(v68) as u64)).wrapping_mul(4u64)));
							v240 = (((v16.wrapping_add(24u64) as u64)) as *const u32).read_unaligned();
							v242 = i9dba7304ac74db9f(cx, fp.wrapping_add(24576), v118[0], v118[1], v118[2], v118[3], v238, ((v240 as u16)), v114[0], v114[1], v114[2], v114[3]);
							v243 = v242;
							v246 = v243;
							break 'b66;
						} else {
							v246 = splat(0u32 as u32);
							break 'b66;
						}
					}
					'b71: {
						if ((7u32 < v62)) {
							v252 = v15.wrapping_add((((7u32.wrapping_mul(v68) as u64)).wrapping_mul(4u64)));
							v254 = (((v16.wrapping_add(28u64) as u64)) as *const u32).read_unaligned();
							v256 = i9dba7304ac74db9f(cx, fp.wrapping_add(24576), v118[0], v118[1], v118[2], v118[3], v252, ((v254 as u16)), v114[0], v114[1], v114[2], v114[3]);
							v257 = v256;
							v260 = v257;
							break 'b71;
						} else {
							v260 = splat(0u32 as u32);
							break 'b71;
						}
					}
					v262 = orr_r(v162, ({ let mut _o = [Z; 4]; let mut r = 0usize; while r < 4 { _o[r] = vshlq_u32(v176.0[r], vdupq_n_s32((((16u32 as u32) % 32) as i32))); r += 1; } R(_o) }));
					v264 = orr_r(v190, ({ let mut _o = [Z; 4]; let mut r = 0usize; while r < 4 { _o[r] = vshlq_u32(v204.0[r], vdupq_n_s32((((16u32 as u32) % 32) as i32))); r += 1; } R(_o) }));
					v266 = orr_r(v218, ({ let mut _o = [Z; 4]; let mut r = 0usize; while r < 4 { _o[r] = vshlq_u32(v232.0[r], vdupq_n_s32((((16u32 as u32) % 32) as i32))); r += 1; } R(_o) }));
					v268 = orr_r(v246, ({ let mut _o = [Z; 4]; let mut r = 0usize; while r < 4 { _o[r] = vshlq_u32(v260.0[r], vdupq_n_s32((((16u32 as u32) % 32) as i32))); r += 1; } R(_o) }));
					if ((!v121)) {
						'b76: {
							if ((8u32 < v62)) {
								v277 = v15.wrapping_add((((8u32.wrapping_mul(v68) as u64)).wrapping_mul(4u64)));
								v279 = (((v16.wrapping_add(32u64) as u64)) as *const u32).read_unaligned();
								v281 = i9dba7304ac74db9f(cx, fp.wrapping_add(24576), v118[0], v118[1], v118[2], v118[3], v277, ((v279 as u16)), v114[0], v114[1], v114[2], v114[3]);
								v282 = v281;
								v285 = v282;
								break 'b76;
							} else {
								v285 = splat(0u32 as u32);
								break 'b76;
							}
						}
						'b79: {
							if ((9u32 < v62)) {
								v291 = v15.wrapping_add((((9u32.wrapping_mul(v68) as u64)).wrapping_mul(4u64)));
								v293 = (((v16.wrapping_add(36u64) as u64)) as *const u32).read_unaligned();
								v295 = i9dba7304ac74db9f(cx, fp.wrapping_add(24576), v118[0], v118[1], v118[2], v118[3], v291, ((v293 as u16)), v114[0], v114[1], v114[2], v114[3]);
								v296 = v295;
								v299 = v296;
								break 'b79;
							} else {
								v299 = splat(0u32 as u32);
								break 'b79;
							}
						}
						'b82: {
							if ((10u32 < v62)) {
								v305 = v15.wrapping_add((((10u32.wrapping_mul(v68) as u64)).wrapping_mul(4u64)));
								v307 = (((v16.wrapping_add(40u64) as u64)) as *const u32).read_unaligned();
								v309 = i9dba7304ac74db9f(cx, fp.wrapping_add(24576), v118[0], v118[1], v118[2], v118[3], v305, ((v307 as u16)), v114[0], v114[1], v114[2], v114[3]);
								v310 = v309;
								v313 = v310;
								break 'b82;
							} else {
								v313 = splat(0u32 as u32);
								break 'b82;
							}
						}
						'b85: {
							if ((11u32 < v62)) {
								v319 = v15.wrapping_add((((11u32.wrapping_mul(v68) as u64)).wrapping_mul(4u64)));
								v321 = (((v16.wrapping_add(44u64) as u64)) as *const u32).read_unaligned();
								v323 = i9dba7304ac74db9f(cx, fp.wrapping_add(24576), v118[0], v118[1], v118[2], v118[3], v319, ((v321 as u16)), v114[0], v114[1], v114[2], v114[3]);
								v324 = v323;
								v327 = v324;
								break 'b85;
							} else {
								v327 = splat(0u32 as u32);
								break 'b85;
							}
						}
						'b88: {
							if ((12u32 < v62)) {
								v333 = v15.wrapping_add((((12u32.wrapping_mul(v68) as u64)).wrapping_mul(4u64)));
								v335 = (((v16.wrapping_add(48u64) as u64)) as *const u32).read_unaligned();
								v337 = i9dba7304ac74db9f(cx, fp.wrapping_add(24576), v118[0], v118[1], v118[2], v118[3], v333, ((v335 as u16)), v114[0], v114[1], v114[2], v114[3]);
								v338 = v337;
								v341 = v338;
								break 'b88;
							} else {
								v341 = splat(0u32 as u32);
								break 'b88;
							}
						}
						'b91: {
							if ((13u32 < v62)) {
								v347 = v15.wrapping_add((((13u32.wrapping_mul(v68) as u64)).wrapping_mul(4u64)));
								v349 = (((v16.wrapping_add(52u64) as u64)) as *const u32).read_unaligned();
								v351 = i9dba7304ac74db9f(cx, fp.wrapping_add(24576), v118[0], v118[1], v118[2], v118[3], v347, ((v349 as u16)), v114[0], v114[1], v114[2], v114[3]);
								v352 = v351;
								v355 = v352;
								break 'b91;
							} else {
								v355 = splat(0u32 as u32);
								break 'b91;
							}
						}
						'b94: {
							if ((14u32 < v62)) {
								v361 = v15.wrapping_add((((14u32.wrapping_mul(v68) as u64)).wrapping_mul(4u64)));
								v363 = (((v16.wrapping_add(56u64) as u64)) as *const u32).read_unaligned();
								v365 = i9dba7304ac74db9f(cx, fp.wrapping_add(24576), v118[0], v118[1], v118[2], v118[3], v361, ((v363 as u16)), v114[0], v114[1], v114[2], v114[3]);
								v366 = v365;
								v369 = v366;
								break 'b94;
							} else {
								v369 = splat(0u32 as u32);
								break 'b94;
							}
						}
						'b97: {
							if ((15u32 < v62)) {
								v375 = v15.wrapping_add((((15u32.wrapping_mul(v68) as u64)).wrapping_mul(4u64)));
								v377 = (((v16.wrapping_add(60u64) as u64)) as *const u32).read_unaligned();
								v379 = i9dba7304ac74db9f(cx, fp.wrapping_add(24576), v118[0], v118[1], v118[2], v118[3], v375, ((v377 as u16)), v114[0], v114[1], v114[2], v114[3]);
								v380 = v379;
								v383 = v380;
								break 'b97;
							} else {
								v383 = splat(0u32 as u32);
								break 'b97;
							}
						}
						v385 = orr_r(v285, ({ let mut _o = [Z; 4]; let mut r = 0usize; while r < 4 { _o[r] = vshlq_u32(v299.0[r], vdupq_n_s32((((16u32 as u32) % 32) as i32))); r += 1; } R(_o) }));
						v387 = orr_r(v313, ({ let mut _o = [Z; 4]; let mut r = 0usize; while r < 4 { _o[r] = vshlq_u32(v327.0[r], vdupq_n_s32((((16u32 as u32) % 32) as i32))); r += 1; } R(_o) }));
						v389 = orr_r(v341, ({ let mut _o = [Z; 4]; let mut r = 0usize; while r < 4 { _o[r] = vshlq_u32(v355.0[r], vdupq_n_s32((((16u32 as u32) % 32) as i32))); r += 1; } R(_o) }));
						v391 = orr_r(v369, ({ let mut _o = [Z; 4]; let mut r = 0usize; while r < 4 { _o[r] = vshlq_u32(v383.0[r], vdupq_n_s32((((16u32 as u32) % 32) as i32))); r += 1; } R(_o) }));
						(v132, v133, v134, v135, v136, v137, v138, v139) = (v262, v264, v266, v268, v385, v387, v389, v391);
						break 'b17;
					} else {
						(v132, v133, v134, v135, v136, v137, v138, v139) = (v262, v264, v266, v268, splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32));
						break 'b17;
					}
				} else {
					(v132, v133, v134, v135, v136, v137, v138, v139) = (splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32));
					break 'b17;
				}
			}
			v140 = add_r(v112, splat(1u32 as u32));
			v144 = ld_u32((0u64.wrapping_add((v19 as u64))) as *const u8, ix_on(v118, v140), 4);
			v148 = ld_u32((0u64.wrapping_add((v19 as u64))) as *const u8, ix_on(v118, v112), 4);
			v149 = add_r(v148, v108);
			(v393, v394, v395, v396, v397) = (v118, v149, v33, splat(f32::from_bits(0u32).to_bits()), splat(f32::from_bits(0u32).to_bits()));
			'l21: loop {
				v398 = any(&v393);
				if v398 {
					v401 = clt_r(v394, v144);
					v402 = and_r(v393, v401);
					v403 = any(&v402);
					if v403 {
						v407 = mul64(cat_w(v394, R([vdupq_n_u32(0); 4])), splat64(4u64 as u64));
						v409 = ld_u32((0u64.wrapping_add((v20 as u64))) as *const u8, ix_on(v402, v394), 4);
						v410 = v409;
						(v413, v414, v415) = (v402, 0u32, v410);
						'l32: loop {
							'b40: {
								v416 = any(&v413);
								if v416 {
									'b42: {
										v430 = (v414 < v64);
										if v430 {
											v435 = bsl_r(v413, ({ let mut _o = [Z; 4]; let mut r = 0usize; while r < 4 { _o[r] = vcgeq_s32(vreinterpretq_s32_u32(v415.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r])); r += 1; } R(_o) }), splat(if v430 { u32::MAX } else { 0 }));
											v438 = v435;
											break 'b42;
										} else {
											v438 = splat(if v430 { u32::MAX } else { 0 });
											break 'b42;
										}
									}
									v439 = v438;
									v440 = and_r(v413, v439);
									v441 = any(&v440);
									if v441 {
										'b57: {
											v445 = { let mut _o = [Z; 4]; let mut r = 0usize; while r < 4 { _o[r] = vshlq_u32(v415.0[r], vdupq_n_s32((((2u32 as u32) % 32) as i32))); r += 1; } R(_o) };
											v449 = ld_u32((0u64.wrapping_add((v17 as u64))) as *const u8, ix_on(v440, v445), 4);
											v450 = add_r(v445, splat(1u32 as u32));
											v454 = ld_u32((0u64.wrapping_add((v17 as u64))) as *const u8, ix_on(v440, v450), 4);
											v455 = and_r(v449, splat(65535u32 as u32));
											v456 = { let mut _o = [Z; 4]; let mut r = 0usize; while r < 4 { _o[r] = vshlq_u32(v449.0[r], vdupq_n_s32(-(((24u32 as u32) % 32) as i32))); r += 1; } R(_o) };
											if v121 {
												v459 = { let mut _o = [Z; 4]; let mut r = 0usize; while r < 4 { _o[r] = vshlq_u32(v455.0[r], vdupq_n_s32(-(((1u32 as u32) % 32) as i32))); r += 1; } R(_o) };
												v463 = and_r(sub_r(R([vdupq_n_u32(0); 4]), and_r(ceq_r(v459, splat(0u32 as u32)), splat(1))), v132);
												v468 = orr_r(v463, and_r(sub_r(R([vdupq_n_u32(0); 4]), and_r(ceq_r(v459, splat(1u32 as u32)), splat(1))), v133));
												v473 = orr_r(v468, and_r(sub_r(R([vdupq_n_u32(0); 4]), and_r(ceq_r(v459, splat(2u32 as u32)), splat(1))), v134));
												v478 = orr_r(v473, and_r(sub_r(R([vdupq_n_u32(0); 4]), and_r(ceq_r(v459, splat(3u32 as u32)), splat(1))), v135));
												v482 = and_r(({ let mut _o = [Z; 4]; let mut r = 0usize; while r < 4 { _o[r] = vshlq_u32(v478.0[r], vnegq_s32(vreinterpretq_s32_u32(vandq_u32(({ let mut _o = [Z; 4]; let mut r = 0usize; while r < 4 { _o[r] = vshlq_u32(and_r(v455, splat(1u32 as u32)).0[r], vdupq_n_s32((((4u32 as u32) % 32) as i32))); r += 1; } R(_o) }).0[r], vdupq_n_u32(31))))); r += 1; } R(_o) }), splat(65535u32 as u32));
												v485 = v482;
												break 'b57;
											} else {
												if v122 {
													v503 = { let mut _o = [Z; 4]; let mut r = 0usize; while r < 4 { _o[r] = vshlq_u32(v455.0[r], vdupq_n_s32(-(((1u32 as u32) % 32) as i32))); r += 1; } R(_o) };
													v507 = and_r(sub_r(R([vdupq_n_u32(0); 4]), and_r(ceq_r(v503, splat(0u32 as u32)), splat(1))), v132);
													v512 = orr_r(v507, and_r(sub_r(R([vdupq_n_u32(0); 4]), and_r(ceq_r(v503, splat(1u32 as u32)), splat(1))), v133));
													v517 = orr_r(v512, and_r(sub_r(R([vdupq_n_u32(0); 4]), and_r(ceq_r(v503, splat(2u32 as u32)), splat(1))), v134));
													v522 = orr_r(v517, and_r(sub_r(R([vdupq_n_u32(0); 4]), and_r(ceq_r(v503, splat(3u32 as u32)), splat(1))), v135));
													v527 = orr_r(v522, and_r(sub_r(R([vdupq_n_u32(0); 4]), and_r(ceq_r(v503, splat(4u32 as u32)), splat(1))), v136));
													v532 = orr_r(v527, and_r(sub_r(R([vdupq_n_u32(0); 4]), and_r(ceq_r(v503, splat(5u32 as u32)), splat(1))), v137));
													v537 = orr_r(v532, and_r(sub_r(R([vdupq_n_u32(0); 4]), and_r(ceq_r(v503, splat(6u32 as u32)), splat(1))), v138));
													v542 = orr_r(v537, and_r(sub_r(R([vdupq_n_u32(0); 4]), and_r(ceq_r(v503, splat(7u32 as u32)), splat(1))), v139));
													v546 = and_r(({ let mut _o = [Z; 4]; let mut r = 0usize; while r < 4 { _o[r] = vshlq_u32(v542.0[r], vnegq_s32(vreinterpretq_s32_u32(vandq_u32(({ let mut _o = [Z; 4]; let mut r = 0usize; while r < 4 { _o[r] = vshlq_u32(and_r(v455, splat(1u32 as u32)).0[r], vdupq_n_s32((((4u32 as u32) % 32) as i32))); r += 1; } R(_o) }).0[r], vdupq_n_u32(31))))); r += 1; } R(_o) }), splat(65535u32 as u32));
													v485 = v546;
													break 'b57;
												} else {
													v551 = add64(splat64(v15 as u64), mul64(cat_w(mul_r(v455, splat(v68 as u32)), R([vdupq_n_u32(0); 4])), splat64(4u64 as u64)));
													v555 = { let c0: R<4> = and_r(and_r(({ let mut _o = [Z; 4]; let mut r = 0usize; while r < 4 { _o[r] = vshlq_u32(v449.0[r], vdupq_n_s32(-(((16u32 as u32) % 32) as i32))); r += 1; } R(_o) }), splat(255u32 as u32)), splat(0xffff)); i9a8a323ceb6ce8f7(cx, fp.wrapping_add(24576), v440[0], v440[1], v440[2], v440[3], v551[0], v551[1], v551[2], v551[3], v551[4], v551[5], v551[6], v551[7], c0[0], c0[1], c0[2], c0[3], v114[0], v114[1], v114[2], v114[3]) };
													v556 = v555;
													v485 = v556;
													break 'b57;
												}
											}
										}
										'b65: {
											v486 = ceq_r(v456, splat(1u32 as u32));
											v487 = clt_r(v485, v454);
											v488 = and_r(v486, splat(1));
											v490 = and_r(v488, and_r(v487, splat(1)));
											v491 = ceq_r(v456, splat(0u32 as u32));
											v492 = ceq_r(v485, v454);
											v493 = and_r(v491, splat(1));
											v497 = cne_r(orr_r(v490, and_r(v493, and_r(v492, splat(1)))), R([vdupq_n_u32(0); 4]));
											v499 = ceq_r(v456, splat(2u32 as u32));
											v500 = and_r(v440, v499);
											v501 = any(&v500);
											if v501 {
												v561 = add64(splat64(v18 as u64), mul64(cat_w(mul_r(v454, splat(16u32 as u32)), R([vdupq_n_u32(0); 4])), splat64(4u64 as u64)));
												v563 = and_r(v485, splat(0xffff));
												v564 = clt_r(v563, splat(512u32 as u32));
												v565 = v564;
												v566 = and_r(v500, v565);
												v571 = lda_u32(add64(v561, mul64(cat_w(({ let mut _o = [Z; 4]; let mut r = 0usize; while r < 4 { _o[r] = vshlq_u32(v563.0[r], vdupq_n_s32(-(((5u32 as u32) % 32) as i32))); r += 1; } R(_o) }), R([vdupq_n_u32(0); 4])), splat64(4u64 as u64))), v566);
												v577 = bsl_r(v500, and_r(v564, cne_r(and_r(({ let mut _o = [Z; 4]; let mut r = 0usize; while r < 4 { _o[r] = vshlq_u32(v571.0[r], vnegq_s32(vreinterpretq_s32_u32(vandq_u32(and_r(v563, splat(31u32 as u32)).0[r], vdupq_n_u32(31))))); r += 1; } R(_o) }), splat(1u32 as u32)), splat(0u32 as u32))), v497);
												v580 = v577;
												break 'b65;
											} else {
												v580 = v497;
												break 'b65;
											}
										}
										v583 = add_r(v445, sub_r(splat(3u32 as u32), and_r(v580, splat(1))));
										v587 = ld_u32((0u64.wrapping_add((v17 as u64))) as *const u8, ix_on(v440, v583), 4);
										v590 = bsl_r(v440, v587, v415);
										if v441 {
											v592 = v414.wrapping_add(1u32);
											(v413, v414, v415) = (v440, v592, v590);
											continue 'l32;
										} else {
											v418 = v590;
											break 'b40;
										}
									} else {
										v418 = v415;
										break 'b40;
									}
								} else {
									v418 = v415;
									break 'b40;
								}
							}
							'b49: {
								v419 = v418;
								v421 = ({ let mut _o = [Z; 4]; let mut r = 0usize; while r < 4 { _o[r] = vcgeq_s32(vreinterpretq_s32_u32(v419.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r])); r += 1; } R(_o) });
								v422 = and_r(v402, v421);
								v423 = f32::from_bits(2143289344u32 as u32);
								v424 = bsl_r(v422, splat(v423.to_bits()), v396);
								v425 = bsl_r(v422, splat(v423.to_bits()), v397);
								v426 = orr_r(v395, v422);
								v427 = bic_r(v402, v426);
								v428 = any(&v427);
								if v428 {
									v597 = sub_r(R([vdupq_n_u32(0); 4]), add_r(v419, splat((1i64 as i32) as u32)));
									v599 = ld_u32((0u64.wrapping_add((v21 as u64))) as *const u8, ix_on(v427, v394), 4);
									v600 = mul_r(splat(2u32 as u32), v597);
									v604 = ld_u32((0u64.wrapping_add((v22 as u64))) as *const u8, ix_on(v427, v600), 4);
									v605 = { let mut _o = [Z; 4]; let mut r = 0usize; while r < 4 { _o[r] = vfmaq_f32_bits(v599.0[r], v604.0[r], v425.0[r]); r += 1; } R(_o) };
									v606 = bsl_r(v427, v605, v425);
									v607 = add_r(v600, splat(1u32 as u32));
									v611 = ld_u32((0u64.wrapping_add((v22 as u64))) as *const u8, ix_on(v427, v607), 4);
									v612 = { let mut _o = [Z; 4]; let mut r = 0usize; while r < 4 { _o[r] = vfmaq_f32_bits(v599.0[r], v611.0[r], v424.0[r]); r += 1; } R(_o) };
									v613 = bsl_r(v427, v612, v424);
									(v616, v617) = (v613, v606);
									break 'b49;
								} else {
									(v616, v617) = (v424, v425);
									break 'b49;
								}
							}
							if v428 {
								v619 = add_r(v394, splat(v66 as u32));
								(v393, v394, v395, v396, v397) = (v427, v619, v426, v616, v617);
								continue 'l21;
							} else {
								(v125, v126) = (v617, v616);
								break 'b14;
							}
						}
					} else {
						(v125, v126) = (v397, v396);
						break 'b14;
					}
				} else {
					(v125, v126) = (v397, v396);
					break 'b14;
				}
			}
		} else {
			(v125, v126) = (splat(f32::from_bits(0u32).to_bits()), splat(f32::from_bits(0u32).to_bits()));
			break 'b14;
		}
	}
	'b22: {
		if ((v66 != 1u32)) {
			v623 = mul_r(splat((2i64 as i32) as u32), v102);
			staf_u32(add64(splat64(v24 as u64), mul64(sx64(v623), splat64(4u64 as u64))), v125);
			staf_u32(add64(splat64(v24 as u64), mul64(sx64(add_r(v623, splat((1i64 as i32) as u32))), splat64(4u64 as u64))), v126);
			break 'b22;
		} else {
			break 'b22;
		}
	}
	(st.add(576) as *mut u32).write_unaligned(v66);
	(st.add(592) as *mut u32).write_unaligned(v105);
	(st.add(608) as *mut R<4>).write_unaligned(v107);
	(st.add(672) as *mut R<4>).write_unaligned(v108);
	(st.add(736) as *mut R<4>).write_unaligned(v116);
	(st.add(800) as *mut R<4>).write_unaligned(v117);
	(st.add(864) as *mut R<4>).write_unaligned(v118);
	(st.add(928) as *mut bool).write_unaligned(v119);
	(st.add(944) as *mut R<4>).write_unaligned(v125);
	(st.add(1008) as *mut R<4>).write_unaligned(v126);
	return 1;
}

