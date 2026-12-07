//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, improper_ctypes_definitions, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use core::arch::aarch64::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::neon::w8::*;
use super::shared::*;

/// `ch_lower`, called.
pub(super) unsafe extern "C" fn if2d1496c0289c7cb(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0: u64, a1: u64, a2_0: uint32x4_t, a2_1: uint32x4_t, a3_0: uint32x4_t, a3_1: uint32x4_t, a4_0: uint32x4_t, a4_1: uint32x4_t, a5: u64, a6_0: uint32x4_t, a6_1: uint32x4_t, a7: bool) -> R<2> {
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
	let mut v1517: u64;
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
	let mut v1279: R<2>;
	let mut v1280: bool;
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
	let mut v1284: R<2>;
	let mut v1290: R<2>;
	let mut v1296: R<2>;
	let mut v1302: R<2>;
	let mut v1308: R<2>;
	let mut v1314: R<2>;
	let mut v1320: R<2>;
	let mut v1326: R<2>;
	let mut v1330: R<2>;
	let mut v1332: R<2>;
	let mut v1333: R<2>;
	let mut v1336: R<2>;
	let mut v1337: R<2>;
	let mut v452: bool;
	let mut v455: R<2>;
	let mut v1338: R<2>;
	let mut v1339: bool;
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
	let mut v1342: R<2>;
	let mut v1348: R<2>;
	let mut v1354: R<2>;
	let mut v1360: R<2>;
	let mut v1366: R<2>;
	let mut v1372: R<2>;
	let mut v1378: R<2>;
	let mut v1384: R<2>;
	let mut v1385: u32;
	let mut v1386: R<2>;
	let mut v1387: R<2>;
	let mut v1388: R<2>;
	let mut v493: R<2>;
	let mut v495: R<2>;
	let mut v496: u32;
	let mut v497: R<2>;
	let mut v649: R<4>;
	let mut v1518: u64;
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
	let mut v1389: bool;
	let mut v498: bool;
	let mut v666: R<2>;
	let mut v667: R<2>;
	let mut v668: bool;
	let mut v1398: R<2>;
	let mut v1399: R<2>;
	let mut v1400: bool;
	let mut v1391: R<2>;
	let mut v1392: R<2>;
	let mut v1393: R<2>;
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
	let mut v1404: R<2>;
	let mut v1406: R<2>;
	let mut v1407: R<2>;
	let mut v1408: R<2>;
	let mut v1409: R<2>;
	let mut v1410: R<2>;
	let mut v1411: bool;
	let mut v1394: R<2>;
	let mut v1395: bool;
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
	let mut v1414: R<4>;
	let mut v1415: R<4>;
	let mut v1416: R<2>;
	let mut v1417: R<2>;
	let mut v1419: R<2>;
	let mut v1421: R<2>;
	let mut v1422: R<2>;
	let mut v1423: R<2>;
	let mut v1424: bool;
	let mut v1427: R<2>;
	let mut v1428: R<2>;
	let mut v1429: R<2>;
	let mut v1508: R<2>;
	let mut v1512: R<2>;
	let mut v1514: R<2>;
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
	let mut v1276: u32;
	let mut v1433: R<4>;
	let mut v1434: R<2>;
	let mut v1436: R<2>;
	let mut v1437: R<2>;
	let mut v1438: R<2>;
	let mut v1439: R<2>;
	let mut v1440: R<2>;
	let mut v1441: R<2>;
	let mut v1444: R<2>;
	let mut v1447: R<2>;
	let mut v1448: R<2>;
	let mut v1451: R<2>;
	let mut v1452: R<2>;
	let mut v1453: R<2>;
	let mut v1454: R<2>;
	let mut v1430: R<2>;
	let mut v1431: bool;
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
	let mut v1456: R<2>;
	let mut v1457: R<2>;
	let mut v1458: R<2>;
	let mut v1459: R<2>;
	let mut v1460: R<2>;
	let mut v1462: R<2>;
	let mut v1463: R<2>;
	let mut v1464: R<2>;
	let mut v1465: R<2>;
	let mut v1466: R<2>;
	let mut v1467: bool;
	let mut v1503: u32;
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
	let mut v1471: R<2>;
	let mut v1473: R<2>;
	let mut v1479: R<2>;
	let mut v1485: R<2>;
	let mut v1487: R<4>;
	let mut v1488: R<4>;
	let mut v1493: R<2>;
	let mut v1495: R<4>;
	let mut v1496: R<4>;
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
	let mut v864: bool;
	let mut v867: R<2>;
	let mut v868: R<2>;
	let mut v869: R<2>;
	let mut v870: R<2>;
	let mut v871: R<2>;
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
	let mut v878: R<2>;
	let mut v879: R<2>;
	let mut v880: R<2>;
	let mut v881: R<2>;
	let mut v882: R<2>;
	let mut v883: R<2>;
	let mut v884: R<2>;
	let mut v886: R<2>;
	let mut v888: R<2>;
	let mut v889: R<2>;
	let mut v891: R<2>;
	let mut v892: R<2>;
	let mut v895: R<2>;
	let mut v896: R<2>;
	let mut v897: R<2>;
	let mut v898: R<2>;
	let mut v899: R<2>;
	let mut v872: R<2>;
	let mut v873: R<2>;
	let mut v874: bool;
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
	let mut v900: bool;
	let mut v948: R<2>;
	let mut v951: R<2>;
	let mut v952: R<2>;
	let mut v953: bool;
	let mut v646: u32;
	let mut v838: u64;
	let mut v839: u32;
	let mut v841: bool;
	let mut v902: R<2>;
	let mut v905: R<2>;
	let mut v906: R<2>;
	let mut v907: R<2>;
	let mut v908: bool;
	let mut v957: R<2>;
	let mut v958: R<2>;
	let mut v959: bool;
	let mut v962: R<2>;
	let mut v963: R<2>;
	let mut v844: u32;
	let mut v847: R<2>;
	let mut v850: R<2>;
	let mut v911: R<2>;
	let mut v912: R<2>;
	let mut v913: bool;
	let mut v916: R<2>;
	let mut v1015: R<2>;
	let mut v1016: R<2>;
	let mut v1018: R<2>;
	let mut v1019: R<2>;
	let mut v1021: R<2>;
	let mut v1022: R<2>;
	let mut v1026: R<2>;
	let mut v1029: R<2>;
	let mut v965: R<2>;
	let mut v971: R<2>;
	let mut v973: R<4>;
	let mut v978: R<2>;
	let mut v984: R<2>;
	let mut v986: R<4>;
	let mut v988: R<2>;
	let mut v994: R<2>;
	let mut v996: R<4>;
	let mut v997: R<4>;
	let mut v1002: R<2>;
	let mut v1004: R<4>;
	let mut v1009: R<2>;
	let mut v1131: R<2>;
	let mut v1132: u32;
	let mut v1133: R<2>;
	let mut v851: R<2>;
	let mut v852: R<2>;
	let mut v853: R<2>;
	let mut v854: R<2>;
	let mut v855: bool;
	let mut v932: R<2>;
	let mut v933: R<2>;
	let mut v934: R<2>;
	let mut v935: bool;
	let mut v938: R<2>;
	let mut v919: R<2>;
	let mut v920: R<2>;
	let mut v921: R<2>;
	let mut v922: R<2>;
	let mut v925: R<2>;
	let mut v927: R<2>;
	let mut v928: R<2>;
	let mut v930: R<2>;
	let mut v1031: R<2>;
	let mut v1032: R<2>;
	let mut v1033: bool;
	let mut v1134: bool;
	let mut v857: u32;
	let mut v941: R<2>;
	let mut v942: R<2>;
	let mut v945: R<2>;
	let mut v939: R<2>;
	let mut v1035: R<4>;
	let mut v1037: R<2>;
	let mut v1038: R<2>;
	let mut v1039: R<2>;
	let mut v1040: R<2>;
	let mut v1041: bool;
	let mut v1044: R<2>;
	let mut v1153: R<2>;
	let mut v1154: R<2>;
	let mut v1155: bool;
	let mut v1136: R<2>;
	let mut v946: R<2>;
	let mut v1051: R<4>;
	let mut v1052: R<4>;
	let mut v1053: R<2>;
	let mut v1055: R<2>;
	let mut v1058: R<2>;
	let mut v1046: R<2>;
	let mut v1047: R<2>;
	let mut v1048: R<2>;
	let mut v1049: bool;
	let mut v1158: R<4>;
	let mut v1160: R<2>;
	let mut v1161: R<4>;
	let mut v1162: R<4>;
	let mut v1163: R<2>;
	let mut v1164: R<2>;
	let mut v1166: R<2>;
	let mut v1168: R<2>;
	let mut v1170: R<4>;
	let mut v1173: R<2>;
	let mut v1174: R<2>;
	let mut v1175: bool;
	let mut v1139: R<2>;
	let mut v1146: R<2>;
	let mut v1148: R<2>;
	let mut v1149: R<2>;
	let mut v1150: R<2>;
	let mut v1059: R<2>;
	let mut v1060: R<2>;
	let mut v1061: bool;
	let mut v1110: R<2>;
	let mut v1113: R<2>;
	let mut v1178: R<4>;
	let mut v1179: R<2>;
	let mut v1180: R<2>;
	let mut v1183: R<2>;
	let mut v1184: R<2>;
	let mut v1185: R<2>;
	let mut v1186: R<2>;
	let mut v1189: R<2>;
	let mut v1191: R<4>;
	let mut v1192: R<2>;
	let mut v1193: R<2>;
	let mut v1194: bool;
	let mut v1197: R<2>;
	let mut v1198: R<2>;
	let mut v1063: R<4>;
	let mut v1064: R<4>;
	let mut v1065: R<2>;
	let mut v1067: R<2>;
	let mut v1068: R<2>;
	let mut v1069: bool;
	let mut v1114: bool;
	let mut v1237: R<2>;
	let mut v1238: R<2>;
	let mut v1239: R<2>;
	let mut v1240: R<2>;
	let mut v1241: R<2>;
	let mut v1242: R<2>;
	let mut v1243: bool;
	let mut v1199: R<2>;
	let mut v1201: R<2>;
	let mut v1204: R<2>;
	let mut v1205: R<2>;
	let mut v1208: R<2>;
	let mut v1212: R<2>;
	let mut v1218: R<2>;
	let mut v1220: R<4>;
	let mut v1221: R<4>;
	let mut v1226: R<2>;
	let mut v1228: R<4>;
	let mut v1229: R<4>;
	let mut v1234: R<2>;
	let mut v1235: bool;
	let mut v1074: R<2>;
	let mut v1077: R<2>;
	let mut v1079: R<2>;
	let mut v1080: R<2>;
	let mut v1081: R<2>;
	let mut v1082: R<2>;
	let mut v1083: bool;
	let mut v1120: R<2>;
	let mut v1121: R<2>;
	let mut v1122: R<2>;
	let mut v1123: R<2>;
	let mut v1124: R<2>;
	let mut v1125: R<2>;
	let mut v1126: R<2>;
	let mut v1247: R<2>;
	let mut v1250: R<2>;
	let mut v1251: R<2>;
	let mut v1252: R<2>;
	let mut v1253: bool;
	let mut v1273: u32;
	let mut v1087: R<2>;
	let mut v1089: R<2>;
	let mut v1090: R<2>;
	let mut v1092: R<2>;
	let mut v1093: R<2>;
	let mut v1095: R<2>;
	let mut v1096: R<2>;
	let mut v1101: R<2>;
	let mut v1104: R<2>;
	let mut v1256: R<2>;
	let mut v1259: R<2>;
	let mut v1105: R<2>;
	let mut v1106: R<2>;
	let mut v1107: R<2>;
	let mut v1260: bool;
	let mut v1263: R<2>;
	let mut v1264: R<2>;
	let mut v1267: R<2>;
	let mut v1270: R<2>;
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
			v82 = i42b704eda7280bf1(cx, fp.wrapping_add(20480), v65[0], v65[1], a0, a1, v73[0], v73[1], v73[2], v73[3], v77[0], v77[1], v77[2], v77[3]);
			v84 = (((a1.wrapping_add(436u64) as u64)) as *const u32).read_unaligned();
			v85 = (v84 as i64);
			v87 = (((a1.wrapping_add(432u64) as u64)) as *const u32).read_unaligned();
			v88 = (v87 as i64);
			v90 = (((a1.wrapping_add(440u64) as u64)) as *const u32).read_unaligned();
			v91 = (v90 as i64);
			v92 = fla((fp as u64).wrapping_add(12288), 4);
			v1517 = (fp as u64).wrapping_add(12288);
			v93 = i754220c2651cf918(cx, fp.wrapping_add(20480), v65[0], v65[1], a0, v73[0], v73[1], v73[2], v73[3], v77[0], v77[1], v77[2], v77[3], true, (0i64 as i64), (0i64 as i64));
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
								v231 = i5efb9906e6581643(cx, fp.wrapping_add(20480), v227[0], v227[1], a0, v73[0], v73[1], v73[2], v73[3], v77[0], v77[1], v77[2], v77[3], v205[0], v205[1], v198[0], v198[1], v198[2], v198[3], v204[0], v204[1], v204[2], v204[3]);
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
					v118 = iacb6456d0deb41ae(cx, fp.wrapping_add(20480), v65[0], v65[1], a0, v73[0], v73[1], v73[2], v73[3], v77[0], v77[1], v77[2], v77[3], v117, v117);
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
					v137 = i4123d0900a7a9e86(cx, fp.wrapping_add(20480), v65[0], v65[1], a0, v73[0], v73[1], v73[2], v73[3]);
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
											v292 = ie3ac69b79ae9a39a(cx, fp.wrapping_add(20480), v287[0], v287[1], a0, v73[0], v73[1], v73[2], v73[3], v77[0], v77[1], v77[2], v77[3], v117, v117, ((v273 as i64)));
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
													v304 = { let c0: R<4> = splat64(a0 as u64); i6085a79a1b35c68f(cx, fp.wrapping_add(20480), v298[0], v298[1], c0[0], c0[1], c0[2], c0[3], v73[0], v73[1], v73[2], v73[3], v302[0], v302[1], v302[2], v302[3], v303[0], v303[1], v303[2], v303[3]) };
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
																	v522 = ia394218afc37b2a8(cx, fp.wrapping_add(20480), v518[0], v518[1], a0, v73[0], v73[1], v73[2], v73[3], v77[0], v77[1], v77[2], v77[3], v496);
																	v523 = { let c0: R<4> = splat64(a0 as u64); let c1: R<4> = splat64(a1 as u64); i574da12effca3709(cx, fp.wrapping_add(20480), v518[0], v518[1], c0[0], c0[1], c0[2], c0[3], c1[0], c1[1], c1[2], c1[3], a4[0], a4[1], v418[0], v418[1], v73[0], v73[1], v73[2], v73[3], v77[0], v77[1], v77[2], v77[3], v522[0], v522[1], v82[0], v82[1], v116[0], v116[1], v81[0], v81[1], v81[2], v81[3]) };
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
														v573 = ieeb92833a50f8ec9(cx, fp.wrapping_add(20480), v548[0], v548[1], a0, v73[0], v73[1], v73[2], v73[3], v77[0], v77[1], v77[2], v77[3], v542[0], v542[1]);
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
																				v620 = ieeb92833a50f8ec9(cx, fp.wrapping_add(20480), v615[0], v615[1], a0, v73[0], v73[1], v73[2], v73[3], v77[0], v77[1], v77[2], v77[3], v612[0], v612[1]);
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
										v460 = ieeb92833a50f8ec9(cx, fp.wrapping_add(20480), v434[0], v434[1], a0, v73[0], v73[1], v73[2], v73[3], v77[0], v77[1], v77[2], v77[3], v455[0], v455[1]);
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
										v482 = iee905a2fcc5b4894(cx, fp.wrapping_add(20480), v434[0], v434[1], a0, v73[0], v73[1], v73[2], v73[3], v77[0], v77[1], v77[2], v77[3], v481[0], v481[1], v481[2], v481[3], v472[0], v472[1], v472[2], v472[3]);
										v484 = eq64(v476, splat64(v91 as u64));
										v485 = and_r(v434, v484);
										v486 = any(&v485);
										if v486 {
											v649 = fla((fp as u64).wrapping_add(15104), 4);
											v1518 = (fp as u64).wrapping_add(15104);
											{ let v = v418; { let o: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(15104)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let w: R<2> = bsl_r(v485, v, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(15104)).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } }
											v651 = { let c0: R<4> = splat64(a0 as u64); let c1: R<4> = splat64(a1 as u64); i95a2dedf9658fa36(cx, fp.wrapping_add(20480), v485[0], v485[1], c0[0], c0[1], c0[2], c0[3], c1[0], c1[1], c1[2], c1[3], a4[0], a4[1], v418[0], v418[1], v73[0], v73[1], v73[2], v73[3], v77[0], v77[1], v77[2], v77[3], v460[0], v460[1], v1517, v1518) };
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
																v725 = { let c0: R<4> = splat64(((v701 as i64)) as u64); i07b6eb518118d2f4(cx, fp.wrapping_add(20480), v719[0], v719[1], a0, v73[0], v73[1], v73[2], v73[3], v77[0], v77[1], v77[2], v77[3], v723[0], v723[1], v723[2], v723[3], v472[0], v472[1], v472[2], v472[3], c0[0], c0[1], c0[2], c0[3]) };
																v727 = ceq_r(v725, splat(4294967295u32 as u32));
																v728 = and_r(v719, v727);
																v729 = bsl_r(v728, splat(8u32 as u32), v702);
																v730 = orr_r(v703, v728);
																v731 = bic_r(v719, v730);
																v732 = any(&v731);
																if v732 {
																	v735 = cat_w(v725, R([vdupq_n_u32(0); 2]));
																	v736 = fla((fp as u64).wrapping_add(16640), 8);
																	v737 = { let c0: R<4> = splat64(a0 as u64); i6085a79a1b35c68f(cx, fp.wrapping_add(20480), v731[0], v731[1], c0[0], c0[1], c0[2], c0[3], v73[0], v73[1], v73[2], v73[3], v735[0], v735[1], v735[2], v735[3], v736[0], v736[1], v736[2], v736[3]) };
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
																			'b176: {
																				v838 = a1.wrapping_add(((320u32.wrapping_add(4u32.wrapping_mul(7u32.wrapping_add(v799))) as u64)));
																				v839 = (((v838 as u64)) as *const u32).read_unaligned();
																				v841 = (((v839 as i64)) != (0i64 as i64));
																				if v841 {
																					v844 = (((v838 as u64)) as *const u32).read_unaligned();
																					v847 = bsl_r(v831, eq64(splat64(((v844 as i64)) as u64), v480), splat(if v841 { u32::MAX } else { 0 }));
																					v850 = v847;
																					break 'b176;
																				} else {
																					v850 = splat(if v841 { u32::MAX } else { 0 });
																					break 'b176;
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
															'b158: {
																v861 = eq64(v476, splat64(v88 as u64));
																v862 = and_r(v779, v861);
																v863 = bic_r(v779, v861);
																v864 = any(&v862);
																if v864 {
																	v878 = and_r(ceq_r(v685, R([vdupq_n_u32(0); 2])), v711);
																	v879 = and_r(v862, v878);
																	v880 = bsl_r(v879, splat(4u32 as u32), v793);
																	v881 = orr_r(v794, v879);
																	v882 = bic_r(v862, v662);
																	v883 = bic_r(v882, v881);
																	v884 = bic_r(v883, v691);
																	v886 = bsl_r(v883, bsl_r(v884, splat(4u32 as u32), splat(1u32 as u32)), v795);
																	v888 = ceq_r(v787, splat(4294967295u32 as u32));
																	v889 = bic_r(v883, v888);
																	v891 = bsl_r(v883, bsl_r(v889, v787, splat(255u32 as u32)), v796);
																	v892 = bsl_r(v883, splat(1u32 as u32), splat(0u32 as u32));
																	(v895, v896, v897, v898, v899) = (v886, v891, v881, v892, v880);
																	break 'b158;
																} else {
																	(v895, v896, v897, v898, v899) = (v795, v796, v794, splat(0u32 as u32), v793);
																	break 'b158;
																}
															}
															v900 = any(&v863);
															if v900 {
																'b179: {
																	v902 = and_r(v712, v113);
																	v905 = orr_r(v711, and_r(v902, ceq_r(v116, R([vdupq_n_u32(0); 2]))));
																	v906 = v905;
																	v907 = bic_r(v863, v906);
																	v908 = any(&v907);
																	if v908 {
																		'b186: {
																			v911 = v113;
																			v912 = and_r(v907, v911);
																			v913 = any(&v912);
																			if v913 {
																				'b191: {
																					v932 = eq64(v480, v81);
																					v933 = v932;
																					v934 = bic_r(v912, v933);
																					v935 = any(&v934);
																					if v935 {
																						v941 = { let c0: R<4> = splat64(a0 as u64); i8f12c05781eb4e1d(cx, fp.wrapping_add(20480), v934[0], v934[1], c0[0], c0[1], c0[2], c0[3], v480[0], v480[1], v480[2], v480[3]) };
																						v942 = bsl_r(v934, v941, v932);
																						v945 = v942;
																						break 'b191;
																					} else {
																						v945 = v932;
																						break 'b191;
																					}
																				}
																				v946 = bsl_r(v912, v945, v113);
																				v938 = v946;
																				break 'b186;
																			} else {
																				v938 = v113;
																				break 'b186;
																			}
																		}
																		v939 = bsl_r(v907, v938, v905);
																		v916 = v939;
																		break 'b179;
																	} else {
																		v916 = v905;
																		break 'b179;
																	}
																}
																v919 = orr_r(v685, and_r(v916, v423));
																v920 = bic_r(v863, v919);
																v921 = v916;
																v922 = bic_r(v920, v921);
																v925 = bsl_r(v863, bsl_r(v920, bsl_r(v922, splat(3u32 as u32), splat(2u32 as u32)), splat(1u32 as u32)), v895);
																v927 = ceq_r(v787, splat(4294967295u32 as u32));
																v928 = bic_r(v863, v927);
																v930 = bsl_r(v863, bsl_r(v928, v787, splat(255u32 as u32)), v896);
																(v867, v868, v869, v870, v871) = (v897, v925, v930, v898, v899);
																break 'b155;
															} else {
																(v867, v868, v869, v870, v871) = (v897, v895, v896, v898, v899);
																break 'b155;
															}
														} else {
															(v867, v868, v869, v870, v871) = (v794, v795, v796, splat(0u32 as u32), v793);
															break 'b155;
														}
													}
													v872 = bic_r(v714, v662);
													v873 = bic_r(v872, v867);
													v874 = any(&v873);
													if v874 {
														'b175: {
															v948 = ceq_r(v868, splat(1u32 as u32));
															v951 = orr_r(v948, ceq_r(v868, splat(2u32 as u32)));
															v952 = and_r(v873, v951);
															v953 = any(&v952);
															if v953 {
																'b180: {
																	v957 = ceq_r(v787, splat(4294967295u32 as u32));
																	v958 = bic_r(v952, v957);
																	v959 = any(&v958);
																	if v959 {
																		v1015 = ceq_r(v787, splat(2u32 as u32));
																		v1016 = bic_r(v958, v1015);
																		v1018 = ceq_r(v787, splat(3u32 as u32));
																		v1019 = bic_r(v1016, v1018);
																		v1021 = ceq_r(v787, splat(6u32 as u32));
																		v1022 = bic_r(v1019, v1021);
																		v1026 = bsl_r(v958, bsl_r(v1016, bsl_r(v1019, bsl_r(v1022, splat(1u32 as u32), splat(4294967295u32 as u32)), splat(2u32 as u32)), splat(3u32 as u32)), splat(4294967295u32 as u32));
																		v1029 = v1026;
																		break 'b180;
																	} else {
																		v1029 = splat(4294967295u32 as u32);
																		break 'b180;
																	}
																}
																'b194: {
																	v1031 = cne_r(v1029, splat(4294967295u32 as u32));
																	v1032 = and_r(v952, v1031);
																	v1033 = any(&v1032);
																	if v1033 {
																		'b198: {
																			v1035 = ld64n((fp as u64).wrapping_add(13824) as u64);
																			v1037 = { let c0: R<4> = cat_w(v1029, R([vdupq_n_u32(0); 2])); i07b6eb518118d2f4(cx, fp.wrapping_add(20480), v1032[0], v1032[1], a0, v73[0], v73[1], v73[2], v73[3], v77[0], v77[1], v77[2], v77[3], v1035[0], v1035[1], v1035[2], v1035[3], v472[0], v472[1], v472[2], v472[3], c0[0], c0[1], c0[2], c0[3]) };
																			v1038 = cne_r(v1037, splat(4294967295u32 as u32));
																			v1039 = v1038;
																			v1040 = and_r(v1032, v1039);
																			v1041 = any(&v1040);
																			if v1041 {
																				v1051 = cat_w(v1037, R([vdupq_n_u32(0); 2]));
																				v1052 = fla((fp as u64).wrapping_add(18432), 8);
																				v1053 = { let c0: R<4> = splat64(a0 as u64); i6085a79a1b35c68f(cx, fp.wrapping_add(20480), v1040[0], v1040[1], c0[0], c0[1], c0[2], c0[3], v73[0], v73[1], v73[2], v73[3], v1051[0], v1051[1], v1051[2], v1051[3], v1052[0], v1052[1], v1052[2], v1052[3]) };
																				v1055 = bsl_r(v1040, ceq_r(v1053, splat(1u32 as u32)), v1038);
																				v1058 = v1055;
																				break 'b198;
																			} else {
																				v1058 = v1038;
																				break 'b198;
																			}
																		}
																		v1059 = v1058;
																		v1060 = and_r(v1032, v1059);
																		v1061 = any(&v1060);
																		if v1061 {
																			v1063 = fla((fp as u64).wrapping_add(18432), 8);
																			v1064 = ld64n((fp as u64).wrapping_add(18432) as u64);
																			v1065 = { let c0: R<4> = splat64(a1 as u64); ibbca0afe255ad777(cx, fp.wrapping_add(20480), v1060[0], v1060[1], c0[0], c0[1], c0[2], c0[3], a4[0], a4[1], v664[0], v664[1], v1064[0], v1064[1], v1064[2], v1064[3]) };
																			v1067 = cne_r(v1065, splat(4294967295u32 as u32));
																			v1068 = and_r(v1060, v1067);
																			v1069 = any(&v1068);
																			if v1069 {
																				'b221: {
																					v1074 = add_r(a4, mul_r(splat(4u32 as u32), add_r(v1065, splat(1u32 as u32))));
																					v1077 = ld_u32((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v1068, v1074), 1);
																					v1079 = and_r(({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(v1077.0[r], vdupq_n_s32(-(((8u32 as u32) % 32) as i32))); r += 1; } R(_o) }), splat(255u32 as u32));
																					v1080 = clt_r(v1079, splat(6u32 as u32));
																					v1081 = v1080;
																					v1082 = and_r(v1068, v1081);
																					v1083 = any(&v1082);
																					if v1083 {
																						v1087 = and_r(({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(v1077.0[r], vdupq_n_s32(-(((16u32 as u32) % 32) as i32))); r += 1; } R(_o) }), splat(255u32 as u32));
																						v1089 = ceq_r(v1079, splat(2u32 as u32));
																						v1090 = bic_r(v1082, v1089);
																						v1092 = ceq_r(v1079, splat(3u32 as u32));
																						v1093 = bic_r(v1090, v1092);
																						v1095 = ceq_r(v1079, splat(6u32 as u32));
																						v1096 = bic_r(v1093, v1095);
																						v1101 = bsl_r(v1082, ceq_r(v1087, bsl_r(v1090, bsl_r(v1093, bsl_r(v1096, splat(1u32 as u32), splat(4294967295u32 as u32)), splat(2u32 as u32)), splat(3u32 as u32))), v1080);
																						v1104 = v1101;
																						break 'b221;
																					} else {
																						v1104 = v1080;
																						break 'b221;
																					}
																				}
																				v1105 = v1104;
																				v1106 = and_r(v1068, v1105);
																				v1107 = bsl_r(v1106, v1077, splat(4294967295u32 as u32));
																				v1044 = v1107;
																				break 'b194;
																			} else {
																				v1044 = splat(4294967295u32 as u32);
																				break 'b194;
																			}
																		} else {
																			v1044 = splat(4294967295u32 as u32);
																			break 'b194;
																		}
																	} else {
																		v1044 = splat(4294967295u32 as u32);
																		break 'b194;
																	}
																}
																'b205: {
																	v1046 = cne_r(v1044, splat(4294967295u32 as u32));
																	v1047 = and_r(v952, v1046);
																	v1048 = bic_r(v952, v1046);
																	v1049 = any(&v1047);
																	if v1049 {
																		v1110 = bsl_r(v1047, and_r(v1044, splat(255u32 as u32)), splat(255u32 as u32));
																		v1113 = v1110;
																		break 'b205;
																	} else {
																		v1113 = splat(255u32 as u32);
																		break 'b205;
																	}
																}
																v1114 = any(&v1048);
																if v1114 {
																	v1120 = orr_r(ceq_r(and_r(v82, ceq_r(v787, splat(6u32 as u32))), R([vdupq_n_u32(0); 2])), v685);
																	v1121 = and_r(v1048, v1120);
																	v1122 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(12288)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) };
																	v1123 = bsl_r(v1121, v1122, splat(4294967295u32 as u32));
																	v1124 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(12288)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) };
																	v1125 = bsl_r(v1121, v1124, v1113);
																	v1126 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(12288)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) };
																	{ let v = add_r(v1126, splat(1u32 as u32)); { let o: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(12288)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let w: R<2> = bsl_r(v1121, v, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(12288)).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } }
																	(v962, v963) = (v1123, v1125);
																	break 'b175;
																} else {
																	(v962, v963) = (splat(4294967295u32 as u32), v1113);
																	break 'b175;
																}
															} else {
																(v962, v963) = (splat(4294967295u32 as u32), splat(255u32 as u32));
																break 'b175;
															}
														}
														v965 = add_r(a4, mul_r(splat(4u32 as u32), v664));
														{ let i = words2(v965); stj_u32(v873, v868, |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
														v971 = add_r(a4, mul_r(splat(4u32 as u32), add_r(v664, splat(1u32 as u32))));
														v973 = add64(splat64(a1 as u64), cat_w(v971, R([vdupq_n_u32(0); 2])));
														{ let i = words2(v971); stj_u32(v873, (lo::<2, 4>(v480)), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
														v978 = add_r(a4, mul_r(splat(4u32 as u32), add_r(v664, splat(2u32 as u32))));
														{ let i = words2(v978); stj_u32(v873, v482, |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
														v984 = add_r(a4, mul_r(splat(4u32 as u32), add_r(v664, splat(3u32 as u32))));
														v986 = add64(splat64(a1 as u64), cat_w(v984, R([vdupq_n_u32(0); 2])));
														v988 = orr_r(v869, ({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(v698.0[r], vdupq_n_s32((((8u32 as u32) % 32) as i32))); r += 1; } R(_o) }));
														{ let i = words2(v984); stj_u32(v873, orr_r(v988, ({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(v870.0[r], vdupq_n_s32((((16u32 as u32) % 32) as i32))); r += 1; } R(_o) })), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
														v994 = add_r(a4, mul_r(splat(4u32 as u32), add_r(v664, splat(4u32 as u32))));
														v996 = add64(splat64(a1 as u64), cat_w(v994, R([vdupq_n_u32(0); 2])));
														v997 = ld64n((fp as u64).wrapping_add(13824) as u64);
														{ let i = words2(v994); stj_u32(v873, (lo::<2, 4>(v997)), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
														v1002 = add_r(a4, mul_r(splat(4u32 as u32), add_r(v664, splat(5u32 as u32))));
														v1004 = add64(splat64(a1 as u64), cat_w(v1002, R([vdupq_n_u32(0); 2])));
														{ let i = words2(v1002); stj_u32(v873, (lo::<2, 4>(v472)), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
														v1009 = add_r(a4, mul_r(splat(4u32 as u32), add_r(v664, splat(6u32 as u32))));
														{ let i = words2(v1009); stj_u32(v873, v962, |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
														(v1131, v1132, v1133) = (v873, 0u32, splat(0u32 as u32));
														'l181: loop {
															'b197: {
																v1134 = any(&v1131);
																if v1134 {
																	v1153 = clt_r(splat(v1132 as u32), v482);
																	v1154 = and_r(v1131, v1153);
																	v1155 = any(&v1154);
																	if v1155 {
																		'b208: {
																			v1158 = ld64n((fp as u64).wrapping_add(13824) as u64);
																			v1160 = { let c0: R<4> = splat64(((v1132 as i64)) as u64); i07b6eb518118d2f4(cx, fp.wrapping_add(20480), v1154[0], v1154[1], a0, v73[0], v73[1], v73[2], v73[3], v77[0], v77[1], v77[2], v77[3], v1158[0], v1158[1], v1158[2], v1158[3], v472[0], v472[1], v472[2], v472[3], c0[0], c0[1], c0[2], c0[3]) };
																			v1161 = cat_w(v1160, R([vdupq_n_u32(0); 2]));
																			v1162 = fla((fp as u64).wrapping_add(18432), 8);
																			v1163 = { let c0: R<4> = splat64(a0 as u64); i6085a79a1b35c68f(cx, fp.wrapping_add(20480), v1154[0], v1154[1], c0[0], c0[1], c0[2], c0[3], v73[0], v73[1], v73[2], v73[3], v1161[0], v1161[1], v1161[2], v1161[3], v1162[0], v1162[1], v1162[2], v1162[3]) };
																			v1164 = add_r(v664, splat(8u32 as u32));
																			v1166 = add_r(v1164, splat(4u32.wrapping_mul(v1132) as u32));
																			v1168 = add_r(a4, mul_r(splat(4u32 as u32), v1166));
																			v1170 = add64(splat64(a1 as u64), cat_w(v1168, R([vdupq_n_u32(0); 2])));
																			{ let i = words2(v1168); stj_u32(v1154, splat(0u32 as u32), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																			v1173 = ceq_r(v1163, splat(1u32 as u32));
																			v1174 = and_r(v1154, v1173);
																			v1175 = any(&v1174);
																			if v1175 {
																				v1178 = ld64n((fp as u64).wrapping_add(18432) as u64);
																				v1179 = { let c0: R<4> = splat64(a1 as u64); ibbca0afe255ad777(cx, fp.wrapping_add(20480), v1174[0], v1174[1], c0[0], c0[1], c0[2], c0[3], a4[0], a4[1], v1166[0], v1166[1], v1178[0], v1178[1], v1178[2], v1178[3]) };
																				v1180 = cne_r(v1179, splat(4294967295u32 as u32));
																				v1183 = and_r(v1180, cge_r(v1179, v664));
																				v1184 = and_r(v1174, v1183);
																				v1185 = bic_r(v1174, v1183);
																				v1186 = bsl_r(v1184, splat(3u32 as u32), v1163);
																				v1189 = add_r(a4, mul_r(splat(4u32 as u32), add_r(v1179, splat(1u32 as u32))));
																				v1191 = add64(splat64(a1 as u64), cat_w(v1189, R([vdupq_n_u32(0); 2])));
																				v1192 = ld_u32(base_on(&v1184, 0u64.wrapping_add((a1 as u64))), ix_on(v1184, v1189), 1);
																				v1193 = bsl_r(v1184, v1192, splat(0u32 as u32));
																				v1194 = any(&v1185);
																				if v1194 {
																					v1237 = v1180;
																					v1238 = and_r(v1185, v1237);
																					v1239 = bic_r(v1185, v1237);
																					v1240 = bsl_r(v1238, splat(2u32 as u32), v1186);
																					v1241 = ld_u32(base_on(&v1238, 0u64.wrapping_add((a1 as u64))), ix_on(v1238, v1189), 1);
																					v1242 = bsl_r(v1238, v1241, v1193);
																					v1243 = any(&v1239);
																					if v1243 {
																						'b222: {
																							v1247 = and_r(v82, cne_r(v787, splat(4294967295u32 as u32)));
																							v1250 = and_r(v1247, splat(if ((v1132 == 0u32)) { u32::MAX } else { 0 }));
																							v1251 = and_r(v1239, v1250);
																							v1252 = bic_r(v1239, v1250);
																							v1253 = any(&v1251);
																							if v1253 {
																								v1256 = bsl_r(v1251, splat(65535u32 as u32), v1242);
																								v1259 = v1256;
																								break 'b222;
																							} else {
																								v1259 = v1242;
																								break 'b222;
																							}
																						}
																						v1260 = any(&v1252);
																						if v1260 {
																							v1263 = ceq_r(v787, splat(4294967295u32 as u32));
																							v1264 = bic_r(v1252, v1263);
																							v1267 = orr_r(v963, ({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(bsl_r(v1264, v787, splat(254u32 as u32)).0[r], vdupq_n_s32((((8u32 as u32) % 32) as i32))); r += 1; } R(_o) }));
																							v1270 = bsl_r(v1252, orr_r(v1267, splat(v1132.wrapping_shl(16u32 as u32) as u32)), v1259);
																							(v1197, v1198) = (v1240, v1270);
																							break 'b208;
																						} else {
																							(v1197, v1198) = (v1240, v1259);
																							break 'b208;
																						}
																					} else {
																						(v1197, v1198) = (v1240, v1242);
																						break 'b208;
																					}
																				} else {
																					(v1197, v1198) = (v1186, v1193);
																					break 'b208;
																				}
																			} else {
																				(v1197, v1198) = (v1163, splat(0u32 as u32));
																				break 'b208;
																			}
																		}
																		v1199 = ceq_r(v1197, splat(2u32 as u32));
																		v1201 = orr_r(v1199, ceq_r(v1197, splat(4u32 as u32)));
																		v1204 = orr_r(v1201, ceq_r(v1197, splat(5u32 as u32)));
																		v1205 = and_r(v1154, v1204);
																		v1208 = bsl_r(v1205, orr_r(v1133, splat(1u32.wrapping_shl(v1132 as u32) as u32)), v1133);
																		{ let i = words2(v1168); stj_u32(v1154, v1197, |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																		v1212 = add_r(a4, mul_r(splat(4u32 as u32), add_r(v1166, splat(1u32 as u32))));
																		{ let i = words2(v1212); stj_u32(v1154, v1198, |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																		v1218 = add_r(a4, mul_r(splat(4u32 as u32), add_r(v1166, splat(2u32 as u32))));
																		v1220 = add64(splat64(a1 as u64), cat_w(v1218, R([vdupq_n_u32(0); 2])));
																		v1221 = ld64n((fp as u64).wrapping_add(18432) as u64);
																		{ let i = words2(v1218); stj_u32(v1154, (lo::<2, 4>(v1221)), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																		v1226 = add_r(a4, mul_r(splat(4u32 as u32), add_r(v1166, splat(3u32 as u32))));
																		v1228 = add64(splat64(a1 as u64), cat_w(v1226, R([vdupq_n_u32(0); 2])));
																		v1229 = ld64n((fp as u64).wrapping_add(18432) as u64);
																		{ let i = words2(v1226); stj_u32(v1154, (lo::<2, 4>(shr64(v1229, (32u64 as u32) % 64))), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																		v1234 = bic_r(v1154, v867);
																		v1235 = any(&v1234);
																		if v1235 {
																			v1273 = v1132.wrapping_add(1u32);
																			(v1131, v1132, v1133) = (v1234, v1273, v1208);
																			continue 'l181;
																		} else {
																			v1136 = v1208;
																			break 'b197;
																		}
																	} else {
																		v1136 = v1133;
																		break 'b197;
																	}
																} else {
																	v1136 = v1133;
																	break 'b197;
																}
															}
															v1139 = add_r(a4, mul_r(splat(4u32 as u32), add_r(v664, splat(7u32 as u32))));
															{ let i = words2(v1139); stj_u32(v873, v1136, |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
															v1146 = bsl_r(v873, add_r(v664, add_r(splat(8u32 as u32), mul_r(splat(4u32 as u32), v482))), v664);
															v1148 = ne64(v476, splat64(v85 as u64));
															v1149 = and_r(v873, v1148);
															v1150 = bsl_r(v1149, splat(if false { u32::MAX } else { 0 }), v423);
															(v672, v673, v674, v675, v676, v677) = (v867, v1146, v871, v868, v869, v1150);
															break 'b78;
														}
													} else {
														(v672, v673, v674, v675, v676, v677) = (v867, v664, v871, v868, v869, v423);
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
										v1276 = v416.wrapping_add(1u32);
										(v415, v416, v417, v418, v419, v420, v421, v422, v423) = (v678, v1276, v459, v673, v672, v674, v675, v676, v677);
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
								v1279 = and_r(v429, v148);
								v1280 = any(&v1279);
								if v1280 {
									v1284 = add_r(a4, mul_r(splat(4u32 as u32), v427));
									stg_u32_o((0u64.wrapping_add((a1 as u64))) as *mut u8, v1284, 1, v1279, splat(8u32 as u32));
									v1290 = add_r(a4, mul_r(splat(4u32 as u32), add_r(v427, splat(1u32 as u32))));
									stg_u32_o((0u64.wrapping_add((a1 as u64))) as *mut u8, v1290, 1, v1279, v132);
									v1296 = add_r(a4, mul_r(splat(4u32 as u32), add_r(v427, splat(2u32 as u32))));
									stg_u32_o((0u64.wrapping_add((a1 as u64))) as *mut u8, v1296, 1, v1279, splat(0u32 as u32));
									v1302 = add_r(a4, mul_r(splat(4u32 as u32), add_r(v427, splat(3u32 as u32))));
									stg_u32_o((0u64.wrapping_add((a1 as u64))) as *mut u8, v1302, 1, v1279, splat(255u32 as u32));
									v1308 = add_r(a4, mul_r(splat(4u32 as u32), add_r(v427, splat(4u32 as u32))));
									stg_u32_o((0u64.wrapping_add((a1 as u64))) as *mut u8, v1308, 1, v1279, splat(4294967295u32 as u32));
									v1314 = add_r(a4, mul_r(splat(4u32 as u32), add_r(v427, splat(5u32 as u32))));
									stg_u32_o((0u64.wrapping_add((a1 as u64))) as *mut u8, v1314, 1, v1279, splat(4294967295u32 as u32));
									v1320 = add_r(a4, mul_r(splat(4u32 as u32), add_r(v427, splat(6u32 as u32))));
									stg_u32_o((0u64.wrapping_add((a1 as u64))) as *mut u8, v1320, 1, v1279, splat(4294967295u32 as u32));
									v1326 = add_r(a4, mul_r(splat(4u32 as u32), add_r(v427, splat(7u32 as u32))));
									stg_u32_o((0u64.wrapping_add((a1 as u64))) as *mut u8, v1326, 1, v1279, splat(0u32 as u32));
									v1330 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(12288)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) };
									{ let i = words2(v160); stj_u32(v1279, v1330, |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
									v1332 = bsl_r(v1279, splat(0u32 as u32), v428);
									v1333 = orr_r(v426, v1279);
									(v1336, v1337) = (v1333, v1332);
									break 'b52;
								} else {
									(v1336, v1337) = (v426, v428);
									break 'b52;
								}
							}
							v1338 = bic_r(v429, v1336);
							v1339 = any(&v1338);
							if v1339 {
								v1342 = add_r(a4, mul_r(splat(4u32 as u32), v427));
								stg_u32_o((0u64.wrapping_add((a1 as u64))) as *mut u8, v1342, 1, v1338, splat(6u32 as u32));
								v1348 = add_r(a4, mul_r(splat(4u32 as u32), add_r(v427, splat(1u32 as u32))));
								stg_u32_o((0u64.wrapping_add((a1 as u64))) as *mut u8, v1348, 1, v1338, v132);
								v1354 = add_r(a4, mul_r(splat(4u32 as u32), add_r(v427, splat(2u32 as u32))));
								stg_u32_o((0u64.wrapping_add((a1 as u64))) as *mut u8, v1354, 1, v1338, v118);
								v1360 = add_r(a4, mul_r(splat(4u32 as u32), add_r(v427, splat(3u32 as u32))));
								stg_u32_o((0u64.wrapping_add((a1 as u64))) as *mut u8, v1360, 1, v1338, splat(255u32 as u32));
								v1366 = add_r(a4, mul_r(splat(4u32 as u32), add_r(v427, splat(4u32 as u32))));
								stg_u32_o((0u64.wrapping_add((a1 as u64))) as *mut u8, v1366, 1, v1338, splat(4294967295u32 as u32));
								v1372 = add_r(a4, mul_r(splat(4u32 as u32), add_r(v427, splat(5u32 as u32))));
								stg_u32_o((0u64.wrapping_add((a1 as u64))) as *mut u8, v1372, 1, v1338, splat(4294967295u32 as u32));
								v1378 = add_r(a4, mul_r(splat(4u32 as u32), add_r(v427, splat(6u32 as u32))));
								stg_u32_o((0u64.wrapping_add((a1 as u64))) as *mut u8, v1378, 1, v1338, splat(4294967295u32 as u32));
								(v1384, v1385, v1386, v1387, v1388) = (v1338, 0u32, v1337, v1336, splat(0u32 as u32));
								'l61: loop {
									'b72: {
										v1389 = any(&v1384);
										if v1389 {
											v1398 = clt_r(splat(v1385 as u32), v118);
											v1399 = and_r(v1384, v1398);
											v1400 = any(&v1399);
											if v1400 {
												'b91: {
													v1404 = ie3ac69b79ae9a39a(cx, fp.wrapping_add(20480), v1399[0], v1399[1], a0, v73[0], v73[1], v73[2], v73[3], v77[0], v77[1], v77[2], v77[3], v117, v117, ((v1385 as i64)));
													v1406 = ceq_r(v1404, splat(4294967295u32 as u32));
													v1407 = and_r(v1399, v1406);
													v1408 = bsl_r(v1407, splat(8u32 as u32), v1386);
													v1409 = orr_r(v1387, v1407);
													v1410 = bic_r(v1399, v1409);
													v1411 = any(&v1410);
													if v1411 {
														'b96: {
															v1414 = cat_w(v1404, R([vdupq_n_u32(0); 2]));
															v1415 = fla((fp as u64).wrapping_add(13824), 8);
															v1416 = { let c0: R<4> = splat64(a0 as u64); i6085a79a1b35c68f(cx, fp.wrapping_add(20480), v1410[0], v1410[1], c0[0], c0[1], c0[2], c0[3], v73[0], v73[1], v73[2], v73[3], v1414[0], v1414[1], v1414[2], v1414[3], v1415[0], v1415[1], v1415[2], v1415[3]) };
															v1417 = add_r(v427, splat(8u32 as u32));
															v1419 = add_r(v1417, splat(4u32.wrapping_mul(v1385) as u32));
															v1421 = ceq_r(v1416, splat(1u32 as u32));
															v1422 = and_r(v1410, v1421);
															v1423 = bic_r(v1410, v1421);
															v1424 = any(&v1422);
															if v1424 {
																v1433 = ld64n((fp as u64).wrapping_add(13824) as u64);
																v1434 = { let c0: R<4> = splat64(a1 as u64); ibbca0afe255ad777(cx, fp.wrapping_add(20480), v1422[0], v1422[1], c0[0], c0[1], c0[2], c0[3], a4[0], a4[1], v427[0], v427[1], v1433[0], v1433[1], v1433[2], v1433[3]) };
																v1436 = ceq_r(v1434, splat(4294967295u32 as u32));
																v1437 = and_r(v1422, v1436);
																v1438 = bsl_r(v1437, splat(6u32 as u32), v1408);
																v1439 = orr_r(v1409, v1437);
																v1440 = bic_r(v1422, v1439);
																v1441 = bsl_r(v1440, splat(2u32 as u32), v1416);
																v1444 = add_r(a4, mul_r(splat(4u32 as u32), add_r(v1434, splat(1u32 as u32))));
																v1447 = ld_u32(base_on(&v1440, 0u64.wrapping_add((a1 as u64))), ix_on(v1440, v1444), 1);
																v1448 = bsl_r(v1440, v1447, splat(0u32 as u32));
																(v1451, v1452, v1453, v1454) = (v1441, v1438, v1439, v1448);
																break 'b96;
															} else {
																(v1451, v1452, v1453, v1454) = (v1416, v1408, v1409, splat(0u32 as u32));
																break 'b96;
															}
														}
														v1456 = ceq_r(v1451, splat(6u32 as u32));
														v1457 = and_r(v1423, v1456);
														v1458 = bic_r(v1423, v1456);
														v1459 = bsl_r(v1457, splat(6u32 as u32), v1452);
														v1460 = orr_r(v1453, v1457);
														v1462 = ceq_r(v1451, splat(0u32 as u32));
														v1463 = and_r(v1458, v1462);
														v1464 = bsl_r(v1463, splat(8u32 as u32), v1459);
														v1465 = orr_r(v1460, v1463);
														v1466 = bic_r(v1410, v1465);
														v1467 = any(&v1466);
														if v1467 {
															v1471 = bsl_r(v1466, orr_r(v1388, splat(1u32.wrapping_shl(v1385 as u32) as u32)), v1388);
															v1473 = add_r(a4, mul_r(splat(4u32 as u32), v1419));
															{ let i = words2(v1473); stj_u32(v1466, v1451, |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
															v1479 = add_r(a4, mul_r(splat(4u32 as u32), add_r(v1419, splat(1u32 as u32))));
															{ let i = words2(v1479); stj_u32(v1466, v1454, |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
															v1485 = add_r(a4, mul_r(splat(4u32 as u32), add_r(v1419, splat(2u32 as u32))));
															v1487 = add64(splat64(a1 as u64), cat_w(v1485, R([vdupq_n_u32(0); 2])));
															v1488 = ld64n((fp as u64).wrapping_add(13824) as u64);
															{ let i = words2(v1485); stj_u32(v1466, (lo::<2, 4>(v1488)), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
															v1493 = add_r(a4, mul_r(splat(4u32 as u32), add_r(v1419, splat(3u32 as u32))));
															v1495 = add64(splat64(a1 as u64), cat_w(v1493, R([vdupq_n_u32(0); 2])));
															v1496 = ld64n((fp as u64).wrapping_add(13824) as u64);
															{ let i = words2(v1493); stj_u32(v1466, (lo::<2, 4>(shr64(v1496, (32u64 as u32) % 64))), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
															(v1427, v1428, v1429) = (v1465, v1464, v1471);
															break 'b91;
														} else {
															(v1427, v1428, v1429) = (v1465, v1464, v1388);
															break 'b91;
														}
													} else {
														(v1427, v1428, v1429) = (v1409, v1408, v1388);
														break 'b91;
													}
												}
												v1430 = bic_r(v1399, v1427);
												v1431 = any(&v1430);
												if v1431 {
													v1503 = v1385.wrapping_add(1u32);
													(v1384, v1385, v1386, v1387, v1388) = (v1430, v1503, v1428, v1427, v1429);
													continue 'l61;
												} else {
													(v1391, v1392, v1393) = (v1427, v1429, v1428);
													break 'b72;
												}
											} else {
												(v1391, v1392, v1393) = (v1387, v1388, v1386);
												break 'b72;
											}
										} else {
											(v1391, v1392, v1393) = (v1387, v1388, v1386);
											break 'b72;
										}
									}
									v1394 = bic_r(v1338, v1391);
									v1395 = any(&v1394);
									if v1395 {
										v1508 = add_r(a4, mul_r(splat(4u32 as u32), add_r(v427, splat(7u32 as u32))));
										stg_u32_o((0u64.wrapping_add((a1 as u64))) as *mut u8, v1508, 1, v1394, v1392);
										v1512 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(12288)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) };
										{ let i = words2(v160); stj_u32(v1394, v1512, |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
										v1514 = bsl_r(v1394, splat(0u32 as u32), v1393);
										v97 = v1514;
										break 'b4;
									} else {
										v97 = v1393;
										break 'b4;
									}
								}
							} else {
								v97 = v1337;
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

/// `merge_encwords_items_inner`, called.
pub(super) unsafe extern "C" fn if2d982d7f992fe5e(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a27_0: uint32x4_t, a27_1: uint32x4_t) {
	let k = R([k_0, k_1]);
	let a27 = R([a27_0, a27_1]);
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
	let mut v6: R<2>;
	let mut v43: u32;
	let mut v44: u32;
	let mut v46: u32;
	let mut v48: u32;
	let mut v50: u32;
	let mut v51: u64;
	let mut v52: u64;
	let mut v54: u64;
	let mut v58: R<2>;
	let mut v59: R<2>;
	let mut v60: R<2>;
	let mut v61: bool;
	let mut v66: u64;
	let mut v68: u64;
	let mut v81: u32;
	let mut v87: u64;
	let mut v88: u64;
	let mut v89: u64;
	let mut v94: u32;
	let mut v95: bool;
	let mut v105: u32;
	let mut v106: bool;
	let mut v109: R<2>;
	let mut v120: R<2>;
	let mut v116: u32;
	let mut v118: R<2>;
	let mut v110: R<2>;
	let mut v111: R<2>;
	let mut v112: bool;
	let mut v122: R<2>;
	let mut v127: u64;
	let mut v128: u32;
	let mut v133: R<2>;
	let mut v138: u64;
	let mut v142: u32;
	let mut v145: u32;
	let mut v147: u32;
	let mut v150: u32;
	v6 = k;
	v43 = 0u32;
	v44 = (((a3 as u64)) as *const u32).read_unaligned();
	v46 = (((a3.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	v48 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v50 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v51 = (fp as u64).wrapping_add(7680);
	v52 = (fp as u64).wrapping_add(13312);
	id61a63ee2e419770(cx, fp.wrapping_add(20480), v6[0], v6[1]);
	v54 = (fp as u64).wrapping_add(37376);
	core::ptr::copy((v54 as u64) as *const u8, (v52 as u64) as *mut u8, 176);
	core::ptr::copy((v52 as u64) as *const u8, (v51 as u64) as *mut u8, 176);
	v58 = cne_r(a27, splat(0u32 as u32));
	v59 = and_r(v6, v58);
	v60 = bic_r(v6, v59);
	v61 = any(&v60);
	if v61 {
		'b7: {
			if ((v44 == 0u32)) {
				v66 = (fp as u64).wrapping_add(20480);
				core::ptr::copy((v51 as u64) as *const u8, (v66 as u64) as *mut u8, 176);
				v68 = i8dffbca689ed8e5f(cx, fp.wrapping_add(27136), v60[0], v60[1], v66);
				if ((v68 != 0u64)) {
					(((v68.wrapping_add(0u64) as u64)) as *mut u32).write_unaligned(0u32);
					(((v68.wrapping_add(4u64) as u64)) as *mut u32).write_unaligned(0u32);
					(((v68.wrapping_add(8u64) as u64)) as *mut u32).write_unaligned(0u32);
					break 'b7;
				} else {
					break 'b7;
				}
			} else {
				break 'b7;
			}
		}
		'b12: {
			if v61 {
				if ((0u32 < v46)) {
					v81 = 0u32;
					'l13: loop {
						'b18: {
							v87 = ((v81.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
							v88 = a4.wrapping_add(v87);
							v89 = a5.wrapping_add(v87);
							v94 = (((v88.wrapping_add((((32u32.wrapping_add(v44) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
							v95 = (v94 != 0u32);
							if v95 {
								'b19: {
									v105 = (((v89.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
									v106 = (v105 != 0u32);
									if v106 {
										v120 = splat(if v106 { u32::MAX } else { 0 });
										break 'b19;
									} else {
										v116 = (((v89.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
										v118 = bsl_r(v60, splat(if ((v116 != 0u32)) { u32::MAX } else { 0 }), splat(if v106 { u32::MAX } else { 0 }));
										v120 = v118;
										break 'b19;
									}
								}
								v122 = bsl_r(v60, ceq_r(v120, R([vdupq_n_u32(0); 2])), splat(if v95 { u32::MAX } else { 0 }));
								v109 = v122;
								break 'b18;
							} else {
								v109 = splat(if v95 { u32::MAX } else { 0 });
								break 'b18;
							}
						}
						'b22: {
							v110 = v109;
							v111 = and_r(v60, v110);
							v112 = any(&v111);
							if v112 {
								v127 = v88.wrapping_add((((160u32.wrapping_add(v44) as u64)).wrapping_mul(4u64)));
								v128 = (((v127 as u64)) as *const u32).read_unaligned();
								(((v127 as u64)) as *mut u32).write_unaligned(v128.wrapping_add(1u32));
								break 'b22;
							} else {
								break 'b22;
							}
						}
						'b25: {
							v133 = bic_r(v60, v110);
							if v112 {
								v138 = a1.wrapping_add((((v81.wrapping_mul(v48) as u64)).wrapping_mul(4u64)));
								v142 = i7b0159872e47f301(cx, fp.wrapping_add(20480), v111[0], v111[1], v51, v138, a2.wrapping_add(((v81.wrapping_mul(v50) as u64))), v88, v89);
								v145 = v142;
								break 'b25;
							} else {
								v145 = v43;
								break 'b25;
							}
						}
						v147 = (words2(bsl_r(v133, splat(0u32 as u32), splat(v145 as u32)))[first(&v60) & 7] as u32);
						ib3e0811abc375680(cx, fp.wrapping_add(20480), v60[0], v60[1], v88, v147);
						if v61 {
							v150 = v81.wrapping_add(1u32);
							if v61 {
								if ((v150 < v46)) {
									v81 = v150;
									continue 'l13;
								} else {
									break 'b12;
								}
							} else {
								break 'b12;
							}
						} else {
							break 'b12;
						}
					}
				} else {
					break 'b12;
				}
			} else {
				break 'b12;
			}
		}
		i8c11cfb370a22b5b(cx, fp.wrapping_add(20480), v60[0], v60[1]);
		return ;
	} else {
		return ;
	}
}

/// `merge_place`'s chunk of every lane.
pub(super) unsafe fn if2dc876f508a1027(cx: Cx) {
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
	let mut v34: u64;
	let mut v35: u64;
	let mut v38: u32;
	let mut v42: u32;
	let mut v47: u32;
	let mut v52: u32;
	let mut v66: u32;
	let mut v67: R<2>;
	let mut v68: u32;
	let mut v56: u32;
	let mut v61: u32;
	'b5: {
		v1 = R([vdupq_n_u32(u32::MAX); 2]);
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
		v34 = (cx.tg as u64).wrapping_add(0);
		v35 = (cx.tg as u64).wrapping_add(528);
		if ((v29 != 0)) {
			v38 = (if (0u32 as usize) < 3 { cx.l.group[(0u32 as usize)] } else { 0 }) as u32;
			v42 = (((v29.wrapping_add((((v30 as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			if ((v38 >= v42)) {
				return;
			} else {
				v47 = (if (1u32 as usize) < 3 { cx.l.group[(1u32 as usize)] } else { 0 }) as u32;
				v52 = (((v29.wrapping_add((((v30.wrapping_add(1u32) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
				if ((v47 >= v52)) {
					return;
				} else {
					v56 = (if (2u32 as usize) < 3 { cx.l.group[(2u32 as usize)] } else { 0 }) as u32;
					v61 = (((v29.wrapping_add((((v30.wrapping_add(2u32) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
					if ((v56 >= v61)) {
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
	v66 = (if (0u32 as usize) < 3 { cx.l.group[(0u32 as usize)] } else { 0 }) as u32;
	v67 = iota(cx.lid0);
	v68 = (if (0u32 as usize) < 3 { cx.l.block[(0u32 as usize)] } else { 1 }) as u32;
	i82c104bb556637ba(cx, fp.wrapping_add(8192), v1[0], v1[1], v34, v35, v66, v67[0], v67[1], v68);
	return;
}

/// `square_map_inner`, called.
pub(super) unsafe extern "C" fn if2e1c064772e669f(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a27: u32, a28_0: uint32x4_t, a28_1: uint32x4_t) {
	let k = R([k_0, k_1]);
	let a28 = R([a28_0, a28_1]);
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
	let mut v10: R<2>;
	let mut v47: u32;
	let mut v48: u32;
	let mut v49: u64;
	let mut v50: u64;
	let mut v52: u64;
	let mut v55: u32;
	let mut v59: u32;
	let mut v63: u64;
	let mut v69: u64;
	let mut v70: u64;
	let mut v71: u64;
	let mut v73: u32;
	let mut v74: bool;
	let mut v81: bool;
	let mut v78: u32;
	let mut v79: bool;
	let mut v85: u32;
	let mut v86: R<2>;
	let mut v91: u32;
	let mut v93: R<2>;
	let mut v94: R<2>;
	let mut v95: R<2>;
	let mut v96: bool;
	let mut v99: u32;
	let mut v100: u64;
	let mut v102: u32;
	let mut v103: u64;
	let mut v105: u64;
	let mut v106: u64;
	let mut v112: u64;
	let mut v114: R<4>;
	let mut v116: R<4>;
	let mut v117: u64;
	let mut v118: R<4>;
	v10 = k;
	v47 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v48 = (((a3 as u64)) as *const u32).read_unaligned();
	v49 = (fp as u64).wrapping_add(7936);
	v50 = (fp as u64).wrapping_add(13568);
	id61a63ee2e419770(cx, fp.wrapping_add(21504), v10[0], v10[1]);
	v52 = (fp as u64).wrapping_add(38400);
	core::ptr::copy((v52 as u64) as *const u8, (v50 as u64) as *mut u8, 176);
	core::ptr::copy((v50 as u64) as *const u8, (v49 as u64) as *mut u8, 176);
	v55 = i21caf6f2fed31640(cx, fp.wrapping_add(21504), v10[0], v10[1], a27);
	if ((v55 == 4294967295u32)) {
		return ;
	} else {
		'b5: {
			v59 = i7ae4700ab417ae6a(cx, fp.wrapping_add(21504), v10[0], v10[1], v55);
			v63 = a1.wrapping_add((((v55.wrapping_mul(v47) as u64)).wrapping_mul(4u64)));
			v69 = ((v55.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v70 = a4.wrapping_add(v69);
			v71 = a5.wrapping_add(v69);
			v73 = (((v71.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
			v74 = (v73 != 0u32);
			if v74 {
				v81 = v74;
				break 'b5;
			} else {
				v78 = (((v71.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
				v79 = (v78 != 0u32);
				v81 = v79;
				break 'b5;
			}
		}
		if v81 {
			return ;
		} else {
			v85 = a27.wrapping_sub(v59).wrapping_mul(8u32);
			v86 = add_r(splat(v85 as u32), a28);
			v91 = (((v70.wrapping_add((((0u32.wrapping_add(v48) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v93 = cge_r(v86, splat(v91 as u32));
			v94 = and_r(v10, v93);
			v95 = bic_r(v10, v94);
			v96 = any(&v95);
			if v96 {
				v99 = (((v63.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
				v100 = ie1a04c412fb097b9(cx, fp.wrapping_add(21504), v95[0], v95[1], v49, v99);
				v102 = (((v63.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
				v103 = ie1a04c412fb097b9(cx, fp.wrapping_add(21504), v95[0], v95[1], v49, v102);
				v105 = (((v100.wrapping_add(328u64) as u64)) as *const u64).read_unaligned();
				v106 = v103.wrapping_add(320u64);
				(((v106 as u64)) as *mut u64).write_unaligned(16u64.wrapping_add(8u64.wrapping_mul(v105)));
				(((v103.wrapping_add(328u64) as u64)) as *mut u64).write_unaligned(v105);
				v112 = v100.wrapping_add(336u64);
				v114 = mul64(cat_w(v86, R([vdupq_n_u32(0); 2])), splat64(8u64 as u64));
				v116 = ld_u64((0u64.wrapping_add((v112 as u64))) as *const u8, ix_on(v95, v86), 8);
				v117 = v103.wrapping_add(336u64);
				v118 = add64(splat64(v117 as u64), v114);
				{ let i = words2(v86); stj_u64(v95, mul64(mul64(v116, v116), v116), |j| ((0u64.wrapping_add((v117 as u64))).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
				return ;
			} else {
				return ;
			}
		}
	}
}

/// `rl_cell`, called.
pub(super) unsafe extern "C" fn if2ea86dc1b0b2bb6(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0: u64, a1: u64, a2_0: uint32x4_t, a2_1: uint32x4_t, a3_0: uint32x4_t, a3_1: uint32x4_t, a4_0: uint32x4_t, a4_1: uint32x4_t, a5: u32) -> R<4> {
	let k = R([k_0, k_1]);
	let a2 = R([a2_0, a2_1]);
	let a3 = R([a3_0, a3_1]);
	let a4 = R([a4_0, a4_1]);
	let mut v1: R<2>;
	let mut v9: R<2>;
	let mut v10: i64;
	let mut v20: R<2>;
	let mut v22: R<2>;
	let mut v23: R<2>;
	let mut v24: bool;
	let mut v26: R<2>;
	let mut v27: R<4>;
	let mut v29: R<4>;
	let mut v31: R<4>;
	let mut v34: R<2>;
	let mut v35: R<4>;
	let mut v36: R<2>;
	let mut v37: bool;
	let mut v41: R<4>;
	let mut v43: u32;
	let mut v44: R<4>;
	let mut v46: u64;
	let mut v98: u64;
	let mut v47: R<4>;
	let mut v48: u32;
	let mut v49: R<2>;
	let mut v50: R<4>;
	let mut v52: R<4>;
	let mut v54: R<4>;
	let mut v60: R<2>;
	let mut v63: R<2>;
	let mut v64: R<4>;
	let mut v99: u64;
	let mut v65: R<4>;
	let mut v100: u64;
	let mut v66: R<2>;
	let mut v68: R<2>;
	let mut v69: R<2>;
	let mut v70: R<4>;
	let mut v71: R<2>;
	let mut v72: R<2>;
	let mut v73: bool;
	let mut v77: u32;
	let mut v85: R<2>;
	let mut v86: R<4>;
	let mut v87: R<4>;
	let mut v88: R<2>;
	let mut v92: R<2>;
	let mut v94: R<4>;
	'b3: {
		v1 = k;
		v9 = R([vdupq_n_u32(0); 2]);
		v10 = 0i64;
		v20 = i72956fcfd1d38e18(cx, fp.wrapping_add(9216), v1[0], v1[1], a1, a2[0], a2[1], a5);
		v22 = cne_r(v20, splat(4294967295u32 as u32));
		v23 = and_r(v1, v22);
		v24 = any(&v23);
		if v24 {
			v26 = i3208a6120f978add(cx, fp.wrapping_add(18944), v23[0], v23[1], a0, a3[0], a3[1], a4[0], a4[1]);
			v27 = fla((fp as u64).wrapping_add(15616), 80);
			i071bde0aa29679b7(cx, fp.wrapping_add(18944), v23[0], v23[1], a0, v26[0], v26[1]);
			v29 = fla((fp as u64).wrapping_add(27648), 80);
			cpyb((fp as u64).wrapping_add(15616), (fp as u64).wrapping_add(27648), &v23, 80);
			v31 = if127705edc45d57b(cx, fp.wrapping_add(18944), v23[0], v23[1], v27[0], v27[1], v27[2], v27[3], a4[0], a4[1], v20[0], v20[1]);
			(v34, v35) = (v23, v31);
			break 'b3;
		} else {
			(v34, v35) = (v9, splat64(v10 as u64));
			break 'b3;
		}
	}
	'b8: {
		v36 = bic_r(v1, v34);
		v37 = any(&v36);
		if v37 {
			'b10: {
				if v37 {
					v43 = 0u32;
					'l9: loop {
						v44 = fla((fp as u64).wrapping_add(7168), 4);
						v46 = ((v43 as u64)).wrapping_mul(8u64);
						v98 = v46.wrapping_shl(5u64 as u32);
						v47 = add64(v44, splat64(v98 as u64));
						v48 = 11u32.wrapping_add(v43);
						v49 = i3208a6120f978add(cx, fp.wrapping_add(18944), v36[0], v36[1], a0, a3[0], a3[1], a4[0], a4[1]);
						v50 = fla((fp as u64).wrapping_add(15616), 80);
						i071bde0aa29679b7(cx, fp.wrapping_add(18944), v36[0], v36[1], a0, v49[0], v49[1]);
						v52 = fla((fp as u64).wrapping_add(27648), 80);
						cpyb((fp as u64).wrapping_add(15616), (fp as u64).wrapping_add(27648), &v36, 80);
						v54 = { let c0: R<2> = splat(v48 as u32); if127705edc45d57b(cx, fp.wrapping_add(18944), v36[0], v36[1], v50[0], v50[1], v50[2], v50[3], a4[0], a4[1], c0[0], c0[1]) };
						{ let v: R<4> = v54; let lo: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = v.0[r]; r += 1; } R(_o) }; let hi: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = v.0[r + 2]; r += 1; } R(_o) }; { let o: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(7168).wrapping_add((v98 as u64))).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let w: R<2> = bsl_r(v36, lo, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(7168).wrapping_add((v98 as u64))).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } { let o: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(7168).wrapping_add((v98 as u64))).wrapping_add(128) as *const u32).add(4 * r)); r += 1; } R(_o) }; let w: R<2> = bsl_r(v36, hi, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(7168).wrapping_add((v98 as u64))).wrapping_add(128) as *mut u32).add(4 * r), w.0[r]); } } }
						if v37 {
							v77 = v43.wrapping_add(1u32);
							if v37 {
								if ((v77 < 4u32)) {
									v43 = v77;
									continue 'l9;
								} else {
									break 'b10;
								}
							} else {
								break 'b10;
							}
						} else {
							break 'b10;
						}
					}
				} else {
					break 'b10;
				}
			}
			v60 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(8u32 as u32), a2), splat(6u32 as u32))));
			v63 = ldg_u32_o((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v36, v60), 1);
			v64 = fla((fp as u64).wrapping_add(7168), 4);
			v99 = (fp as u64).wrapping_add(7168);
			v65 = fla((fp as u64).wrapping_add(8192), 4);
			v100 = (fp as u64).wrapping_add(8192);
			v66 = { let c0: R<4> = splat64(a0 as u64); i252c83b62330e9b2(cx, fp.wrapping_add(9216), v36[0], v36[1], c0[0], c0[1], c0[2], c0[3], v63[0], v63[1], v99, v100) };
			v68 = ceq_r(v66, R([vdupq_n_u32(0); 2]));
			v69 = and_r(v36, v68);
			v70 = bsl_w(v69, splat64((0i64 as i64) as u64), v35);
			v71 = orr_r(v34, v69);
			v72 = bic_r(v36, v71);
			v73 = any(&v72);
			if v73 {
				v85 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(8192)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) };
				v86 = if66296d7d70a763d(cx, fp.wrapping_add(9216), v72[0], v72[1], a0, v85[0], v85[1]);
				v87 = fla((fp as u64).wrapping_add(8320), 4);
				v88 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(8320)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) };
				v92 = lda_u32_o(add64(v86, cat_w(add_r(v88, splat(324u32 as u32)), R([vdupq_n_u32(0); 2]))), v72);
				v94 = bsl_w(v72, cat_w(v92, R([vdupq_n_u32(0); 2])), v70);
				v41 = v94;
				break 'b8;
			} else {
				v41 = v70;
				break 'b8;
			}
		} else {
			v41 = v35;
			break 'b8;
		}
	}
	return v41;
}

