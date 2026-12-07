//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, improper_ctypes_definitions, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use rerail_ukl_lanes::x86::avx2::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::x86::avx2_w8::*;
use super::shared::*;

/// `ch_lower`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i9470ea353c771373(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: u64, a2: R<1>, a3: R<1>, a4: R<1>, a5: u64, a6: R<1>, a7: bool) -> R<1> {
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
	let mut v1517: u64;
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
	let mut v1279: R<1>;
	let mut v1280: bool;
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
	let mut v1284: R<1>;
	let mut v1290: R<1>;
	let mut v1296: R<1>;
	let mut v1302: R<1>;
	let mut v1308: R<1>;
	let mut v1314: R<1>;
	let mut v1320: R<1>;
	let mut v1326: R<1>;
	let mut v1330: R<1>;
	let mut v1332: R<1>;
	let mut v1333: R<1>;
	let mut v1336: R<1>;
	let mut v1337: R<1>;
	let mut v452: bool;
	let mut v455: R<1>;
	let mut v1338: R<1>;
	let mut v1339: bool;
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
	let mut v1342: R<1>;
	let mut v1348: R<1>;
	let mut v1354: R<1>;
	let mut v1360: R<1>;
	let mut v1366: R<1>;
	let mut v1372: R<1>;
	let mut v1378: R<1>;
	let mut v1384: R<1>;
	let mut v1385: u32;
	let mut v1386: R<1>;
	let mut v1387: R<1>;
	let mut v1388: R<1>;
	let mut v493: R<1>;
	let mut v495: R<1>;
	let mut v496: u32;
	let mut v497: R<1>;
	let mut v649: R<2>;
	let mut v1518: u64;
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
	let mut v1389: bool;
	let mut v498: bool;
	let mut v666: R<1>;
	let mut v667: R<1>;
	let mut v668: bool;
	let mut v1398: R<1>;
	let mut v1399: R<1>;
	let mut v1400: bool;
	let mut v1391: R<1>;
	let mut v1392: R<1>;
	let mut v1393: R<1>;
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
	let mut v1404: R<1>;
	let mut v1406: R<1>;
	let mut v1407: R<1>;
	let mut v1408: R<1>;
	let mut v1409: R<1>;
	let mut v1410: R<1>;
	let mut v1411: bool;
	let mut v1394: R<1>;
	let mut v1395: bool;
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
	let mut v1414: R<2>;
	let mut v1415: R<2>;
	let mut v1416: R<1>;
	let mut v1417: R<1>;
	let mut v1419: R<1>;
	let mut v1421: R<1>;
	let mut v1422: R<1>;
	let mut v1423: R<1>;
	let mut v1424: bool;
	let mut v1427: R<1>;
	let mut v1428: R<1>;
	let mut v1429: R<1>;
	let mut v1508: R<1>;
	let mut v1512: R<1>;
	let mut v1514: R<1>;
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
	let mut v1276: u32;
	let mut v1433: R<2>;
	let mut v1434: R<1>;
	let mut v1436: R<1>;
	let mut v1437: R<1>;
	let mut v1438: R<1>;
	let mut v1439: R<1>;
	let mut v1440: R<1>;
	let mut v1441: R<1>;
	let mut v1444: R<1>;
	let mut v1447: R<1>;
	let mut v1448: R<1>;
	let mut v1451: R<1>;
	let mut v1452: R<1>;
	let mut v1453: R<1>;
	let mut v1454: R<1>;
	let mut v1430: R<1>;
	let mut v1431: bool;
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
	let mut v1456: R<1>;
	let mut v1457: R<1>;
	let mut v1458: R<1>;
	let mut v1459: R<1>;
	let mut v1460: R<1>;
	let mut v1462: R<1>;
	let mut v1463: R<1>;
	let mut v1464: R<1>;
	let mut v1465: R<1>;
	let mut v1466: R<1>;
	let mut v1467: bool;
	let mut v1503: u32;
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
	let mut v1471: R<1>;
	let mut v1473: R<1>;
	let mut v1479: R<1>;
	let mut v1485: R<1>;
	let mut v1487: R<2>;
	let mut v1488: R<2>;
	let mut v1493: R<1>;
	let mut v1495: R<2>;
	let mut v1496: R<2>;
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
	let mut v864: bool;
	let mut v867: R<1>;
	let mut v868: R<1>;
	let mut v869: R<1>;
	let mut v870: R<1>;
	let mut v871: R<1>;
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
	let mut v878: R<1>;
	let mut v879: R<1>;
	let mut v880: R<1>;
	let mut v881: R<1>;
	let mut v882: R<1>;
	let mut v883: R<1>;
	let mut v884: R<1>;
	let mut v886: R<1>;
	let mut v888: R<1>;
	let mut v889: R<1>;
	let mut v891: R<1>;
	let mut v892: R<1>;
	let mut v895: R<1>;
	let mut v896: R<1>;
	let mut v897: R<1>;
	let mut v898: R<1>;
	let mut v899: R<1>;
	let mut v872: R<1>;
	let mut v873: R<1>;
	let mut v874: bool;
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
	let mut v900: bool;
	let mut v948: R<1>;
	let mut v951: R<1>;
	let mut v952: R<1>;
	let mut v953: bool;
	let mut v646: u32;
	let mut v838: u64;
	let mut v839: u32;
	let mut v841: bool;
	let mut v902: R<1>;
	let mut v905: R<1>;
	let mut v906: R<1>;
	let mut v907: R<1>;
	let mut v908: bool;
	let mut v957: R<1>;
	let mut v958: R<1>;
	let mut v959: bool;
	let mut v962: R<1>;
	let mut v963: R<1>;
	let mut v844: u32;
	let mut v847: R<1>;
	let mut v850: R<1>;
	let mut v911: R<1>;
	let mut v912: R<1>;
	let mut v913: bool;
	let mut v916: R<1>;
	let mut v1015: R<1>;
	let mut v1016: R<1>;
	let mut v1018: R<1>;
	let mut v1019: R<1>;
	let mut v1021: R<1>;
	let mut v1022: R<1>;
	let mut v1026: R<1>;
	let mut v1029: R<1>;
	let mut v965: R<1>;
	let mut v971: R<1>;
	let mut v973: R<2>;
	let mut v978: R<1>;
	let mut v984: R<1>;
	let mut v986: R<2>;
	let mut v988: R<1>;
	let mut v994: R<1>;
	let mut v996: R<2>;
	let mut v997: R<2>;
	let mut v1002: R<1>;
	let mut v1004: R<2>;
	let mut v1009: R<1>;
	let mut v1131: R<1>;
	let mut v1132: u32;
	let mut v1133: R<1>;
	let mut v851: R<1>;
	let mut v852: R<1>;
	let mut v853: R<1>;
	let mut v854: R<1>;
	let mut v855: bool;
	let mut v932: R<1>;
	let mut v933: R<1>;
	let mut v934: R<1>;
	let mut v935: bool;
	let mut v938: R<1>;
	let mut v919: R<1>;
	let mut v920: R<1>;
	let mut v921: R<1>;
	let mut v922: R<1>;
	let mut v925: R<1>;
	let mut v927: R<1>;
	let mut v928: R<1>;
	let mut v930: R<1>;
	let mut v1031: R<1>;
	let mut v1032: R<1>;
	let mut v1033: bool;
	let mut v1134: bool;
	let mut v857: u32;
	let mut v941: R<1>;
	let mut v942: R<1>;
	let mut v945: R<1>;
	let mut v939: R<1>;
	let mut v1035: R<2>;
	let mut v1037: R<1>;
	let mut v1038: R<1>;
	let mut v1039: R<1>;
	let mut v1040: R<1>;
	let mut v1041: bool;
	let mut v1044: R<1>;
	let mut v1153: R<1>;
	let mut v1154: R<1>;
	let mut v1155: bool;
	let mut v1136: R<1>;
	let mut v946: R<1>;
	let mut v1051: R<2>;
	let mut v1052: R<2>;
	let mut v1053: R<1>;
	let mut v1055: R<1>;
	let mut v1058: R<1>;
	let mut v1046: R<1>;
	let mut v1047: R<1>;
	let mut v1048: R<1>;
	let mut v1049: bool;
	let mut v1158: R<2>;
	let mut v1160: R<1>;
	let mut v1161: R<2>;
	let mut v1162: R<2>;
	let mut v1163: R<1>;
	let mut v1164: R<1>;
	let mut v1166: R<1>;
	let mut v1168: R<1>;
	let mut v1170: R<2>;
	let mut v1173: R<1>;
	let mut v1174: R<1>;
	let mut v1175: bool;
	let mut v1139: R<1>;
	let mut v1146: R<1>;
	let mut v1148: R<1>;
	let mut v1149: R<1>;
	let mut v1150: R<1>;
	let mut v1059: R<1>;
	let mut v1060: R<1>;
	let mut v1061: bool;
	let mut v1110: R<1>;
	let mut v1113: R<1>;
	let mut v1178: R<2>;
	let mut v1179: R<1>;
	let mut v1180: R<1>;
	let mut v1183: R<1>;
	let mut v1184: R<1>;
	let mut v1185: R<1>;
	let mut v1186: R<1>;
	let mut v1189: R<1>;
	let mut v1191: R<2>;
	let mut v1192: R<1>;
	let mut v1193: R<1>;
	let mut v1194: bool;
	let mut v1197: R<1>;
	let mut v1198: R<1>;
	let mut v1063: R<2>;
	let mut v1064: R<2>;
	let mut v1065: R<1>;
	let mut v1067: R<1>;
	let mut v1068: R<1>;
	let mut v1069: bool;
	let mut v1114: bool;
	let mut v1237: R<1>;
	let mut v1238: R<1>;
	let mut v1239: R<1>;
	let mut v1240: R<1>;
	let mut v1241: R<1>;
	let mut v1242: R<1>;
	let mut v1243: bool;
	let mut v1199: R<1>;
	let mut v1201: R<1>;
	let mut v1204: R<1>;
	let mut v1205: R<1>;
	let mut v1208: R<1>;
	let mut v1212: R<1>;
	let mut v1218: R<1>;
	let mut v1220: R<2>;
	let mut v1221: R<2>;
	let mut v1226: R<1>;
	let mut v1228: R<2>;
	let mut v1229: R<2>;
	let mut v1234: R<1>;
	let mut v1235: bool;
	let mut v1074: R<1>;
	let mut v1077: R<1>;
	let mut v1079: R<1>;
	let mut v1080: R<1>;
	let mut v1081: R<1>;
	let mut v1082: R<1>;
	let mut v1083: bool;
	let mut v1120: R<1>;
	let mut v1121: R<1>;
	let mut v1122: R<1>;
	let mut v1123: R<1>;
	let mut v1124: R<1>;
	let mut v1125: R<1>;
	let mut v1126: R<1>;
	let mut v1247: R<1>;
	let mut v1250: R<1>;
	let mut v1251: R<1>;
	let mut v1252: R<1>;
	let mut v1253: bool;
	let mut v1273: u32;
	let mut v1087: R<1>;
	let mut v1089: R<1>;
	let mut v1090: R<1>;
	let mut v1092: R<1>;
	let mut v1093: R<1>;
	let mut v1095: R<1>;
	let mut v1096: R<1>;
	let mut v1101: R<1>;
	let mut v1104: R<1>;
	let mut v1256: R<1>;
	let mut v1259: R<1>;
	let mut v1105: R<1>;
	let mut v1106: R<1>;
	let mut v1107: R<1>;
	let mut v1260: bool;
	let mut v1263: R<1>;
	let mut v1264: R<1>;
	let mut v1267: R<1>;
	let mut v1270: R<1>;
	'b4: {
		v24 = k;
		v34 = R([vdupq_n_u32(0); 1]);
		v36 = 0u32;
		v38 = 0i64;
		v58 = (((a0.wrapping_add(176u64) as u64)) as *const u32).read_unaligned();
		v60 = (((a0.wrapping_add(180u64) as u64)) as *const u32).read_unaligned();
		v61 = i5642bb552db40c69(cx, fp.wrapping_add(20480), v24, a0, a2);
		v63 = ceq_r(v61, splat(4294967295u32 as u32));
		v64 = and_r(v24, v63);
		v65 = bic_r(v24, v64);
		v66 = any(&v65);
		if v66 {
			v68 = i1d1fdd0ee77e41f2(cx, fp.wrapping_add(30208), v65, a0, splat(v58 as u32), a2);
			v69 = fla((fp as u64).wrapping_add(26880), 80);
			i9cb7ffde911b880e(cx, fp.wrapping_add(30208), v65, a0, v68);
			v71 = fla((fp as u64).wrapping_add(38912), 80);
			cpyb((fp as u64).wrapping_add(26880), (fp as u64).wrapping_add(38912), &v65, 80);
			v73 = i2ac8e2905bcdd4b0(cx, fp.wrapping_add(30208), v65, v69, a2, splat(0u32 as u32));
			v74 = i1d1fdd0ee77e41f2(cx, fp.wrapping_add(30208), v65, a0, splat(v58 as u32), a2);
			i9cb7ffde911b880e(cx, fp.wrapping_add(30208), v65, a0, v74);
			cpyb((fp as u64).wrapping_add(26880), (fp as u64).wrapping_add(38912), &v65, 80);
			v77 = i2ac8e2905bcdd4b0(cx, fp.wrapping_add(30208), v65, v69, a2, splat(1u32 as u32));
			v78 = i1d1fdd0ee77e41f2(cx, fp.wrapping_add(30208), v65, a0, splat(v58 as u32), a2);
			i9cb7ffde911b880e(cx, fp.wrapping_add(30208), v65, a0, v78);
			cpyb((fp as u64).wrapping_add(26880), (fp as u64).wrapping_add(38912), &v65, 80);
			v81 = i2ac8e2905bcdd4b0(cx, fp.wrapping_add(30208), v65, v69, a2, splat(2u32 as u32));
			v82 = ied98a8cfa9e9b81a(cx, fp.wrapping_add(20480), v65, a0, a1, v73, v77);
			v84 = (((a1.wrapping_add(436u64) as u64)) as *const u32).read_unaligned();
			v85 = (v84 as i64);
			v87 = (((a1.wrapping_add(432u64) as u64)) as *const u32).read_unaligned();
			v88 = (v87 as i64);
			v90 = (((a1.wrapping_add(440u64) as u64)) as *const u32).read_unaligned();
			v91 = (v90 as i64);
			v92 = fla((fp as u64).wrapping_add(12288), 4);
			v1517 = (fp as u64).wrapping_add(12288);
			v93 = i6618534ab3208412(cx, fp.wrapping_add(20480), v65, a0, v73, v77, true, (0i64 as i64), (0i64 as i64));
			{ let v = v93; { let o: R<1> = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(12288)).wrapping_add(0) as *const u32).add(8 * r)) }]); let w: R<1> = bsl_r(v65, v, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(12288)).wrapping_add(0) as *mut u32).add(8 * r), w.0[r]); } } }
			(v99, v100, v101, v102, v103, v104, v105, v106) = (v65, splat64((0i64 as i64) as u64), splat64((0i64 as i64) as u64), splat(if true { u32::MAX } else { 0 }), splat(0u32 as u32), splat(4294967295u32 as u32), splat(0u32 as u32), splat(4294967295u32 as u32));
			'l3: loop {
				'b9: {
					v107 = any(&v99);
					if v107 {
						v184 = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(12288)).wrapping_add(0) as *const u32).add(8 * r)) }]);
						v186 = cne_r(v184, splat(4294967295u32 as u32));
						v187 = and_r(v99, v186);
						v188 = any(&v187);
						if v188 {
							v191 = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(12288)).wrapping_add(0) as *const u32).add(8 * r)) }]);
							v192 = i1d1fdd0ee77e41f2(cx, fp.wrapping_add(37888), v187, a0, splat(v60 as u32), v191);
							v193 = fla((fp as u64).wrapping_add(34560), 80);
							i9cb7ffde911b880e(cx, fp.wrapping_add(37888), v187, a0, v192);
							v195 = fla((fp as u64).wrapping_add(46592), 80);
							cpyb((fp as u64).wrapping_add(34560), (fp as u64).wrapping_add(46592), &v187, 80);
							v197 = i2ac8e2905bcdd4b0(cx, fp.wrapping_add(37888), v187, v193, v191, splat(2u32 as u32));
							v198 = bsl_w(v187, v197, v100);
							v199 = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(12288)).wrapping_add(0) as *const u32).add(8 * r)) }]);
							v200 = i1d1fdd0ee77e41f2(cx, fp.wrapping_add(37888), v187, a0, splat(v60 as u32), v199);
							i9cb7ffde911b880e(cx, fp.wrapping_add(37888), v187, a0, v200);
							cpyb((fp as u64).wrapping_add(34560), (fp as u64).wrapping_add(46592), &v187, 80);
							v203 = i2ac8e2905bcdd4b0(cx, fp.wrapping_add(37888), v187, v193, v199, splat(3u32 as u32));
							v204 = bsl_w(v187, v203, v101);
							v205 = bsl_r(v187, splat(if false { u32::MAX } else { 0 }), v102);
							v206 = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(12288)).wrapping_add(0) as *const u32).add(8 * r)) }]);
							v207 = i1d1fdd0ee77e41f2(cx, fp.wrapping_add(30208), v187, a0, splat(v60 as u32), v206);
							i9cb7ffde911b880e(cx, fp.wrapping_add(30208), v187, a0, v207);
							cpyb((fp as u64).wrapping_add(26880), (fp as u64).wrapping_add(38912), &v187, 80);
							v210 = i2ac8e2905bcdd4b0(cx, fp.wrapping_add(30208), v187, v69, v206, splat(4u32 as u32));
							v211 = i52b4a07ff3b4ea73(cx, fp.wrapping_add(20480), v187, a1, v210);
							v213 = ceq_r(v211, R([vdupq_n_u32(0); 1]));
							v214 = and_r(v187, v213);
							v216 = bsl_r(v214, add_r(v103, splat(1u32 as u32)), v103);
							v217 = cgt_r(a3, splat(0u32 as u32));
							v220 = and_r(v217, ceq_r(v216, a3));
							v221 = and_r(v214, v220);
							v222 = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(12288)).wrapping_add(0) as *const u32).add(8 * r)) }]);
							v223 = bsl_r(v221, v222, v104);
							v224 = bsl_r(v221, v105, v106);
							v226 = bsl_r(v187, add_r(v105, splat(1u32 as u32)), v105);
							v227 = bic_r(v187, v64);
							v228 = any(&v227);
							if v228 {
								v231 = i2a9d2857c5883739(cx, fp.wrapping_add(20480), v227, a0, v73, v77, v205, v198, v204);
								{ let v = v231; { let o: R<1> = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(12288)).wrapping_add(0) as *const u32).add(8 * r)) }]); let w: R<1> = bsl_r(v227, v, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(12288)).wrapping_add(0) as *mut u32).add(8 * r), w.0[r]); } } }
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
					v118 = if5eeedc307e8222c(cx, fp.wrapping_add(20480), v65, a0, v73, v77, v117, v117);
					v119 = add_r(a4, splat(0u32 as u32));
					v121 = add64(splat64(a1 as u64), cat_w(v119, R([vdupq_n_u32(0); 1])));
					stg_u32_o((0u64.wrapping_add((a1 as u64))) as *mut u8, v119, 1, v65, (lo::<1, 2>(v73)));
					v124 = add_r(a4, splat(4u32 as u32));
					v126 = add64(splat64(a1 as u64), cat_w(v124, R([vdupq_n_u32(0); 1])));
					stg_u32_o((0u64.wrapping_add((a1 as u64))) as *mut u8, v124, 1, v65, (lo::<1, 2>(v77)));
					v129 = add_r(a4, splat(8u32 as u32));
					v131 = add64(splat64(a1 as u64), cat_w(v129, R([vdupq_n_u32(0); 1])));
					v132 = lo::<1, 2>(v81);
					stg_u32_o((0u64.wrapping_add((a1 as u64))) as *mut u8, v129, 1, v65, v132);
					v134 = add_r(a4, splat(12u32 as u32));
					v136 = add64(splat64(a1 as u64), cat_w(v134, R([vdupq_n_u32(0); 1])));
					v137 = i7663bdebe4d25e39(cx, fp.wrapping_add(20480), v65, a0, v73);
					stg_u32_o((0u64.wrapping_add((a1 as u64))) as *mut u8, v134, 1, v65, v137);
					v139 = add_r(a4, splat(16u32 as u32));
					stg_u32_o((0u64.wrapping_add((a1 as u64))) as *mut u8, v139, 1, v65, v110);
					v143 = add_r(a4, splat(20u32 as u32));
					v145 = add64(splat64(a1 as u64), cat_w(v143, R([vdupq_n_u32(0); 1])));
					v146 = v82;
					v147 = bic_r(v65, v146);
					v148 = v116;
					v149 = bic_r(v147, v148);
					stg_u32_o((0u64.wrapping_add((a1 as u64))) as *mut u8, v143, 1, v65, bsl_r(v147, bsl_r(v149, splat(1u32 as u32), splat(2u32 as u32)), splat(0u32 as u32)));
					v153 = add_r(a4, splat(24u32 as u32));
					v155 = add64(splat64(a1 as u64), cat_w(v153, R([vdupq_n_u32(0); 1])));
					v156 = bic_r(v65, v148);
					stg_u32_o((0u64.wrapping_add((a1 as u64))) as *mut u8, v153, 1, v65, add_r(v111, bsl_r(v156, splat(0u32 as u32), splat(1u32 as u32))));
					v160 = add_r(a4, splat(28u32 as u32));
					v162 = add64(splat64(a1 as u64), cat_w(v160, R([vdupq_n_u32(0); 1])));
					{ let i = words1(v160); stj_u32(v65, splat(0u32 as u32), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
					v164 = add_r(a4, splat(32u32 as u32));
					stg_u32_o((0u64.wrapping_add((a1 as u64))) as *mut u8, v164, 1, v65, v118);
					v168 = add_r(a4, splat(36u32 as u32));
					stg_u32_o((0u64.wrapping_add((a1 as u64))) as *mut u8, v168, 1, v65, a2);
					v172 = add_r(a4, splat(40u32 as u32));
					stg_u32_o((0u64.wrapping_add((a1 as u64))) as *mut u8, v172, 1, v65, a3);
					v176 = add_r(a4, splat(44u32 as u32));
					stg_u32_o((0u64.wrapping_add((a1 as u64))) as *mut u8, v176, 1, v65, splat(0u32 as u32));
					{ let v = splat(0u32 as u32); { let o: R<1> = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(12288)).wrapping_add(0) as *const u32).add(8 * r)) }]); let w: R<1> = bsl_r(v65, v, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(12288)).wrapping_add(0) as *mut u32).add(8 * r), w.0[r]); } } }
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
											v292 = iddad33bc7a388b30(cx, fp.wrapping_add(20480), v287, a0, v73, v77, v117, v117, ((v273 as i64)));
											v294 = ceq_r(v292, splat(4294967295u32 as u32));
											v295 = and_r(v287, v294);
											v296 = bsl_r(v295, splat(8u32 as u32), v274);
											v297 = orr_r(v275, v295);
											v298 = bic_r(v287, v297);
											v299 = any(&v298);
											if v299 {
												'b38: {
													v302 = cat_w(v292, R([vdupq_n_u32(0); 1]));
													v303 = fla((fp as u64).wrapping_add(13824), 8);
													v304 = i486b472c0c5dfb87(cx, fp.wrapping_add(20480), v298, splat64(a0 as u64), v73, v302, v303);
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
														v325 = ld64n((fp as u64).wrapping_add(13824) as u64);
														v326 = iab6aa1a725d3dd8d(cx, fp.wrapping_add(20480), v314, splat64(a1 as u64), a4, splat(v306 as u32), v325);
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
													v383 = ld64n((fp as u64).wrapping_add(13824) as u64);
													{ let i = words1(v380); stj_u32(v355, (lo::<1, 2>(v383)), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
													v387 = 4u32.wrapping_mul(v306.wrapping_add(3u32));
													v388 = add_r(a4, splat(v387 as u32));
													v390 = add64(splat64(a1 as u64), cat_w(v388, R([vdupq_n_u32(0); 1])));
													v391 = ld64n((fp as u64).wrapping_add(13824) as u64);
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
								stg_u32_o((0u64.wrapping_add((a1 as u64))) as *mut u8, v401, 1, v282, v280);
								v408 = bsl_r(v282, add_r(splat(12u32 as u32), add_r(splat(8u32 as u32), mul_r(splat(4u32 as u32), v118))), splat(12u32 as u32));
								{ let v = splat(1u32 as u32); { let o: R<1> = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(12288)).wrapping_add(0) as *const u32).add(8 * r)) }]); let w: R<1> = bsl_r(v282, v, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(12288)).wrapping_add(0) as *mut u32).add(8 * r), w.0[r]); } } }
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
																	v522 = i61d0a5d4bd53e942(cx, fp.wrapping_add(20480), v518, a0, v73, v77, v496);
																	v523 = i665686cd6afb3e56(cx, fp.wrapping_add(20480), v518, splat64(a0 as u64), splat64(a1 as u64), a4, v418, v73, v77, v522, v82, v116, v81);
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
														v573 = i32544c18f90df8b6(cx, fp.wrapping_add(20480), v548, a0, v73, v77, v542);
														v574 = i1d1fdd0ee77e41f2(cx, fp.wrapping_add(30208), v548, a0, splat(v60 as u32), v573);
														i9cb7ffde911b880e(cx, fp.wrapping_add(30208), v548, a0, v574);
														cpyb((fp as u64).wrapping_add(26880), (fp as u64).wrapping_add(38912), &v548, 80);
														v577 = i2ac8e2905bcdd4b0(cx, fp.wrapping_add(30208), v548, v69, v573, splat(4u32 as u32));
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
																				v620 = i32544c18f90df8b6(cx, fp.wrapping_add(20480), v615, a0, v73, v77, v612);
																				v621 = i1d1fdd0ee77e41f2(cx, fp.wrapping_add(30208), v615, a0, splat(v60 as u32), v620);
																				i9cb7ffde911b880e(cx, fp.wrapping_add(30208), v615, a0, v621);
																				cpyb((fp as u64).wrapping_add(26880), (fp as u64).wrapping_add(38912), &v615, 80);
																				v624 = i2ac8e2905bcdd4b0(cx, fp.wrapping_add(30208), v615, v69, v620, splat(4u32 as u32));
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
										v460 = i32544c18f90df8b6(cx, fp.wrapping_add(20480), v434, a0, v73, v77, v455);
										v461 = fla((fp as u64).wrapping_add(13824), 8);
										v462 = i1d1fdd0ee77e41f2(cx, fp.wrapping_add(37888), v434, a0, splat(v60 as u32), v460);
										v463 = fla((fp as u64).wrapping_add(34560), 80);
										i9cb7ffde911b880e(cx, fp.wrapping_add(37888), v434, a0, v462);
										v465 = fla((fp as u64).wrapping_add(46592), 80);
										cpyb((fp as u64).wrapping_add(34560), (fp as u64).wrapping_add(46592), &v434, 80);
										v467 = i2ac8e2905bcdd4b0(cx, fp.wrapping_add(37888), v434, v463, v460, splat(2u32 as u32));
										{ let o = ld64n((fp as u64).wrapping_add(13824) as u64); st64n((fp as u64).wrapping_add(13824) as u64, bsl_w(v434, v467, o)); }
										v469 = i1d1fdd0ee77e41f2(cx, fp.wrapping_add(37888), v434, a0, splat(v60 as u32), v460);
										i9cb7ffde911b880e(cx, fp.wrapping_add(37888), v434, a0, v469);
										cpyb((fp as u64).wrapping_add(34560), (fp as u64).wrapping_add(46592), &v434, 80);
										v472 = i2ac8e2905bcdd4b0(cx, fp.wrapping_add(37888), v434, v463, v460, splat(3u32 as u32));
										v473 = i1d1fdd0ee77e41f2(cx, fp.wrapping_add(30208), v434, a0, splat(v60 as u32), v460);
										i9cb7ffde911b880e(cx, fp.wrapping_add(30208), v434, a0, v473);
										cpyb((fp as u64).wrapping_add(26880), (fp as u64).wrapping_add(38912), &v434, 80);
										v476 = i2ac8e2905bcdd4b0(cx, fp.wrapping_add(30208), v434, v69, v460, splat(4u32 as u32));
										v477 = i1d1fdd0ee77e41f2(cx, fp.wrapping_add(30208), v434, a0, splat(v60 as u32), v460);
										i9cb7ffde911b880e(cx, fp.wrapping_add(30208), v434, a0, v477);
										cpyb((fp as u64).wrapping_add(26880), (fp as u64).wrapping_add(38912), &v434, 80);
										v480 = i2ac8e2905bcdd4b0(cx, fp.wrapping_add(30208), v434, v69, v460, splat(5u32 as u32));
										v481 = ld64n((fp as u64).wrapping_add(13824) as u64);
										v482 = i602cfddbf2085d84(cx, fp.wrapping_add(20480), v434, a0, v73, v77, v481, v472);
										v484 = eq64(v476, splat64(v91 as u64));
										v485 = and_r(v434, v484);
										v486 = any(&v485);
										if v486 {
											v649 = fla((fp as u64).wrapping_add(15104), 4);
											v1518 = (fp as u64).wrapping_add(15104);
											{ let v = v418; { let o: R<1> = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(15104)).wrapping_add(0) as *const u32).add(8 * r)) }]); let w: R<1> = bsl_r(v485, v, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(15104)).wrapping_add(0) as *mut u32).add(8 * r), w.0[r]); } } }
											v651 = i0ede1b2a276b14d1(cx, fp.wrapping_add(20480), v485, splat64(a0 as u64), splat64(a1 as u64), a4, v418, v73, v77, v460, v1517, v1518);
											v653 = cne_r(v651, splat(0u32 as u32));
											v654 = and_r(v485, v653);
											v655 = bsl_r(v654, v651, v420);
											v656 = orr_r(v419, v654);
											v657 = bic_r(v485, v656);
											v658 = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(15104)).wrapping_add(0) as *const u32).add(8 * r)) }]);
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
																v725 = i361ea9b480f62cb3(cx, fp.wrapping_add(20480), v719, a0, v73, v77, v723, v472, splat64(((v701 as i64)) as u64));
																v727 = ceq_r(v725, splat(4294967295u32 as u32));
																v728 = and_r(v719, v727);
																v729 = bsl_r(v728, splat(8u32 as u32), v702);
																v730 = orr_r(v703, v728);
																v731 = bic_r(v719, v730);
																v732 = any(&v731);
																if v732 {
																	v735 = cat_w(v725, R([vdupq_n_u32(0); 1]));
																	v736 = fla((fp as u64).wrapping_add(16640), 8);
																	v737 = i486b472c0c5dfb87(cx, fp.wrapping_add(20480), v731, splat64(a0 as u64), v73, v735, v736);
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
																				v761 = iab6aa1a725d3dd8d(cx, fp.wrapping_add(20480), v756, splat64(a1 as u64), a4, v664, v760);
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
															v783 = i067df48eef16ca5c(cx, fp.wrapping_add(20480), v779, a1, v480, v482);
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
																	v878 = and_r(ceq_r(v685, R([vdupq_n_u32(0); 1])), v711);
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
																	v905 = orr_r(v711, and_r(v902, ceq_r(v116, R([vdupq_n_u32(0); 1]))));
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
																						v941 = i1f4191b005f6f7bb(cx, fp.wrapping_add(20480), v934, splat64(a0 as u64), v480);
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
																			v1037 = i361ea9b480f62cb3(cx, fp.wrapping_add(20480), v1032, a0, v73, v77, v1035, v472, cat_w(v1029, R([vdupq_n_u32(0); 1])));
																			v1038 = cne_r(v1037, splat(4294967295u32 as u32));
																			v1039 = v1038;
																			v1040 = and_r(v1032, v1039);
																			v1041 = any(&v1040);
																			if v1041 {
																				v1051 = cat_w(v1037, R([vdupq_n_u32(0); 1]));
																				v1052 = fla((fp as u64).wrapping_add(18432), 8);
																				v1053 = i486b472c0c5dfb87(cx, fp.wrapping_add(20480), v1040, splat64(a0 as u64), v73, v1051, v1052);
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
																			v1065 = iab6aa1a725d3dd8d(cx, fp.wrapping_add(20480), v1060, splat64(a1 as u64), a4, v664, v1064);
																			v1067 = cne_r(v1065, splat(4294967295u32 as u32));
																			v1068 = and_r(v1060, v1067);
																			v1069 = any(&v1068);
																			if v1069 {
																				'b221: {
																					v1074 = add_r(a4, mul_r(splat(4u32 as u32), add_r(v1065, splat(1u32 as u32))));
																					v1077 = ld_u32((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v1068, v1074), 1);
																					v1079 = and_r(R([{ let r = 0usize; vshlq_u32(v1077.0[r], vdupq_n_s32(-(((8u32 as u32) % 32) as i32))) }]), splat(255u32 as u32));
																					v1080 = clt_r(v1079, splat(6u32 as u32));
																					v1081 = v1080;
																					v1082 = and_r(v1068, v1081);
																					v1083 = any(&v1082);
																					if v1083 {
																						v1087 = and_r(R([{ let r = 0usize; vshlq_u32(v1077.0[r], vdupq_n_s32(-(((16u32 as u32) % 32) as i32))) }]), splat(255u32 as u32));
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
																	v1120 = orr_r(ceq_r(and_r(v82, ceq_r(v787, splat(6u32 as u32))), R([vdupq_n_u32(0); 1])), v685);
																	v1121 = and_r(v1048, v1120);
																	v1122 = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(12288)).wrapping_add(0) as *const u32).add(8 * r)) }]);
																	v1123 = bsl_r(v1121, v1122, splat(4294967295u32 as u32));
																	v1124 = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(12288)).wrapping_add(0) as *const u32).add(8 * r)) }]);
																	v1125 = bsl_r(v1121, v1124, v1113);
																	v1126 = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(12288)).wrapping_add(0) as *const u32).add(8 * r)) }]);
																	{ let v = add_r(v1126, splat(1u32 as u32)); { let o: R<1> = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(12288)).wrapping_add(0) as *const u32).add(8 * r)) }]); let w: R<1> = bsl_r(v1121, v, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(12288)).wrapping_add(0) as *mut u32).add(8 * r), w.0[r]); } } }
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
														{ let i = words1(v965); stj_u32(v873, v868, |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
														v971 = add_r(a4, mul_r(splat(4u32 as u32), add_r(v664, splat(1u32 as u32))));
														v973 = add64(splat64(a1 as u64), cat_w(v971, R([vdupq_n_u32(0); 1])));
														{ let i = words1(v971); stj_u32(v873, (lo::<1, 2>(v480)), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
														v978 = add_r(a4, mul_r(splat(4u32 as u32), add_r(v664, splat(2u32 as u32))));
														{ let i = words1(v978); stj_u32(v873, v482, |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
														v984 = add_r(a4, mul_r(splat(4u32 as u32), add_r(v664, splat(3u32 as u32))));
														v986 = add64(splat64(a1 as u64), cat_w(v984, R([vdupq_n_u32(0); 1])));
														v988 = orr_r(v869, R([{ let r = 0usize; vshlq_u32(v698.0[r], vdupq_n_s32((((8u32 as u32) % 32) as i32))) }]));
														{ let i = words1(v984); stj_u32(v873, orr_r(v988, R([{ let r = 0usize; vshlq_u32(v870.0[r], vdupq_n_s32((((16u32 as u32) % 32) as i32))) }])), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
														v994 = add_r(a4, mul_r(splat(4u32 as u32), add_r(v664, splat(4u32 as u32))));
														v996 = add64(splat64(a1 as u64), cat_w(v994, R([vdupq_n_u32(0); 1])));
														v997 = ld64n((fp as u64).wrapping_add(13824) as u64);
														{ let i = words1(v994); stj_u32(v873, (lo::<1, 2>(v997)), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
														v1002 = add_r(a4, mul_r(splat(4u32 as u32), add_r(v664, splat(5u32 as u32))));
														v1004 = add64(splat64(a1 as u64), cat_w(v1002, R([vdupq_n_u32(0); 1])));
														{ let i = words1(v1002); stj_u32(v873, (lo::<1, 2>(v472)), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
														v1009 = add_r(a4, mul_r(splat(4u32 as u32), add_r(v664, splat(6u32 as u32))));
														{ let i = words1(v1009); stj_u32(v873, v962, |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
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
																			v1160 = i361ea9b480f62cb3(cx, fp.wrapping_add(20480), v1154, a0, v73, v77, v1158, v472, splat64(((v1132 as i64)) as u64));
																			v1161 = cat_w(v1160, R([vdupq_n_u32(0); 1]));
																			v1162 = fla((fp as u64).wrapping_add(18432), 8);
																			v1163 = i486b472c0c5dfb87(cx, fp.wrapping_add(20480), v1154, splat64(a0 as u64), v73, v1161, v1162);
																			v1164 = add_r(v664, splat(8u32 as u32));
																			v1166 = add_r(v1164, splat(4u32.wrapping_mul(v1132) as u32));
																			v1168 = add_r(a4, mul_r(splat(4u32 as u32), v1166));
																			v1170 = add64(splat64(a1 as u64), cat_w(v1168, R([vdupq_n_u32(0); 1])));
																			{ let i = words1(v1168); stj_u32(v1154, splat(0u32 as u32), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																			v1173 = ceq_r(v1163, splat(1u32 as u32));
																			v1174 = and_r(v1154, v1173);
																			v1175 = any(&v1174);
																			if v1175 {
																				v1178 = ld64n((fp as u64).wrapping_add(18432) as u64);
																				v1179 = iab6aa1a725d3dd8d(cx, fp.wrapping_add(20480), v1174, splat64(a1 as u64), a4, v1166, v1178);
																				v1180 = cne_r(v1179, splat(4294967295u32 as u32));
																				v1183 = and_r(v1180, cge_r(v1179, v664));
																				v1184 = and_r(v1174, v1183);
																				v1185 = bic_r(v1174, v1183);
																				v1186 = bsl_r(v1184, splat(3u32 as u32), v1163);
																				v1189 = add_r(a4, mul_r(splat(4u32 as u32), add_r(v1179, splat(1u32 as u32))));
																				v1191 = add64(splat64(a1 as u64), cat_w(v1189, R([vdupq_n_u32(0); 1])));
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
																							v1267 = orr_r(v963, R([{ let r = 0usize; vshlq_u32(bsl_r(v1264, v787, splat(254u32 as u32)).0[r], vdupq_n_s32((((8u32 as u32) % 32) as i32))) }]));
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
																		{ let i = words1(v1168); stj_u32(v1154, v1197, |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																		v1212 = add_r(a4, mul_r(splat(4u32 as u32), add_r(v1166, splat(1u32 as u32))));
																		{ let i = words1(v1212); stj_u32(v1154, v1198, |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																		v1218 = add_r(a4, mul_r(splat(4u32 as u32), add_r(v1166, splat(2u32 as u32))));
																		v1220 = add64(splat64(a1 as u64), cat_w(v1218, R([vdupq_n_u32(0); 1])));
																		v1221 = ld64n((fp as u64).wrapping_add(18432) as u64);
																		{ let i = words1(v1218); stj_u32(v1154, (lo::<1, 2>(v1221)), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																		v1226 = add_r(a4, mul_r(splat(4u32 as u32), add_r(v1166, splat(3u32 as u32))));
																		v1228 = add64(splat64(a1 as u64), cat_w(v1226, R([vdupq_n_u32(0); 1])));
																		v1229 = ld64n((fp as u64).wrapping_add(18432) as u64);
																		{ let i = words1(v1226); stj_u32(v1154, (lo::<1, 2>(shr64(v1229, (32u64 as u32) % 64))), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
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
															{ let i = words1(v1139); stj_u32(v873, v1136, |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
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
									v1330 = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(12288)).wrapping_add(0) as *const u32).add(8 * r)) }]);
									{ let i = words1(v160); stj_u32(v1279, v1330, |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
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
													v1404 = iddad33bc7a388b30(cx, fp.wrapping_add(20480), v1399, a0, v73, v77, v117, v117, ((v1385 as i64)));
													v1406 = ceq_r(v1404, splat(4294967295u32 as u32));
													v1407 = and_r(v1399, v1406);
													v1408 = bsl_r(v1407, splat(8u32 as u32), v1386);
													v1409 = orr_r(v1387, v1407);
													v1410 = bic_r(v1399, v1409);
													v1411 = any(&v1410);
													if v1411 {
														'b96: {
															v1414 = cat_w(v1404, R([vdupq_n_u32(0); 1]));
															v1415 = fla((fp as u64).wrapping_add(13824), 8);
															v1416 = i486b472c0c5dfb87(cx, fp.wrapping_add(20480), v1410, splat64(a0 as u64), v73, v1414, v1415);
															v1417 = add_r(v427, splat(8u32 as u32));
															v1419 = add_r(v1417, splat(4u32.wrapping_mul(v1385) as u32));
															v1421 = ceq_r(v1416, splat(1u32 as u32));
															v1422 = and_r(v1410, v1421);
															v1423 = bic_r(v1410, v1421);
															v1424 = any(&v1422);
															if v1424 {
																v1433 = ld64n((fp as u64).wrapping_add(13824) as u64);
																v1434 = iab6aa1a725d3dd8d(cx, fp.wrapping_add(20480), v1422, splat64(a1 as u64), a4, v427, v1433);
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
															{ let i = words1(v1473); stj_u32(v1466, v1451, |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
															v1479 = add_r(a4, mul_r(splat(4u32 as u32), add_r(v1419, splat(1u32 as u32))));
															{ let i = words1(v1479); stj_u32(v1466, v1454, |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
															v1485 = add_r(a4, mul_r(splat(4u32 as u32), add_r(v1419, splat(2u32 as u32))));
															v1487 = add64(splat64(a1 as u64), cat_w(v1485, R([vdupq_n_u32(0); 1])));
															v1488 = ld64n((fp as u64).wrapping_add(13824) as u64);
															{ let i = words1(v1485); stj_u32(v1466, (lo::<1, 2>(v1488)), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
															v1493 = add_r(a4, mul_r(splat(4u32 as u32), add_r(v1419, splat(3u32 as u32))));
															v1495 = add64(splat64(a1 as u64), cat_w(v1493, R([vdupq_n_u32(0); 1])));
															v1496 = ld64n((fp as u64).wrapping_add(13824) as u64);
															{ let i = words1(v1493); stj_u32(v1466, (lo::<1, 2>(shr64(v1496, (32u64 as u32) % 64))), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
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
										v1512 = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(12288)).wrapping_add(0) as *const u32).add(8 * r)) }]);
										{ let i = words1(v160); stj_u32(v1394, v1512, |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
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

/// `wv_below`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i947a7349a76e4057(cx: &Cx, fp: *mut u8, k: R<1>, a0: R<2>, a1: R<2>, a2: R<1>, a3: R<1>) {
	let mut v1: R<1>;
	let mut v16: R<1>;
	let mut v17: R<1>;
	let mut v18: R<1>;
	let mut v19: bool;
	let mut v21: R<2>;
	let mut v22: R<2>;
	let mut v24: R<2>;
	let mut v25: R<1>;
	let mut v26: R<1>;
	let mut v27: R<1>;
	let mut v28: R<1>;
	let mut v29: R<2>;
	let mut v30: R<1>;
	let mut v33: R<1>;
	let mut v36: R<1>;
	let mut v37: R<1>;
	let mut v38: R<1>;
	let mut v39: bool;
	let mut v42: R<2>;
	let mut v49: R<1>;
	let mut v50: R<1>;
	let mut v52: R<1>;
	let mut v54: R<2>;
	'b3: {
		v1 = k;
		v16 = cne_r(a3, splat(4294967295u32 as u32));
		v17 = v16;
		v18 = and_r(v1, v17);
		v19 = any(&v18);
		if v19 {
			v21 = add64(a0, splat64(208u64 as u64));
			v22 = fla((fp as u64).wrapping_add(10752), 56);
			cpy(at((fp as u64).wrapping_add(10752), iota(0), 56), l64(v21), &v18, 56);
			v24 = fla((fp as u64).wrapping_add(10804), 56);
			v25 = ld_u32(((fp as u64).wrapping_add(10804)) as *const u8, iota(0), 56);
			v26 = ceq_r(v25, splat(4u32 as u32));
			v27 = v26;
			v28 = and_r(v18, v27);
			v29 = fla((fp as u64).wrapping_add(10796), 56);
			v30 = ld_u32(((fp as u64).wrapping_add(10796)) as *const u8, iota(0), 56);
			v33 = bsl_r(v18, and_r(v26, ceq_r(v30, splat(1u32 as u32))), v16);
			v36 = v33;
			break 'b3;
		} else {
			v36 = v16;
			break 'b3;
		}
	}
	v37 = v36;
	v38 = and_r(v1, v37);
	v39 = any(&v38);
	if v39 {
		v42 = lda_u64(add64(a0, splat64(184u64 as u64)), v38);
		v49 = lda_u32_o(add64(v42, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(8u32 as u32), a2), splat(1u32 as u32)))), R([vdupq_n_u32(0); 1]))), v38);
		v50 = sub_r(v49, splat(1u32 as u32));
		v52 = lda_u32(add64(a0, splat64(256u64 as u64)), v38);
		v54 = add64(cat_w(v52, R([vdupq_n_u32(0); 1])), splat64((1i64 as i64) as u64));
		sta_u32(add64(a1, splat64(352u64 as u64)), v38, v50);
		sta_u64(add64(a1, splat64(360u64 as u64)), v38, v54);
		return ;
	} else {
		return ;
	}
}

/// `clif_f17_number`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i949cf866e6030abe(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: u64, a2: u64, a3: R<1>) -> R<1> {
	let mut v1: R<1>;
	let mut v10: u32;
	let mut v17: u32;
	let mut v18: R<2>;
	let mut v19: R<1>;
	let mut v24: u32;
	let mut v26: R<1>;
	let mut v27: R<1>;
	let mut v28: R<1>;
	let mut v29: bool;
	let mut v31: R<1>;
	let mut v36: u32;
	let mut v38: R<1>;
	let mut v43: R<1>;
	let mut v44: R<1>;
	let mut v45: R<1>;
	let mut v41: R<1>;
	let mut v46: bool;
	let mut v48: R<1>;
	let mut v49: u32;
	let mut v51: R<1>;
	let mut v52: R<1>;
	let mut v53: u32;
	let mut v54: u32;
	let mut v55: R<1>;
	let mut v56: R<1>;
	let mut v59: R<1>;
	'b4: {
		v1 = k;
		v10 = 0u32;
		v17 = (((a1.wrapping_add((((28u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
		v18 = i01667877b2b53005(cx, fp.wrapping_add(2048), v1, a0, v17, a3, 1u32);
		v19 = lo::<1, 2>(v18);
		v24 = (((a1.wrapping_add((((76u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
		v26 = clt_r(v19, splat(v24 as u32));
		v27 = and_r(v1, v26);
		v28 = bic_r(v1, v27);
		v29 = any(&v28);
		if v29 {
			v31 = sub_r(v19, splat(v24 as u32));
			v36 = (((a1.wrapping_add((((80u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v38 = add_r(splat(v24 as u32), mul_r(v31, splat(v36 as u32)));
			(v43, v44, v45) = (v28, v28, splat(v10 as u32));
			'l3: loop {
				v46 = any(&v43);
				if v46 {
					v48 = iota(cx.lid0 % 32);
					v49 = (words1(v48)[first(&v43) & 7] as u32);
					v51 = ceq_r(v48, splat(v49 as u32));
					v52 = and_r(v43, v51);
					v53 = (words1(a3)[first(&v52) & 7] as u32);
					v54 = i75292d8800a24250(cx, fp.wrapping_add(2048), v52, a0, a1, a2, 0u32, v53);
					v55 = bsl_r(v52, splat(v54 as u32), v45);
					v56 = bic_r(v43, v52);
					(v43, v44, v45) = (v56, v52, v55);
					continue 'l3;
				} else {
					v59 = bsl_r(v28, add_r(v38, v45), v19);
					v41 = v59;
					break 'b4;
				}
			}
		} else {
			v41 = v19;
			break 'b4;
		}
	}
	return v41;
}

/// `plan_lines_fold_items_inner`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i94db16893a103ad6(cx: &Cx, fp: *mut u8, k: R<1>, a27: R<1>) {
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
	let mut v8: R<1>;
	let mut v43: u32;
	let mut v44: u32;
	let mut v46: u32;
	let mut v48: u32;
	let mut v49: u64;
	let mut v50: u64;
	let mut v52: u64;
	let mut v56: R<1>;
	let mut v57: R<1>;
	let mut v58: R<1>;
	let mut v59: bool;
	let mut v64: u64;
	let mut v66: u64;
	let mut v79: u32;
	let mut v85: u64;
	let mut v86: u64;
	let mut v87: u64;
	let mut v92: u32;
	let mut v93: bool;
	let mut v103: u32;
	let mut v104: bool;
	let mut v107: R<1>;
	let mut v118: R<1>;
	let mut v114: u32;
	let mut v116: R<1>;
	let mut v108: R<1>;
	let mut v109: R<1>;
	let mut v110: bool;
	let mut v120: R<1>;
	let mut v125: u64;
	let mut v126: u32;
	let mut v131: R<1>;
	let mut v136: u64;
	let mut v137: u64;
	let mut v140: u32;
	let mut v141: u64;
	let mut v143: u32;
	let mut v146: u32;
	let mut v148: u32;
	let mut v151: u32;
	v8 = k;
	v43 = 0u32;
	v44 = (((a3 as u64)) as *const u32).read_unaligned();
	v46 = (((a3.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	v48 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v49 = (fp as u64).wrapping_add(7680);
	v50 = (fp as u64).wrapping_add(13312);
	i55014eab7f2cb483(cx, fp.wrapping_add(20480), v8);
	v52 = (fp as u64).wrapping_add(37376);
	core::ptr::copy((v52 as u64) as *const u8, (v50 as u64) as *mut u8, 176);
	core::ptr::copy((v50 as u64) as *const u8, (v49 as u64) as *mut u8, 176);
	v56 = cne_r(a27, splat(0u32 as u32));
	v57 = and_r(v8, v56);
	v58 = bic_r(v8, v57);
	v59 = any(&v58);
	if v59 {
		'b7: {
			if ((v44 == 0u32)) {
				v64 = (fp as u64).wrapping_add(20480);
				core::ptr::copy((v49 as u64) as *const u8, (v64 as u64) as *mut u8, 176);
				v66 = id8df326d953993b2(cx, fp.wrapping_add(27136), v58, v64);
				if ((v66 != 0u64)) {
					(((v66.wrapping_add(0u64) as u64)) as *mut u32).write_unaligned(0u32);
					(((v66.wrapping_add(4u64) as u64)) as *mut u32).write_unaligned(0u32);
					(((v66.wrapping_add(8u64) as u64)) as *mut u32).write_unaligned(0u32);
					break 'b7;
				} else {
					break 'b7;
				}
			} else {
				break 'b7;
			}
		}
		'b12: {
			if v59 {
				if ((0u32 < v46)) {
					v79 = 0u32;
					'l13: loop {
						'b18: {
							v85 = ((v79.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
							v86 = a4.wrapping_add(v85);
							v87 = a5.wrapping_add(v85);
							v92 = (((v86.wrapping_add((((32u32.wrapping_add(v44) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
							v93 = (v92 != 0u32);
							if v93 {
								'b19: {
									v103 = (((v87.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
									v104 = (v103 != 0u32);
									if v104 {
										v118 = splat(if v104 { u32::MAX } else { 0 });
										break 'b19;
									} else {
										v114 = (((v87.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
										v116 = bsl_r(v58, splat(if ((v114 != 0u32)) { u32::MAX } else { 0 }), splat(if v104 { u32::MAX } else { 0 }));
										v118 = v116;
										break 'b19;
									}
								}
								v120 = bsl_r(v58, ceq_r(v118, R([vdupq_n_u32(0); 1])), splat(if v93 { u32::MAX } else { 0 }));
								v107 = v120;
								break 'b18;
							} else {
								v107 = splat(if v93 { u32::MAX } else { 0 });
								break 'b18;
							}
						}
						'b22: {
							v108 = v107;
							v109 = and_r(v58, v108);
							v110 = any(&v109);
							if v110 {
								v125 = v86.wrapping_add((((160u32.wrapping_add(v44) as u64)).wrapping_mul(4u64)));
								v126 = (((v125 as u64)) as *const u32).read_unaligned();
								(((v125 as u64)) as *mut u32).write_unaligned(v126.wrapping_add(1u32));
								break 'b22;
							} else {
								break 'b22;
							}
						}
						'b25: {
							v131 = bic_r(v58, v108);
							if v110 {
								v136 = a1.wrapping_add((((v79.wrapping_mul(v48) as u64)).wrapping_mul(4u64)));
								v137 = (fp as u64).wrapping_add(20480);
								core::ptr::copy((v49 as u64) as *const u8, (v137 as u64) as *mut u8, 176);
								v140 = (((v136.wrapping_add(44u64) as u64)) as *const u32).read_unaligned();
								v141 = i66e97e4abdc83e73(cx, fp.wrapping_add(28672), v109, v137, v140);
								v143 = (((v141.wrapping_add(452u64) as u64)) as *const u32).read_unaligned();
								v146 = v143;
								break 'b25;
							} else {
								v146 = v43;
								break 'b25;
							}
						}
						v148 = (words1(bsl_r(v131, splat(0u32 as u32), splat(v146 as u32)))[first(&v58) & 7] as u32);
						i85a55303f8996ecd(cx, fp.wrapping_add(20480), v58, v86, v148);
						if v59 {
							v151 = v79.wrapping_add(1u32);
							if v59 {
								if ((v151 < v46)) {
									v79 = v151;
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
		if8b3e8c18ebdcca6(cx, fp.wrapping_add(20480), v58);
		return ;
	} else {
		return ;
	}
}

/// `merge_encwords_items_n`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i94f2e859a650a87c(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: u64, a2: u64, a4: u64, a5: u64) -> u32 {
	let a3: u64 = (*cx.argv.add(3) as u64);
	let mut v2: R<1>;
	let mut v13: u64;
	let mut v14: u64;
	let mut v16: u64;
	let mut v20: u32;
	let mut v21: u64;
	let mut v22: u64;
	let mut v23: u32;
	let mut v24: u64;
	let mut v25: u64;
	let mut v27: u64;
	let mut v30: u32;
	let mut v31: u64;
	let mut v33: u32;
	let mut v34: u64;
	let mut v35: u64;
	let mut v37: u64;
	let mut v39: u32;
	let mut v40: u64;
	let mut v42: u64;
	let mut v45: u64;
	let mut v47: u32;
	let mut v49: u32;
	let mut v51: u64;
	let mut v53: u32;
	let mut v59: u32;
	let mut v64: u32;
	'b3: {
		v2 = k;
		v13 = (fp as u64).wrapping_add(7424);
		v14 = (fp as u64).wrapping_add(14336);
		i7031be93a97dc2ea(cx, fp.wrapping_add(32768), v2, a0, a1, a2, false);
		v16 = (fp as u64).wrapping_add(52736);
		core::ptr::copy((v16 as u64) as *const u8, (v14 as u64) as *mut u8, 216);
		core::ptr::copy((v14 as u64) as *const u8, (v13 as u64) as *mut u8, 216);
		v20 = (((v14.wrapping_add(212u64) as u64)) as *const u32).read_unaligned();
		v21 = (fp as u64).wrapping_add(21248);
		v22 = a1.wrapping_add(4u64);
		v23 = (((v22 as u64)) as *const u32).read_unaligned();
		v24 = i66e97e4abdc83e73(cx, fp.wrapping_add(32768), v2, a0, v23);
		v25 = (fp as u64).wrapping_add(23296);
		i2aad52c6f8475174(cx, fp.wrapping_add(32768), v2, v24, v20);
		v27 = (fp as u64).wrapping_add(35840);
		core::ptr::copy((v27 as u64) as *const u8, (v25 as u64) as *mut u8, 64);
		core::ptr::copy((v25 as u64) as *const u8, (v21 as u64) as *mut u8, 64);
		v30 = (((v22 as u64)) as *const u32).read_unaligned();
		v31 = i66e97e4abdc83e73(cx, fp.wrapping_add(32768), v2, a0, v30);
		v33 = (((a1.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
		v34 = i66e97e4abdc83e73(cx, fp.wrapping_add(32768), v2, a0, v33);
		v35 = (fp as u64).wrapping_add(32768);
		core::ptr::copy((v21 as u64) as *const u8, (v35 as u64) as *mut u8, 64);
		v37 = (((v35 as u64)) as *const u64).read_unaligned();
		v39 = (((v37.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
		v40 = (fp as u64).wrapping_add(28928);
		i336bede90e51d071(cx, fp.wrapping_add(32768), v2, v34, v13, v39);
		v42 = (fp as u64).wrapping_add(58880);
		core::ptr::copy((v42 as u64) as *const u8, (v40 as u64) as *mut u8, 104);
		v45 = (((v40.wrapping_add(0u64) as u64)) as *const u64).read_unaligned();
		v47 = (((v40.wrapping_add(60u64) as u64)) as *const u32).read_unaligned();
		v49 = (((v40.wrapping_add(100u64) as u64)) as *const u32).read_unaligned();
		core::ptr::copy((v21 as u64) as *const u8, (v35 as u64) as *mut u8, 64);
		v51 = (((v35 as u64)) as *const u64).read_unaligned();
		v53 = (((v51.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
		if ((v53 != 0u32)) {
			v59 = 0u32;
			break 'b3;
		} else {
			if ((v49 != 0u32)) {
				v64 = (((v45.wrapping_add(((v47.wrapping_add(4u32) as u64))) as u64)) as *const u32).read_unaligned();
				v59 = v64;
				break 'b3;
			} else {
				v59 = 0u32;
				break 'b3;
			}
		}
	}
	return v59;
}

/// `plan_order_patterns_items`'s chunk of every lane.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i95326984d0704dfc(cx: Cx) {
	let (fp, cx) = (cx.fp, &cx);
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
	i45226b7ff438859f(cx, fp.wrapping_add(8192), v1, v64);
	return;
}

/// `wv_proposer`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i954fdfd457e96601(cx: &Cx, fp: *mut u8, k: R<1>, a0: R<2>, a1: R<1>, a2: R<2>, a3: R<2>) -> R<1> {
	let mut v0: R<1>;
	let mut v20: R<1>;
	let mut v23: R<2>;
	let mut v24: R<2>;
	let mut v28: R<1>;
	let mut v30: R<1>;
	let mut v31: R<2>;
	let mut v34: R<1>;
	let mut v35: R<1>;
	let mut v37: R<1>;
	let mut v38: R<1>;
	let mut v39: R<1>;
	let mut v40: bool;
	let mut v42: R<1>;
	let mut v43: R<1>;
	let mut v46: R<1>;
	let mut v47: R<1>;
	let mut v48: R<1>;
	let mut v49: R<1>;
	let mut v50: bool;
	let mut v52: R<2>;
	let mut v53: R<2>;
	let mut v55: R<2>;
	let mut v57: R<2>;
	let mut v59: R<1>;
	let mut v60: R<2>;
	let mut v61: R<2>;
	let mut v65: R<1>;
	let mut v66: R<2>;
	let mut v67: u64;
	let mut v69: R<1>;
	let mut v70: R<1>;
	let mut v71: u64;
	let mut v73: R<1>;
	let mut v74: R<1>;
	let mut v75: R<1>;
	let mut v76: u64;
	let mut v78: R<1>;
	let mut v79: R<1>;
	let mut v80: R<1>;
	let mut v81: u64;
	let mut v83: R<1>;
	let mut v84: R<1>;
	let mut v85: R<1>;
	let mut v86: u64;
	let mut v88: R<1>;
	let mut v89: R<1>;
	let mut v90: R<1>;
	let mut v91: bool;
	let mut v94: R<1>;
	let mut v97: R<2>;
	let mut v101: R<2>;
	let mut v106: R<1>;
	let mut v107: u32;
	let mut v108: R<1>;
	let mut v109: R<1>;
	let mut v110: bool;
	let mut v115: bool;
	let mut v112: R<1>;
	let mut v120: R<1>;
	let mut v123: R<1>;
	let mut v113: R<1>;
	let mut v124: R<1>;
	let mut v125: R<1>;
	let mut v126: bool;
	let mut v128: R<2>;
	let mut v132: R<1>;
	let mut v137: R<1>;
	let mut v140: R<1>;
	let mut v141: R<1>;
	let mut v142: R<1>;
	let mut v143: bool;
	let mut v146: R<1>;
	let mut v147: R<1>;
	let mut v150: R<1>;
	let mut v151: R<1>;
	let mut v152: R<1>;
	let mut v153: R<1>;
	let mut v154: R<1>;
	let mut v155: bool;
	let mut v157: R<1>;
	let mut v160: R<1>;
	let mut v161: R<1>;
	let mut v163: R<1>;
	let mut v164: R<1>;
	let mut v165: bool;
	let mut v168: R<1>;
	let mut v173: R<1>;
	let mut v169: R<1>;
	let mut v170: bool;
	let mut v176: u32;
	'b3: {
		v0 = k;
		v20 = idf5baf051f3d6806(cx, fp.wrapping_add(30208), v0, a0, a1);
		sta_u32(a2, v0, v20);
		sta_u32(a3, v0, splat(0u32 as u32));
		v23 = add64(a0, splat64(176u64 as u64));
		v24 = lda_u64(v23, v0);
		v28 = lda_u32_o(add64(v24, cat_w(add_r(a1, splat(12u32 as u32)), R([vdupq_n_u32(0); 1]))), v0);
		v30 = R([{ let r = 0usize; vshlq_u32(and_r(v28, splat(33423360u32 as u32)).0[r], vdupq_n_s32(-(((17u32 as u32) % 32) as i32))) }]);
		v31 = lda_u64(v23, v0);
		v34 = lda_u32_o(add64(v31, cat_w(a1, R([vdupq_n_u32(0); 1]))), v0);
		v35 = cne_r(v34, splat(2u32 as u32));
		v37 = orr_r(v35, ceq_r(v30, splat(0u32 as u32)));
		v38 = v37;
		v39 = bic_r(v0, v38);
		v40 = any(&v39);
		if v40 {
			v42 = i0ba7d6aa9b268c6f(cx, fp.wrapping_add(30208), v39, a0, a1);
			v43 = bsl_r(v39, v42, v37);
			v46 = v43;
			break 'b3;
		} else {
			v46 = v37;
			break 'b3;
		}
	}
	'b8: {
		v47 = v46;
		v48 = and_r(v0, v47);
		v49 = bic_r(v0, v48);
		v50 = any(&v49);
		if v50 {
			'b9: {
				v52 = fla((fp as u64).wrapping_add(10752), 288);
				v53 = lda_u64(v23, v49);
				v55 = lda_u64(add64(a0, splat64(184u64 as u64)), v49);
				v57 = lda_u64(add64(a0, splat64(192u64 as u64)), v49);
				v59 = lda_u32(add64(a0, splat64(200u64 as u64)), v49);
				v60 = add64(a0, splat64(208u64 as u64));
				v61 = lda_u64(v23, v49);
				v65 = lda_u32_o(add64(v61, cat_w(add_r(a1, splat(24u32 as u32)), R([vdupq_n_u32(0); 1]))), v49);
				v66 = fla((fp as u64).wrapping_add(19968), 288);
				v67 = (l64(a0)[first(&v49) & 7] as u64);
				v69 = eq64(a0, splat64(v67 as u64));
				v70 = bic_r(v49, v69);
				v71 = (l64(v53)[first(&v49) & 7] as u64);
				v73 = eq64(v53, splat64(v71 as u64));
				v74 = bic_r(v49, v73);
				v75 = orr_r(v70, v74);
				v76 = (l64(v55)[first(&v49) & 7] as u64);
				v78 = eq64(v55, splat64(v76 as u64));
				v79 = bic_r(v49, v78);
				v80 = orr_r(v75, v79);
				v81 = (l64(v57)[first(&v49) & 7] as u64);
				v83 = eq64(v57, splat64(v81 as u64));
				v84 = bic_r(v49, v83);
				v85 = orr_r(v80, v84);
				v86 = (l64(v60)[first(&v49) & 7] as u64);
				v88 = eq64(v60, splat64(v86 as u64));
				v89 = bic_r(v49, v88);
				v90 = orr_r(v85, v89);
				v91 = any(&v90);
				if v91 {
					id8154d3f9160046a(cx, fp.wrapping_add(30208), v49, a0, v53, v55, v57, v59, v60, v65, splat(4294967295u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(4294967295u32 as u32));
					v97 = fla((fp as u64).wrapping_add(49664), 288);
					cpyb((fp as u64).wrapping_add(19968), (fp as u64).wrapping_add(49664), &v49, 288);
					break 'b9;
				} else {
					ibc42cf1801019082(cx, fp.wrapping_add(30208), v49, v67, v71, v76, v81, v59, v86, v65, 4294967295u32, 0u32, 0u32, 0u32, 4294967295u32);
					v101 = fla((fp as u64).wrapping_add(49664), 288);
					cpyb((fp as u64).wrapping_add(19968), (fp as u64).wrapping_add(49664), &v49, 288);
					break 'b9;
				}
			}
			cpyb((fp as u64).wrapping_add(10752), (fp as u64).wrapping_add(19968), &v49, 288);
			(v106, v107, v108, v109) = (v49, 0u32, a1, splat(4294967295u32 as u32));
			'l10: loop {
				'b15: {
					v110 = any(&v106);
					if v110 {
						'b16: {
							v115 = (v107 < 8u32);
							if v115 {
								v120 = bsl_r(v106, cne_r(R([{ let r = 0usize; vshlq_u32(v30.0[r], vdupq_n_s32(-(((v107 as u32) % 32) as i32))) }]), splat(0u32 as u32)), splat(if v115 { u32::MAX } else { 0 }));
								v123 = v120;
								break 'b16;
							} else {
								v123 = splat(if v115 { u32::MAX } else { 0 });
								break 'b16;
							}
						}
						v124 = v123;
						v125 = and_r(v106, v124);
						v126 = any(&v125);
						if v126 {
							'b21: {
								v128 = lda_u64(v23, v125);
								v132 = lda_u32(add64(v128, cat_w(add_r(v108, splat(8u32 as u32)), R([vdupq_n_u32(0); 1]))), v125);
								v137 = bsl_r(v125, add_r(v108, mul_r(splat(4u32 as u32), add_r(splat(8u32 as u32), mul_r(splat(4u32 as u32), v132)))), v108);
								v140 = ceq_r(and_r(R([{ let r = 0usize; vshlq_u32(v30.0[r], vdupq_n_s32(-(((v107 as u32) % 32) as i32))) }]), splat(1u32 as u32)), splat(0u32 as u32));
								v141 = v140;
								v142 = bic_r(v125, v141);
								v143 = any(&v142);
								if v143 {
									v146 = i0ba7d6aa9b268c6f(cx, fp.wrapping_add(30208), v142, a0, v137);
									v147 = bsl_r(v142, v146, v140);
									v150 = v147;
									break 'b21;
								} else {
									v150 = v140;
									break 'b21;
								}
							}
							'b26: {
								v151 = v150;
								v152 = and_r(v125, v151);
								v153 = bic_r(v125, v152);
								v154 = bic_r(v153, v48);
								v155 = any(&v154);
								if v155 {
									v157 = lda_u32(a3, v154);
									sta_u32(a3, v154, add_r(v157, splat(1u32 as u32)));
									v160 = idf5baf051f3d6806(cx, fp.wrapping_add(30208), v154, v52, v137);
									v161 = lda_u32(a2, v154);
									v163 = clt_r(v160, v161);
									v164 = and_r(v154, v163);
									v165 = any(&v164);
									if v165 {
										sta_u32(a2, v164, v160);
										v173 = bsl_r(v164, v137, v109);
										v168 = v173;
										break 'b26;
									} else {
										v168 = v109;
										break 'b26;
									}
								} else {
									v168 = v109;
									break 'b26;
								}
							}
							v169 = bic_r(v125, v48);
							v170 = any(&v169);
							if v170 {
								v176 = v107.wrapping_add(1u32);
								(v106, v107, v108, v109) = (v169, v176, v137, v168);
								continue 'l10;
							} else {
								v112 = v168;
								break 'b15;
							}
						} else {
							v112 = v109;
							break 'b15;
						}
					} else {
						v112 = v109;
						break 'b15;
					}
				}
				v113 = bsl_r(v49, v112, splat(4294967295u32 as u32));
				v94 = v113;
				break 'b8;
			}
		} else {
			v94 = splat(4294967295u32 as u32);
			break 'b8;
		}
	}
	return v94;
}

/// `phase_dscan`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i958c63fe590f208d(cx: &Cx, fp: *mut u8, k: R<1>, a0: R<2>, a1: R<2>, a2: R<1>, a3: u32, a4: u64) {
	let mut v2: R<1>;
	let mut v13: u64;
	let mut v16: R<2>;
	let mut v18: R<1>;
	let mut v21: R<1>;
	let mut v23: R<1>;
	let mut v24: u32;
	let mut v25: R<2>;
	let mut v26: R<2>;
	let mut v27: R<2>;
	let mut v28: bool;
	let mut v38: R<1>;
	let mut v39: R<1>;
	let mut v40: bool;
	let mut v30: R<2>;
	let mut v43: R<1>;
	let mut v45: R<1>;
	let mut v46: R<1>;
	let mut v47: R<1>;
	let mut v48: bool;
	let mut v32: R<1>;
	let mut v33: R<1>;
	let mut v34: R<1>;
	let mut v35: bool;
	let mut v51: R<2>;
	let mut v53: R<1>;
	let mut v58: R<2>;
	let mut v61: R<2>;
	let mut v91: R<2>;
	let mut v93: R<1>;
	let mut v99: R<2>;
	let mut v62: R<2>;
	let mut v63: R<2>;
	let mut v65: R<2>;
	let mut v68: R<2>;
	let mut v70: R<2>;
	let mut v71: R<2>;
	let mut v72: R<2>;
	let mut v74: R<2>;
	let mut v76: R<1>;
	let mut v80: R<2>;
	let mut v86: R<2>;
	let mut v88: u32;
	v2 = k;
	v13 = 0u64;
	v16 = lda_u64(a0, v2);
	v18 = lda_u32_o(add64(v16, splat64(0u64 as u64)), v2);
	v21 = R([{ let r = 0usize; vshlq_u32(sub_r(add_r(v18, splat(64u32 as u32)), splat(1u32 as u32)).0[r], vdupq_n_s32(-6)) }]);
	(v23, v24, v25, v26, v27) = (v2, 0u32, splat64(v13 as u64), splat64(v13 as u64), splat64(0u64 as u64));
	'l1: loop {
		'b6: {
			v28 = any(&v23);
			if v28 {
				v38 = clt_r(splat(v24 as u32), v21);
				v39 = and_r(v23, v38);
				v40 = any(&v39);
				if v40 {
					'b11: {
						v43 = add_r(splat(v24 as u32), a2);
						v45 = clt_r(v43, v21);
						v46 = and_r(v39, v45);
						v47 = bic_r(v39, v45);
						v48 = any(&v46);
						if v48 {
							v51 = lda_u64(a1, v46);
							v53 = lda_u32(add64(a1, splat64(12u64 as u64)), v46);
							v58 = lda_u64(add64(v51, cat_w(add_r(v53, mul_r(splat(8u32 as u32), v43)), R([vdupq_n_u32(0); 1]))), v46);
							v61 = v58;
							break 'b11;
						} else {
							v61 = splat64(v13 as u64);
							break 'b11;
						}
					}
					'b14: {
						v62 = bsl_w(v47, splat64(0u64 as u64), v61);
						v63 = fla((fp as u64).wrapping_add(7936), 4);
						ic5514edaf17e7648(cx, fp.wrapping_add(9216), v39, v62, a2, a3, a4);
						v65 = fla((fp as u64).wrapping_add(12288), 4);
						cpyw((fp as u64).wrapping_add(7936), (fp as u64).wrapping_add(12288), &v39, 16);
						v68 = { let lo: R<1> = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(7936).wrapping_add(0u64)).wrapping_add(0) as *const u32).add(8 * r)) }]); let hi: R<1> = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(7936).wrapping_add(0u64)).wrapping_add(128) as *const u32).add(8 * r)) }]); { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = if r < 1 { lo.0[r] } else { hi.0[r - 1] }; r += 1; } R(_o) } };
						v70 = { let lo: R<1> = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(7936).wrapping_add(256u64)).wrapping_add(0) as *const u32).add(8 * r)) }]); let hi: R<1> = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(7936).wrapping_add(256u64)).wrapping_add(128) as *const u32).add(8 * r)) }]); { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = if r < 1 { lo.0[r] } else { hi.0[r - 1] }; r += 1; } R(_o) } };
						v71 = bsl_w(v39, v68, v25);
						v72 = bsl_w(v39, v70, v26);
						if v48 {
							v74 = lda_u64(a1, v46);
							v76 = lda_u32(add64(a1, splat64(12u64 as u64)), v46);
							v80 = add64(v74, cat_w(add_r(v76, mul_r(splat(8u32 as u32), v43)), R([vdupq_n_u32(0); 1])));
							sta_u64(v80, v46, add64(v27, v71));
							break 'b14;
						} else {
							break 'b14;
						}
					}
					v86 = bsl_w(v39, add64(v27, v72), v27);
					if v40 {
						v88 = v24.wrapping_add(a3);
						(v23, v24, v25, v26, v27) = (v39, v88, v71, v72, v86);
						continue 'l1;
					} else {
						v30 = v86;
						break 'b6;
					}
				} else {
					v30 = v27;
					break 'b6;
				}
			} else {
				v30 = v27;
				break 'b6;
			}
		}
		v32 = cne_r(a2, splat(0u32 as u32));
		v33 = and_r(v2, v32);
		v34 = bic_r(v2, v33);
		v35 = any(&v34);
		if v35 {
			v91 = lda_u64(a1, v34);
			v93 = lda_u32(add64(a1, splat64(12u64 as u64)), v34);
			sta_u64_o(add64(v91, cat_w(add_r(v93, mul_r(splat(8u32 as u32), v21)), R([vdupq_n_u32(0); 1]))), v34, v30);
			v99 = lda_u64(a0, v34);
			sta_u64_o(add64(v99, splat64(40u64 as u64)), v34, v30);
			return ;
		} else {
			return ;
		}
	}
}

