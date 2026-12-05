//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use rerail_ukl_lanes::x86::avx2::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::x86::avx2_w8::*;
use super::shared::*;

/// `ch_lower`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ibf02fcff4e9b8943(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: R<1>, a3: R<1>, a4: R<1>, a5: u64, a6: R<1>, a7: bool) -> R<1> {
	let mut v24: R<1>;
	let mut v34: R<1>;
	let mut v36: u32;
	let mut v38: i64;
	let mut v58: u32;
	let mut v60: u32;
	let mut v61: R<1>;
	let mut v63: R<1>;
	let mut v64: R<1>;
	let mut v65: R<1>;
	let mut v66: bool;
	let mut v68: R<1>;
	let mut v69: R<2>;
	let mut v71: R<2>;
	let mut v73: R<2>;
	let mut v74: R<1>;
	let mut v77: R<2>;
	let mut v78: R<1>;
	let mut v81: R<2>;
	let mut v82: R<1>;
	let mut v84: u32;
	let mut v85: i64;
	let mut v87: u32;
	let mut v88: i64;
	let mut v90: u32;
	let mut v91: i64;
	let mut v92: R<2>;
	let mut v93: R<1>;
	let mut v99: R<1>;
	let mut v100: R<2>;
	let mut v101: R<2>;
	let mut v102: R<1>;
	let mut v103: R<1>;
	let mut v104: R<1>;
	let mut v105: R<1>;
	let mut v106: R<1>;
	let mut v97: R<1>;
	let mut v107: bool;
	let mut v184: R<1>;
	let mut v186: R<1>;
	let mut v187: R<1>;
	let mut v188: bool;
	let mut v109: R<1>;
	let mut v110: R<1>;
	let mut v111: R<1>;
	let mut v112: R<1>;
	let mut v191: R<1>;
	let mut v192: R<1>;
	let mut v193: R<2>;
	let mut v195: R<2>;
	let mut v197: R<2>;
	let mut v198: R<2>;
	let mut v199: R<1>;
	let mut v200: R<1>;
	let mut v203: R<2>;
	let mut v204: R<2>;
	let mut v205: R<1>;
	let mut v206: R<1>;
	let mut v207: R<1>;
	let mut v210: R<2>;
	let mut v211: R<1>;
	let mut v213: R<1>;
	let mut v214: R<1>;
	let mut v216: R<1>;
	let mut v217: R<1>;
	let mut v220: R<1>;
	let mut v221: R<1>;
	let mut v222: R<1>;
	let mut v223: R<1>;
	let mut v224: R<1>;
	let mut v226: R<1>;
	let mut v227: R<1>;
	let mut v228: bool;
	let mut v113: R<1>;
	let mut v116: R<1>;
	let mut v117: i64;
	let mut v118: R<1>;
	let mut v119: R<1>;
	let mut v121: R<2>;
	let mut v124: R<1>;
	let mut v126: R<2>;
	let mut v129: R<1>;
	let mut v131: R<2>;
	let mut v132: R<1>;
	let mut v134: R<1>;
	let mut v136: R<2>;
	let mut v137: R<1>;
	let mut v139: R<1>;
	let mut v143: R<1>;
	let mut v145: R<2>;
	let mut v146: R<1>;
	let mut v147: R<1>;
	let mut v148: R<1>;
	let mut v149: R<1>;
	let mut v153: R<1>;
	let mut v155: R<2>;
	let mut v156: R<1>;
	let mut v160: R<1>;
	let mut v162: R<2>;
	let mut v164: R<1>;
	let mut v168: R<1>;
	let mut v172: R<1>;
	let mut v176: R<1>;
	let mut v181: R<1>;
	let mut v182: bool;
	let mut v231: R<1>;
	let mut v235: R<1>;
	let mut v239: R<1>;
	let mut v243: R<1>;
	let mut v247: R<1>;
	let mut v251: R<1>;
	let mut v255: R<1>;
	let mut v259: R<1>;
	let mut v272: R<1>;
	let mut v273: u32;
	let mut v274: R<1>;
	let mut v275: R<1>;
	let mut v276: R<1>;
	let mut v265: R<1>;
	let mut v266: R<1>;
	let mut v267: R<1>;
	let mut v268: R<1>;
	let mut v277: bool;
	let mut v269: R<1>;
	let mut v270: bool;
	let mut v286: R<1>;
	let mut v287: R<1>;
	let mut v288: bool;
	let mut v279: R<1>;
	let mut v280: R<1>;
	let mut v281: R<1>;
	let mut v415: R<1>;
	let mut v416: u32;
	let mut v417: R<2>;
	let mut v418: R<1>;
	let mut v419: R<1>;
	let mut v420: R<1>;
	let mut v421: R<1>;
	let mut v422: R<1>;
	let mut v423: R<1>;
	let mut v292: R<1>;
	let mut v294: R<1>;
	let mut v295: R<1>;
	let mut v296: R<1>;
	let mut v297: R<1>;
	let mut v298: R<1>;
	let mut v299: bool;
	let mut v282: R<1>;
	let mut v283: bool;
	let mut v424: bool;
	let mut v302: R<2>;
	let mut v303: R<2>;
	let mut v304: R<1>;
	let mut v306: u32;
	let mut v307: u32;
	let mut v308: R<1>;
	let mut v310: R<2>;
	let mut v313: R<1>;
	let mut v314: R<1>;
	let mut v315: R<1>;
	let mut v316: bool;
	let mut v319: R<1>;
	let mut v320: R<1>;
	let mut v321: R<1>;
	let mut v401: R<1>;
	let mut v408: R<1>;
	let mut v410: R<1>;
	let mut v433: R<1>;
	let mut v434: R<1>;
	let mut v435: bool;
	let mut v426: R<1>;
	let mut v427: R<1>;
	let mut v428: R<1>;
	let mut v325: R<2>;
	let mut v326: R<1>;
	let mut v328: R<1>;
	let mut v329: R<1>;
	let mut v330: R<1>;
	let mut v331: R<1>;
	let mut v334: R<1>;
	let mut v337: R<1>;
	let mut v338: R<1>;
	let mut v339: bool;
	let mut v342: R<1>;
	let mut v343: R<1>;
	let mut v322: R<1>;
	let mut v323: bool;
	let mut v438: bool;
	let mut v429: R<1>;
	let mut v430: bool;
	let mut v360: R<1>;
	let mut v345: R<1>;
	let mut v346: R<1>;
	let mut v347: R<1>;
	let mut v348: R<1>;
	let mut v349: R<1>;
	let mut v351: R<1>;
	let mut v352: R<1>;
	let mut v353: R<1>;
	let mut v354: R<1>;
	let mut v355: R<1>;
	let mut v356: bool;
	let mut v398: u32;
	let mut v442: R<1>;
	let mut v445: R<1>;
	let mut v1265: R<1>;
	let mut v1266: bool;
	let mut v363: R<1>;
	let mut v366: R<1>;
	let mut v367: R<1>;
	let mut v370: R<1>;
	let mut v373: u32;
	let mut v374: R<1>;
	let mut v379: u32;
	let mut v380: R<1>;
	let mut v382: R<2>;
	let mut v383: R<2>;
	let mut v387: u32;
	let mut v388: R<1>;
	let mut v390: R<2>;
	let mut v391: R<2>;
	let mut v446: R<1>;
	let mut v447: R<1>;
	let mut v448: R<1>;
	let mut v449: R<1>;
	let mut v450: bool;
	let mut v1270: R<1>;
	let mut v1276: R<1>;
	let mut v1282: R<1>;
	let mut v1288: R<1>;
	let mut v1294: R<1>;
	let mut v1300: R<1>;
	let mut v1306: R<1>;
	let mut v1312: R<1>;
	let mut v1316: R<1>;
	let mut v1318: R<1>;
	let mut v1319: R<1>;
	let mut v1322: R<1>;
	let mut v1323: R<1>;
	let mut v452: bool;
	let mut v455: R<1>;
	let mut v1324: R<1>;
	let mut v1325: bool;
	let mut v492: R<1>;
	let mut v490: R<1>;
	let mut v459: R<2>;
	let mut v460: R<1>;
	let mut v461: R<2>;
	let mut v462: R<1>;
	let mut v463: R<2>;
	let mut v465: R<2>;
	let mut v467: R<2>;
	let mut v469: R<1>;
	let mut v472: R<2>;
	let mut v473: R<1>;
	let mut v476: R<2>;
	let mut v477: R<1>;
	let mut v480: R<2>;
	let mut v481: R<2>;
	let mut v482: R<1>;
	let mut v484: R<1>;
	let mut v485: R<1>;
	let mut v486: bool;
	let mut v1328: R<1>;
	let mut v1334: R<1>;
	let mut v1340: R<1>;
	let mut v1346: R<1>;
	let mut v1352: R<1>;
	let mut v1358: R<1>;
	let mut v1364: R<1>;
	let mut v1370: R<1>;
	let mut v1371: u32;
	let mut v1372: R<1>;
	let mut v1373: R<1>;
	let mut v1374: R<1>;
	let mut v493: R<1>;
	let mut v495: R<1>;
	let mut v496: u32;
	let mut v497: R<1>;
	let mut v649: R<2>;
	let mut v651: R<1>;
	let mut v653: R<1>;
	let mut v654: R<1>;
	let mut v655: R<1>;
	let mut v656: R<1>;
	let mut v657: R<1>;
	let mut v658: R<1>;
	let mut v659: R<1>;
	let mut v662: R<1>;
	let mut v663: R<1>;
	let mut v664: R<1>;
	let mut v665: R<1>;
	let mut v1375: bool;
	let mut v498: bool;
	let mut v666: R<1>;
	let mut v667: R<1>;
	let mut v668: bool;
	let mut v1384: R<1>;
	let mut v1385: R<1>;
	let mut v1386: bool;
	let mut v1377: R<1>;
	let mut v1378: R<1>;
	let mut v1379: R<1>;
	let mut v504: R<1>;
	let mut v508: R<1>;
	let mut v509: R<1>;
	let mut v510: bool;
	let mut v500: R<1>;
	let mut v672: R<1>;
	let mut v673: R<1>;
	let mut v674: R<1>;
	let mut v675: R<1>;
	let mut v676: R<1>;
	let mut v677: R<1>;
	let mut v1390: R<1>;
	let mut v1392: R<1>;
	let mut v1393: R<1>;
	let mut v1394: R<1>;
	let mut v1395: R<1>;
	let mut v1396: R<1>;
	let mut v1397: bool;
	let mut v1380: R<1>;
	let mut v1381: bool;
	let mut v513: u64;
	let mut v516: R<1>;
	let mut v517: R<1>;
	let mut v518: R<1>;
	let mut v519: bool;
	let mut v501: R<1>;
	let mut v502: R<1>;
	let mut v537: R<1>;
	let mut v538: u32;
	let mut v539: R<1>;
	let mut v682: R<1>;
	let mut v685: R<1>;
	let mut v678: R<1>;
	let mut v679: bool;
	let mut v1400: R<2>;
	let mut v1401: R<2>;
	let mut v1402: R<1>;
	let mut v1403: R<1>;
	let mut v1405: R<1>;
	let mut v1407: R<1>;
	let mut v1408: R<1>;
	let mut v1409: R<1>;
	let mut v1410: bool;
	let mut v1413: R<1>;
	let mut v1414: R<1>;
	let mut v1415: R<1>;
	let mut v1494: R<1>;
	let mut v1498: R<1>;
	let mut v1500: R<1>;
	let mut v522: R<1>;
	let mut v523: R<1>;
	let mut v524: R<1>;
	let mut v527: R<1>;
	let mut v540: bool;
	let mut v686: R<1>;
	let mut v687: R<1>;
	let mut v689: R<1>;
	let mut v690: R<1>;
	let mut v691: R<1>;
	let mut v692: R<1>;
	let mut v694: R<1>;
	let mut v695: R<1>;
	let mut v698: R<1>;
	let mut v700: R<1>;
	let mut v701: u32;
	let mut v702: R<1>;
	let mut v703: R<1>;
	let mut v704: R<1>;
	let mut v705: R<1>;
	let mut v706: R<1>;
	let mut v1262: u32;
	let mut v1419: R<2>;
	let mut v1420: R<1>;
	let mut v1422: R<1>;
	let mut v1423: R<1>;
	let mut v1424: R<1>;
	let mut v1425: R<1>;
	let mut v1426: R<1>;
	let mut v1427: R<1>;
	let mut v1430: R<1>;
	let mut v1433: R<1>;
	let mut v1434: R<1>;
	let mut v1437: R<1>;
	let mut v1438: R<1>;
	let mut v1439: R<1>;
	let mut v1440: R<1>;
	let mut v1416: R<1>;
	let mut v1417: bool;
	let mut v528: R<1>;
	let mut v529: R<1>;
	let mut v530: R<1>;
	let mut v531: R<1>;
	let mut v532: bool;
	let mut v551: R<1>;
	let mut v554: R<1>;
	let mut v555: R<1>;
	let mut v556: bool;
	let mut v542: R<1>;
	let mut v707: bool;
	let mut v1442: R<1>;
	let mut v1443: R<1>;
	let mut v1444: R<1>;
	let mut v1445: R<1>;
	let mut v1446: R<1>;
	let mut v1448: R<1>;
	let mut v1449: R<1>;
	let mut v1450: R<1>;
	let mut v1451: R<1>;
	let mut v1452: R<1>;
	let mut v1453: bool;
	let mut v1489: u32;
	let mut v534: u32;
	let mut v559: u64;
	let mut v563: R<1>;
	let mut v564: R<1>;
	let mut v565: R<1>;
	let mut v566: R<1>;
	let mut v567: bool;
	let mut v544: R<1>;
	let mut v547: R<1>;
	let mut v548: R<1>;
	let mut v549: bool;
	let mut v718: R<1>;
	let mut v719: R<1>;
	let mut v720: bool;
	let mut v709: R<1>;
	let mut v710: R<1>;
	let mut v711: R<1>;
	let mut v712: R<1>;
	let mut v713: R<1>;
	let mut v1457: R<1>;
	let mut v1459: R<1>;
	let mut v1465: R<1>;
	let mut v1471: R<1>;
	let mut v1473: R<2>;
	let mut v1474: R<2>;
	let mut v1479: R<1>;
	let mut v1481: R<2>;
	let mut v1482: R<2>;
	let mut v570: u32;
	let mut v573: R<1>;
	let mut v574: R<1>;
	let mut v577: R<2>;
	let mut v578: R<1>;
	let mut v580: R<1>;
	let mut v583: R<1>;
	let mut v584: R<1>;
	let mut v585: bool;
	let mut v723: R<2>;
	let mut v725: R<1>;
	let mut v727: R<1>;
	let mut v728: R<1>;
	let mut v729: R<1>;
	let mut v730: R<1>;
	let mut v731: R<1>;
	let mut v732: bool;
	let mut v714: R<1>;
	let mut v715: bool;
	let mut v588: R<1>;
	let mut v591: R<1>;
	let mut v592: u32;
	let mut v593: R<1>;
	let mut v735: R<2>;
	let mut v736: R<2>;
	let mut v737: R<1>;
	let mut v739: R<1>;
	let mut v740: R<1>;
	let mut v741: R<1>;
	let mut v742: R<1>;
	let mut v743: R<1>;
	let mut v744: bool;
	let mut v747: R<1>;
	let mut v748: R<1>;
	let mut v749: R<1>;
	let mut v750: R<1>;
	let mut v778: R<1>;
	let mut v779: R<1>;
	let mut v780: bool;
	let mut v594: bool;
	let mut v754: R<1>;
	let mut v755: R<1>;
	let mut v756: R<1>;
	let mut v757: bool;
	let mut v751: R<1>;
	let mut v752: bool;
	let mut v783: R<1>;
	let mut v784: R<1>;
	let mut v787: R<1>;
	let mut v596: bool;
	let mut v760: R<2>;
	let mut v761: R<1>;
	let mut v763: R<1>;
	let mut v766: R<1>;
	let mut v775: u32;
	let mut v788: R<1>;
	let mut v789: bool;
	let mut v600: R<1>;
	let mut v603: R<1>;
	let mut v767: R<1>;
	let mut v768: R<1>;
	let mut v769: R<1>;
	let mut v771: R<1>;
	let mut v772: R<1>;
	let mut v773: R<1>;
	let mut v798: R<1>;
	let mut v799: u32;
	let mut v800: R<1>;
	let mut v793: R<1>;
	let mut v794: R<1>;
	let mut v795: R<1>;
	let mut v796: R<1>;
	let mut v604: R<1>;
	let mut v605: R<1>;
	let mut v606: bool;
	let mut v801: bool;
	let mut v608: R<1>;
	let mut v611: R<1>;
	let mut v612: R<1>;
	let mut v613: R<1>;
	let mut v614: R<1>;
	let mut v615: R<1>;
	let mut v616: R<1>;
	let mut v617: bool;
	let mut v822: bool;
	let mut v803: R<1>;
	let mut v861: R<1>;
	let mut v862: R<1>;
	let mut v863: R<1>;
	let mut v866: R<1>;
	let mut v867: R<1>;
	let mut v868: R<1>;
	let mut v869: R<1>;
	let mut v870: R<1>;
	let mut v871: R<1>;
	let mut v872: R<1>;
	let mut v874: R<1>;
	let mut v876: R<1>;
	let mut v877: R<1>;
	let mut v879: R<1>;
	let mut v880: R<1>;
	let mut v881: bool;
	let mut v884: R<1>;
	let mut v885: R<1>;
	let mut v886: R<1>;
	let mut v887: R<1>;
	let mut v888: R<1>;
	let mut v620: R<1>;
	let mut v621: R<1>;
	let mut v624: R<2>;
	let mut v627: R<2>;
	let mut v826: R<1>;
	let mut v829: R<1>;
	let mut v804: R<1>;
	let mut v806: R<1>;
	let mut v807: R<1>;
	let mut v808: R<1>;
	let mut v809: R<1>;
	let mut v810: R<1>;
	let mut v811: R<1>;
	let mut v813: R<1>;
	let mut v814: R<1>;
	let mut v815: R<1>;
	let mut v816: R<1>;
	let mut v817: R<1>;
	let mut v818: R<1>;
	let mut v819: R<1>;
	let mut v820: R<1>;
	let mut v893: R<1>;
	let mut v896: R<1>;
	let mut v897: R<1>;
	let mut v898: R<1>;
	let mut v899: bool;
	let mut v889: R<1>;
	let mut v890: R<1>;
	let mut v891: bool;
	let mut v628: R<2>;
	let mut v633: R<1>;
	let mut v635: R<1>;
	let mut v637: R<1>;
	let mut v640: R<1>;
	let mut v641: R<1>;
	let mut v642: R<1>;
	let mut v643: R<1>;
	let mut v644: bool;
	let mut v830: R<1>;
	let mut v831: R<1>;
	let mut v832: bool;
	let mut v902: R<1>;
	let mut v903: R<1>;
	let mut v904: bool;
	let mut v907: R<1>;
	let mut v937: R<1>;
	let mut v940: R<1>;
	let mut v941: R<1>;
	let mut v942: bool;
	let mut v646: u32;
	let mut v838: u64;
	let mut v839: u32;
	let mut v841: bool;
	let mut v921: R<1>;
	let mut v922: R<1>;
	let mut v923: R<1>;
	let mut v924: bool;
	let mut v927: R<1>;
	let mut v910: R<1>;
	let mut v911: R<1>;
	let mut v912: R<1>;
	let mut v913: R<1>;
	let mut v916: R<1>;
	let mut v917: R<1>;
	let mut v919: R<1>;
	let mut v946: R<1>;
	let mut v947: R<1>;
	let mut v948: bool;
	let mut v951: R<1>;
	let mut v952: R<1>;
	let mut v844: u32;
	let mut v847: R<1>;
	let mut v850: R<1>;
	let mut v930: R<1>;
	let mut v931: R<1>;
	let mut v934: R<1>;
	let mut v928: R<1>;
	let mut v1004: R<1>;
	let mut v1005: R<1>;
	let mut v1007: R<1>;
	let mut v1008: R<1>;
	let mut v1010: R<1>;
	let mut v1011: R<1>;
	let mut v1015: R<1>;
	let mut v1018: R<1>;
	let mut v954: R<1>;
	let mut v960: R<1>;
	let mut v962: R<2>;
	let mut v967: R<1>;
	let mut v973: R<1>;
	let mut v975: R<2>;
	let mut v977: R<1>;
	let mut v983: R<1>;
	let mut v985: R<2>;
	let mut v986: R<2>;
	let mut v991: R<1>;
	let mut v993: R<2>;
	let mut v998: R<1>;
	let mut v1117: R<1>;
	let mut v1118: u32;
	let mut v1119: R<1>;
	let mut v851: R<1>;
	let mut v852: R<1>;
	let mut v853: R<1>;
	let mut v854: R<1>;
	let mut v855: bool;
	let mut v935: R<1>;
	let mut v1020: R<1>;
	let mut v1021: R<1>;
	let mut v1022: bool;
	let mut v1120: bool;
	let mut v857: u32;
	let mut v1024: R<2>;
	let mut v1026: R<1>;
	let mut v1027: R<1>;
	let mut v1028: R<1>;
	let mut v1029: R<1>;
	let mut v1030: bool;
	let mut v1033: R<1>;
	let mut v1139: R<1>;
	let mut v1140: R<1>;
	let mut v1141: bool;
	let mut v1122: R<1>;
	let mut v1040: R<2>;
	let mut v1041: R<2>;
	let mut v1042: R<1>;
	let mut v1044: R<1>;
	let mut v1047: R<1>;
	let mut v1035: R<1>;
	let mut v1036: R<1>;
	let mut v1037: R<1>;
	let mut v1038: bool;
	let mut v1144: R<2>;
	let mut v1146: R<1>;
	let mut v1147: R<2>;
	let mut v1148: R<2>;
	let mut v1149: R<1>;
	let mut v1150: R<1>;
	let mut v1152: R<1>;
	let mut v1154: R<1>;
	let mut v1156: R<2>;
	let mut v1159: R<1>;
	let mut v1160: R<1>;
	let mut v1161: bool;
	let mut v1125: R<1>;
	let mut v1132: R<1>;
	let mut v1134: R<1>;
	let mut v1135: R<1>;
	let mut v1136: R<1>;
	let mut v1048: R<1>;
	let mut v1049: R<1>;
	let mut v1050: bool;
	let mut v1099: R<1>;
	let mut v1102: R<1>;
	let mut v1164: R<2>;
	let mut v1165: R<1>;
	let mut v1166: R<1>;
	let mut v1169: R<1>;
	let mut v1170: R<1>;
	let mut v1171: R<1>;
	let mut v1172: R<1>;
	let mut v1175: R<1>;
	let mut v1177: R<2>;
	let mut v1178: R<1>;
	let mut v1179: R<1>;
	let mut v1180: bool;
	let mut v1183: R<1>;
	let mut v1184: R<1>;
	let mut v1052: R<2>;
	let mut v1053: R<2>;
	let mut v1054: R<1>;
	let mut v1056: R<1>;
	let mut v1057: R<1>;
	let mut v1058: bool;
	let mut v1107: R<1>;
	let mut v1108: R<1>;
	let mut v1109: R<1>;
	let mut v1110: R<1>;
	let mut v1111: R<1>;
	let mut v1112: R<1>;
	let mut v1113: R<1>;
	let mut v1223: R<1>;
	let mut v1224: R<1>;
	let mut v1225: R<1>;
	let mut v1226: R<1>;
	let mut v1227: R<1>;
	let mut v1228: R<1>;
	let mut v1229: bool;
	let mut v1185: R<1>;
	let mut v1187: R<1>;
	let mut v1190: R<1>;
	let mut v1191: R<1>;
	let mut v1194: R<1>;
	let mut v1198: R<1>;
	let mut v1204: R<1>;
	let mut v1206: R<2>;
	let mut v1207: R<2>;
	let mut v1212: R<1>;
	let mut v1214: R<2>;
	let mut v1215: R<2>;
	let mut v1220: R<1>;
	let mut v1221: bool;
	let mut v1063: R<1>;
	let mut v1066: R<1>;
	let mut v1068: R<1>;
	let mut v1069: R<1>;
	let mut v1070: R<1>;
	let mut v1071: R<1>;
	let mut v1072: bool;
	let mut v1233: R<1>;
	let mut v1236: R<1>;
	let mut v1237: R<1>;
	let mut v1238: R<1>;
	let mut v1239: bool;
	let mut v1259: u32;
	let mut v1076: R<1>;
	let mut v1078: R<1>;
	let mut v1079: R<1>;
	let mut v1081: R<1>;
	let mut v1082: R<1>;
	let mut v1084: R<1>;
	let mut v1085: R<1>;
	let mut v1090: R<1>;
	let mut v1093: R<1>;
	let mut v1242: R<1>;
	let mut v1245: R<1>;
	let mut v1094: R<1>;
	let mut v1095: R<1>;
	let mut v1096: R<1>;
	let mut v1246: bool;
	let mut v1249: R<1>;
	let mut v1250: R<1>;
	let mut v1253: R<1>;
	let mut v1256: R<1>;
	'b4: {
		v24 = k;
		v34 = R([vdupq_n_u32(0); 1]);
		v36 = 0u32;
		v38 = 0i64;
		v58 = (((a0.wrapping_add(176u64) as u64)) as *const u32).read_unaligned();
		v60 = (((a0.wrapping_add(180u64) as u64)) as *const u32).read_unaligned();
		v61 = i5ce9f7e6eb0f3f87(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v24, a0, a2);
		v63 = ceq_r(v61, splat(4294967295u32 as u32));
		v64 = and_r(v24, v63);
		v65 = bic_r(v24, v64);
		v66 = any(&v65);
		if v66 {
			v68 = i210345fb0079933c(Cx { fp: cx.fp.wrapping_add(30208), ..cx }, v65, a0, v58, a2);
			v69 = fla((cx.fp as u64).wrapping_add(26880), 80);
			ie3c8093c11e2b438(Cx { fp: cx.fp.wrapping_add(30208), ..cx }, v65, a0, v68);
			v71 = fla((cx.fp as u64).wrapping_add(38912), 80);
			cpyb((cx.fp as u64).wrapping_add(26880), (cx.fp as u64).wrapping_add(38912), &v65, 80);
			v73 = i2e31e746c20f5a37(Cx { fp: cx.fp.wrapping_add(30208), ..cx }, v65, v69, a2, splat(0u32 as u32));
			v74 = i210345fb0079933c(Cx { fp: cx.fp.wrapping_add(30208), ..cx }, v65, a0, v58, a2);
			ie3c8093c11e2b438(Cx { fp: cx.fp.wrapping_add(30208), ..cx }, v65, a0, v74);
			cpyb((cx.fp as u64).wrapping_add(26880), (cx.fp as u64).wrapping_add(38912), &v65, 80);
			v77 = i2e31e746c20f5a37(Cx { fp: cx.fp.wrapping_add(30208), ..cx }, v65, v69, a2, splat(1u32 as u32));
			v78 = i210345fb0079933c(Cx { fp: cx.fp.wrapping_add(30208), ..cx }, v65, a0, v58, a2);
			ie3c8093c11e2b438(Cx { fp: cx.fp.wrapping_add(30208), ..cx }, v65, a0, v78);
			cpyb((cx.fp as u64).wrapping_add(26880), (cx.fp as u64).wrapping_add(38912), &v65, 80);
			v81 = i2e31e746c20f5a37(Cx { fp: cx.fp.wrapping_add(30208), ..cx }, v65, v69, a2, splat(2u32 as u32));
			v82 = i8622ea261b6b323e(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v65, a0, a1, v73, v77);
			v84 = (((a1.wrapping_add(436u64) as u64)) as *const u32).read_unaligned();
			v85 = (v84 as i64);
			v87 = (((a1.wrapping_add(432u64) as u64)) as *const u32).read_unaligned();
			v88 = (v87 as i64);
			v90 = (((a1.wrapping_add(440u64) as u64)) as *const u32).read_unaligned();
			v91 = (v90 as i64);
			v92 = fla((cx.fp as u64).wrapping_add(12288), 4);
			v93 = ia51ef6a97d253194(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v65, a0, v73, v77, true, (0i64 as i64), (0i64 as i64));
			{ let i = words1(iota(0)); stj_u32(v65, v93, |j| (((cx.fp as u64).wrapping_add(12288)).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
			(v99, v100, v101, v102, v103, v104, v105, v106) = (v65, splat64((0i64 as i64) as u64), splat64((0i64 as i64) as u64), splat(if true { u32::MAX } else { 0 }), splat(0u32 as u32), splat(4294967295u32 as u32), splat(0u32 as u32), splat(4294967295u32 as u32));
			'l3: loop {
				'b9: {
					v107 = any(&v99);
					if v107 {
						v184 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64).wrapping_add(12288)) as *const u32).add(8 * r))));
						v186 = cne_r(v184, splat(4294967295u32 as u32));
						v187 = and_r(v99, v186);
						v188 = any(&v187);
						if v188 {
							v191 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64).wrapping_add(12288)) as *const u32).add(8 * r))));
							v192 = i210345fb0079933c(Cx { fp: cx.fp.wrapping_add(37888), ..cx }, v187, a0, v60, v191);
							v193 = fla((cx.fp as u64).wrapping_add(34560), 80);
							ie3c8093c11e2b438(Cx { fp: cx.fp.wrapping_add(37888), ..cx }, v187, a0, v192);
							v195 = fla((cx.fp as u64).wrapping_add(46592), 80);
							cpyb((cx.fp as u64).wrapping_add(34560), (cx.fp as u64).wrapping_add(46592), &v187, 80);
							v197 = i2e31e746c20f5a37(Cx { fp: cx.fp.wrapping_add(37888), ..cx }, v187, v193, v191, splat(2u32 as u32));
							v198 = bsl_w(v187, v197, v100);
							v199 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64).wrapping_add(12288)) as *const u32).add(8 * r))));
							v200 = i210345fb0079933c(Cx { fp: cx.fp.wrapping_add(37888), ..cx }, v187, a0, v60, v199);
							ie3c8093c11e2b438(Cx { fp: cx.fp.wrapping_add(37888), ..cx }, v187, a0, v200);
							cpyb((cx.fp as u64).wrapping_add(34560), (cx.fp as u64).wrapping_add(46592), &v187, 80);
							v203 = i2e31e746c20f5a37(Cx { fp: cx.fp.wrapping_add(37888), ..cx }, v187, v193, v199, splat(3u32 as u32));
							v204 = bsl_w(v187, v203, v101);
							v205 = bsl_r(v187, splat(if false { u32::MAX } else { 0 }), v102);
							v206 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64).wrapping_add(12288)) as *const u32).add(8 * r))));
							v207 = i210345fb0079933c(Cx { fp: cx.fp.wrapping_add(30208), ..cx }, v187, a0, v60, v206);
							ie3c8093c11e2b438(Cx { fp: cx.fp.wrapping_add(30208), ..cx }, v187, a0, v207);
							cpyb((cx.fp as u64).wrapping_add(26880), (cx.fp as u64).wrapping_add(38912), &v187, 80);
							v210 = i2e31e746c20f5a37(Cx { fp: cx.fp.wrapping_add(30208), ..cx }, v187, v69, v206, splat(4u32 as u32));
							v211 = i947ebbcffbaaa3b0(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v187, a1, v210);
							v213 = ceq_r(v211, R([vdupq_n_u32(0); 1]));
							v214 = and_r(v187, v213);
							v216 = bsl_r(v214, add_r(v103, splat(1u32 as u32)), v103);
							v217 = cgt_r(a3, splat(0u32 as u32));
							v220 = and_r(v217, ceq_r(v216, a3));
							v221 = and_r(v214, v220);
							v222 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64).wrapping_add(12288)) as *const u32).add(8 * r))));
							v223 = bsl_r(v221, v222, v104);
							v224 = bsl_r(v221, v105, v106);
							v226 = bsl_r(v187, add_r(v105, splat(1u32 as u32)), v105);
							v227 = bic_r(v187, v64);
							v228 = any(&v227);
							if v228 {
								v231 = i677d4373ac1876b9(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v227, a0, v73, v77, v205, v198, v204);
								{ let i = words1(iota(0)); stj_u32(v227, v231, |j| (((cx.fp as u64).wrapping_add(12288)).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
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
					v113 = ceq_r(v82, R([vdupq_n_u32(0); 1]));
					v116 = and_r(v113, ceq_r(a3, add_r(v109, splat(1u32 as u32))));
					v117 = ((-1i64 as i32) as i64);
					v118 = i8a90d649625d75b3(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v65, a0, v73, v77, v117, v117);
					v119 = add_r(a4, splat(0u32 as u32));
					v121 = add64(splat64(a1 as u64), cat_w(v119, R([vdupq_n_u32(0); 1])));
					{ let i = words1(v119); stj_u32(v65, (lo::<1, 2>(v73)), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
					v124 = add_r(a4, splat(4u32 as u32));
					v126 = add64(splat64(a1 as u64), cat_w(v124, R([vdupq_n_u32(0); 1])));
					{ let i = words1(v124); stj_u32(v65, (lo::<1, 2>(v77)), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
					v129 = add_r(a4, splat(8u32 as u32));
					v131 = add64(splat64(a1 as u64), cat_w(v129, R([vdupq_n_u32(0); 1])));
					v132 = lo::<1, 2>(v81);
					{ let i = words1(v129); stj_u32(v65, v132, |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
					v134 = add_r(a4, splat(12u32 as u32));
					v136 = add64(splat64(a1 as u64), cat_w(v134, R([vdupq_n_u32(0); 1])));
					v137 = i7251dc723c9cf5c5(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v65, a0, v73);
					{ let i = words1(v134); stj_u32(v65, v137, |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
					v139 = add_r(a4, splat(16u32 as u32));
					{ let i = words1(v139); stj_u32(v65, v110, |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
					v143 = add_r(a4, splat(20u32 as u32));
					v145 = add64(splat64(a1 as u64), cat_w(v143, R([vdupq_n_u32(0); 1])));
					v146 = v82;
					v147 = bic_r(v65, v146);
					v148 = v116;
					v149 = bic_r(v147, v148);
					{ let i = words1(v143); stj_u32(v65, bsl_r(v147, bsl_r(v149, splat(1u32 as u32), splat(2u32 as u32)), splat(0u32 as u32)), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
					v153 = add_r(a4, splat(24u32 as u32));
					v155 = add64(splat64(a1 as u64), cat_w(v153, R([vdupq_n_u32(0); 1])));
					v156 = bic_r(v65, v148);
					{ let i = words1(v153); stj_u32(v65, add_r(v111, bsl_r(v156, splat(0u32 as u32), splat(1u32 as u32))), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
					v160 = add_r(a4, splat(28u32 as u32));
					v162 = add64(splat64(a1 as u64), cat_w(v160, R([vdupq_n_u32(0); 1])));
					{ let i = words1(v160); stj_u32(v65, splat(0u32 as u32), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
					v164 = add_r(a4, splat(32u32 as u32));
					{ let i = words1(v164); stj_u32(v65, v118, |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
					v168 = add_r(a4, splat(36u32 as u32));
					{ let i = words1(v168); stj_u32(v65, a2, |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
					v172 = add_r(a4, splat(40u32 as u32));
					{ let i = words1(v172); stj_u32(v65, a3, |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
					v176 = add_r(a4, splat(44u32 as u32));
					{ let i = words1(v176); stj_u32(v65, splat(0u32 as u32), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
					{ let i = words1(iota(0)); stj_u32(v65, splat(0u32 as u32), |j| (((cx.fp as u64).wrapping_add(12288)).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
					v181 = and_r(v65, v148);
					v182 = any(&v181);
					if v182 {
						v235 = add_r(a4, splat(48u32 as u32));
						{ let i = words1(v235); stj_u32(v181, splat(7u32 as u32), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
						v239 = add_r(a4, splat(52u32 as u32));
						{ let i = words1(v239); stj_u32(v181, v132, |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
						v243 = add_r(a4, splat(56u32 as u32));
						{ let i = words1(v243); stj_u32(v181, v118, |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
						v247 = add_r(a4, splat(60u32 as u32));
						{ let i = words1(v247); stj_u32(v181, splat(511u32 as u32), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
						v251 = add_r(a4, splat(64u32 as u32));
						{ let i = words1(v251); stj_u32(v181, splat(4294967295u32 as u32), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
						v255 = add_r(a4, splat(68u32 as u32));
						{ let i = words1(v255); stj_u32(v181, splat(4294967295u32 as u32), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
						v259 = add_r(a4, splat(72u32 as u32));
						{ let i = words1(v259); stj_u32(v181, splat(0u32 as u32), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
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
											v292 = i1b6da889d5bde4dc(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v287, a0, v73, v77, v117, v117, ((v273 as i64)));
											v294 = ceq_r(v292, splat(4294967295u32 as u32));
											v295 = and_r(v287, v294);
											v296 = bsl_r(v295, splat(8u32 as u32), v274);
											v297 = orr_r(v275, v295);
											v298 = bic_r(v287, v297);
											v299 = any(&v298);
											if v299 {
												'b38: {
													v302 = cat_w(v292, R([vdupq_n_u32(0); 1]));
													v303 = fla((cx.fp as u64).wrapping_add(13824), 8);
													v304 = i625179b0e7735b7f(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v298, splat64(a0 as u64), v73, v302, v303);
													v306 = 20u32.wrapping_add(4u32.wrapping_mul(v273));
													v307 = 4u32.wrapping_mul(v306);
													v308 = add_r(a4, splat(v307 as u32));
													v310 = add64(splat64(a1 as u64), cat_w(v308, R([vdupq_n_u32(0); 1])));
													{ let i = words1(v308); stj_u32(v298, splat(0u32 as u32), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
													v313 = ceq_r(v304, splat(1u32 as u32));
													v314 = and_r(v298, v313);
													v315 = bic_r(v298, v313);
													v316 = any(&v314);
													if v316 {
														v325 = ld64n((cx.fp as u64).wrapping_add(13824) as u64);
														v326 = if123f50f16327a66(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v314, a1, a4, v306, v325);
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
													{ let i = words1(v308); stj_u32(v355, v342, |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
													v373 = 4u32.wrapping_mul(v306.wrapping_add(1u32));
													v374 = add_r(a4, splat(v373 as u32));
													{ let i = words1(v374); stj_u32(v355, v343, |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
													v379 = 4u32.wrapping_mul(v306.wrapping_add(2u32));
													v380 = add_r(a4, splat(v379 as u32));
													v382 = add64(splat64(a1 as u64), cat_w(v380, R([vdupq_n_u32(0); 1])));
													v383 = ld64n((cx.fp as u64).wrapping_add(13824) as u64);
													{ let i = words1(v380); stj_u32(v355, (lo::<1, 2>(v383)), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
													v387 = 4u32.wrapping_mul(v306.wrapping_add(3u32));
													v388 = add_r(a4, splat(v387 as u32));
													v390 = add64(splat64(a1 as u64), cat_w(v388, R([vdupq_n_u32(0); 1])));
													v391 = ld64n((cx.fp as u64).wrapping_add(13824) as u64);
													{ let i = words1(v388); stj_u32(v355, (lo::<1, 2>(shr64(v391, (32u64 as u32) % 64))), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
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
								{ let i = words1(v401); stj_u32(v282, v280, |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
								v408 = bsl_r(v282, add_r(splat(12u32 as u32), add_r(splat(8u32 as u32), mul_r(splat(4u32 as u32), v118))), splat(12u32 as u32));
								{ let i = words1(iota(0)); stj_u32(v282, splat(1u32 as u32), |j| (((cx.fp as u64).wrapping_add(12288)).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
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
																	v522 = i98479558d6b54ba9(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v518, a0, v73, v77, v496);
																	v523 = iea7c948004e7003f(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v518, splat64(a0 as u64), splat64(a1 as u64), a4, v418, v73, v77, v522, v82, v116, v81);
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
													v547 = and_r(v544, ceq_r(v502, R([vdupq_n_u32(0); 1])));
													v548 = and_r(v501, v547);
													v549 = any(&v548);
													if v549 {
														v573 = id076dbaebd5b66ed(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v548, a0, v73, v77, v542);
														v574 = i210345fb0079933c(Cx { fp: cx.fp.wrapping_add(30208), ..cx }, v548, a0, v60, v573);
														ie3c8093c11e2b438(Cx { fp: cx.fp.wrapping_add(30208), ..cx }, v548, a0, v574);
														cpyb((cx.fp as u64).wrapping_add(26880), (cx.fp as u64).wrapping_add(38912), &v548, 80);
														v577 = i2e31e746c20f5a37(Cx { fp: cx.fp.wrapping_add(30208), ..cx }, v548, v69, v573, splat(4u32 as u32));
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
																				v620 = id076dbaebd5b66ed(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v615, a0, v73, v77, v612);
																				v621 = i210345fb0079933c(Cx { fp: cx.fp.wrapping_add(30208), ..cx }, v615, a0, v60, v620);
																				ie3c8093c11e2b438(Cx { fp: cx.fp.wrapping_add(30208), ..cx }, v615, a0, v621);
																				cpyb((cx.fp as u64).wrapping_add(26880), (cx.fp as u64).wrapping_add(38912), &v615, 80);
																				v624 = i2e31e746c20f5a37(Cx { fp: cx.fp.wrapping_add(30208), ..cx }, v615, v69, v620, splat(4u32 as u32));
																				v627 = v624;
																				break 'b156;
																			} else {
																				v627 = splat64(v38 as u64);
																				break 'b156;
																			}
																		}
																		v628 = bsl_w(v616, splat64(v85 as u64), v627);
																		v633 = and_r(v613, eq64(and_r(shrv64(v417, and_r(lo::<1, 2>(cat_w(v611, R([vdupq_n_u32(0); 1]))), splat(63))), splat64(1u64 as u64)), splat64(0u64 as u64)));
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
										v459 = bsl_w(v434, orr_r(v417, shlv64(splat64(1u64 as u64), and_r(lo::<1, 2>(cat_w(v455, R([vdupq_n_u32(0); 1]))), splat(63)))), v417);
										v460 = id076dbaebd5b66ed(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v434, a0, v73, v77, v455);
										v461 = fla((cx.fp as u64).wrapping_add(13824), 8);
										v462 = i210345fb0079933c(Cx { fp: cx.fp.wrapping_add(37888), ..cx }, v434, a0, v60, v460);
										v463 = fla((cx.fp as u64).wrapping_add(34560), 80);
										ie3c8093c11e2b438(Cx { fp: cx.fp.wrapping_add(37888), ..cx }, v434, a0, v462);
										v465 = fla((cx.fp as u64).wrapping_add(46592), 80);
										cpyb((cx.fp as u64).wrapping_add(34560), (cx.fp as u64).wrapping_add(46592), &v434, 80);
										v467 = i2e31e746c20f5a37(Cx { fp: cx.fp.wrapping_add(37888), ..cx }, v434, v463, v460, splat(2u32 as u32));
										{ let i = words1(iota(0)); stj_u64(v434, v467, |j| (((cx.fp as u64).wrapping_add(13824)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
										v469 = i210345fb0079933c(Cx { fp: cx.fp.wrapping_add(37888), ..cx }, v434, a0, v60, v460);
										ie3c8093c11e2b438(Cx { fp: cx.fp.wrapping_add(37888), ..cx }, v434, a0, v469);
										cpyb((cx.fp as u64).wrapping_add(34560), (cx.fp as u64).wrapping_add(46592), &v434, 80);
										v472 = i2e31e746c20f5a37(Cx { fp: cx.fp.wrapping_add(37888), ..cx }, v434, v463, v460, splat(3u32 as u32));
										v473 = i210345fb0079933c(Cx { fp: cx.fp.wrapping_add(30208), ..cx }, v434, a0, v60, v460);
										ie3c8093c11e2b438(Cx { fp: cx.fp.wrapping_add(30208), ..cx }, v434, a0, v473);
										cpyb((cx.fp as u64).wrapping_add(26880), (cx.fp as u64).wrapping_add(38912), &v434, 80);
										v476 = i2e31e746c20f5a37(Cx { fp: cx.fp.wrapping_add(30208), ..cx }, v434, v69, v460, splat(4u32 as u32));
										v477 = i210345fb0079933c(Cx { fp: cx.fp.wrapping_add(30208), ..cx }, v434, a0, v60, v460);
										ie3c8093c11e2b438(Cx { fp: cx.fp.wrapping_add(30208), ..cx }, v434, a0, v477);
										cpyb((cx.fp as u64).wrapping_add(26880), (cx.fp as u64).wrapping_add(38912), &v434, 80);
										v480 = i2e31e746c20f5a37(Cx { fp: cx.fp.wrapping_add(30208), ..cx }, v434, v69, v460, splat(5u32 as u32));
										v481 = ld64n((cx.fp as u64).wrapping_add(13824) as u64);
										v482 = i037a9a5e2debc877(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v434, a0, v73, v77, v481, v472);
										v484 = eq64(v476, splat64(v91 as u64));
										v485 = and_r(v434, v484);
										v486 = any(&v485);
										if v486 {
											v649 = fla((cx.fp as u64).wrapping_add(15104), 4);
											{ let i = words1(iota(0)); stj_u32(v485, v418, |j| (((cx.fp as u64).wrapping_add(15104)).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
											v651 = i0e3509132651cab1(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v485, splat64(a0 as u64), splat64(a1 as u64), a4, v418, v73, v77, v460, v92, v649);
											v653 = cne_r(v651, splat(0u32 as u32));
											v654 = and_r(v485, v653);
											v655 = bsl_r(v654, v651, v420);
											v656 = orr_r(v419, v654);
											v657 = bic_r(v485, v656);
											v658 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64).wrapping_add(15104)) as *const u32).add(8 * r))));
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
																v723 = ld64n((cx.fp as u64).wrapping_add(13824) as u64);
																v725 = i8f5c43e74505b178(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v719, a0, v73, v77, v723, v472, ((v701 as i64)));
																v727 = ceq_r(v725, splat(4294967295u32 as u32));
																v728 = and_r(v719, v727);
																v729 = bsl_r(v728, splat(8u32 as u32), v702);
																v730 = orr_r(v703, v728);
																v731 = bic_r(v719, v730);
																v732 = any(&v731);
																if v732 {
																	v735 = cat_w(v725, R([vdupq_n_u32(0); 1]));
																	v736 = fla((cx.fp as u64).wrapping_add(16640), 8);
																	v737 = i625179b0e7735b7f(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v731, splat64(a0 as u64), v73, v735, v736);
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
																				v760 = ld64n((cx.fp as u64).wrapping_add(16640) as u64);
																				v761 = id62b6102dd2a4b0c(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v756, splat64(a1 as u64), a4, v664, v760);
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
															v783 = ib92bd2f6dbeb89b9(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v779, a1, v480, v482);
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
															v866 = and_r(ceq_r(v685, R([vdupq_n_u32(0); 1])), v711);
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
																	v896 = orr_r(v711, and_r(v893, ceq_r(v116, R([vdupq_n_u32(0); 1]))));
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
																						v930 = i15a1a3dfc78919de(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v923, splat64(a0 as u64), v480);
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
																			v1024 = ld64n((cx.fp as u64).wrapping_add(13824) as u64);
																			v1026 = i58838d48f633cdcb(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v1021, a0, v73, v77, v1024, v472, cat_w(v1018, R([vdupq_n_u32(0); 1])));
																			v1027 = cne_r(v1026, splat(4294967295u32 as u32));
																			v1028 = v1027;
																			v1029 = and_r(v1021, v1028);
																			v1030 = any(&v1029);
																			if v1030 {
																				v1040 = cat_w(v1026, R([vdupq_n_u32(0); 1]));
																				v1041 = fla((cx.fp as u64).wrapping_add(18432), 8);
																				v1042 = i625179b0e7735b7f(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v1029, splat64(a0 as u64), v73, v1040, v1041);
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
																			v1052 = fla((cx.fp as u64).wrapping_add(18432), 8);
																			v1053 = ld64n((cx.fp as u64).wrapping_add(18432) as u64);
																			v1054 = id62b6102dd2a4b0c(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v1049, splat64(a1 as u64), a4, v664, v1053);
																			v1056 = cne_r(v1054, splat(4294967295u32 as u32));
																			v1057 = and_r(v1049, v1056);
																			v1058 = any(&v1057);
																			if v1058 {
																				'b216: {
																					v1063 = add_r(a4, mul_r(splat(4u32 as u32), add_r(v1054, splat(1u32 as u32))));
																					v1066 = ld_u32((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v1057, v1063), 1);
																					v1068 = and_r(R(core::array::from_fn(|r| vshlq_u32(v1066.0[r], vdupq_n_s32(-(((8u32 as u32) % 32) as i32))))), splat(255u32 as u32));
																					v1069 = clt_r(v1068, splat(6u32 as u32));
																					v1070 = v1069;
																					v1071 = and_r(v1057, v1070);
																					v1072 = any(&v1071);
																					if v1072 {
																						v1076 = and_r(R(core::array::from_fn(|r| vshlq_u32(v1066.0[r], vdupq_n_s32(-(((16u32 as u32) % 32) as i32))))), splat(255u32 as u32));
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
																v1107 = orr_r(ceq_r(and_r(v82, ceq_r(v787, splat(6u32 as u32))), R([vdupq_n_u32(0); 1])), v685);
																v1108 = and_r(v1037, v1107);
																v1109 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64).wrapping_add(12288)) as *const u32).add(8 * r))));
																v1110 = bsl_r(v1108, v1109, splat(4294967295u32 as u32));
																v1111 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64).wrapping_add(12288)) as *const u32).add(8 * r))));
																v1112 = bsl_r(v1108, v1111, v1102);
																v1113 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64).wrapping_add(12288)) as *const u32).add(8 * r))));
																{ let i = words1(iota(0)); stj_u32(v1108, add_r(v1113, splat(1u32 as u32)), |j| (((cx.fp as u64).wrapping_add(12288)).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
																(v951, v952) = (v1110, v1112);
																break 'b178;
															} else {
																(v951, v952) = (splat(4294967295u32 as u32), splat(255u32 as u32));
																break 'b178;
															}
														}
														v954 = add_r(a4, mul_r(splat(4u32 as u32), v664));
														{ let i = words1(v954); stj_u32(v890, v885, |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
														v960 = add_r(a4, mul_r(splat(4u32 as u32), add_r(v664, splat(1u32 as u32))));
														v962 = add64(splat64(a1 as u64), cat_w(v960, R([vdupq_n_u32(0); 1])));
														{ let i = words1(v960); stj_u32(v890, (lo::<1, 2>(v480)), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
														v967 = add_r(a4, mul_r(splat(4u32 as u32), add_r(v664, splat(2u32 as u32))));
														{ let i = words1(v967); stj_u32(v890, v482, |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
														v973 = add_r(a4, mul_r(splat(4u32 as u32), add_r(v664, splat(3u32 as u32))));
														v975 = add64(splat64(a1 as u64), cat_w(v973, R([vdupq_n_u32(0); 1])));
														v977 = orr_r(v886, R(core::array::from_fn(|r| vshlq_u32(v698.0[r], vdupq_n_s32((((8u32 as u32) % 32) as i32))))));
														{ let i = words1(v973); stj_u32(v890, orr_r(v977, R(core::array::from_fn(|r| vshlq_u32(v887.0[r], vdupq_n_s32((((16u32 as u32) % 32) as i32)))))), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
														v983 = add_r(a4, mul_r(splat(4u32 as u32), add_r(v664, splat(4u32 as u32))));
														v985 = add64(splat64(a1 as u64), cat_w(v983, R([vdupq_n_u32(0); 1])));
														v986 = ld64n((cx.fp as u64).wrapping_add(13824) as u64);
														{ let i = words1(v983); stj_u32(v890, (lo::<1, 2>(v986)), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
														v991 = add_r(a4, mul_r(splat(4u32 as u32), add_r(v664, splat(5u32 as u32))));
														v993 = add64(splat64(a1 as u64), cat_w(v991, R([vdupq_n_u32(0); 1])));
														{ let i = words1(v991); stj_u32(v890, (lo::<1, 2>(v472)), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
														v998 = add_r(a4, mul_r(splat(4u32 as u32), add_r(v664, splat(6u32 as u32))));
														{ let i = words1(v998); stj_u32(v890, v951, |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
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
																			v1144 = ld64n((cx.fp as u64).wrapping_add(13824) as u64);
																			v1146 = i8f5c43e74505b178(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v1140, a0, v73, v77, v1144, v472, ((v1118 as i64)));
																			v1147 = cat_w(v1146, R([vdupq_n_u32(0); 1]));
																			v1148 = fla((cx.fp as u64).wrapping_add(18432), 8);
																			v1149 = i625179b0e7735b7f(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v1140, splat64(a0 as u64), v73, v1147, v1148);
																			v1150 = add_r(v664, splat(8u32 as u32));
																			v1152 = add_r(v1150, splat(4u32.wrapping_mul(v1118) as u32));
																			v1154 = add_r(a4, mul_r(splat(4u32 as u32), v1152));
																			v1156 = add64(splat64(a1 as u64), cat_w(v1154, R([vdupq_n_u32(0); 1])));
																			{ let i = words1(v1154); stj_u32(v1140, splat(0u32 as u32), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																			v1159 = ceq_r(v1149, splat(1u32 as u32));
																			v1160 = and_r(v1140, v1159);
																			v1161 = any(&v1160);
																			if v1161 {
																				v1164 = ld64n((cx.fp as u64).wrapping_add(18432) as u64);
																				v1165 = id62b6102dd2a4b0c(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v1160, splat64(a1 as u64), a4, v1152, v1164);
																				v1166 = cne_r(v1165, splat(4294967295u32 as u32));
																				v1169 = and_r(v1166, cge_r(v1165, v664));
																				v1170 = and_r(v1160, v1169);
																				v1171 = bic_r(v1160, v1169);
																				v1172 = bsl_r(v1170, splat(3u32 as u32), v1149);
																				v1175 = add_r(a4, mul_r(splat(4u32 as u32), add_r(v1165, splat(1u32 as u32))));
																				v1177 = add64(splat64(a1 as u64), cat_w(v1175, R([vdupq_n_u32(0); 1])));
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
																							v1253 = orr_r(v952, R(core::array::from_fn(|r| vshlq_u32(bsl_r(v1250, v787, splat(254u32 as u32)).0[r], vdupq_n_s32((((8u32 as u32) % 32) as i32))))));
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
																		{ let i = words1(v1154); stj_u32(v1140, v1183, |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																		v1198 = add_r(a4, mul_r(splat(4u32 as u32), add_r(v1152, splat(1u32 as u32))));
																		{ let i = words1(v1198); stj_u32(v1140, v1184, |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																		v1204 = add_r(a4, mul_r(splat(4u32 as u32), add_r(v1152, splat(2u32 as u32))));
																		v1206 = add64(splat64(a1 as u64), cat_w(v1204, R([vdupq_n_u32(0); 1])));
																		v1207 = ld64n((cx.fp as u64).wrapping_add(18432) as u64);
																		{ let i = words1(v1204); stj_u32(v1140, (lo::<1, 2>(v1207)), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																		v1212 = add_r(a4, mul_r(splat(4u32 as u32), add_r(v1152, splat(3u32 as u32))));
																		v1214 = add64(splat64(a1 as u64), cat_w(v1212, R([vdupq_n_u32(0); 1])));
																		v1215 = ld64n((cx.fp as u64).wrapping_add(18432) as u64);
																		{ let i = words1(v1212); stj_u32(v1140, (lo::<1, 2>(shr64(v1215, (32u64 as u32) % 64))), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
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
															{ let i = words1(v1125); stj_u32(v890, v1122, |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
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
									{ let i = words1(v1270); stj_u32(v1265, splat(8u32 as u32), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
									v1276 = add_r(a4, mul_r(splat(4u32 as u32), add_r(v427, splat(1u32 as u32))));
									{ let i = words1(v1276); stj_u32(v1265, v132, |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
									v1282 = add_r(a4, mul_r(splat(4u32 as u32), add_r(v427, splat(2u32 as u32))));
									{ let i = words1(v1282); stj_u32(v1265, splat(0u32 as u32), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
									v1288 = add_r(a4, mul_r(splat(4u32 as u32), add_r(v427, splat(3u32 as u32))));
									{ let i = words1(v1288); stj_u32(v1265, splat(255u32 as u32), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
									v1294 = add_r(a4, mul_r(splat(4u32 as u32), add_r(v427, splat(4u32 as u32))));
									{ let i = words1(v1294); stj_u32(v1265, splat(4294967295u32 as u32), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
									v1300 = add_r(a4, mul_r(splat(4u32 as u32), add_r(v427, splat(5u32 as u32))));
									{ let i = words1(v1300); stj_u32(v1265, splat(4294967295u32 as u32), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
									v1306 = add_r(a4, mul_r(splat(4u32 as u32), add_r(v427, splat(6u32 as u32))));
									{ let i = words1(v1306); stj_u32(v1265, splat(4294967295u32 as u32), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
									v1312 = add_r(a4, mul_r(splat(4u32 as u32), add_r(v427, splat(7u32 as u32))));
									{ let i = words1(v1312); stj_u32(v1265, splat(0u32 as u32), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
									v1316 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64).wrapping_add(12288)) as *const u32).add(8 * r))));
									{ let i = words1(v160); stj_u32(v1265, v1316, |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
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
								{ let i = words1(v1328); stj_u32(v1324, splat(6u32 as u32), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
								v1334 = add_r(a4, mul_r(splat(4u32 as u32), add_r(v427, splat(1u32 as u32))));
								{ let i = words1(v1334); stj_u32(v1324, v132, |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
								v1340 = add_r(a4, mul_r(splat(4u32 as u32), add_r(v427, splat(2u32 as u32))));
								{ let i = words1(v1340); stj_u32(v1324, v118, |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
								v1346 = add_r(a4, mul_r(splat(4u32 as u32), add_r(v427, splat(3u32 as u32))));
								{ let i = words1(v1346); stj_u32(v1324, splat(255u32 as u32), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
								v1352 = add_r(a4, mul_r(splat(4u32 as u32), add_r(v427, splat(4u32 as u32))));
								{ let i = words1(v1352); stj_u32(v1324, splat(4294967295u32 as u32), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
								v1358 = add_r(a4, mul_r(splat(4u32 as u32), add_r(v427, splat(5u32 as u32))));
								{ let i = words1(v1358); stj_u32(v1324, splat(4294967295u32 as u32), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
								v1364 = add_r(a4, mul_r(splat(4u32 as u32), add_r(v427, splat(6u32 as u32))));
								{ let i = words1(v1364); stj_u32(v1324, splat(4294967295u32 as u32), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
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
													v1390 = i1b6da889d5bde4dc(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v1385, a0, v73, v77, v117, v117, ((v1371 as i64)));
													v1392 = ceq_r(v1390, splat(4294967295u32 as u32));
													v1393 = and_r(v1385, v1392);
													v1394 = bsl_r(v1393, splat(8u32 as u32), v1372);
													v1395 = orr_r(v1373, v1393);
													v1396 = bic_r(v1385, v1395);
													v1397 = any(&v1396);
													if v1397 {
														'b96: {
															v1400 = cat_w(v1390, R([vdupq_n_u32(0); 1]));
															v1401 = fla((cx.fp as u64).wrapping_add(13824), 8);
															v1402 = i625179b0e7735b7f(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v1396, splat64(a0 as u64), v73, v1400, v1401);
															v1403 = add_r(v427, splat(8u32 as u32));
															v1405 = add_r(v1403, splat(4u32.wrapping_mul(v1371) as u32));
															v1407 = ceq_r(v1402, splat(1u32 as u32));
															v1408 = and_r(v1396, v1407);
															v1409 = bic_r(v1396, v1407);
															v1410 = any(&v1408);
															if v1410 {
																v1419 = ld64n((cx.fp as u64).wrapping_add(13824) as u64);
																v1420 = id62b6102dd2a4b0c(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v1408, splat64(a1 as u64), a4, v427, v1419);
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
															{ let i = words1(v1459); stj_u32(v1452, v1437, |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
															v1465 = add_r(a4, mul_r(splat(4u32 as u32), add_r(v1405, splat(1u32 as u32))));
															{ let i = words1(v1465); stj_u32(v1452, v1440, |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
															v1471 = add_r(a4, mul_r(splat(4u32 as u32), add_r(v1405, splat(2u32 as u32))));
															v1473 = add64(splat64(a1 as u64), cat_w(v1471, R([vdupq_n_u32(0); 1])));
															v1474 = ld64n((cx.fp as u64).wrapping_add(13824) as u64);
															{ let i = words1(v1471); stj_u32(v1452, (lo::<1, 2>(v1474)), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
															v1479 = add_r(a4, mul_r(splat(4u32 as u32), add_r(v1405, splat(3u32 as u32))));
															v1481 = add64(splat64(a1 as u64), cat_w(v1479, R([vdupq_n_u32(0); 1])));
															v1482 = ld64n((cx.fp as u64).wrapping_add(13824) as u64);
															{ let i = words1(v1479); stj_u32(v1452, (lo::<1, 2>(shr64(v1482, (32u64 as u32) % 64))), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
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
										{ let i = words1(v1494); stj_u32(v1380, v1378, |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
										v1498 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64).wrapping_add(12288)) as *const u32).add(8 * r))));
										{ let i = words1(v160); stj_u32(v1380, v1498, |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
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

/// `ch_reads_none`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ibf0aac7b214b037d(cx: Cx, k: R<1>, a0: R<2>, a1: R<2>) -> R<1> {
	let mut v2: R<1>;
	let mut v5: u64;
	let mut v7: R<1>;
	let mut v8: R<1>;
	let mut v9: bool;
	let mut v12: R<1>;
	let mut v14: R<1>;
	let mut v15: R<1>;
	let mut v16: R<1>;
	let mut v17: bool;
	let mut v19: R<1>;
	let mut v21: R<1>;
	let mut v24: R<1>;
	let mut v27: R<1>;
	'b5: {
		v2 = k;
		v5 = (l64(a0)[first(&v2) & 7] as u64);
		v7 = eq64(a0, splat64(v5 as u64));
		v8 = bic_r(v2, v7);
		v9 = any(&v8);
		if v9 {
			v12 = lda_u32(add64(a0, splat64(436u64 as u64)), v2);
			v14 = eq64(a1, cat_w(v12, R([vdupq_n_u32(0); 1])));
			v15 = v14;
			v16 = bic_r(v2, v15);
			v17 = any(&v16);
			if v17 {
				v24 = lda_u32(add64(a0, splat64(440u64 as u64)), v16);
				v27 = bsl_r(v16, eq64(a1, cat_w(v24, R([vdupq_n_u32(0); 1]))), v14);
				v21 = v27;
				break 'b5;
			} else {
				v21 = v14;
				break 'b5;
			}
		} else {
			v19 = i947ebbcffbaaa3b0(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v2, v5, a1);
			v21 = v19;
			break 'b5;
		}
	}
	return v21;
}

/// `enc_form`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ibf1386fd0f2e818b(cx: Cx, k: R<1>, a0: R<1>, a1: R<2>, a2: R<2>) -> R<2> {
	let mut v2: R<1>;
	let mut v12: R<1>;
	let mut v13: R<1>;
	let mut v14: R<1>;
	let mut v15: bool;
	let mut v18: R<1>;
	let mut v19: R<1>;
	let mut v20: R<2>;
	let mut v21: R<2>;
	let mut v22: R<1>;
	let mut v23: R<1>;
	let mut v24: bool;
	let mut v27: R<2>;
	let mut v30: R<1>;
	let mut v31: R<1>;
	let mut v32: R<2>;
	let mut v33: R<2>;
	let mut v34: R<1>;
	let mut v35: R<1>;
	let mut v36: bool;
	let mut v40: R<1>;
	let mut v41: R<1>;
	let mut v42: R<2>;
	let mut v46: R<2>;
	let mut v47: R<1>;
	let mut v48: R<1>;
	let mut v50: R<1>;
	let mut v51: R<1>;
	let mut v52: R<2>;
	let mut v57: R<2>;
	let mut v58: R<1>;
	let mut v59: R<1>;
	let mut v62: R<2>;
	'b5: {
		v2 = k;
		v12 = ceq_r(a0, splat(0u32 as u32));
		v13 = and_r(v2, v12);
		v14 = bic_r(v2, v13);
		v15 = any(&v14);
		if v15 {
			v18 = ceq_r(a0, splat(1u32 as u32));
			v19 = and_r(v14, v18);
			v20 = sar64(a1, ((18i64 as i64) as u32) % 64);
			v21 = bsl_w(v19, v20, a1);
			v22 = orr_r(v13, v19);
			v23 = bic_r(v14, v22);
			v24 = any(&v23);
			if v24 {
				v30 = ceq_r(a0, splat(2u32 as u32));
				v31 = and_r(v23, v30);
				v32 = and_r(a1, splat64((262143i64 as i64) as u64));
				v33 = bsl_w(v31, v32, v21);
				v34 = orr_r(v22, v31);
				v35 = bic_r(v23, v34);
				v36 = any(&v35);
				if v36 {
					v40 = ceq_r(a0, splat(3u32 as u32));
					v41 = and_r(v35, v40);
					v42 = a1;
					v46 = bsl_w(v41, sub64(v42, a2), v33);
					v47 = orr_r(v34, v41);
					v48 = bic_r(v35, v47);
					v50 = ceq_r(a0, splat(4u32 as u32));
					v51 = and_r(v48, v50);
					v52 = v20;
					v57 = bsl_w(v51, sub64(v52, sar64(a2, ((18i64 as i64) as u32) % 64)), v46);
					v58 = orr_r(v47, v51);
					v59 = bic_r(v48, v58);
					v62 = bsl_w(v59, sub64(v32, and_r(a2, splat64((262143i64 as i64) as u64))), v57);
					v27 = v62;
					break 'b5;
				} else {
					v27 = v33;
					break 'b5;
				}
			} else {
				v27 = v21;
				break 'b5;
			}
		} else {
			v27 = a1;
			break 'b5;
		}
	}
	return v27;
}

/// `layer_end`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ibf4dfd6669d5545f(cx: Cx, k: R<1>, a0: u64) -> u32 {
	let mut v6: R<1>;
	let mut v10: u64;
	let mut v12: u64;
	let mut v14: u32;
	let mut v20: u64;
	let mut v21: u64;
	let mut v17: u32;
	let mut v34: u32;
	let mut v26: u32;
	let mut v27: u64;
	let mut v31: u32;
	let mut v32: u32;
	'b6: {
		'b3: {
			v6 = k;
			v10 = (((a0.wrapping_add(336u64) as u64)) as *const u64).read_unaligned();
			v12 = a0.wrapping_add(((v10 as u64)));
			v14 = (((a0.wrapping_add(444u64) as u64)) as *const u32).read_unaligned();
			if ((v14 == 0u32)) {
				break 'b3;
			} else {
				v20 = a0.wrapping_add(392u64);
				v21 = (((v20 as u64)) as *const u64).read_unaligned();
				if ((v21 == 0u64)) {
					break 'b3;
				} else {
					v26 = (((v12.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
					v27 = (((v20 as u64)) as *const u64).read_unaligned();
					v31 = (((a0.wrapping_add(((v27 as u64))).wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
					v32 = v26.wrapping_add(v31);
					v34 = v32;
					break 'b6;
				}
			}
		}
		v17 = i7cd30643281a2aba(Cx { fp: cx.fp.wrapping_add(1536), ..cx }, v6, v12);
		v34 = v17;
		break 'b6;
	}
	return v34;
}

/// `enc_forms`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ibf59442ce718de9c(cx: Cx, k: R<1>, a0: R<2>, a1: R<2>, a2: R<1>) -> R<1> {
	let mut v0: R<1>;
	let mut v5: R<1>;
	let mut v8: u32;
	let mut v14: R<2>;
	let mut v15: R<1>;
	let mut v17: R<1>;
	let mut v18: R<1>;
	let mut v19: bool;
	let mut v22: R<1>;
	let mut v24: R<1>;
	let mut v25: R<1>;
	let mut v26: bool;
	let mut v29: R<1>;
	let mut v30: R<1>;
	let mut v34: R<1>;
	let mut v35: R<1>;
	let mut v37: R<1>;
	let mut v38: R<1>;
	let mut v40: R<1>;
	let mut v31: R<1>;
	let mut v32: bool;
	let mut v43: R<1>;
	let mut v44: R<2>;
	let mut v45: R<1>;
	let mut v47: R<1>;
	let mut v48: R<1>;
	let mut v49: R<1>;
	let mut v50: R<1>;
	let mut v51: R<1>;
	let mut v52: R<1>;
	let mut v53: R<1>;
	let mut v55: R<1>;
	let mut v58: R<1>;
	let mut v59: R<1>;
	let mut v60: R<1>;
	let mut v61: R<1>;
	let mut v62: R<1>;
	let mut v63: R<1>;
	let mut v66: R<1>;
	'b5: {
		v0 = k;
		v5 = R([vdupq_n_u32(0); 1]);
		v8 = 0u32;
		v14 = add64(a0, splat64(68u64 as u64));
		v15 = lda_u32(v14, v0);
		v17 = clt_r(a2, v15);
		v18 = and_r(v0, v17);
		v19 = any(&v18);
		if v19 {
			v22 = lda_u32(add64(a0, splat64(72u64 as u64)), v18);
			v24 = cne_r(v22, splat(1u32 as u32));
			v25 = bic_r(v18, v24);
			v26 = any(&v25);
			if v26 {
				v34 = lda_u32(v14, v25);
				v35 = i7701d714cc97c716(Cx { fp: cx.fp.wrapping_add(4608), ..cx }, v25, a1, v34, a2);
				v37 = cne_r(v35, splat(0u32 as u32));
				v38 = bic_r(v25, v37);
				v40 = bsl_r(v25, bsl_r(v38, splat(3u32 as u32), splat(6u32 as u32)), splat(1u32 as u32));
				(v29, v30) = (v18, v40);
				break 'b5;
			} else {
				(v29, v30) = (v18, splat(1u32 as u32));
				break 'b5;
			}
		} else {
			(v29, v30) = (v5, splat(v8 as u32));
			break 'b5;
		}
	}
	'b8: {
		v31 = bic_r(v0, v29);
		v32 = any(&v31);
		if v32 {
			v43 = lda_u32(v14, v31);
			v44 = add64(a0, splat64(80u64 as u64));
			v45 = lda_u32(v44, v31);
			v47 = cge_r(a2, add_r(v43, v45));
			v48 = v47;
			v49 = and_r(v31, v48);
			v50 = lda_u32(v14, v49);
			v51 = sub_r(a2, v50);
			v52 = lda_u32(v44, v49);
			v53 = sub_r(v51, v52);
			v55 = lda_u32(add64(a0, splat64(76u64 as u64)), v49);
			v58 = and_r(v47, cge_r(v53, v55));
			v59 = and_r(v31, v58);
			v60 = bsl_r(v59, splat(0u32 as u32), v30);
			v61 = orr_r(v29, v59);
			v62 = bic_r(v31, v61);
			v63 = bsl_r(v62, splat(1u32 as u32), v60);
			v66 = v63;
			break 'b8;
		} else {
			v66 = v30;
			break 'b8;
		}
	}
	return v66;
}

/// `consolidate_enc_items`'s chunk of every lane.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ibf7c8de11c57df5b(cx: Cx) {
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
	ic6546ccd41e37dc3(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64);
	return;
}

/// `chains_count_items`'s chunk of every lane.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ibf857d6ff26d9b95(cx: Cx) {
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
	i71fecdc07b0e6353(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64);
	return;
}

/// `k0_relation`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ibf8741f24d97e90f(cx: Cx, k: R<1>, a0: u64, a1: R<1>, a2: u64, a3: u64) -> R<1> {
	let mut v0: R<1>;
	let mut v7: R<1>;
	let mut v9: u32;
	let mut v13: R<1>;
	let mut v15: R<1>;
	let mut v16: R<1>;
	let mut v17: bool;
	let mut v22: R<1>;
	let mut v23: u32;
	let mut v24: R<1>;
	let mut v25: bool;
	let mut v28: u64;
	let mut v30: R<1>;
	let mut v33: R<1>;
	let mut v36: R<1>;
	let mut v39: R<1>;
	'b3: {
		v0 = k;
		v7 = R([vdupq_n_u32(0); 1]);
		v9 = 0u32;
		v13 = ib49dbec251f4946b(Cx { fp: cx.fp.wrapping_add(2048), ..cx }, v0, a0, a1, 7u32);
		v15 = ceq_r(v13, splat(4294967295u32 as u32));
		v16 = and_r(v0, v15);
		v17 = any(&v16);
		if v17 {
			(((a3 as u64)) as *mut u32).write_unaligned((words1(a1)[last(&v16)] as u32));
			(v22, v23) = (v16, 3u32);
			break 'b3;
		} else {
			(v22, v23) = (v7, v9);
			break 'b3;
		}
	}
	'b6: {
		v24 = bic_r(v0, v22);
		v25 = any(&v24);
		if v25 {
			v28 = (((a0.wrapping_add(16u64) as u64)) as *const u64).read_unaligned();
			v30 = add_r(splat(328u32 as u32), mul_r(splat(8u32 as u32), v13));
			v33 = ld_u32((0u64.wrapping_add((v28 as u64))) as *const u8, ix_on(v24, v30), 1);
			(((a2 as u64)) as *mut i64).write_unaligned((l64(cat_w(v33, R([vdupq_n_u32(0); 1])))[last(&v24)] as i64));
			v36 = bsl_r(v24, splat(4294967295u32 as u32), splat(v23 as u32));
			v39 = v36;
			break 'b6;
		} else {
			v39 = splat(v23 as u32);
			break 'b6;
		}
	}
	return v39;
}

/// `wave_head_write`'s chunk of every lane.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ibfa05e29821a3079(cx: Cx) {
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
	let mut v64: u32;
	let mut v65: R<1>;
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
	v64 = (if (0u32 as usize) < 3 { cx.l.group[(0u32 as usize)] } else { 0 }) as u32;
	v65 = iota(cx.lid0);
	ide64f4b9f9fd93e5(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64, v65);
	return;
}

/// `clif_rel_key_mix`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ibfbca435a49c6f0c(cx: Cx, k: R<1>, a0: u64, a1: u32, a2: R<2>, a3: u64) -> R<2> {
	let mut v8: R<2>;
	let mut v9: R<1>;
	let mut v11: R<1>;
	let mut v12: R<1>;
	let mut v14: R<1>;
	let mut v15: R<1>;
	let mut v17: R<1>;
	let mut v18: R<1>;
	let mut v20: R<1>;
	let mut v21: R<1>;
	let mut v23: R<1>;
	let mut v25: R<1>;
	let mut v27: R<1>;
	let mut v29: R<1>;
	let mut v31: R<1>;
	let mut v32: R<2>;
	v8 = eor_r(a2, splat64(a3 as u64));
	v9 = lo::<1, 2>(v8);
	v11 = lo::<1, 2>(shr64(v8, (32u64 as u32) % 64));
	v12 = R(core::array::from_fn(|r| vshlq_u32(v11.0[r], vdupq_n_s32((((16u32 as u32) % 32) as i32)))));
	v14 = orr_r(v12, R(core::array::from_fn(|r| vshlq_u32(v11.0[r], vdupq_n_s32(-(((16u32 as u32) % 32) as i32))))));
	v15 = R(core::array::from_fn(|r| vshlq_u32(v9.0[r], vdupq_n_s32((((16u32 as u32) % 32) as i32)))));
	v17 = orr_r(v15, R(core::array::from_fn(|r| vshlq_u32(v9.0[r], vdupq_n_s32(-(((16u32 as u32) % 32) as i32))))));
	v18 = eor_r(v9, v14);
	v20 = mul_r(v18, splat(((18446744072069020081u64 as u32)) as u32));
	v21 = eor_r(v11, v17);
	v23 = mul_r(v21, splat(((18446744071661406839u64 as u32)) as u32));
	v25 = eor_r(v20, R(core::array::from_fn(|r| vshlq_u32(v20.0[r], vdupq_n_s32(-(((15u32 as u32) % 32) as i32))))));
	v27 = eor_r(v23, R(core::array::from_fn(|r| vshlq_u32(v23.0[r], vdupq_n_s32(-(((13u32 as u32) % 32) as i32))))));
	v29 = eor_r(v25, R(core::array::from_fn(|r| vshlq_u32(v27.0[r], vdupq_n_s32(-(((16u32 as u32) % 32) as i32))))));
	v31 = eor_r(v27, R(core::array::from_fn(|r| vshlq_u32(v25.0[r], vdupq_n_s32(-(((16u32 as u32) % 32) as i32))))));
	v32 = cat_w(v29, R([vdupq_n_u32(0); 1]));
	return orr_r(shl64(cat_w(v31, R([vdupq_n_u32(0); 1])), (32u64 as u32) % 64), v32);
}

/// `k0_doc`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ibfdcb60961169017(cx: Cx, k: R<1>, a0: R<2>, a1: R<2>, a2: R<2>, a3: R<1>) {
	let mut v1: R<1>;
	let mut v15: R<1>;
	let mut v21: R<2>;
	let mut v23: R<2>;
	let mut v29: R<2>;
	let mut v35: R<2>;
	let mut v37: R<2>;
	let mut v43: R<2>;
	let mut v49: R<2>;
	let mut v55: R<2>;
	let mut v57: R<2>;
	let mut v58: R<2>;
	let mut v62: R<2>;
	let mut v66: R<2>;
	let mut v68: R<2>;
	let mut v70: R<2>;
	let mut v72: R<2>;
	let mut v75: R<2>;
	let mut v77: R<2>;
	let mut v79: R<2>;
	v1 = k;
	v15 = mul_r(splat(8u32 as u32), a3);
	v21 = lda_u64(add64(a1, cat_w(add_r(splat(352u32 as u32), mul_r(splat(8u32 as u32), add_r(v15, splat(1u32 as u32)))), R([vdupq_n_u32(0); 1]))), v1);
	v23 = i44cb3e68dadc189e(Cx { fp: cx.fp.wrapping_add(17920), ..cx }, v1, a0, (lo::<1, 2>(v21)));
	v29 = lda_u64(add64(a1, cat_w(add_r(splat(352u32 as u32), mul_r(splat(8u32 as u32), add_r(v15, splat(4u32 as u32)))), R([vdupq_n_u32(0); 1]))), v1);
	v35 = lda_u64(add64(a1, cat_w(add_r(splat(352u32 as u32), mul_r(splat(8u32 as u32), add_r(v15, splat(2u32 as u32)))), R([vdupq_n_u32(0); 1]))), v1);
	v37 = i44cb3e68dadc189e(Cx { fp: cx.fp.wrapping_add(17920), ..cx }, v1, a0, (lo::<1, 2>(v35)));
	v43 = lda_u64(add64(a1, cat_w(add_r(splat(352u32 as u32), mul_r(splat(8u32 as u32), add_r(v15, splat(6u32 as u32)))), R([vdupq_n_u32(0); 1]))), v1);
	v49 = lda_u64(add64(a1, cat_w(add_r(splat(352u32 as u32), mul_r(splat(8u32 as u32), add_r(v15, splat(7u32 as u32)))), R([vdupq_n_u32(0); 1]))), v1);
	v55 = lda_u64(add64(a1, cat_w(add_r(splat(352u32 as u32), mul_r(splat(8u32 as u32), add_r(v15, splat(3u32 as u32)))), R([vdupq_n_u32(0); 1]))), v1);
	v57 = i44cb3e68dadc189e(Cx { fp: cx.fp.wrapping_add(17920), ..cx }, v1, a0, (lo::<1, 2>(v55)));
	v58 = fla((cx.fp as u64).wrapping_add(19712), 176);
	{ let i = words1(iota(0)); stj_u64(v1, add64(v23, v29), |j| (((cx.fp as u64).wrapping_add(19712)).wrapping_add(i[j] as u64 * 176)) as *mut u8); }
	v62 = fla((cx.fp as u64).wrapping_add(19720), 176);
	{ let i = words1(iota(0)); stj_u64(v1, add64(v37, v43), |j| (((cx.fp as u64).wrapping_add(19720)).wrapping_add(i[j] as u64 * 176)) as *mut u8); }
	v66 = fla((cx.fp as u64).wrapping_add(19728), 176);
	{ let i = words1(iota(0)); stj_u64(v1, v57, |j| (((cx.fp as u64).wrapping_add(19728)).wrapping_add(i[j] as u64 * 176)) as *mut u8); }
	v68 = fla((cx.fp as u64).wrapping_add(19736), 176);
	{ let i = words1(iota(0)); stj_u64(v1, a2, |j| (((cx.fp as u64).wrapping_add(19736)).wrapping_add(i[j] as u64 * 176)) as *mut u8); }
	v70 = fla((cx.fp as u64).wrapping_add(19744), 176);
	{ let i = words1(iota(0)); stj_u64(v1, splat64(0u64 as u64), |j| (((cx.fp as u64).wrapping_add(19744)).wrapping_add(i[j] as u64 * 176)) as *mut u8); }
	v72 = ld_u64(((cx.fp as u64).wrapping_add(19720)) as *const u8, iota(0), 176);
	i02499b24c0ed6850(Cx { fp: cx.fp.wrapping_add(31232), ..cx }, v1, v72, v49, add64(v58, splat64(40u64 as u64)));
	v75 = fla((cx.fp as u64).wrapping_add(25600), 176);
	cpyb((cx.fp as u64).wrapping_add(25600), (cx.fp as u64).wrapping_add(19712), &v1, 176);
	v77 = fla((cx.fp as u64).wrapping_add(6400), 176);
	cpyb((cx.fp as u64).wrapping_add(6400), (cx.fp as u64).wrapping_add(25600), &v1, 176);
	v79 = fla((cx.fp as u64).wrapping_add(12288), 176);
	cpyb((cx.fp as u64).wrapping_add(12288), (cx.fp as u64).wrapping_add(6400), &v1, 176);
	return ;
}

/// `merge_rowsout_items`'s chunk of every lane.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ibfe031cef2515fe5(cx: Cx) {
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
	id6e8f5a9c4807925(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64);
	return;
}

/// `clif_bloom_may`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ic05174aa85cc987e(cx: Cx, k: R<1>, a0: R<2>, a1: R<1>, a2: R<2>) -> R<1> {
	let mut v4: R<1>;
	let mut v14: u64;
	let mut v16: R<1>;
	let mut v17: R<1>;
	let mut v18: bool;
	let mut v23: R<1>;
	let mut v28: R<1>;
	let mut v29: R<1>;
	let mut v30: R<1>;
	let mut v31: R<1>;
	let mut v32: bool;
	let mut v34: R<1>;
	let mut v36: R<1>;
	let mut v39: R<1>;
	let mut v42: R<1>;
	let mut v45: R<1>;
	let mut v47: R<1>;
	let mut v48: R<1>;
	let mut v50: R<1>;
	let mut v52: R<1>;
	let mut v57: R<2>;
	let mut v58: R<2>;
	let mut v63: R<1>;
	let mut v64: R<1>;
	let mut v66: R<1>;
	'b5: {
		v4 = k;
		v14 = (l64(a0)[first(&v4) & 7] as u64);
		v16 = eq64(a0, splat64(v14 as u64));
		v17 = bic_r(v4, v16);
		v18 = any(&v17);
		if v18 {
			v23 = lda_u32(add64(a0, cat_w(add_r(a1, splat(4u32 as u32)), R([vdupq_n_u32(0); 1]))), v4);
			v28 = cne_r(and_r(eq64(cat_w(v23, R([vdupq_n_u32(0); 1])), splat64(0u64 as u64)), splat(1)), splat((0i64 as i32) as u32));
			v29 = and_r(v4, v28);
			v30 = bic_r(v4, v28);
			v31 = bsl_r(v29, splat(1u32 as u32), splat(0u32 as u32));
			v32 = any(&v30);
			if v32 {
				v39 = lo::<1, 2>(shr64(a2, (32u64 as u32) % 64));
				v42 = and_r(v39, add_r(v23, splat(((18446744073709551615u64 as u32)) as u32)));
				v45 = lda_u32(add64(a0, cat_w(a1, R([vdupq_n_u32(0); 1]))), v30);
				v47 = v45;
				v48 = add_r(a1, splat(0u32 as u32));
				v50 = and_r(v48, splat(((18446744073709551608u64 as u32)) as u32));
				v52 = add_r(v50, mul_r(v47, splat(8u32 as u32)));
				v57 = lda_u64(add64(a0, cat_w(add_r(v52, R(core::array::from_fn(|r| vshlq_u32(v42.0[r], vdupq_n_s32((((3u32 as u32) % 32) as i32)))))), R([vdupq_n_u32(0); 1]))), v30);
				v58 = ida216bef1fc59db5(Cx { fp: cx.fp.wrapping_add(7680), ..cx }, v30, a0, a1, a2);
				v63 = cne_r(and_r(eq64(and_r(v57, v58), v58), splat(1)), splat((0i64 as i32) as u32));
				v64 = bic_r(v30, v63);
				v66 = bsl_r(v30, bsl_r(v64, splat(0u32 as u32), splat(1u32 as u32)), v31);
				v36 = v66;
				break 'b5;
			} else {
				v36 = v31;
				break 'b5;
			}
		} else {
			v34 = if19c5866b68d99b7(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v4, v14, a1, a2);
			v36 = v34;
			break 'b5;
		}
	}
	return v36;
}

