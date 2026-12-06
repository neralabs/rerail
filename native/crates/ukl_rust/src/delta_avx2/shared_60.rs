//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, improper_ctypes_definitions, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use rerail_ukl_lanes::x86::avx2::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::x86::avx2_w8::*;
use super::shared::*;

/// `ch_lower`, called.
#[inline(never)]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn iafa356660b5957fc(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: u64, a2: R<1>, a3: u32, a4: R<1>, a5: u64, a6: u32, a7: bool) -> R<1> {
	let mut v24: R<1>;
	let mut v34: R<1>;
	let mut v36: u32;
	let mut v42: i64;
	let mut v59: u32;
	let mut v61: u32;
	let mut v63: u32;
	let mut v64: R<1>;
	let mut v66: R<1>;
	let mut v67: R<1>;
	let mut v68: R<1>;
	let mut v69: bool;
	let mut v71: R<2>;
	let mut v72: R<2>;
	let mut v73: R<2>;
	let mut v74: R<1>;
	let mut v76: u32;
	let mut v77: i64;
	let mut v79: u32;
	let mut v80: i64;
	let mut v82: u32;
	let mut v83: i64;
	let mut v84: R<2>;
	let mut v1620: u64;
	let mut v85: R<1>;
	let mut v91: R<1>;
	let mut v92: R<2>;
	let mut v93: R<2>;
	let mut v94: R<1>;
	let mut v95: R<1>;
	let mut v96: R<1>;
	let mut v97: R<1>;
	let mut v98: R<1>;
	let mut v89: R<1>;
	let mut v99: bool;
	let mut v131: R<1>;
	let mut v133: R<1>;
	let mut v134: R<1>;
	let mut v135: bool;
	let mut v101: R<1>;
	let mut v102: R<1>;
	let mut v103: R<1>;
	let mut v104: R<1>;
	let mut v138: R<1>;
	let mut v139: R<2>;
	let mut v140: R<2>;
	let mut v141: R<1>;
	let mut v142: R<2>;
	let mut v143: R<2>;
	let mut v144: R<1>;
	let mut v145: R<1>;
	let mut v146: R<2>;
	let mut v147: R<1>;
	let mut v148: R<2>;
	let mut v149: R<1>;
	let mut v151: R<1>;
	let mut v152: R<1>;
	let mut v154: R<1>;
	let mut v155: bool;
	let mut v105: R<1>;
	let mut v108: R<1>;
	let mut v109: i64;
	let mut v110: R<1>;
	let mut v111: R<1>;
	let mut v113: R<2>;
	let mut v116: R<1>;
	let mut v118: R<2>;
	let mut v121: R<1>;
	let mut v123: R<2>;
	let mut v124: R<1>;
	let mut v126: R<1>;
	let mut v128: R<2>;
	let mut v159: R<1>;
	let mut v162: R<1>;
	let mut v179: R<1>;
	let mut v163: R<1>;
	let mut v164: R<1>;
	let mut v165: R<1>;
	let mut v166: R<1>;
	let mut v167: R<1>;
	let mut v169: R<1>;
	let mut v170: R<1>;
	let mut v171: bool;
	let mut v181: R<1>;
	let mut v185: R<1>;
	let mut v187: R<2>;
	let mut v188: R<1>;
	let mut v189: R<1>;
	let mut v190: R<1>;
	let mut v191: R<1>;
	let mut v195: R<1>;
	let mut v197: R<2>;
	let mut v198: R<1>;
	let mut v202: R<1>;
	let mut v204: R<2>;
	let mut v206: R<1>;
	let mut v210: R<1>;
	let mut v214: R<1>;
	let mut v218: R<1>;
	let mut v223: R<1>;
	let mut v224: bool;
	let mut v226: R<1>;
	let mut v228: R<1>;
	let mut v229: R<1>;
	let mut v230: bool;
	let mut v173: R<1>;
	let mut v238: R<1>;
	let mut v242: R<1>;
	let mut v246: R<1>;
	let mut v250: R<1>;
	let mut v254: R<1>;
	let mut v258: R<1>;
	let mut v262: R<1>;
	let mut v275: R<1>;
	let mut v276: u32;
	let mut v277: R<1>;
	let mut v278: R<1>;
	let mut v279: R<1>;
	let mut v268: R<1>;
	let mut v269: R<1>;
	let mut v270: R<1>;
	let mut v271: R<1>;
	let mut v233: R<2>;
	let mut v235: R<1>;
	let mut v280: bool;
	let mut v272: R<1>;
	let mut v273: bool;
	let mut v289: R<1>;
	let mut v290: R<1>;
	let mut v291: bool;
	let mut v282: R<1>;
	let mut v283: R<1>;
	let mut v284: R<1>;
	let mut v418: R<1>;
	let mut v419: u32;
	let mut v420: R<2>;
	let mut v421: R<1>;
	let mut v422: R<1>;
	let mut v423: R<1>;
	let mut v424: R<1>;
	let mut v425: R<1>;
	let mut v426: R<1>;
	let mut v295: R<1>;
	let mut v297: R<1>;
	let mut v298: R<1>;
	let mut v299: R<1>;
	let mut v300: R<1>;
	let mut v301: R<1>;
	let mut v302: bool;
	let mut v285: R<1>;
	let mut v286: bool;
	let mut v427: bool;
	let mut v305: R<2>;
	let mut v306: R<2>;
	let mut v1619: u64;
	let mut v307: R<1>;
	let mut v309: u32;
	let mut v310: u32;
	let mut v311: R<1>;
	let mut v313: R<2>;
	let mut v316: R<1>;
	let mut v317: R<1>;
	let mut v318: R<1>;
	let mut v319: bool;
	let mut v322: R<1>;
	let mut v323: R<1>;
	let mut v324: R<1>;
	let mut v404: R<1>;
	let mut v411: R<1>;
	let mut v413: R<1>;
	let mut v436: R<1>;
	let mut v437: R<1>;
	let mut v438: bool;
	let mut v429: R<1>;
	let mut v430: R<1>;
	let mut v431: R<1>;
	let mut v328: R<2>;
	let mut v329: R<1>;
	let mut v331: R<1>;
	let mut v332: R<1>;
	let mut v333: R<1>;
	let mut v334: R<1>;
	let mut v337: R<1>;
	let mut v340: R<1>;
	let mut v341: R<1>;
	let mut v342: bool;
	let mut v345: R<1>;
	let mut v346: R<1>;
	let mut v325: R<1>;
	let mut v326: bool;
	let mut v441: bool;
	let mut v432: R<1>;
	let mut v433: bool;
	let mut v363: R<1>;
	let mut v348: R<1>;
	let mut v349: R<1>;
	let mut v350: R<1>;
	let mut v351: R<1>;
	let mut v352: R<1>;
	let mut v354: R<1>;
	let mut v355: R<1>;
	let mut v356: R<1>;
	let mut v357: R<1>;
	let mut v358: R<1>;
	let mut v359: bool;
	let mut v401: u32;
	let mut v445: R<1>;
	let mut v448: R<1>;
	let mut v1381: R<1>;
	let mut v1382: bool;
	let mut v366: R<1>;
	let mut v369: R<1>;
	let mut v370: R<1>;
	let mut v373: R<1>;
	let mut v376: u32;
	let mut v377: R<1>;
	let mut v382: u32;
	let mut v383: R<1>;
	let mut v385: R<2>;
	let mut v386: R<2>;
	let mut v390: u32;
	let mut v391: R<1>;
	let mut v393: R<2>;
	let mut v394: R<2>;
	let mut v449: R<1>;
	let mut v450: R<1>;
	let mut v451: R<1>;
	let mut v452: R<1>;
	let mut v453: bool;
	let mut v1386: R<1>;
	let mut v1392: R<1>;
	let mut v1398: R<1>;
	let mut v1404: R<1>;
	let mut v1410: R<1>;
	let mut v1416: R<1>;
	let mut v1422: R<1>;
	let mut v1428: R<1>;
	let mut v1432: R<1>;
	let mut v1434: R<1>;
	let mut v1435: R<1>;
	let mut v1438: R<1>;
	let mut v1439: R<1>;
	let mut v455: bool;
	let mut v458: R<1>;
	let mut v1440: R<1>;
	let mut v1441: bool;
	let mut v481: R<1>;
	let mut v479: R<1>;
	let mut v462: R<2>;
	let mut v463: R<1>;
	let mut v464: R<2>;
	let mut v465: R<2>;
	let mut v467: R<2>;
	let mut v468: R<2>;
	let mut v469: R<2>;
	let mut v470: R<2>;
	let mut v471: R<1>;
	let mut v473: R<1>;
	let mut v474: R<1>;
	let mut v475: bool;
	let mut v1444: R<1>;
	let mut v1450: R<1>;
	let mut v1456: R<1>;
	let mut v1462: R<1>;
	let mut v1468: R<1>;
	let mut v1474: R<1>;
	let mut v1480: R<1>;
	let mut v1486: R<1>;
	let mut v1487: u32;
	let mut v1488: R<1>;
	let mut v1489: R<1>;
	let mut v1490: R<1>;
	let mut v482: R<1>;
	let mut v484: R<1>;
	let mut v485: u32;
	let mut v486: R<1>;
	let mut v725: R<2>;
	let mut v1621: u64;
	let mut v727: R<2>;
	let mut v728: R<1>;
	let mut v730: R<1>;
	let mut v732: R<1>;
	let mut v733: R<1>;
	let mut v734: R<1>;
	let mut v735: R<1>;
	let mut v736: R<1>;
	let mut v737: R<1>;
	let mut v738: R<1>;
	let mut v739: R<1>;
	let mut v742: R<1>;
	let mut v743: R<1>;
	let mut v744: R<1>;
	let mut v745: R<1>;
	let mut v1491: bool;
	let mut v487: bool;
	let mut v746: R<1>;
	let mut v747: R<1>;
	let mut v748: bool;
	let mut v1500: R<1>;
	let mut v1501: R<1>;
	let mut v1502: bool;
	let mut v1493: R<1>;
	let mut v1494: R<1>;
	let mut v1495: R<1>;
	let mut v493: R<1>;
	let mut v497: R<1>;
	let mut v498: R<1>;
	let mut v499: bool;
	let mut v489: R<1>;
	let mut v750: R<2>;
	let mut v751: R<1>;
	let mut v753: R<1>;
	let mut v755: R<1>;
	let mut v756: R<1>;
	let mut v757: bool;
	let mut v760: R<1>;
	let mut v761: R<1>;
	let mut v762: R<1>;
	let mut v763: R<1>;
	let mut v764: R<1>;
	let mut v765: R<1>;
	let mut v1506: R<1>;
	let mut v1508: R<1>;
	let mut v1509: R<1>;
	let mut v1510: R<1>;
	let mut v1511: R<1>;
	let mut v1512: R<1>;
	let mut v1513: bool;
	let mut v1496: R<1>;
	let mut v1497: bool;
	let mut v502: u64;
	let mut v505: R<1>;
	let mut v506: R<1>;
	let mut v507: R<1>;
	let mut v508: bool;
	let mut v490: R<1>;
	let mut v491: R<1>;
	let mut v526: R<1>;
	let mut v527: u32;
	let mut v528: R<1>;
	let mut v769: R<2>;
	let mut v1622: u64;
	let mut v771: R<1>;
	let mut v772: R<1>;
	let mut v774: R<1>;
	let mut v776: R<1>;
	let mut v777: R<1>;
	let mut v778: R<1>;
	let mut v779: R<1>;
	let mut v780: R<1>;
	let mut v781: R<1>;
	let mut v782: R<1>;
	let mut v783: R<1>;
	let mut v784: R<1>;
	let mut v787: R<1>;
	let mut v788: R<1>;
	let mut v789: R<1>;
	let mut v790: R<1>;
	let mut v766: R<1>;
	let mut v767: bool;
	let mut v1516: R<2>;
	let mut v1517: R<2>;
	let mut v1626: u64;
	let mut v1518: R<1>;
	let mut v1519: R<1>;
	let mut v1521: R<1>;
	let mut v1523: R<1>;
	let mut v1524: R<1>;
	let mut v1525: R<1>;
	let mut v1526: bool;
	let mut v1529: R<1>;
	let mut v1530: R<1>;
	let mut v1531: R<1>;
	let mut v1610: R<1>;
	let mut v1614: R<1>;
	let mut v1616: R<1>;
	let mut v511: R<1>;
	let mut v512: R<1>;
	let mut v513: R<1>;
	let mut v516: R<1>;
	let mut v529: bool;
	let mut v791: R<1>;
	let mut v792: R<1>;
	let mut v793: bool;
	let mut v1378: u32;
	let mut v1535: R<2>;
	let mut v1536: R<1>;
	let mut v1538: R<1>;
	let mut v1539: R<1>;
	let mut v1540: R<1>;
	let mut v1541: R<1>;
	let mut v1542: R<1>;
	let mut v1543: R<1>;
	let mut v1546: R<1>;
	let mut v1549: R<1>;
	let mut v1550: R<1>;
	let mut v1553: R<1>;
	let mut v1554: R<1>;
	let mut v1555: R<1>;
	let mut v1556: R<1>;
	let mut v1532: R<1>;
	let mut v1533: bool;
	let mut v517: R<1>;
	let mut v518: R<1>;
	let mut v519: R<1>;
	let mut v520: R<1>;
	let mut v521: bool;
	let mut v531: R<1>;
	let mut v534: R<1>;
	let mut v535: R<1>;
	let mut v536: bool;
	let mut v575: R<1>;
	let mut v576: u32;
	let mut v577: R<1>;
	let mut v1558: R<1>;
	let mut v1559: R<1>;
	let mut v1560: R<1>;
	let mut v1561: R<1>;
	let mut v1562: R<1>;
	let mut v1564: R<1>;
	let mut v1565: R<1>;
	let mut v1566: R<1>;
	let mut v1567: R<1>;
	let mut v1568: R<1>;
	let mut v1569: bool;
	let mut v1605: u32;
	let mut v523: u32;
	let mut v539: u64;
	let mut v542: R<1>;
	let mut v543: R<1>;
	let mut v544: R<1>;
	let mut v545: bool;
	let mut v578: bool;
	let mut v798: R<1>;
	let mut v801: R<1>;
	let mut v1573: R<1>;
	let mut v1575: R<1>;
	let mut v1581: R<1>;
	let mut v1587: R<1>;
	let mut v1589: R<2>;
	let mut v1590: R<2>;
	let mut v1595: R<1>;
	let mut v1597: R<2>;
	let mut v1598: R<2>;
	let mut v548: R<1>;
	let mut v549: R<2>;
	let mut v550: R<2>;
	let mut v551: R<1>;
	let mut v552: R<1>;
	let mut v553: R<1>;
	let mut v554: R<1>;
	let mut v555: bool;
	let mut v558: R<1>;
	let mut v589: R<1>;
	let mut v592: R<1>;
	let mut v593: R<1>;
	let mut v594: bool;
	let mut v580: R<1>;
	let mut v802: R<1>;
	let mut v803: R<1>;
	let mut v805: R<1>;
	let mut v806: R<1>;
	let mut v807: R<1>;
	let mut v808: R<1>;
	let mut v810: R<1>;
	let mut v811: R<1>;
	let mut v814: R<1>;
	let mut v816: R<1>;
	let mut v817: u32;
	let mut v818: R<1>;
	let mut v819: R<1>;
	let mut v820: R<1>;
	let mut v821: R<1>;
	let mut v822: R<1>;
	let mut v565: R<1>;
	let mut v566: R<1>;
	let mut v569: R<1>;
	let mut v559: R<1>;
	let mut v560: R<1>;
	let mut v561: R<1>;
	let mut v562: R<1>;
	let mut v563: bool;
	let mut v597: u64;
	let mut v601: R<1>;
	let mut v602: R<1>;
	let mut v603: R<1>;
	let mut v604: R<1>;
	let mut v605: bool;
	let mut v582: R<1>;
	let mut v585: R<1>;
	let mut v586: R<1>;
	let mut v587: bool;
	let mut v823: bool;
	let mut v570: R<1>;
	let mut v572: u32;
	let mut v608: u32;
	let mut v611: R<1>;
	let mut v612: R<2>;
	let mut v613: R<1>;
	let mut v615: R<1>;
	let mut v617: R<1>;
	let mut v618: R<1>;
	let mut v619: R<1>;
	let mut v620: bool;
	let mut v834: R<1>;
	let mut v835: R<1>;
	let mut v836: bool;
	let mut v825: R<1>;
	let mut v826: R<1>;
	let mut v827: R<1>;
	let mut v828: R<1>;
	let mut v829: R<1>;
	let mut v623: R<1>;
	let mut v624: R<2>;
	let mut v625: R<2>;
	let mut v626: R<1>;
	let mut v627: R<1>;
	let mut v628: R<1>;
	let mut v629: R<1>;
	let mut v630: bool;
	let mut v633: R<1>;
	let mut v839: R<2>;
	let mut v841: R<1>;
	let mut v843: R<1>;
	let mut v844: R<1>;
	let mut v845: R<1>;
	let mut v846: R<1>;
	let mut v847: R<1>;
	let mut v848: bool;
	let mut v830: R<1>;
	let mut v831: bool;
	let mut v638: R<1>;
	let mut v639: R<1>;
	let mut v642: R<1>;
	let mut v634: R<1>;
	let mut v635: R<1>;
	let mut v636: bool;
	let mut v851: R<2>;
	let mut v852: R<2>;
	let mut v1623: u64;
	let mut v853: R<1>;
	let mut v855: R<1>;
	let mut v856: R<1>;
	let mut v857: R<1>;
	let mut v858: R<1>;
	let mut v859: R<1>;
	let mut v860: bool;
	let mut v863: R<1>;
	let mut v864: R<1>;
	let mut v865: R<1>;
	let mut v866: R<1>;
	let mut v894: R<1>;
	let mut v895: R<1>;
	let mut v896: bool;
	let mut v643: R<1>;
	let mut v645: R<1>;
	let mut v648: R<1>;
	let mut v649: u32;
	let mut v650: R<1>;
	let mut v870: R<1>;
	let mut v871: R<1>;
	let mut v872: R<1>;
	let mut v873: bool;
	let mut v867: R<1>;
	let mut v868: bool;
	let mut v899: R<1>;
	let mut v900: R<1>;
	let mut v903: R<1>;
	let mut v651: bool;
	let mut v876: R<2>;
	let mut v877: R<1>;
	let mut v879: R<1>;
	let mut v882: R<1>;
	let mut v891: u32;
	let mut v904: R<1>;
	let mut v905: bool;
	let mut v653: bool;
	let mut v883: R<1>;
	let mut v884: R<1>;
	let mut v885: R<1>;
	let mut v887: R<1>;
	let mut v888: R<1>;
	let mut v889: R<1>;
	let mut v914: R<1>;
	let mut v915: u32;
	let mut v916: R<1>;
	let mut v909: R<1>;
	let mut v910: R<1>;
	let mut v911: R<1>;
	let mut v912: R<1>;
	let mut v657: R<1>;
	let mut v660: R<1>;
	let mut v917: bool;
	let mut v661: R<1>;
	let mut v662: R<1>;
	let mut v663: bool;
	let mut v938: bool;
	let mut v919: R<1>;
	let mut v977: R<1>;
	let mut v978: R<1>;
	let mut v979: R<1>;
	let mut v982: R<1>;
	let mut v983: R<1>;
	let mut v984: R<1>;
	let mut v985: R<1>;
	let mut v986: R<1>;
	let mut v987: R<1>;
	let mut v988: R<1>;
	let mut v990: R<1>;
	let mut v992: R<1>;
	let mut v993: R<1>;
	let mut v995: R<1>;
	let mut v996: R<1>;
	let mut v997: bool;
	let mut v1000: R<1>;
	let mut v1001: R<1>;
	let mut v1002: R<1>;
	let mut v1003: R<1>;
	let mut v1004: R<1>;
	let mut v668: u8;
	let mut v669: u32;
	let mut v670: R<1>;
	let mut v671: R<1>;
	let mut v672: R<1>;
	let mut v673: R<1>;
	let mut v674: bool;
	let mut v942: R<1>;
	let mut v945: R<1>;
	let mut v920: R<1>;
	let mut v922: R<1>;
	let mut v923: R<1>;
	let mut v924: R<1>;
	let mut v925: R<1>;
	let mut v926: R<1>;
	let mut v927: R<1>;
	let mut v929: R<1>;
	let mut v930: R<1>;
	let mut v931: R<1>;
	let mut v932: R<1>;
	let mut v933: R<1>;
	let mut v934: R<1>;
	let mut v935: R<1>;
	let mut v936: R<1>;
	let mut v1009: R<1>;
	let mut v1012: R<1>;
	let mut v1013: R<1>;
	let mut v1014: R<1>;
	let mut v1015: bool;
	let mut v1005: R<1>;
	let mut v1006: R<1>;
	let mut v1007: bool;
	let mut v677: R<1>;
	let mut v678: R<2>;
	let mut v681: R<2>;
	let mut v946: R<1>;
	let mut v947: R<1>;
	let mut v948: bool;
	let mut v1018: R<1>;
	let mut v1019: R<1>;
	let mut v1020: bool;
	let mut v1023: R<1>;
	let mut v1053: R<1>;
	let mut v1056: R<1>;
	let mut v1057: R<1>;
	let mut v1058: bool;
	let mut v682: R<2>;
	let mut v683: u64;
	let mut v687: R<1>;
	let mut v689: R<1>;
	let mut v691: R<1>;
	let mut v693: R<1>;
	let mut v694: R<1>;
	let mut v695: R<1>;
	let mut v696: bool;
	let mut v954: u64;
	let mut v955: u32;
	let mut v957: bool;
	let mut v1037: R<1>;
	let mut v1038: R<1>;
	let mut v1039: R<1>;
	let mut v1040: bool;
	let mut v1043: R<1>;
	let mut v1026: R<1>;
	let mut v1027: R<1>;
	let mut v1028: R<1>;
	let mut v1029: R<1>;
	let mut v1032: R<1>;
	let mut v1033: R<1>;
	let mut v1035: R<1>;
	let mut v1062: R<1>;
	let mut v1063: R<1>;
	let mut v1064: bool;
	let mut v1067: R<1>;
	let mut v1068: R<1>;
	let mut v698: R<1>;
	let mut v699: R<2>;
	let mut v700: R<2>;
	let mut v701: R<1>;
	let mut v702: R<1>;
	let mut v703: R<1>;
	let mut v704: R<1>;
	let mut v705: bool;
	let mut v708: R<1>;
	let mut v960: u32;
	let mut v963: R<1>;
	let mut v966: R<1>;
	let mut v1046: R<1>;
	let mut v1047: R<1>;
	let mut v1050: R<1>;
	let mut v1044: R<1>;
	let mut v1120: R<1>;
	let mut v1121: R<1>;
	let mut v1123: R<1>;
	let mut v1124: R<1>;
	let mut v1126: R<1>;
	let mut v1127: R<1>;
	let mut v1131: R<1>;
	let mut v1134: R<1>;
	let mut v1070: R<1>;
	let mut v1076: R<1>;
	let mut v1078: R<2>;
	let mut v1083: R<1>;
	let mut v1089: R<1>;
	let mut v1091: R<2>;
	let mut v1093: R<1>;
	let mut v1099: R<1>;
	let mut v1101: R<2>;
	let mut v1102: R<2>;
	let mut v1107: R<1>;
	let mut v1109: R<2>;
	let mut v1114: R<1>;
	let mut v1233: R<1>;
	let mut v1234: u32;
	let mut v1235: R<1>;
	let mut v715: R<1>;
	let mut v716: R<1>;
	let mut v719: R<1>;
	let mut v709: R<1>;
	let mut v710: R<1>;
	let mut v711: R<1>;
	let mut v712: R<1>;
	let mut v713: bool;
	let mut v967: R<1>;
	let mut v968: R<1>;
	let mut v969: R<1>;
	let mut v970: R<1>;
	let mut v971: bool;
	let mut v1051: R<1>;
	let mut v1136: R<1>;
	let mut v1137: R<1>;
	let mut v1138: bool;
	let mut v1236: bool;
	let mut v720: R<1>;
	let mut v722: u32;
	let mut v973: u32;
	let mut v1140: R<2>;
	let mut v1142: R<1>;
	let mut v1143: R<1>;
	let mut v1144: R<1>;
	let mut v1145: R<1>;
	let mut v1146: bool;
	let mut v1149: R<1>;
	let mut v1255: R<1>;
	let mut v1256: R<1>;
	let mut v1257: bool;
	let mut v1238: R<1>;
	let mut v1156: R<2>;
	let mut v1157: R<2>;
	let mut v1624: u64;
	let mut v1158: R<1>;
	let mut v1160: R<1>;
	let mut v1163: R<1>;
	let mut v1151: R<1>;
	let mut v1152: R<1>;
	let mut v1153: R<1>;
	let mut v1154: bool;
	let mut v1260: R<2>;
	let mut v1262: R<1>;
	let mut v1263: R<2>;
	let mut v1264: R<2>;
	let mut v1625: u64;
	let mut v1265: R<1>;
	let mut v1266: R<1>;
	let mut v1268: R<1>;
	let mut v1270: R<1>;
	let mut v1272: R<2>;
	let mut v1275: R<1>;
	let mut v1276: R<1>;
	let mut v1277: bool;
	let mut v1241: R<1>;
	let mut v1248: R<1>;
	let mut v1250: R<1>;
	let mut v1251: R<1>;
	let mut v1252: R<1>;
	let mut v1164: R<1>;
	let mut v1165: R<1>;
	let mut v1166: bool;
	let mut v1215: R<1>;
	let mut v1218: R<1>;
	let mut v1280: R<2>;
	let mut v1281: R<1>;
	let mut v1282: R<1>;
	let mut v1285: R<1>;
	let mut v1286: R<1>;
	let mut v1287: R<1>;
	let mut v1288: R<1>;
	let mut v1291: R<1>;
	let mut v1293: R<2>;
	let mut v1294: R<1>;
	let mut v1295: R<1>;
	let mut v1296: bool;
	let mut v1299: R<1>;
	let mut v1300: R<1>;
	let mut v1168: R<2>;
	let mut v1169: R<2>;
	let mut v1170: R<1>;
	let mut v1172: R<1>;
	let mut v1173: R<1>;
	let mut v1174: bool;
	let mut v1223: R<1>;
	let mut v1224: R<1>;
	let mut v1225: R<1>;
	let mut v1226: R<1>;
	let mut v1227: R<1>;
	let mut v1228: R<1>;
	let mut v1229: R<1>;
	let mut v1339: R<1>;
	let mut v1340: R<1>;
	let mut v1341: R<1>;
	let mut v1342: R<1>;
	let mut v1343: R<1>;
	let mut v1344: R<1>;
	let mut v1345: bool;
	let mut v1301: R<1>;
	let mut v1303: R<1>;
	let mut v1306: R<1>;
	let mut v1307: R<1>;
	let mut v1310: R<1>;
	let mut v1314: R<1>;
	let mut v1320: R<1>;
	let mut v1322: R<2>;
	let mut v1323: R<2>;
	let mut v1328: R<1>;
	let mut v1330: R<2>;
	let mut v1331: R<2>;
	let mut v1336: R<1>;
	let mut v1337: bool;
	let mut v1179: R<1>;
	let mut v1182: R<1>;
	let mut v1184: R<1>;
	let mut v1185: R<1>;
	let mut v1186: R<1>;
	let mut v1187: R<1>;
	let mut v1188: bool;
	let mut v1349: R<1>;
	let mut v1352: R<1>;
	let mut v1353: R<1>;
	let mut v1354: R<1>;
	let mut v1355: bool;
	let mut v1375: u32;
	let mut v1192: R<1>;
	let mut v1194: R<1>;
	let mut v1195: R<1>;
	let mut v1197: R<1>;
	let mut v1198: R<1>;
	let mut v1200: R<1>;
	let mut v1201: R<1>;
	let mut v1206: R<1>;
	let mut v1209: R<1>;
	let mut v1358: R<1>;
	let mut v1361: R<1>;
	let mut v1210: R<1>;
	let mut v1211: R<1>;
	let mut v1212: R<1>;
	let mut v1362: bool;
	let mut v1365: R<1>;
	let mut v1366: R<1>;
	let mut v1369: R<1>;
	let mut v1372: R<1>;
	'b4: {
		v24 = k;
		v34 = R([vdupq_n_u32(0); 1]);
		v36 = 0u32;
		v42 = 0i64;
		v59 = (((a0.wrapping_add(176u64) as u64)) as *const u32).read_unaligned();
		v61 = (((a0.wrapping_add(180u64) as u64)) as *const u32).read_unaligned();
		v63 = (((a0.wrapping_add(204u64) as u64)) as *const u32).read_unaligned();
		v64 = i89f6e18e62af77b5(cx, fp.wrapping_add(20480), v24, a0, a2);
		v66 = ceq_r(v64, splat(4294967295u32 as u32));
		v67 = and_r(v24, v66);
		v68 = bic_r(v24, v67);
		v69 = any(&v68);
		if v69 {
			v71 = i644a3c7a633dea71(cx, fp.wrapping_add(20480), v68, a0, v59, a2, 0u32);
			v72 = i644a3c7a633dea71(cx, fp.wrapping_add(20480), v68, a0, v59, a2, 1u32);
			v73 = i644a3c7a633dea71(cx, fp.wrapping_add(20480), v68, a0, v59, a2, 2u32);
			v74 = ib328c03591c7b719(cx, fp.wrapping_add(20480), v68, a0, a1, v71, v72);
			v76 = (((a1.wrapping_add(436u64) as u64)) as *const u32).read_unaligned();
			v77 = (v76 as i64);
			v79 = (((a1.wrapping_add(432u64) as u64)) as *const u32).read_unaligned();
			v80 = (v79 as i64);
			v82 = (((a1.wrapping_add(440u64) as u64)) as *const u32).read_unaligned();
			v83 = (v82 as i64);
			v84 = fla((fp as u64).wrapping_add(12288), 4);
			v1620 = (fp as u64).wrapping_add(12288);
			v85 = ia126403279e6850f(cx, fp.wrapping_add(20480), v68, a0, v71, v72, true, (0i64 as i64), (0i64 as i64));
			{ let v = v85; { let o: R<1> = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(12288)).wrapping_add(0) as *const u32).add(8 * r)) }]); let w: R<1> = bsl_r(v68, v, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(12288)).wrapping_add(0) as *mut u32).add(8 * r), w.0[r]); } } }
			(v91, v92, v93, v94, v95, v96, v97, v98) = (v68, splat64((0i64 as i64) as u64), splat64((0i64 as i64) as u64), splat(if true { u32::MAX } else { 0 }), splat(0u32 as u32), splat(4294967295u32 as u32), splat(0u32 as u32), splat(4294967295u32 as u32));
			'l3: loop {
				'b9: {
					v99 = any(&v91);
					if v99 {
						v131 = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(12288)).wrapping_add(0) as *const u32).add(8 * r)) }]);
						v133 = cne_r(v131, splat(4294967295u32 as u32));
						v134 = and_r(v91, v133);
						v135 = any(&v134);
						if v135 {
							'b14: {
								v138 = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(12288)).wrapping_add(0) as *const u32).add(8 * r)) }]);
								v139 = ibcc5c47fffe10d12(cx, fp.wrapping_add(28160), v134, a0, splat(v61 as u32), v138, splat(2u32 as u32));
								v140 = bsl_w(v134, v139, v92);
								v141 = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(12288)).wrapping_add(0) as *const u32).add(8 * r)) }]);
								v142 = ibcc5c47fffe10d12(cx, fp.wrapping_add(28160), v134, a0, splat(v61 as u32), v141, splat(3u32 as u32));
								v143 = bsl_w(v134, v142, v93);
								v144 = bsl_r(v134, splat(if false { u32::MAX } else { 0 }), v94);
								v145 = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(12288)).wrapping_add(0) as *const u32).add(8 * r)) }]);
								v146 = ibcc5c47fffe10d12(cx, fp.wrapping_add(20480), v134, a0, splat(v61 as u32), v145, splat(4u32 as u32));
								v147 = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(12288)).wrapping_add(0) as *const u32).add(8 * r)) }]);
								v148 = ibcc5c47fffe10d12(cx, fp.wrapping_add(20480), v134, a0, splat(v61 as u32), v147, splat(5u32 as u32));
								v149 = ibe92f3e3fcd7e68d(cx, fp.wrapping_add(20480), v134, splat64(a1 as u64), v146, v148);
								v151 = ceq_r(v149, R([vdupq_n_u32(0); 1]));
								v152 = and_r(v134, v151);
								v154 = bsl_r(v152, add_r(v95, splat(1u32 as u32)), v95);
								v155 = (a3 > 0u32);
								if v155 {
									v159 = bsl_r(v152, ceq_r(v154, splat(a3 as u32)), splat(if v155 { u32::MAX } else { 0 }));
									v162 = v159;
									break 'b14;
								} else {
									v162 = splat(if v155 { u32::MAX } else { 0 });
									break 'b14;
								}
							}
							v163 = v162;
							v164 = and_r(v152, v163);
							v165 = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(12288)).wrapping_add(0) as *const u32).add(8 * r)) }]);
							v166 = bsl_r(v164, v165, v96);
							v167 = bsl_r(v164, v97, v98);
							v169 = bsl_r(v134, add_r(v97, splat(1u32 as u32)), v97);
							v170 = bic_r(v134, v67);
							v171 = any(&v170);
							if v171 {
								v173 = id7103c5d608f5d3c(cx, fp.wrapping_add(20480), v170, a0, v71, v72, v144, v140, v143);
								{ let v = v173; { let o: R<1> = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(12288)).wrapping_add(0) as *const u32).add(8 * r)) }]); let w: R<1> = bsl_r(v170, v, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(12288)).wrapping_add(0) as *mut u32).add(8 * r), w.0[r]); } } }
								(v91, v92, v93, v94, v95, v96, v97, v98) = (v170, v140, v143, v144, v154, v166, v169, v167);
								continue 'l3;
							} else {
								(v101, v102, v103, v104) = (v154, v167, v169, v166);
								break 'b9;
							}
						} else {
							(v101, v102, v103, v104) = (v95, v98, v97, v96);
							break 'b9;
						}
					} else {
						(v101, v102, v103, v104) = (v95, v98, v97, v96);
						break 'b9;
					}
				}
				'b15: {
					v105 = ceq_r(v74, R([vdupq_n_u32(0); 1]));
					v108 = and_r(v105, ceq_r(splat(a3 as u32), add_r(v101, splat(1u32 as u32))));
					v109 = ((-1i64 as i32) as i64);
					v110 = iad5b6baa3b6c9430(cx, fp.wrapping_add(20480), v68, a0, v71, v72, v109, v109);
					v111 = add_r(a4, splat(0u32 as u32));
					v113 = add64(splat64(a1 as u64), cat_w(v111, R([vdupq_n_u32(0); 1])));
					stg_u32_o((0u64.wrapping_add((a1 as u64))) as *mut u8, v111, 1, v68, (lo::<1, 2>(v71)));
					v116 = add_r(a4, splat(4u32 as u32));
					v118 = add64(splat64(a1 as u64), cat_w(v116, R([vdupq_n_u32(0); 1])));
					stg_u32_o((0u64.wrapping_add((a1 as u64))) as *mut u8, v116, 1, v68, (lo::<1, 2>(v72)));
					v121 = add_r(a4, splat(8u32 as u32));
					v123 = add64(splat64(a1 as u64), cat_w(v121, R([vdupq_n_u32(0); 1])));
					v124 = lo::<1, 2>(v73);
					stg_u32_o((0u64.wrapping_add((a1 as u64))) as *mut u8, v121, 1, v68, v124);
					v126 = add_r(a4, splat(12u32 as u32));
					v128 = add64(splat64(a1 as u64), cat_w(v126, R([vdupq_n_u32(0); 1])));
					if ((v63 == 4294967295u32)) {
						v179 = splat(4294967295u32 as u32);
						break 'b15;
					} else {
						if v69 {
							v226 = ibfac9c9d303e1a3d(cx, fp.wrapping_add(28672), v68, splat64(a0 as u64), v63, 0u32, v71);
							v228 = ceq_r(v226, splat(4294967295u32 as u32));
							v229 = bic_r(v68, v228);
							v230 = any(&v229);
							if v230 {
								v233 = i644a3c7a633dea71(cx, fp.wrapping_add(28672), v229, a0, v63, v226, 1u32);
								v235 = bsl_r(v229, (lo::<1, 2>(v233)), splat(4294967295u32 as u32));
								v179 = v235;
								break 'b15;
							} else {
								v179 = splat(4294967295u32 as u32);
								break 'b15;
							}
						} else {
							v179 = splat(v36 as u32);
							break 'b15;
						}
					}
				}
				'b25: {
					stg_u32_o((0u64.wrapping_add((a1 as u64))) as *mut u8, v126, 1, v68, v179);
					v181 = add_r(a4, splat(16u32 as u32));
					stg_u32_o((0u64.wrapping_add((a1 as u64))) as *mut u8, v181, 1, v68, v102);
					v185 = add_r(a4, splat(20u32 as u32));
					v187 = add64(splat64(a1 as u64), cat_w(v185, R([vdupq_n_u32(0); 1])));
					v188 = v74;
					v189 = bic_r(v68, v188);
					v190 = v108;
					v191 = bic_r(v189, v190);
					stg_u32_o((0u64.wrapping_add((a1 as u64))) as *mut u8, v185, 1, v68, bsl_r(v189, bsl_r(v191, splat(1u32 as u32), splat(2u32 as u32)), splat(0u32 as u32)));
					v195 = add_r(a4, splat(24u32 as u32));
					v197 = add64(splat64(a1 as u64), cat_w(v195, R([vdupq_n_u32(0); 1])));
					v198 = bic_r(v68, v190);
					stg_u32_o((0u64.wrapping_add((a1 as u64))) as *mut u8, v195, 1, v68, add_r(v103, bsl_r(v198, splat(0u32 as u32), splat(1u32 as u32))));
					v202 = add_r(a4, splat(28u32 as u32));
					v204 = add64(splat64(a1 as u64), cat_w(v202, R([vdupq_n_u32(0); 1])));
					{ let i = words1(v202); stj_u32(v68, splat(0u32 as u32), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
					v206 = add_r(a4, splat(32u32 as u32));
					stg_u32_o((0u64.wrapping_add((a1 as u64))) as *mut u8, v206, 1, v68, v110);
					v210 = add_r(a4, splat(36u32 as u32));
					stg_u32_o((0u64.wrapping_add((a1 as u64))) as *mut u8, v210, 1, v68, a2);
					v214 = add_r(a4, splat(40u32 as u32));
					stg_u32_o((0u64.wrapping_add((a1 as u64))) as *mut u8, v214, 1, v68, splat(a3 as u32));
					v218 = add_r(a4, splat(44u32 as u32));
					stg_u32_o((0u64.wrapping_add((a1 as u64))) as *mut u8, v218, 1, v68, splat(0u32 as u32));
					{ let v = splat(0u32 as u32); { let o: R<1> = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(12288)).wrapping_add(0) as *const u32).add(8 * r)) }]); let w: R<1> = bsl_r(v68, v, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(12288)).wrapping_add(0) as *mut u32).add(8 * r), w.0[r]); } } }
					v223 = and_r(v68, v190);
					v224 = any(&v223);
					if v224 {
						v238 = add_r(a4, splat(48u32 as u32));
						stg_u32_o((0u64.wrapping_add((a1 as u64))) as *mut u8, v238, 1, v223, splat(7u32 as u32));
						v242 = add_r(a4, splat(52u32 as u32));
						stg_u32_o((0u64.wrapping_add((a1 as u64))) as *mut u8, v242, 1, v223, v124);
						v246 = add_r(a4, splat(56u32 as u32));
						stg_u32_o((0u64.wrapping_add((a1 as u64))) as *mut u8, v246, 1, v223, v110);
						v250 = add_r(a4, splat(60u32 as u32));
						stg_u32_o((0u64.wrapping_add((a1 as u64))) as *mut u8, v250, 1, v223, splat(511u32 as u32));
						v254 = add_r(a4, splat(64u32 as u32));
						stg_u32_o((0u64.wrapping_add((a1 as u64))) as *mut u8, v254, 1, v223, splat(4294967295u32 as u32));
						v258 = add_r(a4, splat(68u32 as u32));
						stg_u32_o((0u64.wrapping_add((a1 as u64))) as *mut u8, v258, 1, v223, splat(4294967295u32 as u32));
						v262 = add_r(a4, splat(72u32 as u32));
						stg_u32_o((0u64.wrapping_add((a1 as u64))) as *mut u8, v262, 1, v223, splat(0u32 as u32));
						(v275, v276, v277, v278, v279) = (v223, 0u32, splat(0u32 as u32), v67, splat(0u32 as u32));
						'l24: loop {
							'b32: {
								v280 = any(&v275);
								if v280 {
									v289 = clt_r(splat(v276 as u32), v110);
									v290 = and_r(v275, v289);
									v291 = any(&v290);
									if v291 {
										'b42: {
											v295 = i71ee0eecbbaafce2(cx, fp.wrapping_add(20480), v290, a0, v71, v72, v109, v109, ((v276 as i64)));
											v297 = ceq_r(v295, splat(4294967295u32 as u32));
											v298 = and_r(v290, v297);
											v299 = bsl_r(v298, splat(8u32 as u32), v277);
											v300 = orr_r(v278, v298);
											v301 = bic_r(v290, v300);
											v302 = any(&v301);
											if v302 {
												'b48: {
													v305 = cat_w(v295, R([vdupq_n_u32(0); 1]));
													v306 = fla((fp as u64).wrapping_add(13824), 4);
													v1619 = (fp as u64).wrapping_add(13824);
													v307 = i9fe7c9540716f6d5(cx, fp.wrapping_add(20480), v301, splat64(a0 as u64), v71, v305, v1619);
													v309 = 20u32.wrapping_add(4u32.wrapping_mul(v276));
													v310 = 4u32.wrapping_mul(v309);
													v311 = add_r(a4, splat(v310 as u32));
													v313 = add64(splat64(a1 as u64), cat_w(v311, R([vdupq_n_u32(0); 1])));
													{ let i = words1(v311); stj_u32(v301, splat(0u32 as u32), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
													v316 = ceq_r(v307, splat(1u32 as u32));
													v317 = and_r(v301, v316);
													v318 = bic_r(v301, v316);
													v319 = any(&v317);
													if v319 {
														v328 = { let lo: R<1> = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(13824)).wrapping_add(0) as *const u32).add(8 * r)) }]); let hi: R<1> = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(13824)).wrapping_add(128) as *const u32).add(8 * r)) }]); { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = if r < 1 { lo.0[r] } else { hi.0[r - 1] }; r += 1; } R(_o) } };
														v329 = iab6aa1a725d3dd8d(cx, fp.wrapping_add(20480), v317, splat64(a1 as u64), a4, splat(v309 as u32), v328);
														v331 = cne_r(v329, splat(4294967295u32 as u32));
														v332 = and_r(v317, v331);
														v333 = bic_r(v317, v331);
														v334 = bsl_r(v332, splat(3u32 as u32), v307);
														v337 = add_r(a4, mul_r(splat(4u32 as u32), add_r(v329, splat(1u32 as u32))));
														v340 = ld_u32(base_on(&v332, 0u64.wrapping_add((a1 as u64))), ix_on(v332, v337), 1);
														v341 = bsl_r(v332, v340, splat(0u32 as u32));
														v342 = any(&v333);
														if v342 {
															v363 = bsl_r(v333, splat(((65024u32 | v276.wrapping_shl(16u32 as u32))) as u32), v341);
															(v345, v346) = (v334, v363);
															break 'b48;
														} else {
															(v345, v346) = (v334, v341);
															break 'b48;
														}
													} else {
														(v345, v346) = (v307, splat(0u32 as u32));
														break 'b48;
													}
												}
												v348 = ceq_r(v345, splat(6u32 as u32));
												v349 = and_r(v318, v348);
												v350 = bic_r(v318, v348);
												v351 = bsl_r(v349, splat(6u32 as u32), v299);
												v352 = orr_r(v300, v349);
												v354 = ceq_r(v345, splat(0u32 as u32));
												v355 = and_r(v350, v354);
												v356 = bsl_r(v355, splat(8u32 as u32), v351);
												v357 = orr_r(v352, v355);
												v358 = bic_r(v301, v357);
												v359 = any(&v358);
												if v359 {
													v366 = ceq_r(v345, splat(4u32 as u32));
													v369 = orr_r(v366, ceq_r(v345, splat(5u32 as u32)));
													v370 = and_r(v358, v369);
													v373 = bsl_r(v370, orr_r(v279, splat(1u32.wrapping_shl(v276 as u32) as u32)), v279);
													{ let i = words1(v311); stj_u32(v358, v345, |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
													v376 = 4u32.wrapping_mul(v309.wrapping_add(1u32));
													v377 = add_r(a4, splat(v376 as u32));
													{ let i = words1(v377); stj_u32(v358, v346, |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
													v382 = 4u32.wrapping_mul(v309.wrapping_add(2u32));
													v383 = add_r(a4, splat(v382 as u32));
													v385 = add64(splat64(a1 as u64), cat_w(v383, R([vdupq_n_u32(0); 1])));
													v386 = { let lo: R<1> = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(13824)).wrapping_add(0) as *const u32).add(8 * r)) }]); let hi: R<1> = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(13824)).wrapping_add(128) as *const u32).add(8 * r)) }]); { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = if r < 1 { lo.0[r] } else { hi.0[r - 1] }; r += 1; } R(_o) } };
													{ let i = words1(v383); stj_u32(v358, (lo::<1, 2>(v386)), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
													v390 = 4u32.wrapping_mul(v309.wrapping_add(3u32));
													v391 = add_r(a4, splat(v390 as u32));
													v393 = add64(splat64(a1 as u64), cat_w(v391, R([vdupq_n_u32(0); 1])));
													v394 = { let lo: R<1> = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(13824)).wrapping_add(0) as *const u32).add(8 * r)) }]); let hi: R<1> = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(13824)).wrapping_add(128) as *const u32).add(8 * r)) }]); { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = if r < 1 { lo.0[r] } else { hi.0[r - 1] }; r += 1; } R(_o) } };
													{ let i = words1(v391); stj_u32(v358, (lo::<1, 2>(shr64(v394, (32u64 as u32) % 64))), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
													(v322, v323, v324) = (v357, v356, v373);
													break 'b42;
												} else {
													(v322, v323, v324) = (v357, v356, v279);
													break 'b42;
												}
											} else {
												(v322, v323, v324) = (v300, v299, v279);
												break 'b42;
											}
										}
										v325 = bic_r(v290, v322);
										v326 = any(&v325);
										if v326 {
											v401 = v276.wrapping_add(1u32);
											(v275, v276, v277, v278, v279) = (v325, v401, v323, v322, v324);
											continue 'l24;
										} else {
											(v282, v283, v284) = (v322, v324, v323);
											break 'b32;
										}
									} else {
										(v282, v283, v284) = (v278, v279, v277);
										break 'b32;
									}
								} else {
									(v282, v283, v284) = (v278, v279, v277);
									break 'b32;
								}
							}
							v285 = bic_r(v223, v282);
							v286 = any(&v285);
							if v286 {
								v404 = add_r(a4, splat(76u32 as u32));
								stg_u32_o((0u64.wrapping_add((a1 as u64))) as *mut u8, v404, 1, v285, v283);
								v411 = bsl_r(v285, add_r(splat(12u32 as u32), add_r(splat(8u32 as u32), mul_r(splat(4u32 as u32), v110))), splat(12u32 as u32));
								{ let v = splat(1u32 as u32); { let o: R<1> = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(12288)).wrapping_add(0) as *const u32).add(8 * r)) }]); let w: R<1> = bsl_r(v285, v, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(12288)).wrapping_add(0) as *mut u32).add(8 * r), w.0[r]); } } }
								v413 = bsl_r(v285, splat(if false { u32::MAX } else { 0 }), splat(if true { u32::MAX } else { 0 }));
								(v268, v269, v270, v271) = (v282, v411, v284, v413);
								break 'b25;
							} else {
								(v268, v269, v270, v271) = (v282, splat(12u32 as u32), v284, splat(if true { u32::MAX } else { 0 }));
								break 'b25;
							}
						}
					} else {
						(v268, v269, v270, v271) = (v67, splat(12u32 as u32), splat(0u32 as u32), splat(if true { u32::MAX } else { 0 }));
						break 'b25;
					}
				}
				v272 = bic_r(v68, v268);
				v273 = any(&v272);
				if v273 {
					(v418, v419, v420, v421, v422, v423, v424, v425, v426) = (v272, 0u32, splat64(0u64 as u64), v269, v268, v270, splat(v36 as u32), splat(v36 as u32), v271);
					'l33: loop {
						'b45: {
							v427 = any(&v418);
							if v427 {
								v436 = clt_r(splat(v419 as u32), v103);
								v437 = and_r(v418, v436);
								v438 = any(&v437);
								if v438 {
									'b57: {
										v441 = (v419 == 0u32);
										if v441 {
											v445 = bsl_r(v437, cne_r(v104, splat(4294967295u32 as u32)), splat(if v441 { u32::MAX } else { 0 }));
											v448 = v445;
											break 'b57;
										} else {
											v448 = splat(if v441 { u32::MAX } else { 0 });
											break 'b57;
										}
									}
									'b65: {
										v449 = v448;
										v450 = and_r(v437, v449);
										v451 = bic_r(v437, v449);
										v452 = bsl_r(v450, v102, splat(4294967295u32 as u32));
										v453 = any(&v451);
										if v453 {
											'b68: {
												v455 = (v419 > 0u32);
												if v455 {
													v481 = splat(if v455 { u32::MAX } else { 0 });
													break 'b68;
												} else {
													v479 = bsl_r(v451, cne_r(v104, splat(4294967295u32 as u32)), splat(if v455 { u32::MAX } else { 0 }));
													v481 = v479;
													break 'b68;
												}
											}
											v482 = orr_r(v481, v108);
											(v484, v485, v486) = (v451, 0u32, v452);
											'l72: loop {
												'b85: {
													v487 = any(&v484);
													if v487 {
														v493 = clt_r(splat(v485 as u32), v103);
														v497 = and_r(and_r(v493, ceq_r(v486, splat(4294967295u32 as u32))), v482);
														v498 = and_r(v484, v497);
														v499 = any(&v498);
														if v499 {
															'b102: {
																v502 = (v485 as u64);
																v505 = eq64(and_r(shr64(v420, (v502 as u32) % 64), splat64(1u64 as u64)), splat64(0u64 as u64));
																v506 = v505;
																v507 = and_r(v498, v506);
																v508 = any(&v507);
																if v508 {
																	v511 = i1825eb317fc767fd(cx, fp.wrapping_add(20480), v507, a0, v71, v72, v485);
																	v512 = i1e3ce64380fdd7f8(cx, fp.wrapping_add(20480), v507, a0, a1, a4, v421, v71, v72, v511, v74, v108, v73);
																	v513 = bsl_r(v507, v512, v505);
																	v516 = v513;
																	break 'b102;
																} else {
																	v516 = v505;
																	break 'b102;
																}
															}
															v517 = v516;
															v518 = and_r(v498, v517);
															v519 = bsl_r(v518, splat(v485 as u32), v486);
															v520 = bic_r(v498, v422);
															v521 = any(&v520);
															if v521 {
																v523 = v485.wrapping_add(1u32);
																(v484, v485, v486) = (v520, v523, v519);
																continue 'l72;
															} else {
																v489 = v519;
																break 'b85;
															}
														} else {
															v489 = v486;
															break 'b85;
														}
													} else {
														v489 = v486;
														break 'b85;
													}
												}
												v490 = bic_r(v451, v422);
												v491 = cne_r(v489, splat(4294967295u32 as u32));
												(v526, v527, v528) = (v490, 0u32, v489);
												'l95: loop {
													'b114: {
														v529 = any(&v526);
														if v529 {
															v531 = clt_r(splat(v527 as u32), v103);
															v534 = and_r(v531, ceq_r(v528, splat(4294967295u32 as u32)));
															v535 = and_r(v526, v534);
															v536 = any(&v535);
															if v536 {
																'b126: {
																	v539 = (v527 as u64);
																	v542 = eq64(and_r(shr64(v420, (v539 as u32) % 64), splat64(1u64 as u64)), splat64(0u64 as u64));
																	v543 = v542;
																	v544 = and_r(v535, v543);
																	v545 = any(&v544);
																	if v545 {
																		'b131: {
																			v548 = i1825eb317fc767fd(cx, fp.wrapping_add(20480), v544, a0, v71, v72, v527);
																			v549 = i644a3c7a633dea71(cx, fp.wrapping_add(29696), v544, a0, v61, v548, 4u32);
																			v550 = i644a3c7a633dea71(cx, fp.wrapping_add(29696), v544, a0, v61, v548, 5u32);
																			v551 = i707a05f3f122f915(cx, fp.wrapping_add(29696), v544, a1, v549, v550);
																			v552 = ceq_r(v551, splat(0u32 as u32));
																			v553 = v552;
																			v554 = bic_r(v544, v553);
																			v555 = any(&v554);
																			if v555 {
																				v565 = id34213f3d9281998(cx, fp.wrapping_add(29696), v554, a0, a1, a4, v421, v71, v72, v548);
																				v566 = bsl_r(v554, v565, v552);
																				v569 = v566;
																				break 'b131;
																			} else {
																				v569 = v552;
																				break 'b131;
																			}
																		}
																		v570 = bsl_r(v544, v569, v542);
																		v558 = v570;
																		break 'b126;
																	} else {
																		v558 = v542;
																		break 'b126;
																	}
																}
																v559 = v558;
																v560 = and_r(v535, v559);
																v561 = bsl_r(v560, splat(v527 as u32), v528);
																v562 = bic_r(v535, v422);
																v563 = any(&v562);
																if v563 {
																	v572 = v527.wrapping_add(1u32);
																	(v526, v527, v528) = (v562, v572, v561);
																	continue 'l95;
																} else {
																	(v575, v576, v577) = (v490, 0u32, v561);
																	break 'b114;
																}
															} else {
																(v575, v576, v577) = (v490, 0u32, v528);
																break 'b114;
															}
														} else {
															(v575, v576, v577) = (v490, 0u32, v528);
															break 'b114;
														}
													}
													'l114: loop {
														'b129: {
															v578 = any(&v575);
															if v578 {
																v589 = clt_r(splat(v576 as u32), v103);
																v592 = and_r(v589, ceq_r(v577, splat(4294967295u32 as u32)));
																v593 = and_r(v575, v592);
																v594 = any(&v593);
																if v594 {
																	v597 = (v576 as u64);
																	v601 = eq64(and_r(shr64(v420, (v597 as u32) % 64), splat64(1u64 as u64)), splat64(0u64 as u64));
																	v602 = and_r(v593, v601);
																	v603 = bsl_r(v602, splat(v576 as u32), v577);
																	v604 = bic_r(v593, v422);
																	v605 = any(&v604);
																	if v605 {
																		v608 = v576.wrapping_add(1u32);
																		(v575, v576, v577) = (v604, v608, v603);
																		continue 'l114;
																	} else {
																		v580 = v603;
																		break 'b129;
																	}
																} else {
																	v580 = v577;
																	break 'b129;
																}
															} else {
																v580 = v577;
																break 'b129;
															}
														}
														v582 = and_r(cne_r(v580, splat(4294967295u32 as u32)), splat(if a7 { u32::MAX } else { 0 }));
														v585 = and_r(v582, ceq_r(v491, R([vdupq_n_u32(0); 1])));
														v586 = and_r(v490, v585);
														v587 = any(&v586);
														if v587 {
															'b147: {
																v611 = i5fbba7cc125c95d7(cx, fp.wrapping_add(20480), v586, a0, v71, v72, v580);
																v612 = i644a3c7a633dea71(cx, fp.wrapping_add(20480), v586, a0, v61, v611, 4u32);
																v613 = ne64(v612, splat64(v77 as u64));
																v615 = and_r(v613, ne64(v612, splat64(v80 as u64)));
																v617 = and_r(v615, ne64(v612, splat64(v83 as u64)));
																v618 = v617;
																v619 = and_r(v586, v618);
																v620 = any(&v619);
																if v620 {
																	'b152: {
																		v623 = i5fbba7cc125c95d7(cx, fp.wrapping_add(20480), v619, a0, v71, v72, v580);
																		v624 = i644a3c7a633dea71(cx, fp.wrapping_add(29696), v619, a0, v61, v623, 4u32);
																		v625 = i644a3c7a633dea71(cx, fp.wrapping_add(29696), v619, a0, v61, v623, 5u32);
																		v626 = i707a05f3f122f915(cx, fp.wrapping_add(29696), v619, a1, v624, v625);
																		v627 = ceq_r(v626, splat(0u32 as u32));
																		v628 = v627;
																		v629 = bic_r(v619, v628);
																		v630 = any(&v629);
																		if v630 {
																			v638 = id34213f3d9281998(cx, fp.wrapping_add(29696), v629, a0, a1, a4, v421, v71, v72, v623);
																			v639 = bsl_r(v629, v638, v627);
																			v642 = v639;
																			break 'b152;
																		} else {
																			v642 = v627;
																			break 'b152;
																		}
																	}
																	v643 = bsl_r(v619, v642, v617);
																	v633 = v643;
																	break 'b147;
																} else {
																	v633 = v617;
																	break 'b147;
																}
															}
															v634 = v633;
															v635 = and_r(v586, v634);
															v636 = any(&v635);
															if v636 {
																v645 = bsl_r(v635, splat(4294967295u32 as u32), v580);
																(v648, v649, v650) = (v635, 0u32, v645);
																'l160: loop {
																	v651 = any(&v648);
																	if v651 {
																		'b175: {
																			v653 = (v649 < 64u32);
																			if v653 {
																				v657 = bsl_r(v648, ceq_r(v650, splat(4294967295u32 as u32)), splat(if v653 { u32::MAX } else { 0 }));
																				v660 = v657;
																				break 'b175;
																			} else {
																				v660 = splat(if v653 { u32::MAX } else { 0 });
																				break 'b175;
																			}
																		}
																		v661 = v660;
																		v662 = and_r(v648, v661);
																		v663 = any(&v662);
																		if v663 {
																			'b195: {
																				v668 = (((a5.wrapping_add(((a6.wrapping_add(v649) as u64))) as u64)) as *const u8).read_unaligned();
																				v669 = (v668 as u32);
																				v670 = clt_r(splat(v669 as u32), v103);
																				v671 = v670;
																				v672 = and_r(v662, v671);
																				v673 = bic_r(v662, v671);
																				v674 = any(&v672);
																				if v674 {
																					v677 = i1825eb317fc767fd(cx, fp.wrapping_add(20480), v672, a0, v71, v72, v669);
																					v678 = i644a3c7a633dea71(cx, fp.wrapping_add(20480), v672, a0, v61, v677, 4u32);
																					v681 = v678;
																					break 'b195;
																				} else {
																					v681 = splat64(v42 as u64);
																					break 'b195;
																				}
																			}
																			'b215: {
																				v682 = bsl_w(v673, splat64(v77 as u64), v681);
																				v683 = (v668 as u64);
																				v687 = and_r(v670, eq64(and_r(shr64(v420, (v683 as u32) % 64), splat64(1u64 as u64)), splat64(0u64 as u64)));
																				v689 = and_r(v687, ne64(v682, splat64(v77 as u64)));
																				v691 = and_r(v689, ne64(v682, splat64(v80 as u64)));
																				v693 = and_r(v691, ne64(v682, splat64(v83 as u64)));
																				v694 = v693;
																				v695 = and_r(v662, v694);
																				v696 = any(&v695);
																				if v696 {
																					'b220: {
																						v698 = i1825eb317fc767fd(cx, fp.wrapping_add(20480), v695, a0, v71, v72, v669);
																						v699 = i644a3c7a633dea71(cx, fp.wrapping_add(29696), v695, a0, v61, v698, 4u32);
																						v700 = i644a3c7a633dea71(cx, fp.wrapping_add(29696), v695, a0, v61, v698, 5u32);
																						v701 = i707a05f3f122f915(cx, fp.wrapping_add(29696), v695, a1, v699, v700);
																						v702 = ceq_r(v701, splat(0u32 as u32));
																						v703 = v702;
																						v704 = bic_r(v695, v703);
																						v705 = any(&v704);
																						if v705 {
																							v715 = id34213f3d9281998(cx, fp.wrapping_add(29696), v704, a0, a1, a4, v421, v71, v72, v698);
																							v716 = bsl_r(v704, v715, v702);
																							v719 = v716;
																							break 'b220;
																						} else {
																							v719 = v702;
																							break 'b220;
																						}
																					}
																					v720 = bsl_r(v695, v719, v693);
																					v708 = v720;
																					break 'b215;
																				} else {
																					v708 = v693;
																					break 'b215;
																				}
																			}
																			v709 = v708;
																			v710 = and_r(v662, v709);
																			v711 = bsl_r(v710, splat(v669 as u32), v650);
																			v712 = bic_r(v662, v422);
																			v713 = any(&v712);
																			if v713 {
																				v722 = v649.wrapping_add(1u32);
																				(v648, v649, v650) = (v712, v722, v711);
																				continue 'l160;
																			} else {
																				v458 = v711;
																				break 'b65;
																			}
																		} else {
																			v458 = v650;
																			break 'b65;
																		}
																	} else {
																		v458 = v650;
																		break 'b65;
																	}
																}
															} else {
																v458 = v580;
																break 'b65;
															}
														} else {
															v458 = v580;
															break 'b65;
														}
													}
												}
											}
										} else {
											v458 = v452;
											break 'b65;
										}
									}
									'b73: {
										v462 = bsl_w(v437, orr_r(v420, shlv64(splat64(1u64 as u64), and_r(lo::<1, 2>(cat_w(v458, R([vdupq_n_u32(0); 1]))), splat(63)))), v420);
										v463 = i5fbba7cc125c95d7(cx, fp.wrapping_add(20480), v437, a0, v71, v72, v458);
										v464 = fla((fp as u64).wrapping_add(13824), 4);
										v465 = ibcc5c47fffe10d12(cx, fp.wrapping_add(28160), v437, a0, splat(v61 as u32), v463, splat(2u32 as u32));
										{ let v: R<2> = v465; let lo: R<1> = R([{ let r = 0usize; v.0[r] }]); let hi: R<1> = R([{ let r = 0usize; v.0[r + 1] }]); { let o: R<1> = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(13824)).wrapping_add(0) as *const u32).add(8 * r)) }]); let w: R<1> = bsl_r(v437, lo, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(13824)).wrapping_add(0) as *mut u32).add(8 * r), w.0[r]); } } { let o: R<1> = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(13824)).wrapping_add(128) as *const u32).add(8 * r)) }]); let w: R<1> = bsl_r(v437, hi, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(13824)).wrapping_add(128) as *mut u32).add(8 * r), w.0[r]); } } }
										v467 = ibcc5c47fffe10d12(cx, fp.wrapping_add(28160), v437, a0, splat(v61 as u32), v463, splat(3u32 as u32));
										v468 = i644a3c7a633dea71(cx, fp.wrapping_add(20480), v437, a0, v61, v463, 4u32);
										v469 = i644a3c7a633dea71(cx, fp.wrapping_add(20480), v437, a0, v61, v463, 5u32);
										v470 = { let lo: R<1> = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(13824)).wrapping_add(0) as *const u32).add(8 * r)) }]); let hi: R<1> = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(13824)).wrapping_add(128) as *const u32).add(8 * r)) }]); { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = if r < 1 { lo.0[r] } else { hi.0[r - 1] }; r += 1; } R(_o) } };
										v471 = i81dc68fad5120f60(cx, fp.wrapping_add(20480), v437, a0, v71, v72, v470, v467);
										v473 = eq64(v468, splat64(v83 as u64));
										v474 = and_r(v437, v473);
										v475 = any(&v474);
										if v475 {
											v725 = fla((fp as u64).wrapping_add(15104), 4);
											v1621 = (fp as u64).wrapping_add(15104);
											{ let v = v421; { let o: R<1> = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(15104)).wrapping_add(0) as *const u32).add(8 * r)) }]); let w: R<1> = bsl_r(v474, v, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(15104)).wrapping_add(0) as *mut u32).add(8 * r), w.0[r]); } } }
											v727 = fla((fp as u64).wrapping_add(15360), 4);
											v728 = i046d69f6a9c7039d(cx, fp.wrapping_add(20480), v474, splat64(a0 as u64), splat64(a1 as u64), a4, v421, v71, v72, v463, v1620, v1621);
											{ let v = v728; { let o: R<1> = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(15360)).wrapping_add(0) as *const u32).add(8 * r)) }]); let w: R<1> = bsl_r(v474, v, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(15360)).wrapping_add(0) as *mut u32).add(8 * r), w.0[r]); } } }
											v730 = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(15360)).wrapping_add(0) as *const u32).add(8 * r)) }]);
											v732 = cne_r(v730, splat(0u32 as u32));
											v733 = and_r(v474, v732);
											v734 = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(15360)).wrapping_add(0) as *const u32).add(8 * r)) }]);
											v735 = bsl_r(v733, v734, v423);
											v736 = orr_r(v422, v733);
											v737 = bic_r(v474, v736);
											v738 = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(15104)).wrapping_add(0) as *const u32).add(8 * r)) }]);
											v739 = bsl_r(v737, v738, v421);
											(v742, v743, v744, v745) = (v737, v736, v739, v735);
											break 'b73;
										} else {
											(v742, v743, v744, v745) = (v34, v422, v421, v423);
											break 'b73;
										}
									}
									'b88: {
										v746 = bic_r(v437, v742);
										v747 = bic_r(v746, v743);
										v748 = any(&v747);
										if v748 {
											'b96: {
												v750 = fla((fp as u64).wrapping_add(15104), 4);
												v751 = i707a05f3f122f915(cx, fp.wrapping_add(20480), v747, a1, v468, v469);
												{ let v = v751; { let o: R<1> = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(15104)).wrapping_add(0) as *const u32).add(8 * r)) }]); let w: R<1> = bsl_r(v747, v, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(15104)).wrapping_add(0) as *mut u32).add(8 * r), w.0[r]); } } }
												v753 = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(15104)).wrapping_add(0) as *const u32).add(8 * r)) }]);
												v755 = cne_r(v753, splat(0u32 as u32));
												v756 = and_r(v747, v755);
												v757 = any(&v756);
												if v757 {
													v769 = fla((fp as u64).wrapping_add(15360), 4);
													v1622 = (fp as u64).wrapping_add(15360);
													{ let v = v744; { let o: R<1> = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(15360)).wrapping_add(0) as *const u32).add(8 * r)) }]); let w: R<1> = bsl_r(v756, v, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(15360)).wrapping_add(0) as *mut u32).add(8 * r), w.0[r]); } } }
													v771 = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(15104)).wrapping_add(0) as *const u32).add(8 * r)) }]);
													v772 = ceq_r(v771, splat(2u32 as u32));
													v774 = i504d2404d5e93725(cx, fp.wrapping_add(20480), v756, splat64(a0 as u64), splat64(a1 as u64), a4, v744, v71, v72, v463, v772, eq64(v468, splat64(v80 as u64)), v1620, v1622);
													v776 = cne_r(v774, splat(0u32 as u32));
													v777 = and_r(v756, v776);
													v778 = bsl_r(v777, v774, v745);
													v779 = orr_r(v743, v777);
													v780 = bic_r(v756, v742);
													v781 = bic_r(v780, v779);
													v782 = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(15360)).wrapping_add(0) as *const u32).add(8 * r)) }]);
													v783 = bsl_r(v781, v782, v744);
													v784 = orr_r(v742, v781);
													(v787, v788, v789, v790) = (v784, v779, v783, v778);
													break 'b96;
												} else {
													(v787, v788, v789, v790) = (v742, v743, v744, v745);
													break 'b96;
												}
											}
											v791 = bic_r(v747, v787);
											v792 = bic_r(v791, v788);
											v793 = any(&v792);
											if v793 {
												'b123: {
													if v441 {
														v798 = bsl_r(v792, cne_r(v104, splat(4294967295u32 as u32)), splat(if v441 { u32::MAX } else { 0 }));
														v801 = v798;
														break 'b123;
													} else {
														v801 = splat(if v441 { u32::MAX } else { 0 });
														break 'b123;
													}
												}
												v802 = ceq_r(v104, splat(4294967295u32 as u32));
												v803 = eq64(v468, splat64(v77 as u64));
												v805 = orr_r(v802, v803);
												v806 = bic_r(v792, v805);
												v807 = v801;
												v808 = bic_r(v806, v807);
												v810 = clt_r(v458, v102);
												v811 = bic_r(v808, v810);
												v814 = bsl_r(v806, bsl_r(v808, bsl_r(v811, splat(3u32 as u32), splat(4u32 as u32)), splat(2u32 as u32)), splat(0u32 as u32));
												(v816, v817, v818, v819, v820, v821, v822) = (v792, 0u32, v790, v788, splat(if false { u32::MAX } else { 0 }), splat(if false { u32::MAX } else { 0 }), v424);
												'l130: loop {
													'b144: {
														v823 = any(&v816);
														if v823 {
															v834 = clt_r(splat(v817 as u32), v471);
															v835 = and_r(v816, v834);
															v836 = any(&v835);
															if v836 {
																'b157: {
																	v839 = { let lo: R<1> = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(13824)).wrapping_add(0) as *const u32).add(8 * r)) }]); let hi: R<1> = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(13824)).wrapping_add(128) as *const u32).add(8 * r)) }]); { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = if r < 1 { lo.0[r] } else { hi.0[r - 1] }; r += 1; } R(_o) } };
																	v841 = ie95b333a2a17db71(cx, fp.wrapping_add(20480), v835, a0, v71, v72, v839, v467, splat64(((v817 as i64)) as u64));
																	v843 = ceq_r(v841, splat(4294967295u32 as u32));
																	v844 = and_r(v835, v843);
																	v845 = bsl_r(v844, splat(8u32 as u32), v818);
																	v846 = orr_r(v819, v844);
																	v847 = bic_r(v835, v846);
																	v848 = any(&v847);
																	if v848 {
																		v851 = cat_w(v841, R([vdupq_n_u32(0); 1]));
																		v852 = fla((fp as u64).wrapping_add(16896), 4);
																		v1623 = (fp as u64).wrapping_add(16896);
																		v853 = i9fe7c9540716f6d5(cx, fp.wrapping_add(20480), v847, splat64(a0 as u64), v71, v851, v1623);
																		v855 = ceq_r(v853, splat(0u32 as u32));
																		v856 = and_r(v847, v855);
																		v857 = bsl_r(v856, splat(8u32 as u32), v845);
																		v858 = orr_r(v846, v856);
																		v859 = bic_r(v847, v858);
																		v860 = any(&v859);
																		if v860 {
																			'b168: {
																				v870 = ceq_r(v853, splat(1u32 as u32));
																				v871 = v870;
																				v872 = and_r(v859, v871);
																				v873 = any(&v872);
																				if v873 {
																					v876 = { let lo: R<1> = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(16896)).wrapping_add(0) as *const u32).add(8 * r)) }]); let hi: R<1> = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(16896)).wrapping_add(128) as *const u32).add(8 * r)) }]); { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = if r < 1 { lo.0[r] } else { hi.0[r - 1] }; r += 1; } R(_o) } };
																					v877 = iab6aa1a725d3dd8d(cx, fp.wrapping_add(20480), v872, splat64(a1 as u64), a4, v789, v876);
																					v879 = bsl_r(v872, ceq_r(v877, splat(4294967295u32 as u32)), v870);
																					v882 = v879;
																					break 'b168;
																				} else {
																					v882 = v870;
																					break 'b168;
																				}
																			}
																			v883 = v882;
																			v884 = and_r(v859, v883);
																			v885 = bsl_r(v884, splat(if true { u32::MAX } else { 0 }), v820);
																			v887 = ceq_r(v853, splat(6u32 as u32));
																			v888 = and_r(v859, v887);
																			v889 = bsl_r(v888, splat(if true { u32::MAX } else { 0 }), v821);
																			(v863, v864, v865, v866) = (v858, v857, v885, v889);
																			break 'b157;
																		} else {
																			(v863, v864, v865, v866) = (v858, v857, v820, v821);
																			break 'b157;
																		}
																	} else {
																		(v863, v864, v865, v866) = (v846, v845, v820, v821);
																		break 'b157;
																	}
																}
																v867 = bic_r(v835, v863);
																v868 = any(&v867);
																if v868 {
																	v891 = v817.wrapping_add(1u32);
																	(v816, v817, v818, v819, v820, v821, v822) = (v867, v891, v864, v863, v865, v866, v841);
																	continue 'l130;
																} else {
																	(v825, v826, v827, v828, v829) = (v863, v864, v865, v866, v841);
																	break 'b144;
																}
															} else {
																(v825, v826, v827, v828, v829) = (v819, v818, v820, v821, v822);
																break 'b144;
															}
														} else {
															(v825, v826, v827, v828, v829) = (v819, v818, v820, v821, v822);
															break 'b144;
														}
													}
													v830 = bic_r(v792, v825);
													v831 = any(&v830);
													if v831 {
														'b165: {
															v894 = v803;
															v895 = bic_r(v830, v894);
															v896 = any(&v895);
															if v896 {
																v899 = i067df48eef16ca5c(cx, fp.wrapping_add(20480), v895, a1, v469, v471);
																v900 = bsl_r(v895, v899, splat(4294967295u32 as u32));
																v903 = v900;
																break 'b165;
															} else {
																v903 = splat(4294967295u32 as u32);
																break 'b165;
															}
														}
														'b174: {
															v904 = and_r(v830, v894);
															v905 = any(&v904);
															if v905 {
																(v914, v915, v916) = (v904, 0u32, splat(4294967295u32 as u32));
																'l173: loop {
																	'b184: {
																		v917 = any(&v914);
																		if v917 {
																			'b190: {
																				v938 = (v915 < 6u32);
																				if v938 {
																					v942 = bsl_r(v914, ceq_r(v916, splat(4294967295u32 as u32)), splat(if v938 { u32::MAX } else { 0 }));
																					v945 = v942;
																					break 'b190;
																				} else {
																					v945 = splat(if v938 { u32::MAX } else { 0 });
																					break 'b190;
																				}
																			}
																			v946 = v945;
																			v947 = and_r(v914, v946);
																			v948 = any(&v947);
																			if v948 {
																				'b216: {
																					v954 = a1.wrapping_add(((320u32.wrapping_add(4u32.wrapping_mul(7u32.wrapping_add(v915))) as u64)));
																					v955 = (((v954 as u64)) as *const u32).read_unaligned();
																					v957 = (((v955 as i64)) != (0i64 as i64));
																					if v957 {
																						v960 = (((v954 as u64)) as *const u32).read_unaligned();
																						v963 = bsl_r(v947, eq64(splat64(((v960 as i64)) as u64), v469), splat(if v957 { u32::MAX } else { 0 }));
																						v966 = v963;
																						break 'b216;
																					} else {
																						v966 = splat(if v957 { u32::MAX } else { 0 });
																						break 'b216;
																					}
																				}
																				v967 = v966;
																				v968 = and_r(v947, v967);
																				v969 = bsl_r(v968, splat(v915 as u32), v916);
																				v970 = bic_r(v947, v825);
																				v971 = any(&v970);
																				if v971 {
																					v973 = v915.wrapping_add(1u32);
																					(v914, v915, v916) = (v970, v973, v969);
																					continue 'l173;
																				} else {
																					v919 = v969;
																					break 'b184;
																				}
																			} else {
																				v919 = v916;
																				break 'b184;
																			}
																		} else {
																			v919 = v916;
																			break 'b184;
																		}
																	}
																	v920 = bic_r(v904, v825);
																	v922 = ceq_r(v919, splat(4294967295u32 as u32));
																	v923 = and_r(v920, v922);
																	v924 = bsl_r(v923, splat(7u32 as u32), v826);
																	v925 = orr_r(v825, v923);
																	v926 = bic_r(v920, v787);
																	v927 = bic_r(v926, v925);
																	v929 = orr_r(v827, v828);
																	v930 = and_r(v927, v929);
																	v931 = bsl_r(v930, splat(5u32 as u32), v924);
																	v932 = orr_r(v925, v930);
																	v933 = bic_r(v927, v787);
																	v934 = bic_r(v933, v932);
																	v935 = bsl_r(v934, splat(5u32 as u32), v829);
																	v936 = bsl_r(v934, v919, v425);
																	(v909, v910, v911, v912) = (v931, v932, v935, v936);
																	break 'b174;
																}
															} else {
																(v909, v910, v911, v912) = (v826, v825, v829, v425);
																break 'b174;
															}
														}
														'b187: {
															if v896 {
																v977 = eq64(v468, splat64(v80 as u64));
																v978 = and_r(v895, v977);
																v979 = bic_r(v895, v977);
																v982 = and_r(ceq_r(v801, R([vdupq_n_u32(0); 1])), v827);
																v983 = and_r(v978, v982);
																v984 = bsl_r(v983, splat(4u32 as u32), v909);
																v985 = orr_r(v910, v983);
																v986 = bic_r(v978, v787);
																v987 = bic_r(v986, v985);
																v988 = bic_r(v987, v807);
																v990 = bsl_r(v987, bsl_r(v988, splat(4u32 as u32), splat(1u32 as u32)), v911);
																v992 = ceq_r(v903, splat(4294967295u32 as u32));
																v993 = bic_r(v987, v992);
																v995 = bsl_r(v987, bsl_r(v993, v903, splat(255u32 as u32)), v912);
																v996 = bsl_r(v987, splat(1u32 as u32), splat(0u32 as u32));
																v997 = any(&v979);
																if v997 {
																	'b200: {
																		v1009 = and_r(v828, v105);
																		v1012 = orr_r(v827, and_r(v1009, ceq_r(v108, R([vdupq_n_u32(0); 1]))));
																		v1013 = v1012;
																		v1014 = bic_r(v979, v1013);
																		v1015 = any(&v1014);
																		if v1015 {
																			'b209: {
																				v1018 = v105;
																				v1019 = and_r(v1014, v1018);
																				v1020 = any(&v1019);
																				if v1020 {
																					'b217: {
																						v1037 = eq64(v469, v73);
																						v1038 = v1037;
																						v1039 = bic_r(v1019, v1038);
																						v1040 = any(&v1039);
																						if v1040 {
																							v1046 = ib8d8030f930995dd(cx, fp.wrapping_add(20480), v1039, a0, v469);
																							v1047 = bsl_r(v1039, v1046, v1037);
																							v1050 = v1047;
																							break 'b217;
																						} else {
																							v1050 = v1037;
																							break 'b217;
																						}
																					}
																					v1051 = bsl_r(v1019, v1050, v105);
																					v1043 = v1051;
																					break 'b209;
																				} else {
																					v1043 = v105;
																					break 'b209;
																				}
																			}
																			v1044 = bsl_r(v1014, v1043, v1012);
																			v1023 = v1044;
																			break 'b200;
																		} else {
																			v1023 = v1012;
																			break 'b200;
																		}
																	}
																	v1026 = orr_r(v801, and_r(v1023, v426));
																	v1027 = bic_r(v979, v1026);
																	v1028 = v1023;
																	v1029 = bic_r(v1027, v1028);
																	v1032 = bsl_r(v979, bsl_r(v1027, bsl_r(v1029, splat(3u32 as u32), splat(2u32 as u32)), splat(1u32 as u32)), v990);
																	v1033 = bic_r(v979, v992);
																	v1035 = bsl_r(v979, bsl_r(v1033, v903, splat(255u32 as u32)), v995);
																	(v1000, v1001, v1002, v1003, v1004) = (v985, v1032, v1035, v996, v984);
																	break 'b187;
																} else {
																	(v1000, v1001, v1002, v1003, v1004) = (v985, v990, v995, v996, v984);
																	break 'b187;
																}
															} else {
																(v1000, v1001, v1002, v1003, v1004) = (v910, v911, v912, splat(0u32 as u32), v909);
																break 'b187;
															}
														}
														v1005 = bic_r(v830, v787);
														v1006 = bic_r(v1005, v1000);
														v1007 = any(&v1006);
														if v1007 {
															'b212: {
																v1053 = ceq_r(v1001, splat(1u32 as u32));
																v1056 = orr_r(v1053, ceq_r(v1001, splat(2u32 as u32)));
																v1057 = and_r(v1006, v1056);
																v1058 = any(&v1057);
																if v1058 {
																	'b218: {
																		v1062 = ceq_r(v903, splat(4294967295u32 as u32));
																		v1063 = bic_r(v1057, v1062);
																		v1064 = any(&v1063);
																		if v1064 {
																			v1120 = ceq_r(v903, splat(2u32 as u32));
																			v1121 = bic_r(v1063, v1120);
																			v1123 = ceq_r(v903, splat(3u32 as u32));
																			v1124 = bic_r(v1121, v1123);
																			v1126 = ceq_r(v903, splat(6u32 as u32));
																			v1127 = bic_r(v1124, v1126);
																			v1131 = bsl_r(v1063, bsl_r(v1121, bsl_r(v1124, bsl_r(v1127, splat(1u32 as u32), splat(4294967295u32 as u32)), splat(2u32 as u32)), splat(3u32 as u32)), splat(4294967295u32 as u32));
																			v1134 = v1131;
																			break 'b218;
																		} else {
																			v1134 = splat(4294967295u32 as u32);
																			break 'b218;
																		}
																	}
																	'b231: {
																		v1136 = cne_r(v1134, splat(4294967295u32 as u32));
																		v1137 = and_r(v1057, v1136);
																		v1138 = any(&v1137);
																		if v1138 {
																			'b235: {
																				v1140 = { let lo: R<1> = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(13824)).wrapping_add(0) as *const u32).add(8 * r)) }]); let hi: R<1> = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(13824)).wrapping_add(128) as *const u32).add(8 * r)) }]); { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = if r < 1 { lo.0[r] } else { hi.0[r - 1] }; r += 1; } R(_o) } };
																				v1142 = ie95b333a2a17db71(cx, fp.wrapping_add(20480), v1137, a0, v71, v72, v1140, v467, cat_w(v1134, R([vdupq_n_u32(0); 1])));
																				v1143 = cne_r(v1142, splat(4294967295u32 as u32));
																				v1144 = v1143;
																				v1145 = and_r(v1137, v1144);
																				v1146 = any(&v1145);
																				if v1146 {
																					v1156 = cat_w(v1142, R([vdupq_n_u32(0); 1]));
																					v1157 = fla((fp as u64).wrapping_add(18688), 4);
																					v1624 = (fp as u64).wrapping_add(18688);
																					v1158 = i9fe7c9540716f6d5(cx, fp.wrapping_add(20480), v1145, splat64(a0 as u64), v71, v1156, v1624);
																					v1160 = bsl_r(v1145, ceq_r(v1158, splat(1u32 as u32)), v1143);
																					v1163 = v1160;
																					break 'b235;
																				} else {
																					v1163 = v1143;
																					break 'b235;
																				}
																			}
																			v1164 = v1163;
																			v1165 = and_r(v1137, v1164);
																			v1166 = any(&v1165);
																			if v1166 {
																				v1168 = fla((fp as u64).wrapping_add(18688), 4);
																				v1169 = { let lo: R<1> = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(18688)).wrapping_add(0) as *const u32).add(8 * r)) }]); let hi: R<1> = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(18688)).wrapping_add(128) as *const u32).add(8 * r)) }]); { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = if r < 1 { lo.0[r] } else { hi.0[r - 1] }; r += 1; } R(_o) } };
																				v1170 = iab6aa1a725d3dd8d(cx, fp.wrapping_add(20480), v1165, splat64(a1 as u64), a4, v789, v1169);
																				v1172 = cne_r(v1170, splat(4294967295u32 as u32));
																				v1173 = and_r(v1165, v1172);
																				v1174 = any(&v1173);
																				if v1174 {
																					'b256: {
																						v1179 = add_r(a4, mul_r(splat(4u32 as u32), add_r(v1170, splat(1u32 as u32))));
																						v1182 = ld_u32((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v1173, v1179), 1);
																						v1184 = and_r(R([{ let r = 0usize; vshlq_u32(v1182.0[r], vdupq_n_s32(-(((8u32 as u32) % 32) as i32))) }]), splat(255u32 as u32));
																						v1185 = clt_r(v1184, splat(6u32 as u32));
																						v1186 = v1185;
																						v1187 = and_r(v1173, v1186);
																						v1188 = any(&v1187);
																						if v1188 {
																							v1192 = and_r(R([{ let r = 0usize; vshlq_u32(v1182.0[r], vdupq_n_s32(-(((16u32 as u32) % 32) as i32))) }]), splat(255u32 as u32));
																							v1194 = ceq_r(v1184, splat(2u32 as u32));
																							v1195 = bic_r(v1187, v1194);
																							v1197 = ceq_r(v1184, splat(3u32 as u32));
																							v1198 = bic_r(v1195, v1197);
																							v1200 = ceq_r(v1184, splat(6u32 as u32));
																							v1201 = bic_r(v1198, v1200);
																							v1206 = bsl_r(v1187, ceq_r(v1192, bsl_r(v1195, bsl_r(v1198, bsl_r(v1201, splat(1u32 as u32), splat(4294967295u32 as u32)), splat(2u32 as u32)), splat(3u32 as u32))), v1185);
																							v1209 = v1206;
																							break 'b256;
																						} else {
																							v1209 = v1185;
																							break 'b256;
																						}
																					}
																					v1210 = v1209;
																					v1211 = and_r(v1173, v1210);
																					v1212 = bsl_r(v1211, v1182, splat(4294967295u32 as u32));
																					v1149 = v1212;
																					break 'b231;
																				} else {
																					v1149 = splat(4294967295u32 as u32);
																					break 'b231;
																				}
																			} else {
																				v1149 = splat(4294967295u32 as u32);
																				break 'b231;
																			}
																		} else {
																			v1149 = splat(4294967295u32 as u32);
																			break 'b231;
																		}
																	}
																	'b242: {
																		v1151 = cne_r(v1149, splat(4294967295u32 as u32));
																		v1152 = and_r(v1057, v1151);
																		v1153 = bic_r(v1057, v1151);
																		v1154 = any(&v1152);
																		if v1154 {
																			v1215 = bsl_r(v1152, and_r(v1149, splat(255u32 as u32)), splat(255u32 as u32));
																			v1218 = v1215;
																			break 'b242;
																		} else {
																			v1218 = splat(255u32 as u32);
																			break 'b242;
																		}
																	}
																	v1223 = orr_r(ceq_r(and_r(v74, ceq_r(v903, splat(6u32 as u32))), R([vdupq_n_u32(0); 1])), v801);
																	v1224 = and_r(v1153, v1223);
																	v1225 = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(12288)).wrapping_add(0) as *const u32).add(8 * r)) }]);
																	v1226 = bsl_r(v1224, v1225, splat(4294967295u32 as u32));
																	v1227 = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(12288)).wrapping_add(0) as *const u32).add(8 * r)) }]);
																	v1228 = bsl_r(v1224, v1227, v1218);
																	v1229 = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(12288)).wrapping_add(0) as *const u32).add(8 * r)) }]);
																	{ let v = add_r(v1229, splat(1u32 as u32)); { let o: R<1> = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(12288)).wrapping_add(0) as *const u32).add(8 * r)) }]); let w: R<1> = bsl_r(v1224, v, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(12288)).wrapping_add(0) as *mut u32).add(8 * r), w.0[r]); } } }
																	(v1067, v1068) = (v1226, v1228);
																	break 'b212;
																} else {
																	(v1067, v1068) = (splat(4294967295u32 as u32), splat(255u32 as u32));
																	break 'b212;
																}
															}
															v1070 = add_r(a4, mul_r(splat(4u32 as u32), v789));
															{ let i = words1(v1070); stj_u32(v1006, v1001, |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
															v1076 = add_r(a4, mul_r(splat(4u32 as u32), add_r(v789, splat(1u32 as u32))));
															v1078 = add64(splat64(a1 as u64), cat_w(v1076, R([vdupq_n_u32(0); 1])));
															{ let i = words1(v1076); stj_u32(v1006, (lo::<1, 2>(v469)), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
															v1083 = add_r(a4, mul_r(splat(4u32 as u32), add_r(v789, splat(2u32 as u32))));
															{ let i = words1(v1083); stj_u32(v1006, v471, |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
															v1089 = add_r(a4, mul_r(splat(4u32 as u32), add_r(v789, splat(3u32 as u32))));
															v1091 = add64(splat64(a1 as u64), cat_w(v1089, R([vdupq_n_u32(0); 1])));
															v1093 = orr_r(v1002, R([{ let r = 0usize; vshlq_u32(v814.0[r], vdupq_n_s32((((8u32 as u32) % 32) as i32))) }]));
															{ let i = words1(v1089); stj_u32(v1006, orr_r(v1093, R([{ let r = 0usize; vshlq_u32(v1003.0[r], vdupq_n_s32((((16u32 as u32) % 32) as i32))) }])), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
															v1099 = add_r(a4, mul_r(splat(4u32 as u32), add_r(v789, splat(4u32 as u32))));
															v1101 = add64(splat64(a1 as u64), cat_w(v1099, R([vdupq_n_u32(0); 1])));
															v1102 = { let lo: R<1> = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(13824)).wrapping_add(0) as *const u32).add(8 * r)) }]); let hi: R<1> = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(13824)).wrapping_add(128) as *const u32).add(8 * r)) }]); { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = if r < 1 { lo.0[r] } else { hi.0[r - 1] }; r += 1; } R(_o) } };
															{ let i = words1(v1099); stj_u32(v1006, (lo::<1, 2>(v1102)), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
															v1107 = add_r(a4, mul_r(splat(4u32 as u32), add_r(v789, splat(5u32 as u32))));
															v1109 = add64(splat64(a1 as u64), cat_w(v1107, R([vdupq_n_u32(0); 1])));
															{ let i = words1(v1107); stj_u32(v1006, (lo::<1, 2>(v467)), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
															v1114 = add_r(a4, mul_r(splat(4u32 as u32), add_r(v789, splat(6u32 as u32))));
															{ let i = words1(v1114); stj_u32(v1006, v1067, |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
															(v1233, v1234, v1235) = (v1006, 0u32, splat(0u32 as u32));
															'l219: loop {
																'b234: {
																	v1236 = any(&v1233);
																	if v1236 {
																		v1255 = clt_r(splat(v1234 as u32), v471);
																		v1256 = and_r(v1233, v1255);
																		v1257 = any(&v1256);
																		if v1257 {
																			'b245: {
																				v1260 = { let lo: R<1> = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(13824)).wrapping_add(0) as *const u32).add(8 * r)) }]); let hi: R<1> = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(13824)).wrapping_add(128) as *const u32).add(8 * r)) }]); { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = if r < 1 { lo.0[r] } else { hi.0[r - 1] }; r += 1; } R(_o) } };
																				v1262 = ie95b333a2a17db71(cx, fp.wrapping_add(20480), v1256, a0, v71, v72, v1260, v467, splat64(((v1234 as i64)) as u64));
																				v1263 = cat_w(v1262, R([vdupq_n_u32(0); 1]));
																				v1264 = fla((fp as u64).wrapping_add(18688), 4);
																				v1625 = (fp as u64).wrapping_add(18688);
																				v1265 = i9fe7c9540716f6d5(cx, fp.wrapping_add(20480), v1256, splat64(a0 as u64), v71, v1263, v1625);
																				v1266 = add_r(v789, splat(8u32 as u32));
																				v1268 = add_r(v1266, splat(4u32.wrapping_mul(v1234) as u32));
																				v1270 = add_r(a4, mul_r(splat(4u32 as u32), v1268));
																				v1272 = add64(splat64(a1 as u64), cat_w(v1270, R([vdupq_n_u32(0); 1])));
																				{ let i = words1(v1270); stj_u32(v1256, splat(0u32 as u32), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																				v1275 = ceq_r(v1265, splat(1u32 as u32));
																				v1276 = and_r(v1256, v1275);
																				v1277 = any(&v1276);
																				if v1277 {
																					v1280 = { let lo: R<1> = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(18688)).wrapping_add(0) as *const u32).add(8 * r)) }]); let hi: R<1> = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(18688)).wrapping_add(128) as *const u32).add(8 * r)) }]); { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = if r < 1 { lo.0[r] } else { hi.0[r - 1] }; r += 1; } R(_o) } };
																					v1281 = iab6aa1a725d3dd8d(cx, fp.wrapping_add(20480), v1276, splat64(a1 as u64), a4, v1268, v1280);
																					v1282 = cne_r(v1281, splat(4294967295u32 as u32));
																					v1285 = and_r(v1282, cge_r(v1281, v789));
																					v1286 = and_r(v1276, v1285);
																					v1287 = bic_r(v1276, v1285);
																					v1288 = bsl_r(v1286, splat(3u32 as u32), v1265);
																					v1291 = add_r(a4, mul_r(splat(4u32 as u32), add_r(v1281, splat(1u32 as u32))));
																					v1293 = add64(splat64(a1 as u64), cat_w(v1291, R([vdupq_n_u32(0); 1])));
																					v1294 = ld_u32(base_on(&v1286, 0u64.wrapping_add((a1 as u64))), ix_on(v1286, v1291), 1);
																					v1295 = bsl_r(v1286, v1294, splat(0u32 as u32));
																					v1296 = any(&v1287);
																					if v1296 {
																						v1339 = v1282;
																						v1340 = and_r(v1287, v1339);
																						v1341 = bic_r(v1287, v1339);
																						v1342 = bsl_r(v1340, splat(2u32 as u32), v1288);
																						v1343 = ld_u32(base_on(&v1340, 0u64.wrapping_add((a1 as u64))), ix_on(v1340, v1291), 1);
																						v1344 = bsl_r(v1340, v1343, v1295);
																						v1345 = any(&v1341);
																						if v1345 {
																							'b257: {
																								v1349 = and_r(v74, cne_r(v903, splat(4294967295u32 as u32)));
																								v1352 = and_r(v1349, splat(if ((v1234 == 0u32)) { u32::MAX } else { 0 }));
																								v1353 = and_r(v1341, v1352);
																								v1354 = bic_r(v1341, v1352);
																								v1355 = any(&v1353);
																								if v1355 {
																									v1358 = bsl_r(v1353, splat(65535u32 as u32), v1344);
																									v1361 = v1358;
																									break 'b257;
																								} else {
																									v1361 = v1344;
																									break 'b257;
																								}
																							}
																							v1362 = any(&v1354);
																							if v1362 {
																								v1365 = ceq_r(v903, splat(4294967295u32 as u32));
																								v1366 = bic_r(v1354, v1365);
																								v1369 = orr_r(v1068, R([{ let r = 0usize; vshlq_u32(bsl_r(v1366, v903, splat(254u32 as u32)).0[r], vdupq_n_s32((((8u32 as u32) % 32) as i32))) }]));
																								v1372 = bsl_r(v1354, orr_r(v1369, splat(v1234.wrapping_shl(16u32 as u32) as u32)), v1361);
																								(v1299, v1300) = (v1342, v1372);
																								break 'b245;
																							} else {
																								(v1299, v1300) = (v1342, v1361);
																								break 'b245;
																							}
																						} else {
																							(v1299, v1300) = (v1342, v1344);
																							break 'b245;
																						}
																					} else {
																						(v1299, v1300) = (v1288, v1295);
																						break 'b245;
																					}
																				} else {
																					(v1299, v1300) = (v1265, splat(0u32 as u32));
																					break 'b245;
																				}
																			}
																			v1301 = ceq_r(v1299, splat(2u32 as u32));
																			v1303 = orr_r(v1301, ceq_r(v1299, splat(4u32 as u32)));
																			v1306 = orr_r(v1303, ceq_r(v1299, splat(5u32 as u32)));
																			v1307 = and_r(v1256, v1306);
																			v1310 = bsl_r(v1307, orr_r(v1235, splat(1u32.wrapping_shl(v1234 as u32) as u32)), v1235);
																			{ let i = words1(v1270); stj_u32(v1256, v1299, |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																			v1314 = add_r(a4, mul_r(splat(4u32 as u32), add_r(v1268, splat(1u32 as u32))));
																			{ let i = words1(v1314); stj_u32(v1256, v1300, |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																			v1320 = add_r(a4, mul_r(splat(4u32 as u32), add_r(v1268, splat(2u32 as u32))));
																			v1322 = add64(splat64(a1 as u64), cat_w(v1320, R([vdupq_n_u32(0); 1])));
																			v1323 = { let lo: R<1> = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(18688)).wrapping_add(0) as *const u32).add(8 * r)) }]); let hi: R<1> = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(18688)).wrapping_add(128) as *const u32).add(8 * r)) }]); { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = if r < 1 { lo.0[r] } else { hi.0[r - 1] }; r += 1; } R(_o) } };
																			{ let i = words1(v1320); stj_u32(v1256, (lo::<1, 2>(v1323)), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																			v1328 = add_r(a4, mul_r(splat(4u32 as u32), add_r(v1268, splat(3u32 as u32))));
																			v1330 = add64(splat64(a1 as u64), cat_w(v1328, R([vdupq_n_u32(0); 1])));
																			v1331 = { let lo: R<1> = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(18688)).wrapping_add(0) as *const u32).add(8 * r)) }]); let hi: R<1> = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(18688)).wrapping_add(128) as *const u32).add(8 * r)) }]); { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = if r < 1 { lo.0[r] } else { hi.0[r - 1] }; r += 1; } R(_o) } };
																			{ let i = words1(v1328); stj_u32(v1256, (lo::<1, 2>(shr64(v1331, (32u64 as u32) % 64))), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																			v1336 = bic_r(v1256, v1000);
																			v1337 = any(&v1336);
																			if v1337 {
																				v1375 = v1234.wrapping_add(1u32);
																				(v1233, v1234, v1235) = (v1336, v1375, v1310);
																				continue 'l219;
																			} else {
																				v1238 = v1310;
																				break 'b234;
																			}
																		} else {
																			v1238 = v1235;
																			break 'b234;
																		}
																	} else {
																		v1238 = v1235;
																		break 'b234;
																	}
																}
																v1241 = add_r(a4, mul_r(splat(4u32 as u32), add_r(v789, splat(7u32 as u32))));
																{ let i = words1(v1241); stj_u32(v1006, v1238, |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																v1248 = bsl_r(v1006, add_r(v789, add_r(splat(8u32 as u32), mul_r(splat(4u32 as u32), v471))), v789);
																v1250 = ne64(v468, splat64(v77 as u64));
																v1251 = and_r(v1006, v1250);
																v1252 = bsl_r(v1251, splat(if false { u32::MAX } else { 0 }), v426);
																(v760, v761, v762, v763, v764, v765) = (v1000, v1248, v1004, v1001, v1002, v1252);
																break 'b88;
															}
														} else {
															(v760, v761, v762, v763, v764, v765) = (v1000, v789, v1004, v1001, v1002, v426);
															break 'b88;
														}
													} else {
														(v760, v761, v762, v763, v764, v765) = (v825, v789, v826, v829, v425, v426);
														break 'b88;
													}
												}
											} else {
												(v760, v761, v762, v763, v764, v765) = (v788, v789, v790, v424, v425, v426);
												break 'b88;
											}
										} else {
											(v760, v761, v762, v763, v764, v765) = (v743, v744, v745, v424, v425, v426);
											break 'b88;
										}
									}
									v766 = bic_r(v437, v760);
									v767 = any(&v766);
									if v767 {
										v1378 = v419.wrapping_add(1u32);
										(v418, v419, v420, v421, v422, v423, v424, v425, v426) = (v766, v1378, v462, v761, v760, v762, v763, v764, v765);
										continue 'l33;
									} else {
										(v429, v430, v431) = (v760, v761, v762);
										break 'b45;
									}
								} else {
									(v429, v430, v431) = (v422, v421, v423);
									break 'b45;
								}
							} else {
								(v429, v430, v431) = (v422, v421, v423);
								break 'b45;
							}
						}
						v432 = bic_r(v272, v429);
						v433 = any(&v432);
						if v433 {
							'b62: {
								v1381 = and_r(v432, v190);
								v1382 = any(&v1381);
								if v1382 {
									v1386 = add_r(a4, mul_r(splat(4u32 as u32), v430));
									stg_u32_o((0u64.wrapping_add((a1 as u64))) as *mut u8, v1386, 1, v1381, splat(8u32 as u32));
									v1392 = add_r(a4, mul_r(splat(4u32 as u32), add_r(v430, splat(1u32 as u32))));
									stg_u32_o((0u64.wrapping_add((a1 as u64))) as *mut u8, v1392, 1, v1381, v124);
									v1398 = add_r(a4, mul_r(splat(4u32 as u32), add_r(v430, splat(2u32 as u32))));
									stg_u32_o((0u64.wrapping_add((a1 as u64))) as *mut u8, v1398, 1, v1381, splat(0u32 as u32));
									v1404 = add_r(a4, mul_r(splat(4u32 as u32), add_r(v430, splat(3u32 as u32))));
									stg_u32_o((0u64.wrapping_add((a1 as u64))) as *mut u8, v1404, 1, v1381, splat(255u32 as u32));
									v1410 = add_r(a4, mul_r(splat(4u32 as u32), add_r(v430, splat(4u32 as u32))));
									stg_u32_o((0u64.wrapping_add((a1 as u64))) as *mut u8, v1410, 1, v1381, splat(4294967295u32 as u32));
									v1416 = add_r(a4, mul_r(splat(4u32 as u32), add_r(v430, splat(5u32 as u32))));
									stg_u32_o((0u64.wrapping_add((a1 as u64))) as *mut u8, v1416, 1, v1381, splat(4294967295u32 as u32));
									v1422 = add_r(a4, mul_r(splat(4u32 as u32), add_r(v430, splat(6u32 as u32))));
									stg_u32_o((0u64.wrapping_add((a1 as u64))) as *mut u8, v1422, 1, v1381, splat(4294967295u32 as u32));
									v1428 = add_r(a4, mul_r(splat(4u32 as u32), add_r(v430, splat(7u32 as u32))));
									stg_u32_o((0u64.wrapping_add((a1 as u64))) as *mut u8, v1428, 1, v1381, splat(0u32 as u32));
									v1432 = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(12288)).wrapping_add(0) as *const u32).add(8 * r)) }]);
									{ let i = words1(v202); stj_u32(v1381, v1432, |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
									v1434 = bsl_r(v1381, splat(0u32 as u32), v431);
									v1435 = orr_r(v429, v1381);
									(v1438, v1439) = (v1435, v1434);
									break 'b62;
								} else {
									(v1438, v1439) = (v429, v431);
									break 'b62;
								}
							}
							v1440 = bic_r(v432, v1438);
							v1441 = any(&v1440);
							if v1441 {
								v1444 = add_r(a4, mul_r(splat(4u32 as u32), v430));
								stg_u32_o((0u64.wrapping_add((a1 as u64))) as *mut u8, v1444, 1, v1440, splat(6u32 as u32));
								v1450 = add_r(a4, mul_r(splat(4u32 as u32), add_r(v430, splat(1u32 as u32))));
								stg_u32_o((0u64.wrapping_add((a1 as u64))) as *mut u8, v1450, 1, v1440, v124);
								v1456 = add_r(a4, mul_r(splat(4u32 as u32), add_r(v430, splat(2u32 as u32))));
								stg_u32_o((0u64.wrapping_add((a1 as u64))) as *mut u8, v1456, 1, v1440, v110);
								v1462 = add_r(a4, mul_r(splat(4u32 as u32), add_r(v430, splat(3u32 as u32))));
								stg_u32_o((0u64.wrapping_add((a1 as u64))) as *mut u8, v1462, 1, v1440, splat(255u32 as u32));
								v1468 = add_r(a4, mul_r(splat(4u32 as u32), add_r(v430, splat(4u32 as u32))));
								stg_u32_o((0u64.wrapping_add((a1 as u64))) as *mut u8, v1468, 1, v1440, splat(4294967295u32 as u32));
								v1474 = add_r(a4, mul_r(splat(4u32 as u32), add_r(v430, splat(5u32 as u32))));
								stg_u32_o((0u64.wrapping_add((a1 as u64))) as *mut u8, v1474, 1, v1440, splat(4294967295u32 as u32));
								v1480 = add_r(a4, mul_r(splat(4u32 as u32), add_r(v430, splat(6u32 as u32))));
								stg_u32_o((0u64.wrapping_add((a1 as u64))) as *mut u8, v1480, 1, v1440, splat(4294967295u32 as u32));
								(v1486, v1487, v1488, v1489, v1490) = (v1440, 0u32, v1439, v1438, splat(0u32 as u32));
								'l71: loop {
									'b82: {
										v1491 = any(&v1486);
										if v1491 {
											v1500 = clt_r(splat(v1487 as u32), v110);
											v1501 = and_r(v1486, v1500);
											v1502 = any(&v1501);
											if v1502 {
												'b101: {
													v1506 = i71ee0eecbbaafce2(cx, fp.wrapping_add(20480), v1501, a0, v71, v72, v109, v109, ((v1487 as i64)));
													v1508 = ceq_r(v1506, splat(4294967295u32 as u32));
													v1509 = and_r(v1501, v1508);
													v1510 = bsl_r(v1509, splat(8u32 as u32), v1488);
													v1511 = orr_r(v1489, v1509);
													v1512 = bic_r(v1501, v1511);
													v1513 = any(&v1512);
													if v1513 {
														'b107: {
															v1516 = cat_w(v1506, R([vdupq_n_u32(0); 1]));
															v1517 = fla((fp as u64).wrapping_add(13824), 4);
															v1626 = (fp as u64).wrapping_add(13824);
															v1518 = i9fe7c9540716f6d5(cx, fp.wrapping_add(20480), v1512, splat64(a0 as u64), v71, v1516, v1626);
															v1519 = add_r(v430, splat(8u32 as u32));
															v1521 = add_r(v1519, splat(4u32.wrapping_mul(v1487) as u32));
															v1523 = ceq_r(v1518, splat(1u32 as u32));
															v1524 = and_r(v1512, v1523);
															v1525 = bic_r(v1512, v1523);
															v1526 = any(&v1524);
															if v1526 {
																v1535 = { let lo: R<1> = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(13824)).wrapping_add(0) as *const u32).add(8 * r)) }]); let hi: R<1> = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(13824)).wrapping_add(128) as *const u32).add(8 * r)) }]); { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = if r < 1 { lo.0[r] } else { hi.0[r - 1] }; r += 1; } R(_o) } };
																v1536 = iab6aa1a725d3dd8d(cx, fp.wrapping_add(20480), v1524, splat64(a1 as u64), a4, v430, v1535);
																v1538 = ceq_r(v1536, splat(4294967295u32 as u32));
																v1539 = and_r(v1524, v1538);
																v1540 = bsl_r(v1539, splat(6u32 as u32), v1510);
																v1541 = orr_r(v1511, v1539);
																v1542 = bic_r(v1524, v1541);
																v1543 = bsl_r(v1542, splat(2u32 as u32), v1518);
																v1546 = add_r(a4, mul_r(splat(4u32 as u32), add_r(v1536, splat(1u32 as u32))));
																v1549 = ld_u32(base_on(&v1542, 0u64.wrapping_add((a1 as u64))), ix_on(v1542, v1546), 1);
																v1550 = bsl_r(v1542, v1549, splat(0u32 as u32));
																(v1553, v1554, v1555, v1556) = (v1543, v1540, v1541, v1550);
																break 'b107;
															} else {
																(v1553, v1554, v1555, v1556) = (v1518, v1510, v1511, splat(0u32 as u32));
																break 'b107;
															}
														}
														v1558 = ceq_r(v1553, splat(6u32 as u32));
														v1559 = and_r(v1525, v1558);
														v1560 = bic_r(v1525, v1558);
														v1561 = bsl_r(v1559, splat(6u32 as u32), v1554);
														v1562 = orr_r(v1555, v1559);
														v1564 = ceq_r(v1553, splat(0u32 as u32));
														v1565 = and_r(v1560, v1564);
														v1566 = bsl_r(v1565, splat(8u32 as u32), v1561);
														v1567 = orr_r(v1562, v1565);
														v1568 = bic_r(v1512, v1567);
														v1569 = any(&v1568);
														if v1569 {
															v1573 = bsl_r(v1568, orr_r(v1490, splat(1u32.wrapping_shl(v1487 as u32) as u32)), v1490);
															v1575 = add_r(a4, mul_r(splat(4u32 as u32), v1521));
															{ let i = words1(v1575); stj_u32(v1568, v1553, |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
															v1581 = add_r(a4, mul_r(splat(4u32 as u32), add_r(v1521, splat(1u32 as u32))));
															{ let i = words1(v1581); stj_u32(v1568, v1556, |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
															v1587 = add_r(a4, mul_r(splat(4u32 as u32), add_r(v1521, splat(2u32 as u32))));
															v1589 = add64(splat64(a1 as u64), cat_w(v1587, R([vdupq_n_u32(0); 1])));
															v1590 = { let lo: R<1> = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(13824)).wrapping_add(0) as *const u32).add(8 * r)) }]); let hi: R<1> = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(13824)).wrapping_add(128) as *const u32).add(8 * r)) }]); { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = if r < 1 { lo.0[r] } else { hi.0[r - 1] }; r += 1; } R(_o) } };
															{ let i = words1(v1587); stj_u32(v1568, (lo::<1, 2>(v1590)), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
															v1595 = add_r(a4, mul_r(splat(4u32 as u32), add_r(v1521, splat(3u32 as u32))));
															v1597 = add64(splat64(a1 as u64), cat_w(v1595, R([vdupq_n_u32(0); 1])));
															v1598 = { let lo: R<1> = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(13824)).wrapping_add(0) as *const u32).add(8 * r)) }]); let hi: R<1> = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(13824)).wrapping_add(128) as *const u32).add(8 * r)) }]); { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = if r < 1 { lo.0[r] } else { hi.0[r - 1] }; r += 1; } R(_o) } };
															{ let i = words1(v1595); stj_u32(v1568, (lo::<1, 2>(shr64(v1598, (32u64 as u32) % 64))), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
															(v1529, v1530, v1531) = (v1567, v1566, v1573);
															break 'b101;
														} else {
															(v1529, v1530, v1531) = (v1567, v1566, v1490);
															break 'b101;
														}
													} else {
														(v1529, v1530, v1531) = (v1511, v1510, v1490);
														break 'b101;
													}
												}
												v1532 = bic_r(v1501, v1529);
												v1533 = any(&v1532);
												if v1533 {
													v1605 = v1487.wrapping_add(1u32);
													(v1486, v1487, v1488, v1489, v1490) = (v1532, v1605, v1530, v1529, v1531);
													continue 'l71;
												} else {
													(v1493, v1494, v1495) = (v1529, v1531, v1530);
													break 'b82;
												}
											} else {
												(v1493, v1494, v1495) = (v1489, v1490, v1488);
												break 'b82;
											}
										} else {
											(v1493, v1494, v1495) = (v1489, v1490, v1488);
											break 'b82;
										}
									}
									v1496 = bic_r(v1440, v1493);
									v1497 = any(&v1496);
									if v1497 {
										v1610 = add_r(a4, mul_r(splat(4u32 as u32), add_r(v430, splat(7u32 as u32))));
										stg_u32_o((0u64.wrapping_add((a1 as u64))) as *mut u8, v1610, 1, v1496, v1494);
										v1614 = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(12288)).wrapping_add(0) as *const u32).add(8 * r)) }]);
										{ let i = words1(v202); stj_u32(v1496, v1614, |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
										v1616 = bsl_r(v1496, splat(0u32 as u32), v1495);
										v89 = v1616;
										break 'b4;
									} else {
										v89 = v1495;
										break 'b4;
									}
								}
							} else {
								v89 = v1439;
								break 'b4;
							}
						} else {
							v89 = v431;
							break 'b4;
						}
					}
				} else {
					v89 = v270;
					break 'b4;
				}
			}
		} else {
			v89 = splat(0u32 as u32);
			break 'b4;
		}
	}
	return v89;
}

/// `fx_checked_here`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn iafb8e4570c6f70e7(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: R<1>) -> R<1> {
	let mut v0: R<1>;
	let mut v15: u64;
	let mut v17: u32;
	let mut v19: u32;
	let mut v21: u32;
	let mut v22: R<1>;
	let mut v25: R<1>;
	let mut v28: R<1>;
	let mut v29: bool;
	let mut v34: R<1>;
	let mut v35: R<1>;
	let mut v36: R<1>;
	let mut v39: R<1>;
	let mut v42: R<1>;
	let mut v44: R<1>;
	let mut v48: R<1>;
	let mut v50: R<1>;
	let mut v52: R<1>;
	'b6: {
		'b5: {
			v0 = k;
			v15 = (((a0.wrapping_add(8u64) as u64)) as *const u64).read_unaligned();
			v17 = (((a0.wrapping_add(52u64) as u64)) as *const u32).read_unaligned();
			v19 = (((a0.wrapping_add(44u64) as u64)) as *const u32).read_unaligned();
			v21 = (((a0.wrapping_add(48u64) as u64)) as *const u32).read_unaligned();
			v22 = mul_r(splat(8u32 as u32), a1);
			v25 = add_r(splat(480u32 as u32), mul_r(splat(4u32 as u32), add_r(v22, splat(5u32 as u32))));
			v28 = ldg_u32_o((0u64.wrapping_add((v15 as u64))) as *const u8, ix_on(v0, v25), 1);
			v29 = (v17 == 4u32);
			if v29 {
				if ((v19 == 1u32)) {
					v34 = ceq_r(v28, splat(1u32 as u32));
					v35 = v34;
					v36 = and_r(v0, v35);
					v39 = add_r(splat(480u32 as u32), mul_r(splat(4u32 as u32), add_r(v22, splat(4u32 as u32))));
					v42 = ldg_u32_o(base_on(&v36, 0u64.wrapping_add((v15 as u64))), ix_on(v36, v39), 1);
					v44 = and_r(v34, ceq_r(v42, splat(v21 as u32)));
					v48 = v44;
					break 'b6;
				} else {
					break 'b5;
				}
			} else {
				break 'b5;
			}
		}
		if v29 {
			v50 = ceq_r(v28, splat(3u32 as u32));
			v48 = v50;
			break 'b6;
		} else {
			v52 = ceq_r(v28, splat(0u32 as u32));
			v48 = v52;
			break 'b6;
		}
	}
	return v48;
}

/// `own_get`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn iafcdbfef39fc334d(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: R<1>, a2: u32) -> R<2> {
	let mut v0: R<1>;
	let mut v12: bool;
	let mut v14: u64;
	let mut v16: u32;
	let mut v17: u64;
	let mut v19: u32;
	let mut v21: u64;
	let mut v23: R<1>;
	let mut v26: R<1>;
	let mut v27: R<2>;
	let mut v33: R<2>;
	let mut v30: R<2>;
	let mut v31: R<2>;
	'b3: {
		v0 = k;
		v12 = ((((a0.wrapping_add(24u64) as u64)) as *const u8).read_unaligned() != 0);
		v14 = (((a0.wrapping_add(8u64) as u64)) as *const u64).read_unaligned();
		v16 = (((a0.wrapping_add(20u64) as u64)) as *const u32).read_unaligned();
		v17 = (((a0 as u64)) as *const u64).read_unaligned();
		v19 = (((a0.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
		if v12 {
			v21 = a0.wrapping_add(32u64);
			v23 = add_r(splat(v16 as u32), mul_r(splat(4u32 as u32), a1));
			v26 = ldg_u32_o((0u64.wrapping_add((v14 as u64))) as *const u8, ix_on(v0, v23), 1);
			v27 = ied697c6846f28f14(cx, fp.wrapping_add(9216), v0, v21, v26, a2);
			v33 = v27;
			break 'b3;
		} else {
			v30 = if8c0699a70bbb091(cx, fp.wrapping_add(10752), v0, v17, v19.wrapping_add(40u32), a1, a2);
			v31 = v30;
			v33 = v31;
			break 'b3;
		}
	}
	return v33;
}

/// `consolidate_digests_inner`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ib07574ec201812e0(cx: &Cx, fp: *mut u8, k: R<1>, a27: u64, a28: u64, a29: u32, a30: R<1>, a31: u32) {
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
	let mut v6: R<1>;
	let mut v48: u32;
	let mut v50: u32;
	let mut v51: u32;
	let mut v52: u64;
	let mut v53: u64;
	let mut v55: u64;
	let mut v58: u32;
	let mut v62: u32;
	let mut v66: u64;
	let mut v69: u64;
	let mut v75: u64;
	let mut v76: u64;
	let mut v77: u64;
	let mut v78: u32;
	let mut v80: R<1>;
	let mut v81: R<1>;
	let mut v82: bool;
	let mut v84: u64;
	let mut v89: u32;
	let mut v90: bool;
	let mut v104: R<1>;
	let mut v101: u32;
	let mut v102: bool;
	let mut v95: u32;
	let mut v96: bool;
	let mut v105: R<1>;
	let mut v106: R<1>;
	let mut v108: u32;
	let mut v117: R<1>;
	let mut v113: u32;
	let mut v115: R<1>;
	let mut v121: R<2>;
	let mut v122: R<2>;
	let mut v124: R<2>;
	let mut v128: R<1>;
	let mut v129: R<2>;
	let mut v130: u64;
	let mut v131: u32;
	let mut v132: u64;
	let mut v133: R<2>;
	let mut v135: R<2>;
	let mut v138: u32;
	let mut v139: u64;
	let mut v140: R<2>;
	let mut v142: u32;
	let mut v143: u64;
	let mut v144: R<2>;
	let mut v146: R<2>;
	let mut v148: R<1>;
	let mut v149: R<2>;
	let mut v151: R<2>;
	let mut v118: R<1>;
	v6 = k;
	v48 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v50 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v51 = (((a3 as u64)) as *const u32).read_unaligned();
	v52 = (fp as u64).wrapping_add(8704);
	v53 = (fp as u64).wrapping_add(14336);
	i55014eab7f2cb483(cx, fp.wrapping_add(46592), v6);
	v55 = (fp as u64).wrapping_add(63488);
	core::ptr::copy((v55 as u64) as *const u8, (v53 as u64) as *mut u8, 176);
	core::ptr::copy((v53 as u64) as *const u8, (v52 as u64) as *mut u8, 176);
	v58 = i1589d6829c219f01(cx, fp.wrapping_add(46592), v6, a29);
	if ((v58 == 4294967295u32)) {
		return ;
	} else {
		'b7: {
			v62 = i31c96e1c255d59d3(cx, fp.wrapping_add(46592), v6, v58);
			v66 = a1.wrapping_add((((v58.wrapping_mul(v48) as u64)).wrapping_mul(4u64)));
			v69 = a2.wrapping_add(((v58.wrapping_mul(v50) as u64)));
			v75 = ((v58.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v76 = a4.wrapping_add(v75);
			v77 = a5.wrapping_add(v75);
			v78 = a29.wrapping_sub(v62);
			v80 = ceq_r(a30, splat(0u32 as u32));
			v81 = and_r(v6, v80);
			v82 = any(&v81);
			if v82 {
				'b8: {
					v84 = a27.wrapping_add(0u64);
					v89 = (((v76.wrapping_add((((0u32.wrapping_add(v51) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
					v90 = (v78 >= v89);
					if v90 {
						v104 = splat(if v90 { u32::MAX } else { 0 });
						break 'b8;
					} else {
						'b13: {
							v101 = (((v77.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
							v102 = (v101 != 0u32);
							if v102 {
								v117 = splat(if v102 { u32::MAX } else { 0 });
								break 'b13;
							} else {
								v113 = (((v77.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
								v115 = bsl_r(v81, splat(if ((v113 != 0u32)) { u32::MAX } else { 0 }), splat(if v102 { u32::MAX } else { 0 }));
								v117 = v115;
								break 'b13;
							}
						}
						v118 = bsl_r(v81, v117, splat(if v90 { u32::MAX } else { 0 }));
						v104 = v118;
						break 'b8;
					}
				}
				v105 = v104;
				v106 = bic_r(v81, v105);
				v108 = (words1(bsl_r(v106, splat(0u32 as u32), splat(1u32 as u32)))[first(&v81) & 7] as u32);
				(((v84 as u64)) as *mut u32).write_unaligned(v108);
				break 'b7;
			} else {
				break 'b7;
			}
		}
		v95 = (((a27.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
		v96 = (v95 != 0u32);
		if v96 {
			return ;
		} else {
			v121 = fla((fp as u64).wrapping_add(20992), 216);
			v122 = fla((fp as u64).wrapping_add(27904), 216);
			icb147acc183b4abf(cx, fp.wrapping_add(46592), v6, v52, v66, v69, true);
			v124 = fla((fp as u64).wrapping_add(66560), 216);
			cpyb((fp as u64).wrapping_add(27904), (fp as u64).wrapping_add(66560), &v6, 216);
			cpyb((fp as u64).wrapping_add(20992), (fp as u64).wrapping_add(27904), &v6, 216);
			v128 = ld_u32(((fp as u64).wrapping_add(27904).wrapping_add(212u64)) as *const u8, iota(0), 216);
			v129 = fla((fp as u64).wrapping_add(34816), 64);
			v130 = v66.wrapping_add(4u64);
			v131 = (((v130 as u64)) as *const u32).read_unaligned();
			v132 = i3da52405010071fc(cx, fp.wrapping_add(46592), v6, v52, v131);
			v133 = fla((fp as u64).wrapping_add(36864), 64);
			id73a473afb4cb312(cx, fp.wrapping_add(46592), v6, v132, v128);
			v135 = fla((fp as u64).wrapping_add(49664), 64);
			cpyb((fp as u64).wrapping_add(36864), (fp as u64).wrapping_add(49664), &v6, 64);
			cpyb((fp as u64).wrapping_add(34816), (fp as u64).wrapping_add(36864), &v6, 64);
			v138 = (((v130 as u64)) as *const u32).read_unaligned();
			v139 = i3da52405010071fc(cx, fp.wrapping_add(46592), v6, v52, v138);
			v140 = fla((fp as u64).wrapping_add(39168), 104);
			v142 = (((v66.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
			v143 = i3da52405010071fc(cx, fp.wrapping_add(46592), v6, v52, v142);
			v144 = fla((fp as u64).wrapping_add(46592), 64);
			cpyb((fp as u64).wrapping_add(46592), (fp as u64).wrapping_add(34816), &v6, 64);
			v146 = ld_u64(((fp as u64).wrapping_add(46592)) as *const u8, iota(0), 64);
			v148 = lda_u32_o(add64(v146, splat64(4u64 as u64)), v6);
			v149 = fla((fp as u64).wrapping_add(42496), 104);
			ia9d46fb9902e031a(cx, fp.wrapping_add(46592), v6, splat64(v143 as u64), v121, v148);
			v151 = fla((fp as u64).wrapping_add(72704), 104);
			cpyb((fp as u64).wrapping_add(42496), (fp as u64).wrapping_add(72704), &v6, 104);
			cpyb((fp as u64).wrapping_add(39168), (fp as u64).wrapping_add(42496), &v6, 104);
			ic8f13d0daccdee69(cx, fp.wrapping_add(46592), v6, v121, v129, v140, v78, a30, a31, a28);
			return ;
		}
	}
}

/// `po_is_rows`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ib0a85a2b8dcad678(cx: &Cx, fp: *mut u8, k: R<1>, a0: R<2>, a1: R<2>, a2: R<1>) -> R<1> {
	let mut v0: R<1>;
	let mut v10: R<2>;
	let mut v11: R<2>;
	let mut v12: R<1>;
	let mut v13: R<2>;
	let mut v14: R<2>;
	let mut v15: R<2>;
	let mut v16: R<2>;
	let mut v17: R<1>;
	let mut v18: R<2>;
	let mut v19: R<1>;
	let mut v20: R<2>;
	let mut v21: R<2>;
	let mut v22: R<1>;
	let mut v23: R<2>;
	let mut v24: R<1>;
	v0 = k;
	v10 = lda_u64(a1, v0);
	v11 = add64(a0, splat64(180u64 as u64));
	v12 = lda_u32(v11, v0);
	v13 = add64(a1, splat64(24u64 as u64));
	v14 = lda_u64(v13, v0);
	v15 = add64(a1, splat64(32u64 as u64));
	v16 = lda_u64(v15, v0);
	v17 = icc76240a583a1ffe(cx, fp.wrapping_add(19456), v0, a0, v14, v16, a2);
	v18 = iaaef0555156b2dbf(cx, fp.wrapping_add(19456), v0, a0, v12, v17, splat(4u32 as u32));
	v19 = lda_u32(v11, v0);
	v20 = lda_u64(v13, v0);
	v21 = lda_u64(v15, v0);
	v22 = icc76240a583a1ffe(cx, fp.wrapping_add(19456), v0, a0, v20, v21, a2);
	v23 = iaaef0555156b2dbf(cx, fp.wrapping_add(19456), v0, a0, v19, v22, splat(5u32 as u32));
	v24 = i46db07ec44f55738(cx, fp.wrapping_add(9728), v0, v10, v18, v23);
	return cne_r(v24, splat(0u32 as u32));
}

/// `src_place`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ib0a889100d815029(cx: &Cx, fp: *mut u8, k: R<1>, a0: R<2>, a1: R<2>, a2: R<1>, a3: R<1>, a4: R<1>, a5: R<1>) -> R<1> {
	let mut v0: R<1>;
	let mut v12: R<1>;
	let mut v14: R<1>;
	let mut v16: R<1>;
	let mut v21: R<1>;
	let mut v23: R<1>;
	let mut v26: R<1>;
	let mut v27: R<1>;
	let mut v29: R<1>;
	let mut v31: R<1>;
	let mut v32: R<1>;
	let mut v33: R<1>;
	let mut v34: bool;
	let mut v39: R<1>;
	let mut v40: R<1>;
	let mut v41: bool;
	let mut v36: R<1>;
	let mut v45: R<1>;
	let mut v46: R<1>;
	let mut v47: R<1>;
	let mut v48: bool;
	let mut v53: R<1>;
	let mut v54: R<1>;
	let mut v56: R<1>;
	let mut v61: R<1>;
	let mut v62: R<1>;
	let mut v63: R<1>;
	let mut v59: R<1>;
	let mut v64: bool;
	let mut v71: R<1>;
	let mut v72: R<1>;
	let mut v73: bool;
	let mut v97: R<1>;
	let mut v77: R<1>;
	let mut v82: R<1>;
	let mut v83: R<1>;
	let mut v84: R<1>;
	let mut v85: R<1>;
	let mut v89: R<1>;
	let mut v90: R<1>;
	let mut v91: R<1>;
	let mut v93: R<1>;
	let mut v94: R<1>;
	let mut v68: R<1>;
	v0 = k;
	v12 = mul_r(a4, splat(16u32 as u32));
	v14 = mul_r(bsl_r(v0, { let w0 = words1(a5); let w1 = words1(v12); regs1({ let mut _o = [0u32; 8]; let mut j = 0usize; while j < 8 { _o[j] = ((((w0[j] as u32)).checked_div(((w1[j] as u32))).unwrap_or(0)) as u32); j += 1; } _o }) }, R([vdupq_n_u32(0); 1])), v12);
	v16 = mul_r(bsl_r(v0, { let w0 = words1(a5); let w1 = words1(a4); regs1({ let mut _o = [0u32; 8]; let mut j = 0usize; while j < 8 { _o[j] = ((((w0[j] as u32)).checked_div(((w1[j] as u32))).unwrap_or(0)) as u32); j += 1; } _o }) }, R([vdupq_n_u32(0); 1])), a4);
	v21 = lda_u32_o(add64(a1, cat_w(add_r(a2, mul_r(splat(4u32 as u32), a5)), R([vdupq_n_u32(0); 1]))), v0);
	v23 = add_r(v14, sub_r(a5, v16));
	v26 = clt_r(sub_r(a3, v14), v12);
	v27 = bic_r(v0, v26);
	v29 = bsl_r(v27, add_r(v14, v12), a3);
	(v31, v32, v33) = (v0, v14, v23);
	'l1: loop {
		'b6: {
			v34 = any(&v31);
			if v34 {
				v39 = clt_r(v32, v29);
				v40 = and_r(v31, v39);
				v41 = any(&v40);
				if v41 {
					'b10: {
						v45 = ceq_r(v32, v16);
						v46 = and_r(v40, v45);
						v47 = bic_r(v40, v46);
						v48 = any(&v47);
						if v48 {
							v53 = clt_r(sub_r(v29, v32), a4);
							v54 = bic_r(v47, v53);
							v56 = bsl_r(v54, add_r(v32, a4), v29);
							(v61, v62, v63) = (v47, v32, v56);
							'l9: loop {
								'b17: {
									v64 = any(&v61);
									if v64 {
										v71 = clt_r(v62, v63);
										v72 = and_r(v61, v71);
										v73 = any(&v72);
										if v73 {
											v77 = R([{ let r = 0usize; vshlq_u32(add_r(v62, v63).0[r], vdupq_n_s32(-1)) }]);
											v82 = lda_u32(add64(a1, cat_w(add_r(a2, mul_r(splat(4u32 as u32), v77)), R([vdupq_n_u32(0); 1]))), v72);
											v83 = i32371748ccd95453(cx, fp.wrapping_add(19456), v72, a0, v82, v21);
											v84 = R([{ let r = 0usize; vcltq_s32(vreinterpretq_s32_u32(v83.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r])) }]);
											v85 = ceq_r(v83, splat((0i64 as i32) as u32));
											v89 = orr_r(v84, and_r(v85, clt_r(v82, v21)));
											v90 = and_r(v72, v89);
											v91 = bic_r(v72, v89);
											v93 = bsl_r(v90, add_r(v77, splat(1u32 as u32)), v62);
											v94 = bsl_r(v91, v77, v63);
											(v61, v62, v63) = (v72, v93, v94);
											continue 'l9;
										} else {
											break 'b17;
										}
									} else {
										break 'b17;
									}
								}
								v68 = bsl_r(v47, add_r(v33, sub_r(v62, v32)), v33);
								v59 = v68;
								break 'b10;
							}
						} else {
							v59 = v33;
							break 'b10;
						}
					}
					if v41 {
						v97 = add_r(v32, a4);
						(v31, v32, v33) = (v40, v97, v59);
						continue 'l1;
					} else {
						v36 = v59;
						break 'b6;
					}
				} else {
					v36 = v33;
					break 'b6;
				}
			} else {
				v36 = v33;
				break 'b6;
			}
		}
		return v36;
	}
}

