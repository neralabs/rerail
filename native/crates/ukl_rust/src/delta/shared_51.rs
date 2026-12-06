//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, improper_ctypes_definitions, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use core::arch::aarch64::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::neon::w8::*;
use super::shared::*;

/// `ch_lower`, called.
pub(super) unsafe extern "C" fn ia0c1b6bd3e7d2a6f(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0: u64, a1: u64, a2_0: uint32x4_t, a2_1: uint32x4_t, a3_0: uint32x4_t, a3_1: uint32x4_t, a4_0: uint32x4_t, a4_1: uint32x4_t, a5: u64, a6_0: uint32x4_t, a6_1: uint32x4_t, a7: bool) -> R<2> {
	let k = R([k_0, k_1]);
	let a2 = R([a2_0, a2_1]);
	let a3 = R([a3_0, a3_1]);
	let a4 = R([a4_0, a4_1]);
	let a6 = R([a6_0, a6_1]);
	let mut v24: R<2>;
	let mut v34: R<2>;
	let mut v36: u32;
	let mut v38: i64;
	let mut v58: u32;
	let mut v60: u32;
	let mut v61: R<2>;
	let mut v63: R<2>;
	let mut v64: R<2>;
	let mut v65: R<2>;
	let mut v66: bool;
	let mut v68: R<2>;
	let mut v69: R<4>;
	let mut v71: R<4>;
	let mut v73: R<4>;
	let mut v74: R<2>;
	let mut v77: R<4>;
	let mut v78: R<2>;
	let mut v81: R<4>;
	let mut v82: R<2>;
	let mut v84: u32;
	let mut v85: i64;
	let mut v87: u32;
	let mut v88: i64;
	let mut v90: u32;
	let mut v91: i64;
	let mut v92: R<4>;
	let mut v1503: u64;
	let mut v93: R<2>;
	let mut v99: R<2>;
	let mut v100: R<4>;
	let mut v101: R<4>;
	let mut v102: R<2>;
	let mut v103: R<2>;
	let mut v104: R<2>;
	let mut v105: R<2>;
	let mut v106: R<2>;
	let mut v97: R<2>;
	let mut v107: bool;
	let mut v184: R<2>;
	let mut v186: R<2>;
	let mut v187: R<2>;
	let mut v188: bool;
	let mut v109: R<2>;
	let mut v110: R<2>;
	let mut v111: R<2>;
	let mut v112: R<2>;
	let mut v191: R<2>;
	let mut v192: R<2>;
	let mut v193: R<4>;
	let mut v195: R<4>;
	let mut v197: R<4>;
	let mut v198: R<4>;
	let mut v199: R<2>;
	let mut v200: R<2>;
	let mut v203: R<4>;
	let mut v204: R<4>;
	let mut v205: R<2>;
	let mut v206: R<2>;
	let mut v207: R<2>;
	let mut v210: R<4>;
	let mut v211: R<2>;
	let mut v213: R<2>;
	let mut v214: R<2>;
	let mut v216: R<2>;
	let mut v217: R<2>;
	let mut v220: R<2>;
	let mut v221: R<2>;
	let mut v222: R<2>;
	let mut v223: R<2>;
	let mut v224: R<2>;
	let mut v226: R<2>;
	let mut v227: R<2>;
	let mut v228: bool;
	let mut v113: R<2>;
	let mut v116: R<2>;
	let mut v117: i64;
	let mut v118: R<2>;
	let mut v119: R<2>;
	let mut v121: R<4>;
	let mut v124: R<2>;
	let mut v126: R<4>;
	let mut v129: R<2>;
	let mut v131: R<4>;
	let mut v132: R<2>;
	let mut v134: R<2>;
	let mut v136: R<4>;
	let mut v137: R<2>;
	let mut v139: R<2>;
	let mut v143: R<2>;
	let mut v145: R<4>;
	let mut v146: R<2>;
	let mut v147: R<2>;
	let mut v148: R<2>;
	let mut v149: R<2>;
	let mut v153: R<2>;
	let mut v155: R<4>;
	let mut v156: R<2>;
	let mut v160: R<2>;
	let mut v162: R<4>;
	let mut v164: R<2>;
	let mut v168: R<2>;
	let mut v172: R<2>;
	let mut v176: R<2>;
	let mut v181: R<2>;
	let mut v182: bool;
	let mut v231: R<2>;
	let mut v235: R<2>;
	let mut v239: R<2>;
	let mut v243: R<2>;
	let mut v247: R<2>;
	let mut v251: R<2>;
	let mut v255: R<2>;
	let mut v259: R<2>;
	let mut v272: R<2>;
	let mut v273: u32;
	let mut v274: R<2>;
	let mut v275: R<2>;
	let mut v276: R<2>;
	let mut v265: R<2>;
	let mut v266: R<2>;
	let mut v267: R<2>;
	let mut v268: R<2>;
	let mut v277: bool;
	let mut v269: R<2>;
	let mut v270: bool;
	let mut v286: R<2>;
	let mut v287: R<2>;
	let mut v288: bool;
	let mut v279: R<2>;
	let mut v280: R<2>;
	let mut v281: R<2>;
	let mut v415: R<2>;
	let mut v416: u32;
	let mut v417: R<4>;
	let mut v418: R<2>;
	let mut v419: R<2>;
	let mut v420: R<2>;
	let mut v421: R<2>;
	let mut v422: R<2>;
	let mut v423: R<2>;
	let mut v292: R<2>;
	let mut v294: R<2>;
	let mut v295: R<2>;
	let mut v296: R<2>;
	let mut v297: R<2>;
	let mut v298: R<2>;
	let mut v299: bool;
	let mut v282: R<2>;
	let mut v283: bool;
	let mut v424: bool;
	let mut v302: R<4>;
	let mut v303: R<4>;
	let mut v304: R<2>;
	let mut v306: u32;
	let mut v307: u32;
	let mut v308: R<2>;
	let mut v310: R<4>;
	let mut v313: R<2>;
	let mut v314: R<2>;
	let mut v315: R<2>;
	let mut v316: bool;
	let mut v319: R<2>;
	let mut v320: R<2>;
	let mut v321: R<2>;
	let mut v401: R<2>;
	let mut v408: R<2>;
	let mut v410: R<2>;
	let mut v433: R<2>;
	let mut v434: R<2>;
	let mut v435: bool;
	let mut v426: R<2>;
	let mut v427: R<2>;
	let mut v428: R<2>;
	let mut v325: R<4>;
	let mut v326: R<2>;
	let mut v328: R<2>;
	let mut v329: R<2>;
	let mut v330: R<2>;
	let mut v331: R<2>;
	let mut v334: R<2>;
	let mut v337: R<2>;
	let mut v338: R<2>;
	let mut v339: bool;
	let mut v342: R<2>;
	let mut v343: R<2>;
	let mut v322: R<2>;
	let mut v323: bool;
	let mut v438: bool;
	let mut v429: R<2>;
	let mut v430: bool;
	let mut v360: R<2>;
	let mut v345: R<2>;
	let mut v346: R<2>;
	let mut v347: R<2>;
	let mut v348: R<2>;
	let mut v349: R<2>;
	let mut v351: R<2>;
	let mut v352: R<2>;
	let mut v353: R<2>;
	let mut v354: R<2>;
	let mut v355: R<2>;
	let mut v356: bool;
	let mut v398: u32;
	let mut v442: R<2>;
	let mut v445: R<2>;
	let mut v1265: R<2>;
	let mut v1266: bool;
	let mut v363: R<2>;
	let mut v366: R<2>;
	let mut v367: R<2>;
	let mut v370: R<2>;
	let mut v373: u32;
	let mut v374: R<2>;
	let mut v379: u32;
	let mut v380: R<2>;
	let mut v382: R<4>;
	let mut v383: R<4>;
	let mut v387: u32;
	let mut v388: R<2>;
	let mut v390: R<4>;
	let mut v391: R<4>;
	let mut v446: R<2>;
	let mut v447: R<2>;
	let mut v448: R<2>;
	let mut v449: R<2>;
	let mut v450: bool;
	let mut v1270: R<2>;
	let mut v1276: R<2>;
	let mut v1282: R<2>;
	let mut v1288: R<2>;
	let mut v1294: R<2>;
	let mut v1300: R<2>;
	let mut v1306: R<2>;
	let mut v1312: R<2>;
	let mut v1316: R<2>;
	let mut v1318: R<2>;
	let mut v1319: R<2>;
	let mut v1322: R<2>;
	let mut v1323: R<2>;
	let mut v452: bool;
	let mut v455: R<2>;
	let mut v1324: R<2>;
	let mut v1325: bool;
	let mut v492: R<2>;
	let mut v490: R<2>;
	let mut v459: R<4>;
	let mut v460: R<2>;
	let mut v461: R<4>;
	let mut v462: R<2>;
	let mut v463: R<4>;
	let mut v465: R<4>;
	let mut v467: R<4>;
	let mut v469: R<2>;
	let mut v472: R<4>;
	let mut v473: R<2>;
	let mut v476: R<4>;
	let mut v477: R<2>;
	let mut v480: R<4>;
	let mut v481: R<4>;
	let mut v482: R<2>;
	let mut v484: R<2>;
	let mut v485: R<2>;
	let mut v486: bool;
	let mut v1328: R<2>;
	let mut v1334: R<2>;
	let mut v1340: R<2>;
	let mut v1346: R<2>;
	let mut v1352: R<2>;
	let mut v1358: R<2>;
	let mut v1364: R<2>;
	let mut v1370: R<2>;
	let mut v1371: u32;
	let mut v1372: R<2>;
	let mut v1373: R<2>;
	let mut v1374: R<2>;
	let mut v493: R<2>;
	let mut v495: R<2>;
	let mut v496: u32;
	let mut v497: R<2>;
	let mut v649: R<4>;
	let mut v1504: u64;
	let mut v651: R<2>;
	let mut v653: R<2>;
	let mut v654: R<2>;
	let mut v655: R<2>;
	let mut v656: R<2>;
	let mut v657: R<2>;
	let mut v658: R<2>;
	let mut v659: R<2>;
	let mut v662: R<2>;
	let mut v663: R<2>;
	let mut v664: R<2>;
	let mut v665: R<2>;
	let mut v1375: bool;
	let mut v498: bool;
	let mut v666: R<2>;
	let mut v667: R<2>;
	let mut v668: bool;
	let mut v1384: R<2>;
	let mut v1385: R<2>;
	let mut v1386: bool;
	let mut v1377: R<2>;
	let mut v1378: R<2>;
	let mut v1379: R<2>;
	let mut v504: R<2>;
	let mut v508: R<2>;
	let mut v509: R<2>;
	let mut v510: bool;
	let mut v500: R<2>;
	let mut v672: R<2>;
	let mut v673: R<2>;
	let mut v674: R<2>;
	let mut v675: R<2>;
	let mut v676: R<2>;
	let mut v677: R<2>;
	let mut v1390: R<2>;
	let mut v1392: R<2>;
	let mut v1393: R<2>;
	let mut v1394: R<2>;
	let mut v1395: R<2>;
	let mut v1396: R<2>;
	let mut v1397: bool;
	let mut v1380: R<2>;
	let mut v1381: bool;
	let mut v513: u64;
	let mut v516: R<2>;
	let mut v517: R<2>;
	let mut v518: R<2>;
	let mut v519: bool;
	let mut v501: R<2>;
	let mut v502: R<2>;
	let mut v537: R<2>;
	let mut v538: u32;
	let mut v539: R<2>;
	let mut v682: R<2>;
	let mut v685: R<2>;
	let mut v678: R<2>;
	let mut v679: bool;
	let mut v1400: R<4>;
	let mut v1401: R<4>;
	let mut v1402: R<2>;
	let mut v1403: R<2>;
	let mut v1405: R<2>;
	let mut v1407: R<2>;
	let mut v1408: R<2>;
	let mut v1409: R<2>;
	let mut v1410: bool;
	let mut v1413: R<2>;
	let mut v1414: R<2>;
	let mut v1415: R<2>;
	let mut v1494: R<2>;
	let mut v1498: R<2>;
	let mut v1500: R<2>;
	let mut v522: R<2>;
	let mut v523: R<2>;
	let mut v524: R<2>;
	let mut v527: R<2>;
	let mut v540: bool;
	let mut v686: R<2>;
	let mut v687: R<2>;
	let mut v689: R<2>;
	let mut v690: R<2>;
	let mut v691: R<2>;
	let mut v692: R<2>;
	let mut v694: R<2>;
	let mut v695: R<2>;
	let mut v698: R<2>;
	let mut v700: R<2>;
	let mut v701: u32;
	let mut v702: R<2>;
	let mut v703: R<2>;
	let mut v704: R<2>;
	let mut v705: R<2>;
	let mut v706: R<2>;
	let mut v1262: u32;
	let mut v1419: R<4>;
	let mut v1420: R<2>;
	let mut v1422: R<2>;
	let mut v1423: R<2>;
	let mut v1424: R<2>;
	let mut v1425: R<2>;
	let mut v1426: R<2>;
	let mut v1427: R<2>;
	let mut v1430: R<2>;
	let mut v1433: R<2>;
	let mut v1434: R<2>;
	let mut v1437: R<2>;
	let mut v1438: R<2>;
	let mut v1439: R<2>;
	let mut v1440: R<2>;
	let mut v1416: R<2>;
	let mut v1417: bool;
	let mut v528: R<2>;
	let mut v529: R<2>;
	let mut v530: R<2>;
	let mut v531: R<2>;
	let mut v532: bool;
	let mut v551: R<2>;
	let mut v554: R<2>;
	let mut v555: R<2>;
	let mut v556: bool;
	let mut v542: R<2>;
	let mut v707: bool;
	let mut v1442: R<2>;
	let mut v1443: R<2>;
	let mut v1444: R<2>;
	let mut v1445: R<2>;
	let mut v1446: R<2>;
	let mut v1448: R<2>;
	let mut v1449: R<2>;
	let mut v1450: R<2>;
	let mut v1451: R<2>;
	let mut v1452: R<2>;
	let mut v1453: bool;
	let mut v1489: u32;
	let mut v534: u32;
	let mut v559: u64;
	let mut v563: R<2>;
	let mut v564: R<2>;
	let mut v565: R<2>;
	let mut v566: R<2>;
	let mut v567: bool;
	let mut v544: R<2>;
	let mut v547: R<2>;
	let mut v548: R<2>;
	let mut v549: bool;
	let mut v718: R<2>;
	let mut v719: R<2>;
	let mut v720: bool;
	let mut v709: R<2>;
	let mut v710: R<2>;
	let mut v711: R<2>;
	let mut v712: R<2>;
	let mut v713: R<2>;
	let mut v1457: R<2>;
	let mut v1459: R<2>;
	let mut v1465: R<2>;
	let mut v1471: R<2>;
	let mut v1473: R<4>;
	let mut v1474: R<4>;
	let mut v1479: R<2>;
	let mut v1481: R<4>;
	let mut v1482: R<4>;
	let mut v570: u32;
	let mut v573: R<2>;
	let mut v574: R<2>;
	let mut v577: R<4>;
	let mut v578: R<2>;
	let mut v580: R<2>;
	let mut v583: R<2>;
	let mut v584: R<2>;
	let mut v585: bool;
	let mut v723: R<4>;
	let mut v725: R<2>;
	let mut v727: R<2>;
	let mut v728: R<2>;
	let mut v729: R<2>;
	let mut v730: R<2>;
	let mut v731: R<2>;
	let mut v732: bool;
	let mut v714: R<2>;
	let mut v715: bool;
	let mut v588: R<2>;
	let mut v591: R<2>;
	let mut v592: u32;
	let mut v593: R<2>;
	let mut v735: R<4>;
	let mut v736: R<4>;
	let mut v737: R<2>;
	let mut v739: R<2>;
	let mut v740: R<2>;
	let mut v741: R<2>;
	let mut v742: R<2>;
	let mut v743: R<2>;
	let mut v744: bool;
	let mut v747: R<2>;
	let mut v748: R<2>;
	let mut v749: R<2>;
	let mut v750: R<2>;
	let mut v778: R<2>;
	let mut v779: R<2>;
	let mut v780: bool;
	let mut v594: bool;
	let mut v754: R<2>;
	let mut v755: R<2>;
	let mut v756: R<2>;
	let mut v757: bool;
	let mut v751: R<2>;
	let mut v752: bool;
	let mut v783: R<2>;
	let mut v784: R<2>;
	let mut v787: R<2>;
	let mut v596: bool;
	let mut v760: R<4>;
	let mut v761: R<2>;
	let mut v763: R<2>;
	let mut v766: R<2>;
	let mut v775: u32;
	let mut v788: R<2>;
	let mut v789: bool;
	let mut v600: R<2>;
	let mut v603: R<2>;
	let mut v767: R<2>;
	let mut v768: R<2>;
	let mut v769: R<2>;
	let mut v771: R<2>;
	let mut v772: R<2>;
	let mut v773: R<2>;
	let mut v798: R<2>;
	let mut v799: u32;
	let mut v800: R<2>;
	let mut v793: R<2>;
	let mut v794: R<2>;
	let mut v795: R<2>;
	let mut v796: R<2>;
	let mut v604: R<2>;
	let mut v605: R<2>;
	let mut v606: bool;
	let mut v801: bool;
	let mut v608: R<2>;
	let mut v611: R<2>;
	let mut v612: R<2>;
	let mut v613: R<2>;
	let mut v614: R<2>;
	let mut v615: R<2>;
	let mut v616: R<2>;
	let mut v617: bool;
	let mut v822: bool;
	let mut v803: R<2>;
	let mut v861: R<2>;
	let mut v862: R<2>;
	let mut v863: R<2>;
	let mut v866: R<2>;
	let mut v867: R<2>;
	let mut v868: R<2>;
	let mut v869: R<2>;
	let mut v870: R<2>;
	let mut v871: R<2>;
	let mut v872: R<2>;
	let mut v874: R<2>;
	let mut v876: R<2>;
	let mut v877: R<2>;
	let mut v879: R<2>;
	let mut v880: R<2>;
	let mut v881: bool;
	let mut v884: R<2>;
	let mut v885: R<2>;
	let mut v886: R<2>;
	let mut v887: R<2>;
	let mut v888: R<2>;
	let mut v620: R<2>;
	let mut v621: R<2>;
	let mut v624: R<4>;
	let mut v627: R<4>;
	let mut v826: R<2>;
	let mut v829: R<2>;
	let mut v804: R<2>;
	let mut v806: R<2>;
	let mut v807: R<2>;
	let mut v808: R<2>;
	let mut v809: R<2>;
	let mut v810: R<2>;
	let mut v811: R<2>;
	let mut v813: R<2>;
	let mut v814: R<2>;
	let mut v815: R<2>;
	let mut v816: R<2>;
	let mut v817: R<2>;
	let mut v818: R<2>;
	let mut v819: R<2>;
	let mut v820: R<2>;
	let mut v893: R<2>;
	let mut v896: R<2>;
	let mut v897: R<2>;
	let mut v898: R<2>;
	let mut v899: bool;
	let mut v889: R<2>;
	let mut v890: R<2>;
	let mut v891: bool;
	let mut v628: R<4>;
	let mut v633: R<2>;
	let mut v635: R<2>;
	let mut v637: R<2>;
	let mut v640: R<2>;
	let mut v641: R<2>;
	let mut v642: R<2>;
	let mut v643: R<2>;
	let mut v644: bool;
	let mut v830: R<2>;
	let mut v831: R<2>;
	let mut v832: bool;
	let mut v902: R<2>;
	let mut v903: R<2>;
	let mut v904: bool;
	let mut v907: R<2>;
	let mut v937: R<2>;
	let mut v940: R<2>;
	let mut v941: R<2>;
	let mut v942: bool;
	let mut v646: u32;
	let mut v838: u64;
	let mut v839: u32;
	let mut v841: bool;
	let mut v921: R<2>;
	let mut v922: R<2>;
	let mut v923: R<2>;
	let mut v924: bool;
	let mut v927: R<2>;
	let mut v910: R<2>;
	let mut v911: R<2>;
	let mut v912: R<2>;
	let mut v913: R<2>;
	let mut v916: R<2>;
	let mut v917: R<2>;
	let mut v919: R<2>;
	let mut v946: R<2>;
	let mut v947: R<2>;
	let mut v948: bool;
	let mut v951: R<2>;
	let mut v952: R<2>;
	let mut v844: u32;
	let mut v847: R<2>;
	let mut v850: R<2>;
	let mut v930: R<2>;
	let mut v931: R<2>;
	let mut v934: R<2>;
	let mut v928: R<2>;
	let mut v1004: R<2>;
	let mut v1005: R<2>;
	let mut v1007: R<2>;
	let mut v1008: R<2>;
	let mut v1010: R<2>;
	let mut v1011: R<2>;
	let mut v1015: R<2>;
	let mut v1018: R<2>;
	let mut v954: R<2>;
	let mut v960: R<2>;
	let mut v962: R<4>;
	let mut v967: R<2>;
	let mut v973: R<2>;
	let mut v975: R<4>;
	let mut v977: R<2>;
	let mut v983: R<2>;
	let mut v985: R<4>;
	let mut v986: R<4>;
	let mut v991: R<2>;
	let mut v993: R<4>;
	let mut v998: R<2>;
	let mut v1117: R<2>;
	let mut v1118: u32;
	let mut v1119: R<2>;
	let mut v851: R<2>;
	let mut v852: R<2>;
	let mut v853: R<2>;
	let mut v854: R<2>;
	let mut v855: bool;
	let mut v935: R<2>;
	let mut v1020: R<2>;
	let mut v1021: R<2>;
	let mut v1022: bool;
	let mut v1120: bool;
	let mut v857: u32;
	let mut v1024: R<4>;
	let mut v1026: R<2>;
	let mut v1027: R<2>;
	let mut v1028: R<2>;
	let mut v1029: R<2>;
	let mut v1030: bool;
	let mut v1033: R<2>;
	let mut v1139: R<2>;
	let mut v1140: R<2>;
	let mut v1141: bool;
	let mut v1122: R<2>;
	let mut v1040: R<4>;
	let mut v1041: R<4>;
	let mut v1042: R<2>;
	let mut v1044: R<2>;
	let mut v1047: R<2>;
	let mut v1035: R<2>;
	let mut v1036: R<2>;
	let mut v1037: R<2>;
	let mut v1038: bool;
	let mut v1144: R<4>;
	let mut v1146: R<2>;
	let mut v1147: R<4>;
	let mut v1148: R<4>;
	let mut v1149: R<2>;
	let mut v1150: R<2>;
	let mut v1152: R<2>;
	let mut v1154: R<2>;
	let mut v1156: R<4>;
	let mut v1159: R<2>;
	let mut v1160: R<2>;
	let mut v1161: bool;
	let mut v1125: R<2>;
	let mut v1132: R<2>;
	let mut v1134: R<2>;
	let mut v1135: R<2>;
	let mut v1136: R<2>;
	let mut v1048: R<2>;
	let mut v1049: R<2>;
	let mut v1050: bool;
	let mut v1099: R<2>;
	let mut v1102: R<2>;
	let mut v1164: R<4>;
	let mut v1165: R<2>;
	let mut v1166: R<2>;
	let mut v1169: R<2>;
	let mut v1170: R<2>;
	let mut v1171: R<2>;
	let mut v1172: R<2>;
	let mut v1175: R<2>;
	let mut v1177: R<4>;
	let mut v1178: R<2>;
	let mut v1179: R<2>;
	let mut v1180: bool;
	let mut v1183: R<2>;
	let mut v1184: R<2>;
	let mut v1052: R<4>;
	let mut v1053: R<4>;
	let mut v1054: R<2>;
	let mut v1056: R<2>;
	let mut v1057: R<2>;
	let mut v1058: bool;
	let mut v1107: R<2>;
	let mut v1108: R<2>;
	let mut v1109: R<2>;
	let mut v1110: R<2>;
	let mut v1111: R<2>;
	let mut v1112: R<2>;
	let mut v1113: R<2>;
	let mut v1223: R<2>;
	let mut v1224: R<2>;
	let mut v1225: R<2>;
	let mut v1226: R<2>;
	let mut v1227: R<2>;
	let mut v1228: R<2>;
	let mut v1229: bool;
	let mut v1185: R<2>;
	let mut v1187: R<2>;
	let mut v1190: R<2>;
	let mut v1191: R<2>;
	let mut v1194: R<2>;
	let mut v1198: R<2>;
	let mut v1204: R<2>;
	let mut v1206: R<4>;
	let mut v1207: R<4>;
	let mut v1212: R<2>;
	let mut v1214: R<4>;
	let mut v1215: R<4>;
	let mut v1220: R<2>;
	let mut v1221: bool;
	let mut v1063: R<2>;
	let mut v1066: R<2>;
	let mut v1068: R<2>;
	let mut v1069: R<2>;
	let mut v1070: R<2>;
	let mut v1071: R<2>;
	let mut v1072: bool;
	let mut v1233: R<2>;
	let mut v1236: R<2>;
	let mut v1237: R<2>;
	let mut v1238: R<2>;
	let mut v1239: bool;
	let mut v1259: u32;
	let mut v1076: R<2>;
	let mut v1078: R<2>;
	let mut v1079: R<2>;
	let mut v1081: R<2>;
	let mut v1082: R<2>;
	let mut v1084: R<2>;
	let mut v1085: R<2>;
	let mut v1090: R<2>;
	let mut v1093: R<2>;
	let mut v1242: R<2>;
	let mut v1245: R<2>;
	let mut v1094: R<2>;
	let mut v1095: R<2>;
	let mut v1096: R<2>;
	let mut v1246: bool;
	let mut v1249: R<2>;
	let mut v1250: R<2>;
	let mut v1253: R<2>;
	let mut v1256: R<2>;
	'b4: {
		v24 = k;
		v34 = R([vdupq_n_u32(0); 2]);
		v36 = 0u32;
		v38 = 0i64;
		v58 = (((a0.wrapping_add(176u64) as u64)) as *const u32).read_unaligned();
		v60 = (((a0.wrapping_add(180u64) as u64)) as *const u32).read_unaligned();
		v61 = icc9d24e4cfdea803(cx, fp.wrapping_add(20480), v24[0], v24[1], a0, a2[0], a2[1]);
		v63 = ceq_r(v61, splat(4294967295u32 as u32));
		v64 = and_r(v24, v63);
		v65 = bic_r(v24, v64);
		v66 = any(&v65);
		if v66 {
			v68 = { let c0: R<2> = splat(v58 as u32); i3208a6120f978add(cx, fp.wrapping_add(30208), v65[0], v65[1], a0, c0[0], c0[1], a2[0], a2[1]) };
			v69 = fla((fp as u64).wrapping_add(26880), 80);
			i071bde0aa29679b7(cx, fp.wrapping_add(30208), v65[0], v65[1], a0, v68[0], v68[1]);
			v71 = fla((fp as u64).wrapping_add(38912), 80);
			cpyb((fp as u64).wrapping_add(26880), (fp as u64).wrapping_add(38912), &v65, 80);
			v73 = { let c0: R<2> = splat(0u32 as u32); if127705edc45d57b(cx, fp.wrapping_add(30208), v65[0], v65[1], v69[0], v69[1], v69[2], v69[3], a2[0], a2[1], c0[0], c0[1]) };
			v74 = { let c0: R<2> = splat(v58 as u32); i3208a6120f978add(cx, fp.wrapping_add(30208), v65[0], v65[1], a0, c0[0], c0[1], a2[0], a2[1]) };
			i071bde0aa29679b7(cx, fp.wrapping_add(30208), v65[0], v65[1], a0, v74[0], v74[1]);
			cpyb((fp as u64).wrapping_add(26880), (fp as u64).wrapping_add(38912), &v65, 80);
			v77 = { let c0: R<2> = splat(1u32 as u32); if127705edc45d57b(cx, fp.wrapping_add(30208), v65[0], v65[1], v69[0], v69[1], v69[2], v69[3], a2[0], a2[1], c0[0], c0[1]) };
			v78 = { let c0: R<2> = splat(v58 as u32); i3208a6120f978add(cx, fp.wrapping_add(30208), v65[0], v65[1], a0, c0[0], c0[1], a2[0], a2[1]) };
			i071bde0aa29679b7(cx, fp.wrapping_add(30208), v65[0], v65[1], a0, v78[0], v78[1]);
			cpyb((fp as u64).wrapping_add(26880), (fp as u64).wrapping_add(38912), &v65, 80);
			v81 = { let c0: R<2> = splat(2u32 as u32); if127705edc45d57b(cx, fp.wrapping_add(30208), v65[0], v65[1], v69[0], v69[1], v69[2], v69[3], a2[0], a2[1], c0[0], c0[1]) };
			v82 = i6fba668ba4f7a74d(cx, fp.wrapping_add(20480), v65[0], v65[1], a0, a1, v73[0], v73[1], v73[2], v73[3], v77[0], v77[1], v77[2], v77[3]);
			v84 = (((a1.wrapping_add(436u64) as u64)) as *const u32).read_unaligned();
			v85 = (v84 as i64);
			v87 = (((a1.wrapping_add(432u64) as u64)) as *const u32).read_unaligned();
			v88 = (v87 as i64);
			v90 = (((a1.wrapping_add(440u64) as u64)) as *const u32).read_unaligned();
			v91 = (v90 as i64);
			v92 = fla((fp as u64).wrapping_add(12288), 4);
			v1503 = (fp as u64).wrapping_add(12288);
			v93 = i5cf96e2fa0bc5990(cx, fp.wrapping_add(20480), v65[0], v65[1], a0, v73[0], v73[1], v73[2], v73[3], v77[0], v77[1], v77[2], v77[3], true, (0i64 as i64), (0i64 as i64));
			{ let v = v93; { let o: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(12288)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let w: R<2> = bsl_r(v65, v, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(12288)).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } }
			(v99, v100, v101, v102, v103, v104, v105, v106) = (v65, splat64((0i64 as i64) as u64), splat64((0i64 as i64) as u64), splat(if true { u32::MAX } else { 0 }), splat(0u32 as u32), splat(4294967295u32 as u32), splat(0u32 as u32), splat(4294967295u32 as u32));
			'l3: loop {
				'b9: {
					v107 = any(&v99);
					if v107 {
						v184 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(12288)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) };
						v186 = cne_r(v184, splat(4294967295u32 as u32));
						v187 = and_r(v99, v186);
						v188 = any(&v187);
						if v188 {
							v191 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(12288)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) };
							v192 = { let c0: R<2> = splat(v60 as u32); i3208a6120f978add(cx, fp.wrapping_add(37888), v187[0], v187[1], a0, c0[0], c0[1], v191[0], v191[1]) };
							v193 = fla((fp as u64).wrapping_add(34560), 80);
							i071bde0aa29679b7(cx, fp.wrapping_add(37888), v187[0], v187[1], a0, v192[0], v192[1]);
							v195 = fla((fp as u64).wrapping_add(46592), 80);
							cpyb((fp as u64).wrapping_add(34560), (fp as u64).wrapping_add(46592), &v187, 80);
							v197 = { let c0: R<2> = splat(2u32 as u32); if127705edc45d57b(cx, fp.wrapping_add(37888), v187[0], v187[1], v193[0], v193[1], v193[2], v193[3], v191[0], v191[1], c0[0], c0[1]) };
							v198 = bsl_w(v187, v197, v100);
							v199 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(12288)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) };
							v200 = { let c0: R<2> = splat(v60 as u32); i3208a6120f978add(cx, fp.wrapping_add(37888), v187[0], v187[1], a0, c0[0], c0[1], v199[0], v199[1]) };
							i071bde0aa29679b7(cx, fp.wrapping_add(37888), v187[0], v187[1], a0, v200[0], v200[1]);
							cpyb((fp as u64).wrapping_add(34560), (fp as u64).wrapping_add(46592), &v187, 80);
							v203 = { let c0: R<2> = splat(3u32 as u32); if127705edc45d57b(cx, fp.wrapping_add(37888), v187[0], v187[1], v193[0], v193[1], v193[2], v193[3], v199[0], v199[1], c0[0], c0[1]) };
							v204 = bsl_w(v187, v203, v101);
							v205 = bsl_r(v187, splat(if false { u32::MAX } else { 0 }), v102);
							v206 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(12288)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) };
							v207 = { let c0: R<2> = splat(v60 as u32); i3208a6120f978add(cx, fp.wrapping_add(30208), v187[0], v187[1], a0, c0[0], c0[1], v206[0], v206[1]) };
							i071bde0aa29679b7(cx, fp.wrapping_add(30208), v187[0], v187[1], a0, v207[0], v207[1]);
							cpyb((fp as u64).wrapping_add(26880), (fp as u64).wrapping_add(38912), &v187, 80);
							v210 = { let c0: R<2> = splat(4u32 as u32); if127705edc45d57b(cx, fp.wrapping_add(30208), v187[0], v187[1], v69[0], v69[1], v69[2], v69[3], v206[0], v206[1], c0[0], c0[1]) };
							v211 = ic0a97857d6b3c425(cx, fp.wrapping_add(20480), v187[0], v187[1], a1, v210[0], v210[1], v210[2], v210[3]);
							v213 = ceq_r(v211, R([vdupq_n_u32(0); 2]));
							v214 = and_r(v187, v213);
							v216 = bsl_r(v214, add_r(v103, splat(1u32 as u32)), v103);
							v217 = cgt_r(a3, splat(0u32 as u32));
							v220 = and_r(v217, ceq_r(v216, a3));
							v221 = and_r(v214, v220);
							v222 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(12288)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) };
							v223 = bsl_r(v221, v222, v104);
							v224 = bsl_r(v221, v105, v106);
							v226 = bsl_r(v187, add_r(v105, splat(1u32 as u32)), v105);
							v227 = bic_r(v187, v64);
							v228 = any(&v227);
							if v228 {
								v231 = i12f2c468f9725787(cx, fp.wrapping_add(20480), v227[0], v227[1], a0, v73[0], v73[1], v73[2], v73[3], v77[0], v77[1], v77[2], v77[3], v205[0], v205[1], v198[0], v198[1], v198[2], v198[3], v204[0], v204[1], v204[2], v204[3]);
								{ let v = v231; { let o: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(12288)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let w: R<2> = bsl_r(v227, v, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(12288)).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } }
								(v99, v100, v101, v102, v103, v104, v105, v106) = (v227, v198, v204, v205, v216, v223, v226, v224);
								continue 'l3;
							} else {
								(v109, v110, v111, v112) = (v216, v224, v226, v223);
								break 'b9;
							}
						} else {
							(v109, v110, v111, v112) = (v103, v106, v105, v104);
							break 'b9;
						}
					} else {
						(v109, v110, v111, v112) = (v103, v106, v105, v104);
						break 'b9;
					}
				}
				'b15: {
					v113 = ceq_r(v82, R([vdupq_n_u32(0); 2]));
					v116 = and_r(v113, ceq_r(a3, add_r(v109, splat(1u32 as u32))));
					v117 = ((-1i64 as i32) as i64);
					v118 = i40edcf1bb534a31e(cx, fp.wrapping_add(20480), v65[0], v65[1], a0, v73[0], v73[1], v73[2], v73[3], v77[0], v77[1], v77[2], v77[3], v117, v117);
					v119 = add_r(a4, splat(0u32 as u32));
					v121 = add64(splat64(a1 as u64), cat_w(v119, R([vdupq_n_u32(0); 2])));
					stg_u32_o((0u64.wrapping_add((a1 as u64))) as *mut u8, v119, 1, v65, (lo::<2, 4>(v73)));
					v124 = add_r(a4, splat(4u32 as u32));
					v126 = add64(splat64(a1 as u64), cat_w(v124, R([vdupq_n_u32(0); 2])));
					stg_u32_o((0u64.wrapping_add((a1 as u64))) as *mut u8, v124, 1, v65, (lo::<2, 4>(v77)));
					v129 = add_r(a4, splat(8u32 as u32));
					v131 = add64(splat64(a1 as u64), cat_w(v129, R([vdupq_n_u32(0); 2])));
					v132 = lo::<2, 4>(v81);
					stg_u32_o((0u64.wrapping_add((a1 as u64))) as *mut u8, v129, 1, v65, v132);
					v134 = add_r(a4, splat(12u32 as u32));
					v136 = add64(splat64(a1 as u64), cat_w(v134, R([vdupq_n_u32(0); 2])));
					v137 = i3ead82a00e651185(cx, fp.wrapping_add(20480), v65[0], v65[1], a0, v73[0], v73[1], v73[2], v73[3]);
					stg_u32_o((0u64.wrapping_add((a1 as u64))) as *mut u8, v134, 1, v65, v137);
					v139 = add_r(a4, splat(16u32 as u32));
					stg_u32_o((0u64.wrapping_add((a1 as u64))) as *mut u8, v139, 1, v65, v110);
					v143 = add_r(a4, splat(20u32 as u32));
					v145 = add64(splat64(a1 as u64), cat_w(v143, R([vdupq_n_u32(0); 2])));
					v146 = v82;
					v147 = bic_r(v65, v146);
					v148 = v116;
					v149 = bic_r(v147, v148);
					stg_u32_o((0u64.wrapping_add((a1 as u64))) as *mut u8, v143, 1, v65, bsl_r(v147, bsl_r(v149, splat(1u32 as u32), splat(2u32 as u32)), splat(0u32 as u32)));
					v153 = add_r(a4, splat(24u32 as u32));
					v155 = add64(splat64(a1 as u64), cat_w(v153, R([vdupq_n_u32(0); 2])));
					v156 = bic_r(v65, v148);
					stg_u32_o((0u64.wrapping_add((a1 as u64))) as *mut u8, v153, 1, v65, add_r(v111, bsl_r(v156, splat(0u32 as u32), splat(1u32 as u32))));
					v160 = add_r(a4, splat(28u32 as u32));
					v162 = add64(splat64(a1 as u64), cat_w(v160, R([vdupq_n_u32(0); 2])));
					{ let i = words2(v160); stj_u32(v65, splat(0u32 as u32), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
					v164 = add_r(a4, splat(32u32 as u32));
					stg_u32_o((0u64.wrapping_add((a1 as u64))) as *mut u8, v164, 1, v65, v118);
					v168 = add_r(a4, splat(36u32 as u32));
					stg_u32_o((0u64.wrapping_add((a1 as u64))) as *mut u8, v168, 1, v65, a2);
					v172 = add_r(a4, splat(40u32 as u32));
					stg_u32_o((0u64.wrapping_add((a1 as u64))) as *mut u8, v172, 1, v65, a3);
					v176 = add_r(a4, splat(44u32 as u32));
					stg_u32_o((0u64.wrapping_add((a1 as u64))) as *mut u8, v176, 1, v65, splat(0u32 as u32));
					{ let v = splat(0u32 as u32); { let o: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(12288)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let w: R<2> = bsl_r(v65, v, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(12288)).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } }
					v181 = and_r(v65, v148);
					v182 = any(&v181);
					if v182 {
						v235 = add_r(a4, splat(48u32 as u32));
						stg_u32_o((0u64.wrapping_add((a1 as u64))) as *mut u8, v235, 1, v181, splat(7u32 as u32));
						v239 = add_r(a4, splat(52u32 as u32));
						stg_u32_o((0u64.wrapping_add((a1 as u64))) as *mut u8, v239, 1, v181, v132);
						v243 = add_r(a4, splat(56u32 as u32));
						stg_u32_o((0u64.wrapping_add((a1 as u64))) as *mut u8, v243, 1, v181, v118);
						v247 = add_r(a4, splat(60u32 as u32));
						stg_u32_o((0u64.wrapping_add((a1 as u64))) as *mut u8, v247, 1, v181, splat(511u32 as u32));
						v251 = add_r(a4, splat(64u32 as u32));
						stg_u32_o((0u64.wrapping_add((a1 as u64))) as *mut u8, v251, 1, v181, splat(4294967295u32 as u32));
						v255 = add_r(a4, splat(68u32 as u32));
						stg_u32_o((0u64.wrapping_add((a1 as u64))) as *mut u8, v255, 1, v181, splat(4294967295u32 as u32));
						v259 = add_r(a4, splat(72u32 as u32));
						stg_u32_o((0u64.wrapping_add((a1 as u64))) as *mut u8, v259, 1, v181, splat(0u32 as u32));
						(v272, v273, v274, v275, v276) = (v181, 0u32, splat(0u32 as u32), v64, splat(0u32 as u32));
						'l14: loop {
							'b22: {
								v277 = any(&v272);
								if v277 {
									v286 = clt_r(splat(v273 as u32), v118);
									v287 = and_r(v272, v286);
									v288 = any(&v287);
									if v288 {
										'b32: {
											v292 = i3dc2490a6bf4cc22(cx, fp.wrapping_add(20480), v287[0], v287[1], a0, v73[0], v73[1], v73[2], v73[3], v77[0], v77[1], v77[2], v77[3], v117, v117, ((v273 as i64)));
											v294 = ceq_r(v292, splat(4294967295u32 as u32));
											v295 = and_r(v287, v294);
											v296 = bsl_r(v295, splat(8u32 as u32), v274);
											v297 = orr_r(v275, v295);
											v298 = bic_r(v287, v297);
											v299 = any(&v298);
											if v299 {
												'b38: {
													v302 = cat_w(v292, R([vdupq_n_u32(0); 2]));
													v303 = fla((fp as u64).wrapping_add(13824), 8);
													v304 = { let c0: R<4> = splat64(a0 as u64); i6d28bab8b41ded7b(cx, fp.wrapping_add(20480), v298[0], v298[1], c0[0], c0[1], c0[2], c0[3], v73[0], v73[1], v73[2], v73[3], v302[0], v302[1], v302[2], v302[3], v303[0], v303[1], v303[2], v303[3]) };
													v306 = 20u32.wrapping_add(4u32.wrapping_mul(v273));
													v307 = 4u32.wrapping_mul(v306);
													v308 = add_r(a4, splat(v307 as u32));
													v310 = add64(splat64(a1 as u64), cat_w(v308, R([vdupq_n_u32(0); 2])));
													{ let i = words2(v308); stj_u32(v298, splat(0u32 as u32), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
													v313 = ceq_r(v304, splat(1u32 as u32));
													v314 = and_r(v298, v313);
													v315 = bic_r(v298, v313);
													v316 = any(&v314);
													if v316 {
														v325 = ld64n((fp as u64).wrapping_add(13824) as u64);
														v326 = { let c0: R<4> = splat64(a1 as u64); let c1: R<2> = splat(v306 as u32); ibbca0afe255ad777(cx, fp.wrapping_add(20480), v314[0], v314[1], c0[0], c0[1], c0[2], c0[3], a4[0], a4[1], c1[0], c1[1], v325[0], v325[1], v325[2], v325[3]) };
														v328 = cne_r(v326, splat(4294967295u32 as u32));
														v329 = and_r(v314, v328);
														v330 = bic_r(v314, v328);
														v331 = bsl_r(v329, splat(3u32 as u32), v304);
														v334 = add_r(a4, mul_r(splat(4u32 as u32), add_r(v326, splat(1u32 as u32))));
														v337 = ld_u32(base_on(&v329, 0u64.wrapping_add((a1 as u64))), ix_on(v329, v334), 1);
														v338 = bsl_r(v329, v337, splat(0u32 as u32));
														v339 = any(&v330);
														if v339 {
															v360 = bsl_r(v330, splat(((65024u32 | v273.wrapping_shl(16u32 as u32))) as u32), v338);
															(v342, v343) = (v331, v360);
															break 'b38;
														} else {
															(v342, v343) = (v331, v338);
															break 'b38;
														}
													} else {
														(v342, v343) = (v304, splat(0u32 as u32));
														break 'b38;
													}
												}
												v345 = ceq_r(v342, splat(6u32 as u32));
												v346 = and_r(v315, v345);
												v347 = bic_r(v315, v345);
												v348 = bsl_r(v346, splat(6u32 as u32), v296);
												v349 = orr_r(v297, v346);
												v351 = ceq_r(v342, splat(0u32 as u32));
												v352 = and_r(v347, v351);
												v353 = bsl_r(v352, splat(8u32 as u32), v348);
												v354 = orr_r(v349, v352);
												v355 = bic_r(v298, v354);
												v356 = any(&v355);
												if v356 {
													v363 = ceq_r(v342, splat(4u32 as u32));
													v366 = orr_r(v363, ceq_r(v342, splat(5u32 as u32)));
													v367 = and_r(v355, v366);
													v370 = bsl_r(v367, orr_r(v276, splat(1u32.wrapping_shl(v273 as u32) as u32)), v276);
													{ let i = words2(v308); stj_u32(v355, v342, |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
													v373 = 4u32.wrapping_mul(v306.wrapping_add(1u32));
													v374 = add_r(a4, splat(v373 as u32));
													{ let i = words2(v374); stj_u32(v355, v343, |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
													v379 = 4u32.wrapping_mul(v306.wrapping_add(2u32));
													v380 = add_r(a4, splat(v379 as u32));
													v382 = add64(splat64(a1 as u64), cat_w(v380, R([vdupq_n_u32(0); 2])));
													v383 = ld64n((fp as u64).wrapping_add(13824) as u64);
													{ let i = words2(v380); stj_u32(v355, (lo::<2, 4>(v383)), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
													v387 = 4u32.wrapping_mul(v306.wrapping_add(3u32));
													v388 = add_r(a4, splat(v387 as u32));
													v390 = add64(splat64(a1 as u64), cat_w(v388, R([vdupq_n_u32(0); 2])));
													v391 = ld64n((fp as u64).wrapping_add(13824) as u64);
													{ let i = words2(v388); stj_u32(v355, (lo::<2, 4>(shr64(v391, (32u64 as u32) % 64))), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
													(v319, v320, v321) = (v354, v353, v370);
													break 'b32;
												} else {
													(v319, v320, v321) = (v354, v353, v276);
													break 'b32;
												}
											} else {
												(v319, v320, v321) = (v297, v296, v276);
												break 'b32;
											}
										}
										v322 = bic_r(v287, v319);
										v323 = any(&v322);
										if v323 {
											v398 = v273.wrapping_add(1u32);
											(v272, v273, v274, v275, v276) = (v322, v398, v320, v319, v321);
											continue 'l14;
										} else {
											(v279, v280, v281) = (v319, v321, v320);
											break 'b22;
										}
									} else {
										(v279, v280, v281) = (v275, v276, v274);
										break 'b22;
									}
								} else {
									(v279, v280, v281) = (v275, v276, v274);
									break 'b22;
								}
							}
							v282 = bic_r(v181, v279);
							v283 = any(&v282);
							if v283 {
								v401 = add_r(a4, splat(76u32 as u32));
								stg_u32_o((0u64.wrapping_add((a1 as u64))) as *mut u8, v401, 1, v282, v280);
								v408 = bsl_r(v282, add_r(splat(12u32 as u32), add_r(splat(8u32 as u32), mul_r(splat(4u32 as u32), v118))), splat(12u32 as u32));
								{ let v = splat(1u32 as u32); { let o: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(12288)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let w: R<2> = bsl_r(v282, v, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(12288)).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } }
								v410 = bsl_r(v282, splat(if false { u32::MAX } else { 0 }), splat(if true { u32::MAX } else { 0 }));
								(v265, v266, v267, v268) = (v279, v408, v281, v410);
								break 'b15;
							} else {
								(v265, v266, v267, v268) = (v279, splat(12u32 as u32), v281, splat(if true { u32::MAX } else { 0 }));
								break 'b15;
							}
						}
					} else {
						(v265, v266, v267, v268) = (v64, splat(12u32 as u32), splat(0u32 as u32), splat(if true { u32::MAX } else { 0 }));
						break 'b15;
					}
				}
				v269 = bic_r(v65, v265);
				v270 = any(&v269);
				if v270 {
					(v415, v416, v417, v418, v419, v420, v421, v422, v423) = (v269, 0u32, splat64(0u64 as u64), v266, v265, v267, splat(v36 as u32), splat(v36 as u32), v268);
					'l23: loop {
						'b35: {
							v424 = any(&v415);
							if v424 {
								v433 = clt_r(splat(v416 as u32), v111);
								v434 = and_r(v415, v433);
								v435 = any(&v434);
								if v435 {
									'b47: {
										v438 = (v416 == 0u32);
										if v438 {
											v442 = bsl_r(v434, cne_r(v112, splat(4294967295u32 as u32)), splat(if v438 { u32::MAX } else { 0 }));
											v445 = v442;
											break 'b47;
										} else {
											v445 = splat(if v438 { u32::MAX } else { 0 });
											break 'b47;
										}
									}
									'b55: {
										v446 = v445;
										v447 = and_r(v434, v446);
										v448 = bic_r(v434, v446);
										v449 = bsl_r(v447, v110, splat(4294967295u32 as u32));
										v450 = any(&v448);
										if v450 {
											'b58: {
												v452 = (v416 > 0u32);
												if v452 {
													v492 = splat(if v452 { u32::MAX } else { 0 });
													break 'b58;
												} else {
													v490 = bsl_r(v448, cne_r(v112, splat(4294967295u32 as u32)), splat(if v452 { u32::MAX } else { 0 }));
													v492 = v490;
													break 'b58;
												}
											}
											v493 = orr_r(v492, v116);
											(v495, v496, v497) = (v448, 0u32, v449);
											'l62: loop {
												'b75: {
													v498 = any(&v495);
													if v498 {
														v504 = clt_r(splat(v496 as u32), v111);
														v508 = and_r(and_r(v504, ceq_r(v497, splat(4294967295u32 as u32))), v493);
														v509 = and_r(v495, v508);
														v510 = any(&v509);
														if v510 {
															'b92: {
																v513 = (v496 as u64);
																v516 = eq64(and_r(shr64(v417, (v513 as u32) % 64), splat64(1u64 as u64)), splat64(0u64 as u64));
																v517 = v516;
																v518 = and_r(v509, v517);
																v519 = any(&v518);
																if v519 {
																	v522 = i678a30d8c2d75d4c(cx, fp.wrapping_add(20480), v518[0], v518[1], a0, v73[0], v73[1], v73[2], v73[3], v77[0], v77[1], v77[2], v77[3], v496);
																	v523 = { let c0: R<4> = splat64(a0 as u64); let c1: R<4> = splat64(a1 as u64); idb9d554fca8c4d55(cx, fp.wrapping_add(20480), v518[0], v518[1], c0[0], c0[1], c0[2], c0[3], c1[0], c1[1], c1[2], c1[3], a4[0], a4[1], v418[0], v418[1], v73[0], v73[1], v73[2], v73[3], v77[0], v77[1], v77[2], v77[3], v522[0], v522[1], v82[0], v82[1], v116[0], v116[1], v81[0], v81[1], v81[2], v81[3]) };
																	v524 = bsl_r(v518, v523, v516);
																	v527 = v524;
																	break 'b92;
																} else {
																	v527 = v516;
																	break 'b92;
																}
															}
															v528 = v527;
															v529 = and_r(v509, v528);
															v530 = bsl_r(v529, splat(v496 as u32), v497);
															v531 = bic_r(v509, v419);
															v532 = any(&v531);
															if v532 {
																v534 = v496.wrapping_add(1u32);
																(v495, v496, v497) = (v531, v534, v530);
																continue 'l62;
															} else {
																v500 = v530;
																break 'b75;
															}
														} else {
															v500 = v497;
															break 'b75;
														}
													} else {
														v500 = v497;
														break 'b75;
													}
												}
												v501 = bic_r(v448, v419);
												v502 = cne_r(v500, splat(4294967295u32 as u32));
												(v537, v538, v539) = (v501, 0u32, v500);
												'l85: loop {
													'b103: {
														v540 = any(&v537);
														if v540 {
															v551 = clt_r(splat(v538 as u32), v111);
															v554 = and_r(v551, ceq_r(v539, splat(4294967295u32 as u32)));
															v555 = and_r(v537, v554);
															v556 = any(&v555);
															if v556 {
																v559 = (v538 as u64);
																v563 = eq64(and_r(shr64(v417, (v559 as u32) % 64), splat64(1u64 as u64)), splat64(0u64 as u64));
																v564 = and_r(v555, v563);
																v565 = bsl_r(v564, splat(v538 as u32), v539);
																v566 = bic_r(v555, v419);
																v567 = any(&v566);
																if v567 {
																	v570 = v538.wrapping_add(1u32);
																	(v537, v538, v539) = (v566, v570, v565);
																	continue 'l85;
																} else {
																	v542 = v565;
																	break 'b103;
																}
															} else {
																v542 = v539;
																break 'b103;
															}
														} else {
															v542 = v539;
															break 'b103;
														}
													}
													v544 = and_r(cne_r(v542, splat(4294967295u32 as u32)), splat(if a7 { u32::MAX } else { 0 }));
													v547 = and_r(v544, ceq_r(v502, R([vdupq_n_u32(0); 2])));
													v548 = and_r(v501, v547);
													v549 = any(&v548);
													if v549 {
														v573 = i15c1625f87b22a6f(cx, fp.wrapping_add(20480), v548[0], v548[1], a0, v73[0], v73[1], v73[2], v73[3], v77[0], v77[1], v77[2], v77[3], v542[0], v542[1]);
														v574 = { let c0: R<2> = splat(v60 as u32); i3208a6120f978add(cx, fp.wrapping_add(30208), v548[0], v548[1], a0, c0[0], c0[1], v573[0], v573[1]) };
														i071bde0aa29679b7(cx, fp.wrapping_add(30208), v548[0], v548[1], a0, v574[0], v574[1]);
														cpyb((fp as u64).wrapping_add(26880), (fp as u64).wrapping_add(38912), &v548, 80);
														v577 = { let c0: R<2> = splat(4u32 as u32); if127705edc45d57b(cx, fp.wrapping_add(30208), v548[0], v548[1], v69[0], v69[1], v69[2], v69[3], v573[0], v573[1], c0[0], c0[1]) };
														v578 = ne64(v577, splat64(v85 as u64));
														v580 = and_r(v578, ne64(v577, splat64(v88 as u64)));
														v583 = and_r(v580, ne64(v577, splat64(v91 as u64)));
														v584 = and_r(v548, v583);
														v585 = any(&v584);
														if v585 {
															v588 = bsl_r(v584, splat(4294967295u32 as u32), v542);
															(v591, v592, v593) = (v584, 0u32, v588);
															'l121: loop {
																v594 = any(&v591);
																if v594 {
																	'b139: {
																		v596 = (v592 < 64u32);
																		if v596 {
																			v600 = bsl_r(v591, ceq_r(v593, splat(4294967295u32 as u32)), splat(if v596 { u32::MAX } else { 0 }));
																			v603 = v600;
																			break 'b139;
																		} else {
																			v603 = splat(if v596 { u32::MAX } else { 0 });
																			break 'b139;
																		}
																	}
																	v604 = v603;
																	v605 = and_r(v591, v604);
																	v606 = any(&v605);
																	if v606 {
																		'b156: {
																			v608 = add_r(a6, splat(v592 as u32));
																			v611 = ld_u8((0u64.wrapping_add((a5 as u64))) as *const u8, ix_on(v605, v608), 1);
																			v612 = v611;
																			v613 = clt_r(v612, v111);
																			v614 = v613;
																			v615 = and_r(v605, v614);
																			v616 = bic_r(v605, v614);
																			v617 = any(&v615);
																			if v617 {
																				v620 = i15c1625f87b22a6f(cx, fp.wrapping_add(20480), v615[0], v615[1], a0, v73[0], v73[1], v73[2], v73[3], v77[0], v77[1], v77[2], v77[3], v612[0], v612[1]);
																				v621 = { let c0: R<2> = splat(v60 as u32); i3208a6120f978add(cx, fp.wrapping_add(30208), v615[0], v615[1], a0, c0[0], c0[1], v620[0], v620[1]) };
																				i071bde0aa29679b7(cx, fp.wrapping_add(30208), v615[0], v615[1], a0, v621[0], v621[1]);
																				cpyb((fp as u64).wrapping_add(26880), (fp as u64).wrapping_add(38912), &v615, 80);
																				v624 = { let c0: R<2> = splat(4u32 as u32); if127705edc45d57b(cx, fp.wrapping_add(30208), v615[0], v615[1], v69[0], v69[1], v69[2], v69[3], v620[0], v620[1], c0[0], c0[1]) };
																				v627 = v624;
																				break 'b156;
																			} else {
																				v627 = splat64(v38 as u64);
																				break 'b156;
																			}
																		}
																		v628 = bsl_w(v616, splat64(v85 as u64), v627);
																		v633 = and_r(v613, eq64(and_r(shrv64(v417, and_r(lo::<2, 4>(cat_w(v611, R([vdupq_n_u32(0); 2]))), splat(63))), splat64(1u64 as u64)), splat64(0u64 as u64)));
																		v635 = and_r(v633, ne64(v628, splat64(v85 as u64)));
																		v637 = and_r(v635, ne64(v628, splat64(v88 as u64)));
																		v640 = and_r(v637, ne64(v628, splat64(v91 as u64)));
																		v641 = and_r(v605, v640);
																		v642 = bsl_r(v641, v612, v593);
																		v643 = bic_r(v605, v419);
																		v644 = any(&v643);
																		if v644 {
																			v646 = v592.wrapping_add(1u32);
																			(v591, v592, v593) = (v643, v646, v642);
																			continue 'l121;
																		} else {
																			v455 = v642;
																			break 'b55;
																		}
																	} else {
																		v455 = v593;
																		break 'b55;
																	}
																} else {
																	v455 = v593;
																	break 'b55;
																}
															}
														} else {
															v455 = v542;
															break 'b55;
														}
													} else {
														v455 = v542;
														break 'b55;
													}
												}
											}
										} else {
											v455 = v449;
											break 'b55;
										}
									}
									'b63: {
										v459 = bsl_w(v434, orr_r(v417, shlv64(splat64(1u64 as u64), and_r(lo::<2, 4>(cat_w(v455, R([vdupq_n_u32(0); 2]))), splat(63)))), v417);
										v460 = i15c1625f87b22a6f(cx, fp.wrapping_add(20480), v434[0], v434[1], a0, v73[0], v73[1], v73[2], v73[3], v77[0], v77[1], v77[2], v77[3], v455[0], v455[1]);
										v461 = fla((fp as u64).wrapping_add(13824), 8);
										v462 = { let c0: R<2> = splat(v60 as u32); i3208a6120f978add(cx, fp.wrapping_add(37888), v434[0], v434[1], a0, c0[0], c0[1], v460[0], v460[1]) };
										v463 = fla((fp as u64).wrapping_add(34560), 80);
										i071bde0aa29679b7(cx, fp.wrapping_add(37888), v434[0], v434[1], a0, v462[0], v462[1]);
										v465 = fla((fp as u64).wrapping_add(46592), 80);
										cpyb((fp as u64).wrapping_add(34560), (fp as u64).wrapping_add(46592), &v434, 80);
										v467 = { let c0: R<2> = splat(2u32 as u32); if127705edc45d57b(cx, fp.wrapping_add(37888), v434[0], v434[1], v463[0], v463[1], v463[2], v463[3], v460[0], v460[1], c0[0], c0[1]) };
										{ let o = ld64n((fp as u64).wrapping_add(13824) as u64); st64n((fp as u64).wrapping_add(13824) as u64, bsl_w(v434, v467, o)); }
										v469 = { let c0: R<2> = splat(v60 as u32); i3208a6120f978add(cx, fp.wrapping_add(37888), v434[0], v434[1], a0, c0[0], c0[1], v460[0], v460[1]) };
										i071bde0aa29679b7(cx, fp.wrapping_add(37888), v434[0], v434[1], a0, v469[0], v469[1]);
										cpyb((fp as u64).wrapping_add(34560), (fp as u64).wrapping_add(46592), &v434, 80);
										v472 = { let c0: R<2> = splat(3u32 as u32); if127705edc45d57b(cx, fp.wrapping_add(37888), v434[0], v434[1], v463[0], v463[1], v463[2], v463[3], v460[0], v460[1], c0[0], c0[1]) };
										v473 = { let c0: R<2> = splat(v60 as u32); i3208a6120f978add(cx, fp.wrapping_add(30208), v434[0], v434[1], a0, c0[0], c0[1], v460[0], v460[1]) };
										i071bde0aa29679b7(cx, fp.wrapping_add(30208), v434[0], v434[1], a0, v473[0], v473[1]);
										cpyb((fp as u64).wrapping_add(26880), (fp as u64).wrapping_add(38912), &v434, 80);
										v476 = { let c0: R<2> = splat(4u32 as u32); if127705edc45d57b(cx, fp.wrapping_add(30208), v434[0], v434[1], v69[0], v69[1], v69[2], v69[3], v460[0], v460[1], c0[0], c0[1]) };
										v477 = { let c0: R<2> = splat(v60 as u32); i3208a6120f978add(cx, fp.wrapping_add(30208), v434[0], v434[1], a0, c0[0], c0[1], v460[0], v460[1]) };
										i071bde0aa29679b7(cx, fp.wrapping_add(30208), v434[0], v434[1], a0, v477[0], v477[1]);
										cpyb((fp as u64).wrapping_add(26880), (fp as u64).wrapping_add(38912), &v434, 80);
										v480 = { let c0: R<2> = splat(5u32 as u32); if127705edc45d57b(cx, fp.wrapping_add(30208), v434[0], v434[1], v69[0], v69[1], v69[2], v69[3], v460[0], v460[1], c0[0], c0[1]) };
										v481 = ld64n((fp as u64).wrapping_add(13824) as u64);
										v482 = i6765bed22575ab8c(cx, fp.wrapping_add(20480), v434[0], v434[1], a0, v73[0], v73[1], v73[2], v73[3], v77[0], v77[1], v77[2], v77[3], v481[0], v481[1], v481[2], v481[3], v472[0], v472[1], v472[2], v472[3]);
										v484 = eq64(v476, splat64(v91 as u64));
										v485 = and_r(v434, v484);
										v486 = any(&v485);
										if v486 {
											v649 = fla((fp as u64).wrapping_add(15104), 4);
											v1504 = (fp as u64).wrapping_add(15104);
											{ let v = v418; { let o: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(15104)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let w: R<2> = bsl_r(v485, v, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(15104)).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } }
											v651 = { let c0: R<4> = splat64(a0 as u64); let c1: R<4> = splat64(a1 as u64); ie4573be9a782bb8b(cx, fp.wrapping_add(20480), v485[0], v485[1], c0[0], c0[1], c0[2], c0[3], c1[0], c1[1], c1[2], c1[3], a4[0], a4[1], v418[0], v418[1], v73[0], v73[1], v73[2], v73[3], v77[0], v77[1], v77[2], v77[3], v460[0], v460[1], v1503, v1504) };
											v653 = cne_r(v651, splat(0u32 as u32));
											v654 = and_r(v485, v653);
											v655 = bsl_r(v654, v651, v420);
											v656 = orr_r(v419, v654);
											v657 = bic_r(v485, v656);
											v658 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(15104)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) };
											v659 = bsl_r(v657, v658, v418);
											(v662, v663, v664, v665) = (v657, v656, v659, v655);
											break 'b63;
										} else {
											(v662, v663, v664, v665) = (v34, v419, v418, v420);
											break 'b63;
										}
									}
									'b78: {
										v666 = bic_r(v434, v662);
										v667 = bic_r(v666, v663);
										v668 = any(&v667);
										if v668 {
											'b86: {
												if v438 {
													v682 = bsl_r(v667, cne_r(v112, splat(4294967295u32 as u32)), splat(if v438 { u32::MAX } else { 0 }));
													v685 = v682;
													break 'b86;
												} else {
													v685 = splat(if v438 { u32::MAX } else { 0 });
													break 'b86;
												}
											}
											v686 = ceq_r(v112, splat(4294967295u32 as u32));
											v687 = eq64(v476, splat64(v85 as u64));
											v689 = orr_r(v686, v687);
											v690 = bic_r(v667, v689);
											v691 = v685;
											v692 = bic_r(v690, v691);
											v694 = clt_r(v455, v110);
											v695 = bic_r(v692, v694);
											v698 = bsl_r(v690, bsl_r(v692, bsl_r(v695, splat(3u32 as u32), splat(4u32 as u32)), splat(2u32 as u32)), splat(0u32 as u32));
											(v700, v701, v702, v703, v704, v705, v706) = (v667, 0u32, v665, v663, splat(if false { u32::MAX } else { 0 }), splat(if false { u32::MAX } else { 0 }), v421);
											'l95: loop {
												'b114: {
													v707 = any(&v700);
													if v707 {
														v718 = clt_r(splat(v701 as u32), v482);
														v719 = and_r(v700, v718);
														v720 = any(&v719);
														if v720 {
															'b124: {
																v723 = ld64n((fp as u64).wrapping_add(13824) as u64);
																v725 = { let c0: R<4> = splat64(((v701 as i64)) as u64); if9c3ef7a0ceaa994(cx, fp.wrapping_add(20480), v719[0], v719[1], a0, v73[0], v73[1], v73[2], v73[3], v77[0], v77[1], v77[2], v77[3], v723[0], v723[1], v723[2], v723[3], v472[0], v472[1], v472[2], v472[3], c0[0], c0[1], c0[2], c0[3]) };
																v727 = ceq_r(v725, splat(4294967295u32 as u32));
																v728 = and_r(v719, v727);
																v729 = bsl_r(v728, splat(8u32 as u32), v702);
																v730 = orr_r(v703, v728);
																v731 = bic_r(v719, v730);
																v732 = any(&v731);
																if v732 {
																	v735 = cat_w(v725, R([vdupq_n_u32(0); 2]));
																	v736 = fla((fp as u64).wrapping_add(16640), 8);
																	v737 = { let c0: R<4> = splat64(a0 as u64); i6d28bab8b41ded7b(cx, fp.wrapping_add(20480), v731[0], v731[1], c0[0], c0[1], c0[2], c0[3], v73[0], v73[1], v73[2], v73[3], v735[0], v735[1], v735[2], v735[3], v736[0], v736[1], v736[2], v736[3]) };
																	v739 = ceq_r(v737, splat(0u32 as u32));
																	v740 = and_r(v731, v739);
																	v741 = bsl_r(v740, splat(8u32 as u32), v729);
																	v742 = orr_r(v730, v740);
																	v743 = bic_r(v731, v742);
																	v744 = any(&v743);
																	if v744 {
																		'b136: {
																			v754 = ceq_r(v737, splat(1u32 as u32));
																			v755 = v754;
																			v756 = and_r(v743, v755);
																			v757 = any(&v756);
																			if v757 {
																				v760 = ld64n((fp as u64).wrapping_add(16640) as u64);
																				v761 = { let c0: R<4> = splat64(a1 as u64); ibbca0afe255ad777(cx, fp.wrapping_add(20480), v756[0], v756[1], c0[0], c0[1], c0[2], c0[3], a4[0], a4[1], v664[0], v664[1], v760[0], v760[1], v760[2], v760[3]) };
																				v763 = bsl_r(v756, ceq_r(v761, splat(4294967295u32 as u32)), v754);
																				v766 = v763;
																				break 'b136;
																			} else {
																				v766 = v754;
																				break 'b136;
																			}
																		}
																		v767 = v766;
																		v768 = and_r(v743, v767);
																		v769 = bsl_r(v768, splat(if true { u32::MAX } else { 0 }), v704);
																		v771 = ceq_r(v737, splat(6u32 as u32));
																		v772 = and_r(v743, v771);
																		v773 = bsl_r(v772, splat(if true { u32::MAX } else { 0 }), v705);
																		(v747, v748, v749, v750) = (v742, v741, v769, v773);
																		break 'b124;
																	} else {
																		(v747, v748, v749, v750) = (v742, v741, v704, v705);
																		break 'b124;
																	}
																} else {
																	(v747, v748, v749, v750) = (v730, v729, v704, v705);
																	break 'b124;
																}
															}
															v751 = bic_r(v719, v747);
															v752 = any(&v751);
															if v752 {
																v775 = v701.wrapping_add(1u32);
																(v700, v701, v702, v703, v704, v705, v706) = (v751, v775, v748, v747, v749, v750, v725);
																continue 'l95;
															} else {
																(v709, v710, v711, v712, v713) = (v747, v748, v749, v750, v725);
																break 'b114;
															}
														} else {
															(v709, v710, v711, v712, v713) = (v703, v702, v704, v705, v706);
															break 'b114;
														}
													} else {
														(v709, v710, v711, v712, v713) = (v703, v702, v704, v705, v706);
														break 'b114;
													}
												}
												v714 = bic_r(v667, v709);
												v715 = any(&v714);
												if v715 {
													'b133: {
														v778 = v687;
														v779 = bic_r(v714, v778);
														v780 = any(&v779);
														if v780 {
															v783 = i89c520f2b19b165a(cx, fp.wrapping_add(20480), v779[0], v779[1], a1, v480[0], v480[1], v480[2], v480[3], v482[0], v482[1]);
															v784 = bsl_r(v779, v783, splat(4294967295u32 as u32));
															v787 = v784;
															break 'b133;
														} else {
															v787 = splat(4294967295u32 as u32);
															break 'b133;
														}
													}
													'b141: {
														v788 = and_r(v714, v778);
														v789 = any(&v788);
														if v789 {
															(v798, v799, v800) = (v788, 0u32, splat(4294967295u32 as u32));
															'l140: loop {
																'b152: {
																	v801 = any(&v798);
																	if v801 {
																		'b157: {
																			v822 = (v799 < 6u32);
																			if v822 {
																				v826 = bsl_r(v798, ceq_r(v800, splat(4294967295u32 as u32)), splat(if v822 { u32::MAX } else { 0 }));
																				v829 = v826;
																				break 'b157;
																			} else {
																				v829 = splat(if v822 { u32::MAX } else { 0 });
																				break 'b157;
																			}
																		}
																		v830 = v829;
																		v831 = and_r(v798, v830);
																		v832 = any(&v831);
																		if v832 {
																			'b179: {
																				v838 = a1.wrapping_add(((320u32.wrapping_add(4u32.wrapping_mul(7u32.wrapping_add(v799))) as u64)));
																				v839 = (((v838 as u64)) as *const u32).read_unaligned();
																				v841 = (((v839 as i64)) != (0i64 as i64));
																				if v841 {
																					v844 = (((v838 as u64)) as *const u32).read_unaligned();
																					v847 = bsl_r(v831, eq64(splat64(((v844 as i64)) as u64), v480), splat(if v841 { u32::MAX } else { 0 }));
																					v850 = v847;
																					break 'b179;
																				} else {
																					v850 = splat(if v841 { u32::MAX } else { 0 });
																					break 'b179;
																				}
																			}
																			v851 = v850;
																			v852 = and_r(v831, v851);
																			v853 = bsl_r(v852, splat(v799 as u32), v800);
																			v854 = bic_r(v831, v709);
																			v855 = any(&v854);
																			if v855 {
																				v857 = v799.wrapping_add(1u32);
																				(v798, v799, v800) = (v854, v857, v853);
																				continue 'l140;
																			} else {
																				v803 = v853;
																				break 'b152;
																			}
																		} else {
																			v803 = v800;
																			break 'b152;
																		}
																	} else {
																		v803 = v800;
																		break 'b152;
																	}
																}
																v804 = bic_r(v788, v709);
																v806 = ceq_r(v803, splat(4294967295u32 as u32));
																v807 = and_r(v804, v806);
																v808 = bsl_r(v807, splat(7u32 as u32), v710);
																v809 = orr_r(v709, v807);
																v810 = bic_r(v804, v662);
																v811 = bic_r(v810, v809);
																v813 = orr_r(v711, v712);
																v814 = and_r(v811, v813);
																v815 = bsl_r(v814, splat(5u32 as u32), v808);
																v816 = orr_r(v809, v814);
																v817 = bic_r(v811, v662);
																v818 = bic_r(v817, v816);
																v819 = bsl_r(v818, splat(5u32 as u32), v713);
																v820 = bsl_r(v818, v803, v422);
																(v793, v794, v795, v796) = (v815, v816, v819, v820);
																break 'b141;
															}
														} else {
															(v793, v794, v795, v796) = (v710, v709, v713, v422);
															break 'b141;
														}
													}
													'b155: {
														if v780 {
															v861 = eq64(v476, splat64(v88 as u64));
															v862 = and_r(v779, v861);
															v863 = bic_r(v779, v861);
															v866 = and_r(ceq_r(v685, R([vdupq_n_u32(0); 2])), v711);
															v867 = and_r(v862, v866);
															v868 = bsl_r(v867, splat(4u32 as u32), v793);
															v869 = orr_r(v794, v867);
															v870 = bic_r(v862, v662);
															v871 = bic_r(v870, v869);
															v872 = bic_r(v871, v691);
															v874 = bsl_r(v871, bsl_r(v872, splat(4u32 as u32), splat(1u32 as u32)), v795);
															v876 = ceq_r(v787, splat(4294967295u32 as u32));
															v877 = bic_r(v871, v876);
															v879 = bsl_r(v871, bsl_r(v877, v787, splat(255u32 as u32)), v796);
															v880 = bsl_r(v871, splat(1u32 as u32), splat(0u32 as u32));
															v881 = any(&v863);
															if v881 {
																'b168: {
																	v893 = and_r(v712, v113);
																	v896 = orr_r(v711, and_r(v893, ceq_r(v116, R([vdupq_n_u32(0); 2]))));
																	v897 = v896;
																	v898 = bic_r(v863, v897);
																	v899 = any(&v898);
																	if v899 {
																		'b175: {
																			v902 = v113;
																			v903 = and_r(v898, v902);
																			v904 = any(&v903);
																			if v904 {
																				'b180: {
																					v921 = eq64(v480, v81);
																					v922 = v921;
																					v923 = bic_r(v903, v922);
																					v924 = any(&v923);
																					if v924 {
																						v930 = { let c0: R<4> = splat64(a0 as u64); i8f12c05781eb4e1d(cx, fp.wrapping_add(20480), v923[0], v923[1], c0[0], c0[1], c0[2], c0[3], v480[0], v480[1], v480[2], v480[3]) };
																						v931 = bsl_r(v923, v930, v921);
																						v934 = v931;
																						break 'b180;
																					} else {
																						v934 = v921;
																						break 'b180;
																					}
																				}
																				v935 = bsl_r(v903, v934, v113);
																				v927 = v935;
																				break 'b175;
																			} else {
																				v927 = v113;
																				break 'b175;
																			}
																		}
																		v928 = bsl_r(v898, v927, v896);
																		v907 = v928;
																		break 'b168;
																	} else {
																		v907 = v896;
																		break 'b168;
																	}
																}
																v910 = orr_r(v685, and_r(v907, v423));
																v911 = bic_r(v863, v910);
																v912 = v907;
																v913 = bic_r(v911, v912);
																v916 = bsl_r(v863, bsl_r(v911, bsl_r(v913, splat(3u32 as u32), splat(2u32 as u32)), splat(1u32 as u32)), v874);
																v917 = bic_r(v863, v876);
																v919 = bsl_r(v863, bsl_r(v917, v787, splat(255u32 as u32)), v879);
																(v884, v885, v886, v887, v888) = (v869, v916, v919, v880, v868);
																break 'b155;
															} else {
																(v884, v885, v886, v887, v888) = (v869, v874, v879, v880, v868);
																break 'b155;
															}
														} else {
															(v884, v885, v886, v887, v888) = (v794, v795, v796, splat(0u32 as u32), v793);
															break 'b155;
														}
													}
													v889 = bic_r(v714, v662);
													v890 = bic_r(v889, v884);
													v891 = any(&v890);
													if v891 {
														'b178: {
															v937 = ceq_r(v885, splat(1u32 as u32));
															v940 = orr_r(v937, ceq_r(v885, splat(2u32 as u32)));
															v941 = and_r(v890, v940);
															v942 = any(&v941);
															if v942 {
																'b181: {
																	v946 = ceq_r(v787, splat(4294967295u32 as u32));
																	v947 = bic_r(v941, v946);
																	v948 = any(&v947);
																	if v948 {
																		v1004 = ceq_r(v787, splat(2u32 as u32));
																		v1005 = bic_r(v947, v1004);
																		v1007 = ceq_r(v787, splat(3u32 as u32));
																		v1008 = bic_r(v1005, v1007);
																		v1010 = ceq_r(v787, splat(6u32 as u32));
																		v1011 = bic_r(v1008, v1010);
																		v1015 = bsl_r(v947, bsl_r(v1005, bsl_r(v1008, bsl_r(v1011, splat(1u32 as u32), splat(4294967295u32 as u32)), splat(2u32 as u32)), splat(3u32 as u32)), splat(4294967295u32 as u32));
																		v1018 = v1015;
																		break 'b181;
																	} else {
																		v1018 = splat(4294967295u32 as u32);
																		break 'b181;
																	}
																}
																'b191: {
																	v1020 = cne_r(v1018, splat(4294967295u32 as u32));
																	v1021 = and_r(v941, v1020);
																	v1022 = any(&v1021);
																	if v1022 {
																		'b195: {
																			v1024 = ld64n((fp as u64).wrapping_add(13824) as u64);
																			v1026 = { let c0: R<4> = cat_w(v1018, R([vdupq_n_u32(0); 2])); if9c3ef7a0ceaa994(cx, fp.wrapping_add(20480), v1021[0], v1021[1], a0, v73[0], v73[1], v73[2], v73[3], v77[0], v77[1], v77[2], v77[3], v1024[0], v1024[1], v1024[2], v1024[3], v472[0], v472[1], v472[2], v472[3], c0[0], c0[1], c0[2], c0[3]) };
																			v1027 = cne_r(v1026, splat(4294967295u32 as u32));
																			v1028 = v1027;
																			v1029 = and_r(v1021, v1028);
																			v1030 = any(&v1029);
																			if v1030 {
																				v1040 = cat_w(v1026, R([vdupq_n_u32(0); 2]));
																				v1041 = fla((fp as u64).wrapping_add(18432), 8);
																				v1042 = { let c0: R<4> = splat64(a0 as u64); i6d28bab8b41ded7b(cx, fp.wrapping_add(20480), v1029[0], v1029[1], c0[0], c0[1], c0[2], c0[3], v73[0], v73[1], v73[2], v73[3], v1040[0], v1040[1], v1040[2], v1040[3], v1041[0], v1041[1], v1041[2], v1041[3]) };
																				v1044 = bsl_r(v1029, ceq_r(v1042, splat(1u32 as u32)), v1027);
																				v1047 = v1044;
																				break 'b195;
																			} else {
																				v1047 = v1027;
																				break 'b195;
																			}
																		}
																		v1048 = v1047;
																		v1049 = and_r(v1021, v1048);
																		v1050 = any(&v1049);
																		if v1050 {
																			v1052 = fla((fp as u64).wrapping_add(18432), 8);
																			v1053 = ld64n((fp as u64).wrapping_add(18432) as u64);
																			v1054 = { let c0: R<4> = splat64(a1 as u64); ibbca0afe255ad777(cx, fp.wrapping_add(20480), v1049[0], v1049[1], c0[0], c0[1], c0[2], c0[3], a4[0], a4[1], v664[0], v664[1], v1053[0], v1053[1], v1053[2], v1053[3]) };
																			v1056 = cne_r(v1054, splat(4294967295u32 as u32));
																			v1057 = and_r(v1049, v1056);
																			v1058 = any(&v1057);
																			if v1058 {
																				'b216: {
																					v1063 = add_r(a4, mul_r(splat(4u32 as u32), add_r(v1054, splat(1u32 as u32))));
																					v1066 = ld_u32((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v1057, v1063), 1);
																					v1068 = and_r(({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(v1066.0[r], vdupq_n_s32(-(((8u32 as u32) % 32) as i32))); r += 1; } R(_o) }), splat(255u32 as u32));
																					v1069 = clt_r(v1068, splat(6u32 as u32));
																					v1070 = v1069;
																					v1071 = and_r(v1057, v1070);
																					v1072 = any(&v1071);
																					if v1072 {
																						v1076 = and_r(({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(v1066.0[r], vdupq_n_s32(-(((16u32 as u32) % 32) as i32))); r += 1; } R(_o) }), splat(255u32 as u32));
																						v1078 = ceq_r(v1068, splat(2u32 as u32));
																						v1079 = bic_r(v1071, v1078);
																						v1081 = ceq_r(v1068, splat(3u32 as u32));
																						v1082 = bic_r(v1079, v1081);
																						v1084 = ceq_r(v1068, splat(6u32 as u32));
																						v1085 = bic_r(v1082, v1084);
																						v1090 = bsl_r(v1071, ceq_r(v1076, bsl_r(v1079, bsl_r(v1082, bsl_r(v1085, splat(1u32 as u32), splat(4294967295u32 as u32)), splat(2u32 as u32)), splat(3u32 as u32))), v1069);
																						v1093 = v1090;
																						break 'b216;
																					} else {
																						v1093 = v1069;
																						break 'b216;
																					}
																				}
																				v1094 = v1093;
																				v1095 = and_r(v1057, v1094);
																				v1096 = bsl_r(v1095, v1066, splat(4294967295u32 as u32));
																				v1033 = v1096;
																				break 'b191;
																			} else {
																				v1033 = splat(4294967295u32 as u32);
																				break 'b191;
																			}
																		} else {
																			v1033 = splat(4294967295u32 as u32);
																			break 'b191;
																		}
																	} else {
																		v1033 = splat(4294967295u32 as u32);
																		break 'b191;
																	}
																}
																'b202: {
																	v1035 = cne_r(v1033, splat(4294967295u32 as u32));
																	v1036 = and_r(v941, v1035);
																	v1037 = bic_r(v941, v1035);
																	v1038 = any(&v1036);
																	if v1038 {
																		v1099 = bsl_r(v1036, and_r(v1033, splat(255u32 as u32)), splat(255u32 as u32));
																		v1102 = v1099;
																		break 'b202;
																	} else {
																		v1102 = splat(255u32 as u32);
																		break 'b202;
																	}
																}
																v1107 = orr_r(ceq_r(and_r(v82, ceq_r(v787, splat(6u32 as u32))), R([vdupq_n_u32(0); 2])), v685);
																v1108 = and_r(v1037, v1107);
																v1109 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(12288)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) };
																v1110 = bsl_r(v1108, v1109, splat(4294967295u32 as u32));
																v1111 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(12288)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) };
																v1112 = bsl_r(v1108, v1111, v1102);
																v1113 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(12288)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) };
																{ let v = add_r(v1113, splat(1u32 as u32)); { let o: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(12288)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let w: R<2> = bsl_r(v1108, v, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(12288)).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } }
																(v951, v952) = (v1110, v1112);
																break 'b178;
															} else {
																(v951, v952) = (splat(4294967295u32 as u32), splat(255u32 as u32));
																break 'b178;
															}
														}
														v954 = add_r(a4, mul_r(splat(4u32 as u32), v664));
														{ let i = words2(v954); stj_u32(v890, v885, |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
														v960 = add_r(a4, mul_r(splat(4u32 as u32), add_r(v664, splat(1u32 as u32))));
														v962 = add64(splat64(a1 as u64), cat_w(v960, R([vdupq_n_u32(0); 2])));
														{ let i = words2(v960); stj_u32(v890, (lo::<2, 4>(v480)), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
														v967 = add_r(a4, mul_r(splat(4u32 as u32), add_r(v664, splat(2u32 as u32))));
														{ let i = words2(v967); stj_u32(v890, v482, |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
														v973 = add_r(a4, mul_r(splat(4u32 as u32), add_r(v664, splat(3u32 as u32))));
														v975 = add64(splat64(a1 as u64), cat_w(v973, R([vdupq_n_u32(0); 2])));
														v977 = orr_r(v886, ({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(v698.0[r], vdupq_n_s32((((8u32 as u32) % 32) as i32))); r += 1; } R(_o) }));
														{ let i = words2(v973); stj_u32(v890, orr_r(v977, ({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(v887.0[r], vdupq_n_s32((((16u32 as u32) % 32) as i32))); r += 1; } R(_o) })), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
														v983 = add_r(a4, mul_r(splat(4u32 as u32), add_r(v664, splat(4u32 as u32))));
														v985 = add64(splat64(a1 as u64), cat_w(v983, R([vdupq_n_u32(0); 2])));
														v986 = ld64n((fp as u64).wrapping_add(13824) as u64);
														{ let i = words2(v983); stj_u32(v890, (lo::<2, 4>(v986)), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
														v991 = add_r(a4, mul_r(splat(4u32 as u32), add_r(v664, splat(5u32 as u32))));
														v993 = add64(splat64(a1 as u64), cat_w(v991, R([vdupq_n_u32(0); 2])));
														{ let i = words2(v991); stj_u32(v890, (lo::<2, 4>(v472)), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
														v998 = add_r(a4, mul_r(splat(4u32 as u32), add_r(v664, splat(6u32 as u32))));
														{ let i = words2(v998); stj_u32(v890, v951, |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
														(v1117, v1118, v1119) = (v890, 0u32, splat(0u32 as u32));
														'l182: loop {
															'b194: {
																v1120 = any(&v1117);
																if v1120 {
																	v1139 = clt_r(splat(v1118 as u32), v482);
																	v1140 = and_r(v1117, v1139);
																	v1141 = any(&v1140);
																	if v1141 {
																		'b205: {
																			v1144 = ld64n((fp as u64).wrapping_add(13824) as u64);
																			v1146 = { let c0: R<4> = splat64(((v1118 as i64)) as u64); if9c3ef7a0ceaa994(cx, fp.wrapping_add(20480), v1140[0], v1140[1], a0, v73[0], v73[1], v73[2], v73[3], v77[0], v77[1], v77[2], v77[3], v1144[0], v1144[1], v1144[2], v1144[3], v472[0], v472[1], v472[2], v472[3], c0[0], c0[1], c0[2], c0[3]) };
																			v1147 = cat_w(v1146, R([vdupq_n_u32(0); 2]));
																			v1148 = fla((fp as u64).wrapping_add(18432), 8);
																			v1149 = { let c0: R<4> = splat64(a0 as u64); i6d28bab8b41ded7b(cx, fp.wrapping_add(20480), v1140[0], v1140[1], c0[0], c0[1], c0[2], c0[3], v73[0], v73[1], v73[2], v73[3], v1147[0], v1147[1], v1147[2], v1147[3], v1148[0], v1148[1], v1148[2], v1148[3]) };
																			v1150 = add_r(v664, splat(8u32 as u32));
																			v1152 = add_r(v1150, splat(4u32.wrapping_mul(v1118) as u32));
																			v1154 = add_r(a4, mul_r(splat(4u32 as u32), v1152));
																			v1156 = add64(splat64(a1 as u64), cat_w(v1154, R([vdupq_n_u32(0); 2])));
																			{ let i = words2(v1154); stj_u32(v1140, splat(0u32 as u32), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																			v1159 = ceq_r(v1149, splat(1u32 as u32));
																			v1160 = and_r(v1140, v1159);
																			v1161 = any(&v1160);
																			if v1161 {
																				v1164 = ld64n((fp as u64).wrapping_add(18432) as u64);
																				v1165 = { let c0: R<4> = splat64(a1 as u64); ibbca0afe255ad777(cx, fp.wrapping_add(20480), v1160[0], v1160[1], c0[0], c0[1], c0[2], c0[3], a4[0], a4[1], v1152[0], v1152[1], v1164[0], v1164[1], v1164[2], v1164[3]) };
																				v1166 = cne_r(v1165, splat(4294967295u32 as u32));
																				v1169 = and_r(v1166, cge_r(v1165, v664));
																				v1170 = and_r(v1160, v1169);
																				v1171 = bic_r(v1160, v1169);
																				v1172 = bsl_r(v1170, splat(3u32 as u32), v1149);
																				v1175 = add_r(a4, mul_r(splat(4u32 as u32), add_r(v1165, splat(1u32 as u32))));
																				v1177 = add64(splat64(a1 as u64), cat_w(v1175, R([vdupq_n_u32(0); 2])));
																				v1178 = ld_u32(base_on(&v1170, 0u64.wrapping_add((a1 as u64))), ix_on(v1170, v1175), 1);
																				v1179 = bsl_r(v1170, v1178, splat(0u32 as u32));
																				v1180 = any(&v1171);
																				if v1180 {
																					v1223 = v1166;
																					v1224 = and_r(v1171, v1223);
																					v1225 = bic_r(v1171, v1223);
																					v1226 = bsl_r(v1224, splat(2u32 as u32), v1172);
																					v1227 = ld_u32(base_on(&v1224, 0u64.wrapping_add((a1 as u64))), ix_on(v1224, v1175), 1);
																					v1228 = bsl_r(v1224, v1227, v1179);
																					v1229 = any(&v1225);
																					if v1229 {
																						'b217: {
																							v1233 = and_r(v82, cne_r(v787, splat(4294967295u32 as u32)));
																							v1236 = and_r(v1233, splat(if ((v1118 == 0u32)) { u32::MAX } else { 0 }));
																							v1237 = and_r(v1225, v1236);
																							v1238 = bic_r(v1225, v1236);
																							v1239 = any(&v1237);
																							if v1239 {
																								v1242 = bsl_r(v1237, splat(65535u32 as u32), v1228);
																								v1245 = v1242;
																								break 'b217;
																							} else {
																								v1245 = v1228;
																								break 'b217;
																							}
																						}
																						v1246 = any(&v1238);
																						if v1246 {
																							v1249 = ceq_r(v787, splat(4294967295u32 as u32));
																							v1250 = bic_r(v1238, v1249);
																							v1253 = orr_r(v952, ({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(bsl_r(v1250, v787, splat(254u32 as u32)).0[r], vdupq_n_s32((((8u32 as u32) % 32) as i32))); r += 1; } R(_o) }));
																							v1256 = bsl_r(v1238, orr_r(v1253, splat(v1118.wrapping_shl(16u32 as u32) as u32)), v1245);
																							(v1183, v1184) = (v1226, v1256);
																							break 'b205;
																						} else {
																							(v1183, v1184) = (v1226, v1245);
																							break 'b205;
																						}
																					} else {
																						(v1183, v1184) = (v1226, v1228);
																						break 'b205;
																					}
																				} else {
																					(v1183, v1184) = (v1172, v1179);
																					break 'b205;
																				}
																			} else {
																				(v1183, v1184) = (v1149, splat(0u32 as u32));
																				break 'b205;
																			}
																		}
																		v1185 = ceq_r(v1183, splat(2u32 as u32));
																		v1187 = orr_r(v1185, ceq_r(v1183, splat(4u32 as u32)));
																		v1190 = orr_r(v1187, ceq_r(v1183, splat(5u32 as u32)));
																		v1191 = and_r(v1140, v1190);
																		v1194 = bsl_r(v1191, orr_r(v1119, splat(1u32.wrapping_shl(v1118 as u32) as u32)), v1119);
																		{ let i = words2(v1154); stj_u32(v1140, v1183, |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																		v1198 = add_r(a4, mul_r(splat(4u32 as u32), add_r(v1152, splat(1u32 as u32))));
																		{ let i = words2(v1198); stj_u32(v1140, v1184, |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																		v1204 = add_r(a4, mul_r(splat(4u32 as u32), add_r(v1152, splat(2u32 as u32))));
																		v1206 = add64(splat64(a1 as u64), cat_w(v1204, R([vdupq_n_u32(0); 2])));
																		v1207 = ld64n((fp as u64).wrapping_add(18432) as u64);
																		{ let i = words2(v1204); stj_u32(v1140, (lo::<2, 4>(v1207)), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																		v1212 = add_r(a4, mul_r(splat(4u32 as u32), add_r(v1152, splat(3u32 as u32))));
																		v1214 = add64(splat64(a1 as u64), cat_w(v1212, R([vdupq_n_u32(0); 2])));
																		v1215 = ld64n((fp as u64).wrapping_add(18432) as u64);
																		{ let i = words2(v1212); stj_u32(v1140, (lo::<2, 4>(shr64(v1215, (32u64 as u32) % 64))), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																		v1220 = bic_r(v1140, v884);
																		v1221 = any(&v1220);
																		if v1221 {
																			v1259 = v1118.wrapping_add(1u32);
																			(v1117, v1118, v1119) = (v1220, v1259, v1194);
																			continue 'l182;
																		} else {
																			v1122 = v1194;
																			break 'b194;
																		}
																	} else {
																		v1122 = v1119;
																		break 'b194;
																	}
																} else {
																	v1122 = v1119;
																	break 'b194;
																}
															}
															v1125 = add_r(a4, mul_r(splat(4u32 as u32), add_r(v664, splat(7u32 as u32))));
															{ let i = words2(v1125); stj_u32(v890, v1122, |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
															v1132 = bsl_r(v890, add_r(v664, add_r(splat(8u32 as u32), mul_r(splat(4u32 as u32), v482))), v664);
															v1134 = ne64(v476, splat64(v85 as u64));
															v1135 = and_r(v890, v1134);
															v1136 = bsl_r(v1135, splat(if false { u32::MAX } else { 0 }), v423);
															(v672, v673, v674, v675, v676, v677) = (v884, v1132, v888, v885, v886, v1136);
															break 'b78;
														}
													} else {
														(v672, v673, v674, v675, v676, v677) = (v884, v664, v888, v885, v886, v423);
														break 'b78;
													}
												} else {
													(v672, v673, v674, v675, v676, v677) = (v709, v664, v710, v713, v422, v423);
													break 'b78;
												}
											}
										} else {
											(v672, v673, v674, v675, v676, v677) = (v663, v664, v665, v421, v422, v423);
											break 'b78;
										}
									}
									v678 = bic_r(v434, v672);
									v679 = any(&v678);
									if v679 {
										v1262 = v416.wrapping_add(1u32);
										(v415, v416, v417, v418, v419, v420, v421, v422, v423) = (v678, v1262, v459, v673, v672, v674, v675, v676, v677);
										continue 'l23;
									} else {
										(v426, v427, v428) = (v672, v673, v674);
										break 'b35;
									}
								} else {
									(v426, v427, v428) = (v419, v418, v420);
									break 'b35;
								}
							} else {
								(v426, v427, v428) = (v419, v418, v420);
								break 'b35;
							}
						}
						v429 = bic_r(v269, v426);
						v430 = any(&v429);
						if v430 {
							'b52: {
								v1265 = and_r(v429, v148);
								v1266 = any(&v1265);
								if v1266 {
									v1270 = add_r(a4, mul_r(splat(4u32 as u32), v427));
									stg_u32_o((0u64.wrapping_add((a1 as u64))) as *mut u8, v1270, 1, v1265, splat(8u32 as u32));
									v1276 = add_r(a4, mul_r(splat(4u32 as u32), add_r(v427, splat(1u32 as u32))));
									stg_u32_o((0u64.wrapping_add((a1 as u64))) as *mut u8, v1276, 1, v1265, v132);
									v1282 = add_r(a4, mul_r(splat(4u32 as u32), add_r(v427, splat(2u32 as u32))));
									stg_u32_o((0u64.wrapping_add((a1 as u64))) as *mut u8, v1282, 1, v1265, splat(0u32 as u32));
									v1288 = add_r(a4, mul_r(splat(4u32 as u32), add_r(v427, splat(3u32 as u32))));
									stg_u32_o((0u64.wrapping_add((a1 as u64))) as *mut u8, v1288, 1, v1265, splat(255u32 as u32));
									v1294 = add_r(a4, mul_r(splat(4u32 as u32), add_r(v427, splat(4u32 as u32))));
									stg_u32_o((0u64.wrapping_add((a1 as u64))) as *mut u8, v1294, 1, v1265, splat(4294967295u32 as u32));
									v1300 = add_r(a4, mul_r(splat(4u32 as u32), add_r(v427, splat(5u32 as u32))));
									stg_u32_o((0u64.wrapping_add((a1 as u64))) as *mut u8, v1300, 1, v1265, splat(4294967295u32 as u32));
									v1306 = add_r(a4, mul_r(splat(4u32 as u32), add_r(v427, splat(6u32 as u32))));
									stg_u32_o((0u64.wrapping_add((a1 as u64))) as *mut u8, v1306, 1, v1265, splat(4294967295u32 as u32));
									v1312 = add_r(a4, mul_r(splat(4u32 as u32), add_r(v427, splat(7u32 as u32))));
									stg_u32_o((0u64.wrapping_add((a1 as u64))) as *mut u8, v1312, 1, v1265, splat(0u32 as u32));
									v1316 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(12288)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) };
									{ let i = words2(v160); stj_u32(v1265, v1316, |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
									v1318 = bsl_r(v1265, splat(0u32 as u32), v428);
									v1319 = orr_r(v426, v1265);
									(v1322, v1323) = (v1319, v1318);
									break 'b52;
								} else {
									(v1322, v1323) = (v426, v428);
									break 'b52;
								}
							}
							v1324 = bic_r(v429, v1322);
							v1325 = any(&v1324);
							if v1325 {
								v1328 = add_r(a4, mul_r(splat(4u32 as u32), v427));
								stg_u32_o((0u64.wrapping_add((a1 as u64))) as *mut u8, v1328, 1, v1324, splat(6u32 as u32));
								v1334 = add_r(a4, mul_r(splat(4u32 as u32), add_r(v427, splat(1u32 as u32))));
								stg_u32_o((0u64.wrapping_add((a1 as u64))) as *mut u8, v1334, 1, v1324, v132);
								v1340 = add_r(a4, mul_r(splat(4u32 as u32), add_r(v427, splat(2u32 as u32))));
								stg_u32_o((0u64.wrapping_add((a1 as u64))) as *mut u8, v1340, 1, v1324, v118);
								v1346 = add_r(a4, mul_r(splat(4u32 as u32), add_r(v427, splat(3u32 as u32))));
								stg_u32_o((0u64.wrapping_add((a1 as u64))) as *mut u8, v1346, 1, v1324, splat(255u32 as u32));
								v1352 = add_r(a4, mul_r(splat(4u32 as u32), add_r(v427, splat(4u32 as u32))));
								stg_u32_o((0u64.wrapping_add((a1 as u64))) as *mut u8, v1352, 1, v1324, splat(4294967295u32 as u32));
								v1358 = add_r(a4, mul_r(splat(4u32 as u32), add_r(v427, splat(5u32 as u32))));
								stg_u32_o((0u64.wrapping_add((a1 as u64))) as *mut u8, v1358, 1, v1324, splat(4294967295u32 as u32));
								v1364 = add_r(a4, mul_r(splat(4u32 as u32), add_r(v427, splat(6u32 as u32))));
								stg_u32_o((0u64.wrapping_add((a1 as u64))) as *mut u8, v1364, 1, v1324, splat(4294967295u32 as u32));
								(v1370, v1371, v1372, v1373, v1374) = (v1324, 0u32, v1323, v1322, splat(0u32 as u32));
								'l61: loop {
									'b72: {
										v1375 = any(&v1370);
										if v1375 {
											v1384 = clt_r(splat(v1371 as u32), v118);
											v1385 = and_r(v1370, v1384);
											v1386 = any(&v1385);
											if v1386 {
												'b91: {
													v1390 = i3dc2490a6bf4cc22(cx, fp.wrapping_add(20480), v1385[0], v1385[1], a0, v73[0], v73[1], v73[2], v73[3], v77[0], v77[1], v77[2], v77[3], v117, v117, ((v1371 as i64)));
													v1392 = ceq_r(v1390, splat(4294967295u32 as u32));
													v1393 = and_r(v1385, v1392);
													v1394 = bsl_r(v1393, splat(8u32 as u32), v1372);
													v1395 = orr_r(v1373, v1393);
													v1396 = bic_r(v1385, v1395);
													v1397 = any(&v1396);
													if v1397 {
														'b96: {
															v1400 = cat_w(v1390, R([vdupq_n_u32(0); 2]));
															v1401 = fla((fp as u64).wrapping_add(13824), 8);
															v1402 = { let c0: R<4> = splat64(a0 as u64); i6d28bab8b41ded7b(cx, fp.wrapping_add(20480), v1396[0], v1396[1], c0[0], c0[1], c0[2], c0[3], v73[0], v73[1], v73[2], v73[3], v1400[0], v1400[1], v1400[2], v1400[3], v1401[0], v1401[1], v1401[2], v1401[3]) };
															v1403 = add_r(v427, splat(8u32 as u32));
															v1405 = add_r(v1403, splat(4u32.wrapping_mul(v1371) as u32));
															v1407 = ceq_r(v1402, splat(1u32 as u32));
															v1408 = and_r(v1396, v1407);
															v1409 = bic_r(v1396, v1407);
															v1410 = any(&v1408);
															if v1410 {
																v1419 = ld64n((fp as u64).wrapping_add(13824) as u64);
																v1420 = { let c0: R<4> = splat64(a1 as u64); ibbca0afe255ad777(cx, fp.wrapping_add(20480), v1408[0], v1408[1], c0[0], c0[1], c0[2], c0[3], a4[0], a4[1], v427[0], v427[1], v1419[0], v1419[1], v1419[2], v1419[3]) };
																v1422 = ceq_r(v1420, splat(4294967295u32 as u32));
																v1423 = and_r(v1408, v1422);
																v1424 = bsl_r(v1423, splat(6u32 as u32), v1394);
																v1425 = orr_r(v1395, v1423);
																v1426 = bic_r(v1408, v1425);
																v1427 = bsl_r(v1426, splat(2u32 as u32), v1402);
																v1430 = add_r(a4, mul_r(splat(4u32 as u32), add_r(v1420, splat(1u32 as u32))));
																v1433 = ld_u32(base_on(&v1426, 0u64.wrapping_add((a1 as u64))), ix_on(v1426, v1430), 1);
																v1434 = bsl_r(v1426, v1433, splat(0u32 as u32));
																(v1437, v1438, v1439, v1440) = (v1427, v1424, v1425, v1434);
																break 'b96;
															} else {
																(v1437, v1438, v1439, v1440) = (v1402, v1394, v1395, splat(0u32 as u32));
																break 'b96;
															}
														}
														v1442 = ceq_r(v1437, splat(6u32 as u32));
														v1443 = and_r(v1409, v1442);
														v1444 = bic_r(v1409, v1442);
														v1445 = bsl_r(v1443, splat(6u32 as u32), v1438);
														v1446 = orr_r(v1439, v1443);
														v1448 = ceq_r(v1437, splat(0u32 as u32));
														v1449 = and_r(v1444, v1448);
														v1450 = bsl_r(v1449, splat(8u32 as u32), v1445);
														v1451 = orr_r(v1446, v1449);
														v1452 = bic_r(v1396, v1451);
														v1453 = any(&v1452);
														if v1453 {
															v1457 = bsl_r(v1452, orr_r(v1374, splat(1u32.wrapping_shl(v1371 as u32) as u32)), v1374);
															v1459 = add_r(a4, mul_r(splat(4u32 as u32), v1405));
															{ let i = words2(v1459); stj_u32(v1452, v1437, |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
															v1465 = add_r(a4, mul_r(splat(4u32 as u32), add_r(v1405, splat(1u32 as u32))));
															{ let i = words2(v1465); stj_u32(v1452, v1440, |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
															v1471 = add_r(a4, mul_r(splat(4u32 as u32), add_r(v1405, splat(2u32 as u32))));
															v1473 = add64(splat64(a1 as u64), cat_w(v1471, R([vdupq_n_u32(0); 2])));
															v1474 = ld64n((fp as u64).wrapping_add(13824) as u64);
															{ let i = words2(v1471); stj_u32(v1452, (lo::<2, 4>(v1474)), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
															v1479 = add_r(a4, mul_r(splat(4u32 as u32), add_r(v1405, splat(3u32 as u32))));
															v1481 = add64(splat64(a1 as u64), cat_w(v1479, R([vdupq_n_u32(0); 2])));
															v1482 = ld64n((fp as u64).wrapping_add(13824) as u64);
															{ let i = words2(v1479); stj_u32(v1452, (lo::<2, 4>(shr64(v1482, (32u64 as u32) % 64))), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
															(v1413, v1414, v1415) = (v1451, v1450, v1457);
															break 'b91;
														} else {
															(v1413, v1414, v1415) = (v1451, v1450, v1374);
															break 'b91;
														}
													} else {
														(v1413, v1414, v1415) = (v1395, v1394, v1374);
														break 'b91;
													}
												}
												v1416 = bic_r(v1385, v1413);
												v1417 = any(&v1416);
												if v1417 {
													v1489 = v1371.wrapping_add(1u32);
													(v1370, v1371, v1372, v1373, v1374) = (v1416, v1489, v1414, v1413, v1415);
													continue 'l61;
												} else {
													(v1377, v1378, v1379) = (v1413, v1415, v1414);
													break 'b72;
												}
											} else {
												(v1377, v1378, v1379) = (v1373, v1374, v1372);
												break 'b72;
											}
										} else {
											(v1377, v1378, v1379) = (v1373, v1374, v1372);
											break 'b72;
										}
									}
									v1380 = bic_r(v1324, v1377);
									v1381 = any(&v1380);
									if v1381 {
										v1494 = add_r(a4, mul_r(splat(4u32 as u32), add_r(v427, splat(7u32 as u32))));
										stg_u32_o((0u64.wrapping_add((a1 as u64))) as *mut u8, v1494, 1, v1380, v1378);
										v1498 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(12288)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) };
										{ let i = words2(v160); stj_u32(v1380, v1498, |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
										v1500 = bsl_r(v1380, splat(0u32 as u32), v1379);
										v97 = v1500;
										break 'b4;
									} else {
										v97 = v1379;
										break 'b4;
									}
								}
							} else {
								v97 = v1323;
								break 'b4;
							}
						} else {
							v97 = v428;
							break 'b4;
						}
					}
				} else {
					v97 = v267;
					break 'b4;
				}
			}
		} else {
			v97 = splat(0u32 as u32);
			break 'b4;
		}
	}
	return v97;
}

/// `merge_sketch_inner`, called.
pub(super) unsafe extern "C" fn ia0dccca36c8a25c1(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a27: u64, a28: u64, a29: u32, a30_0: uint32x4_t, a30_1: uint32x4_t, a31: u32) {
	let k = R([k_0, k_1]);
	let a30 = R([a30_0, a30_1]);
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
	let mut v7: R<2>;
	let mut v49: u32;
	let mut v51: u32;
	let mut v52: u32;
	let mut v53: u64;
	let mut v54: u64;
	let mut v56: u64;
	let mut v59: u32;
	let mut v63: u32;
	let mut v67: u64;
	let mut v70: u64;
	let mut v76: u64;
	let mut v77: u64;
	let mut v78: u64;
	let mut v79: u32;
	let mut v81: R<2>;
	let mut v82: R<2>;
	let mut v83: bool;
	let mut v85: u64;
	let mut v90: u32;
	let mut v91: bool;
	let mut v105: R<2>;
	let mut v102: u32;
	let mut v103: bool;
	let mut v96: u32;
	let mut v97: bool;
	let mut v106: R<2>;
	let mut v107: R<2>;
	let mut v109: u32;
	let mut v118: R<2>;
	let mut v114: u32;
	let mut v116: R<2>;
	let mut v122: R<4>;
	let mut v123: R<4>;
	let mut v125: R<4>;
	let mut v129: R<2>;
	let mut v130: R<4>;
	let mut v131: u64;
	let mut v132: u32;
	let mut v133: u64;
	let mut v134: R<4>;
	let mut v136: R<4>;
	let mut v139: u32;
	let mut v140: u64;
	let mut v142: u32;
	let mut v143: u64;
	let mut v119: R<2>;
	v7 = k;
	v49 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v51 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v52 = (((a3 as u64)) as *const u32).read_unaligned();
	v53 = (fp as u64).wrapping_add(8704);
	v54 = (fp as u64).wrapping_add(14336);
	id61a63ee2e419770(cx, fp.wrapping_add(39936), v7[0], v7[1]);
	v56 = (fp as u64).wrapping_add(56832);
	core::ptr::copy((v56 as u64) as *const u8, (v54 as u64) as *mut u8, 176);
	core::ptr::copy((v54 as u64) as *const u8, (v53 as u64) as *mut u8, 176);
	v59 = i21caf6f2fed31640(cx, fp.wrapping_add(39936), v7[0], v7[1], a29);
	if ((v59 == 4294967295u32)) {
		return ;
	} else {
		'b7: {
			v63 = i7ae4700ab417ae6a(cx, fp.wrapping_add(39936), v7[0], v7[1], v59);
			v67 = a1.wrapping_add((((v59.wrapping_mul(v49) as u64)).wrapping_mul(4u64)));
			v70 = a2.wrapping_add(((v59.wrapping_mul(v51) as u64)));
			v76 = ((v59.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v77 = a4.wrapping_add(v76);
			v78 = a5.wrapping_add(v76);
			v79 = a29.wrapping_sub(v63);
			v81 = ceq_r(a30, splat(0u32 as u32));
			v82 = and_r(v7, v81);
			v83 = any(&v82);
			if v83 {
				'b8: {
					v85 = a27.wrapping_add(0u64);
					v90 = (((v77.wrapping_add((((0u32.wrapping_add(v52) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
					v91 = (v79 >= v90);
					if v91 {
						v105 = splat(if v91 { u32::MAX } else { 0 });
						break 'b8;
					} else {
						'b13: {
							v102 = (((v78.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
							v103 = (v102 != 0u32);
							if v103 {
								v118 = splat(if v103 { u32::MAX } else { 0 });
								break 'b13;
							} else {
								v114 = (((v78.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
								v116 = bsl_r(v82, splat(if ((v114 != 0u32)) { u32::MAX } else { 0 }), splat(if v103 { u32::MAX } else { 0 }));
								v118 = v116;
								break 'b13;
							}
						}
						v119 = bsl_r(v82, v118, splat(if v91 { u32::MAX } else { 0 }));
						v105 = v119;
						break 'b8;
					}
				}
				v106 = v105;
				v107 = bic_r(v82, v106);
				v109 = (words2(bsl_r(v107, splat(0u32 as u32), splat(1u32 as u32)))[first(&v82) & 7] as u32);
				(((v85 as u64)) as *mut u32).write_unaligned(v109);
				break 'b7;
			} else {
				break 'b7;
			}
		}
		v96 = (((a27.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
		v97 = (v96 != 0u32);
		if v97 {
			return ;
		} else {
			v122 = fla((fp as u64).wrapping_add(20992), 216);
			v123 = fla((fp as u64).wrapping_add(27904), 216);
			id7704c0d3c522aa5(cx, fp.wrapping_add(39936), v7[0], v7[1], v53, v67, v70, false);
			v125 = fla((fp as u64).wrapping_add(59904), 216);
			cpyb((fp as u64).wrapping_add(27904), (fp as u64).wrapping_add(59904), &v7, 216);
			cpyb((fp as u64).wrapping_add(20992), (fp as u64).wrapping_add(27904), &v7, 216);
			v129 = ld_u32(((fp as u64).wrapping_add(27904).wrapping_add(212u64)) as *const u8, iota(0), 216);
			v130 = fla((fp as u64).wrapping_add(34816), 64);
			v131 = v67.wrapping_add(4u64);
			v132 = (((v131 as u64)) as *const u32).read_unaligned();
			v133 = ie1a04c412fb097b9(cx, fp.wrapping_add(39936), v7[0], v7[1], v53, v132);
			v134 = fla((fp as u64).wrapping_add(36864), 64);
			i680594ae854a1e67(cx, fp.wrapping_add(39936), v7[0], v7[1], v133, v129[0], v129[1]);
			v136 = fla((fp as u64).wrapping_add(43008), 64);
			cpyb((fp as u64).wrapping_add(36864), (fp as u64).wrapping_add(43008), &v7, 64);
			cpyb((fp as u64).wrapping_add(34816), (fp as u64).wrapping_add(36864), &v7, 64);
			v139 = (((v131 as u64)) as *const u32).read_unaligned();
			v140 = ie1a04c412fb097b9(cx, fp.wrapping_add(39936), v7[0], v7[1], v53, v139);
			v142 = (((v67.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
			v143 = ie1a04c412fb097b9(cx, fp.wrapping_add(39936), v7[0], v7[1], v53, v142);
			iec564ba75561c814(cx, fp.wrapping_add(39936), v7[0], v7[1], v122[0], v122[1], v122[2], v122[3], v140, v143, v79, a30[0], a30[1], a31, a27, a28, v78);
			return ;
		}
	}
}

/// `enc_open`, called.
pub(super) unsafe extern "C" fn ia0dd3c4679be5027(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0_0: uint32x4_t, a0_1: uint32x4_t, a0_2: uint32x4_t, a0_3: uint32x4_t, a1: u64, a2: u32, a3: u64) -> R<2> {
	let k = R([k_0, k_1]);
	let a0 = R([a0_0, a0_1, a0_2, a0_3]);
	let mut v3: R<2>;
	let mut v8: R<2>;
	let mut v12: u32;
	let mut v28: R<4>;
	let mut v29: R<4>;
	let mut v31: R<2>;
	let mut v33: R<2>;
	let mut v34: R<2>;
	let mut v35: R<2>;
	let mut v36: R<4>;
	let mut v38: R<2>;
	let mut v40: R<2>;
	let mut v41: R<2>;
	let mut v42: bool;
	let mut v46: u32;
	let mut v50: R<2>;
	let mut v51: R<2>;
	let mut v57: u32;
	let mut v52: R<2>;
	let mut v53: bool;
	let mut v58: R<2>;
	let mut v59: R<2>;
	let mut v60: R<2>;
	let mut v61: R<2>;
	let mut v64: R<2>;
	let mut v65: R<2>;
	let mut v66: R<2>;
	let mut v67: bool;
	let mut v190: R<4>;
	let mut v191: u64;
	let mut v193: R<2>;
	let mut v194: R<2>;
	let mut v195: bool;
	let mut v198: R<2>;
	let mut v71: R<2>;
	let mut v72: u32;
	let mut v201: R<4>;
	let mut v205: u64;
	let mut v73: bool;
	let mut v209: R<2>;
	let mut v211: R<2>;
	let mut v212: R<2>;
	let mut v213: R<2>;
	let mut v214: R<2>;
	let mut v215: R<2>;
	let mut v216: R<2>;
	let mut v217: R<2>;
	let mut v218: R<2>;
	let mut v219: R<2>;
	let mut v221: R<2>;
	let mut v224: R<2>;
	let mut v225: R<2>;
	let mut v226: R<2>;
	let mut v227: R<2>;
	let mut v228: R<2>;
	let mut v229: bool;
	let mut v76: R<2>;
	let mut v77: R<2>;
	let mut v78: bool;
	let mut v90: R<2>;
	let mut v91: u32;
	let mut v233: R<2>;
	let mut v234: u32;
	let mut v81: R<2>;
	let mut v92: bool;
	let mut v235: bool;
	let mut v87: u32;
	let mut v104: R<2>;
	let mut v105: R<2>;
	let mut v106: bool;
	let mut v238: R<2>;
	let mut v239: R<2>;
	let mut v240: bool;
	let mut v252: R<2>;
	let mut v253: u32;
	let mut v109: R<2>;
	let mut v94: R<2>;
	let mut v98: R<2>;
	let mut v118: R<2>;
	let mut v119: u32;
	let mut v120: R<2>;
	let mut v121: R<2>;
	let mut v243: R<2>;
	let mut v254: bool;
	let mut v115: u32;
	let mut v122: bool;
	let mut v249: u32;
	let mut v257: R<2>;
	let mut v258: R<2>;
	let mut v259: bool;
	let mut v271: R<2>;
	let mut v272: u32;
	let mut v130: R<2>;
	let mut v131: R<2>;
	let mut v132: bool;
	let mut v124: R<2>;
	let mut v125: R<2>;
	let mut v262: R<2>;
	let mut v273: bool;
	let mut v135: u32;
	let mut v136: R<2>;
	let mut v137: u32;
	let mut v138: R<2>;
	let mut v140: R<2>;
	let mut v141: R<2>;
	let mut v142: R<2>;
	let mut v143: R<2>;
	let mut v144: R<2>;
	let mut v145: bool;
	let mut v126: R<2>;
	let mut v127: bool;
	let mut v268: u32;
	let mut v293: R<2>;
	let mut v294: R<2>;
	let mut v295: bool;
	let mut v151: R<2>;
	let mut v152: u32;
	let mut v186: R<2>;
	let mut v187: R<2>;
	let mut v298: R<2>;
	let mut v276: R<2>;
	let mut v277: R<2>;
	let mut v278: R<2>;
	let mut v279: R<2>;
	let mut v283: R<2>;
	let mut v287: R<2>;
	let mut v307: R<2>;
	let mut v308: u32;
	let mut v153: bool;
	let mut v304: u32;
	let mut v309: bool;
	let mut v167: R<2>;
	let mut v168: R<2>;
	let mut v169: bool;
	let mut v181: u32;
	let mut v312: R<2>;
	let mut v313: R<2>;
	let mut v314: bool;
	let mut v337: R<2>;
	let mut v338: u32;
	let mut v172: R<2>;
	let mut v155: R<2>;
	let mut v159: R<2>;
	let mut v319: R<4>;
	let mut v321: u64;
	let mut v322: R<4>;
	let mut v323: R<4>;
	let mut v327: R<2>;
	let mut v330: R<2>;
	let mut v331: bool;
	let mut v339: bool;
	let mut v178: u32;
	let mut v334: u32;
	let mut v352: R<2>;
	let mut v353: R<2>;
	let mut v354: bool;
	let mut v357: u32;
	let mut v359: R<2>;
	let mut v361: R<4>;
	let mut v362: R<4>;
	let mut v363: R<2>;
	let mut v365: R<2>;
	let mut v366: bool;
	let mut v341: R<2>;
	let mut v349: R<2>;
	let mut v369: u32;
	'b5: {
		v3 = k;
		v8 = R([vdupq_n_u32(0); 2]);
		v12 = 0u32;
		v28 = add64(a0, splat64(184u64 as u64));
		v29 = lda_u64(v28, v3);
		v31 = lda_u32_o(add64(v29, splat64(0u64 as u64)), v3);
		v33 = cgt_r(v31, splat(1u32 as u32));
		v34 = bic_r(v3, v33);
		v35 = bsl_r(v34, splat(1u32 as u32), v31);
		v36 = lda_u64(v28, v3);
		v38 = lda_u32_o(add64(v36, splat64(12u64 as u64)), v3);
		v40 = ceq_r(v38, splat(2u32 as u32));
		v41 = and_r(v3, v40);
		v42 = any(&v41);
		if v42 {
			'b6: {
				v46 = a2.wrapping_add(4096u32).wrapping_sub(1u32).wrapping_shr(12u32 as u32);
				if ((v46 > 1u32)) {
					v57 = v46;
					break 'b6;
				} else {
					v57 = 1u32;
					break 'b6;
				}
			}
			v58 = ia93618731c43fd51(cx, fp.wrapping_add(17408), v41[0], v41[1], a3, 1u32, 16u32, 4u32);
			v59 = mul_r(splat(24u32 as u32), v35);
			v60 = i4ea2373f728da1bc(cx, fp.wrapping_add(17408), v41[0], v41[1], a3, 1u32, v59[0], v59[1], 4u32);
			v61 = ceq_r(v58, splat(4294967295u32 as u32));
			v64 = orr_r(v61, ceq_r(v60, splat(4294967295u32 as u32)));
			v65 = and_r(v41, v64);
			v66 = bic_r(v41, v65);
			v67 = any(&v66);
			if v67 {
				(v71, v72) = (v66, 0u32);
				'l14: loop {
					'b22: {
						v73 = any(&v71);
						if v73 {
							v76 = splat(if ((v72 < 16u32)) { u32::MAX } else { 0 });
							v77 = and_r(v71, v76);
							v78 = any(&v77);
							if v78 {
								v81 = add_r(v58, splat(v72 as u32));
								{ let i = words2(v81); stj_u32(v77, splat(0u32 as u32), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
								if v78 {
									v87 = v72.wrapping_add(4u32);
									(v71, v72) = (v77, v87);
									continue 'l14;
								} else {
									(v90, v91) = (v66, 0u32);
									break 'b22;
								}
							} else {
								(v90, v91) = (v66, 0u32);
								break 'b22;
							}
						} else {
							(v90, v91) = (v66, 0u32);
							break 'b22;
						}
					}
					'l22: loop {
						'b32: {
							v92 = any(&v90);
							if v92 {
								v104 = clt_r(splat(v91 as u32), v59);
								v105 = and_r(v90, v104);
								v106 = any(&v105);
								if v106 {
									v109 = add_r(v60, splat(v91 as u32));
									{ let i = words2(v109); stj_u32(v105, splat(0u32 as u32), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
									if v106 {
										v115 = v91.wrapping_add(4u32);
										(v90, v91) = (v105, v115);
										continue 'l22;
									} else {
										break 'b32;
									}
								} else {
									break 'b32;
								}
							} else {
								break 'b32;
							}
						}
						v94 = add_r(v58, splat(0u32 as u32));
						stg_u32_o((0u64.wrapping_add((a1 as u64))) as *mut u8, v94, 1, v66, v31);
						v98 = add_r(v58, splat(4u32 as u32));
						stg_u32_o((0u64.wrapping_add((a1 as u64))) as *mut u8, v98, 1, v66, splat(a2 as u32));
						(v118, v119, v120, v121) = (v66, 0u32, splat(4294967295u32 as u32), v65);
						'l38: loop {
							'b50: {
								v122 = any(&v118);
								if v122 {
									v130 = clt_r(splat(v119 as u32), v31);
									v131 = and_r(v118, v130);
									v132 = any(&v131);
									if v132 {
										'b63: {
											v135 = v119.wrapping_mul(24u32);
											v136 = add_r(v60, splat(v135 as u32));
											v137 = 64u32.wrapping_mul(v57);
											v138 = ia93618731c43fd51(cx, fp.wrapping_add(17408), v131[0], v131[1], a3, 1u32, v137, 8u32);
											v140 = ceq_r(v138, splat(4294967295u32 as u32));
											v141 = and_r(v131, v140);
											v142 = bsl_r(v141, splat(4294967295u32 as u32), v120);
											v143 = orr_r(v121, v141);
											v144 = bic_r(v131, v143);
											v145 = any(&v144);
											if v145 {
												(v151, v152) = (v144, 0u32);
												'l62: loop {
													'b75: {
														v153 = any(&v151);
														if v153 {
															v167 = splat(if ((v152 < v137)) { u32::MAX } else { 0 });
															v168 = and_r(v151, v167);
															v169 = any(&v168);
															if v169 {
																v172 = add_r(v138, splat(v152 as u32));
																{ let i = words2(v172); stj_u32(v168, splat(0u32 as u32), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																if v169 {
																	v178 = v152.wrapping_add(4u32);
																	(v151, v152) = (v168, v178);
																	continue 'l62;
																} else {
																	break 'b75;
																}
															} else {
																break 'b75;
															}
														} else {
															break 'b75;
														}
													}
													v155 = add_r(v136, splat(0u32 as u32));
													{ let i = words2(v155); stj_u32(v144, splat(a2 as u32), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
													v159 = add_r(v136, splat(8u32 as u32));
													{ let i = words2(v159); stj_u32(v144, splat(1u32 as u32), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
													{ let c0: R<2> = add_r(v136, splat(16u32 as u32)); ic1ec581939c71b51(cx, fp.wrapping_add(17408), v144[0], v144[1], a1, c0[0], c0[1], v138[0], v138[1], v46, 8u32) };
													break 'b63;
												}
											} else {
												break 'b63;
											}
										}
										if v145 {
											v181 = v119.wrapping_add(1u32);
											(v118, v119, v120, v121) = (v144, v181, v142, v143);
											continue 'l38;
										} else {
											(v124, v125) = (v143, v142);
											break 'b50;
										}
									} else {
										(v124, v125) = (v121, v120);
										break 'b50;
									}
								} else {
									(v124, v125) = (v121, v120);
									break 'b50;
								}
							}
							v126 = bic_r(v66, v124);
							v127 = any(&v126);
							if v127 {
								{ let c0: R<2> = add_r(v58, splat(8u32 as u32)); i0742a80cc31d8fe5(cx, fp.wrapping_add(17408), v126[0], v126[1], a1, c0[0], c0[1], v60[0], v60[1], v31[0], v31[1], 4u32) };
								v186 = bsl_r(v126, v58, v125);
								v187 = orr_r(v124, v126);
								(v50, v51) = (v187, v186);
								break 'b5;
							} else {
								(v50, v51) = (v124, v125);
								break 'b5;
							}
						}
					}
				}
			} else {
				(v50, v51) = (v65, splat(4294967295u32 as u32));
				break 'b5;
			}
		} else {
			(v50, v51) = (v8, splat(v12 as u32));
			break 'b5;
		}
	}
	'b13: {
		v52 = bic_r(v3, v50);
		v53 = any(&v52);
		if v53 {
			'b15: {
				v190 = fla((fp as u64).wrapping_add(8448), 216);
				v191 = (l64(a0)[first(&v52) & 7] as u64);
				v193 = eq64(a0, splat64(v191 as u64));
				v194 = bic_r(v52, v193);
				v195 = any(&v194);
				if v195 {
					i335b8ffbb0f1ac2c(cx, fp.wrapping_add(17408), v52[0], v52[1], a0[0], a0[1], a0[2], a0[3]);
					v201 = fla((fp as u64).wrapping_add(33280), 216);
					cpyb((fp as u64).wrapping_add(8448), (fp as u64).wrapping_add(33280), &v52, 216);
					break 'b15;
				} else {
					i5d5a4d28e9d42f8a(cx, fp.wrapping_add(17408), v52[0], v52[1], v191);
					v205 = (fp as u64).wrapping_add(33280);
					cpy(at((fp as u64).wrapping_add(8448), iota(0), 216), [(v205 as u64); 8], &v52, 216);
					break 'b15;
				}
			}
			v209 = ld_u32(((fp as u64).wrapping_add(8448).wrapping_add(12u64)) as *const u8, iota(0), 216);
			v211 = cgt_r(v209, splat(1u32 as u32));
			v212 = bic_r(v52, v211);
			v213 = bsl_r(v212, splat(1u32 as u32), v209);
			v214 = ia93618731c43fd51(cx, fp.wrapping_add(17408), v52[0], v52[1], a3, 1u32, 112u32, 8u32);
			v215 = mul_r(splat(136u32 as u32), v35);
			v216 = i4ea2373f728da1bc(cx, fp.wrapping_add(17408), v52[0], v52[1], a3, 1u32, v215[0], v215[1], 8u32);
			v217 = mul_r(splat(200u32 as u32), v213);
			v218 = i4ea2373f728da1bc(cx, fp.wrapping_add(17408), v52[0], v52[1], a3, 1u32, v217[0], v217[1], 8u32);
			v219 = ceq_r(v214, splat(4294967295u32 as u32));
			v221 = orr_r(v219, ceq_r(v216, splat(4294967295u32 as u32)));
			v224 = orr_r(v221, ceq_r(v218, splat(4294967295u32 as u32)));
			v225 = and_r(v52, v224);
			v226 = bsl_r(v225, splat(4294967295u32 as u32), v51);
			v227 = orr_r(v50, v225);
			v228 = bic_r(v52, v227);
			v229 = any(&v228);
			if v229 {
				(v233, v234) = (v228, 0u32);
				'l23: loop {
					'b35: {
						v235 = any(&v233);
						if v235 {
							v238 = splat(if ((v234 < 112u32)) { u32::MAX } else { 0 });
							v239 = and_r(v233, v238);
							v240 = any(&v239);
							if v240 {
								v243 = add_r(v214, splat(v234 as u32));
								{ let i = words2(v243); stj_u32(v239, splat(0u32 as u32), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
								if v240 {
									v249 = v234.wrapping_add(4u32);
									(v233, v234) = (v239, v249);
									continue 'l23;
								} else {
									(v252, v253) = (v228, 0u32);
									break 'b35;
								}
							} else {
								(v252, v253) = (v228, 0u32);
								break 'b35;
							}
						} else {
							(v252, v253) = (v228, 0u32);
							break 'b35;
						}
					}
					'l35: loop {
						'b47: {
							v254 = any(&v252);
							if v254 {
								v257 = clt_r(splat(v253 as u32), v215);
								v258 = and_r(v252, v257);
								v259 = any(&v258);
								if v259 {
									v262 = add_r(v216, splat(v253 as u32));
									{ let i = words2(v262); stj_u32(v258, splat(0u32 as u32), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
									if v259 {
										v268 = v253.wrapping_add(4u32);
										(v252, v253) = (v258, v268);
										continue 'l35;
									} else {
										(v271, v272) = (v228, 0u32);
										break 'b47;
									}
								} else {
									(v271, v272) = (v228, 0u32);
									break 'b47;
								}
							} else {
								(v271, v272) = (v228, 0u32);
								break 'b47;
							}
						}
						'l47: loop {
							'b61: {
								v273 = any(&v271);
								if v273 {
									v293 = clt_r(splat(v272 as u32), v217);
									v294 = and_r(v271, v293);
									v295 = any(&v294);
									if v295 {
										v298 = add_r(v218, splat(v272 as u32));
										{ let i = words2(v298); stj_u32(v294, splat(0u32 as u32), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
										if v295 {
											v304 = v272.wrapping_add(4u32);
											(v271, v272) = (v294, v304);
											continue 'l47;
										} else {
											break 'b61;
										}
									} else {
										break 'b61;
									}
								} else {
									break 'b61;
								}
							}
							v276 = clt_r(v31, splat(8u32 as u32));
							v277 = bic_r(v228, v276);
							v278 = bsl_r(v277, splat(8u32 as u32), v31);
							v279 = add_r(v214, splat(0u32 as u32));
							stg_u32_o((0u64.wrapping_add((a1 as u64))) as *mut u8, v279, 1, v228, v31);
							v283 = add_r(v214, splat(4u32 as u32));
							stg_u32_o((0u64.wrapping_add((a1 as u64))) as *mut u8, v283, 1, v228, splat(a2 as u32));
							v287 = add_r(v214, splat(8u32 as u32));
							stg_u32_o((0u64.wrapping_add((a1 as u64))) as *mut u8, v287, 1, v228, v278);
							(v307, v308) = (v228, 0u32);
							'l66: loop {
								'b78: {
									v309 = any(&v307);
									if v309 {
										v312 = clt_r(splat(v308 as u32), v278);
										v313 = and_r(v307, v312);
										v314 = any(&v313);
										if v314 {
											v319 = add64(add64(splat64(a1 as u64), cat_w(v214, R([vdupq_n_u32(0); 2]))), splat64(16u64 as u64));
											v321 = (2u32.wrapping_mul(v308) as u64);
											v322 = add64(v319, splat64(v321 as u64));
											v323 = lda_u64(v28, v313);
											v327 = lda_u8(add64(v323, splat64(((48u32.wrapping_add(v308) as u64)) as u64)), v313);
											{ let i = words2(v214); stj_u16(v313, v327, |j| ((0u64.wrapping_add((a1 as u64)).wrapping_add(16u64).wrapping_add((v321 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
											v330 = bic_r(v313, v227);
											v331 = any(&v330);
											if v331 {
												v334 = v308.wrapping_add(1u32);
												(v307, v308) = (v330, v334);
												continue 'l66;
											} else {
												(v337, v338) = (v228, 0u32);
												break 'b78;
											}
										} else {
											(v337, v338) = (v228, 0u32);
											break 'b78;
										}
									} else {
										(v337, v338) = (v228, 0u32);
										break 'b78;
									}
								}
								'l78: loop {
									'b87: {
										v339 = any(&v337);
										if v339 {
											v352 = clt_r(splat(v338 as u32), v209);
											v353 = and_r(v337, v352);
											v354 = any(&v353);
											if v354 {
												v357 = v338.wrapping_mul(200u32);
												v359 = add_r(add_r(v218, splat(v357 as u32)), splat(0u32 as u32));
												v361 = add64(splat64(a1 as u64), cat_w(v359, R([vdupq_n_u32(0); 2])));
												v362 = lda_u64(v28, v353);
												v363 = { let c0: R<2> = splat(v338 as u32); if25da36de4a0c65b(cx, fp.wrapping_add(17408), v353[0], v353[1], v362[0], v362[1], v362[2], v362[3], c0[0], c0[1]) };
												{ let i = words2(v359); stj_u32(v353, v363, |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
												v365 = bic_r(v353, v227);
												v366 = any(&v365);
												if v366 {
													v369 = v338.wrapping_add(1u32);
													(v337, v338) = (v365, v369);
													continue 'l78;
												} else {
													break 'b87;
												}
											} else {
												break 'b87;
											}
										} else {
											break 'b87;
										}
									}
									v341 = add_r(v214, splat(12u32 as u32));
									stg_u32_o((0u64.wrapping_add((a1 as u64))) as *mut u8, v341, 1, v228, v209);
									{ let c0: R<2> = add_r(v214, splat(32u32 as u32)); i0742a80cc31d8fe5(cx, fp.wrapping_add(17408), v228[0], v228[1], a1, c0[0], c0[1], v216[0], v216[1], v31[0], v31[1], 8u32) };
									{ let c0: R<2> = add_r(v214, splat(40u32 as u32)); i0742a80cc31d8fe5(cx, fp.wrapping_add(17408), v228[0], v228[1], a1, c0[0], c0[1], v218[0], v218[1], v209[0], v209[1], 8u32) };
									v349 = bsl_r(v228, v214, v226);
									v198 = v349;
									break 'b13;
								}
							}
						}
					}
				}
			} else {
				v198 = v226;
				break 'b13;
			}
		} else {
			v198 = v51;
			break 'b13;
		}
	}
	return v198;
}

/// `clif_tape_start`, called.
pub(super) unsafe extern "C" fn ia0de7d2cbb56467d(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0: u64, a1: u64, a2: u64, a3: u32) -> u32 {
	let k = R([k_0, k_1]);
	let mut v0: R<2>;
	let mut v13: u32;
	let mut v16: u32;
	let mut v20: u32;
	let mut v18: u32;
	'b3: {
		v0 = k;
		v13 = (((a1.wrapping_add((((12u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
		if ((v13 == 17u32)) {
			v16 = i86de7c62a1e19df2(cx, fp.wrapping_add(1536), v0[0], v0[1], a0, a1, a2, a3);
			v20 = v16;
			break 'b3;
		} else {
			v18 = i45f968dd1e14ac9b(cx, fp.wrapping_add(1536), v0[0], v0[1], a0, a1, a2, a3);
			v20 = v18;
			break 'b3;
		}
	}
	return v20;
}

