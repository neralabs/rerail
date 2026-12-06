//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, improper_ctypes_definitions, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use core::arch::aarch64::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::neon::w8::*;
use super::shared::*;

/// `ch_lower`, called.
#[inline(never)]
pub(super) unsafe extern "C" fn i62e12fd84acfc024(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0_0: uint32x4_t, a0_1: uint32x4_t, a0_2: uint32x4_t, a0_3: uint32x4_t, a1_0: uint32x4_t, a1_1: uint32x4_t, a1_2: uint32x4_t, a1_3: uint32x4_t, a2_0: uint32x4_t, a2_1: uint32x4_t, a3_0: uint32x4_t, a3_1: uint32x4_t, a4_0: uint32x4_t, a4_1: uint32x4_t, a5_0: uint32x4_t, a5_1: uint32x4_t, a5_2: uint32x4_t, a5_3: uint32x4_t, a6_0: uint32x4_t, a6_1: uint32x4_t, a7: bool) -> R<2> {
	let k = R([k_0, k_1]);
	let a0 = R([a0_0, a0_1, a0_2, a0_3]);
	let a1 = R([a1_0, a1_1, a1_2, a1_3]);
	let a2 = R([a2_0, a2_1]);
	let a3 = R([a3_0, a3_1]);
	let a4 = R([a4_0, a4_1]);
	let a5 = R([a5_0, a5_1, a5_2, a5_3]);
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
	let mut v74: R<2>;
	let mut v75: R<4>;
	let mut v77: R<2>;
	let mut v78: R<4>;
	let mut v80: R<2>;
	let mut v81: R<4>;
	let mut v82: R<4>;
	let mut v1647: u64;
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
	let mut v111: R<4>;
	let mut v116: R<4>;
	let mut v121: R<4>;
	let mut v122: R<2>;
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
	let mut v199: R<4>;
	let mut v200: R<2>;
	let mut v201: R<2>;
	let mut v202: R<2>;
	let mut v203: R<2>;
	let mut v209: R<4>;
	let mut v210: R<2>;
	let mut v216: R<4>;
	let mut v235: R<2>;
	let mut v236: bool;
	let mut v245: R<2>;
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
	let mut v1646: u64;
	let mut v316: R<2>;
	let mut v318: u32;
	let mut v322: R<4>;
	let mut v325: R<2>;
	let mut v326: R<2>;
	let mut v327: R<2>;
	let mut v328: bool;
	let mut v331: R<2>;
	let mut v332: R<2>;
	let mut v333: R<2>;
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
	let mut v1408: R<2>;
	let mut v1409: bool;
	let mut v375: R<2>;
	let mut v378: R<2>;
	let mut v379: R<2>;
	let mut v382: R<2>;
	let mut v394: R<4>;
	let mut v395: R<4>;
	let mut v402: R<4>;
	let mut v403: R<4>;
	let mut v458: R<2>;
	let mut v459: R<2>;
	let mut v460: R<2>;
	let mut v461: R<2>;
	let mut v462: bool;
	let mut v1459: R<2>;
	let mut v1461: R<2>;
	let mut v1462: R<2>;
	let mut v1465: R<2>;
	let mut v1466: R<2>;
	let mut v464: bool;
	let mut v467: R<2>;
	let mut v1467: R<2>;
	let mut v1468: bool;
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
	let mut v1513: R<2>;
	let mut v1514: u32;
	let mut v1515: R<2>;
	let mut v1516: R<2>;
	let mut v1517: R<2>;
	let mut v496: R<2>;
	let mut v498: R<2>;
	let mut v499: u32;
	let mut v500: R<2>;
	let mut v749: R<4>;
	let mut v1648: u64;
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
	let mut v1518: bool;
	let mut v501: bool;
	let mut v770: R<2>;
	let mut v771: R<2>;
	let mut v772: bool;
	let mut v1527: R<2>;
	let mut v1528: R<2>;
	let mut v1529: bool;
	let mut v1520: R<2>;
	let mut v1521: R<2>;
	let mut v1522: R<2>;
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
	let mut v1533: R<2>;
	let mut v1535: R<2>;
	let mut v1536: R<2>;
	let mut v1537: R<2>;
	let mut v1538: R<2>;
	let mut v1539: R<2>;
	let mut v1540: bool;
	let mut v1523: R<2>;
	let mut v1524: bool;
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
	let mut v1649: u64;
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
	let mut v1543: R<4>;
	let mut v1544: R<4>;
	let mut v1653: u64;
	let mut v1545: R<2>;
	let mut v1546: R<2>;
	let mut v1548: R<2>;
	let mut v1550: R<2>;
	let mut v1551: R<2>;
	let mut v1552: R<2>;
	let mut v1553: bool;
	let mut v1556: R<2>;
	let mut v1557: R<2>;
	let mut v1558: R<2>;
	let mut v1641: R<2>;
	let mut v1643: R<2>;
	let mut v525: R<2>;
	let mut v526: R<2>;
	let mut v527: R<2>;
	let mut v530: R<2>;
	let mut v543: bool;
	let mut v815: R<2>;
	let mut v816: R<2>;
	let mut v817: bool;
	let mut v1405: u32;
	let mut v1562: R<4>;
	let mut v1563: R<2>;
	let mut v1565: R<2>;
	let mut v1566: R<2>;
	let mut v1567: R<2>;
	let mut v1568: R<2>;
	let mut v1569: R<2>;
	let mut v1570: R<2>;
	let mut v1576: R<2>;
	let mut v1577: R<2>;
	let mut v1580: R<2>;
	let mut v1581: R<2>;
	let mut v1582: R<2>;
	let mut v1583: R<2>;
	let mut v1559: R<2>;
	let mut v1560: bool;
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
	let mut v1585: R<2>;
	let mut v1586: R<2>;
	let mut v1587: R<2>;
	let mut v1588: R<2>;
	let mut v1589: R<2>;
	let mut v1591: R<2>;
	let mut v1592: R<2>;
	let mut v1593: R<2>;
	let mut v1594: R<2>;
	let mut v1595: R<2>;
	let mut v1596: bool;
	let mut v1632: u32;
	let mut v537: u32;
	let mut v553: u64;
	let mut v556: R<2>;
	let mut v557: R<2>;
	let mut v558: R<2>;
	let mut v559: bool;
	let mut v595: bool;
	let mut v822: R<2>;
	let mut v825: R<2>;
	let mut v1600: R<2>;
	let mut v1616: R<4>;
	let mut v1617: R<4>;
	let mut v1624: R<4>;
	let mut v1625: R<4>;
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
	let mut v1650: u64;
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
	let mut v1004: R<2>;
	let mut v1005: R<2>;
	let mut v1006: R<2>;
	let mut v1009: R<2>;
	let mut v1010: R<2>;
	let mut v1011: R<2>;
	let mut v1012: R<2>;
	let mut v1013: R<2>;
	let mut v1014: R<2>;
	let mut v1015: R<2>;
	let mut v1017: R<2>;
	let mut v1019: R<2>;
	let mut v1020: R<2>;
	let mut v1022: R<2>;
	let mut v1023: R<2>;
	let mut v1024: bool;
	let mut v1027: R<2>;
	let mut v1028: R<2>;
	let mut v1029: R<2>;
	let mut v1030: R<2>;
	let mut v1031: R<2>;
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
	let mut v1036: R<2>;
	let mut v1039: R<2>;
	let mut v1040: R<2>;
	let mut v1041: R<2>;
	let mut v1042: bool;
	let mut v1032: R<2>;
	let mut v1033: R<2>;
	let mut v1034: bool;
	let mut v698: R<2>;
	let mut v699: R<2>;
	let mut v700: R<4>;
	let mut v703: R<4>;
	let mut v970: R<2>;
	let mut v971: R<2>;
	let mut v972: bool;
	let mut v1045: R<2>;
	let mut v1046: R<2>;
	let mut v1047: bool;
	let mut v1050: R<2>;
	let mut v1080: R<2>;
	let mut v1083: R<2>;
	let mut v1084: R<2>;
	let mut v1085: bool;
	let mut v704: R<4>;
	let mut v709: R<2>;
	let mut v711: R<2>;
	let mut v713: R<2>;
	let mut v715: R<2>;
	let mut v716: R<2>;
	let mut v717: R<2>;
	let mut v718: bool;
	let mut v978: R<4>;
	let mut v979: R<2>;
	let mut v981: R<2>;
	let mut v982: R<2>;
	let mut v983: R<2>;
	let mut v984: bool;
	let mut v1064: R<2>;
	let mut v1065: R<2>;
	let mut v1066: R<2>;
	let mut v1067: bool;
	let mut v1070: R<2>;
	let mut v1053: R<2>;
	let mut v1054: R<2>;
	let mut v1055: R<2>;
	let mut v1056: R<2>;
	let mut v1059: R<2>;
	let mut v1060: R<2>;
	let mut v1062: R<2>;
	let mut v1089: R<2>;
	let mut v1090: R<2>;
	let mut v1091: bool;
	let mut v1094: R<2>;
	let mut v1095: R<2>;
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
	let mut v987: R<2>;
	let mut v990: R<2>;
	let mut v993: R<2>;
	let mut v1073: R<2>;
	let mut v1074: R<2>;
	let mut v1077: R<2>;
	let mut v1071: R<2>;
	let mut v1147: R<2>;
	let mut v1148: R<2>;
	let mut v1150: R<2>;
	let mut v1151: R<2>;
	let mut v1153: R<2>;
	let mut v1154: R<2>;
	let mut v1158: R<2>;
	let mut v1161: R<2>;
	let mut v1105: R<4>;
	let mut v1118: R<4>;
	let mut v1120: R<2>;
	let mut v1128: R<4>;
	let mut v1129: R<4>;
	let mut v1136: R<4>;
	let mut v1260: R<2>;
	let mut v1261: u32;
	let mut v1262: R<2>;
	let mut v739: R<2>;
	let mut v740: R<2>;
	let mut v743: R<2>;
	let mut v733: R<2>;
	let mut v734: R<2>;
	let mut v735: R<2>;
	let mut v736: R<2>;
	let mut v737: bool;
	let mut v994: R<2>;
	let mut v995: R<2>;
	let mut v996: R<2>;
	let mut v997: R<2>;
	let mut v998: bool;
	let mut v1078: R<2>;
	let mut v1163: R<2>;
	let mut v1164: R<2>;
	let mut v1165: bool;
	let mut v1263: bool;
	let mut v744: R<2>;
	let mut v746: u32;
	let mut v1000: u32;
	let mut v1167: R<4>;
	let mut v1169: R<2>;
	let mut v1170: R<2>;
	let mut v1171: R<2>;
	let mut v1172: R<2>;
	let mut v1173: bool;
	let mut v1176: R<2>;
	let mut v1282: R<2>;
	let mut v1283: R<2>;
	let mut v1284: bool;
	let mut v1265: R<2>;
	let mut v1183: R<4>;
	let mut v1184: R<4>;
	let mut v1651: u64;
	let mut v1185: R<2>;
	let mut v1187: R<2>;
	let mut v1190: R<2>;
	let mut v1178: R<2>;
	let mut v1179: R<2>;
	let mut v1180: R<2>;
	let mut v1181: bool;
	let mut v1287: R<4>;
	let mut v1289: R<2>;
	let mut v1290: R<4>;
	let mut v1291: R<4>;
	let mut v1652: u64;
	let mut v1292: R<2>;
	let mut v1293: R<2>;
	let mut v1295: R<2>;
	let mut v1299: R<4>;
	let mut v1302: R<2>;
	let mut v1303: R<2>;
	let mut v1304: bool;
	let mut v1275: R<2>;
	let mut v1277: R<2>;
	let mut v1278: R<2>;
	let mut v1279: R<2>;
	let mut v1191: R<2>;
	let mut v1192: R<2>;
	let mut v1193: bool;
	let mut v1242: R<2>;
	let mut v1245: R<2>;
	let mut v1307: R<4>;
	let mut v1308: R<2>;
	let mut v1309: R<2>;
	let mut v1312: R<2>;
	let mut v1313: R<2>;
	let mut v1314: R<2>;
	let mut v1315: R<2>;
	let mut v1320: R<4>;
	let mut v1321: R<2>;
	let mut v1322: R<2>;
	let mut v1323: bool;
	let mut v1326: R<2>;
	let mut v1327: R<2>;
	let mut v1195: R<4>;
	let mut v1196: R<4>;
	let mut v1197: R<2>;
	let mut v1199: R<2>;
	let mut v1200: R<2>;
	let mut v1201: bool;
	let mut v1250: R<2>;
	let mut v1251: R<2>;
	let mut v1252: R<2>;
	let mut v1253: R<2>;
	let mut v1254: R<2>;
	let mut v1255: R<2>;
	let mut v1256: R<2>;
	let mut v1366: R<2>;
	let mut v1367: R<2>;
	let mut v1368: R<2>;
	let mut v1369: R<2>;
	let mut v1370: R<2>;
	let mut v1371: R<2>;
	let mut v1372: bool;
	let mut v1328: R<2>;
	let mut v1330: R<2>;
	let mut v1333: R<2>;
	let mut v1334: R<2>;
	let mut v1337: R<2>;
	let mut v1349: R<4>;
	let mut v1350: R<4>;
	let mut v1357: R<4>;
	let mut v1358: R<4>;
	let mut v1363: R<2>;
	let mut v1364: bool;
	let mut v1209: R<2>;
	let mut v1211: R<2>;
	let mut v1212: R<2>;
	let mut v1213: R<2>;
	let mut v1214: R<2>;
	let mut v1215: bool;
	let mut v1376: R<2>;
	let mut v1379: R<2>;
	let mut v1380: R<2>;
	let mut v1381: R<2>;
	let mut v1382: bool;
	let mut v1402: u32;
	let mut v1219: R<2>;
	let mut v1221: R<2>;
	let mut v1222: R<2>;
	let mut v1224: R<2>;
	let mut v1225: R<2>;
	let mut v1227: R<2>;
	let mut v1228: R<2>;
	let mut v1233: R<2>;
	let mut v1236: R<2>;
	let mut v1385: R<2>;
	let mut v1388: R<2>;
	let mut v1237: R<2>;
	let mut v1238: R<2>;
	let mut v1239: R<2>;
	let mut v1389: bool;
	let mut v1392: R<2>;
	let mut v1393: R<2>;
	let mut v1396: R<2>;
	let mut v1399: R<2>;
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
			v72 = ifb23adde0b70449f(cx, fp.wrapping_add(20480), v62[0], v62[1], a0[0], a0[1], a0[2], a0[3], a1[0], a1[1], a1[2], a1[3], v67[0], v67[1], v67[2], v67[3], v69[0], v69[1], v69[2], v69[3]);
			v74 = lda_u32(add64(a1, splat64(436u64 as u64)), v62);
			v75 = cat_w(v74, R([vdupq_n_u32(0); 2]));
			v77 = lda_u32(add64(a1, splat64(432u64 as u64)), v62);
			v78 = cat_w(v77, R([vdupq_n_u32(0); 2]));
			v80 = lda_u32(add64(a1, splat64(440u64 as u64)), v62);
			v81 = cat_w(v80, R([vdupq_n_u32(0); 2]));
			v82 = fla((fp as u64).wrapping_add(12288), 4);
			v1647 = (fp as u64).wrapping_add(12288);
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
							v158 = i7ad3ab7ecd0cf583(cx, fp.wrapping_add(20480), v138[0], v138[1], a1[0], a1[1], a1[2], a1[3], v154[0], v154[1], v154[2], v154[3], v157[0], v157[1], v157[2], v157[3]);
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
					v111 = add64(a1, cat_w(add_r(a4, splat(0u32 as u32)), R([vdupq_n_u32(0); 2])));
					sta_u32_o(v111, v62, (lo::<2, 4>(v67)));
					v116 = add64(a1, cat_w(add_r(a4, splat(4u32 as u32)), R([vdupq_n_u32(0); 2])));
					sta_u32_o(v116, v62, (lo::<2, 4>(v69)));
					v121 = add64(a1, cat_w(add_r(a4, splat(8u32 as u32)), R([vdupq_n_u32(0); 2])));
					v122 = lo::<2, 4>(v71);
					sta_u32_o(v121, v62, v122);
					v126 = add64(a1, cat_w(add_r(a4, splat(12u32 as u32)), R([vdupq_n_u32(0); 2])));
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
					sta_u32_o(v126, v62, v191);
					sta_u32_o(add64(a1, cat_w(add_r(a4, splat(16u32 as u32)), R([vdupq_n_u32(0); 2]))), v62, v100);
					v199 = add64(a1, cat_w(add_r(a4, splat(20u32 as u32)), R([vdupq_n_u32(0); 2])));
					v200 = v72;
					v201 = bic_r(v62, v200);
					v202 = v106;
					v203 = bic_r(v201, v202);
					sta_u32_o(v199, v62, bsl_r(v201, bsl_r(v203, splat(1u32 as u32), splat(2u32 as u32)), splat(0u32 as u32)));
					v209 = add64(a1, cat_w(add_r(a4, splat(24u32 as u32)), R([vdupq_n_u32(0); 2])));
					v210 = bic_r(v62, v202);
					sta_u32_o(v209, v62, add_r(v101, bsl_r(v210, splat(0u32 as u32), splat(1u32 as u32))));
					v216 = add64(a1, cat_w(add_r(a4, splat(28u32 as u32)), R([vdupq_n_u32(0); 2])));
					sta_u32(v216, v62, splat(0u32 as u32));
					sta_u32_o(add64(a1, cat_w(add_r(a4, splat(32u32 as u32)), R([vdupq_n_u32(0); 2]))), v62, v108);
					sta_u32_o(add64(a1, cat_w(add_r(a4, splat(36u32 as u32)), R([vdupq_n_u32(0); 2]))), v62, a2);
					sta_u32_o(add64(a1, cat_w(add_r(a4, splat(40u32 as u32)), R([vdupq_n_u32(0); 2]))), v62, a3);
					sta_u32_o(add64(a1, cat_w(add_r(a4, splat(44u32 as u32)), R([vdupq_n_u32(0); 2]))), v62, splat(0u32 as u32));
					{ let v = splat(0u32 as u32); { let o: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(12288)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let w: R<2> = bsl_r(v62, v, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(12288)).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } }
					v235 = and_r(v62, v202);
					v236 = any(&v235);
					if v236 {
						sta_u32_o(add64(a1, cat_w(add_r(a4, splat(48u32 as u32)), R([vdupq_n_u32(0); 2]))), v235, splat(7u32 as u32));
						sta_u32_o(add64(a1, cat_w(add_r(a4, splat(52u32 as u32)), R([vdupq_n_u32(0); 2]))), v235, v122);
						sta_u32_o(add64(a1, cat_w(add_r(a4, splat(56u32 as u32)), R([vdupq_n_u32(0); 2]))), v235, v108);
						sta_u32_o(add64(a1, cat_w(add_r(a4, splat(60u32 as u32)), R([vdupq_n_u32(0); 2]))), v235, splat(511u32 as u32));
						sta_u32_o(add64(a1, cat_w(add_r(a4, splat(64u32 as u32)), R([vdupq_n_u32(0); 2]))), v235, splat(4294967295u32 as u32));
						sta_u32_o(add64(a1, cat_w(add_r(a4, splat(68u32 as u32)), R([vdupq_n_u32(0); 2]))), v235, splat(4294967295u32 as u32));
						sta_u32_o(add64(a1, cat_w(add_r(a4, splat(72u32 as u32)), R([vdupq_n_u32(0); 2]))), v235, splat(0u32 as u32));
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
													v1646 = (fp as u64).wrapping_add(13824);
													v316 = i56c506cb95f96253(cx, fp.wrapping_add(20480), v310[0], v310[1], a0[0], a0[1], a0[2], a0[3], v67[0], v67[1], v67[2], v67[3], v314[0], v314[1], v314[2], v314[3], v1646);
													v318 = 20u32.wrapping_add(4u32.wrapping_mul(v285));
													v322 = add64(a1, cat_w(add_r(a4, splat(4u32.wrapping_mul(v318) as u32)), R([vdupq_n_u32(0); 2])));
													sta_u32(v322, v310, splat(0u32 as u32));
													v325 = ceq_r(v316, splat(1u32 as u32));
													v326 = and_r(v310, v325);
													v327 = bic_r(v310, v325);
													v328 = any(&v326);
													if v328 {
														v337 = { let lo: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(13824)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let hi: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(13824)).wrapping_add(128) as *const u32).add(4 * r)); r += 1; } R(_o) }; { let mut _o = [Z; 4]; let mut r = 0usize; while r < 4 { _o[r] = if r < 2 { lo.0[r] } else { hi.0[r - 2] }; r += 1; } R(_o) } };
														v338 = { let c0: R<2> = splat(v318 as u32); ibbca0afe255ad777(cx, fp.wrapping_add(20480), v326[0], v326[1], a1[0], a1[1], a1[2], a1[3], a4[0], a4[1], c0[0], c0[1], v337[0], v337[1], v337[2], v337[3]) };
														v340 = cne_r(v338, splat(4294967295u32 as u32));
														v341 = and_r(v326, v340);
														v342 = bic_r(v326, v340);
														v343 = bsl_r(v341, splat(3u32 as u32), v316);
														v349 = lda_u32(add64(a1, cat_w(add_r(a4, mul_r(splat(4u32 as u32), add_r(v338, splat(1u32 as u32)))), R([vdupq_n_u32(0); 2]))), v341);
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
													sta_u32(v322, v367, v354);
													sta_u32(add64(a1, cat_w(add_r(a4, splat(4u32.wrapping_mul(v318.wrapping_add(1u32)) as u32)), R([vdupq_n_u32(0); 2]))), v367, v355);
													v394 = add64(a1, cat_w(add_r(a4, splat(4u32.wrapping_mul(v318.wrapping_add(2u32)) as u32)), R([vdupq_n_u32(0); 2])));
													v395 = { let lo: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(13824)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let hi: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(13824)).wrapping_add(128) as *const u32).add(4 * r)); r += 1; } R(_o) }; { let mut _o = [Z; 4]; let mut r = 0usize; while r < 4 { _o[r] = if r < 2 { lo.0[r] } else { hi.0[r - 2] }; r += 1; } R(_o) } };
													sta_u32(v394, v367, (lo::<2, 4>(v395)));
													v402 = add64(a1, cat_w(add_r(a4, splat(4u32.wrapping_mul(v318.wrapping_add(3u32)) as u32)), R([vdupq_n_u32(0); 2])));
													v403 = { let lo: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(13824)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let hi: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(13824)).wrapping_add(128) as *const u32).add(4 * r)); r += 1; } R(_o) }; { let mut _o = [Z; 4]; let mut r = 0usize; while r < 4 { _o[r] = if r < 2 { lo.0[r] } else { hi.0[r - 2] }; r += 1; } R(_o) } };
													sta_u32(v402, v367, (lo::<2, 4>(shr64(v403, (32u64 as u32) % 64))));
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
								sta_u32_o(add64(a1, cat_w(add_r(a4, splat(76u32 as u32)), R([vdupq_n_u32(0); 2]))), v294, v292);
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
																	v526 = ic9f934f23f45b23c(cx, fp.wrapping_add(20480), v521[0], v521[1], a0[0], a0[1], a0[2], a0[3], a1[0], a1[1], a1[2], a1[3], a4[0], a4[1], v430[0], v430[1], v67[0], v67[1], v67[2], v67[3], v69[0], v69[1], v69[2], v69[3], v525[0], v525[1], v72[0], v72[1], v106[0], v106[1], v71[0], v71[1], v71[2], v71[3]);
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
																			v568 = i100af9510197eee0(cx, fp.wrapping_add(29696), v558[0], v558[1], a1[0], a1[1], a1[2], a1[3], v565[0], v565[1], v565[2], v565[3], v567[0], v567[1], v567[2], v567[3]);
																			v569 = ceq_r(v568, splat(0u32 as u32));
																			v570 = v569;
																			v571 = bic_r(v558, v570);
																			v572 = any(&v571);
																			if v572 {
																				v582 = i1027fd3ce1ab2e5e(cx, fp.wrapping_add(29696), v571[0], v571[1], a0[0], a0[1], a0[2], a0[3], a1[0], a1[1], a1[2], a1[3], a4[0], a4[1], v430[0], v430[1], v67[0], v67[1], v67[2], v67[3], v69[0], v69[1], v69[2], v69[3], v562[0], v562[1]);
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
																v632 = ne64(v631, v75);
																v634 = and_r(v632, ne64(v631, v78));
																v636 = and_r(v634, ne64(v631, v81));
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
																		v647 = i100af9510197eee0(cx, fp.wrapping_add(29696), v638[0], v638[1], a1[0], a1[1], a1[2], a1[3], v644[0], v644[1], v644[2], v644[3], v646[0], v646[1], v646[2], v646[3]);
																		v648 = ceq_r(v647, splat(0u32 as u32));
																		v649 = v648;
																		v650 = bic_r(v638, v649);
																		v651 = any(&v650);
																		if v651 {
																			v659 = i1027fd3ce1ab2e5e(cx, fp.wrapping_add(29696), v650[0], v650[1], a0[0], a0[1], a0[2], a0[3], a1[0], a1[1], a1[2], a1[3], a4[0], a4[1], v430[0], v430[1], v67[0], v67[1], v67[2], v67[3], v69[0], v69[1], v69[2], v69[3], v642[0], v642[1]);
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
																				v689 = lda_u8(add64(a5, cat_w(add_r(a6, splat(v670 as u32)), R([vdupq_n_u32(0); 2]))), v683);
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
																				v704 = bsl_w(v694, v75, v703);
																				v709 = and_r(v691, eq64(and_r(shrv64(v429, and_r(lo::<2, 4>(cat_w(v689, R([vdupq_n_u32(0); 2]))), splat(63))), splat64(1u64 as u64)), splat64(0u64 as u64)));
																				v711 = and_r(v709, ne64(v704, v75));
																				v713 = and_r(v711, ne64(v704, v78));
																				v715 = and_r(v713, ne64(v704, v81));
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
																						v725 = i100af9510197eee0(cx, fp.wrapping_add(29696), v717[0], v717[1], a1[0], a1[1], a1[2], a1[3], v722[0], v722[1], v722[2], v722[3], v724[0], v724[1], v724[2], v724[3]);
																						v726 = ceq_r(v725, splat(0u32 as u32));
																						v727 = v726;
																						v728 = bic_r(v717, v727);
																						v729 = any(&v728);
																						if v729 {
																							v739 = i1027fd3ce1ab2e5e(cx, fp.wrapping_add(29696), v728[0], v728[1], a0[0], a0[1], a0[2], a0[3], a1[0], a1[1], a1[2], a1[3], a4[0], a4[1], v430[0], v430[1], v67[0], v67[1], v67[2], v67[3], v69[0], v69[1], v69[2], v69[3], v720[0], v720[1]);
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
										v487 = eq64(v481, v81);
										v488 = and_r(v446, v487);
										v489 = any(&v488);
										if v489 {
											v749 = fla((fp as u64).wrapping_add(15104), 4);
											v1648 = (fp as u64).wrapping_add(15104);
											{ let v = v430; { let o: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(15104)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let w: R<2> = bsl_r(v488, v, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(15104)).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } }
											v751 = fla((fp as u64).wrapping_add(15360), 4);
											v752 = ief082f963c1d4097(cx, fp.wrapping_add(20480), v488[0], v488[1], a0[0], a0[1], a0[2], a0[3], a1[0], a1[1], a1[2], a1[3], a4[0], a4[1], v430[0], v430[1], v67[0], v67[1], v67[2], v67[3], v69[0], v69[1], v69[2], v69[3], v472[0], v472[1], v1647, v1648);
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
												v775 = i100af9510197eee0(cx, fp.wrapping_add(20480), v771[0], v771[1], a1[0], a1[1], a1[2], a1[3], v481[0], v481[1], v481[2], v481[3], v483[0], v483[1], v483[2], v483[3]);
												{ let v = v775; { let o: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(15104)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let w: R<2> = bsl_r(v771, v, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(15104)).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } }
												v777 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(15104)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) };
												v779 = cne_r(v777, splat(0u32 as u32));
												v780 = and_r(v771, v779);
												v781 = any(&v780);
												if v781 {
													v793 = fla((fp as u64).wrapping_add(15360), 4);
													v1649 = (fp as u64).wrapping_add(15360);
													{ let v = v768; { let o: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(15360)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let w: R<2> = bsl_r(v780, v, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(15360)).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } }
													v795 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(15104)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) };
													v796 = ceq_r(v795, splat(2u32 as u32));
													v798 = { let c0: R<2> = eq64(v481, v78); i3d03bf507f04e7d0(cx, fp.wrapping_add(20480), v780[0], v780[1], a0[0], a0[1], a0[2], a0[3], a1[0], a1[1], a1[2], a1[3], a4[0], a4[1], v768[0], v768[1], v67[0], v67[1], v67[2], v67[3], v69[0], v69[1], v69[2], v69[3], v472[0], v472[1], v796[0], v796[1], c0[0], c0[1], v1647, v1649) };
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
												v827 = eq64(v481, v75);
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
																		v1650 = (fp as u64).wrapping_add(16896);
																		v877 = i56c506cb95f96253(cx, fp.wrapping_add(20480), v871[0], v871[1], a0[0], a0[1], a0[2], a0[3], v67[0], v67[1], v67[2], v67[3], v875[0], v875[1], v875[2], v875[3], v1650);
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
																					v901 = ibbca0afe255ad777(cx, fp.wrapping_add(20480), v896[0], v896[1], a1[0], a1[1], a1[2], a1[3], a4[0], a4[1], v813[0], v813[1], v900[0], v900[1], v900[2], v900[3]);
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
																v923 = i6e568d29ed083069(cx, fp.wrapping_add(20480), v919[0], v919[1], a1[0], a1[1], a1[2], a1[3], v483[0], v483[1], v483[2], v483[3], v485[0], v485[1]);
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
																					v978 = add64(a1, splat64(((320u32.wrapping_add(4u32.wrapping_mul(7u32.wrapping_add(v939))) as u64)) as u64));
																					v979 = lda_u32(v978, v971);
																					v981 = ne64(cat_w(v979, R([vdupq_n_u32(0); 2])), splat64((0i64 as i64) as u64));
																					v982 = v981;
																					v983 = and_r(v971, v982);
																					v984 = any(&v983);
																					if v984 {
																						v987 = lda_u32(v978, v983);
																						v990 = bsl_r(v983, eq64(cat_w(v987, R([vdupq_n_u32(0); 2])), v483), v981);
																						v993 = v990;
																						break 'b212;
																					} else {
																						v993 = v981;
																						break 'b212;
																					}
																				}
																				v994 = v993;
																				v995 = and_r(v971, v994);
																				v996 = bsl_r(v995, splat(v939 as u32), v940);
																				v997 = bic_r(v971, v849);
																				v998 = any(&v997);
																				if v998 {
																					v1000 = v939.wrapping_add(1u32);
																					(v938, v939, v940) = (v997, v1000, v996);
																					continue 'l169;
																				} else {
																					v943 = v996;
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
																v1004 = eq64(v481, v78);
																v1005 = and_r(v919, v1004);
																v1006 = bic_r(v919, v1004);
																v1009 = and_r(ceq_r(v825, R([vdupq_n_u32(0); 2])), v851);
																v1010 = and_r(v1005, v1009);
																v1011 = bsl_r(v1010, splat(4u32 as u32), v933);
																v1012 = orr_r(v934, v1010);
																v1013 = bic_r(v1005, v811);
																v1014 = bic_r(v1013, v1012);
																v1015 = bic_r(v1014, v831);
																v1017 = bsl_r(v1014, bsl_r(v1015, splat(4u32 as u32), splat(1u32 as u32)), v935);
																v1019 = ceq_r(v927, splat(4294967295u32 as u32));
																v1020 = bic_r(v1014, v1019);
																v1022 = bsl_r(v1014, bsl_r(v1020, v927, splat(255u32 as u32)), v936);
																v1023 = bsl_r(v1014, splat(1u32 as u32), splat(0u32 as u32));
																v1024 = any(&v1006);
																if v1024 {
																	'b196: {
																		v1036 = and_r(v852, v103);
																		v1039 = orr_r(v851, and_r(v1036, ceq_r(v106, R([vdupq_n_u32(0); 2]))));
																		v1040 = v1039;
																		v1041 = bic_r(v1006, v1040);
																		v1042 = any(&v1041);
																		if v1042 {
																			'b205: {
																				v1045 = v103;
																				v1046 = and_r(v1041, v1045);
																				v1047 = any(&v1046);
																				if v1047 {
																					'b213: {
																						v1064 = eq64(v483, v71);
																						v1065 = v1064;
																						v1066 = bic_r(v1046, v1065);
																						v1067 = any(&v1066);
																						if v1067 {
																							v1073 = i24366c197c8ec665(cx, fp.wrapping_add(20480), v1066[0], v1066[1], a0[0], a0[1], a0[2], a0[3], v483[0], v483[1], v483[2], v483[3]);
																							v1074 = bsl_r(v1066, v1073, v1064);
																							v1077 = v1074;
																							break 'b213;
																						} else {
																							v1077 = v1064;
																							break 'b213;
																						}
																					}
																					v1078 = bsl_r(v1046, v1077, v103);
																					v1070 = v1078;
																					break 'b205;
																				} else {
																					v1070 = v103;
																					break 'b205;
																				}
																			}
																			v1071 = bsl_r(v1041, v1070, v1039);
																			v1050 = v1071;
																			break 'b196;
																		} else {
																			v1050 = v1039;
																			break 'b196;
																		}
																	}
																	v1053 = orr_r(v825, and_r(v1050, v435));
																	v1054 = bic_r(v1006, v1053);
																	v1055 = v1050;
																	v1056 = bic_r(v1054, v1055);
																	v1059 = bsl_r(v1006, bsl_r(v1054, bsl_r(v1056, splat(3u32 as u32), splat(2u32 as u32)), splat(1u32 as u32)), v1017);
																	v1060 = bic_r(v1006, v1019);
																	v1062 = bsl_r(v1006, bsl_r(v1060, v927, splat(255u32 as u32)), v1022);
																	(v1027, v1028, v1029, v1030, v1031) = (v1012, v1059, v1062, v1023, v1011);
																	break 'b183;
																} else {
																	(v1027, v1028, v1029, v1030, v1031) = (v1012, v1017, v1022, v1023, v1011);
																	break 'b183;
																}
															} else {
																(v1027, v1028, v1029, v1030, v1031) = (v934, v935, v936, splat(0u32 as u32), v933);
																break 'b183;
															}
														}
														v1032 = bic_r(v854, v811);
														v1033 = bic_r(v1032, v1027);
														v1034 = any(&v1033);
														if v1034 {
															'b208: {
																v1080 = ceq_r(v1028, splat(1u32 as u32));
																v1083 = orr_r(v1080, ceq_r(v1028, splat(2u32 as u32)));
																v1084 = and_r(v1033, v1083);
																v1085 = any(&v1084);
																if v1085 {
																	'b214: {
																		v1089 = ceq_r(v927, splat(4294967295u32 as u32));
																		v1090 = bic_r(v1084, v1089);
																		v1091 = any(&v1090);
																		if v1091 {
																			v1147 = ceq_r(v927, splat(2u32 as u32));
																			v1148 = bic_r(v1090, v1147);
																			v1150 = ceq_r(v927, splat(3u32 as u32));
																			v1151 = bic_r(v1148, v1150);
																			v1153 = ceq_r(v927, splat(6u32 as u32));
																			v1154 = bic_r(v1151, v1153);
																			v1158 = bsl_r(v1090, bsl_r(v1148, bsl_r(v1151, bsl_r(v1154, splat(1u32 as u32), splat(4294967295u32 as u32)), splat(2u32 as u32)), splat(3u32 as u32)), splat(4294967295u32 as u32));
																			v1161 = v1158;
																			break 'b214;
																		} else {
																			v1161 = splat(4294967295u32 as u32);
																			break 'b214;
																		}
																	}
																	'b227: {
																		v1163 = cne_r(v1161, splat(4294967295u32 as u32));
																		v1164 = and_r(v1084, v1163);
																		v1165 = any(&v1164);
																		if v1165 {
																			'b231: {
																				v1167 = { let lo: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(13824)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let hi: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(13824)).wrapping_add(128) as *const u32).add(4 * r)); r += 1; } R(_o) }; { let mut _o = [Z; 4]; let mut r = 0usize; while r < 4 { _o[r] = if r < 2 { lo.0[r] } else { hi.0[r - 2] }; r += 1; } R(_o) } };
																				v1169 = { let c0: R<4> = cat_w(v1161, R([vdupq_n_u32(0); 2])); i35b0eb59b3b993a1(cx, fp.wrapping_add(20480), v1164[0], v1164[1], a0[0], a0[1], a0[2], a0[3], v67[0], v67[1], v67[2], v67[3], v69[0], v69[1], v69[2], v69[3], v1167[0], v1167[1], v1167[2], v1167[3], v479[0], v479[1], v479[2], v479[3], c0[0], c0[1], c0[2], c0[3]) };
																				v1170 = cne_r(v1169, splat(4294967295u32 as u32));
																				v1171 = v1170;
																				v1172 = and_r(v1164, v1171);
																				v1173 = any(&v1172);
																				if v1173 {
																					v1183 = cat_w(v1169, R([vdupq_n_u32(0); 2]));
																					v1184 = fla((fp as u64).wrapping_add(18688), 4);
																					v1651 = (fp as u64).wrapping_add(18688);
																					v1185 = i56c506cb95f96253(cx, fp.wrapping_add(20480), v1172[0], v1172[1], a0[0], a0[1], a0[2], a0[3], v67[0], v67[1], v67[2], v67[3], v1183[0], v1183[1], v1183[2], v1183[3], v1651);
																					v1187 = bsl_r(v1172, ceq_r(v1185, splat(1u32 as u32)), v1170);
																					v1190 = v1187;
																					break 'b231;
																				} else {
																					v1190 = v1170;
																					break 'b231;
																				}
																			}
																			v1191 = v1190;
																			v1192 = and_r(v1164, v1191);
																			v1193 = any(&v1192);
																			if v1193 {
																				v1195 = fla((fp as u64).wrapping_add(18688), 4);
																				v1196 = { let lo: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(18688)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let hi: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(18688)).wrapping_add(128) as *const u32).add(4 * r)); r += 1; } R(_o) }; { let mut _o = [Z; 4]; let mut r = 0usize; while r < 4 { _o[r] = if r < 2 { lo.0[r] } else { hi.0[r - 2] }; r += 1; } R(_o) } };
																				v1197 = ibbca0afe255ad777(cx, fp.wrapping_add(20480), v1192[0], v1192[1], a1[0], a1[1], a1[2], a1[3], a4[0], a4[1], v813[0], v813[1], v1196[0], v1196[1], v1196[2], v1196[3]);
																				v1199 = cne_r(v1197, splat(4294967295u32 as u32));
																				v1200 = and_r(v1192, v1199);
																				v1201 = any(&v1200);
																				if v1201 {
																					'b252: {
																						v1209 = lda_u32(add64(a1, cat_w(add_r(a4, mul_r(splat(4u32 as u32), add_r(v1197, splat(1u32 as u32)))), R([vdupq_n_u32(0); 2]))), v1200);
																						v1211 = and_r(({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(v1209.0[r], vdupq_n_s32(-(((8u32 as u32) % 32) as i32))); r += 1; } R(_o) }), splat(255u32 as u32));
																						v1212 = clt_r(v1211, splat(6u32 as u32));
																						v1213 = v1212;
																						v1214 = and_r(v1200, v1213);
																						v1215 = any(&v1214);
																						if v1215 {
																							v1219 = and_r(({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(v1209.0[r], vdupq_n_s32(-(((16u32 as u32) % 32) as i32))); r += 1; } R(_o) }), splat(255u32 as u32));
																							v1221 = ceq_r(v1211, splat(2u32 as u32));
																							v1222 = bic_r(v1214, v1221);
																							v1224 = ceq_r(v1211, splat(3u32 as u32));
																							v1225 = bic_r(v1222, v1224);
																							v1227 = ceq_r(v1211, splat(6u32 as u32));
																							v1228 = bic_r(v1225, v1227);
																							v1233 = bsl_r(v1214, ceq_r(v1219, bsl_r(v1222, bsl_r(v1225, bsl_r(v1228, splat(1u32 as u32), splat(4294967295u32 as u32)), splat(2u32 as u32)), splat(3u32 as u32))), v1212);
																							v1236 = v1233;
																							break 'b252;
																						} else {
																							v1236 = v1212;
																							break 'b252;
																						}
																					}
																					v1237 = v1236;
																					v1238 = and_r(v1200, v1237);
																					v1239 = bsl_r(v1238, v1209, splat(4294967295u32 as u32));
																					v1176 = v1239;
																					break 'b227;
																				} else {
																					v1176 = splat(4294967295u32 as u32);
																					break 'b227;
																				}
																			} else {
																				v1176 = splat(4294967295u32 as u32);
																				break 'b227;
																			}
																		} else {
																			v1176 = splat(4294967295u32 as u32);
																			break 'b227;
																		}
																	}
																	'b238: {
																		v1178 = cne_r(v1176, splat(4294967295u32 as u32));
																		v1179 = and_r(v1084, v1178);
																		v1180 = bic_r(v1084, v1178);
																		v1181 = any(&v1179);
																		if v1181 {
																			v1242 = bsl_r(v1179, and_r(v1176, splat(255u32 as u32)), splat(255u32 as u32));
																			v1245 = v1242;
																			break 'b238;
																		} else {
																			v1245 = splat(255u32 as u32);
																			break 'b238;
																		}
																	}
																	v1250 = orr_r(ceq_r(and_r(v72, ceq_r(v927, splat(6u32 as u32))), R([vdupq_n_u32(0); 2])), v825);
																	v1251 = and_r(v1180, v1250);
																	v1252 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(12288)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) };
																	v1253 = bsl_r(v1251, v1252, splat(4294967295u32 as u32));
																	v1254 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(12288)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) };
																	v1255 = bsl_r(v1251, v1254, v1245);
																	v1256 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(12288)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) };
																	{ let v = add_r(v1256, splat(1u32 as u32)); { let o: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(12288)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let w: R<2> = bsl_r(v1251, v, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(12288)).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } }
																	(v1094, v1095) = (v1253, v1255);
																	break 'b208;
																} else {
																	(v1094, v1095) = (splat(4294967295u32 as u32), splat(255u32 as u32));
																	break 'b208;
																}
															}
															sta_u32(add64(a1, cat_w(add_r(a4, mul_r(splat(4u32 as u32), v813)), R([vdupq_n_u32(0); 2]))), v1033, v1028);
															v1105 = add64(a1, cat_w(add_r(a4, mul_r(splat(4u32 as u32), add_r(v813, splat(1u32 as u32)))), R([vdupq_n_u32(0); 2])));
															sta_u32(v1105, v1033, (lo::<2, 4>(v483)));
															sta_u32(add64(a1, cat_w(add_r(a4, mul_r(splat(4u32 as u32), add_r(v813, splat(2u32 as u32)))), R([vdupq_n_u32(0); 2]))), v1033, v485);
															v1118 = add64(a1, cat_w(add_r(a4, mul_r(splat(4u32 as u32), add_r(v813, splat(3u32 as u32)))), R([vdupq_n_u32(0); 2])));
															v1120 = orr_r(v1029, ({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(v838.0[r], vdupq_n_s32((((8u32 as u32) % 32) as i32))); r += 1; } R(_o) }));
															sta_u32(v1118, v1033, orr_r(v1120, ({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(v1030.0[r], vdupq_n_s32((((16u32 as u32) % 32) as i32))); r += 1; } R(_o) })));
															v1128 = add64(a1, cat_w(add_r(a4, mul_r(splat(4u32 as u32), add_r(v813, splat(4u32 as u32)))), R([vdupq_n_u32(0); 2])));
															v1129 = { let lo: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(13824)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let hi: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(13824)).wrapping_add(128) as *const u32).add(4 * r)); r += 1; } R(_o) }; { let mut _o = [Z; 4]; let mut r = 0usize; while r < 4 { _o[r] = if r < 2 { lo.0[r] } else { hi.0[r - 2] }; r += 1; } R(_o) } };
															sta_u32(v1128, v1033, (lo::<2, 4>(v1129)));
															v1136 = add64(a1, cat_w(add_r(a4, mul_r(splat(4u32 as u32), add_r(v813, splat(5u32 as u32)))), R([vdupq_n_u32(0); 2])));
															sta_u32(v1136, v1033, (lo::<2, 4>(v479)));
															sta_u32(add64(a1, cat_w(add_r(a4, mul_r(splat(4u32 as u32), add_r(v813, splat(6u32 as u32)))), R([vdupq_n_u32(0); 2]))), v1033, v1094);
															(v1260, v1261, v1262) = (v1033, 0u32, splat(0u32 as u32));
															'l215: loop {
																'b230: {
																	v1263 = any(&v1260);
																	if v1263 {
																		v1282 = clt_r(splat(v1261 as u32), v485);
																		v1283 = and_r(v1260, v1282);
																		v1284 = any(&v1283);
																		if v1284 {
																			'b241: {
																				v1287 = { let lo: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(13824)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let hi: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(13824)).wrapping_add(128) as *const u32).add(4 * r)); r += 1; } R(_o) }; { let mut _o = [Z; 4]; let mut r = 0usize; while r < 4 { _o[r] = if r < 2 { lo.0[r] } else { hi.0[r - 2] }; r += 1; } R(_o) } };
																				v1289 = { let c0: R<4> = splat64(((v1261 as i64)) as u64); i35b0eb59b3b993a1(cx, fp.wrapping_add(20480), v1283[0], v1283[1], a0[0], a0[1], a0[2], a0[3], v67[0], v67[1], v67[2], v67[3], v69[0], v69[1], v69[2], v69[3], v1287[0], v1287[1], v1287[2], v1287[3], v479[0], v479[1], v479[2], v479[3], c0[0], c0[1], c0[2], c0[3]) };
																				v1290 = cat_w(v1289, R([vdupq_n_u32(0); 2]));
																				v1291 = fla((fp as u64).wrapping_add(18688), 4);
																				v1652 = (fp as u64).wrapping_add(18688);
																				v1292 = i56c506cb95f96253(cx, fp.wrapping_add(20480), v1283[0], v1283[1], a0[0], a0[1], a0[2], a0[3], v67[0], v67[1], v67[2], v67[3], v1290[0], v1290[1], v1290[2], v1290[3], v1652);
																				v1293 = add_r(v813, splat(8u32 as u32));
																				v1295 = add_r(v1293, splat(4u32.wrapping_mul(v1261) as u32));
																				v1299 = add64(a1, cat_w(add_r(a4, mul_r(splat(4u32 as u32), v1295)), R([vdupq_n_u32(0); 2])));
																				sta_u32(v1299, v1283, splat(0u32 as u32));
																				v1302 = ceq_r(v1292, splat(1u32 as u32));
																				v1303 = and_r(v1283, v1302);
																				v1304 = any(&v1303);
																				if v1304 {
																					v1307 = { let lo: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(18688)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let hi: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(18688)).wrapping_add(128) as *const u32).add(4 * r)); r += 1; } R(_o) }; { let mut _o = [Z; 4]; let mut r = 0usize; while r < 4 { _o[r] = if r < 2 { lo.0[r] } else { hi.0[r - 2] }; r += 1; } R(_o) } };
																					v1308 = ibbca0afe255ad777(cx, fp.wrapping_add(20480), v1303[0], v1303[1], a1[0], a1[1], a1[2], a1[3], a4[0], a4[1], v1295[0], v1295[1], v1307[0], v1307[1], v1307[2], v1307[3]);
																					v1309 = cne_r(v1308, splat(4294967295u32 as u32));
																					v1312 = and_r(v1309, cge_r(v1308, v813));
																					v1313 = and_r(v1303, v1312);
																					v1314 = bic_r(v1303, v1312);
																					v1315 = bsl_r(v1313, splat(3u32 as u32), v1292);
																					v1320 = add64(a1, cat_w(add_r(a4, mul_r(splat(4u32 as u32), add_r(v1308, splat(1u32 as u32)))), R([vdupq_n_u32(0); 2])));
																					v1321 = lda_u32(v1320, v1313);
																					v1322 = bsl_r(v1313, v1321, splat(0u32 as u32));
																					v1323 = any(&v1314);
																					if v1323 {
																						v1366 = v1309;
																						v1367 = and_r(v1314, v1366);
																						v1368 = bic_r(v1314, v1366);
																						v1369 = bsl_r(v1367, splat(2u32 as u32), v1315);
																						v1370 = lda_u32(v1320, v1367);
																						v1371 = bsl_r(v1367, v1370, v1322);
																						v1372 = any(&v1368);
																						if v1372 {
																							'b253: {
																								v1376 = and_r(v72, cne_r(v927, splat(4294967295u32 as u32)));
																								v1379 = and_r(v1376, splat(if ((v1261 == 0u32)) { u32::MAX } else { 0 }));
																								v1380 = and_r(v1368, v1379);
																								v1381 = bic_r(v1368, v1379);
																								v1382 = any(&v1380);
																								if v1382 {
																									v1385 = bsl_r(v1380, splat(65535u32 as u32), v1371);
																									v1388 = v1385;
																									break 'b253;
																								} else {
																									v1388 = v1371;
																									break 'b253;
																								}
																							}
																							v1389 = any(&v1381);
																							if v1389 {
																								v1392 = ceq_r(v927, splat(4294967295u32 as u32));
																								v1393 = bic_r(v1381, v1392);
																								v1396 = orr_r(v1095, ({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(bsl_r(v1393, v927, splat(254u32 as u32)).0[r], vdupq_n_s32((((8u32 as u32) % 32) as i32))); r += 1; } R(_o) }));
																								v1399 = bsl_r(v1381, orr_r(v1396, splat(v1261.wrapping_shl(16u32 as u32) as u32)), v1388);
																								(v1326, v1327) = (v1369, v1399);
																								break 'b241;
																							} else {
																								(v1326, v1327) = (v1369, v1388);
																								break 'b241;
																							}
																						} else {
																							(v1326, v1327) = (v1369, v1371);
																							break 'b241;
																						}
																					} else {
																						(v1326, v1327) = (v1315, v1322);
																						break 'b241;
																					}
																				} else {
																					(v1326, v1327) = (v1292, splat(0u32 as u32));
																					break 'b241;
																				}
																			}
																			v1328 = ceq_r(v1326, splat(2u32 as u32));
																			v1330 = orr_r(v1328, ceq_r(v1326, splat(4u32 as u32)));
																			v1333 = orr_r(v1330, ceq_r(v1326, splat(5u32 as u32)));
																			v1334 = and_r(v1283, v1333);
																			v1337 = bsl_r(v1334, orr_r(v1262, splat(1u32.wrapping_shl(v1261 as u32) as u32)), v1262);
																			sta_u32(v1299, v1283, v1326);
																			sta_u32(add64(a1, cat_w(add_r(a4, mul_r(splat(4u32 as u32), add_r(v1295, splat(1u32 as u32)))), R([vdupq_n_u32(0); 2]))), v1283, v1327);
																			v1349 = add64(a1, cat_w(add_r(a4, mul_r(splat(4u32 as u32), add_r(v1295, splat(2u32 as u32)))), R([vdupq_n_u32(0); 2])));
																			v1350 = { let lo: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(18688)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let hi: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(18688)).wrapping_add(128) as *const u32).add(4 * r)); r += 1; } R(_o) }; { let mut _o = [Z; 4]; let mut r = 0usize; while r < 4 { _o[r] = if r < 2 { lo.0[r] } else { hi.0[r - 2] }; r += 1; } R(_o) } };
																			sta_u32(v1349, v1283, (lo::<2, 4>(v1350)));
																			v1357 = add64(a1, cat_w(add_r(a4, mul_r(splat(4u32 as u32), add_r(v1295, splat(3u32 as u32)))), R([vdupq_n_u32(0); 2])));
																			v1358 = { let lo: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(18688)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let hi: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(18688)).wrapping_add(128) as *const u32).add(4 * r)); r += 1; } R(_o) }; { let mut _o = [Z; 4]; let mut r = 0usize; while r < 4 { _o[r] = if r < 2 { lo.0[r] } else { hi.0[r - 2] }; r += 1; } R(_o) } };
																			sta_u32(v1357, v1283, (lo::<2, 4>(shr64(v1358, (32u64 as u32) % 64))));
																			v1363 = bic_r(v1283, v1027);
																			v1364 = any(&v1363);
																			if v1364 {
																				v1402 = v1261.wrapping_add(1u32);
																				(v1260, v1261, v1262) = (v1363, v1402, v1337);
																				continue 'l215;
																			} else {
																				v1265 = v1337;
																				break 'b230;
																			}
																		} else {
																			v1265 = v1262;
																			break 'b230;
																		}
																	} else {
																		v1265 = v1262;
																		break 'b230;
																	}
																}
																sta_u32(add64(a1, cat_w(add_r(a4, mul_r(splat(4u32 as u32), add_r(v813, splat(7u32 as u32)))), R([vdupq_n_u32(0); 2]))), v1033, v1265);
																v1275 = bsl_r(v1033, add_r(v813, add_r(splat(8u32 as u32), mul_r(splat(4u32 as u32), v485))), v813);
																v1277 = ne64(v481, v75);
																v1278 = and_r(v1033, v1277);
																v1279 = bsl_r(v1278, splat(if false { u32::MAX } else { 0 }), v435);
																(v784, v785, v786, v787, v788, v789) = (v1027, v1275, v1031, v1028, v1029, v1279);
																break 'b84;
															}
														} else {
															(v784, v785, v786, v787, v788, v789) = (v1027, v813, v1031, v1028, v1029, v435);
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
										v1405 = v428.wrapping_add(1u32);
										(v427, v428, v429, v430, v431, v432, v433, v434, v435) = (v790, v1405, v471, v785, v784, v786, v787, v788, v789);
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
								v1408 = and_r(v441, v202);
								v1409 = any(&v1408);
								if v1409 {
									sta_u32_o(add64(a1, cat_w(add_r(a4, mul_r(splat(4u32 as u32), v439)), R([vdupq_n_u32(0); 2]))), v1408, splat(8u32 as u32));
									sta_u32_o(add64(a1, cat_w(add_r(a4, mul_r(splat(4u32 as u32), add_r(v439, splat(1u32 as u32)))), R([vdupq_n_u32(0); 2]))), v1408, v122);
									sta_u32_o(add64(a1, cat_w(add_r(a4, mul_r(splat(4u32 as u32), add_r(v439, splat(2u32 as u32)))), R([vdupq_n_u32(0); 2]))), v1408, splat(0u32 as u32));
									sta_u32_o(add64(a1, cat_w(add_r(a4, mul_r(splat(4u32 as u32), add_r(v439, splat(3u32 as u32)))), R([vdupq_n_u32(0); 2]))), v1408, splat(255u32 as u32));
									sta_u32_o(add64(a1, cat_w(add_r(a4, mul_r(splat(4u32 as u32), add_r(v439, splat(4u32 as u32)))), R([vdupq_n_u32(0); 2]))), v1408, splat(4294967295u32 as u32));
									sta_u32_o(add64(a1, cat_w(add_r(a4, mul_r(splat(4u32 as u32), add_r(v439, splat(5u32 as u32)))), R([vdupq_n_u32(0); 2]))), v1408, splat(4294967295u32 as u32));
									sta_u32_o(add64(a1, cat_w(add_r(a4, mul_r(splat(4u32 as u32), add_r(v439, splat(6u32 as u32)))), R([vdupq_n_u32(0); 2]))), v1408, splat(4294967295u32 as u32));
									sta_u32_o(add64(a1, cat_w(add_r(a4, mul_r(splat(4u32 as u32), add_r(v439, splat(7u32 as u32)))), R([vdupq_n_u32(0); 2]))), v1408, splat(0u32 as u32));
									v1459 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(12288)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) };
									sta_u32(v216, v1408, v1459);
									v1461 = bsl_r(v1408, splat(0u32 as u32), v440);
									v1462 = orr_r(v438, v1408);
									(v1465, v1466) = (v1462, v1461);
									break 'b58;
								} else {
									(v1465, v1466) = (v438, v440);
									break 'b58;
								}
							}
							v1467 = bic_r(v441, v1465);
							v1468 = any(&v1467);
							if v1468 {
								sta_u32_o(add64(a1, cat_w(add_r(a4, mul_r(splat(4u32 as u32), v439)), R([vdupq_n_u32(0); 2]))), v1467, splat(6u32 as u32));
								sta_u32_o(add64(a1, cat_w(add_r(a4, mul_r(splat(4u32 as u32), add_r(v439, splat(1u32 as u32)))), R([vdupq_n_u32(0); 2]))), v1467, v122);
								sta_u32_o(add64(a1, cat_w(add_r(a4, mul_r(splat(4u32 as u32), add_r(v439, splat(2u32 as u32)))), R([vdupq_n_u32(0); 2]))), v1467, v108);
								sta_u32_o(add64(a1, cat_w(add_r(a4, mul_r(splat(4u32 as u32), add_r(v439, splat(3u32 as u32)))), R([vdupq_n_u32(0); 2]))), v1467, splat(255u32 as u32));
								sta_u32_o(add64(a1, cat_w(add_r(a4, mul_r(splat(4u32 as u32), add_r(v439, splat(4u32 as u32)))), R([vdupq_n_u32(0); 2]))), v1467, splat(4294967295u32 as u32));
								sta_u32_o(add64(a1, cat_w(add_r(a4, mul_r(splat(4u32 as u32), add_r(v439, splat(5u32 as u32)))), R([vdupq_n_u32(0); 2]))), v1467, splat(4294967295u32 as u32));
								sta_u32_o(add64(a1, cat_w(add_r(a4, mul_r(splat(4u32 as u32), add_r(v439, splat(6u32 as u32)))), R([vdupq_n_u32(0); 2]))), v1467, splat(4294967295u32 as u32));
								(v1513, v1514, v1515, v1516, v1517) = (v1467, 0u32, v1466, v1465, splat(0u32 as u32));
								'l67: loop {
									'b78: {
										v1518 = any(&v1513);
										if v1518 {
											v1527 = clt_r(splat(v1514 as u32), v108);
											v1528 = and_r(v1513, v1527);
											v1529 = any(&v1528);
											if v1529 {
												'b97: {
													v1533 = { let c0: R<4> = splat64(v107 as u64); let c1: R<4> = splat64(v107 as u64); let c2: R<4> = splat64(((v1514 as i64)) as u64); i35b0eb59b3b993a1(cx, fp.wrapping_add(20480), v1528[0], v1528[1], a0[0], a0[1], a0[2], a0[3], v67[0], v67[1], v67[2], v67[3], v69[0], v69[1], v69[2], v69[3], c0[0], c0[1], c0[2], c0[3], c1[0], c1[1], c1[2], c1[3], c2[0], c2[1], c2[2], c2[3]) };
													v1535 = ceq_r(v1533, splat(4294967295u32 as u32));
													v1536 = and_r(v1528, v1535);
													v1537 = bsl_r(v1536, splat(8u32 as u32), v1515);
													v1538 = orr_r(v1516, v1536);
													v1539 = bic_r(v1528, v1538);
													v1540 = any(&v1539);
													if v1540 {
														'b103: {
															v1543 = cat_w(v1533, R([vdupq_n_u32(0); 2]));
															v1544 = fla((fp as u64).wrapping_add(13824), 4);
															v1653 = (fp as u64).wrapping_add(13824);
															v1545 = i56c506cb95f96253(cx, fp.wrapping_add(20480), v1539[0], v1539[1], a0[0], a0[1], a0[2], a0[3], v67[0], v67[1], v67[2], v67[3], v1543[0], v1543[1], v1543[2], v1543[3], v1653);
															v1546 = add_r(v439, splat(8u32 as u32));
															v1548 = add_r(v1546, splat(4u32.wrapping_mul(v1514) as u32));
															v1550 = ceq_r(v1545, splat(1u32 as u32));
															v1551 = and_r(v1539, v1550);
															v1552 = bic_r(v1539, v1550);
															v1553 = any(&v1551);
															if v1553 {
																v1562 = { let lo: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(13824)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let hi: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(13824)).wrapping_add(128) as *const u32).add(4 * r)); r += 1; } R(_o) }; { let mut _o = [Z; 4]; let mut r = 0usize; while r < 4 { _o[r] = if r < 2 { lo.0[r] } else { hi.0[r - 2] }; r += 1; } R(_o) } };
																v1563 = ibbca0afe255ad777(cx, fp.wrapping_add(20480), v1551[0], v1551[1], a1[0], a1[1], a1[2], a1[3], a4[0], a4[1], v439[0], v439[1], v1562[0], v1562[1], v1562[2], v1562[3]);
																v1565 = ceq_r(v1563, splat(4294967295u32 as u32));
																v1566 = and_r(v1551, v1565);
																v1567 = bsl_r(v1566, splat(6u32 as u32), v1537);
																v1568 = orr_r(v1538, v1566);
																v1569 = bic_r(v1551, v1568);
																v1570 = bsl_r(v1569, splat(2u32 as u32), v1545);
																v1576 = lda_u32(add64(a1, cat_w(add_r(a4, mul_r(splat(4u32 as u32), add_r(v1563, splat(1u32 as u32)))), R([vdupq_n_u32(0); 2]))), v1569);
																v1577 = bsl_r(v1569, v1576, splat(0u32 as u32));
																(v1580, v1581, v1582, v1583) = (v1570, v1567, v1568, v1577);
																break 'b103;
															} else {
																(v1580, v1581, v1582, v1583) = (v1545, v1537, v1538, splat(0u32 as u32));
																break 'b103;
															}
														}
														v1585 = ceq_r(v1580, splat(6u32 as u32));
														v1586 = and_r(v1552, v1585);
														v1587 = bic_r(v1552, v1585);
														v1588 = bsl_r(v1586, splat(6u32 as u32), v1581);
														v1589 = orr_r(v1582, v1586);
														v1591 = ceq_r(v1580, splat(0u32 as u32));
														v1592 = and_r(v1587, v1591);
														v1593 = bsl_r(v1592, splat(8u32 as u32), v1588);
														v1594 = orr_r(v1589, v1592);
														v1595 = bic_r(v1539, v1594);
														v1596 = any(&v1595);
														if v1596 {
															v1600 = bsl_r(v1595, orr_r(v1517, splat(1u32.wrapping_shl(v1514 as u32) as u32)), v1517);
															sta_u32(add64(a1, cat_w(add_r(a4, mul_r(splat(4u32 as u32), v1548)), R([vdupq_n_u32(0); 2]))), v1595, v1580);
															sta_u32(add64(a1, cat_w(add_r(a4, mul_r(splat(4u32 as u32), add_r(v1548, splat(1u32 as u32)))), R([vdupq_n_u32(0); 2]))), v1595, v1583);
															v1616 = add64(a1, cat_w(add_r(a4, mul_r(splat(4u32 as u32), add_r(v1548, splat(2u32 as u32)))), R([vdupq_n_u32(0); 2])));
															v1617 = { let lo: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(13824)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let hi: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(13824)).wrapping_add(128) as *const u32).add(4 * r)); r += 1; } R(_o) }; { let mut _o = [Z; 4]; let mut r = 0usize; while r < 4 { _o[r] = if r < 2 { lo.0[r] } else { hi.0[r - 2] }; r += 1; } R(_o) } };
															sta_u32(v1616, v1595, (lo::<2, 4>(v1617)));
															v1624 = add64(a1, cat_w(add_r(a4, mul_r(splat(4u32 as u32), add_r(v1548, splat(3u32 as u32)))), R([vdupq_n_u32(0); 2])));
															v1625 = { let lo: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(13824)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let hi: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(13824)).wrapping_add(128) as *const u32).add(4 * r)); r += 1; } R(_o) }; { let mut _o = [Z; 4]; let mut r = 0usize; while r < 4 { _o[r] = if r < 2 { lo.0[r] } else { hi.0[r - 2] }; r += 1; } R(_o) } };
															sta_u32(v1624, v1595, (lo::<2, 4>(shr64(v1625, (32u64 as u32) % 64))));
															(v1556, v1557, v1558) = (v1594, v1593, v1600);
															break 'b97;
														} else {
															(v1556, v1557, v1558) = (v1594, v1593, v1517);
															break 'b97;
														}
													} else {
														(v1556, v1557, v1558) = (v1538, v1537, v1517);
														break 'b97;
													}
												}
												v1559 = bic_r(v1528, v1556);
												v1560 = any(&v1559);
												if v1560 {
													v1632 = v1514.wrapping_add(1u32);
													(v1513, v1514, v1515, v1516, v1517) = (v1559, v1632, v1557, v1556, v1558);
													continue 'l67;
												} else {
													(v1520, v1521, v1522) = (v1556, v1558, v1557);
													break 'b78;
												}
											} else {
												(v1520, v1521, v1522) = (v1516, v1517, v1515);
												break 'b78;
											}
										} else {
											(v1520, v1521, v1522) = (v1516, v1517, v1515);
											break 'b78;
										}
									}
									v1523 = bic_r(v1467, v1520);
									v1524 = any(&v1523);
									if v1524 {
										sta_u32_o(add64(a1, cat_w(add_r(a4, mul_r(splat(4u32 as u32), add_r(v439, splat(7u32 as u32)))), R([vdupq_n_u32(0); 2]))), v1523, v1521);
										v1641 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(12288)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) };
										sta_u32(v216, v1523, v1641);
										v1643 = bsl_r(v1523, splat(0u32 as u32), v1522);
										v87 = v1643;
										break 'b4;
									} else {
										v87 = v1522;
										break 'b4;
									}
								}
							} else {
								v87 = v1466;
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

/// `rr_child`, called.
pub(super) unsafe extern "C" fn i636292e574a96580(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0: u64, a1: u32, a2: u32) -> R<2> {
	let k = R([k_0, k_1]);
	let mut v0: R<2>;
	let mut v4: R<2>;
	let mut v10: u32;
	let mut v11: u64;
	let mut v12: u64;
	let mut v13: u64;
	let mut v14: u64;
	let mut v15: R<2>;
	let mut v17: R<2>;
	let mut v18: R<2>;
	let mut v19: R<2>;
	let mut v20: R<2>;
	let mut v21: bool;
	let mut v29: R<2>;
	let mut v30: R<2>;
	let mut v31: bool;
	let mut v23: R<2>;
	let mut v24: R<2>;
	let mut v34: R<2>;
	let mut v39: R<2>;
	let mut v40: R<2>;
	let mut v41: R<2>;
	let mut v42: R<2>;
	let mut v43: R<2>;
	let mut v44: bool;
	let mut v25: R<2>;
	let mut v47: R<2>;
	v0 = k;
	v4 = R([vdupq_n_u32(0); 2]);
	v10 = 0u32;
	v11 = a0.wrapping_add(8u64);
	v12 = (((v11 as u64)) as *const u64).read_unaligned();
	v13 = a0.wrapping_add(40u64);
	v14 = (((v11 as u64)) as *const u64).read_unaligned();
	v15 = i0b53db89f85794be(cx, fp.wrapping_add(2560), v0[0], v0[1], v12, v13, v14, a1);
	(v17, v18, v19, v20) = (v0, v15, splat(v10 as u32), v4);
	'l1: loop {
		'b6: {
			v21 = any(&v17);
			if v21 {
				v29 = cne_r(v18, splat(4294967295u32 as u32));
				v30 = and_r(v17, v29);
				v31 = any(&v30);
				if v31 {
					v34 = i6da572ae8aebd7b2(cx, fp.wrapping_add(2560), v30[0], v30[1], a0, v18[0], v18[1]);
					v39 = ceq_r(({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(and_r(v34, splat(((!2147483648u32)) as u32)).0[r], vdupq_n_s32(-(((16u32 as u32) % 32) as i32))); r += 1; } R(_o) }), splat(a2 as u32));
					v40 = and_r(v30, v39);
					v41 = bsl_r(v40, v18, v19);
					v42 = orr_r(v20, v40);
					v43 = bic_r(v30, v42);
					v44 = any(&v43);
					if v44 {
						v47 = { let c0: R<2> = splat(a1 as u32); ie77c9aa2e5f1145f(cx, fp.wrapping_add(1536), v43[0], v43[1], a0, c0[0], c0[1], v18[0], v18[1]) };
						(v17, v18, v19, v20) = (v43, v47, v41, v42);
						continue 'l1;
					} else {
						(v23, v24) = (v42, v41);
						break 'b6;
					}
				} else {
					(v23, v24) = (v20, v19);
					break 'b6;
				}
			} else {
				(v23, v24) = (v20, v19);
				break 'b6;
			}
		}
		v25 = bic_r(v0, v23);
		return bsl_r(v25, splat(4294967295u32 as u32), v24);
	}
}

/// `bloom_x`, called.
pub(super) unsafe extern "C" fn i63afc867738b5961(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0: u64, a1_0: uint32x4_t, a1_1: uint32x4_t) -> R<2> {
	let k = R([k_0, k_1]);
	let a1 = R([a1_0, a1_1]);
	let mut v1: R<2>;
	let mut v5: R<2>;
	let mut v8: u32;
	let mut v11: u64;
	let mut v12: u32;
	let mut v15: R<2>;
	let mut v16: u32;
	let mut v17: R<2>;
	let mut v18: R<2>;
	let mut v19: R<2>;
	let mut v27: R<2>;
	let mut v28: R<2>;
	let mut v24: u32;
	let mut v25: bool;
	let mut v29: R<2>;
	let mut v35: R<2>;
	let mut v37: R<2>;
	let mut v40: R<2>;
	let mut v41: R<2>;
	let mut v42: R<2>;
	let mut v43: R<2>;
	let mut v44: R<2>;
	let mut v45: R<2>;
	let mut v46: R<2>;
	let mut v47: bool;
	let mut v49: u32;
	let mut v52: u32;
	'b4: {
		v1 = k;
		v5 = R([vdupq_n_u32(0); 2]);
		v8 = 0u32;
		v11 = a0.wrapping_add(24u64);
		v12 = (((v11 as u64)) as *const u32).read_unaligned();
		if ((0u32 < v12)) {
			(v15, v16, v17, v18, v19) = (v1, 0u32, a1, splat(v8 as u32), v5);
			'l3: loop {
				'b7: {
					v24 = (((base_on(&v15, (a0.wrapping_add(((64u32.wrapping_add(v16.wrapping_mul(16u32)) as u64))) as u64)) as u64)) as *const u32).read_unaligned();
					v25 = (v24 == 16u32);
					if v25 {
						v35 = bsl_r(v15, sub_r(v17, splat(1u32 as u32)), v17);
						v37 = bsl_r(v15, ceq_r(v17, splat(0u32 as u32)), splat(if v25 { u32::MAX } else { 0 }));
						(v40, v41) = (v37, v35);
						break 'b7;
					} else {
						(v40, v41) = (splat(if v25 { u32::MAX } else { 0 }), v17);
						break 'b7;
					}
				}
				v42 = v40;
				v43 = and_r(v15, v42);
				v44 = bsl_r(v43, splat(v16 as u32), v18);
				v45 = orr_r(v19, v43);
				v46 = bic_r(v15, v45);
				v47 = any(&v46);
				if v47 {
					v49 = v16.wrapping_add(1u32);
					if v47 {
						v52 = (((v11 as u64)) as *const u32).read_unaligned();
						if ((v49 < v52)) {
							(v15, v16, v17, v18, v19) = (v46, v49, v41, v44, v45);
							continue 'l3;
						} else {
							(v27, v28) = (v45, v44);
							break 'b4;
						}
					} else {
						(v27, v28) = (v45, v44);
						break 'b4;
					}
				} else {
					(v27, v28) = (v45, v44);
					break 'b4;
				}
			}
		} else {
			(v27, v28) = (v5, splat(v8 as u32));
			break 'b4;
		}
	}
	v29 = bic_r(v1, v27);
	return bsl_r(v29, splat(4294967295u32 as u32), v28);
}

/// `order_passes_items_n`, called.
pub(super) unsafe extern "C" fn i63ccc919c4d5a85d(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0: u64, a1: u64, a2: u64, a4: u64, a5: u64) -> u32 {
	let k = R([k_0, k_1]);
	let a3: u64 = (*cx.argv.add(3) as u64);
	let mut v0: R<2>;
	let mut v9: u64;
	let mut v11: u64;
	let mut v14: u32;
	let mut v16: u32;
	let mut v18: bool;
	let mut v20: u32;
	let mut v21: u64;
	let mut v29: u32;
	let mut v26: u32;
	'b3: {
		v0 = k;
		v9 = (fp as u64).wrapping_add(12032);
		i734722573e361285(cx, fp.wrapping_add(17408), v0[0], v0[1], a0, a1, a2);
		v11 = (fp as u64).wrapping_add(31744);
		core::ptr::copy((v11 as u64) as *const u8, (v9 as u64) as *mut u8, 144);
		v14 = (((v9.wrapping_add(108u64) as u64)) as *const u32).read_unaligned();
		v16 = (((v9.wrapping_add(128u64) as u64)) as *const u32).read_unaligned();
		v18 = ((((v9.wrapping_add(136u64) as u64)) as *const u8).read_unaligned() != 0);
		v20 = (((a1.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
		v21 = ifb64803d849ff25c(cx, fp.wrapping_add(17408), v0[0], v0[1], a0, v20);
		if v18 {
			v29 = 0u32;
			break 'b3;
		} else {
			v26 = (((v21.wrapping_add(((v16 as u64))) as u64)) as *const u32).read_unaligned();
			if ((v26 < v14)) {
				v29 = v14;
				break 'b3;
			} else {
				v29 = 0u32;
				break 'b3;
			}
		}
	}
	return v29;
}

/// `atoms_end`, called.
pub(super) unsafe extern "C" fn i63ece08afeb73ae4(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0_0: uint32x4_t, a0_1: uint32x4_t, a0_2: uint32x4_t, a0_3: uint32x4_t, a1_0: uint32x4_t, a1_1: uint32x4_t) -> R<2> {
	let k = R([k_0, k_1]);
	let a0 = R([a0_0, a0_1, a0_2, a0_3]);
	let a1 = R([a1_0, a1_1]);
	let mut v2: R<2>;
	let mut v8: R<4>;
	let mut v10: R<2>;
	let mut v11: R<2>;
	let mut v14: R<2>;
	let mut v15: R<4>;
	let mut v18: R<2>;
	let mut v21: R<2>;
	let mut v26: R<2>;
	v2 = k;
	v8 = lda_u64(a0, v2);
	v10 = lda_u32(add64(a0, splat64(8u64 as u64)), v2);
	v11 = add_r(v10, splat(64u32 as u32));
	v14 = and_r(v11, splat(((!7u32)) as u32));
	v15 = lda_u64(a0, v2);
	v18 = lda_u32_o(add64(v15, cat_w(v11, R([vdupq_n_u32(0); 2]))), v2);
	v21 = add_r(v14, mul_r(v18, splat((8i64 as i32) as u32)));
	v26 = lda_u32_o(add64(v8, cat_w(add_r(v21, mul_r(splat(8u32 as u32), a1)), R([vdupq_n_u32(0); 2]))), v2);
	return v26;
}

