//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, improper_ctypes_definitions, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use core::arch::aarch64::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::neon::w8::*;
use super::shared::*;

/// `ch_lower`, called.
#[inline(never)]
pub(super) unsafe extern "C" fn i89c11e48547d480b(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0_0: uint32x4_t, a0_1: uint32x4_t, a0_2: uint32x4_t, a0_3: uint32x4_t, a1: u64, a2_0: uint32x4_t, a2_1: uint32x4_t, a3_0: uint32x4_t, a3_1: uint32x4_t, a4_0: uint32x4_t, a4_1: uint32x4_t, a5: u64, a6_0: uint32x4_t, a6_1: uint32x4_t, a7: bool) -> R<2> {
	let k = R([k_0, k_1]);
	let a0 = R([a0_0, a0_1, a0_2, a0_3]);
	let a2 = R([a2_0, a2_1]);
	let a3 = R([a3_0, a3_1]);
	let a4 = R([a4_0, a4_1]);
	let a6 = R([a6_0, a6_1]);
	let mut v24: R<2>;
	let mut v34: R<2>;
	let mut v36: u32;
	let mut v42: i64;
	let mut v58: R<2>;
	let mut v60: R<2>;
	let mut v61: R<2>;
	let mut v62: R<2>;
	let mut v63: bool;
	let mut v65: R<4>;
	let mut v66: R<2>;
	let mut v67: R<4>;
	let mut v68: R<2>;
	let mut v69: R<4>;
	let mut v70: R<2>;
	let mut v71: R<4>;
	let mut v72: R<2>;
	let mut v74: u32;
	let mut v75: i64;
	let mut v77: u32;
	let mut v78: i64;
	let mut v80: u32;
	let mut v81: i64;
	let mut v82: R<4>;
	let mut v1644: u64;
	let mut v83: R<2>;
	let mut v89: R<2>;
	let mut v90: R<4>;
	let mut v91: R<4>;
	let mut v92: R<2>;
	let mut v93: R<2>;
	let mut v94: R<2>;
	let mut v95: R<2>;
	let mut v96: R<2>;
	let mut v87: R<2>;
	let mut v97: bool;
	let mut v135: R<2>;
	let mut v137: R<2>;
	let mut v138: R<2>;
	let mut v139: bool;
	let mut v99: R<2>;
	let mut v100: R<2>;
	let mut v101: R<2>;
	let mut v102: R<2>;
	let mut v142: R<2>;
	let mut v143: R<4>;
	let mut v144: R<2>;
	let mut v145: R<4>;
	let mut v146: R<4>;
	let mut v147: R<2>;
	let mut v148: R<2>;
	let mut v149: R<4>;
	let mut v150: R<4>;
	let mut v151: R<2>;
	let mut v152: R<2>;
	let mut v153: R<2>;
	let mut v154: R<4>;
	let mut v155: R<2>;
	let mut v156: R<2>;
	let mut v157: R<4>;
	let mut v158: R<2>;
	let mut v160: R<2>;
	let mut v161: R<2>;
	let mut v163: R<2>;
	let mut v164: R<2>;
	let mut v167: R<2>;
	let mut v168: R<2>;
	let mut v169: R<2>;
	let mut v170: R<2>;
	let mut v171: R<2>;
	let mut v173: R<2>;
	let mut v174: R<2>;
	let mut v175: bool;
	let mut v103: R<2>;
	let mut v106: R<2>;
	let mut v107: i64;
	let mut v108: R<2>;
	let mut v109: R<2>;
	let mut v111: R<4>;
	let mut v114: R<2>;
	let mut v116: R<4>;
	let mut v119: R<2>;
	let mut v121: R<4>;
	let mut v122: R<2>;
	let mut v124: R<2>;
	let mut v126: R<4>;
	let mut v127: R<4>;
	let mut v128: R<2>;
	let mut v130: R<2>;
	let mut v131: R<2>;
	let mut v132: R<2>;
	let mut v133: bool;
	let mut v178: R<2>;
	let mut v182: R<2>;
	let mut v183: u32;
	let mut v184: R<2>;
	let mut v186: R<2>;
	let mut v187: R<2>;
	let mut v188: bool;
	let mut v191: R<2>;
	let mut v238: R<2>;
	let mut v239: R<4>;
	let mut v241: R<2>;
	let mut v244: R<2>;
	let mut v193: R<2>;
	let mut v197: R<2>;
	let mut v199: R<4>;
	let mut v200: R<2>;
	let mut v201: R<2>;
	let mut v202: R<2>;
	let mut v203: R<2>;
	let mut v207: R<2>;
	let mut v209: R<4>;
	let mut v210: R<2>;
	let mut v214: R<2>;
	let mut v216: R<4>;
	let mut v218: R<2>;
	let mut v222: R<2>;
	let mut v226: R<2>;
	let mut v230: R<2>;
	let mut v235: R<2>;
	let mut v236: bool;
	let mut v245: R<2>;
	let mut v247: R<2>;
	let mut v251: R<2>;
	let mut v255: R<2>;
	let mut v259: R<2>;
	let mut v263: R<2>;
	let mut v267: R<2>;
	let mut v271: R<2>;
	let mut v284: R<2>;
	let mut v285: u32;
	let mut v286: R<2>;
	let mut v287: R<2>;
	let mut v288: R<2>;
	let mut v277: R<2>;
	let mut v278: R<2>;
	let mut v279: R<2>;
	let mut v280: R<2>;
	let mut v289: bool;
	let mut v281: R<2>;
	let mut v282: bool;
	let mut v298: R<2>;
	let mut v299: R<2>;
	let mut v300: bool;
	let mut v291: R<2>;
	let mut v292: R<2>;
	let mut v293: R<2>;
	let mut v427: R<2>;
	let mut v428: u32;
	let mut v429: R<4>;
	let mut v430: R<2>;
	let mut v431: R<2>;
	let mut v432: R<2>;
	let mut v433: R<2>;
	let mut v434: R<2>;
	let mut v435: R<2>;
	let mut v304: R<2>;
	let mut v306: R<2>;
	let mut v307: R<2>;
	let mut v308: R<2>;
	let mut v309: R<2>;
	let mut v310: R<2>;
	let mut v311: bool;
	let mut v294: R<2>;
	let mut v295: bool;
	let mut v436: bool;
	let mut v314: R<4>;
	let mut v315: R<4>;
	let mut v1643: u64;
	let mut v316: R<2>;
	let mut v318: u32;
	let mut v319: u32;
	let mut v320: R<2>;
	let mut v322: R<4>;
	let mut v325: R<2>;
	let mut v326: R<2>;
	let mut v327: R<2>;
	let mut v328: bool;
	let mut v331: R<2>;
	let mut v332: R<2>;
	let mut v333: R<2>;
	let mut v413: R<2>;
	let mut v420: R<2>;
	let mut v422: R<2>;
	let mut v445: R<2>;
	let mut v446: R<2>;
	let mut v447: bool;
	let mut v438: R<2>;
	let mut v439: R<2>;
	let mut v440: R<2>;
	let mut v337: R<4>;
	let mut v338: R<2>;
	let mut v340: R<2>;
	let mut v341: R<2>;
	let mut v342: R<2>;
	let mut v343: R<2>;
	let mut v346: R<2>;
	let mut v349: R<2>;
	let mut v350: R<2>;
	let mut v351: bool;
	let mut v354: R<2>;
	let mut v355: R<2>;
	let mut v334: R<2>;
	let mut v335: bool;
	let mut v450: bool;
	let mut v441: R<2>;
	let mut v442: bool;
	let mut v372: R<2>;
	let mut v357: R<2>;
	let mut v358: R<2>;
	let mut v359: R<2>;
	let mut v360: R<2>;
	let mut v361: R<2>;
	let mut v363: R<2>;
	let mut v364: R<2>;
	let mut v365: R<2>;
	let mut v366: R<2>;
	let mut v367: R<2>;
	let mut v368: bool;
	let mut v410: u32;
	let mut v454: R<2>;
	let mut v457: R<2>;
	let mut v1405: R<2>;
	let mut v1406: bool;
	let mut v375: R<2>;
	let mut v378: R<2>;
	let mut v379: R<2>;
	let mut v382: R<2>;
	let mut v385: u32;
	let mut v386: R<2>;
	let mut v391: u32;
	let mut v392: R<2>;
	let mut v394: R<4>;
	let mut v395: R<4>;
	let mut v399: u32;
	let mut v400: R<2>;
	let mut v402: R<4>;
	let mut v403: R<4>;
	let mut v458: R<2>;
	let mut v459: R<2>;
	let mut v460: R<2>;
	let mut v461: R<2>;
	let mut v462: bool;
	let mut v1410: R<2>;
	let mut v1416: R<2>;
	let mut v1422: R<2>;
	let mut v1428: R<2>;
	let mut v1434: R<2>;
	let mut v1440: R<2>;
	let mut v1446: R<2>;
	let mut v1452: R<2>;
	let mut v1456: R<2>;
	let mut v1458: R<2>;
	let mut v1459: R<2>;
	let mut v1462: R<2>;
	let mut v1463: R<2>;
	let mut v464: bool;
	let mut v467: R<2>;
	let mut v1464: R<2>;
	let mut v1465: bool;
	let mut v495: R<2>;
	let mut v493: R<2>;
	let mut v471: R<4>;
	let mut v472: R<2>;
	let mut v473: R<4>;
	let mut v474: R<4>;
	let mut v475: R<2>;
	let mut v476: R<4>;
	let mut v478: R<2>;
	let mut v479: R<4>;
	let mut v480: R<2>;
	let mut v481: R<4>;
	let mut v482: R<2>;
	let mut v483: R<4>;
	let mut v484: R<4>;
	let mut v485: R<2>;
	let mut v487: R<2>;
	let mut v488: R<2>;
	let mut v489: bool;
	let mut v1468: R<2>;
	let mut v1474: R<2>;
	let mut v1480: R<2>;
	let mut v1486: R<2>;
	let mut v1492: R<2>;
	let mut v1498: R<2>;
	let mut v1504: R<2>;
	let mut v1510: R<2>;
	let mut v1511: u32;
	let mut v1512: R<2>;
	let mut v1513: R<2>;
	let mut v1514: R<2>;
	let mut v496: R<2>;
	let mut v498: R<2>;
	let mut v499: u32;
	let mut v500: R<2>;
	let mut v749: R<4>;
	let mut v1645: u64;
	let mut v751: R<4>;
	let mut v752: R<2>;
	let mut v754: R<2>;
	let mut v756: R<2>;
	let mut v757: R<2>;
	let mut v758: R<2>;
	let mut v759: R<2>;
	let mut v760: R<2>;
	let mut v761: R<2>;
	let mut v762: R<2>;
	let mut v763: R<2>;
	let mut v766: R<2>;
	let mut v767: R<2>;
	let mut v768: R<2>;
	let mut v769: R<2>;
	let mut v1515: bool;
	let mut v501: bool;
	let mut v770: R<2>;
	let mut v771: R<2>;
	let mut v772: bool;
	let mut v1524: R<2>;
	let mut v1525: R<2>;
	let mut v1526: bool;
	let mut v1517: R<2>;
	let mut v1518: R<2>;
	let mut v1519: R<2>;
	let mut v507: R<2>;
	let mut v511: R<2>;
	let mut v512: R<2>;
	let mut v513: bool;
	let mut v503: R<2>;
	let mut v774: R<4>;
	let mut v775: R<2>;
	let mut v777: R<2>;
	let mut v779: R<2>;
	let mut v780: R<2>;
	let mut v781: bool;
	let mut v784: R<2>;
	let mut v785: R<2>;
	let mut v786: R<2>;
	let mut v787: R<2>;
	let mut v788: R<2>;
	let mut v789: R<2>;
	let mut v1530: R<2>;
	let mut v1532: R<2>;
	let mut v1533: R<2>;
	let mut v1534: R<2>;
	let mut v1535: R<2>;
	let mut v1536: R<2>;
	let mut v1537: bool;
	let mut v1520: R<2>;
	let mut v1521: bool;
	let mut v516: u64;
	let mut v519: R<2>;
	let mut v520: R<2>;
	let mut v521: R<2>;
	let mut v522: bool;
	let mut v504: R<2>;
	let mut v505: R<2>;
	let mut v540: R<2>;
	let mut v541: u32;
	let mut v542: R<2>;
	let mut v793: R<4>;
	let mut v1646: u64;
	let mut v795: R<2>;
	let mut v796: R<2>;
	let mut v798: R<2>;
	let mut v800: R<2>;
	let mut v801: R<2>;
	let mut v802: R<2>;
	let mut v803: R<2>;
	let mut v804: R<2>;
	let mut v805: R<2>;
	let mut v806: R<2>;
	let mut v807: R<2>;
	let mut v808: R<2>;
	let mut v811: R<2>;
	let mut v812: R<2>;
	let mut v813: R<2>;
	let mut v814: R<2>;
	let mut v790: R<2>;
	let mut v791: bool;
	let mut v1540: R<4>;
	let mut v1541: R<4>;
	let mut v1650: u64;
	let mut v1542: R<2>;
	let mut v1543: R<2>;
	let mut v1545: R<2>;
	let mut v1547: R<2>;
	let mut v1548: R<2>;
	let mut v1549: R<2>;
	let mut v1550: bool;
	let mut v1553: R<2>;
	let mut v1554: R<2>;
	let mut v1555: R<2>;
	let mut v1634: R<2>;
	let mut v1638: R<2>;
	let mut v1640: R<2>;
	let mut v525: R<2>;
	let mut v526: R<2>;
	let mut v527: R<2>;
	let mut v530: R<2>;
	let mut v543: bool;
	let mut v815: R<2>;
	let mut v816: R<2>;
	let mut v817: bool;
	let mut v1402: u32;
	let mut v1559: R<4>;
	let mut v1560: R<2>;
	let mut v1562: R<2>;
	let mut v1563: R<2>;
	let mut v1564: R<2>;
	let mut v1565: R<2>;
	let mut v1566: R<2>;
	let mut v1567: R<2>;
	let mut v1570: R<2>;
	let mut v1573: R<2>;
	let mut v1574: R<2>;
	let mut v1577: R<2>;
	let mut v1578: R<2>;
	let mut v1579: R<2>;
	let mut v1580: R<2>;
	let mut v1556: R<2>;
	let mut v1557: bool;
	let mut v531: R<2>;
	let mut v532: R<2>;
	let mut v533: R<2>;
	let mut v534: R<2>;
	let mut v535: bool;
	let mut v545: R<2>;
	let mut v548: R<2>;
	let mut v549: R<2>;
	let mut v550: bool;
	let mut v592: R<2>;
	let mut v593: u32;
	let mut v594: R<2>;
	let mut v1582: R<2>;
	let mut v1583: R<2>;
	let mut v1584: R<2>;
	let mut v1585: R<2>;
	let mut v1586: R<2>;
	let mut v1588: R<2>;
	let mut v1589: R<2>;
	let mut v1590: R<2>;
	let mut v1591: R<2>;
	let mut v1592: R<2>;
	let mut v1593: bool;
	let mut v1629: u32;
	let mut v537: u32;
	let mut v553: u64;
	let mut v556: R<2>;
	let mut v557: R<2>;
	let mut v558: R<2>;
	let mut v559: bool;
	let mut v595: bool;
	let mut v822: R<2>;
	let mut v825: R<2>;
	let mut v1597: R<2>;
	let mut v1599: R<2>;
	let mut v1605: R<2>;
	let mut v1611: R<2>;
	let mut v1613: R<4>;
	let mut v1614: R<4>;
	let mut v1619: R<2>;
	let mut v1621: R<4>;
	let mut v1622: R<4>;
	let mut v562: R<2>;
	let mut v563: R<4>;
	let mut v564: R<2>;
	let mut v565: R<4>;
	let mut v566: R<2>;
	let mut v567: R<4>;
	let mut v568: R<2>;
	let mut v569: R<2>;
	let mut v570: R<2>;
	let mut v571: R<2>;
	let mut v572: bool;
	let mut v575: R<2>;
	let mut v606: R<2>;
	let mut v609: R<2>;
	let mut v610: R<2>;
	let mut v611: bool;
	let mut v597: R<2>;
	let mut v826: R<2>;
	let mut v827: R<2>;
	let mut v829: R<2>;
	let mut v830: R<2>;
	let mut v831: R<2>;
	let mut v832: R<2>;
	let mut v834: R<2>;
	let mut v835: R<2>;
	let mut v838: R<2>;
	let mut v840: R<2>;
	let mut v841: u32;
	let mut v842: R<2>;
	let mut v843: R<2>;
	let mut v844: R<2>;
	let mut v845: R<2>;
	let mut v846: R<2>;
	let mut v582: R<2>;
	let mut v583: R<2>;
	let mut v586: R<2>;
	let mut v576: R<2>;
	let mut v577: R<2>;
	let mut v578: R<2>;
	let mut v579: R<2>;
	let mut v580: bool;
	let mut v614: u64;
	let mut v618: R<2>;
	let mut v619: R<2>;
	let mut v620: R<2>;
	let mut v621: R<2>;
	let mut v622: bool;
	let mut v599: R<2>;
	let mut v602: R<2>;
	let mut v603: R<2>;
	let mut v604: bool;
	let mut v847: bool;
	let mut v587: R<2>;
	let mut v589: u32;
	let mut v625: u32;
	let mut v628: R<4>;
	let mut v629: R<2>;
	let mut v630: R<2>;
	let mut v631: R<4>;
	let mut v632: R<2>;
	let mut v634: R<2>;
	let mut v636: R<2>;
	let mut v637: R<2>;
	let mut v638: R<2>;
	let mut v639: bool;
	let mut v858: R<2>;
	let mut v859: R<2>;
	let mut v860: bool;
	let mut v849: R<2>;
	let mut v850: R<2>;
	let mut v851: R<2>;
	let mut v852: R<2>;
	let mut v853: R<2>;
	let mut v642: R<2>;
	let mut v643: R<2>;
	let mut v644: R<4>;
	let mut v645: R<2>;
	let mut v646: R<4>;
	let mut v647: R<2>;
	let mut v648: R<2>;
	let mut v649: R<2>;
	let mut v650: R<2>;
	let mut v651: bool;
	let mut v654: R<2>;
	let mut v863: R<4>;
	let mut v865: R<2>;
	let mut v867: R<2>;
	let mut v868: R<2>;
	let mut v869: R<2>;
	let mut v870: R<2>;
	let mut v871: R<2>;
	let mut v872: bool;
	let mut v854: R<2>;
	let mut v855: bool;
	let mut v659: R<2>;
	let mut v660: R<2>;
	let mut v663: R<2>;
	let mut v655: R<2>;
	let mut v656: R<2>;
	let mut v657: bool;
	let mut v875: R<4>;
	let mut v876: R<4>;
	let mut v1647: u64;
	let mut v877: R<2>;
	let mut v879: R<2>;
	let mut v880: R<2>;
	let mut v881: R<2>;
	let mut v882: R<2>;
	let mut v883: R<2>;
	let mut v884: bool;
	let mut v887: R<2>;
	let mut v888: R<2>;
	let mut v889: R<2>;
	let mut v890: R<2>;
	let mut v918: R<2>;
	let mut v919: R<2>;
	let mut v920: bool;
	let mut v664: R<2>;
	let mut v666: R<2>;
	let mut v669: R<2>;
	let mut v670: u32;
	let mut v671: R<2>;
	let mut v894: R<2>;
	let mut v895: R<2>;
	let mut v896: R<2>;
	let mut v897: bool;
	let mut v891: R<2>;
	let mut v892: bool;
	let mut v923: R<2>;
	let mut v924: R<2>;
	let mut v927: R<2>;
	let mut v672: bool;
	let mut v900: R<4>;
	let mut v901: R<2>;
	let mut v903: R<2>;
	let mut v906: R<2>;
	let mut v915: u32;
	let mut v928: R<2>;
	let mut v929: bool;
	let mut v674: bool;
	let mut v907: R<2>;
	let mut v908: R<2>;
	let mut v909: R<2>;
	let mut v911: R<2>;
	let mut v912: R<2>;
	let mut v913: R<2>;
	let mut v938: R<2>;
	let mut v939: u32;
	let mut v940: R<2>;
	let mut v933: R<2>;
	let mut v934: R<2>;
	let mut v935: R<2>;
	let mut v936: R<2>;
	let mut v678: R<2>;
	let mut v681: R<2>;
	let mut v941: bool;
	let mut v682: R<2>;
	let mut v683: R<2>;
	let mut v684: bool;
	let mut v962: bool;
	let mut v943: R<2>;
	let mut v1001: R<2>;
	let mut v1002: R<2>;
	let mut v1003: R<2>;
	let mut v1006: R<2>;
	let mut v1007: R<2>;
	let mut v1008: R<2>;
	let mut v1009: R<2>;
	let mut v1010: R<2>;
	let mut v1011: R<2>;
	let mut v1012: R<2>;
	let mut v1014: R<2>;
	let mut v1016: R<2>;
	let mut v1017: R<2>;
	let mut v1019: R<2>;
	let mut v1020: R<2>;
	let mut v1021: bool;
	let mut v1024: R<2>;
	let mut v1025: R<2>;
	let mut v1026: R<2>;
	let mut v1027: R<2>;
	let mut v1028: R<2>;
	let mut v686: R<2>;
	let mut v689: R<2>;
	let mut v690: R<2>;
	let mut v691: R<2>;
	let mut v692: R<2>;
	let mut v693: R<2>;
	let mut v694: R<2>;
	let mut v695: bool;
	let mut v966: R<2>;
	let mut v969: R<2>;
	let mut v944: R<2>;
	let mut v946: R<2>;
	let mut v947: R<2>;
	let mut v948: R<2>;
	let mut v949: R<2>;
	let mut v950: R<2>;
	let mut v951: R<2>;
	let mut v953: R<2>;
	let mut v954: R<2>;
	let mut v955: R<2>;
	let mut v956: R<2>;
	let mut v957: R<2>;
	let mut v958: R<2>;
	let mut v959: R<2>;
	let mut v960: R<2>;
	let mut v1033: R<2>;
	let mut v1036: R<2>;
	let mut v1037: R<2>;
	let mut v1038: R<2>;
	let mut v1039: bool;
	let mut v1029: R<2>;
	let mut v1030: R<2>;
	let mut v1031: bool;
	let mut v698: R<2>;
	let mut v699: R<2>;
	let mut v700: R<4>;
	let mut v703: R<4>;
	let mut v970: R<2>;
	let mut v971: R<2>;
	let mut v972: bool;
	let mut v1042: R<2>;
	let mut v1043: R<2>;
	let mut v1044: bool;
	let mut v1047: R<2>;
	let mut v1077: R<2>;
	let mut v1080: R<2>;
	let mut v1081: R<2>;
	let mut v1082: bool;
	let mut v704: R<4>;
	let mut v709: R<2>;
	let mut v711: R<2>;
	let mut v713: R<2>;
	let mut v715: R<2>;
	let mut v716: R<2>;
	let mut v717: R<2>;
	let mut v718: bool;
	let mut v978: u64;
	let mut v979: u32;
	let mut v981: bool;
	let mut v1061: R<2>;
	let mut v1062: R<2>;
	let mut v1063: R<2>;
	let mut v1064: bool;
	let mut v1067: R<2>;
	let mut v1050: R<2>;
	let mut v1051: R<2>;
	let mut v1052: R<2>;
	let mut v1053: R<2>;
	let mut v1056: R<2>;
	let mut v1057: R<2>;
	let mut v1059: R<2>;
	let mut v1086: R<2>;
	let mut v1087: R<2>;
	let mut v1088: bool;
	let mut v1091: R<2>;
	let mut v1092: R<2>;
	let mut v720: R<2>;
	let mut v721: R<2>;
	let mut v722: R<4>;
	let mut v723: R<2>;
	let mut v724: R<4>;
	let mut v725: R<2>;
	let mut v726: R<2>;
	let mut v727: R<2>;
	let mut v728: R<2>;
	let mut v729: bool;
	let mut v732: R<2>;
	let mut v984: u32;
	let mut v987: R<2>;
	let mut v990: R<2>;
	let mut v1070: R<2>;
	let mut v1071: R<2>;
	let mut v1074: R<2>;
	let mut v1068: R<2>;
	let mut v1144: R<2>;
	let mut v1145: R<2>;
	let mut v1147: R<2>;
	let mut v1148: R<2>;
	let mut v1150: R<2>;
	let mut v1151: R<2>;
	let mut v1155: R<2>;
	let mut v1158: R<2>;
	let mut v1094: R<2>;
	let mut v1100: R<2>;
	let mut v1102: R<4>;
	let mut v1107: R<2>;
	let mut v1113: R<2>;
	let mut v1115: R<4>;
	let mut v1117: R<2>;
	let mut v1123: R<2>;
	let mut v1125: R<4>;
	let mut v1126: R<4>;
	let mut v1131: R<2>;
	let mut v1133: R<4>;
	let mut v1138: R<2>;
	let mut v1257: R<2>;
	let mut v1258: u32;
	let mut v1259: R<2>;
	let mut v739: R<2>;
	let mut v740: R<2>;
	let mut v743: R<2>;
	let mut v733: R<2>;
	let mut v734: R<2>;
	let mut v735: R<2>;
	let mut v736: R<2>;
	let mut v737: bool;
	let mut v991: R<2>;
	let mut v992: R<2>;
	let mut v993: R<2>;
	let mut v994: R<2>;
	let mut v995: bool;
	let mut v1075: R<2>;
	let mut v1160: R<2>;
	let mut v1161: R<2>;
	let mut v1162: bool;
	let mut v1260: bool;
	let mut v744: R<2>;
	let mut v746: u32;
	let mut v997: u32;
	let mut v1164: R<4>;
	let mut v1166: R<2>;
	let mut v1167: R<2>;
	let mut v1168: R<2>;
	let mut v1169: R<2>;
	let mut v1170: bool;
	let mut v1173: R<2>;
	let mut v1279: R<2>;
	let mut v1280: R<2>;
	let mut v1281: bool;
	let mut v1262: R<2>;
	let mut v1180: R<4>;
	let mut v1181: R<4>;
	let mut v1648: u64;
	let mut v1182: R<2>;
	let mut v1184: R<2>;
	let mut v1187: R<2>;
	let mut v1175: R<2>;
	let mut v1176: R<2>;
	let mut v1177: R<2>;
	let mut v1178: bool;
	let mut v1284: R<4>;
	let mut v1286: R<2>;
	let mut v1287: R<4>;
	let mut v1288: R<4>;
	let mut v1649: u64;
	let mut v1289: R<2>;
	let mut v1290: R<2>;
	let mut v1292: R<2>;
	let mut v1294: R<2>;
	let mut v1296: R<4>;
	let mut v1299: R<2>;
	let mut v1300: R<2>;
	let mut v1301: bool;
	let mut v1265: R<2>;
	let mut v1272: R<2>;
	let mut v1274: R<2>;
	let mut v1275: R<2>;
	let mut v1276: R<2>;
	let mut v1188: R<2>;
	let mut v1189: R<2>;
	let mut v1190: bool;
	let mut v1239: R<2>;
	let mut v1242: R<2>;
	let mut v1304: R<4>;
	let mut v1305: R<2>;
	let mut v1306: R<2>;
	let mut v1309: R<2>;
	let mut v1310: R<2>;
	let mut v1311: R<2>;
	let mut v1312: R<2>;
	let mut v1315: R<2>;
	let mut v1317: R<4>;
	let mut v1318: R<2>;
	let mut v1319: R<2>;
	let mut v1320: bool;
	let mut v1323: R<2>;
	let mut v1324: R<2>;
	let mut v1192: R<4>;
	let mut v1193: R<4>;
	let mut v1194: R<2>;
	let mut v1196: R<2>;
	let mut v1197: R<2>;
	let mut v1198: bool;
	let mut v1247: R<2>;
	let mut v1248: R<2>;
	let mut v1249: R<2>;
	let mut v1250: R<2>;
	let mut v1251: R<2>;
	let mut v1252: R<2>;
	let mut v1253: R<2>;
	let mut v1363: R<2>;
	let mut v1364: R<2>;
	let mut v1365: R<2>;
	let mut v1366: R<2>;
	let mut v1367: R<2>;
	let mut v1368: R<2>;
	let mut v1369: bool;
	let mut v1325: R<2>;
	let mut v1327: R<2>;
	let mut v1330: R<2>;
	let mut v1331: R<2>;
	let mut v1334: R<2>;
	let mut v1338: R<2>;
	let mut v1344: R<2>;
	let mut v1346: R<4>;
	let mut v1347: R<4>;
	let mut v1352: R<2>;
	let mut v1354: R<4>;
	let mut v1355: R<4>;
	let mut v1360: R<2>;
	let mut v1361: bool;
	let mut v1203: R<2>;
	let mut v1206: R<2>;
	let mut v1208: R<2>;
	let mut v1209: R<2>;
	let mut v1210: R<2>;
	let mut v1211: R<2>;
	let mut v1212: bool;
	let mut v1373: R<2>;
	let mut v1376: R<2>;
	let mut v1377: R<2>;
	let mut v1378: R<2>;
	let mut v1379: bool;
	let mut v1399: u32;
	let mut v1216: R<2>;
	let mut v1218: R<2>;
	let mut v1219: R<2>;
	let mut v1221: R<2>;
	let mut v1222: R<2>;
	let mut v1224: R<2>;
	let mut v1225: R<2>;
	let mut v1230: R<2>;
	let mut v1233: R<2>;
	let mut v1382: R<2>;
	let mut v1385: R<2>;
	let mut v1234: R<2>;
	let mut v1235: R<2>;
	let mut v1236: R<2>;
	let mut v1386: bool;
	let mut v1389: R<2>;
	let mut v1390: R<2>;
	let mut v1393: R<2>;
	let mut v1396: R<2>;
	'b4: {
		v24 = k;
		v34 = R([vdupq_n_u32(0); 2]);
		v36 = 0u32;
		v42 = 0i64;
		v58 = i283af2371ca42ccc(cx, fp.wrapping_add(20480), v24[0], v24[1], a0[0], a0[1], a0[2], a0[3], a2[0], a2[1]);
		v60 = ceq_r(v58, splat(4294967295u32 as u32));
		v61 = and_r(v24, v60);
		v62 = bic_r(v24, v61);
		v63 = any(&v62);
		if v63 {
			v65 = add64(a0, splat64(176u64 as u64));
			v66 = lda_u32(v65, v62);
			v67 = { let c0: R<2> = splat(0u32 as u32); i6fda181baa576b4a(cx, fp.wrapping_add(20480), v62[0], v62[1], a0[0], a0[1], a0[2], a0[3], v66[0], v66[1], a2[0], a2[1], c0[0], c0[1]) };
			v68 = lda_u32(v65, v62);
			v69 = { let c0: R<2> = splat(1u32 as u32); i6fda181baa576b4a(cx, fp.wrapping_add(20480), v62[0], v62[1], a0[0], a0[1], a0[2], a0[3], v68[0], v68[1], a2[0], a2[1], c0[0], c0[1]) };
			v70 = lda_u32(v65, v62);
			v71 = { let c0: R<2> = splat(2u32 as u32); i6fda181baa576b4a(cx, fp.wrapping_add(20480), v62[0], v62[1], a0[0], a0[1], a0[2], a0[3], v70[0], v70[1], a2[0], a2[1], c0[0], c0[1]) };
			v72 = { let c0: R<4> = splat64(a1 as u64); ifb23adde0b70449f(cx, fp.wrapping_add(20480), v62[0], v62[1], a0[0], a0[1], a0[2], a0[3], c0[0], c0[1], c0[2], c0[3], v67[0], v67[1], v67[2], v67[3], v69[0], v69[1], v69[2], v69[3]) };
			v74 = (((a1.wrapping_add(436u64) as u64)) as *const u32).read_unaligned();
			v75 = (v74 as i64);
			v77 = (((a1.wrapping_add(432u64) as u64)) as *const u32).read_unaligned();
			v78 = (v77 as i64);
			v80 = (((a1.wrapping_add(440u64) as u64)) as *const u32).read_unaligned();
			v81 = (v80 as i64);
			v82 = fla((fp as u64).wrapping_add(12288), 4);
			v1644 = (fp as u64).wrapping_add(12288);
			v83 = { let c0: R<2> = splat(if true { u32::MAX } else { 0 }); let c1: R<4> = splat64((0i64 as i64) as u64); let c2: R<4> = splat64((0i64 as i64) as u64); if966df69658dc2a0(cx, fp.wrapping_add(20480), v62[0], v62[1], a0[0], a0[1], a0[2], a0[3], v67[0], v67[1], v67[2], v67[3], v69[0], v69[1], v69[2], v69[3], c0[0], c0[1], c1[0], c1[1], c1[2], c1[3], c2[0], c2[1], c2[2], c2[3]) };
			{ let v = v83; { let o: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(12288)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let w: R<2> = bsl_r(v62, v, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(12288)).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } }
			(v89, v90, v91, v92, v93, v94, v95, v96) = (v62, splat64((0i64 as i64) as u64), splat64((0i64 as i64) as u64), splat(if true { u32::MAX } else { 0 }), splat(0u32 as u32), splat(4294967295u32 as u32), splat(0u32 as u32), splat(4294967295u32 as u32));
			'l3: loop {
				'b9: {
					v97 = any(&v89);
					if v97 {
						v135 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(12288)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) };
						v137 = cne_r(v135, splat(4294967295u32 as u32));
						v138 = and_r(v89, v137);
						v139 = any(&v138);
						if v139 {
							v142 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(12288)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) };
							v143 = add64(a0, splat64(180u64 as u64));
							v144 = lda_u32(v143, v138);
							v145 = { let c0: R<2> = splat(2u32 as u32); i6fda181baa576b4a(cx, fp.wrapping_add(28160), v138[0], v138[1], a0[0], a0[1], a0[2], a0[3], v144[0], v144[1], v142[0], v142[1], c0[0], c0[1]) };
							v146 = bsl_w(v138, v145, v90);
							v147 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(12288)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) };
							v148 = lda_u32(v143, v138);
							v149 = { let c0: R<2> = splat(3u32 as u32); i6fda181baa576b4a(cx, fp.wrapping_add(28160), v138[0], v138[1], a0[0], a0[1], a0[2], a0[3], v148[0], v148[1], v147[0], v147[1], c0[0], c0[1]) };
							v150 = bsl_w(v138, v149, v91);
							v151 = bsl_r(v138, splat(if false { u32::MAX } else { 0 }), v92);
							v152 = lda_u32(v143, v138);
							v153 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(12288)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) };
							v154 = { let c0: R<2> = splat(4u32 as u32); i6fda181baa576b4a(cx, fp.wrapping_add(20480), v138[0], v138[1], a0[0], a0[1], a0[2], a0[3], v152[0], v152[1], v153[0], v153[1], c0[0], c0[1]) };
							v155 = lda_u32(v143, v138);
							v156 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(12288)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) };
							v157 = { let c0: R<2> = splat(5u32 as u32); i6fda181baa576b4a(cx, fp.wrapping_add(20480), v138[0], v138[1], a0[0], a0[1], a0[2], a0[3], v155[0], v155[1], v156[0], v156[1], c0[0], c0[1]) };
							v158 = { let c0: R<4> = splat64(a1 as u64); i7ad3ab7ecd0cf583(cx, fp.wrapping_add(20480), v138[0], v138[1], c0[0], c0[1], c0[2], c0[3], v154[0], v154[1], v154[2], v154[3], v157[0], v157[1], v157[2], v157[3]) };
							v160 = ceq_r(v158, R([vdupq_n_u32(0); 2]));
							v161 = and_r(v138, v160);
							v163 = bsl_r(v161, add_r(v93, splat(1u32 as u32)), v93);
							v164 = cgt_r(a3, splat(0u32 as u32));
							v167 = and_r(v164, ceq_r(v163, a3));
							v168 = and_r(v161, v167);
							v169 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(12288)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) };
							v170 = bsl_r(v168, v169, v94);
							v171 = bsl_r(v168, v95, v96);
							v173 = bsl_r(v138, add_r(v95, splat(1u32 as u32)), v95);
							v174 = bic_r(v138, v61);
							v175 = any(&v174);
							if v175 {
								v178 = if966df69658dc2a0(cx, fp.wrapping_add(20480), v174[0], v174[1], a0[0], a0[1], a0[2], a0[3], v67[0], v67[1], v67[2], v67[3], v69[0], v69[1], v69[2], v69[3], v151[0], v151[1], v146[0], v146[1], v146[2], v146[3], v150[0], v150[1], v150[2], v150[3]);
								{ let v = v178; { let o: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(12288)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let w: R<2> = bsl_r(v174, v, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(12288)).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } }
								(v89, v90, v91, v92, v93, v94, v95, v96) = (v174, v146, v150, v151, v163, v170, v173, v171);
								continue 'l3;
							} else {
								(v99, v100, v101, v102) = (v163, v171, v173, v170);
								break 'b9;
							}
						} else {
							(v99, v100, v101, v102) = (v93, v96, v95, v94);
							break 'b9;
						}
					} else {
						(v99, v100, v101, v102) = (v93, v96, v95, v94);
						break 'b9;
					}
				}
				'b16: {
					v103 = ceq_r(v72, R([vdupq_n_u32(0); 2]));
					v106 = and_r(v103, ceq_r(a3, add_r(v99, splat(1u32 as u32))));
					v107 = ((-1i64 as i32) as i64);
					v108 = { let c0: R<4> = splat64(v107 as u64); let c1: R<4> = splat64(v107 as u64); ibb0233e1720c5d00(cx, fp.wrapping_add(20480), v62[0], v62[1], a0[0], a0[1], a0[2], a0[3], v67[0], v67[1], v67[2], v67[3], v69[0], v69[1], v69[2], v69[3], c0[0], c0[1], c0[2], c0[3], c1[0], c1[1], c1[2], c1[3]) };
					v109 = add_r(a4, splat(0u32 as u32));
					v111 = add64(splat64(a1 as u64), cat_w(v109, R([vdupq_n_u32(0); 2])));
					stg_u32_o((0u64.wrapping_add((a1 as u64))) as *mut u8, v109, 1, v62, (lo::<2, 4>(v67)));
					v114 = add_r(a4, splat(4u32 as u32));
					v116 = add64(splat64(a1 as u64), cat_w(v114, R([vdupq_n_u32(0); 2])));
					stg_u32_o((0u64.wrapping_add((a1 as u64))) as *mut u8, v114, 1, v62, (lo::<2, 4>(v69)));
					v119 = add_r(a4, splat(8u32 as u32));
					v121 = add64(splat64(a1 as u64), cat_w(v119, R([vdupq_n_u32(0); 2])));
					v122 = lo::<2, 4>(v71);
					stg_u32_o((0u64.wrapping_add((a1 as u64))) as *mut u8, v119, 1, v62, v122);
					v124 = add_r(a4, splat(12u32 as u32));
					v126 = add64(splat64(a1 as u64), cat_w(v124, R([vdupq_n_u32(0); 2])));
					v127 = add64(a0, splat64(204u64 as u64));
					v128 = lda_u32(v127, v62);
					v130 = ceq_r(v128, splat(4294967295u32 as u32));
					v131 = and_r(v62, v130);
					v132 = bic_r(v62, v131);
					v133 = any(&v132);
					if v133 {
						'b17: {
							v182 = lda_u32(v127, v132);
							v183 = (words2(v182)[first(&v132) & 7] as u32);
							v184 = i24f441f54b0fcf1f(cx, fp.wrapping_add(28672), v132[0], v132[1], a0[0], a0[1], a0[2], a0[3], v183, 0u32, v67[0], v67[1], v67[2], v67[3]);
							v186 = ceq_r(v184, splat(4294967295u32 as u32));
							v187 = bic_r(v132, v186);
							v188 = any(&v187);
							if v188 {
								v238 = lda_u32(v127, v187);
								v239 = { let c0: R<2> = splat(1u32 as u32); i6fda181baa576b4a(cx, fp.wrapping_add(28672), v187[0], v187[1], a0[0], a0[1], a0[2], a0[3], v238[0], v238[1], v184[0], v184[1], c0[0], c0[1]) };
								v241 = bsl_r(v187, (lo::<2, 4>(v239)), splat(4294967295u32 as u32));
								v244 = v241;
								break 'b17;
							} else {
								v244 = splat(4294967295u32 as u32);
								break 'b17;
							}
						}
						v245 = bsl_r(v132, v244, splat(4294967295u32 as u32));
						v191 = v245;
						break 'b16;
					} else {
						v191 = splat(4294967295u32 as u32);
						break 'b16;
					}
				}
				'b21: {
					stg_u32_o((0u64.wrapping_add((a1 as u64))) as *mut u8, v124, 1, v62, v191);
					v193 = add_r(a4, splat(16u32 as u32));
					stg_u32_o((0u64.wrapping_add((a1 as u64))) as *mut u8, v193, 1, v62, v100);
					v197 = add_r(a4, splat(20u32 as u32));
					v199 = add64(splat64(a1 as u64), cat_w(v197, R([vdupq_n_u32(0); 2])));
					v200 = v72;
					v201 = bic_r(v62, v200);
					v202 = v106;
					v203 = bic_r(v201, v202);
					stg_u32_o((0u64.wrapping_add((a1 as u64))) as *mut u8, v197, 1, v62, bsl_r(v201, bsl_r(v203, splat(1u32 as u32), splat(2u32 as u32)), splat(0u32 as u32)));
					v207 = add_r(a4, splat(24u32 as u32));
					v209 = add64(splat64(a1 as u64), cat_w(v207, R([vdupq_n_u32(0); 2])));
					v210 = bic_r(v62, v202);
					stg_u32_o((0u64.wrapping_add((a1 as u64))) as *mut u8, v207, 1, v62, add_r(v101, bsl_r(v210, splat(0u32 as u32), splat(1u32 as u32))));
					v214 = add_r(a4, splat(28u32 as u32));
					v216 = add64(splat64(a1 as u64), cat_w(v214, R([vdupq_n_u32(0); 2])));
					{ let i = words2(v214); stj_u32(v62, splat(0u32 as u32), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
					v218 = add_r(a4, splat(32u32 as u32));
					stg_u32_o((0u64.wrapping_add((a1 as u64))) as *mut u8, v218, 1, v62, v108);
					v222 = add_r(a4, splat(36u32 as u32));
					stg_u32_o((0u64.wrapping_add((a1 as u64))) as *mut u8, v222, 1, v62, a2);
					v226 = add_r(a4, splat(40u32 as u32));
					stg_u32_o((0u64.wrapping_add((a1 as u64))) as *mut u8, v226, 1, v62, a3);
					v230 = add_r(a4, splat(44u32 as u32));
					stg_u32_o((0u64.wrapping_add((a1 as u64))) as *mut u8, v230, 1, v62, splat(0u32 as u32));
					{ let v = splat(0u32 as u32); { let o: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(12288)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let w: R<2> = bsl_r(v62, v, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(12288)).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } }
					v235 = and_r(v62, v202);
					v236 = any(&v235);
					if v236 {
						v247 = add_r(a4, splat(48u32 as u32));
						stg_u32_o((0u64.wrapping_add((a1 as u64))) as *mut u8, v247, 1, v235, splat(7u32 as u32));
						v251 = add_r(a4, splat(52u32 as u32));
						stg_u32_o((0u64.wrapping_add((a1 as u64))) as *mut u8, v251, 1, v235, v122);
						v255 = add_r(a4, splat(56u32 as u32));
						stg_u32_o((0u64.wrapping_add((a1 as u64))) as *mut u8, v255, 1, v235, v108);
						v259 = add_r(a4, splat(60u32 as u32));
						stg_u32_o((0u64.wrapping_add((a1 as u64))) as *mut u8, v259, 1, v235, splat(511u32 as u32));
						v263 = add_r(a4, splat(64u32 as u32));
						stg_u32_o((0u64.wrapping_add((a1 as u64))) as *mut u8, v263, 1, v235, splat(4294967295u32 as u32));
						v267 = add_r(a4, splat(68u32 as u32));
						stg_u32_o((0u64.wrapping_add((a1 as u64))) as *mut u8, v267, 1, v235, splat(4294967295u32 as u32));
						v271 = add_r(a4, splat(72u32 as u32));
						stg_u32_o((0u64.wrapping_add((a1 as u64))) as *mut u8, v271, 1, v235, splat(0u32 as u32));
						(v284, v285, v286, v287, v288) = (v235, 0u32, splat(0u32 as u32), v61, splat(0u32 as u32));
						'l20: loop {
							'b28: {
								v289 = any(&v284);
								if v289 {
									v298 = clt_r(splat(v285 as u32), v108);
									v299 = and_r(v284, v298);
									v300 = any(&v299);
									if v300 {
										'b38: {
											v304 = { let c0: R<4> = splat64(v107 as u64); let c1: R<4> = splat64(v107 as u64); let c2: R<4> = splat64(((v285 as i64)) as u64); i35b0eb59b3b993a1(cx, fp.wrapping_add(20480), v299[0], v299[1], a0[0], a0[1], a0[2], a0[3], v67[0], v67[1], v67[2], v67[3], v69[0], v69[1], v69[2], v69[3], c0[0], c0[1], c0[2], c0[3], c1[0], c1[1], c1[2], c1[3], c2[0], c2[1], c2[2], c2[3]) };
											v306 = ceq_r(v304, splat(4294967295u32 as u32));
											v307 = and_r(v299, v306);
											v308 = bsl_r(v307, splat(8u32 as u32), v286);
											v309 = orr_r(v287, v307);
											v310 = bic_r(v299, v309);
											v311 = any(&v310);
											if v311 {
												'b44: {
													v314 = cat_w(v304, R([vdupq_n_u32(0); 2]));
													v315 = fla((fp as u64).wrapping_add(13824), 4);
													v1643 = (fp as u64).wrapping_add(13824);
													v316 = i56c506cb95f96253(cx, fp.wrapping_add(20480), v310[0], v310[1], a0[0], a0[1], a0[2], a0[3], v67[0], v67[1], v67[2], v67[3], v314[0], v314[1], v314[2], v314[3], v1643);
													v318 = 20u32.wrapping_add(4u32.wrapping_mul(v285));
													v319 = 4u32.wrapping_mul(v318);
													v320 = add_r(a4, splat(v319 as u32));
													v322 = add64(splat64(a1 as u64), cat_w(v320, R([vdupq_n_u32(0); 2])));
													{ let i = words2(v320); stj_u32(v310, splat(0u32 as u32), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
													v325 = ceq_r(v316, splat(1u32 as u32));
													v326 = and_r(v310, v325);
													v327 = bic_r(v310, v325);
													v328 = any(&v326);
													if v328 {
														v337 = { let lo: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(13824)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let hi: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(13824)).wrapping_add(128) as *const u32).add(4 * r)); r += 1; } R(_o) }; { let mut _o = [Z; 4]; let mut r = 0usize; while r < 4 { _o[r] = if r < 2 { lo.0[r] } else { hi.0[r - 2] }; r += 1; } R(_o) } };
														v338 = { let c0: R<4> = splat64(a1 as u64); let c1: R<2> = splat(v318 as u32); ibbca0afe255ad777(cx, fp.wrapping_add(20480), v326[0], v326[1], c0[0], c0[1], c0[2], c0[3], a4[0], a4[1], c1[0], c1[1], v337[0], v337[1], v337[2], v337[3]) };
														v340 = cne_r(v338, splat(4294967295u32 as u32));
														v341 = and_r(v326, v340);
														v342 = bic_r(v326, v340);
														v343 = bsl_r(v341, splat(3u32 as u32), v316);
														v346 = add_r(a4, mul_r(splat(4u32 as u32), add_r(v338, splat(1u32 as u32))));
														v349 = ld_u32(base_on(&v341, 0u64.wrapping_add((a1 as u64))), ix_on(v341, v346), 1);
														v350 = bsl_r(v341, v349, splat(0u32 as u32));
														v351 = any(&v342);
														if v351 {
															v372 = bsl_r(v342, splat(((65024u32 | v285.wrapping_shl(16u32 as u32))) as u32), v350);
															(v354, v355) = (v343, v372);
															break 'b44;
														} else {
															(v354, v355) = (v343, v350);
															break 'b44;
														}
													} else {
														(v354, v355) = (v316, splat(0u32 as u32));
														break 'b44;
													}
												}
												v357 = ceq_r(v354, splat(6u32 as u32));
												v358 = and_r(v327, v357);
												v359 = bic_r(v327, v357);
												v360 = bsl_r(v358, splat(6u32 as u32), v308);
												v361 = orr_r(v309, v358);
												v363 = ceq_r(v354, splat(0u32 as u32));
												v364 = and_r(v359, v363);
												v365 = bsl_r(v364, splat(8u32 as u32), v360);
												v366 = orr_r(v361, v364);
												v367 = bic_r(v310, v366);
												v368 = any(&v367);
												if v368 {
													v375 = ceq_r(v354, splat(4u32 as u32));
													v378 = orr_r(v375, ceq_r(v354, splat(5u32 as u32)));
													v379 = and_r(v367, v378);
													v382 = bsl_r(v379, orr_r(v288, splat(1u32.wrapping_shl(v285 as u32) as u32)), v288);
													{ let i = words2(v320); stj_u32(v367, v354, |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
													v385 = 4u32.wrapping_mul(v318.wrapping_add(1u32));
													v386 = add_r(a4, splat(v385 as u32));
													{ let i = words2(v386); stj_u32(v367, v355, |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
													v391 = 4u32.wrapping_mul(v318.wrapping_add(2u32));
													v392 = add_r(a4, splat(v391 as u32));
													v394 = add64(splat64(a1 as u64), cat_w(v392, R([vdupq_n_u32(0); 2])));
													v395 = { let lo: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(13824)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let hi: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(13824)).wrapping_add(128) as *const u32).add(4 * r)); r += 1; } R(_o) }; { let mut _o = [Z; 4]; let mut r = 0usize; while r < 4 { _o[r] = if r < 2 { lo.0[r] } else { hi.0[r - 2] }; r += 1; } R(_o) } };
													{ let i = words2(v392); stj_u32(v367, (lo::<2, 4>(v395)), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
													v399 = 4u32.wrapping_mul(v318.wrapping_add(3u32));
													v400 = add_r(a4, splat(v399 as u32));
													v402 = add64(splat64(a1 as u64), cat_w(v400, R([vdupq_n_u32(0); 2])));
													v403 = { let lo: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(13824)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let hi: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(13824)).wrapping_add(128) as *const u32).add(4 * r)); r += 1; } R(_o) }; { let mut _o = [Z; 4]; let mut r = 0usize; while r < 4 { _o[r] = if r < 2 { lo.0[r] } else { hi.0[r - 2] }; r += 1; } R(_o) } };
													{ let i = words2(v400); stj_u32(v367, (lo::<2, 4>(shr64(v403, (32u64 as u32) % 64))), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
													(v331, v332, v333) = (v366, v365, v382);
													break 'b38;
												} else {
													(v331, v332, v333) = (v366, v365, v288);
													break 'b38;
												}
											} else {
												(v331, v332, v333) = (v309, v308, v288);
												break 'b38;
											}
										}
										v334 = bic_r(v299, v331);
										v335 = any(&v334);
										if v335 {
											v410 = v285.wrapping_add(1u32);
											(v284, v285, v286, v287, v288) = (v334, v410, v332, v331, v333);
											continue 'l20;
										} else {
											(v291, v292, v293) = (v331, v333, v332);
											break 'b28;
										}
									} else {
										(v291, v292, v293) = (v287, v288, v286);
										break 'b28;
									}
								} else {
									(v291, v292, v293) = (v287, v288, v286);
									break 'b28;
								}
							}
							v294 = bic_r(v235, v291);
							v295 = any(&v294);
							if v295 {
								v413 = add_r(a4, splat(76u32 as u32));
								stg_u32_o((0u64.wrapping_add((a1 as u64))) as *mut u8, v413, 1, v294, v292);
								v420 = bsl_r(v294, add_r(splat(12u32 as u32), add_r(splat(8u32 as u32), mul_r(splat(4u32 as u32), v108))), splat(12u32 as u32));
								{ let v = splat(1u32 as u32); { let o: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(12288)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let w: R<2> = bsl_r(v294, v, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(12288)).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } }
								v422 = bsl_r(v294, splat(if false { u32::MAX } else { 0 }), splat(if true { u32::MAX } else { 0 }));
								(v277, v278, v279, v280) = (v291, v420, v293, v422);
								break 'b21;
							} else {
								(v277, v278, v279, v280) = (v291, splat(12u32 as u32), v293, splat(if true { u32::MAX } else { 0 }));
								break 'b21;
							}
						}
					} else {
						(v277, v278, v279, v280) = (v61, splat(12u32 as u32), splat(0u32 as u32), splat(if true { u32::MAX } else { 0 }));
						break 'b21;
					}
				}
				v281 = bic_r(v62, v277);
				v282 = any(&v281);
				if v282 {
					(v427, v428, v429, v430, v431, v432, v433, v434, v435) = (v281, 0u32, splat64(0u64 as u64), v278, v277, v279, splat(v36 as u32), splat(v36 as u32), v280);
					'l29: loop {
						'b41: {
							v436 = any(&v427);
							if v436 {
								v445 = clt_r(splat(v428 as u32), v101);
								v446 = and_r(v427, v445);
								v447 = any(&v446);
								if v447 {
									'b53: {
										v450 = (v428 == 0u32);
										if v450 {
											v454 = bsl_r(v446, cne_r(v102, splat(4294967295u32 as u32)), splat(if v450 { u32::MAX } else { 0 }));
											v457 = v454;
											break 'b53;
										} else {
											v457 = splat(if v450 { u32::MAX } else { 0 });
											break 'b53;
										}
									}
									'b61: {
										v458 = v457;
										v459 = and_r(v446, v458);
										v460 = bic_r(v446, v458);
										v461 = bsl_r(v459, v100, splat(4294967295u32 as u32));
										v462 = any(&v460);
										if v462 {
											'b64: {
												v464 = (v428 > 0u32);
												if v464 {
													v495 = splat(if v464 { u32::MAX } else { 0 });
													break 'b64;
												} else {
													v493 = bsl_r(v460, cne_r(v102, splat(4294967295u32 as u32)), splat(if v464 { u32::MAX } else { 0 }));
													v495 = v493;
													break 'b64;
												}
											}
											v496 = orr_r(v495, v106);
											(v498, v499, v500) = (v460, 0u32, v461);
											'l68: loop {
												'b81: {
													v501 = any(&v498);
													if v501 {
														v507 = clt_r(splat(v499 as u32), v101);
														v511 = and_r(and_r(v507, ceq_r(v500, splat(4294967295u32 as u32))), v496);
														v512 = and_r(v498, v511);
														v513 = any(&v512);
														if v513 {
															'b98: {
																v516 = (v499 as u64);
																v519 = eq64(and_r(shr64(v429, (v516 as u32) % 64), splat64(1u64 as u64)), splat64(0u64 as u64));
																v520 = v519;
																v521 = and_r(v512, v520);
																v522 = any(&v521);
																if v522 {
																	v525 = { let c0: R<2> = splat(v499 as u32); if3526f3c16b493d4(cx, fp.wrapping_add(20480), v521[0], v521[1], a0[0], a0[1], a0[2], a0[3], v67[0], v67[1], v67[2], v67[3], v69[0], v69[1], v69[2], v69[3], c0[0], c0[1]) };
																	v526 = { let c0: R<4> = splat64(a1 as u64); ic9f934f23f45b23c(cx, fp.wrapping_add(20480), v521[0], v521[1], a0[0], a0[1], a0[2], a0[3], c0[0], c0[1], c0[2], c0[3], a4[0], a4[1], v430[0], v430[1], v67[0], v67[1], v67[2], v67[3], v69[0], v69[1], v69[2], v69[3], v525[0], v525[1], v72[0], v72[1], v106[0], v106[1], v71[0], v71[1], v71[2], v71[3]) };
																	v527 = bsl_r(v521, v526, v519);
																	v530 = v527;
																	break 'b98;
																} else {
																	v530 = v519;
																	break 'b98;
																}
															}
															v531 = v530;
															v532 = and_r(v512, v531);
															v533 = bsl_r(v532, splat(v499 as u32), v500);
															v534 = bic_r(v512, v431);
															v535 = any(&v534);
															if v535 {
																v537 = v499.wrapping_add(1u32);
																(v498, v499, v500) = (v534, v537, v533);
																continue 'l68;
															} else {
																v503 = v533;
																break 'b81;
															}
														} else {
															v503 = v500;
															break 'b81;
														}
													} else {
														v503 = v500;
														break 'b81;
													}
												}
												v504 = bic_r(v460, v431);
												v505 = cne_r(v503, splat(4294967295u32 as u32));
												(v540, v541, v542) = (v504, 0u32, v503);
												'l91: loop {
													'b110: {
														v543 = any(&v540);
														if v543 {
															v545 = clt_r(splat(v541 as u32), v101);
															v548 = and_r(v545, ceq_r(v542, splat(4294967295u32 as u32)));
															v549 = and_r(v540, v548);
															v550 = any(&v549);
															if v550 {
																'b122: {
																	v553 = (v541 as u64);
																	v556 = eq64(and_r(shr64(v429, (v553 as u32) % 64), splat64(1u64 as u64)), splat64(0u64 as u64));
																	v557 = v556;
																	v558 = and_r(v549, v557);
																	v559 = any(&v558);
																	if v559 {
																		'b127: {
																			v562 = { let c0: R<2> = splat(v541 as u32); if3526f3c16b493d4(cx, fp.wrapping_add(20480), v558[0], v558[1], a0[0], a0[1], a0[2], a0[3], v67[0], v67[1], v67[2], v67[3], v69[0], v69[1], v69[2], v69[3], c0[0], c0[1]) };
																			v563 = add64(a0, splat64(180u64 as u64));
																			v564 = lda_u32(v563, v558);
																			v565 = { let c0: R<2> = splat(4u32 as u32); i6fda181baa576b4a(cx, fp.wrapping_add(29696), v558[0], v558[1], a0[0], a0[1], a0[2], a0[3], v564[0], v564[1], v562[0], v562[1], c0[0], c0[1]) };
																			v566 = lda_u32(v563, v558);
																			v567 = { let c0: R<2> = splat(5u32 as u32); i6fda181baa576b4a(cx, fp.wrapping_add(29696), v558[0], v558[1], a0[0], a0[1], a0[2], a0[3], v566[0], v566[1], v562[0], v562[1], c0[0], c0[1]) };
																			v568 = ia4611bf93b9b8690(cx, fp.wrapping_add(29696), v558[0], v558[1], a1, v565[0], v565[1], v565[2], v565[3], v567[0], v567[1], v567[2], v567[3]);
																			v569 = ceq_r(v568, splat(0u32 as u32));
																			v570 = v569;
																			v571 = bic_r(v558, v570);
																			v572 = any(&v571);
																			if v572 {
																				v582 = { let c0: R<4> = splat64(a1 as u64); i1027fd3ce1ab2e5e(cx, fp.wrapping_add(29696), v571[0], v571[1], a0[0], a0[1], a0[2], a0[3], c0[0], c0[1], c0[2], c0[3], a4[0], a4[1], v430[0], v430[1], v67[0], v67[1], v67[2], v67[3], v69[0], v69[1], v69[2], v69[3], v562[0], v562[1]) };
																				v583 = bsl_r(v571, v582, v569);
																				v586 = v583;
																				break 'b127;
																			} else {
																				v586 = v569;
																				break 'b127;
																			}
																		}
																		v587 = bsl_r(v558, v586, v556);
																		v575 = v587;
																		break 'b122;
																	} else {
																		v575 = v556;
																		break 'b122;
																	}
																}
																v576 = v575;
																v577 = and_r(v549, v576);
																v578 = bsl_r(v577, splat(v541 as u32), v542);
																v579 = bic_r(v549, v431);
																v580 = any(&v579);
																if v580 {
																	v589 = v541.wrapping_add(1u32);
																	(v540, v541, v542) = (v579, v589, v578);
																	continue 'l91;
																} else {
																	(v592, v593, v594) = (v504, 0u32, v578);
																	break 'b110;
																}
															} else {
																(v592, v593, v594) = (v504, 0u32, v542);
																break 'b110;
															}
														} else {
															(v592, v593, v594) = (v504, 0u32, v542);
															break 'b110;
														}
													}
													'l110: loop {
														'b125: {
															v595 = any(&v592);
															if v595 {
																v606 = clt_r(splat(v593 as u32), v101);
																v609 = and_r(v606, ceq_r(v594, splat(4294967295u32 as u32)));
																v610 = and_r(v592, v609);
																v611 = any(&v610);
																if v611 {
																	v614 = (v593 as u64);
																	v618 = eq64(and_r(shr64(v429, (v614 as u32) % 64), splat64(1u64 as u64)), splat64(0u64 as u64));
																	v619 = and_r(v610, v618);
																	v620 = bsl_r(v619, splat(v593 as u32), v594);
																	v621 = bic_r(v610, v431);
																	v622 = any(&v621);
																	if v622 {
																		v625 = v593.wrapping_add(1u32);
																		(v592, v593, v594) = (v621, v625, v620);
																		continue 'l110;
																	} else {
																		v597 = v620;
																		break 'b125;
																	}
																} else {
																	v597 = v594;
																	break 'b125;
																}
															} else {
																v597 = v594;
																break 'b125;
															}
														}
														v599 = and_r(cne_r(v597, splat(4294967295u32 as u32)), splat(if a7 { u32::MAX } else { 0 }));
														v602 = and_r(v599, ceq_r(v505, R([vdupq_n_u32(0); 2])));
														v603 = and_r(v504, v602);
														v604 = any(&v603);
														if v604 {
															'b143: {
																v628 = add64(a0, splat64(180u64 as u64));
																v629 = lda_u32(v628, v603);
																v630 = if3526f3c16b493d4(cx, fp.wrapping_add(20480), v603[0], v603[1], a0[0], a0[1], a0[2], a0[3], v67[0], v67[1], v67[2], v67[3], v69[0], v69[1], v69[2], v69[3], v597[0], v597[1]);
																v631 = { let c0: R<2> = splat(4u32 as u32); i6fda181baa576b4a(cx, fp.wrapping_add(20480), v603[0], v603[1], a0[0], a0[1], a0[2], a0[3], v629[0], v629[1], v630[0], v630[1], c0[0], c0[1]) };
																v632 = ne64(v631, splat64(v75 as u64));
																v634 = and_r(v632, ne64(v631, splat64(v78 as u64)));
																v636 = and_r(v634, ne64(v631, splat64(v81 as u64)));
																v637 = v636;
																v638 = and_r(v603, v637);
																v639 = any(&v638);
																if v639 {
																	'b148: {
																		v642 = if3526f3c16b493d4(cx, fp.wrapping_add(20480), v638[0], v638[1], a0[0], a0[1], a0[2], a0[3], v67[0], v67[1], v67[2], v67[3], v69[0], v69[1], v69[2], v69[3], v597[0], v597[1]);
																		v643 = lda_u32(v628, v638);
																		v644 = { let c0: R<2> = splat(4u32 as u32); i6fda181baa576b4a(cx, fp.wrapping_add(29696), v638[0], v638[1], a0[0], a0[1], a0[2], a0[3], v643[0], v643[1], v642[0], v642[1], c0[0], c0[1]) };
																		v645 = lda_u32(v628, v638);
																		v646 = { let c0: R<2> = splat(5u32 as u32); i6fda181baa576b4a(cx, fp.wrapping_add(29696), v638[0], v638[1], a0[0], a0[1], a0[2], a0[3], v645[0], v645[1], v642[0], v642[1], c0[0], c0[1]) };
																		v647 = ia4611bf93b9b8690(cx, fp.wrapping_add(29696), v638[0], v638[1], a1, v644[0], v644[1], v644[2], v644[3], v646[0], v646[1], v646[2], v646[3]);
																		v648 = ceq_r(v647, splat(0u32 as u32));
																		v649 = v648;
																		v650 = bic_r(v638, v649);
																		v651 = any(&v650);
																		if v651 {
																			v659 = { let c0: R<4> = splat64(a1 as u64); i1027fd3ce1ab2e5e(cx, fp.wrapping_add(29696), v650[0], v650[1], a0[0], a0[1], a0[2], a0[3], c0[0], c0[1], c0[2], c0[3], a4[0], a4[1], v430[0], v430[1], v67[0], v67[1], v67[2], v67[3], v69[0], v69[1], v69[2], v69[3], v642[0], v642[1]) };
																			v660 = bsl_r(v650, v659, v648);
																			v663 = v660;
																			break 'b148;
																		} else {
																			v663 = v648;
																			break 'b148;
																		}
																	}
																	v664 = bsl_r(v638, v663, v636);
																	v654 = v664;
																	break 'b143;
																} else {
																	v654 = v636;
																	break 'b143;
																}
															}
															v655 = v654;
															v656 = and_r(v603, v655);
															v657 = any(&v656);
															if v657 {
																v666 = bsl_r(v656, splat(4294967295u32 as u32), v597);
																(v669, v670, v671) = (v656, 0u32, v666);
																'l156: loop {
																	v672 = any(&v669);
																	if v672 {
																		'b171: {
																			v674 = (v670 < 64u32);
																			if v674 {
																				v678 = bsl_r(v669, ceq_r(v671, splat(4294967295u32 as u32)), splat(if v674 { u32::MAX } else { 0 }));
																				v681 = v678;
																				break 'b171;
																			} else {
																				v681 = splat(if v674 { u32::MAX } else { 0 });
																				break 'b171;
																			}
																		}
																		v682 = v681;
																		v683 = and_r(v669, v682);
																		v684 = any(&v683);
																		if v684 {
																			'b191: {
																				v686 = add_r(a6, splat(v670 as u32));
																				v689 = ld_u8((0u64.wrapping_add((a5 as u64))) as *const u8, ix_on(v683, v686), 1);
																				v690 = v689;
																				v691 = clt_r(v690, v101);
																				v692 = v691;
																				v693 = and_r(v683, v692);
																				v694 = bic_r(v683, v692);
																				v695 = any(&v693);
																				if v695 {
																					v698 = lda_u32(v628, v693);
																					v699 = if3526f3c16b493d4(cx, fp.wrapping_add(20480), v693[0], v693[1], a0[0], a0[1], a0[2], a0[3], v67[0], v67[1], v67[2], v67[3], v69[0], v69[1], v69[2], v69[3], v690[0], v690[1]);
																					v700 = { let c0: R<2> = splat(4u32 as u32); i6fda181baa576b4a(cx, fp.wrapping_add(20480), v693[0], v693[1], a0[0], a0[1], a0[2], a0[3], v698[0], v698[1], v699[0], v699[1], c0[0], c0[1]) };
																					v703 = v700;
																					break 'b191;
																				} else {
																					v703 = splat64(v42 as u64);
																					break 'b191;
																				}
																			}
																			'b211: {
																				v704 = bsl_w(v694, splat64(v75 as u64), v703);
																				v709 = and_r(v691, eq64(and_r(shrv64(v429, and_r(lo::<2, 4>(cat_w(v689, R([vdupq_n_u32(0); 2]))), splat(63))), splat64(1u64 as u64)), splat64(0u64 as u64)));
																				v711 = and_r(v709, ne64(v704, splat64(v75 as u64)));
																				v713 = and_r(v711, ne64(v704, splat64(v78 as u64)));
																				v715 = and_r(v713, ne64(v704, splat64(v81 as u64)));
																				v716 = v715;
																				v717 = and_r(v683, v716);
																				v718 = any(&v717);
																				if v718 {
																					'b216: {
																						v720 = if3526f3c16b493d4(cx, fp.wrapping_add(20480), v717[0], v717[1], a0[0], a0[1], a0[2], a0[3], v67[0], v67[1], v67[2], v67[3], v69[0], v69[1], v69[2], v69[3], v690[0], v690[1]);
																						v721 = lda_u32(v628, v717);
																						v722 = { let c0: R<2> = splat(4u32 as u32); i6fda181baa576b4a(cx, fp.wrapping_add(29696), v717[0], v717[1], a0[0], a0[1], a0[2], a0[3], v721[0], v721[1], v720[0], v720[1], c0[0], c0[1]) };
																						v723 = lda_u32(v628, v717);
																						v724 = { let c0: R<2> = splat(5u32 as u32); i6fda181baa576b4a(cx, fp.wrapping_add(29696), v717[0], v717[1], a0[0], a0[1], a0[2], a0[3], v723[0], v723[1], v720[0], v720[1], c0[0], c0[1]) };
																						v725 = ia4611bf93b9b8690(cx, fp.wrapping_add(29696), v717[0], v717[1], a1, v722[0], v722[1], v722[2], v722[3], v724[0], v724[1], v724[2], v724[3]);
																						v726 = ceq_r(v725, splat(0u32 as u32));
																						v727 = v726;
																						v728 = bic_r(v717, v727);
																						v729 = any(&v728);
																						if v729 {
																							v739 = { let c0: R<4> = splat64(a1 as u64); i1027fd3ce1ab2e5e(cx, fp.wrapping_add(29696), v728[0], v728[1], a0[0], a0[1], a0[2], a0[3], c0[0], c0[1], c0[2], c0[3], a4[0], a4[1], v430[0], v430[1], v67[0], v67[1], v67[2], v67[3], v69[0], v69[1], v69[2], v69[3], v720[0], v720[1]) };
																							v740 = bsl_r(v728, v739, v726);
																							v743 = v740;
																							break 'b216;
																						} else {
																							v743 = v726;
																							break 'b216;
																						}
																					}
																					v744 = bsl_r(v717, v743, v715);
																					v732 = v744;
																					break 'b211;
																				} else {
																					v732 = v715;
																					break 'b211;
																				}
																			}
																			v733 = v732;
																			v734 = and_r(v683, v733);
																			v735 = bsl_r(v734, v690, v671);
																			v736 = bic_r(v683, v431);
																			v737 = any(&v736);
																			if v737 {
																				v746 = v670.wrapping_add(1u32);
																				(v669, v670, v671) = (v736, v746, v735);
																				continue 'l156;
																			} else {
																				v467 = v735;
																				break 'b61;
																			}
																		} else {
																			v467 = v671;
																			break 'b61;
																		}
																	} else {
																		v467 = v671;
																		break 'b61;
																	}
																}
															} else {
																v467 = v597;
																break 'b61;
															}
														} else {
															v467 = v597;
															break 'b61;
														}
													}
												}
											}
										} else {
											v467 = v461;
											break 'b61;
										}
									}
									'b69: {
										v471 = bsl_w(v446, orr_r(v429, shlv64(splat64(1u64 as u64), and_r(lo::<2, 4>(cat_w(v467, R([vdupq_n_u32(0); 2]))), splat(63)))), v429);
										v472 = if3526f3c16b493d4(cx, fp.wrapping_add(20480), v446[0], v446[1], a0[0], a0[1], a0[2], a0[3], v67[0], v67[1], v67[2], v67[3], v69[0], v69[1], v69[2], v69[3], v467[0], v467[1]);
										v473 = fla((fp as u64).wrapping_add(13824), 4);
										v474 = add64(a0, splat64(180u64 as u64));
										v475 = lda_u32(v474, v446);
										v476 = { let c0: R<2> = splat(2u32 as u32); i6fda181baa576b4a(cx, fp.wrapping_add(28160), v446[0], v446[1], a0[0], a0[1], a0[2], a0[3], v475[0], v475[1], v472[0], v472[1], c0[0], c0[1]) };
										{ let v: R<4> = v476; let lo: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = v.0[r]; r += 1; } R(_o) }; let hi: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = v.0[r + 2]; r += 1; } R(_o) }; { let o: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(13824)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let w: R<2> = bsl_r(v446, lo, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(13824)).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } { let o: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(13824)).wrapping_add(128) as *const u32).add(4 * r)); r += 1; } R(_o) }; let w: R<2> = bsl_r(v446, hi, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(13824)).wrapping_add(128) as *mut u32).add(4 * r), w.0[r]); } } }
										v478 = lda_u32(v474, v446);
										v479 = { let c0: R<2> = splat(3u32 as u32); i6fda181baa576b4a(cx, fp.wrapping_add(28160), v446[0], v446[1], a0[0], a0[1], a0[2], a0[3], v478[0], v478[1], v472[0], v472[1], c0[0], c0[1]) };
										v480 = lda_u32(v474, v446);
										v481 = { let c0: R<2> = splat(4u32 as u32); i6fda181baa576b4a(cx, fp.wrapping_add(20480), v446[0], v446[1], a0[0], a0[1], a0[2], a0[3], v480[0], v480[1], v472[0], v472[1], c0[0], c0[1]) };
										v482 = lda_u32(v474, v446);
										v483 = { let c0: R<2> = splat(5u32 as u32); i6fda181baa576b4a(cx, fp.wrapping_add(20480), v446[0], v446[1], a0[0], a0[1], a0[2], a0[3], v482[0], v482[1], v472[0], v472[1], c0[0], c0[1]) };
										v484 = { let lo: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(13824)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let hi: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(13824)).wrapping_add(128) as *const u32).add(4 * r)); r += 1; } R(_o) }; { let mut _o = [Z; 4]; let mut r = 0usize; while r < 4 { _o[r] = if r < 2 { lo.0[r] } else { hi.0[r - 2] }; r += 1; } R(_o) } };
										v485 = ibb0233e1720c5d00(cx, fp.wrapping_add(20480), v446[0], v446[1], a0[0], a0[1], a0[2], a0[3], v67[0], v67[1], v67[2], v67[3], v69[0], v69[1], v69[2], v69[3], v484[0], v484[1], v484[2], v484[3], v479[0], v479[1], v479[2], v479[3]);
										v487 = eq64(v481, splat64(v81 as u64));
										v488 = and_r(v446, v487);
										v489 = any(&v488);
										if v489 {
											v749 = fla((fp as u64).wrapping_add(15104), 4);
											v1645 = (fp as u64).wrapping_add(15104);
											{ let v = v430; { let o: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(15104)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let w: R<2> = bsl_r(v488, v, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(15104)).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } }
											v751 = fla((fp as u64).wrapping_add(15360), 4);
											v752 = { let c0: R<4> = splat64(a1 as u64); ief082f963c1d4097(cx, fp.wrapping_add(20480), v488[0], v488[1], a0[0], a0[1], a0[2], a0[3], c0[0], c0[1], c0[2], c0[3], a4[0], a4[1], v430[0], v430[1], v67[0], v67[1], v67[2], v67[3], v69[0], v69[1], v69[2], v69[3], v472[0], v472[1], v1644, v1645) };
											{ let v = v752; { let o: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(15360)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let w: R<2> = bsl_r(v488, v, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(15360)).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } }
											v754 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(15360)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) };
											v756 = cne_r(v754, splat(0u32 as u32));
											v757 = and_r(v488, v756);
											v758 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(15360)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) };
											v759 = bsl_r(v757, v758, v432);
											v760 = orr_r(v431, v757);
											v761 = bic_r(v488, v760);
											v762 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(15104)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) };
											v763 = bsl_r(v761, v762, v430);
											(v766, v767, v768, v769) = (v761, v760, v763, v759);
											break 'b69;
										} else {
											(v766, v767, v768, v769) = (v34, v431, v430, v432);
											break 'b69;
										}
									}
									'b84: {
										v770 = bic_r(v446, v766);
										v771 = bic_r(v770, v767);
										v772 = any(&v771);
										if v772 {
											'b92: {
												v774 = fla((fp as u64).wrapping_add(15104), 4);
												v775 = ia4611bf93b9b8690(cx, fp.wrapping_add(20480), v771[0], v771[1], a1, v481[0], v481[1], v481[2], v481[3], v483[0], v483[1], v483[2], v483[3]);
												{ let v = v775; { let o: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(15104)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let w: R<2> = bsl_r(v771, v, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(15104)).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } }
												v777 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(15104)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) };
												v779 = cne_r(v777, splat(0u32 as u32));
												v780 = and_r(v771, v779);
												v781 = any(&v780);
												if v781 {
													v793 = fla((fp as u64).wrapping_add(15360), 4);
													v1646 = (fp as u64).wrapping_add(15360);
													{ let v = v768; { let o: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(15360)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let w: R<2> = bsl_r(v780, v, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(15360)).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } }
													v795 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(15104)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) };
													v796 = ceq_r(v795, splat(2u32 as u32));
													v798 = { let c0: R<4> = splat64(a1 as u64); let c1: R<2> = eq64(v481, splat64(v78 as u64)); i3d03bf507f04e7d0(cx, fp.wrapping_add(20480), v780[0], v780[1], a0[0], a0[1], a0[2], a0[3], c0[0], c0[1], c0[2], c0[3], a4[0], a4[1], v768[0], v768[1], v67[0], v67[1], v67[2], v67[3], v69[0], v69[1], v69[2], v69[3], v472[0], v472[1], v796[0], v796[1], c1[0], c1[1], v1644, v1646) };
													v800 = cne_r(v798, splat(0u32 as u32));
													v801 = and_r(v780, v800);
													v802 = bsl_r(v801, v798, v769);
													v803 = orr_r(v767, v801);
													v804 = bic_r(v780, v766);
													v805 = bic_r(v804, v803);
													v806 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(15360)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) };
													v807 = bsl_r(v805, v806, v768);
													v808 = orr_r(v766, v805);
													(v811, v812, v813, v814) = (v808, v803, v807, v802);
													break 'b92;
												} else {
													(v811, v812, v813, v814) = (v766, v767, v768, v769);
													break 'b92;
												}
											}
											v815 = bic_r(v771, v811);
											v816 = bic_r(v815, v812);
											v817 = any(&v816);
											if v817 {
												'b119: {
													if v450 {
														v822 = bsl_r(v816, cne_r(v102, splat(4294967295u32 as u32)), splat(if v450 { u32::MAX } else { 0 }));
														v825 = v822;
														break 'b119;
													} else {
														v825 = splat(if v450 { u32::MAX } else { 0 });
														break 'b119;
													}
												}
												v826 = ceq_r(v102, splat(4294967295u32 as u32));
												v827 = eq64(v481, splat64(v75 as u64));
												v829 = orr_r(v826, v827);
												v830 = bic_r(v816, v829);
												v831 = v825;
												v832 = bic_r(v830, v831);
												v834 = clt_r(v467, v100);
												v835 = bic_r(v832, v834);
												v838 = bsl_r(v830, bsl_r(v832, bsl_r(v835, splat(3u32 as u32), splat(4u32 as u32)), splat(2u32 as u32)), splat(0u32 as u32));
												(v840, v841, v842, v843, v844, v845, v846) = (v816, 0u32, v814, v812, splat(if false { u32::MAX } else { 0 }), splat(if false { u32::MAX } else { 0 }), v433);
												'l126: loop {
													'b140: {
														v847 = any(&v840);
														if v847 {
															v858 = clt_r(splat(v841 as u32), v485);
															v859 = and_r(v840, v858);
															v860 = any(&v859);
															if v860 {
																'b153: {
																	v863 = { let lo: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(13824)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let hi: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(13824)).wrapping_add(128) as *const u32).add(4 * r)); r += 1; } R(_o) }; { let mut _o = [Z; 4]; let mut r = 0usize; while r < 4 { _o[r] = if r < 2 { lo.0[r] } else { hi.0[r - 2] }; r += 1; } R(_o) } };
																	v865 = { let c0: R<4> = splat64(((v841 as i64)) as u64); i35b0eb59b3b993a1(cx, fp.wrapping_add(20480), v859[0], v859[1], a0[0], a0[1], a0[2], a0[3], v67[0], v67[1], v67[2], v67[3], v69[0], v69[1], v69[2], v69[3], v863[0], v863[1], v863[2], v863[3], v479[0], v479[1], v479[2], v479[3], c0[0], c0[1], c0[2], c0[3]) };
																	v867 = ceq_r(v865, splat(4294967295u32 as u32));
																	v868 = and_r(v859, v867);
																	v869 = bsl_r(v868, splat(8u32 as u32), v842);
																	v870 = orr_r(v843, v868);
																	v871 = bic_r(v859, v870);
																	v872 = any(&v871);
																	if v872 {
																		v875 = cat_w(v865, R([vdupq_n_u32(0); 2]));
																		v876 = fla((fp as u64).wrapping_add(16896), 4);
																		v1647 = (fp as u64).wrapping_add(16896);
																		v877 = i56c506cb95f96253(cx, fp.wrapping_add(20480), v871[0], v871[1], a0[0], a0[1], a0[2], a0[3], v67[0], v67[1], v67[2], v67[3], v875[0], v875[1], v875[2], v875[3], v1647);
																		v879 = ceq_r(v877, splat(0u32 as u32));
																		v880 = and_r(v871, v879);
																		v881 = bsl_r(v880, splat(8u32 as u32), v869);
																		v882 = orr_r(v870, v880);
																		v883 = bic_r(v871, v882);
																		v884 = any(&v883);
																		if v884 {
																			'b164: {
																				v894 = ceq_r(v877, splat(1u32 as u32));
																				v895 = v894;
																				v896 = and_r(v883, v895);
																				v897 = any(&v896);
																				if v897 {
																					v900 = { let lo: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(16896)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let hi: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(16896)).wrapping_add(128) as *const u32).add(4 * r)); r += 1; } R(_o) }; { let mut _o = [Z; 4]; let mut r = 0usize; while r < 4 { _o[r] = if r < 2 { lo.0[r] } else { hi.0[r - 2] }; r += 1; } R(_o) } };
																					v901 = { let c0: R<4> = splat64(a1 as u64); ibbca0afe255ad777(cx, fp.wrapping_add(20480), v896[0], v896[1], c0[0], c0[1], c0[2], c0[3], a4[0], a4[1], v813[0], v813[1], v900[0], v900[1], v900[2], v900[3]) };
																					v903 = bsl_r(v896, ceq_r(v901, splat(4294967295u32 as u32)), v894);
																					v906 = v903;
																					break 'b164;
																				} else {
																					v906 = v894;
																					break 'b164;
																				}
																			}
																			v907 = v906;
																			v908 = and_r(v883, v907);
																			v909 = bsl_r(v908, splat(if true { u32::MAX } else { 0 }), v844);
																			v911 = ceq_r(v877, splat(6u32 as u32));
																			v912 = and_r(v883, v911);
																			v913 = bsl_r(v912, splat(if true { u32::MAX } else { 0 }), v845);
																			(v887, v888, v889, v890) = (v882, v881, v909, v913);
																			break 'b153;
																		} else {
																			(v887, v888, v889, v890) = (v882, v881, v844, v845);
																			break 'b153;
																		}
																	} else {
																		(v887, v888, v889, v890) = (v870, v869, v844, v845);
																		break 'b153;
																	}
																}
																v891 = bic_r(v859, v887);
																v892 = any(&v891);
																if v892 {
																	v915 = v841.wrapping_add(1u32);
																	(v840, v841, v842, v843, v844, v845, v846) = (v891, v915, v888, v887, v889, v890, v865);
																	continue 'l126;
																} else {
																	(v849, v850, v851, v852, v853) = (v887, v888, v889, v890, v865);
																	break 'b140;
																}
															} else {
																(v849, v850, v851, v852, v853) = (v843, v842, v844, v845, v846);
																break 'b140;
															}
														} else {
															(v849, v850, v851, v852, v853) = (v843, v842, v844, v845, v846);
															break 'b140;
														}
													}
													v854 = bic_r(v816, v849);
													v855 = any(&v854);
													if v855 {
														'b161: {
															v918 = v827;
															v919 = bic_r(v854, v918);
															v920 = any(&v919);
															if v920 {
																v923 = i89c520f2b19b165a(cx, fp.wrapping_add(20480), v919[0], v919[1], a1, v483[0], v483[1], v483[2], v483[3], v485[0], v485[1]);
																v924 = bsl_r(v919, v923, splat(4294967295u32 as u32));
																v927 = v924;
																break 'b161;
															} else {
																v927 = splat(4294967295u32 as u32);
																break 'b161;
															}
														}
														'b170: {
															v928 = and_r(v854, v918);
															v929 = any(&v928);
															if v929 {
																(v938, v939, v940) = (v928, 0u32, splat(4294967295u32 as u32));
																'l169: loop {
																	'b180: {
																		v941 = any(&v938);
																		if v941 {
																			'b186: {
																				v962 = (v939 < 6u32);
																				if v962 {
																					v966 = bsl_r(v938, ceq_r(v940, splat(4294967295u32 as u32)), splat(if v962 { u32::MAX } else { 0 }));
																					v969 = v966;
																					break 'b186;
																				} else {
																					v969 = splat(if v962 { u32::MAX } else { 0 });
																					break 'b186;
																				}
																			}
																			v970 = v969;
																			v971 = and_r(v938, v970);
																			v972 = any(&v971);
																			if v972 {
																				'b212: {
																					v978 = a1.wrapping_add(((320u32.wrapping_add(4u32.wrapping_mul(7u32.wrapping_add(v939))) as u64)));
																					v979 = (((v978 as u64)) as *const u32).read_unaligned();
																					v981 = (((v979 as i64)) != (0i64 as i64));
																					if v981 {
																						v984 = (((v978 as u64)) as *const u32).read_unaligned();
																						v987 = bsl_r(v971, eq64(splat64(((v984 as i64)) as u64), v483), splat(if v981 { u32::MAX } else { 0 }));
																						v990 = v987;
																						break 'b212;
																					} else {
																						v990 = splat(if v981 { u32::MAX } else { 0 });
																						break 'b212;
																					}
																				}
																				v991 = v990;
																				v992 = and_r(v971, v991);
																				v993 = bsl_r(v992, splat(v939 as u32), v940);
																				v994 = bic_r(v971, v849);
																				v995 = any(&v994);
																				if v995 {
																					v997 = v939.wrapping_add(1u32);
																					(v938, v939, v940) = (v994, v997, v993);
																					continue 'l169;
																				} else {
																					v943 = v993;
																					break 'b180;
																				}
																			} else {
																				v943 = v940;
																				break 'b180;
																			}
																		} else {
																			v943 = v940;
																			break 'b180;
																		}
																	}
																	v944 = bic_r(v928, v849);
																	v946 = ceq_r(v943, splat(4294967295u32 as u32));
																	v947 = and_r(v944, v946);
																	v948 = bsl_r(v947, splat(7u32 as u32), v850);
																	v949 = orr_r(v849, v947);
																	v950 = bic_r(v944, v811);
																	v951 = bic_r(v950, v949);
																	v953 = orr_r(v851, v852);
																	v954 = and_r(v951, v953);
																	v955 = bsl_r(v954, splat(5u32 as u32), v948);
																	v956 = orr_r(v949, v954);
																	v957 = bic_r(v951, v811);
																	v958 = bic_r(v957, v956);
																	v959 = bsl_r(v958, splat(5u32 as u32), v853);
																	v960 = bsl_r(v958, v943, v434);
																	(v933, v934, v935, v936) = (v955, v956, v959, v960);
																	break 'b170;
																}
															} else {
																(v933, v934, v935, v936) = (v850, v849, v853, v434);
																break 'b170;
															}
														}
														'b183: {
															if v920 {
																v1001 = eq64(v481, splat64(v78 as u64));
																v1002 = and_r(v919, v1001);
																v1003 = bic_r(v919, v1001);
																v1006 = and_r(ceq_r(v825, R([vdupq_n_u32(0); 2])), v851);
																v1007 = and_r(v1002, v1006);
																v1008 = bsl_r(v1007, splat(4u32 as u32), v933);
																v1009 = orr_r(v934, v1007);
																v1010 = bic_r(v1002, v811);
																v1011 = bic_r(v1010, v1009);
																v1012 = bic_r(v1011, v831);
																v1014 = bsl_r(v1011, bsl_r(v1012, splat(4u32 as u32), splat(1u32 as u32)), v935);
																v1016 = ceq_r(v927, splat(4294967295u32 as u32));
																v1017 = bic_r(v1011, v1016);
																v1019 = bsl_r(v1011, bsl_r(v1017, v927, splat(255u32 as u32)), v936);
																v1020 = bsl_r(v1011, splat(1u32 as u32), splat(0u32 as u32));
																v1021 = any(&v1003);
																if v1021 {
																	'b196: {
																		v1033 = and_r(v852, v103);
																		v1036 = orr_r(v851, and_r(v1033, ceq_r(v106, R([vdupq_n_u32(0); 2]))));
																		v1037 = v1036;
																		v1038 = bic_r(v1003, v1037);
																		v1039 = any(&v1038);
																		if v1039 {
																			'b205: {
																				v1042 = v103;
																				v1043 = and_r(v1038, v1042);
																				v1044 = any(&v1043);
																				if v1044 {
																					'b213: {
																						v1061 = eq64(v483, v71);
																						v1062 = v1061;
																						v1063 = bic_r(v1043, v1062);
																						v1064 = any(&v1063);
																						if v1064 {
																							v1070 = i24366c197c8ec665(cx, fp.wrapping_add(20480), v1063[0], v1063[1], a0[0], a0[1], a0[2], a0[3], v483[0], v483[1], v483[2], v483[3]);
																							v1071 = bsl_r(v1063, v1070, v1061);
																							v1074 = v1071;
																							break 'b213;
																						} else {
																							v1074 = v1061;
																							break 'b213;
																						}
																					}
																					v1075 = bsl_r(v1043, v1074, v103);
																					v1067 = v1075;
																					break 'b205;
																				} else {
																					v1067 = v103;
																					break 'b205;
																				}
																			}
																			v1068 = bsl_r(v1038, v1067, v1036);
																			v1047 = v1068;
																			break 'b196;
																		} else {
																			v1047 = v1036;
																			break 'b196;
																		}
																	}
																	v1050 = orr_r(v825, and_r(v1047, v435));
																	v1051 = bic_r(v1003, v1050);
																	v1052 = v1047;
																	v1053 = bic_r(v1051, v1052);
																	v1056 = bsl_r(v1003, bsl_r(v1051, bsl_r(v1053, splat(3u32 as u32), splat(2u32 as u32)), splat(1u32 as u32)), v1014);
																	v1057 = bic_r(v1003, v1016);
																	v1059 = bsl_r(v1003, bsl_r(v1057, v927, splat(255u32 as u32)), v1019);
																	(v1024, v1025, v1026, v1027, v1028) = (v1009, v1056, v1059, v1020, v1008);
																	break 'b183;
																} else {
																	(v1024, v1025, v1026, v1027, v1028) = (v1009, v1014, v1019, v1020, v1008);
																	break 'b183;
																}
															} else {
																(v1024, v1025, v1026, v1027, v1028) = (v934, v935, v936, splat(0u32 as u32), v933);
																break 'b183;
															}
														}
														v1029 = bic_r(v854, v811);
														v1030 = bic_r(v1029, v1024);
														v1031 = any(&v1030);
														if v1031 {
															'b208: {
																v1077 = ceq_r(v1025, splat(1u32 as u32));
																v1080 = orr_r(v1077, ceq_r(v1025, splat(2u32 as u32)));
																v1081 = and_r(v1030, v1080);
																v1082 = any(&v1081);
																if v1082 {
																	'b214: {
																		v1086 = ceq_r(v927, splat(4294967295u32 as u32));
																		v1087 = bic_r(v1081, v1086);
																		v1088 = any(&v1087);
																		if v1088 {
																			v1144 = ceq_r(v927, splat(2u32 as u32));
																			v1145 = bic_r(v1087, v1144);
																			v1147 = ceq_r(v927, splat(3u32 as u32));
																			v1148 = bic_r(v1145, v1147);
																			v1150 = ceq_r(v927, splat(6u32 as u32));
																			v1151 = bic_r(v1148, v1150);
																			v1155 = bsl_r(v1087, bsl_r(v1145, bsl_r(v1148, bsl_r(v1151, splat(1u32 as u32), splat(4294967295u32 as u32)), splat(2u32 as u32)), splat(3u32 as u32)), splat(4294967295u32 as u32));
																			v1158 = v1155;
																			break 'b214;
																		} else {
																			v1158 = splat(4294967295u32 as u32);
																			break 'b214;
																		}
																	}
																	'b227: {
																		v1160 = cne_r(v1158, splat(4294967295u32 as u32));
																		v1161 = and_r(v1081, v1160);
																		v1162 = any(&v1161);
																		if v1162 {
																			'b231: {
																				v1164 = { let lo: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(13824)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let hi: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(13824)).wrapping_add(128) as *const u32).add(4 * r)); r += 1; } R(_o) }; { let mut _o = [Z; 4]; let mut r = 0usize; while r < 4 { _o[r] = if r < 2 { lo.0[r] } else { hi.0[r - 2] }; r += 1; } R(_o) } };
																				v1166 = { let c0: R<4> = cat_w(v1158, R([vdupq_n_u32(0); 2])); i35b0eb59b3b993a1(cx, fp.wrapping_add(20480), v1161[0], v1161[1], a0[0], a0[1], a0[2], a0[3], v67[0], v67[1], v67[2], v67[3], v69[0], v69[1], v69[2], v69[3], v1164[0], v1164[1], v1164[2], v1164[3], v479[0], v479[1], v479[2], v479[3], c0[0], c0[1], c0[2], c0[3]) };
																				v1167 = cne_r(v1166, splat(4294967295u32 as u32));
																				v1168 = v1167;
																				v1169 = and_r(v1161, v1168);
																				v1170 = any(&v1169);
																				if v1170 {
																					v1180 = cat_w(v1166, R([vdupq_n_u32(0); 2]));
																					v1181 = fla((fp as u64).wrapping_add(18688), 4);
																					v1648 = (fp as u64).wrapping_add(18688);
																					v1182 = i56c506cb95f96253(cx, fp.wrapping_add(20480), v1169[0], v1169[1], a0[0], a0[1], a0[2], a0[3], v67[0], v67[1], v67[2], v67[3], v1180[0], v1180[1], v1180[2], v1180[3], v1648);
																					v1184 = bsl_r(v1169, ceq_r(v1182, splat(1u32 as u32)), v1167);
																					v1187 = v1184;
																					break 'b231;
																				} else {
																					v1187 = v1167;
																					break 'b231;
																				}
																			}
																			v1188 = v1187;
																			v1189 = and_r(v1161, v1188);
																			v1190 = any(&v1189);
																			if v1190 {
																				v1192 = fla((fp as u64).wrapping_add(18688), 4);
																				v1193 = { let lo: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(18688)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let hi: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(18688)).wrapping_add(128) as *const u32).add(4 * r)); r += 1; } R(_o) }; { let mut _o = [Z; 4]; let mut r = 0usize; while r < 4 { _o[r] = if r < 2 { lo.0[r] } else { hi.0[r - 2] }; r += 1; } R(_o) } };
																				v1194 = { let c0: R<4> = splat64(a1 as u64); ibbca0afe255ad777(cx, fp.wrapping_add(20480), v1189[0], v1189[1], c0[0], c0[1], c0[2], c0[3], a4[0], a4[1], v813[0], v813[1], v1193[0], v1193[1], v1193[2], v1193[3]) };
																				v1196 = cne_r(v1194, splat(4294967295u32 as u32));
																				v1197 = and_r(v1189, v1196);
																				v1198 = any(&v1197);
																				if v1198 {
																					'b252: {
																						v1203 = add_r(a4, mul_r(splat(4u32 as u32), add_r(v1194, splat(1u32 as u32))));
																						v1206 = ld_u32((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v1197, v1203), 1);
																						v1208 = and_r(({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(v1206.0[r], vdupq_n_s32(-(((8u32 as u32) % 32) as i32))); r += 1; } R(_o) }), splat(255u32 as u32));
																						v1209 = clt_r(v1208, splat(6u32 as u32));
																						v1210 = v1209;
																						v1211 = and_r(v1197, v1210);
																						v1212 = any(&v1211);
																						if v1212 {
																							v1216 = and_r(({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(v1206.0[r], vdupq_n_s32(-(((16u32 as u32) % 32) as i32))); r += 1; } R(_o) }), splat(255u32 as u32));
																							v1218 = ceq_r(v1208, splat(2u32 as u32));
																							v1219 = bic_r(v1211, v1218);
																							v1221 = ceq_r(v1208, splat(3u32 as u32));
																							v1222 = bic_r(v1219, v1221);
																							v1224 = ceq_r(v1208, splat(6u32 as u32));
																							v1225 = bic_r(v1222, v1224);
																							v1230 = bsl_r(v1211, ceq_r(v1216, bsl_r(v1219, bsl_r(v1222, bsl_r(v1225, splat(1u32 as u32), splat(4294967295u32 as u32)), splat(2u32 as u32)), splat(3u32 as u32))), v1209);
																							v1233 = v1230;
																							break 'b252;
																						} else {
																							v1233 = v1209;
																							break 'b252;
																						}
																					}
																					v1234 = v1233;
																					v1235 = and_r(v1197, v1234);
																					v1236 = bsl_r(v1235, v1206, splat(4294967295u32 as u32));
																					v1173 = v1236;
																					break 'b227;
																				} else {
																					v1173 = splat(4294967295u32 as u32);
																					break 'b227;
																				}
																			} else {
																				v1173 = splat(4294967295u32 as u32);
																				break 'b227;
																			}
																		} else {
																			v1173 = splat(4294967295u32 as u32);
																			break 'b227;
																		}
																	}
																	'b238: {
																		v1175 = cne_r(v1173, splat(4294967295u32 as u32));
																		v1176 = and_r(v1081, v1175);
																		v1177 = bic_r(v1081, v1175);
																		v1178 = any(&v1176);
																		if v1178 {
																			v1239 = bsl_r(v1176, and_r(v1173, splat(255u32 as u32)), splat(255u32 as u32));
																			v1242 = v1239;
																			break 'b238;
																		} else {
																			v1242 = splat(255u32 as u32);
																			break 'b238;
																		}
																	}
																	v1247 = orr_r(ceq_r(and_r(v72, ceq_r(v927, splat(6u32 as u32))), R([vdupq_n_u32(0); 2])), v825);
																	v1248 = and_r(v1177, v1247);
																	v1249 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(12288)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) };
																	v1250 = bsl_r(v1248, v1249, splat(4294967295u32 as u32));
																	v1251 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(12288)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) };
																	v1252 = bsl_r(v1248, v1251, v1242);
																	v1253 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(12288)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) };
																	{ let v = add_r(v1253, splat(1u32 as u32)); { let o: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(12288)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let w: R<2> = bsl_r(v1248, v, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(12288)).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } }
																	(v1091, v1092) = (v1250, v1252);
																	break 'b208;
																} else {
																	(v1091, v1092) = (splat(4294967295u32 as u32), splat(255u32 as u32));
																	break 'b208;
																}
															}
															v1094 = add_r(a4, mul_r(splat(4u32 as u32), v813));
															{ let i = words2(v1094); stj_u32(v1030, v1025, |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
															v1100 = add_r(a4, mul_r(splat(4u32 as u32), add_r(v813, splat(1u32 as u32))));
															v1102 = add64(splat64(a1 as u64), cat_w(v1100, R([vdupq_n_u32(0); 2])));
															{ let i = words2(v1100); stj_u32(v1030, (lo::<2, 4>(v483)), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
															v1107 = add_r(a4, mul_r(splat(4u32 as u32), add_r(v813, splat(2u32 as u32))));
															{ let i = words2(v1107); stj_u32(v1030, v485, |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
															v1113 = add_r(a4, mul_r(splat(4u32 as u32), add_r(v813, splat(3u32 as u32))));
															v1115 = add64(splat64(a1 as u64), cat_w(v1113, R([vdupq_n_u32(0); 2])));
															v1117 = orr_r(v1026, ({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(v838.0[r], vdupq_n_s32((((8u32 as u32) % 32) as i32))); r += 1; } R(_o) }));
															{ let i = words2(v1113); stj_u32(v1030, orr_r(v1117, ({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(v1027.0[r], vdupq_n_s32((((16u32 as u32) % 32) as i32))); r += 1; } R(_o) })), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
															v1123 = add_r(a4, mul_r(splat(4u32 as u32), add_r(v813, splat(4u32 as u32))));
															v1125 = add64(splat64(a1 as u64), cat_w(v1123, R([vdupq_n_u32(0); 2])));
															v1126 = { let lo: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(13824)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let hi: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(13824)).wrapping_add(128) as *const u32).add(4 * r)); r += 1; } R(_o) }; { let mut _o = [Z; 4]; let mut r = 0usize; while r < 4 { _o[r] = if r < 2 { lo.0[r] } else { hi.0[r - 2] }; r += 1; } R(_o) } };
															{ let i = words2(v1123); stj_u32(v1030, (lo::<2, 4>(v1126)), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
															v1131 = add_r(a4, mul_r(splat(4u32 as u32), add_r(v813, splat(5u32 as u32))));
															v1133 = add64(splat64(a1 as u64), cat_w(v1131, R([vdupq_n_u32(0); 2])));
															{ let i = words2(v1131); stj_u32(v1030, (lo::<2, 4>(v479)), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
															v1138 = add_r(a4, mul_r(splat(4u32 as u32), add_r(v813, splat(6u32 as u32))));
															{ let i = words2(v1138); stj_u32(v1030, v1091, |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
															(v1257, v1258, v1259) = (v1030, 0u32, splat(0u32 as u32));
															'l215: loop {
																'b230: {
																	v1260 = any(&v1257);
																	if v1260 {
																		v1279 = clt_r(splat(v1258 as u32), v485);
																		v1280 = and_r(v1257, v1279);
																		v1281 = any(&v1280);
																		if v1281 {
																			'b241: {
																				v1284 = { let lo: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(13824)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let hi: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(13824)).wrapping_add(128) as *const u32).add(4 * r)); r += 1; } R(_o) }; { let mut _o = [Z; 4]; let mut r = 0usize; while r < 4 { _o[r] = if r < 2 { lo.0[r] } else { hi.0[r - 2] }; r += 1; } R(_o) } };
																				v1286 = { let c0: R<4> = splat64(((v1258 as i64)) as u64); i35b0eb59b3b993a1(cx, fp.wrapping_add(20480), v1280[0], v1280[1], a0[0], a0[1], a0[2], a0[3], v67[0], v67[1], v67[2], v67[3], v69[0], v69[1], v69[2], v69[3], v1284[0], v1284[1], v1284[2], v1284[3], v479[0], v479[1], v479[2], v479[3], c0[0], c0[1], c0[2], c0[3]) };
																				v1287 = cat_w(v1286, R([vdupq_n_u32(0); 2]));
																				v1288 = fla((fp as u64).wrapping_add(18688), 4);
																				v1649 = (fp as u64).wrapping_add(18688);
																				v1289 = i56c506cb95f96253(cx, fp.wrapping_add(20480), v1280[0], v1280[1], a0[0], a0[1], a0[2], a0[3], v67[0], v67[1], v67[2], v67[3], v1287[0], v1287[1], v1287[2], v1287[3], v1649);
																				v1290 = add_r(v813, splat(8u32 as u32));
																				v1292 = add_r(v1290, splat(4u32.wrapping_mul(v1258) as u32));
																				v1294 = add_r(a4, mul_r(splat(4u32 as u32), v1292));
																				v1296 = add64(splat64(a1 as u64), cat_w(v1294, R([vdupq_n_u32(0); 2])));
																				{ let i = words2(v1294); stj_u32(v1280, splat(0u32 as u32), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																				v1299 = ceq_r(v1289, splat(1u32 as u32));
																				v1300 = and_r(v1280, v1299);
																				v1301 = any(&v1300);
																				if v1301 {
																					v1304 = { let lo: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(18688)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let hi: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(18688)).wrapping_add(128) as *const u32).add(4 * r)); r += 1; } R(_o) }; { let mut _o = [Z; 4]; let mut r = 0usize; while r < 4 { _o[r] = if r < 2 { lo.0[r] } else { hi.0[r - 2] }; r += 1; } R(_o) } };
																					v1305 = { let c0: R<4> = splat64(a1 as u64); ibbca0afe255ad777(cx, fp.wrapping_add(20480), v1300[0], v1300[1], c0[0], c0[1], c0[2], c0[3], a4[0], a4[1], v1292[0], v1292[1], v1304[0], v1304[1], v1304[2], v1304[3]) };
																					v1306 = cne_r(v1305, splat(4294967295u32 as u32));
																					v1309 = and_r(v1306, cge_r(v1305, v813));
																					v1310 = and_r(v1300, v1309);
																					v1311 = bic_r(v1300, v1309);
																					v1312 = bsl_r(v1310, splat(3u32 as u32), v1289);
																					v1315 = add_r(a4, mul_r(splat(4u32 as u32), add_r(v1305, splat(1u32 as u32))));
																					v1317 = add64(splat64(a1 as u64), cat_w(v1315, R([vdupq_n_u32(0); 2])));
																					v1318 = ld_u32(base_on(&v1310, 0u64.wrapping_add((a1 as u64))), ix_on(v1310, v1315), 1);
																					v1319 = bsl_r(v1310, v1318, splat(0u32 as u32));
																					v1320 = any(&v1311);
																					if v1320 {
																						v1363 = v1306;
																						v1364 = and_r(v1311, v1363);
																						v1365 = bic_r(v1311, v1363);
																						v1366 = bsl_r(v1364, splat(2u32 as u32), v1312);
																						v1367 = ld_u32(base_on(&v1364, 0u64.wrapping_add((a1 as u64))), ix_on(v1364, v1315), 1);
																						v1368 = bsl_r(v1364, v1367, v1319);
																						v1369 = any(&v1365);
																						if v1369 {
																							'b253: {
																								v1373 = and_r(v72, cne_r(v927, splat(4294967295u32 as u32)));
																								v1376 = and_r(v1373, splat(if ((v1258 == 0u32)) { u32::MAX } else { 0 }));
																								v1377 = and_r(v1365, v1376);
																								v1378 = bic_r(v1365, v1376);
																								v1379 = any(&v1377);
																								if v1379 {
																									v1382 = bsl_r(v1377, splat(65535u32 as u32), v1368);
																									v1385 = v1382;
																									break 'b253;
																								} else {
																									v1385 = v1368;
																									break 'b253;
																								}
																							}
																							v1386 = any(&v1378);
																							if v1386 {
																								v1389 = ceq_r(v927, splat(4294967295u32 as u32));
																								v1390 = bic_r(v1378, v1389);
																								v1393 = orr_r(v1092, ({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(bsl_r(v1390, v927, splat(254u32 as u32)).0[r], vdupq_n_s32((((8u32 as u32) % 32) as i32))); r += 1; } R(_o) }));
																								v1396 = bsl_r(v1378, orr_r(v1393, splat(v1258.wrapping_shl(16u32 as u32) as u32)), v1385);
																								(v1323, v1324) = (v1366, v1396);
																								break 'b241;
																							} else {
																								(v1323, v1324) = (v1366, v1385);
																								break 'b241;
																							}
																						} else {
																							(v1323, v1324) = (v1366, v1368);
																							break 'b241;
																						}
																					} else {
																						(v1323, v1324) = (v1312, v1319);
																						break 'b241;
																					}
																				} else {
																					(v1323, v1324) = (v1289, splat(0u32 as u32));
																					break 'b241;
																				}
																			}
																			v1325 = ceq_r(v1323, splat(2u32 as u32));
																			v1327 = orr_r(v1325, ceq_r(v1323, splat(4u32 as u32)));
																			v1330 = orr_r(v1327, ceq_r(v1323, splat(5u32 as u32)));
																			v1331 = and_r(v1280, v1330);
																			v1334 = bsl_r(v1331, orr_r(v1259, splat(1u32.wrapping_shl(v1258 as u32) as u32)), v1259);
																			{ let i = words2(v1294); stj_u32(v1280, v1323, |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																			v1338 = add_r(a4, mul_r(splat(4u32 as u32), add_r(v1292, splat(1u32 as u32))));
																			{ let i = words2(v1338); stj_u32(v1280, v1324, |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																			v1344 = add_r(a4, mul_r(splat(4u32 as u32), add_r(v1292, splat(2u32 as u32))));
																			v1346 = add64(splat64(a1 as u64), cat_w(v1344, R([vdupq_n_u32(0); 2])));
																			v1347 = { let lo: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(18688)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let hi: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(18688)).wrapping_add(128) as *const u32).add(4 * r)); r += 1; } R(_o) }; { let mut _o = [Z; 4]; let mut r = 0usize; while r < 4 { _o[r] = if r < 2 { lo.0[r] } else { hi.0[r - 2] }; r += 1; } R(_o) } };
																			{ let i = words2(v1344); stj_u32(v1280, (lo::<2, 4>(v1347)), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																			v1352 = add_r(a4, mul_r(splat(4u32 as u32), add_r(v1292, splat(3u32 as u32))));
																			v1354 = add64(splat64(a1 as u64), cat_w(v1352, R([vdupq_n_u32(0); 2])));
																			v1355 = { let lo: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(18688)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let hi: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(18688)).wrapping_add(128) as *const u32).add(4 * r)); r += 1; } R(_o) }; { let mut _o = [Z; 4]; let mut r = 0usize; while r < 4 { _o[r] = if r < 2 { lo.0[r] } else { hi.0[r - 2] }; r += 1; } R(_o) } };
																			{ let i = words2(v1352); stj_u32(v1280, (lo::<2, 4>(shr64(v1355, (32u64 as u32) % 64))), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																			v1360 = bic_r(v1280, v1024);
																			v1361 = any(&v1360);
																			if v1361 {
																				v1399 = v1258.wrapping_add(1u32);
																				(v1257, v1258, v1259) = (v1360, v1399, v1334);
																				continue 'l215;
																			} else {
																				v1262 = v1334;
																				break 'b230;
																			}
																		} else {
																			v1262 = v1259;
																			break 'b230;
																		}
																	} else {
																		v1262 = v1259;
																		break 'b230;
																	}
																}
																v1265 = add_r(a4, mul_r(splat(4u32 as u32), add_r(v813, splat(7u32 as u32))));
																{ let i = words2(v1265); stj_u32(v1030, v1262, |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																v1272 = bsl_r(v1030, add_r(v813, add_r(splat(8u32 as u32), mul_r(splat(4u32 as u32), v485))), v813);
																v1274 = ne64(v481, splat64(v75 as u64));
																v1275 = and_r(v1030, v1274);
																v1276 = bsl_r(v1275, splat(if false { u32::MAX } else { 0 }), v435);
																(v784, v785, v786, v787, v788, v789) = (v1024, v1272, v1028, v1025, v1026, v1276);
																break 'b84;
															}
														} else {
															(v784, v785, v786, v787, v788, v789) = (v1024, v813, v1028, v1025, v1026, v435);
															break 'b84;
														}
													} else {
														(v784, v785, v786, v787, v788, v789) = (v849, v813, v850, v853, v434, v435);
														break 'b84;
													}
												}
											} else {
												(v784, v785, v786, v787, v788, v789) = (v812, v813, v814, v433, v434, v435);
												break 'b84;
											}
										} else {
											(v784, v785, v786, v787, v788, v789) = (v767, v768, v769, v433, v434, v435);
											break 'b84;
										}
									}
									v790 = bic_r(v446, v784);
									v791 = any(&v790);
									if v791 {
										v1402 = v428.wrapping_add(1u32);
										(v427, v428, v429, v430, v431, v432, v433, v434, v435) = (v790, v1402, v471, v785, v784, v786, v787, v788, v789);
										continue 'l29;
									} else {
										(v438, v439, v440) = (v784, v785, v786);
										break 'b41;
									}
								} else {
									(v438, v439, v440) = (v431, v430, v432);
									break 'b41;
								}
							} else {
								(v438, v439, v440) = (v431, v430, v432);
								break 'b41;
							}
						}
						v441 = bic_r(v281, v438);
						v442 = any(&v441);
						if v442 {
							'b58: {
								v1405 = and_r(v441, v202);
								v1406 = any(&v1405);
								if v1406 {
									v1410 = add_r(a4, mul_r(splat(4u32 as u32), v439));
									stg_u32_o((0u64.wrapping_add((a1 as u64))) as *mut u8, v1410, 1, v1405, splat(8u32 as u32));
									v1416 = add_r(a4, mul_r(splat(4u32 as u32), add_r(v439, splat(1u32 as u32))));
									stg_u32_o((0u64.wrapping_add((a1 as u64))) as *mut u8, v1416, 1, v1405, v122);
									v1422 = add_r(a4, mul_r(splat(4u32 as u32), add_r(v439, splat(2u32 as u32))));
									stg_u32_o((0u64.wrapping_add((a1 as u64))) as *mut u8, v1422, 1, v1405, splat(0u32 as u32));
									v1428 = add_r(a4, mul_r(splat(4u32 as u32), add_r(v439, splat(3u32 as u32))));
									stg_u32_o((0u64.wrapping_add((a1 as u64))) as *mut u8, v1428, 1, v1405, splat(255u32 as u32));
									v1434 = add_r(a4, mul_r(splat(4u32 as u32), add_r(v439, splat(4u32 as u32))));
									stg_u32_o((0u64.wrapping_add((a1 as u64))) as *mut u8, v1434, 1, v1405, splat(4294967295u32 as u32));
									v1440 = add_r(a4, mul_r(splat(4u32 as u32), add_r(v439, splat(5u32 as u32))));
									stg_u32_o((0u64.wrapping_add((a1 as u64))) as *mut u8, v1440, 1, v1405, splat(4294967295u32 as u32));
									v1446 = add_r(a4, mul_r(splat(4u32 as u32), add_r(v439, splat(6u32 as u32))));
									stg_u32_o((0u64.wrapping_add((a1 as u64))) as *mut u8, v1446, 1, v1405, splat(4294967295u32 as u32));
									v1452 = add_r(a4, mul_r(splat(4u32 as u32), add_r(v439, splat(7u32 as u32))));
									stg_u32_o((0u64.wrapping_add((a1 as u64))) as *mut u8, v1452, 1, v1405, splat(0u32 as u32));
									v1456 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(12288)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) };
									{ let i = words2(v214); stj_u32(v1405, v1456, |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
									v1458 = bsl_r(v1405, splat(0u32 as u32), v440);
									v1459 = orr_r(v438, v1405);
									(v1462, v1463) = (v1459, v1458);
									break 'b58;
								} else {
									(v1462, v1463) = (v438, v440);
									break 'b58;
								}
							}
							v1464 = bic_r(v441, v1462);
							v1465 = any(&v1464);
							if v1465 {
								v1468 = add_r(a4, mul_r(splat(4u32 as u32), v439));
								stg_u32_o((0u64.wrapping_add((a1 as u64))) as *mut u8, v1468, 1, v1464, splat(6u32 as u32));
								v1474 = add_r(a4, mul_r(splat(4u32 as u32), add_r(v439, splat(1u32 as u32))));
								stg_u32_o((0u64.wrapping_add((a1 as u64))) as *mut u8, v1474, 1, v1464, v122);
								v1480 = add_r(a4, mul_r(splat(4u32 as u32), add_r(v439, splat(2u32 as u32))));
								stg_u32_o((0u64.wrapping_add((a1 as u64))) as *mut u8, v1480, 1, v1464, v108);
								v1486 = add_r(a4, mul_r(splat(4u32 as u32), add_r(v439, splat(3u32 as u32))));
								stg_u32_o((0u64.wrapping_add((a1 as u64))) as *mut u8, v1486, 1, v1464, splat(255u32 as u32));
								v1492 = add_r(a4, mul_r(splat(4u32 as u32), add_r(v439, splat(4u32 as u32))));
								stg_u32_o((0u64.wrapping_add((a1 as u64))) as *mut u8, v1492, 1, v1464, splat(4294967295u32 as u32));
								v1498 = add_r(a4, mul_r(splat(4u32 as u32), add_r(v439, splat(5u32 as u32))));
								stg_u32_o((0u64.wrapping_add((a1 as u64))) as *mut u8, v1498, 1, v1464, splat(4294967295u32 as u32));
								v1504 = add_r(a4, mul_r(splat(4u32 as u32), add_r(v439, splat(6u32 as u32))));
								stg_u32_o((0u64.wrapping_add((a1 as u64))) as *mut u8, v1504, 1, v1464, splat(4294967295u32 as u32));
								(v1510, v1511, v1512, v1513, v1514) = (v1464, 0u32, v1463, v1462, splat(0u32 as u32));
								'l67: loop {
									'b78: {
										v1515 = any(&v1510);
										if v1515 {
											v1524 = clt_r(splat(v1511 as u32), v108);
											v1525 = and_r(v1510, v1524);
											v1526 = any(&v1525);
											if v1526 {
												'b97: {
													v1530 = { let c0: R<4> = splat64(v107 as u64); let c1: R<4> = splat64(v107 as u64); let c2: R<4> = splat64(((v1511 as i64)) as u64); i35b0eb59b3b993a1(cx, fp.wrapping_add(20480), v1525[0], v1525[1], a0[0], a0[1], a0[2], a0[3], v67[0], v67[1], v67[2], v67[3], v69[0], v69[1], v69[2], v69[3], c0[0], c0[1], c0[2], c0[3], c1[0], c1[1], c1[2], c1[3], c2[0], c2[1], c2[2], c2[3]) };
													v1532 = ceq_r(v1530, splat(4294967295u32 as u32));
													v1533 = and_r(v1525, v1532);
													v1534 = bsl_r(v1533, splat(8u32 as u32), v1512);
													v1535 = orr_r(v1513, v1533);
													v1536 = bic_r(v1525, v1535);
													v1537 = any(&v1536);
													if v1537 {
														'b103: {
															v1540 = cat_w(v1530, R([vdupq_n_u32(0); 2]));
															v1541 = fla((fp as u64).wrapping_add(13824), 4);
															v1650 = (fp as u64).wrapping_add(13824);
															v1542 = i56c506cb95f96253(cx, fp.wrapping_add(20480), v1536[0], v1536[1], a0[0], a0[1], a0[2], a0[3], v67[0], v67[1], v67[2], v67[3], v1540[0], v1540[1], v1540[2], v1540[3], v1650);
															v1543 = add_r(v439, splat(8u32 as u32));
															v1545 = add_r(v1543, splat(4u32.wrapping_mul(v1511) as u32));
															v1547 = ceq_r(v1542, splat(1u32 as u32));
															v1548 = and_r(v1536, v1547);
															v1549 = bic_r(v1536, v1547);
															v1550 = any(&v1548);
															if v1550 {
																v1559 = { let lo: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(13824)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let hi: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(13824)).wrapping_add(128) as *const u32).add(4 * r)); r += 1; } R(_o) }; { let mut _o = [Z; 4]; let mut r = 0usize; while r < 4 { _o[r] = if r < 2 { lo.0[r] } else { hi.0[r - 2] }; r += 1; } R(_o) } };
																v1560 = { let c0: R<4> = splat64(a1 as u64); ibbca0afe255ad777(cx, fp.wrapping_add(20480), v1548[0], v1548[1], c0[0], c0[1], c0[2], c0[3], a4[0], a4[1], v439[0], v439[1], v1559[0], v1559[1], v1559[2], v1559[3]) };
																v1562 = ceq_r(v1560, splat(4294967295u32 as u32));
																v1563 = and_r(v1548, v1562);
																v1564 = bsl_r(v1563, splat(6u32 as u32), v1534);
																v1565 = orr_r(v1535, v1563);
																v1566 = bic_r(v1548, v1565);
																v1567 = bsl_r(v1566, splat(2u32 as u32), v1542);
																v1570 = add_r(a4, mul_r(splat(4u32 as u32), add_r(v1560, splat(1u32 as u32))));
																v1573 = ld_u32(base_on(&v1566, 0u64.wrapping_add((a1 as u64))), ix_on(v1566, v1570), 1);
																v1574 = bsl_r(v1566, v1573, splat(0u32 as u32));
																(v1577, v1578, v1579, v1580) = (v1567, v1564, v1565, v1574);
																break 'b103;
															} else {
																(v1577, v1578, v1579, v1580) = (v1542, v1534, v1535, splat(0u32 as u32));
																break 'b103;
															}
														}
														v1582 = ceq_r(v1577, splat(6u32 as u32));
														v1583 = and_r(v1549, v1582);
														v1584 = bic_r(v1549, v1582);
														v1585 = bsl_r(v1583, splat(6u32 as u32), v1578);
														v1586 = orr_r(v1579, v1583);
														v1588 = ceq_r(v1577, splat(0u32 as u32));
														v1589 = and_r(v1584, v1588);
														v1590 = bsl_r(v1589, splat(8u32 as u32), v1585);
														v1591 = orr_r(v1586, v1589);
														v1592 = bic_r(v1536, v1591);
														v1593 = any(&v1592);
														if v1593 {
															v1597 = bsl_r(v1592, orr_r(v1514, splat(1u32.wrapping_shl(v1511 as u32) as u32)), v1514);
															v1599 = add_r(a4, mul_r(splat(4u32 as u32), v1545));
															{ let i = words2(v1599); stj_u32(v1592, v1577, |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
															v1605 = add_r(a4, mul_r(splat(4u32 as u32), add_r(v1545, splat(1u32 as u32))));
															{ let i = words2(v1605); stj_u32(v1592, v1580, |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
															v1611 = add_r(a4, mul_r(splat(4u32 as u32), add_r(v1545, splat(2u32 as u32))));
															v1613 = add64(splat64(a1 as u64), cat_w(v1611, R([vdupq_n_u32(0); 2])));
															v1614 = { let lo: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(13824)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let hi: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(13824)).wrapping_add(128) as *const u32).add(4 * r)); r += 1; } R(_o) }; { let mut _o = [Z; 4]; let mut r = 0usize; while r < 4 { _o[r] = if r < 2 { lo.0[r] } else { hi.0[r - 2] }; r += 1; } R(_o) } };
															{ let i = words2(v1611); stj_u32(v1592, (lo::<2, 4>(v1614)), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
															v1619 = add_r(a4, mul_r(splat(4u32 as u32), add_r(v1545, splat(3u32 as u32))));
															v1621 = add64(splat64(a1 as u64), cat_w(v1619, R([vdupq_n_u32(0); 2])));
															v1622 = { let lo: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(13824)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let hi: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(13824)).wrapping_add(128) as *const u32).add(4 * r)); r += 1; } R(_o) }; { let mut _o = [Z; 4]; let mut r = 0usize; while r < 4 { _o[r] = if r < 2 { lo.0[r] } else { hi.0[r - 2] }; r += 1; } R(_o) } };
															{ let i = words2(v1619); stj_u32(v1592, (lo::<2, 4>(shr64(v1622, (32u64 as u32) % 64))), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
															(v1553, v1554, v1555) = (v1591, v1590, v1597);
															break 'b97;
														} else {
															(v1553, v1554, v1555) = (v1591, v1590, v1514);
															break 'b97;
														}
													} else {
														(v1553, v1554, v1555) = (v1535, v1534, v1514);
														break 'b97;
													}
												}
												v1556 = bic_r(v1525, v1553);
												v1557 = any(&v1556);
												if v1557 {
													v1629 = v1511.wrapping_add(1u32);
													(v1510, v1511, v1512, v1513, v1514) = (v1556, v1629, v1554, v1553, v1555);
													continue 'l67;
												} else {
													(v1517, v1518, v1519) = (v1553, v1555, v1554);
													break 'b78;
												}
											} else {
												(v1517, v1518, v1519) = (v1513, v1514, v1512);
												break 'b78;
											}
										} else {
											(v1517, v1518, v1519) = (v1513, v1514, v1512);
											break 'b78;
										}
									}
									v1520 = bic_r(v1464, v1517);
									v1521 = any(&v1520);
									if v1521 {
										v1634 = add_r(a4, mul_r(splat(4u32 as u32), add_r(v439, splat(7u32 as u32))));
										stg_u32_o((0u64.wrapping_add((a1 as u64))) as *mut u8, v1634, 1, v1520, v1518);
										v1638 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(12288)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) };
										{ let i = words2(v214); stj_u32(v1520, v1638, |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
										v1640 = bsl_r(v1520, splat(0u32 as u32), v1519);
										v87 = v1640;
										break 'b4;
									} else {
										v87 = v1519;
										break 'b4;
									}
								}
							} else {
								v87 = v1463;
								break 'b4;
							}
						} else {
							v87 = v440;
							break 'b4;
						}
					}
				} else {
					v87 = v279;
					break 'b4;
				}
			}
		} else {
			v87 = splat(0u32 as u32);
			break 'b4;
		}
	}
	return v87;
}

/// `ch_view_of`, called.
pub(super) unsafe extern "C" fn i89c520f2b19b165a(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0: u64, a1_0: uint32x4_t, a1_1: uint32x4_t, a1_2: uint32x4_t, a1_3: uint32x4_t, a2_0: uint32x4_t, a2_1: uint32x4_t) -> R<2> {
	let k = R([k_0, k_1]);
	let a1 = R([a1_0, a1_1, a1_2, a1_3]);
	let a2 = R([a2_0, a2_1]);
	let mut v1: R<2>;
	let mut v6: R<2>;
	let mut v11: u32;
	let mut v17: R<2>;
	let mut v18: u32;
	let mut v19: R<2>;
	let mut v20: R<2>;
	let mut v24: u64;
	let mut v25: u32;
	let mut v27: bool;
	let mut v32: u32;
	let mut v35: R<2>;
	let mut v38: R<2>;
	let mut v39: R<2>;
	let mut v40: R<2>;
	let mut v41: bool;
	let mut v46: R<2>;
	let mut v57: R<2>;
	let mut v55: bool;
	let mut v47: R<2>;
	let mut v48: R<2>;
	let mut v49: R<2>;
	let mut v50: R<2>;
	let mut v51: R<2>;
	let mut v52: bool;
	let mut v59: R<2>;
	let mut v65: R<2>;
	let mut v63: R<2>;
	let mut v70: u32;
	let mut v66: R<2>;
	let mut v67: R<2>;
	let mut v68: R<2>;
	let mut v29: R<2>;
	v1 = k;
	v6 = R([vdupq_n_u32(0); 2]);
	v11 = 0u32;
	(v17, v18, v19, v20) = (v1, 0u32, splat(v11 as u32), v6);
	'l1: loop {
		'b4: {
			v24 = a0.wrapping_add(((320u32.wrapping_add(4u32.wrapping_mul(v18)) as u64)));
			v25 = (((base_on(&v17, (v24 as u64)) as u64)) as *const u32).read_unaligned();
			v27 = (((v25 as i64)) != (0i64 as i64));
			if v27 {
				v32 = (((base_on(&v17, (v24 as u64)) as u64)) as *const u32).read_unaligned();
				v35 = bsl_r(v17, eq64(splat64(((v32 as i64)) as u64), a1), splat(if v27 { u32::MAX } else { 0 }));
				v38 = v35;
				break 'b4;
			} else {
				v38 = splat(if v27 { u32::MAX } else { 0 });
				break 'b4;
			}
		}
		'b9: {
			v39 = v38;
			v40 = and_r(v17, v39);
			v41 = any(&v40);
			if v41 {
				'b10: {
					if ((v18 == 0u32)) {
						v57 = splat(5u32 as u32);
						break 'b10;
					} else {
						'b15: {
							v55 = (v18 == 2u32);
							if v55 {
								v65 = splat(if v55 { u32::MAX } else { 0 });
								break 'b15;
							} else {
								v63 = bsl_r(v40, splat(if ((v18 == 3u32)) { u32::MAX } else { 0 }), splat(if v55 { u32::MAX } else { 0 }));
								v65 = v63;
								break 'b15;
							}
						}
						v66 = v65;
						v67 = bic_r(v40, v66);
						v68 = bsl_r(v67, splat(3u32 as u32), splat(4u32 as u32));
						v57 = v68;
						break 'b10;
					}
				}
				v59 = bsl_r(v40, ceq_r(v57, a2), v38);
				v46 = v59;
				break 'b9;
			} else {
				v46 = v38;
				break 'b9;
			}
		}
		'b18: {
			v47 = v46;
			v48 = and_r(v17, v47);
			v49 = bsl_r(v48, splat(v18 as u32), v19);
			v50 = orr_r(v20, v48);
			v51 = bic_r(v17, v50);
			v52 = any(&v51);
			if v52 {
				v70 = v18.wrapping_add(1u32);
				if v52 {
					if ((v70 < 7u32)) {
						(v17, v18, v19, v20) = (v51, v70, v49, v50);
						continue 'l1;
					} else {
						break 'b18;
					}
				} else {
					break 'b18;
				}
			} else {
				break 'b18;
			}
		}
		v29 = bic_r(v1, v50);
		return bsl_r(v29, splat(4294967295u32 as u32), v49);
	}
}

