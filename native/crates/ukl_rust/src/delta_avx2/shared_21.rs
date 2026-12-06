//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use rerail_ukl_lanes::x86::avx2::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::x86::avx2_w8::*;
use super::shared::*;

/// `ch_lower`, called.
#[inline(never)]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i3ccd3eec3287b7bc(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: R<1>, a3: u32, a4: R<1>, a5: u64, a6: u32, a7: u32, a8: bool) -> R<1> {
	let mut v24: R<1>;
	let mut v35: R<1>;
	let mut v37: u32;
	let mut v43: i64;
	let mut v60: u32;
	let mut v62: u32;
	let mut v64: u32;
	let mut v65: R<1>;
	let mut v67: R<1>;
	let mut v68: R<1>;
	let mut v69: R<1>;
	let mut v70: bool;
	let mut v72: R<2>;
	let mut v73: R<2>;
	let mut v74: R<2>;
	let mut v75: R<1>;
	let mut v77: u32;
	let mut v78: i64;
	let mut v80: u32;
	let mut v81: i64;
	let mut v83: u32;
	let mut v84: i64;
	let mut v85: R<2>;
	let mut v86: R<1>;
	let mut v92: R<1>;
	let mut v93: R<2>;
	let mut v94: R<2>;
	let mut v95: R<1>;
	let mut v96: R<1>;
	let mut v97: R<1>;
	let mut v98: R<1>;
	let mut v99: R<1>;
	let mut v90: R<1>;
	let mut v100: bool;
	let mut v132: R<1>;
	let mut v134: R<1>;
	let mut v135: R<1>;
	let mut v136: bool;
	let mut v102: R<1>;
	let mut v103: R<1>;
	let mut v104: R<1>;
	let mut v105: R<1>;
	let mut v139: R<1>;
	let mut v140: R<2>;
	let mut v141: R<2>;
	let mut v142: R<1>;
	let mut v143: R<2>;
	let mut v144: R<2>;
	let mut v145: R<1>;
	let mut v146: R<1>;
	let mut v147: R<2>;
	let mut v148: R<1>;
	let mut v150: R<1>;
	let mut v151: R<1>;
	let mut v153: R<1>;
	let mut v154: bool;
	let mut v106: R<1>;
	let mut v109: R<1>;
	let mut v110: i64;
	let mut v111: R<1>;
	let mut v112: R<1>;
	let mut v114: R<2>;
	let mut v117: R<1>;
	let mut v119: R<2>;
	let mut v122: R<1>;
	let mut v124: R<2>;
	let mut v125: R<1>;
	let mut v127: R<1>;
	let mut v129: R<2>;
	let mut v158: R<1>;
	let mut v161: R<1>;
	let mut v178: R<1>;
	let mut v162: R<1>;
	let mut v163: R<1>;
	let mut v164: R<1>;
	let mut v165: R<1>;
	let mut v166: R<1>;
	let mut v168: R<1>;
	let mut v169: R<1>;
	let mut v170: bool;
	let mut v180: R<1>;
	let mut v184: R<1>;
	let mut v186: R<2>;
	let mut v187: R<1>;
	let mut v188: R<1>;
	let mut v189: R<1>;
	let mut v190: R<1>;
	let mut v194: R<1>;
	let mut v196: R<2>;
	let mut v197: R<1>;
	let mut v201: R<1>;
	let mut v203: R<2>;
	let mut v205: R<1>;
	let mut v209: R<1>;
	let mut v213: R<1>;
	let mut v217: R<1>;
	let mut v222: R<1>;
	let mut v223: bool;
	let mut v225: R<1>;
	let mut v227: R<1>;
	let mut v228: R<1>;
	let mut v229: bool;
	let mut v172: R<1>;
	let mut v237: R<1>;
	let mut v241: R<1>;
	let mut v245: R<1>;
	let mut v249: R<1>;
	let mut v253: R<1>;
	let mut v257: R<1>;
	let mut v261: R<1>;
	let mut v274: R<1>;
	let mut v275: u32;
	let mut v276: R<1>;
	let mut v277: R<1>;
	let mut v278: R<1>;
	let mut v267: R<1>;
	let mut v268: R<1>;
	let mut v269: R<1>;
	let mut v270: R<1>;
	let mut v232: R<2>;
	let mut v234: R<1>;
	let mut v279: bool;
	let mut v271: R<1>;
	let mut v272: bool;
	let mut v288: R<1>;
	let mut v289: R<1>;
	let mut v290: bool;
	let mut v281: R<1>;
	let mut v282: R<1>;
	let mut v283: R<1>;
	let mut v417: R<1>;
	let mut v418: u32;
	let mut v419: R<2>;
	let mut v420: R<1>;
	let mut v421: R<1>;
	let mut v422: R<1>;
	let mut v423: R<1>;
	let mut v424: R<1>;
	let mut v425: R<1>;
	let mut v294: R<1>;
	let mut v296: R<1>;
	let mut v297: R<1>;
	let mut v298: R<1>;
	let mut v299: R<1>;
	let mut v300: R<1>;
	let mut v301: bool;
	let mut v284: R<1>;
	let mut v285: bool;
	let mut v426: bool;
	let mut v304: R<2>;
	let mut v305: R<2>;
	let mut v306: R<1>;
	let mut v308: u32;
	let mut v309: u32;
	let mut v310: R<1>;
	let mut v312: R<2>;
	let mut v315: R<1>;
	let mut v316: R<1>;
	let mut v317: R<1>;
	let mut v318: bool;
	let mut v321: R<1>;
	let mut v322: R<1>;
	let mut v323: R<1>;
	let mut v403: R<1>;
	let mut v410: R<1>;
	let mut v412: R<1>;
	let mut v435: R<1>;
	let mut v436: R<1>;
	let mut v437: bool;
	let mut v428: R<1>;
	let mut v429: R<1>;
	let mut v430: R<1>;
	let mut v327: R<2>;
	let mut v328: R<1>;
	let mut v330: R<1>;
	let mut v331: R<1>;
	let mut v332: R<1>;
	let mut v333: R<1>;
	let mut v336: R<1>;
	let mut v339: R<1>;
	let mut v340: R<1>;
	let mut v341: bool;
	let mut v344: R<1>;
	let mut v345: R<1>;
	let mut v324: R<1>;
	let mut v325: bool;
	let mut v440: bool;
	let mut v431: R<1>;
	let mut v432: bool;
	let mut v362: R<1>;
	let mut v347: R<1>;
	let mut v348: R<1>;
	let mut v349: R<1>;
	let mut v350: R<1>;
	let mut v351: R<1>;
	let mut v353: R<1>;
	let mut v354: R<1>;
	let mut v355: R<1>;
	let mut v356: R<1>;
	let mut v357: R<1>;
	let mut v358: bool;
	let mut v400: u32;
	let mut v444: R<1>;
	let mut v447: R<1>;
	let mut v1330: R<1>;
	let mut v1331: bool;
	let mut v365: R<1>;
	let mut v368: R<1>;
	let mut v369: R<1>;
	let mut v372: R<1>;
	let mut v375: u32;
	let mut v376: R<1>;
	let mut v381: u32;
	let mut v382: R<1>;
	let mut v384: R<2>;
	let mut v385: R<2>;
	let mut v389: u32;
	let mut v390: R<1>;
	let mut v392: R<2>;
	let mut v393: R<2>;
	let mut v448: R<1>;
	let mut v449: R<1>;
	let mut v450: R<1>;
	let mut v451: R<1>;
	let mut v452: bool;
	let mut v1335: R<1>;
	let mut v1341: R<1>;
	let mut v1347: R<1>;
	let mut v1353: R<1>;
	let mut v1359: R<1>;
	let mut v1365: R<1>;
	let mut v1371: R<1>;
	let mut v1377: R<1>;
	let mut v1381: R<1>;
	let mut v1383: R<1>;
	let mut v1384: R<1>;
	let mut v1387: R<1>;
	let mut v1388: R<1>;
	let mut v454: bool;
	let mut v457: R<1>;
	let mut v1389: R<1>;
	let mut v1390: bool;
	let mut v468: R<1>;
	let mut v466: R<1>;
	let mut v461: R<2>;
	let mut v462: bool;
	let mut v1393: R<1>;
	let mut v1399: R<1>;
	let mut v1405: R<1>;
	let mut v1411: R<1>;
	let mut v1417: R<1>;
	let mut v1423: R<1>;
	let mut v1429: R<1>;
	let mut v1435: R<1>;
	let mut v1436: u32;
	let mut v1437: R<1>;
	let mut v1438: R<1>;
	let mut v1439: R<1>;
	let mut v469: R<1>;
	let mut v471: R<1>;
	let mut v472: u32;
	let mut v473: R<1>;
	let mut v682: R<1>;
	let mut v685: R<1>;
	let mut v1440: bool;
	let mut v474: bool;
	let mut v686: R<1>;
	let mut v687: R<1>;
	let mut v688: R<1>;
	let mut v690: R<1>;
	let mut v693: R<1>;
	let mut v694: bool;
	let mut v1449: R<1>;
	let mut v1450: R<1>;
	let mut v1451: bool;
	let mut v1442: R<1>;
	let mut v1443: R<1>;
	let mut v1444: R<1>;
	let mut v480: R<1>;
	let mut v484: R<1>;
	let mut v485: R<1>;
	let mut v486: bool;
	let mut v476: R<1>;
	let mut v696: R<1>;
	let mut v697: R<1>;
	let mut v700: R<1>;
	let mut v1455: R<1>;
	let mut v1457: R<1>;
	let mut v1458: R<1>;
	let mut v1459: R<1>;
	let mut v1460: R<1>;
	let mut v1461: R<1>;
	let mut v1462: bool;
	let mut v1445: R<1>;
	let mut v1446: bool;
	let mut v489: u64;
	let mut v492: R<1>;
	let mut v493: R<1>;
	let mut v494: R<1>;
	let mut v495: bool;
	let mut v477: R<1>;
	let mut v478: R<1>;
	let mut v534: R<1>;
	let mut v535: u32;
	let mut v536: R<1>;
	let mut v701: R<2>;
	let mut v702: R<2>;
	let mut v704: R<2>;
	let mut v705: R<2>;
	let mut v706: R<2>;
	let mut v707: R<2>;
	let mut v708: R<1>;
	let mut v710: R<1>;
	let mut v711: R<1>;
	let mut v712: bool;
	let mut v1465: R<2>;
	let mut v1466: R<2>;
	let mut v1467: R<1>;
	let mut v1468: R<1>;
	let mut v1470: R<1>;
	let mut v1472: R<1>;
	let mut v1473: R<1>;
	let mut v1474: R<1>;
	let mut v1475: bool;
	let mut v1478: R<1>;
	let mut v1479: R<1>;
	let mut v1480: R<1>;
	let mut v1559: R<1>;
	let mut v1563: R<1>;
	let mut v1565: R<1>;
	let mut v498: bool;
	let mut v501: R<1>;
	let mut v537: bool;
	let mut v714: R<2>;
	let mut v716: R<1>;
	let mut v718: R<1>;
	let mut v719: R<1>;
	let mut v720: R<1>;
	let mut v721: R<1>;
	let mut v722: R<1>;
	let mut v723: R<1>;
	let mut v724: R<1>;
	let mut v727: R<1>;
	let mut v728: R<1>;
	let mut v729: R<1>;
	let mut v730: R<1>;
	let mut v1484: R<2>;
	let mut v1485: R<1>;
	let mut v1487: R<1>;
	let mut v1488: R<1>;
	let mut v1489: R<1>;
	let mut v1490: R<1>;
	let mut v1491: R<1>;
	let mut v1492: R<1>;
	let mut v1495: R<1>;
	let mut v1498: R<1>;
	let mut v1499: R<1>;
	let mut v1502: R<1>;
	let mut v1503: R<1>;
	let mut v1504: R<1>;
	let mut v1505: R<1>;
	let mut v1481: R<1>;
	let mut v1482: bool;
	let mut v509: R<1>;
	let mut v512: R<1>;
	let mut v502: R<1>;
	let mut v503: R<1>;
	let mut v504: R<1>;
	let mut v505: R<1>;
	let mut v506: bool;
	let mut v548: R<1>;
	let mut v551: R<1>;
	let mut v552: R<1>;
	let mut v553: bool;
	let mut v539: R<1>;
	let mut v731: R<1>;
	let mut v732: R<1>;
	let mut v733: bool;
	let mut v1507: R<1>;
	let mut v1508: R<1>;
	let mut v1509: R<1>;
	let mut v1510: R<1>;
	let mut v1511: R<1>;
	let mut v1513: R<1>;
	let mut v1514: R<1>;
	let mut v1515: R<1>;
	let mut v1516: R<1>;
	let mut v1517: R<1>;
	let mut v1518: bool;
	let mut v1554: u32;
	let mut v513: R<1>;
	let mut v514: R<1>;
	let mut v515: R<1>;
	let mut v520: u32;
	let mut v521: bool;
	let mut v531: u32;
	let mut v556: u64;
	let mut v560: R<1>;
	let mut v561: R<1>;
	let mut v562: R<1>;
	let mut v563: R<1>;
	let mut v564: bool;
	let mut v541: R<1>;
	let mut v544: R<1>;
	let mut v545: R<1>;
	let mut v546: bool;
	let mut v737: R<1>;
	let mut v738: R<1>;
	let mut v739: R<1>;
	let mut v740: R<1>;
	let mut v741: R<1>;
	let mut v742: R<1>;
	let mut v1522: R<1>;
	let mut v1524: R<1>;
	let mut v1530: R<1>;
	let mut v1536: R<1>;
	let mut v1538: R<2>;
	let mut v1539: R<2>;
	let mut v1544: R<1>;
	let mut v1546: R<2>;
	let mut v1547: R<2>;
	let mut v523: R<1>;
	let mut v524: R<1>;
	let mut v527: R<1>;
	let mut v567: u32;
	let mut v570: bool;
	let mut v747: R<1>;
	let mut v750: R<1>;
	let mut v743: R<1>;
	let mut v744: bool;
	let mut v528: R<1>;
	let mut v529: R<1>;
	let mut v574: R<1>;
	let mut v577: R<1>;
	let mut v751: R<1>;
	let mut v752: R<1>;
	let mut v754: R<1>;
	let mut v755: R<1>;
	let mut v756: R<1>;
	let mut v757: R<1>;
	let mut v759: R<1>;
	let mut v760: R<1>;
	let mut v763: R<1>;
	let mut v765: R<1>;
	let mut v766: u32;
	let mut v767: R<1>;
	let mut v768: R<1>;
	let mut v769: R<1>;
	let mut v770: R<1>;
	let mut v771: R<1>;
	let mut v1327: u32;
	let mut v578: R<1>;
	let mut v579: R<1>;
	let mut v580: R<1>;
	let mut v582: R<1>;
	let mut v585: R<1>;
	let mut v586: bool;
	let mut v772: bool;
	let mut v588: R<1>;
	let mut v589: R<1>;
	let mut v592: R<1>;
	let mut v783: R<1>;
	let mut v784: R<1>;
	let mut v785: bool;
	let mut v774: R<1>;
	let mut v775: R<1>;
	let mut v776: R<1>;
	let mut v777: R<1>;
	let mut v778: R<1>;
	let mut v593: R<2>;
	let mut v594: R<1>;
	let mut v596: R<1>;
	let mut v599: R<1>;
	let mut v600: R<1>;
	let mut v601: bool;
	let mut v788: R<2>;
	let mut v790: R<1>;
	let mut v792: R<1>;
	let mut v793: R<1>;
	let mut v794: R<1>;
	let mut v795: R<1>;
	let mut v796: R<1>;
	let mut v797: bool;
	let mut v779: R<1>;
	let mut v780: bool;
	let mut v603: R<1>;
	let mut v606: R<1>;
	let mut v607: u32;
	let mut v608: R<1>;
	let mut v800: R<2>;
	let mut v801: R<2>;
	let mut v802: R<1>;
	let mut v804: R<1>;
	let mut v805: R<1>;
	let mut v806: R<1>;
	let mut v807: R<1>;
	let mut v808: R<1>;
	let mut v809: bool;
	let mut v812: R<1>;
	let mut v813: R<1>;
	let mut v814: R<1>;
	let mut v815: R<1>;
	let mut v843: R<1>;
	let mut v844: R<1>;
	let mut v845: bool;
	let mut v609: bool;
	let mut v819: R<1>;
	let mut v820: R<1>;
	let mut v821: R<1>;
	let mut v822: bool;
	let mut v816: R<1>;
	let mut v817: bool;
	let mut v848: R<1>;
	let mut v849: R<1>;
	let mut v852: R<1>;
	let mut v611: bool;
	let mut v825: R<2>;
	let mut v826: R<1>;
	let mut v828: R<1>;
	let mut v831: R<1>;
	let mut v840: u32;
	let mut v853: R<1>;
	let mut v854: bool;
	let mut v615: R<1>;
	let mut v618: R<1>;
	let mut v832: R<1>;
	let mut v833: R<1>;
	let mut v834: R<1>;
	let mut v836: R<1>;
	let mut v837: R<1>;
	let mut v838: R<1>;
	let mut v863: R<1>;
	let mut v864: u32;
	let mut v865: R<1>;
	let mut v858: R<1>;
	let mut v859: R<1>;
	let mut v860: R<1>;
	let mut v861: R<1>;
	let mut v619: R<1>;
	let mut v620: R<1>;
	let mut v621: bool;
	let mut v866: bool;
	let mut v626: u8;
	let mut v627: u32;
	let mut v628: R<1>;
	let mut v629: R<1>;
	let mut v630: R<1>;
	let mut v631: R<1>;
	let mut v632: bool;
	let mut v887: bool;
	let mut v868: R<1>;
	let mut v926: R<1>;
	let mut v927: R<1>;
	let mut v928: R<1>;
	let mut v931: R<1>;
	let mut v932: R<1>;
	let mut v933: R<1>;
	let mut v934: R<1>;
	let mut v935: R<1>;
	let mut v936: R<1>;
	let mut v937: R<1>;
	let mut v939: R<1>;
	let mut v941: R<1>;
	let mut v942: R<1>;
	let mut v944: R<1>;
	let mut v945: R<1>;
	let mut v946: bool;
	let mut v949: R<1>;
	let mut v950: R<1>;
	let mut v951: R<1>;
	let mut v952: R<1>;
	let mut v953: R<1>;
	let mut v637: R<2>;
	let mut v891: R<1>;
	let mut v894: R<1>;
	let mut v869: R<1>;
	let mut v871: R<1>;
	let mut v872: R<1>;
	let mut v873: R<1>;
	let mut v874: R<1>;
	let mut v875: R<1>;
	let mut v876: R<1>;
	let mut v878: R<1>;
	let mut v879: R<1>;
	let mut v880: R<1>;
	let mut v881: R<1>;
	let mut v882: R<1>;
	let mut v883: R<1>;
	let mut v884: R<1>;
	let mut v885: R<1>;
	let mut v958: R<1>;
	let mut v961: R<1>;
	let mut v962: R<1>;
	let mut v963: R<1>;
	let mut v964: bool;
	let mut v954: R<1>;
	let mut v955: R<1>;
	let mut v956: bool;
	let mut v657: R<1>;
	let mut v660: R<1>;
	let mut v638: R<2>;
	let mut v639: u64;
	let mut v643: R<1>;
	let mut v645: R<1>;
	let mut v647: R<1>;
	let mut v650: R<1>;
	let mut v651: R<1>;
	let mut v652: R<1>;
	let mut v653: R<1>;
	let mut v654: bool;
	let mut v895: R<1>;
	let mut v896: R<1>;
	let mut v897: bool;
	let mut v967: R<1>;
	let mut v968: R<1>;
	let mut v969: bool;
	let mut v972: R<1>;
	let mut v1002: R<1>;
	let mut v1005: R<1>;
	let mut v1006: R<1>;
	let mut v1007: bool;
	let mut v661: R<1>;
	let mut v662: R<1>;
	let mut v663: R<1>;
	let mut v668: u32;
	let mut v669: bool;
	let mut v678: u32;
	let mut v903: u64;
	let mut v904: u32;
	let mut v906: bool;
	let mut v986: R<1>;
	let mut v987: R<1>;
	let mut v988: R<1>;
	let mut v989: bool;
	let mut v992: R<1>;
	let mut v975: R<1>;
	let mut v976: R<1>;
	let mut v977: R<1>;
	let mut v978: R<1>;
	let mut v981: R<1>;
	let mut v982: R<1>;
	let mut v984: R<1>;
	let mut v1011: R<1>;
	let mut v1012: R<1>;
	let mut v1013: bool;
	let mut v1016: R<1>;
	let mut v1017: R<1>;
	let mut v671: R<1>;
	let mut v672: R<1>;
	let mut v675: R<1>;
	let mut v909: u32;
	let mut v912: R<1>;
	let mut v915: R<1>;
	let mut v995: R<1>;
	let mut v996: R<1>;
	let mut v999: R<1>;
	let mut v993: R<1>;
	let mut v1069: R<1>;
	let mut v1070: R<1>;
	let mut v1072: R<1>;
	let mut v1073: R<1>;
	let mut v1075: R<1>;
	let mut v1076: R<1>;
	let mut v1080: R<1>;
	let mut v1083: R<1>;
	let mut v1019: R<1>;
	let mut v1025: R<1>;
	let mut v1027: R<2>;
	let mut v1032: R<1>;
	let mut v1038: R<1>;
	let mut v1040: R<2>;
	let mut v1042: R<1>;
	let mut v1048: R<1>;
	let mut v1050: R<2>;
	let mut v1051: R<2>;
	let mut v1056: R<1>;
	let mut v1058: R<2>;
	let mut v1063: R<1>;
	let mut v1182: R<1>;
	let mut v1183: u32;
	let mut v1184: R<1>;
	let mut v676: R<2>;
	let mut v916: R<1>;
	let mut v917: R<1>;
	let mut v918: R<1>;
	let mut v919: R<1>;
	let mut v920: bool;
	let mut v1000: R<1>;
	let mut v1085: R<1>;
	let mut v1086: R<1>;
	let mut v1087: bool;
	let mut v1185: bool;
	let mut v922: u32;
	let mut v1089: R<2>;
	let mut v1091: R<1>;
	let mut v1092: R<1>;
	let mut v1093: R<1>;
	let mut v1094: R<1>;
	let mut v1095: bool;
	let mut v1098: R<1>;
	let mut v1204: R<1>;
	let mut v1205: R<1>;
	let mut v1206: bool;
	let mut v1187: R<1>;
	let mut v1105: R<2>;
	let mut v1106: R<2>;
	let mut v1107: R<1>;
	let mut v1109: R<1>;
	let mut v1112: R<1>;
	let mut v1100: R<1>;
	let mut v1101: R<1>;
	let mut v1102: R<1>;
	let mut v1103: bool;
	let mut v1209: R<2>;
	let mut v1211: R<1>;
	let mut v1212: R<2>;
	let mut v1213: R<2>;
	let mut v1214: R<1>;
	let mut v1215: R<1>;
	let mut v1217: R<1>;
	let mut v1219: R<1>;
	let mut v1221: R<2>;
	let mut v1224: R<1>;
	let mut v1225: R<1>;
	let mut v1226: bool;
	let mut v1190: R<1>;
	let mut v1197: R<1>;
	let mut v1199: R<1>;
	let mut v1200: R<1>;
	let mut v1201: R<1>;
	let mut v1113: R<1>;
	let mut v1114: R<1>;
	let mut v1115: bool;
	let mut v1164: R<1>;
	let mut v1167: R<1>;
	let mut v1229: R<2>;
	let mut v1230: R<1>;
	let mut v1231: R<1>;
	let mut v1234: R<1>;
	let mut v1235: R<1>;
	let mut v1236: R<1>;
	let mut v1237: R<1>;
	let mut v1240: R<1>;
	let mut v1242: R<2>;
	let mut v1243: R<1>;
	let mut v1244: R<1>;
	let mut v1245: bool;
	let mut v1248: R<1>;
	let mut v1249: R<1>;
	let mut v1117: R<2>;
	let mut v1118: R<2>;
	let mut v1119: R<1>;
	let mut v1121: R<1>;
	let mut v1122: R<1>;
	let mut v1123: bool;
	let mut v1172: R<1>;
	let mut v1173: R<1>;
	let mut v1174: R<1>;
	let mut v1175: R<1>;
	let mut v1176: R<1>;
	let mut v1177: R<1>;
	let mut v1178: R<1>;
	let mut v1288: R<1>;
	let mut v1289: R<1>;
	let mut v1290: R<1>;
	let mut v1291: R<1>;
	let mut v1292: R<1>;
	let mut v1293: R<1>;
	let mut v1294: bool;
	let mut v1250: R<1>;
	let mut v1252: R<1>;
	let mut v1255: R<1>;
	let mut v1256: R<1>;
	let mut v1259: R<1>;
	let mut v1263: R<1>;
	let mut v1269: R<1>;
	let mut v1271: R<2>;
	let mut v1272: R<2>;
	let mut v1277: R<1>;
	let mut v1279: R<2>;
	let mut v1280: R<2>;
	let mut v1285: R<1>;
	let mut v1286: bool;
	let mut v1128: R<1>;
	let mut v1131: R<1>;
	let mut v1133: R<1>;
	let mut v1134: R<1>;
	let mut v1135: R<1>;
	let mut v1136: R<1>;
	let mut v1137: bool;
	let mut v1298: R<1>;
	let mut v1301: R<1>;
	let mut v1302: R<1>;
	let mut v1303: R<1>;
	let mut v1304: bool;
	let mut v1324: u32;
	let mut v1141: R<1>;
	let mut v1143: R<1>;
	let mut v1144: R<1>;
	let mut v1146: R<1>;
	let mut v1147: R<1>;
	let mut v1149: R<1>;
	let mut v1150: R<1>;
	let mut v1155: R<1>;
	let mut v1158: R<1>;
	let mut v1307: R<1>;
	let mut v1310: R<1>;
	let mut v1159: R<1>;
	let mut v1160: R<1>;
	let mut v1161: R<1>;
	let mut v1311: bool;
	let mut v1314: R<1>;
	let mut v1315: R<1>;
	let mut v1318: R<1>;
	let mut v1321: R<1>;
	'b4: {
		v24 = k;
		v35 = R([vdupq_n_u32(0); 1]);
		v37 = 0u32;
		v43 = 0i64;
		v60 = (((a0.wrapping_add(176u64) as u64)) as *const u32).read_unaligned();
		v62 = (((a0.wrapping_add(180u64) as u64)) as *const u32).read_unaligned();
		v64 = (((a0.wrapping_add(204u64) as u64)) as *const u32).read_unaligned();
		v65 = ia318614f02f3edfd(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v24, a0, a2);
		v67 = ceq_r(v65, splat(4294967295u32 as u32));
		v68 = and_r(v24, v67);
		v69 = bic_r(v24, v68);
		v70 = any(&v69);
		if v70 {
			v72 = ic2f2c771142d98f6(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v69, a0, v60, a2, 0u32);
			v73 = ic2f2c771142d98f6(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v69, a0, v60, a2, 1u32);
			v74 = ic2f2c771142d98f6(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v69, a0, v60, a2, 2u32);
			v75 = idb46dbfab28594bc(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v69, a0, a1, v72, v73);
			v77 = (((a1.wrapping_add(436u64) as u64)) as *const u32).read_unaligned();
			v78 = (v77 as i64);
			v80 = (((a1.wrapping_add(432u64) as u64)) as *const u32).read_unaligned();
			v81 = (v80 as i64);
			v83 = (((a1.wrapping_add(440u64) as u64)) as *const u32).read_unaligned();
			v84 = (v83 as i64);
			v85 = fla((cx.fp as u64).wrapping_add(12544), 4);
			v86 = id607ea762999671f(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v69, a0, v72, v73, true, (0i64 as i64), (0i64 as i64));
			{ let i = words1(iota(0)); stj_u32(v69, v86, |j| (((cx.fp as u64).wrapping_add(12544)).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
			(v92, v93, v94, v95, v96, v97, v98, v99) = (v69, splat64((0i64 as i64) as u64), splat64((0i64 as i64) as u64), splat(if true { u32::MAX } else { 0 }), splat(0u32 as u32), splat(4294967295u32 as u32), splat(0u32 as u32), splat(4294967295u32 as u32));
			'l3: loop {
				'b9: {
					v100 = any(&v92);
					if v100 {
						v132 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64).wrapping_add(12544)) as *const u32).add(8 * r))));
						v134 = cne_r(v132, splat(4294967295u32 as u32));
						v135 = and_r(v92, v134);
						v136 = any(&v135);
						if v136 {
							'b14: {
								v139 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64).wrapping_add(12544)) as *const u32).add(8 * r))));
								v140 = ic2f2c771142d98f6(Cx { fp: cx.fp.wrapping_add(28160), ..cx }, v135, a0, v62, v139, 2u32);
								v141 = bsl_w(v135, v140, v93);
								v142 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64).wrapping_add(12544)) as *const u32).add(8 * r))));
								v143 = ic2f2c771142d98f6(Cx { fp: cx.fp.wrapping_add(28160), ..cx }, v135, a0, v62, v142, 3u32);
								v144 = bsl_w(v135, v143, v94);
								v145 = bsl_r(v135, splat(if false { u32::MAX } else { 0 }), v95);
								v146 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64).wrapping_add(12544)) as *const u32).add(8 * r))));
								v147 = ic2f2c771142d98f6(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v135, a0, v62, v146, 4u32);
								v148 = i913400b47f162fd8(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v135, splat64(a1 as u64), v147);
								v150 = ceq_r(v148, R([vdupq_n_u32(0); 1]));
								v151 = and_r(v135, v150);
								v153 = bsl_r(v151, add_r(v96, splat(1u32 as u32)), v96);
								v154 = (a3 > 0u32);
								if v154 {
									v158 = bsl_r(v151, ceq_r(v153, splat(a3 as u32)), splat(if v154 { u32::MAX } else { 0 }));
									v161 = v158;
									break 'b14;
								} else {
									v161 = splat(if v154 { u32::MAX } else { 0 });
									break 'b14;
								}
							}
							v162 = v161;
							v163 = and_r(v151, v162);
							v164 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64).wrapping_add(12544)) as *const u32).add(8 * r))));
							v165 = bsl_r(v163, v164, v97);
							v166 = bsl_r(v163, v98, v99);
							v168 = bsl_r(v135, add_r(v98, splat(1u32 as u32)), v98);
							v169 = bic_r(v135, v68);
							v170 = any(&v169);
							if v170 {
								v172 = i177cc3217e80decc(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v169, a0, v72, v73, v145, v141, v144);
								{ let i = words1(iota(0)); stj_u32(v169, v172, |j| (((cx.fp as u64).wrapping_add(12544)).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
								(v92, v93, v94, v95, v96, v97, v98, v99) = (v169, v141, v144, v145, v153, v165, v168, v166);
								continue 'l3;
							} else {
								(v102, v103, v104, v105) = (v153, v166, v168, v165);
								break 'b9;
							}
						} else {
							(v102, v103, v104, v105) = (v96, v99, v98, v97);
							break 'b9;
						}
					} else {
						(v102, v103, v104, v105) = (v96, v99, v98, v97);
						break 'b9;
					}
				}
				'b15: {
					v106 = ceq_r(v75, R([vdupq_n_u32(0); 1]));
					v109 = and_r(v106, ceq_r(splat(a3 as u32), add_r(v102, splat(1u32 as u32))));
					v110 = ((-1i64 as i32) as i64);
					v111 = i7d34655cd5b7fb0b(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v69, a0, v72, v73, v110, v110);
					v112 = add_r(a4, splat(0u32 as u32));
					v114 = add64(splat64(a1 as u64), cat_w(v112, R([vdupq_n_u32(0); 1])));
					{ let i = words1(v112); stj_u32(v69, (lo::<1, 2>(v72)), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
					v117 = add_r(a4, splat(4u32 as u32));
					v119 = add64(splat64(a1 as u64), cat_w(v117, R([vdupq_n_u32(0); 1])));
					{ let i = words1(v117); stj_u32(v69, (lo::<1, 2>(v73)), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
					v122 = add_r(a4, splat(8u32 as u32));
					v124 = add64(splat64(a1 as u64), cat_w(v122, R([vdupq_n_u32(0); 1])));
					v125 = lo::<1, 2>(v74);
					{ let i = words1(v122); stj_u32(v69, v125, |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
					v127 = add_r(a4, splat(12u32 as u32));
					v129 = add64(splat64(a1 as u64), cat_w(v127, R([vdupq_n_u32(0); 1])));
					if ((v64 == 4294967295u32)) {
						v178 = splat(4294967295u32 as u32);
						break 'b15;
					} else {
						if v70 {
							v225 = ie988a5f3f4b5f965(Cx { fp: cx.fp.wrapping_add(28672), ..cx }, v69, a0, v64, 0u32, v72);
							v227 = ceq_r(v225, splat(4294967295u32 as u32));
							v228 = bic_r(v69, v227);
							v229 = any(&v228);
							if v229 {
								v232 = ic2f2c771142d98f6(Cx { fp: cx.fp.wrapping_add(28672), ..cx }, v228, a0, v64, v225, 1u32);
								v234 = bsl_r(v228, (lo::<1, 2>(v232)), splat(4294967295u32 as u32));
								v178 = v234;
								break 'b15;
							} else {
								v178 = splat(4294967295u32 as u32);
								break 'b15;
							}
						} else {
							v178 = splat(v37 as u32);
							break 'b15;
						}
					}
				}
				'b25: {
					{ let i = words1(v127); stj_u32(v69, v178, |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
					v180 = add_r(a4, splat(16u32 as u32));
					{ let i = words1(v180); stj_u32(v69, v103, |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
					v184 = add_r(a4, splat(20u32 as u32));
					v186 = add64(splat64(a1 as u64), cat_w(v184, R([vdupq_n_u32(0); 1])));
					v187 = v75;
					v188 = bic_r(v69, v187);
					v189 = v109;
					v190 = bic_r(v188, v189);
					{ let i = words1(v184); stj_u32(v69, bsl_r(v188, bsl_r(v190, splat(1u32 as u32), splat(2u32 as u32)), splat(0u32 as u32)), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
					v194 = add_r(a4, splat(24u32 as u32));
					v196 = add64(splat64(a1 as u64), cat_w(v194, R([vdupq_n_u32(0); 1])));
					v197 = bic_r(v69, v189);
					{ let i = words1(v194); stj_u32(v69, add_r(v104, bsl_r(v197, splat(0u32 as u32), splat(1u32 as u32))), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
					v201 = add_r(a4, splat(28u32 as u32));
					v203 = add64(splat64(a1 as u64), cat_w(v201, R([vdupq_n_u32(0); 1])));
					{ let i = words1(v201); stj_u32(v69, splat(0u32 as u32), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
					v205 = add_r(a4, splat(32u32 as u32));
					{ let i = words1(v205); stj_u32(v69, v111, |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
					v209 = add_r(a4, splat(36u32 as u32));
					{ let i = words1(v209); stj_u32(v69, a2, |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
					v213 = add_r(a4, splat(40u32 as u32));
					{ let i = words1(v213); stj_u32(v69, splat(a3 as u32), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
					v217 = add_r(a4, splat(44u32 as u32));
					{ let i = words1(v217); stj_u32(v69, splat(0u32 as u32), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
					{ let i = words1(iota(0)); stj_u32(v69, splat(0u32 as u32), |j| (((cx.fp as u64).wrapping_add(12544)).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
					v222 = and_r(v69, v189);
					v223 = any(&v222);
					if v223 {
						v237 = add_r(a4, splat(48u32 as u32));
						{ let i = words1(v237); stj_u32(v222, splat(7u32 as u32), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
						v241 = add_r(a4, splat(52u32 as u32));
						{ let i = words1(v241); stj_u32(v222, v125, |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
						v245 = add_r(a4, splat(56u32 as u32));
						{ let i = words1(v245); stj_u32(v222, v111, |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
						v249 = add_r(a4, splat(60u32 as u32));
						{ let i = words1(v249); stj_u32(v222, splat(511u32 as u32), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
						v253 = add_r(a4, splat(64u32 as u32));
						{ let i = words1(v253); stj_u32(v222, splat(4294967295u32 as u32), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
						v257 = add_r(a4, splat(68u32 as u32));
						{ let i = words1(v257); stj_u32(v222, splat(4294967295u32 as u32), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
						v261 = add_r(a4, splat(72u32 as u32));
						{ let i = words1(v261); stj_u32(v222, splat(0u32 as u32), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
						(v274, v275, v276, v277, v278) = (v222, 0u32, splat(0u32 as u32), v68, splat(0u32 as u32));
						'l24: loop {
							'b32: {
								v279 = any(&v274);
								if v279 {
									v288 = clt_r(splat(v275 as u32), v111);
									v289 = and_r(v274, v288);
									v290 = any(&v289);
									if v290 {
										'b42: {
											v294 = icf207c10b5b2b4e8(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v289, a0, v72, v73, v110, v110, ((v275 as i64)));
											v296 = ceq_r(v294, splat(4294967295u32 as u32));
											v297 = and_r(v289, v296);
											v298 = bsl_r(v297, splat(8u32 as u32), v276);
											v299 = orr_r(v277, v297);
											v300 = bic_r(v289, v299);
											v301 = any(&v300);
											if v301 {
												'b48: {
													v304 = cat_w(v294, R([vdupq_n_u32(0); 1]));
													v305 = fla((cx.fp as u64).wrapping_add(14080), 8);
													v306 = i97a8947ee13eed71(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v300, splat64(a0 as u64), v72, v304, v305);
													v308 = 20u32.wrapping_add(4u32.wrapping_mul(v275));
													v309 = 4u32.wrapping_mul(v308);
													v310 = add_r(a4, splat(v309 as u32));
													v312 = add64(splat64(a1 as u64), cat_w(v310, R([vdupq_n_u32(0); 1])));
													{ let i = words1(v310); stj_u32(v300, splat(0u32 as u32), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
													v315 = ceq_r(v306, splat(1u32 as u32));
													v316 = and_r(v300, v315);
													v317 = bic_r(v300, v315);
													v318 = any(&v316);
													if v318 {
														v327 = ld64n((cx.fp as u64).wrapping_add(14080) as u64);
														v328 = if123f50f16327a66(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v316, a1, a4, v308, v327);
														v330 = cne_r(v328, splat(4294967295u32 as u32));
														v331 = and_r(v316, v330);
														v332 = bic_r(v316, v330);
														v333 = bsl_r(v331, splat(3u32 as u32), v306);
														v336 = add_r(a4, mul_r(splat(4u32 as u32), add_r(v328, splat(1u32 as u32))));
														v339 = ld_u32(base_on(&v331, 0u64.wrapping_add((a1 as u64))), ix_on(v331, v336), 1);
														v340 = bsl_r(v331, v339, splat(0u32 as u32));
														v341 = any(&v332);
														if v341 {
															v362 = bsl_r(v332, splat(((65024u32 | v275.wrapping_shl(16u32 as u32))) as u32), v340);
															(v344, v345) = (v333, v362);
															break 'b48;
														} else {
															(v344, v345) = (v333, v340);
															break 'b48;
														}
													} else {
														(v344, v345) = (v306, splat(0u32 as u32));
														break 'b48;
													}
												}
												v347 = ceq_r(v344, splat(6u32 as u32));
												v348 = and_r(v317, v347);
												v349 = bic_r(v317, v347);
												v350 = bsl_r(v348, splat(6u32 as u32), v298);
												v351 = orr_r(v299, v348);
												v353 = ceq_r(v344, splat(0u32 as u32));
												v354 = and_r(v349, v353);
												v355 = bsl_r(v354, splat(8u32 as u32), v350);
												v356 = orr_r(v351, v354);
												v357 = bic_r(v300, v356);
												v358 = any(&v357);
												if v358 {
													v365 = ceq_r(v344, splat(4u32 as u32));
													v368 = orr_r(v365, ceq_r(v344, splat(5u32 as u32)));
													v369 = and_r(v357, v368);
													v372 = bsl_r(v369, orr_r(v278, splat(1u32.wrapping_shl(v275 as u32) as u32)), v278);
													{ let i = words1(v310); stj_u32(v357, v344, |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
													v375 = 4u32.wrapping_mul(v308.wrapping_add(1u32));
													v376 = add_r(a4, splat(v375 as u32));
													{ let i = words1(v376); stj_u32(v357, v345, |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
													v381 = 4u32.wrapping_mul(v308.wrapping_add(2u32));
													v382 = add_r(a4, splat(v381 as u32));
													v384 = add64(splat64(a1 as u64), cat_w(v382, R([vdupq_n_u32(0); 1])));
													v385 = ld64n((cx.fp as u64).wrapping_add(14080) as u64);
													{ let i = words1(v382); stj_u32(v357, (lo::<1, 2>(v385)), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
													v389 = 4u32.wrapping_mul(v308.wrapping_add(3u32));
													v390 = add_r(a4, splat(v389 as u32));
													v392 = add64(splat64(a1 as u64), cat_w(v390, R([vdupq_n_u32(0); 1])));
													v393 = ld64n((cx.fp as u64).wrapping_add(14080) as u64);
													{ let i = words1(v390); stj_u32(v357, (lo::<1, 2>(shr64(v393, (32u64 as u32) % 64))), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
													(v321, v322, v323) = (v356, v355, v372);
													break 'b42;
												} else {
													(v321, v322, v323) = (v356, v355, v278);
													break 'b42;
												}
											} else {
												(v321, v322, v323) = (v299, v298, v278);
												break 'b42;
											}
										}
										v324 = bic_r(v289, v321);
										v325 = any(&v324);
										if v325 {
											v400 = v275.wrapping_add(1u32);
											(v274, v275, v276, v277, v278) = (v324, v400, v322, v321, v323);
											continue 'l24;
										} else {
											(v281, v282, v283) = (v321, v323, v322);
											break 'b32;
										}
									} else {
										(v281, v282, v283) = (v277, v278, v276);
										break 'b32;
									}
								} else {
									(v281, v282, v283) = (v277, v278, v276);
									break 'b32;
								}
							}
							v284 = bic_r(v222, v281);
							v285 = any(&v284);
							if v285 {
								v403 = add_r(a4, splat(76u32 as u32));
								{ let i = words1(v403); stj_u32(v284, v282, |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
								v410 = bsl_r(v284, add_r(splat(12u32 as u32), add_r(splat(8u32 as u32), mul_r(splat(4u32 as u32), v111))), splat(12u32 as u32));
								{ let i = words1(iota(0)); stj_u32(v284, splat(1u32 as u32), |j| (((cx.fp as u64).wrapping_add(12544)).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
								v412 = bsl_r(v284, splat(if false { u32::MAX } else { 0 }), splat(if true { u32::MAX } else { 0 }));
								(v267, v268, v269, v270) = (v281, v410, v283, v412);
								break 'b25;
							} else {
								(v267, v268, v269, v270) = (v281, splat(12u32 as u32), v283, splat(if true { u32::MAX } else { 0 }));
								break 'b25;
							}
						}
					} else {
						(v267, v268, v269, v270) = (v68, splat(12u32 as u32), splat(0u32 as u32), splat(if true { u32::MAX } else { 0 }));
						break 'b25;
					}
				}
				v271 = bic_r(v69, v267);
				v272 = any(&v271);
				if v272 {
					(v417, v418, v419, v420, v421, v422, v423, v424, v425) = (v271, 0u32, splat64(0u64 as u64), v268, v267, v269, splat(v37 as u32), splat(v37 as u32), v270);
					'l33: loop {
						'b45: {
							v426 = any(&v417);
							if v426 {
								v435 = clt_r(splat(v418 as u32), v104);
								v436 = and_r(v417, v435);
								v437 = any(&v436);
								if v437 {
									'b57: {
										v440 = (v418 == 0u32);
										if v440 {
											v444 = bsl_r(v436, cne_r(v105, splat(4294967295u32 as u32)), splat(if v440 { u32::MAX } else { 0 }));
											v447 = v444;
											break 'b57;
										} else {
											v447 = splat(if v440 { u32::MAX } else { 0 });
											break 'b57;
										}
									}
									'b65: {
										v448 = v447;
										v449 = and_r(v436, v448);
										v450 = bic_r(v436, v448);
										v451 = bsl_r(v449, v103, splat(4294967295u32 as u32));
										v452 = any(&v450);
										if v452 {
											'b68: {
												v454 = (v418 > 0u32);
												if v454 {
													v468 = splat(if v454 { u32::MAX } else { 0 });
													break 'b68;
												} else {
													v466 = bsl_r(v450, cne_r(v105, splat(4294967295u32 as u32)), splat(if v454 { u32::MAX } else { 0 }));
													v468 = v466;
													break 'b68;
												}
											}
											v469 = orr_r(v468, v109);
											(v471, v472, v473) = (v450, 0u32, v451);
											'l72: loop {
												'b85: {
													v474 = any(&v471);
													if v474 {
														v480 = clt_r(splat(v472 as u32), v104);
														v484 = and_r(and_r(v480, ceq_r(v473, splat(4294967295u32 as u32))), v469);
														v485 = and_r(v471, v484);
														v486 = any(&v485);
														if v486 {
															'b101: {
																v489 = (v472 as u64);
																v492 = eq64(and_r(shr64(v419, (v489 as u32) % 64), splat64(1u64 as u64)), splat64(0u64 as u64));
																v493 = v492;
																v494 = and_r(v485, v493);
																v495 = any(&v494);
																if v495 {
																	'b108: {
																		v498 = (a7 != 4294967295u32);
																		if v498 {
																			v509 = bsl_r(v494, splat(if ((v472 < 64u32)) { u32::MAX } else { 0 }), splat(if v498 { u32::MAX } else { 0 }));
																			v512 = v509;
																			break 'b108;
																		} else {
																			v512 = splat(if v498 { u32::MAX } else { 0 });
																			break 'b108;
																		}
																	}
																	'b127: {
																		v513 = v512;
																		v514 = and_r(v494, v513);
																		v515 = bic_r(v494, v513);
																		v520 = (((base_on(&v514, (a5.wrapping_add(((a7.wrapping_add(4u32.wrapping_mul(v472)) as u64))) as u64)) as u64)) as *const u32).read_unaligned();
																		v521 = any(&v515);
																		if v521 {
																			v523 = i0d4b93dfb493d629(Cx { fp: cx.fp.wrapping_add(29184), ..cx }, v515, a0, v72, v73, splat(v472 as u32));
																			v524 = bsl_r(v515, v523, splat(v520 as u32));
																			v527 = v524;
																			break 'b127;
																		} else {
																			v527 = splat(v520 as u32);
																			break 'b127;
																		}
																	}
																	v528 = i09a0b2304c3dd4dd(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v494, a0, a1, a4, v420, v72, v73, v527, v75, v109, v74);
																	v529 = bsl_r(v494, v528, v492);
																	v501 = v529;
																	break 'b101;
																} else {
																	v501 = v492;
																	break 'b101;
																}
															}
															v502 = v501;
															v503 = and_r(v485, v502);
															v504 = bsl_r(v503, splat(v472 as u32), v473);
															v505 = bic_r(v485, v421);
															v506 = any(&v505);
															if v506 {
																v531 = v472.wrapping_add(1u32);
																(v471, v472, v473) = (v505, v531, v504);
																continue 'l72;
															} else {
																v476 = v504;
																break 'b85;
															}
														} else {
															v476 = v473;
															break 'b85;
														}
													} else {
														v476 = v473;
														break 'b85;
													}
												}
												v477 = bic_r(v450, v421);
												v478 = cne_r(v476, splat(4294967295u32 as u32));
												(v534, v535, v536) = (v477, 0u32, v476);
												'l93: loop {
													'b113: {
														v537 = any(&v534);
														if v537 {
															v548 = clt_r(splat(v535 as u32), v104);
															v551 = and_r(v548, ceq_r(v536, splat(4294967295u32 as u32)));
															v552 = and_r(v534, v551);
															v553 = any(&v552);
															if v553 {
																v556 = (v535 as u64);
																v560 = eq64(and_r(shr64(v419, (v556 as u32) % 64), splat64(1u64 as u64)), splat64(0u64 as u64));
																v561 = and_r(v552, v560);
																v562 = bsl_r(v561, splat(v535 as u32), v536);
																v563 = bic_r(v552, v421);
																v564 = any(&v563);
																if v564 {
																	v567 = v535.wrapping_add(1u32);
																	(v534, v535, v536) = (v563, v567, v562);
																	continue 'l93;
																} else {
																	v539 = v562;
																	break 'b113;
																}
															} else {
																v539 = v536;
																break 'b113;
															}
														} else {
															v539 = v536;
															break 'b113;
														}
													}
													v541 = and_r(cne_r(v539, splat(4294967295u32 as u32)), splat(if a8 { u32::MAX } else { 0 }));
													v544 = and_r(v541, ceq_r(v478, R([vdupq_n_u32(0); 1])));
													v545 = and_r(v477, v544);
													v546 = any(&v545);
													if v546 {
														'b133: {
															v570 = (a7 != 4294967295u32);
															if v570 {
																v574 = bsl_r(v545, clt_r(v539, splat(64u32 as u32)), splat(if v570 { u32::MAX } else { 0 }));
																v577 = v574;
																break 'b133;
															} else {
																v577 = splat(if v570 { u32::MAX } else { 0 });
																break 'b133;
															}
														}
														'b139: {
															v578 = v577;
															v579 = and_r(v545, v578);
															v580 = bic_r(v545, v578);
															v582 = add_r(splat(a7 as u32), mul_r(splat(4u32 as u32), v539));
															v585 = ld_u32(base_on(&v579, 0u64.wrapping_add((a5 as u64))), ix_on(v579, v582), 1);
															v586 = any(&v580);
															if v586 {
																v588 = i0d4b93dfb493d629(Cx { fp: cx.fp.wrapping_add(29184), ..cx }, v580, a0, v72, v73, v539);
																v589 = bsl_r(v580, v588, v585);
																v592 = v589;
																break 'b139;
															} else {
																v592 = v585;
																break 'b139;
															}
														}
														v593 = ic2f2c771142d98f6(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v545, a0, v62, v592, 4u32);
														v594 = ne64(v593, splat64(v78 as u64));
														v596 = and_r(v594, ne64(v593, splat64(v81 as u64)));
														v599 = and_r(v596, ne64(v593, splat64(v84 as u64)));
														v600 = and_r(v545, v599);
														v601 = any(&v600);
														if v601 {
															v603 = bsl_r(v600, splat(4294967295u32 as u32), v539);
															(v606, v607, v608) = (v600, 0u32, v603);
															'l149: loop {
																v609 = any(&v606);
																if v609 {
																	'b167: {
																		v611 = (v607 < 64u32);
																		if v611 {
																			v615 = bsl_r(v606, ceq_r(v608, splat(4294967295u32 as u32)), splat(if v611 { u32::MAX } else { 0 }));
																			v618 = v615;
																			break 'b167;
																		} else {
																			v618 = splat(if v611 { u32::MAX } else { 0 });
																			break 'b167;
																		}
																	}
																	v619 = v618;
																	v620 = and_r(v606, v619);
																	v621 = any(&v620);
																	if v621 {
																		'b186: {
																			v626 = (((a5.wrapping_add(((a6.wrapping_add(v607) as u64))) as u64)) as *const u8).read_unaligned();
																			v627 = (v626 as u32);
																			v628 = clt_r(splat(v627 as u32), v104);
																			v629 = v628;
																			v630 = and_r(v620, v629);
																			v631 = bic_r(v620, v629);
																			v632 = any(&v630);
																			if v632 {
																				'b192: {
																					if v570 {
																						v657 = bsl_r(v630, splat(if ((v627 < 64u32)) { u32::MAX } else { 0 }), splat(if v570 { u32::MAX } else { 0 }));
																						v660 = v657;
																						break 'b192;
																					} else {
																						v660 = splat(if v570 { u32::MAX } else { 0 });
																						break 'b192;
																					}
																				}
																				'b212: {
																					v661 = v660;
																					v662 = and_r(v630, v661);
																					v663 = bic_r(v630, v661);
																					v668 = (((base_on(&v662, (a5.wrapping_add(((a7.wrapping_add(4u32.wrapping_mul(v627)) as u64))) as u64)) as u64)) as *const u32).read_unaligned();
																					v669 = any(&v663);
																					if v669 {
																						v671 = i0d4b93dfb493d629(Cx { fp: cx.fp.wrapping_add(29184), ..cx }, v663, a0, v72, v73, splat(v627 as u32));
																						v672 = bsl_r(v663, v671, splat(v668 as u32));
																						v675 = v672;
																						break 'b212;
																					} else {
																						v675 = splat(v668 as u32);
																						break 'b212;
																					}
																				}
																				v676 = ic2f2c771142d98f6(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v630, a0, v62, v675, 4u32);
																				v637 = v676;
																				break 'b186;
																			} else {
																				v637 = splat64(v43 as u64);
																				break 'b186;
																			}
																		}
																		v638 = bsl_w(v631, splat64(v78 as u64), v637);
																		v639 = (v626 as u64);
																		v643 = and_r(v628, eq64(and_r(shr64(v419, (v639 as u32) % 64), splat64(1u64 as u64)), splat64(0u64 as u64)));
																		v645 = and_r(v643, ne64(v638, splat64(v78 as u64)));
																		v647 = and_r(v645, ne64(v638, splat64(v81 as u64)));
																		v650 = and_r(v647, ne64(v638, splat64(v84 as u64)));
																		v651 = and_r(v620, v650);
																		v652 = bsl_r(v651, splat(v627 as u32), v608);
																		v653 = bic_r(v620, v421);
																		v654 = any(&v653);
																		if v654 {
																			v678 = v607.wrapping_add(1u32);
																			(v606, v607, v608) = (v653, v678, v652);
																			continue 'l149;
																		} else {
																			v457 = v652;
																			break 'b65;
																		}
																	} else {
																		v457 = v608;
																		break 'b65;
																	}
																} else {
																	v457 = v608;
																	break 'b65;
																}
															}
														} else {
															v457 = v539;
															break 'b65;
														}
													} else {
														v457 = v539;
														break 'b65;
													}
												}
											}
										} else {
											v457 = v451;
											break 'b65;
										}
									}
									'b73: {
										v461 = bsl_w(v436, orr_r(v419, shlv64(splat64(1u64 as u64), and_r(lo::<1, 2>(cat_w(v457, R([vdupq_n_u32(0); 1]))), splat(63)))), v419);
										v462 = (a7 != 4294967295u32);
										if v462 {
											v682 = bsl_r(v436, clt_r(v457, splat(64u32 as u32)), splat(if v462 { u32::MAX } else { 0 }));
											v685 = v682;
											break 'b73;
										} else {
											v685 = splat(if v462 { u32::MAX } else { 0 });
											break 'b73;
										}
									}
									'b86: {
										v686 = v685;
										v687 = and_r(v436, v686);
										v688 = bic_r(v436, v686);
										v690 = add_r(splat(a7 as u32), mul_r(splat(4u32 as u32), v457));
										v693 = ld_u32(base_on(&v687, 0u64.wrapping_add((a5 as u64))), ix_on(v687, v690), 1);
										v694 = any(&v688);
										if v694 {
											v696 = i0d4b93dfb493d629(Cx { fp: cx.fp.wrapping_add(29184), ..cx }, v688, a0, v72, v73, v457);
											v697 = bsl_r(v688, v696, v693);
											v700 = v697;
											break 'b86;
										} else {
											v700 = v693;
											break 'b86;
										}
									}
									'b104: {
										v701 = fla((cx.fp as u64).wrapping_add(14080), 8);
										v702 = ic2f2c771142d98f6(Cx { fp: cx.fp.wrapping_add(28160), ..cx }, v436, a0, v62, v700, 2u32);
										{ let i = words1(iota(0)); stj_u64(v436, v702, |j| (((cx.fp as u64).wrapping_add(14080)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
										v704 = ic2f2c771142d98f6(Cx { fp: cx.fp.wrapping_add(28160), ..cx }, v436, a0, v62, v700, 3u32);
										v705 = ic2f2c771142d98f6(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v436, a0, v62, v700, 4u32);
										v706 = ic2f2c771142d98f6(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v436, a0, v62, v700, 5u32);
										v707 = ld64n((cx.fp as u64).wrapping_add(14080) as u64);
										v708 = i7dc88feb7b27530b(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v436, a0, v72, v73, v707, v704);
										v710 = eq64(v705, splat64(v84 as u64));
										v711 = and_r(v436, v710);
										v712 = any(&v711);
										if v712 {
											v714 = fla((cx.fp as u64).wrapping_add(15360), 4);
											{ let i = words1(iota(0)); stj_u32(v711, v420, |j| (((cx.fp as u64).wrapping_add(15360)).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
											v716 = ie7c4e1f79300679e(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v711, splat64(a0 as u64), splat64(a1 as u64), a4, v420, v72, v73, v700, v85, v714);
											v718 = cne_r(v716, splat(0u32 as u32));
											v719 = and_r(v711, v718);
											v720 = bsl_r(v719, v716, v422);
											v721 = orr_r(v421, v719);
											v722 = bic_r(v711, v721);
											v723 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64).wrapping_add(15360)) as *const u32).add(8 * r))));
											v724 = bsl_r(v722, v723, v420);
											(v727, v728, v729, v730) = (v722, v721, v724, v720);
											break 'b104;
										} else {
											(v727, v728, v729, v730) = (v35, v421, v420, v422);
											break 'b104;
										}
									}
									'b126: {
										v731 = bic_r(v436, v727);
										v732 = bic_r(v731, v728);
										v733 = any(&v732);
										if v733 {
											'b130: {
												if v440 {
													v747 = bsl_r(v732, cne_r(v105, splat(4294967295u32 as u32)), splat(if v440 { u32::MAX } else { 0 }));
													v750 = v747;
													break 'b130;
												} else {
													v750 = splat(if v440 { u32::MAX } else { 0 });
													break 'b130;
												}
											}
											v751 = ceq_r(v105, splat(4294967295u32 as u32));
											v752 = eq64(v705, splat64(v78 as u64));
											v754 = orr_r(v751, v752);
											v755 = bic_r(v732, v754);
											v756 = v750;
											v757 = bic_r(v755, v756);
											v759 = clt_r(v457, v103);
											v760 = bic_r(v757, v759);
											v763 = bsl_r(v755, bsl_r(v757, bsl_r(v760, splat(3u32 as u32), splat(4u32 as u32)), splat(2u32 as u32)), splat(0u32 as u32));
											(v765, v766, v767, v768, v769, v770, v771) = (v732, 0u32, v730, v728, splat(if false { u32::MAX } else { 0 }), splat(if false { u32::MAX } else { 0 }), v423);
											'l134: loop {
												'b142: {
													v772 = any(&v765);
													if v772 {
														v783 = clt_r(splat(v766 as u32), v708);
														v784 = and_r(v765, v783);
														v785 = any(&v784);
														if v785 {
															'b152: {
																v788 = ld64n((cx.fp as u64).wrapping_add(14080) as u64);
																v790 = i915d6dc99bc05848(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v784, a0, v72, v73, v788, v704, ((v766 as i64)));
																v792 = ceq_r(v790, splat(4294967295u32 as u32));
																v793 = and_r(v784, v792);
																v794 = bsl_r(v793, splat(8u32 as u32), v767);
																v795 = orr_r(v768, v793);
																v796 = bic_r(v784, v795);
																v797 = any(&v796);
																if v797 {
																	v800 = cat_w(v790, R([vdupq_n_u32(0); 1]));
																	v801 = fla((cx.fp as u64).wrapping_add(16896), 8);
																	v802 = i97a8947ee13eed71(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v796, splat64(a0 as u64), v72, v800, v801);
																	v804 = ceq_r(v802, splat(0u32 as u32));
																	v805 = and_r(v796, v804);
																	v806 = bsl_r(v805, splat(8u32 as u32), v794);
																	v807 = orr_r(v795, v805);
																	v808 = bic_r(v796, v807);
																	v809 = any(&v808);
																	if v809 {
																		'b164: {
																			v819 = ceq_r(v802, splat(1u32 as u32));
																			v820 = v819;
																			v821 = and_r(v808, v820);
																			v822 = any(&v821);
																			if v822 {
																				v825 = ld64n((cx.fp as u64).wrapping_add(16896) as u64);
																				v826 = id62b6102dd2a4b0c(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v821, splat64(a1 as u64), a4, v729, v825);
																				v828 = bsl_r(v821, ceq_r(v826, splat(4294967295u32 as u32)), v819);
																				v831 = v828;
																				break 'b164;
																			} else {
																				v831 = v819;
																				break 'b164;
																			}
																		}
																		v832 = v831;
																		v833 = and_r(v808, v832);
																		v834 = bsl_r(v833, splat(if true { u32::MAX } else { 0 }), v769);
																		v836 = ceq_r(v802, splat(6u32 as u32));
																		v837 = and_r(v808, v836);
																		v838 = bsl_r(v837, splat(if true { u32::MAX } else { 0 }), v770);
																		(v812, v813, v814, v815) = (v807, v806, v834, v838);
																		break 'b152;
																	} else {
																		(v812, v813, v814, v815) = (v807, v806, v769, v770);
																		break 'b152;
																	}
																} else {
																	(v812, v813, v814, v815) = (v795, v794, v769, v770);
																	break 'b152;
																}
															}
															v816 = bic_r(v784, v812);
															v817 = any(&v816);
															if v817 {
																v840 = v766.wrapping_add(1u32);
																(v765, v766, v767, v768, v769, v770, v771) = (v816, v840, v813, v812, v814, v815, v790);
																continue 'l134;
															} else {
																(v774, v775, v776, v777, v778) = (v812, v813, v814, v815, v790);
																break 'b142;
															}
														} else {
															(v774, v775, v776, v777, v778) = (v768, v767, v769, v770, v771);
															break 'b142;
														}
													} else {
														(v774, v775, v776, v777, v778) = (v768, v767, v769, v770, v771);
														break 'b142;
													}
												}
												v779 = bic_r(v732, v774);
												v780 = any(&v779);
												if v780 {
													'b161: {
														v843 = v752;
														v844 = bic_r(v779, v843);
														v845 = any(&v844);
														if v845 {
															v848 = ib92bd2f6dbeb89b9(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v844, a1, v706, v708);
															v849 = bsl_r(v844, v848, splat(4294967295u32 as u32));
															v852 = v849;
															break 'b161;
														} else {
															v852 = splat(4294967295u32 as u32);
															break 'b161;
														}
													}
													'b169: {
														v853 = and_r(v779, v843);
														v854 = any(&v853);
														if v854 {
															(v863, v864, v865) = (v853, 0u32, splat(4294967295u32 as u32));
															'l168: loop {
																'b180: {
																	v866 = any(&v863);
																	if v866 {
																		'b187: {
																			v887 = (v864 < 6u32);
																			if v887 {
																				v891 = bsl_r(v863, ceq_r(v865, splat(4294967295u32 as u32)), splat(if v887 { u32::MAX } else { 0 }));
																				v894 = v891;
																				break 'b187;
																			} else {
																				v894 = splat(if v887 { u32::MAX } else { 0 });
																				break 'b187;
																			}
																		}
																		v895 = v894;
																		v896 = and_r(v863, v895);
																		v897 = any(&v896);
																		if v897 {
																			'b213: {
																				v903 = a1.wrapping_add(((320u32.wrapping_add(4u32.wrapping_mul(7u32.wrapping_add(v864))) as u64)));
																				v904 = (((v903 as u64)) as *const u32).read_unaligned();
																				v906 = (((v904 as i64)) != (0i64 as i64));
																				if v906 {
																					v909 = (((v903 as u64)) as *const u32).read_unaligned();
																					v912 = bsl_r(v896, eq64(splat64(((v909 as i64)) as u64), v706), splat(if v906 { u32::MAX } else { 0 }));
																					v915 = v912;
																					break 'b213;
																				} else {
																					v915 = splat(if v906 { u32::MAX } else { 0 });
																					break 'b213;
																				}
																			}
																			v916 = v915;
																			v917 = and_r(v896, v916);
																			v918 = bsl_r(v917, splat(v864 as u32), v865);
																			v919 = bic_r(v896, v774);
																			v920 = any(&v919);
																			if v920 {
																				v922 = v864.wrapping_add(1u32);
																				(v863, v864, v865) = (v919, v922, v918);
																				continue 'l168;
																			} else {
																				v868 = v918;
																				break 'b180;
																			}
																		} else {
																			v868 = v865;
																			break 'b180;
																		}
																	} else {
																		v868 = v865;
																		break 'b180;
																	}
																}
																v869 = bic_r(v853, v774);
																v871 = ceq_r(v868, splat(4294967295u32 as u32));
																v872 = and_r(v869, v871);
																v873 = bsl_r(v872, splat(7u32 as u32), v775);
																v874 = orr_r(v774, v872);
																v875 = bic_r(v869, v727);
																v876 = bic_r(v875, v874);
																v878 = orr_r(v776, v777);
																v879 = and_r(v876, v878);
																v880 = bsl_r(v879, splat(5u32 as u32), v873);
																v881 = orr_r(v874, v879);
																v882 = bic_r(v876, v727);
																v883 = bic_r(v882, v881);
																v884 = bsl_r(v883, splat(5u32 as u32), v778);
																v885 = bsl_r(v883, v868, v424);
																(v858, v859, v860, v861) = (v880, v881, v884, v885);
																break 'b169;
															}
														} else {
															(v858, v859, v860, v861) = (v775, v774, v778, v424);
															break 'b169;
														}
													}
													'b183: {
														if v845 {
															v926 = eq64(v705, splat64(v81 as u64));
															v927 = and_r(v844, v926);
															v928 = bic_r(v844, v926);
															v931 = and_r(ceq_r(v750, R([vdupq_n_u32(0); 1])), v776);
															v932 = and_r(v927, v931);
															v933 = bsl_r(v932, splat(4u32 as u32), v858);
															v934 = orr_r(v859, v932);
															v935 = bic_r(v927, v727);
															v936 = bic_r(v935, v934);
															v937 = bic_r(v936, v756);
															v939 = bsl_r(v936, bsl_r(v937, splat(4u32 as u32), splat(1u32 as u32)), v860);
															v941 = ceq_r(v852, splat(4294967295u32 as u32));
															v942 = bic_r(v936, v941);
															v944 = bsl_r(v936, bsl_r(v942, v852, splat(255u32 as u32)), v861);
															v945 = bsl_r(v936, splat(1u32 as u32), splat(0u32 as u32));
															v946 = any(&v928);
															if v946 {
																'b199: {
																	v958 = and_r(v777, v106);
																	v961 = orr_r(v776, and_r(v958, ceq_r(v109, R([vdupq_n_u32(0); 1]))));
																	v962 = v961;
																	v963 = bic_r(v928, v962);
																	v964 = any(&v963);
																	if v964 {
																		'b208: {
																			v967 = v106;
																			v968 = and_r(v963, v967);
																			v969 = any(&v968);
																			if v969 {
																				'b214: {
																					v986 = eq64(v706, v74);
																					v987 = v986;
																					v988 = bic_r(v968, v987);
																					v989 = any(&v988);
																					if v989 {
																						v995 = ibebe7e8d121024e2(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v988, a0, v706);
																						v996 = bsl_r(v988, v995, v986);
																						v999 = v996;
																						break 'b214;
																					} else {
																						v999 = v986;
																						break 'b214;
																					}
																				}
																				v1000 = bsl_r(v968, v999, v106);
																				v992 = v1000;
																				break 'b208;
																			} else {
																				v992 = v106;
																				break 'b208;
																			}
																		}
																		v993 = bsl_r(v963, v992, v961);
																		v972 = v993;
																		break 'b199;
																	} else {
																		v972 = v961;
																		break 'b199;
																	}
																}
																v975 = orr_r(v750, and_r(v972, v425));
																v976 = bic_r(v928, v975);
																v977 = v972;
																v978 = bic_r(v976, v977);
																v981 = bsl_r(v928, bsl_r(v976, bsl_r(v978, splat(3u32 as u32), splat(2u32 as u32)), splat(1u32 as u32)), v939);
																v982 = bic_r(v928, v941);
																v984 = bsl_r(v928, bsl_r(v982, v852, splat(255u32 as u32)), v944);
																(v949, v950, v951, v952, v953) = (v934, v981, v984, v945, v933);
																break 'b183;
															} else {
																(v949, v950, v951, v952, v953) = (v934, v939, v944, v945, v933);
																break 'b183;
															}
														} else {
															(v949, v950, v951, v952, v953) = (v859, v860, v861, splat(0u32 as u32), v858);
															break 'b183;
														}
													}
													v954 = bic_r(v779, v727);
													v955 = bic_r(v954, v949);
													v956 = any(&v955);
													if v956 {
														'b211: {
															v1002 = ceq_r(v950, splat(1u32 as u32));
															v1005 = orr_r(v1002, ceq_r(v950, splat(2u32 as u32)));
															v1006 = and_r(v955, v1005);
															v1007 = any(&v1006);
															if v1007 {
																'b215: {
																	v1011 = ceq_r(v852, splat(4294967295u32 as u32));
																	v1012 = bic_r(v1006, v1011);
																	v1013 = any(&v1012);
																	if v1013 {
																		v1069 = ceq_r(v852, splat(2u32 as u32));
																		v1070 = bic_r(v1012, v1069);
																		v1072 = ceq_r(v852, splat(3u32 as u32));
																		v1073 = bic_r(v1070, v1072);
																		v1075 = ceq_r(v852, splat(6u32 as u32));
																		v1076 = bic_r(v1073, v1075);
																		v1080 = bsl_r(v1012, bsl_r(v1070, bsl_r(v1073, bsl_r(v1076, splat(1u32 as u32), splat(4294967295u32 as u32)), splat(2u32 as u32)), splat(3u32 as u32)), splat(4294967295u32 as u32));
																		v1083 = v1080;
																		break 'b215;
																	} else {
																		v1083 = splat(4294967295u32 as u32);
																		break 'b215;
																	}
																}
																'b225: {
																	v1085 = cne_r(v1083, splat(4294967295u32 as u32));
																	v1086 = and_r(v1006, v1085);
																	v1087 = any(&v1086);
																	if v1087 {
																		'b229: {
																			v1089 = ld64n((cx.fp as u64).wrapping_add(14080) as u64);
																			v1091 = ia50da6b46aac53eb(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v1086, a0, v72, v73, v1089, v704, cat_w(v1083, R([vdupq_n_u32(0); 1])));
																			v1092 = cne_r(v1091, splat(4294967295u32 as u32));
																			v1093 = v1092;
																			v1094 = and_r(v1086, v1093);
																			v1095 = any(&v1094);
																			if v1095 {
																				v1105 = cat_w(v1091, R([vdupq_n_u32(0); 1]));
																				v1106 = fla((cx.fp as u64).wrapping_add(18688), 8);
																				v1107 = i97a8947ee13eed71(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v1094, splat64(a0 as u64), v72, v1105, v1106);
																				v1109 = bsl_r(v1094, ceq_r(v1107, splat(1u32 as u32)), v1092);
																				v1112 = v1109;
																				break 'b229;
																			} else {
																				v1112 = v1092;
																				break 'b229;
																			}
																		}
																		v1113 = v1112;
																		v1114 = and_r(v1086, v1113);
																		v1115 = any(&v1114);
																		if v1115 {
																			v1117 = fla((cx.fp as u64).wrapping_add(18688), 8);
																			v1118 = ld64n((cx.fp as u64).wrapping_add(18688) as u64);
																			v1119 = id62b6102dd2a4b0c(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v1114, splat64(a1 as u64), a4, v729, v1118);
																			v1121 = cne_r(v1119, splat(4294967295u32 as u32));
																			v1122 = and_r(v1114, v1121);
																			v1123 = any(&v1122);
																			if v1123 {
																				'b250: {
																					v1128 = add_r(a4, mul_r(splat(4u32 as u32), add_r(v1119, splat(1u32 as u32))));
																					v1131 = ld_u32((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v1122, v1128), 1);
																					v1133 = and_r(R(core::array::from_fn(|r| vshlq_u32(v1131.0[r], vdupq_n_s32(-(((8u32 as u32) % 32) as i32))))), splat(255u32 as u32));
																					v1134 = clt_r(v1133, splat(6u32 as u32));
																					v1135 = v1134;
																					v1136 = and_r(v1122, v1135);
																					v1137 = any(&v1136);
																					if v1137 {
																						v1141 = and_r(R(core::array::from_fn(|r| vshlq_u32(v1131.0[r], vdupq_n_s32(-(((16u32 as u32) % 32) as i32))))), splat(255u32 as u32));
																						v1143 = ceq_r(v1133, splat(2u32 as u32));
																						v1144 = bic_r(v1136, v1143);
																						v1146 = ceq_r(v1133, splat(3u32 as u32));
																						v1147 = bic_r(v1144, v1146);
																						v1149 = ceq_r(v1133, splat(6u32 as u32));
																						v1150 = bic_r(v1147, v1149);
																						v1155 = bsl_r(v1136, ceq_r(v1141, bsl_r(v1144, bsl_r(v1147, bsl_r(v1150, splat(1u32 as u32), splat(4294967295u32 as u32)), splat(2u32 as u32)), splat(3u32 as u32))), v1134);
																						v1158 = v1155;
																						break 'b250;
																					} else {
																						v1158 = v1134;
																						break 'b250;
																					}
																				}
																				v1159 = v1158;
																				v1160 = and_r(v1122, v1159);
																				v1161 = bsl_r(v1160, v1131, splat(4294967295u32 as u32));
																				v1098 = v1161;
																				break 'b225;
																			} else {
																				v1098 = splat(4294967295u32 as u32);
																				break 'b225;
																			}
																		} else {
																			v1098 = splat(4294967295u32 as u32);
																			break 'b225;
																		}
																	} else {
																		v1098 = splat(4294967295u32 as u32);
																		break 'b225;
																	}
																}
																'b236: {
																	v1100 = cne_r(v1098, splat(4294967295u32 as u32));
																	v1101 = and_r(v1006, v1100);
																	v1102 = bic_r(v1006, v1100);
																	v1103 = any(&v1101);
																	if v1103 {
																		v1164 = bsl_r(v1101, and_r(v1098, splat(255u32 as u32)), splat(255u32 as u32));
																		v1167 = v1164;
																		break 'b236;
																	} else {
																		v1167 = splat(255u32 as u32);
																		break 'b236;
																	}
																}
																v1172 = orr_r(ceq_r(and_r(v75, ceq_r(v852, splat(6u32 as u32))), R([vdupq_n_u32(0); 1])), v750);
																v1173 = and_r(v1102, v1172);
																v1174 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64).wrapping_add(12544)) as *const u32).add(8 * r))));
																v1175 = bsl_r(v1173, v1174, splat(4294967295u32 as u32));
																v1176 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64).wrapping_add(12544)) as *const u32).add(8 * r))));
																v1177 = bsl_r(v1173, v1176, v1167);
																v1178 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64).wrapping_add(12544)) as *const u32).add(8 * r))));
																{ let i = words1(iota(0)); stj_u32(v1173, add_r(v1178, splat(1u32 as u32)), |j| (((cx.fp as u64).wrapping_add(12544)).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
																(v1016, v1017) = (v1175, v1177);
																break 'b211;
															} else {
																(v1016, v1017) = (splat(4294967295u32 as u32), splat(255u32 as u32));
																break 'b211;
															}
														}
														v1019 = add_r(a4, mul_r(splat(4u32 as u32), v729));
														{ let i = words1(v1019); stj_u32(v955, v950, |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
														v1025 = add_r(a4, mul_r(splat(4u32 as u32), add_r(v729, splat(1u32 as u32))));
														v1027 = add64(splat64(a1 as u64), cat_w(v1025, R([vdupq_n_u32(0); 1])));
														{ let i = words1(v1025); stj_u32(v955, (lo::<1, 2>(v706)), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
														v1032 = add_r(a4, mul_r(splat(4u32 as u32), add_r(v729, splat(2u32 as u32))));
														{ let i = words1(v1032); stj_u32(v955, v708, |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
														v1038 = add_r(a4, mul_r(splat(4u32 as u32), add_r(v729, splat(3u32 as u32))));
														v1040 = add64(splat64(a1 as u64), cat_w(v1038, R([vdupq_n_u32(0); 1])));
														v1042 = orr_r(v951, R(core::array::from_fn(|r| vshlq_u32(v763.0[r], vdupq_n_s32((((8u32 as u32) % 32) as i32))))));
														{ let i = words1(v1038); stj_u32(v955, orr_r(v1042, R(core::array::from_fn(|r| vshlq_u32(v952.0[r], vdupq_n_s32((((16u32 as u32) % 32) as i32)))))), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
														v1048 = add_r(a4, mul_r(splat(4u32 as u32), add_r(v729, splat(4u32 as u32))));
														v1050 = add64(splat64(a1 as u64), cat_w(v1048, R([vdupq_n_u32(0); 1])));
														v1051 = ld64n((cx.fp as u64).wrapping_add(14080) as u64);
														{ let i = words1(v1048); stj_u32(v955, (lo::<1, 2>(v1051)), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
														v1056 = add_r(a4, mul_r(splat(4u32 as u32), add_r(v729, splat(5u32 as u32))));
														v1058 = add64(splat64(a1 as u64), cat_w(v1056, R([vdupq_n_u32(0); 1])));
														{ let i = words1(v1056); stj_u32(v955, (lo::<1, 2>(v704)), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
														v1063 = add_r(a4, mul_r(splat(4u32 as u32), add_r(v729, splat(6u32 as u32))));
														{ let i = words1(v1063); stj_u32(v955, v1016, |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
														(v1182, v1183, v1184) = (v955, 0u32, splat(0u32 as u32));
														'l216: loop {
															'b228: {
																v1185 = any(&v1182);
																if v1185 {
																	v1204 = clt_r(splat(v1183 as u32), v708);
																	v1205 = and_r(v1182, v1204);
																	v1206 = any(&v1205);
																	if v1206 {
																		'b239: {
																			v1209 = ld64n((cx.fp as u64).wrapping_add(14080) as u64);
																			v1211 = i915d6dc99bc05848(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v1205, a0, v72, v73, v1209, v704, ((v1183 as i64)));
																			v1212 = cat_w(v1211, R([vdupq_n_u32(0); 1]));
																			v1213 = fla((cx.fp as u64).wrapping_add(18688), 8);
																			v1214 = i97a8947ee13eed71(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v1205, splat64(a0 as u64), v72, v1212, v1213);
																			v1215 = add_r(v729, splat(8u32 as u32));
																			v1217 = add_r(v1215, splat(4u32.wrapping_mul(v1183) as u32));
																			v1219 = add_r(a4, mul_r(splat(4u32 as u32), v1217));
																			v1221 = add64(splat64(a1 as u64), cat_w(v1219, R([vdupq_n_u32(0); 1])));
																			{ let i = words1(v1219); stj_u32(v1205, splat(0u32 as u32), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																			v1224 = ceq_r(v1214, splat(1u32 as u32));
																			v1225 = and_r(v1205, v1224);
																			v1226 = any(&v1225);
																			if v1226 {
																				v1229 = ld64n((cx.fp as u64).wrapping_add(18688) as u64);
																				v1230 = id62b6102dd2a4b0c(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v1225, splat64(a1 as u64), a4, v1217, v1229);
																				v1231 = cne_r(v1230, splat(4294967295u32 as u32));
																				v1234 = and_r(v1231, cge_r(v1230, v729));
																				v1235 = and_r(v1225, v1234);
																				v1236 = bic_r(v1225, v1234);
																				v1237 = bsl_r(v1235, splat(3u32 as u32), v1214);
																				v1240 = add_r(a4, mul_r(splat(4u32 as u32), add_r(v1230, splat(1u32 as u32))));
																				v1242 = add64(splat64(a1 as u64), cat_w(v1240, R([vdupq_n_u32(0); 1])));
																				v1243 = ld_u32(base_on(&v1235, 0u64.wrapping_add((a1 as u64))), ix_on(v1235, v1240), 1);
																				v1244 = bsl_r(v1235, v1243, splat(0u32 as u32));
																				v1245 = any(&v1236);
																				if v1245 {
																					v1288 = v1231;
																					v1289 = and_r(v1236, v1288);
																					v1290 = bic_r(v1236, v1288);
																					v1291 = bsl_r(v1289, splat(2u32 as u32), v1237);
																					v1292 = ld_u32(base_on(&v1289, 0u64.wrapping_add((a1 as u64))), ix_on(v1289, v1240), 1);
																					v1293 = bsl_r(v1289, v1292, v1244);
																					v1294 = any(&v1290);
																					if v1294 {
																						'b251: {
																							v1298 = and_r(v75, cne_r(v852, splat(4294967295u32 as u32)));
																							v1301 = and_r(v1298, splat(if ((v1183 == 0u32)) { u32::MAX } else { 0 }));
																							v1302 = and_r(v1290, v1301);
																							v1303 = bic_r(v1290, v1301);
																							v1304 = any(&v1302);
																							if v1304 {
																								v1307 = bsl_r(v1302, splat(65535u32 as u32), v1293);
																								v1310 = v1307;
																								break 'b251;
																							} else {
																								v1310 = v1293;
																								break 'b251;
																							}
																						}
																						v1311 = any(&v1303);
																						if v1311 {
																							v1314 = ceq_r(v852, splat(4294967295u32 as u32));
																							v1315 = bic_r(v1303, v1314);
																							v1318 = orr_r(v1017, R(core::array::from_fn(|r| vshlq_u32(bsl_r(v1315, v852, splat(254u32 as u32)).0[r], vdupq_n_s32((((8u32 as u32) % 32) as i32))))));
																							v1321 = bsl_r(v1303, orr_r(v1318, splat(v1183.wrapping_shl(16u32 as u32) as u32)), v1310);
																							(v1248, v1249) = (v1291, v1321);
																							break 'b239;
																						} else {
																							(v1248, v1249) = (v1291, v1310);
																							break 'b239;
																						}
																					} else {
																						(v1248, v1249) = (v1291, v1293);
																						break 'b239;
																					}
																				} else {
																					(v1248, v1249) = (v1237, v1244);
																					break 'b239;
																				}
																			} else {
																				(v1248, v1249) = (v1214, splat(0u32 as u32));
																				break 'b239;
																			}
																		}
																		v1250 = ceq_r(v1248, splat(2u32 as u32));
																		v1252 = orr_r(v1250, ceq_r(v1248, splat(4u32 as u32)));
																		v1255 = orr_r(v1252, ceq_r(v1248, splat(5u32 as u32)));
																		v1256 = and_r(v1205, v1255);
																		v1259 = bsl_r(v1256, orr_r(v1184, splat(1u32.wrapping_shl(v1183 as u32) as u32)), v1184);
																		{ let i = words1(v1219); stj_u32(v1205, v1248, |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																		v1263 = add_r(a4, mul_r(splat(4u32 as u32), add_r(v1217, splat(1u32 as u32))));
																		{ let i = words1(v1263); stj_u32(v1205, v1249, |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																		v1269 = add_r(a4, mul_r(splat(4u32 as u32), add_r(v1217, splat(2u32 as u32))));
																		v1271 = add64(splat64(a1 as u64), cat_w(v1269, R([vdupq_n_u32(0); 1])));
																		v1272 = ld64n((cx.fp as u64).wrapping_add(18688) as u64);
																		{ let i = words1(v1269); stj_u32(v1205, (lo::<1, 2>(v1272)), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																		v1277 = add_r(a4, mul_r(splat(4u32 as u32), add_r(v1217, splat(3u32 as u32))));
																		v1279 = add64(splat64(a1 as u64), cat_w(v1277, R([vdupq_n_u32(0); 1])));
																		v1280 = ld64n((cx.fp as u64).wrapping_add(18688) as u64);
																		{ let i = words1(v1277); stj_u32(v1205, (lo::<1, 2>(shr64(v1280, (32u64 as u32) % 64))), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																		v1285 = bic_r(v1205, v949);
																		v1286 = any(&v1285);
																		if v1286 {
																			v1324 = v1183.wrapping_add(1u32);
																			(v1182, v1183, v1184) = (v1285, v1324, v1259);
																			continue 'l216;
																		} else {
																			v1187 = v1259;
																			break 'b228;
																		}
																	} else {
																		v1187 = v1184;
																		break 'b228;
																	}
																} else {
																	v1187 = v1184;
																	break 'b228;
																}
															}
															v1190 = add_r(a4, mul_r(splat(4u32 as u32), add_r(v729, splat(7u32 as u32))));
															{ let i = words1(v1190); stj_u32(v955, v1187, |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
															v1197 = bsl_r(v955, add_r(v729, add_r(splat(8u32 as u32), mul_r(splat(4u32 as u32), v708))), v729);
															v1199 = ne64(v705, splat64(v78 as u64));
															v1200 = and_r(v955, v1199);
															v1201 = bsl_r(v1200, splat(if false { u32::MAX } else { 0 }), v425);
															(v737, v738, v739, v740, v741, v742) = (v949, v1197, v953, v950, v951, v1201);
															break 'b126;
														}
													} else {
														(v737, v738, v739, v740, v741, v742) = (v949, v729, v953, v950, v951, v425);
														break 'b126;
													}
												} else {
													(v737, v738, v739, v740, v741, v742) = (v774, v729, v775, v778, v424, v425);
													break 'b126;
												}
											}
										} else {
											(v737, v738, v739, v740, v741, v742) = (v728, v729, v730, v423, v424, v425);
											break 'b126;
										}
									}
									v743 = bic_r(v436, v737);
									v744 = any(&v743);
									if v744 {
										v1327 = v418.wrapping_add(1u32);
										(v417, v418, v419, v420, v421, v422, v423, v424, v425) = (v743, v1327, v461, v738, v737, v739, v740, v741, v742);
										continue 'l33;
									} else {
										(v428, v429, v430) = (v737, v738, v739);
										break 'b45;
									}
								} else {
									(v428, v429, v430) = (v421, v420, v422);
									break 'b45;
								}
							} else {
								(v428, v429, v430) = (v421, v420, v422);
								break 'b45;
							}
						}
						v431 = bic_r(v271, v428);
						v432 = any(&v431);
						if v432 {
							'b62: {
								v1330 = and_r(v431, v189);
								v1331 = any(&v1330);
								if v1331 {
									v1335 = add_r(a4, mul_r(splat(4u32 as u32), v429));
									{ let i = words1(v1335); stj_u32(v1330, splat(8u32 as u32), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
									v1341 = add_r(a4, mul_r(splat(4u32 as u32), add_r(v429, splat(1u32 as u32))));
									{ let i = words1(v1341); stj_u32(v1330, v125, |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
									v1347 = add_r(a4, mul_r(splat(4u32 as u32), add_r(v429, splat(2u32 as u32))));
									{ let i = words1(v1347); stj_u32(v1330, splat(0u32 as u32), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
									v1353 = add_r(a4, mul_r(splat(4u32 as u32), add_r(v429, splat(3u32 as u32))));
									{ let i = words1(v1353); stj_u32(v1330, splat(255u32 as u32), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
									v1359 = add_r(a4, mul_r(splat(4u32 as u32), add_r(v429, splat(4u32 as u32))));
									{ let i = words1(v1359); stj_u32(v1330, splat(4294967295u32 as u32), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
									v1365 = add_r(a4, mul_r(splat(4u32 as u32), add_r(v429, splat(5u32 as u32))));
									{ let i = words1(v1365); stj_u32(v1330, splat(4294967295u32 as u32), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
									v1371 = add_r(a4, mul_r(splat(4u32 as u32), add_r(v429, splat(6u32 as u32))));
									{ let i = words1(v1371); stj_u32(v1330, splat(4294967295u32 as u32), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
									v1377 = add_r(a4, mul_r(splat(4u32 as u32), add_r(v429, splat(7u32 as u32))));
									{ let i = words1(v1377); stj_u32(v1330, splat(0u32 as u32), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
									v1381 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64).wrapping_add(12544)) as *const u32).add(8 * r))));
									{ let i = words1(v201); stj_u32(v1330, v1381, |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
									v1383 = bsl_r(v1330, splat(0u32 as u32), v430);
									v1384 = orr_r(v428, v1330);
									(v1387, v1388) = (v1384, v1383);
									break 'b62;
								} else {
									(v1387, v1388) = (v428, v430);
									break 'b62;
								}
							}
							v1389 = bic_r(v431, v1387);
							v1390 = any(&v1389);
							if v1390 {
								v1393 = add_r(a4, mul_r(splat(4u32 as u32), v429));
								{ let i = words1(v1393); stj_u32(v1389, splat(6u32 as u32), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
								v1399 = add_r(a4, mul_r(splat(4u32 as u32), add_r(v429, splat(1u32 as u32))));
								{ let i = words1(v1399); stj_u32(v1389, v125, |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
								v1405 = add_r(a4, mul_r(splat(4u32 as u32), add_r(v429, splat(2u32 as u32))));
								{ let i = words1(v1405); stj_u32(v1389, v111, |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
								v1411 = add_r(a4, mul_r(splat(4u32 as u32), add_r(v429, splat(3u32 as u32))));
								{ let i = words1(v1411); stj_u32(v1389, splat(255u32 as u32), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
								v1417 = add_r(a4, mul_r(splat(4u32 as u32), add_r(v429, splat(4u32 as u32))));
								{ let i = words1(v1417); stj_u32(v1389, splat(4294967295u32 as u32), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
								v1423 = add_r(a4, mul_r(splat(4u32 as u32), add_r(v429, splat(5u32 as u32))));
								{ let i = words1(v1423); stj_u32(v1389, splat(4294967295u32 as u32), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
								v1429 = add_r(a4, mul_r(splat(4u32 as u32), add_r(v429, splat(6u32 as u32))));
								{ let i = words1(v1429); stj_u32(v1389, splat(4294967295u32 as u32), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
								(v1435, v1436, v1437, v1438, v1439) = (v1389, 0u32, v1388, v1387, splat(0u32 as u32));
								'l71: loop {
									'b82: {
										v1440 = any(&v1435);
										if v1440 {
											v1449 = clt_r(splat(v1436 as u32), v111);
											v1450 = and_r(v1435, v1449);
											v1451 = any(&v1450);
											if v1451 {
												'b98: {
													v1455 = icf207c10b5b2b4e8(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v1450, a0, v72, v73, v110, v110, ((v1436 as i64)));
													v1457 = ceq_r(v1455, splat(4294967295u32 as u32));
													v1458 = and_r(v1450, v1457);
													v1459 = bsl_r(v1458, splat(8u32 as u32), v1437);
													v1460 = orr_r(v1438, v1458);
													v1461 = bic_r(v1450, v1460);
													v1462 = any(&v1461);
													if v1462 {
														'b105: {
															v1465 = cat_w(v1455, R([vdupq_n_u32(0); 1]));
															v1466 = fla((cx.fp as u64).wrapping_add(14080), 8);
															v1467 = i97a8947ee13eed71(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v1461, splat64(a0 as u64), v72, v1465, v1466);
															v1468 = add_r(v429, splat(8u32 as u32));
															v1470 = add_r(v1468, splat(4u32.wrapping_mul(v1436) as u32));
															v1472 = ceq_r(v1467, splat(1u32 as u32));
															v1473 = and_r(v1461, v1472);
															v1474 = bic_r(v1461, v1472);
															v1475 = any(&v1473);
															if v1475 {
																v1484 = ld64n((cx.fp as u64).wrapping_add(14080) as u64);
																v1485 = id62b6102dd2a4b0c(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v1473, splat64(a1 as u64), a4, v429, v1484);
																v1487 = ceq_r(v1485, splat(4294967295u32 as u32));
																v1488 = and_r(v1473, v1487);
																v1489 = bsl_r(v1488, splat(6u32 as u32), v1459);
																v1490 = orr_r(v1460, v1488);
																v1491 = bic_r(v1473, v1490);
																v1492 = bsl_r(v1491, splat(2u32 as u32), v1467);
																v1495 = add_r(a4, mul_r(splat(4u32 as u32), add_r(v1485, splat(1u32 as u32))));
																v1498 = ld_u32(base_on(&v1491, 0u64.wrapping_add((a1 as u64))), ix_on(v1491, v1495), 1);
																v1499 = bsl_r(v1491, v1498, splat(0u32 as u32));
																(v1502, v1503, v1504, v1505) = (v1492, v1489, v1490, v1499);
																break 'b105;
															} else {
																(v1502, v1503, v1504, v1505) = (v1467, v1459, v1460, splat(0u32 as u32));
																break 'b105;
															}
														}
														v1507 = ceq_r(v1502, splat(6u32 as u32));
														v1508 = and_r(v1474, v1507);
														v1509 = bic_r(v1474, v1507);
														v1510 = bsl_r(v1508, splat(6u32 as u32), v1503);
														v1511 = orr_r(v1504, v1508);
														v1513 = ceq_r(v1502, splat(0u32 as u32));
														v1514 = and_r(v1509, v1513);
														v1515 = bsl_r(v1514, splat(8u32 as u32), v1510);
														v1516 = orr_r(v1511, v1514);
														v1517 = bic_r(v1461, v1516);
														v1518 = any(&v1517);
														if v1518 {
															v1522 = bsl_r(v1517, orr_r(v1439, splat(1u32.wrapping_shl(v1436 as u32) as u32)), v1439);
															v1524 = add_r(a4, mul_r(splat(4u32 as u32), v1470));
															{ let i = words1(v1524); stj_u32(v1517, v1502, |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
															v1530 = add_r(a4, mul_r(splat(4u32 as u32), add_r(v1470, splat(1u32 as u32))));
															{ let i = words1(v1530); stj_u32(v1517, v1505, |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
															v1536 = add_r(a4, mul_r(splat(4u32 as u32), add_r(v1470, splat(2u32 as u32))));
															v1538 = add64(splat64(a1 as u64), cat_w(v1536, R([vdupq_n_u32(0); 1])));
															v1539 = ld64n((cx.fp as u64).wrapping_add(14080) as u64);
															{ let i = words1(v1536); stj_u32(v1517, (lo::<1, 2>(v1539)), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
															v1544 = add_r(a4, mul_r(splat(4u32 as u32), add_r(v1470, splat(3u32 as u32))));
															v1546 = add64(splat64(a1 as u64), cat_w(v1544, R([vdupq_n_u32(0); 1])));
															v1547 = ld64n((cx.fp as u64).wrapping_add(14080) as u64);
															{ let i = words1(v1544); stj_u32(v1517, (lo::<1, 2>(shr64(v1547, (32u64 as u32) % 64))), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
															(v1478, v1479, v1480) = (v1516, v1515, v1522);
															break 'b98;
														} else {
															(v1478, v1479, v1480) = (v1516, v1515, v1439);
															break 'b98;
														}
													} else {
														(v1478, v1479, v1480) = (v1460, v1459, v1439);
														break 'b98;
													}
												}
												v1481 = bic_r(v1450, v1478);
												v1482 = any(&v1481);
												if v1482 {
													v1554 = v1436.wrapping_add(1u32);
													(v1435, v1436, v1437, v1438, v1439) = (v1481, v1554, v1479, v1478, v1480);
													continue 'l71;
												} else {
													(v1442, v1443, v1444) = (v1478, v1480, v1479);
													break 'b82;
												}
											} else {
												(v1442, v1443, v1444) = (v1438, v1439, v1437);
												break 'b82;
											}
										} else {
											(v1442, v1443, v1444) = (v1438, v1439, v1437);
											break 'b82;
										}
									}
									v1445 = bic_r(v1389, v1442);
									v1446 = any(&v1445);
									if v1446 {
										v1559 = add_r(a4, mul_r(splat(4u32 as u32), add_r(v429, splat(7u32 as u32))));
										{ let i = words1(v1559); stj_u32(v1445, v1443, |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
										v1563 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64).wrapping_add(12544)) as *const u32).add(8 * r))));
										{ let i = words1(v201); stj_u32(v1445, v1563, |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
										v1565 = bsl_r(v1445, splat(0u32 as u32), v1444);
										v90 = v1565;
										break 'b4;
									} else {
										v90 = v1444;
										break 'b4;
									}
								}
							} else {
								v90 = v1388;
								break 'b4;
							}
						} else {
							v90 = v430;
							break 'b4;
						}
					}
				} else {
					v90 = v269;
					break 'b4;
				}
			}
		} else {
			v90 = splat(0u32 as u32);
			break 'b4;
		}
	}
	return v90;
}

/// `wv_find`, called.
#[inline(never)]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i3d788d20d633c49b(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: R<1>, a9: R<1>, a10: R<1>, a11: u32, a12: u32) -> R<1> {
	let mut v1: R<1>;
	let mut v17: R<1>;
	let mut v21: u32;
	let mut v23: u32;
	let mut v24: u32;
	let mut v25: R<1>;
	let mut v26: R<1>;
	let mut v29: R<1>;
	let mut v30: R<1>;
	let mut v31: R<1>;
	let mut v32: R<1>;
	let mut v33: u32;
	let mut v49: R<1>;
	let mut v50: R<1>;
	let mut v37: R<1>;
	let mut v40: R<1>;
	let mut v42: R<1>;
	let mut v43: R<1>;
	let mut v44: R<1>;
	let mut v45: R<1>;
	let mut v46: R<1>;
	let mut v47: bool;
	let mut v51: R<1>;
	let mut v57: R<1>;
	let mut v58: R<1>;
	let mut v59: R<1>;
	let mut v60: R<1>;
	let mut v61: R<1>;
	let mut v62: R<1>;
	let mut v65: R<1>;
	let mut v68: R<1>;
	let mut v69: R<1>;
	let mut v70: R<1>;
	let mut v71: R<1>;
	let mut v72: bool;
	let mut v74: u32;
	'b4: {
		v1 = k;
		v17 = R([vdupq_n_u32(0); 1]);
		v21 = 0u32;
		v23 = (((a7.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
		v24 = v23.wrapping_sub(1u32);
		v25 = i5b0008c3afe408b3(Cx { fp: cx.fp.wrapping_add(11776), ..cx }, v1, a0, a1, a2, a3, a4, a5, a6, a8, a9, a10);
		v26 = and_r(v25, splat(v24 as u32));
		if ((0u32 <= v24)) {
			(v29, v30, v31, v32, v33) = (v1, v26, splat(v21 as u32), v17, 0u32);
			'l3: loop {
				'b7: {
					v37 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(4u32 as u32), v30), splat(0u32 as u32))));
					v40 = ld_u32(base_on(&v29, 0u64.wrapping_add((a7 as u64))), ix_on(v29, v37), 1);
					v42 = ceq_r(v40, splat(0u32 as u32));
					v43 = and_r(v29, v42);
					v44 = bsl_r(v43, splat(4294967295u32 as u32), v31);
					v45 = orr_r(v32, v43);
					v46 = bic_r(v29, v45);
					v47 = any(&v46);
					if v47 {
						v57 = ief4b9cf0d7969326(Cx { fp: cx.fp.wrapping_add(11776), ..cx }, v46, a0, a1, a2, a3, a4, a5, a6, a8, a9, a10, sub_r(v40, splat(1u32 as u32)), a11, a12);
						v58 = v57;
						v59 = and_r(v46, v58);
						v60 = bsl_r(v59, v30, v44);
						v61 = orr_r(v45, v59);
						v62 = bic_r(v46, v61);
						v65 = bsl_r(v62, and_r(add_r(v30, splat(1u32 as u32)), splat(v24 as u32)), v30);
						(v68, v69, v70) = (v61, v65, v60);
						break 'b7;
					} else {
						(v68, v69, v70) = (v45, v30, v44);
						break 'b7;
					}
				}
				v71 = bic_r(v29, v68);
				v72 = any(&v71);
				if v72 {
					v74 = v33.wrapping_add(1u32);
					if v72 {
						if ((v74 <= v24)) {
							(v29, v30, v31, v32, v33) = (v71, v69, v70, v68, v74);
							continue 'l3;
						} else {
							(v49, v50) = (v68, v70);
							break 'b4;
						}
					} else {
						(v49, v50) = (v68, v70);
						break 'b4;
					}
				} else {
					(v49, v50) = (v68, v70);
					break 'b4;
				}
			}
		} else {
			(v49, v50) = (v17, splat(v21 as u32));
			break 'b4;
		}
	}
	v51 = bic_r(v1, v49);
	return bsl_r(v51, splat(4294967295u32 as u32), v50);
}

/// `merge_xpasses_again_inner`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i3d8532dd0a63c07e(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<1>) {
	let mut v5: R<1>;
	let mut v35: R<1>;
	let mut v44: u32;
	let mut v45: u32;
	let mut v47: u32;
	let mut v49: u32;
	let mut v50: u64;
	let mut v51: u64;
	let mut v53: u64;
	let mut v57: R<1>;
	let mut v58: R<1>;
	let mut v59: R<1>;
	let mut v60: bool;
	let mut v64: u32;
	let mut v70: u64;
	let mut v71: u64;
	let mut v72: u64;
	let mut v76: u64;
	let mut v77: u32;
	let mut v78: bool;
	let mut v92: R<1>;
	let mut v89: u32;
	let mut v90: bool;
	let mut v93: R<1>;
	let mut v94: R<1>;
	let mut v95: bool;
	let mut v103: R<1>;
	let mut v99: u32;
	let mut v101: R<1>;
	let mut v109: R<1>;
	let mut v104: R<1>;
	let mut v110: R<1>;
	let mut v111: R<1>;
	let mut v112: bool;
	let mut v117: u64;
	let mut v120: u64;
	let mut v121: bool;
	let mut v126: u32;
	let mut v145: u32;
	let mut v132: u64;
	let mut v133: u32;
	let mut v139: u32;
	let mut v142: u32;
	v5 = k;
	v35 = R([vdupq_n_u32(0); 1]);
	v44 = (((a3.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	v45 = (((a3 as u64)) as *const u32).read_unaligned();
	v47 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v49 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v50 = (cx.fp as u64).wrapping_add(7680);
	v51 = (cx.fp as u64).wrapping_add(13312);
	ia1adea03a870c13e(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v5, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v53 = (cx.fp as u64).wrapping_add(37376);
	core::ptr::copy((v53 as u64) as *const u8, (v51 as u64) as *mut u8, 176);
	core::ptr::copy((v51 as u64) as *const u8, (v50 as u64) as *mut u8, 176);
	v57 = cne_r(a27, splat(0u32 as u32));
	v58 = and_r(v5, v57);
	v59 = bic_r(v5, v58);
	v60 = any(&v59);
	if v60 {
		'b7: {
			if v60 {
				if ((0u32 < v44)) {
					v64 = 0u32;
					'l8: loop {
						'b13: {
							v70 = ((v64.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
							v71 = a4.wrapping_add(v70);
							v72 = a5.wrapping_add(v70);
							v76 = v71.wrapping_add((((32u32.wrapping_add(v45) as u64)).wrapping_mul(4u64)));
							v77 = (((v76 as u64)) as *const u32).read_unaligned();
							v78 = (v77 == 0u32);
							if v78 {
								v92 = splat(if v78 { u32::MAX } else { 0 });
								break 'b13;
							} else {
								'b18: {
									v89 = (((v72.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
									v90 = (v89 != 0u32);
									if v90 {
										v103 = splat(if v90 { u32::MAX } else { 0 });
										break 'b18;
									} else {
										v99 = (((v72.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
										v101 = bsl_r(v59, splat(if ((v99 != 0u32)) { u32::MAX } else { 0 }), splat(if v90 { u32::MAX } else { 0 }));
										v103 = v101;
										break 'b18;
									}
								}
								v104 = bsl_r(v59, v103, splat(if v78 { u32::MAX } else { 0 }));
								v92 = v104;
								break 'b13;
							}
						}
						'b19: {
							v93 = v92;
							v94 = and_r(v59, v93);
							v95 = any(&v94);
							if v95 {
								iff045e865c06f23c(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v94, v71, a3, 0u32);
								v109 = v94;
								break 'b19;
							} else {
								v109 = v35;
								break 'b19;
							}
						}
						'b24: {
							v110 = bic_r(v59, v109);
							v111 = bic_r(v110, v58);
							v112 = any(&v111);
							if v112 {
								'b25: {
									v117 = a1.wrapping_add((((v64.wrapping_mul(v47) as u64)).wrapping_mul(4u64)));
									v120 = a2.wrapping_add(((v64.wrapping_mul(v49) as u64)));
									v121 = i58868a2e7e4ac793(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v111, v50, v117, v120, a3, v71, v72);
									if v121 {
										v126 = 1u32;
										break 'b25;
									} else {
										v126 = 0u32;
										break 'b25;
									}
								}
								'b32: {
									(((v76 as u64)) as *mut u32).write_unaligned(v126);
									if v121 {
										v132 = v71.wrapping_add((((160u32.wrapping_add(v45) as u64)).wrapping_mul(4u64)));
										v133 = (((v132 as u64)) as *const u32).read_unaligned();
										(((v132 as u64)) as *mut u32).write_unaligned(v133.wrapping_add(1u32));
										break 'b32;
									} else {
										break 'b32;
									}
								}
								'b37: {
									if v121 {
										v139 = id9e00a36d1ab61b1(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v111, v50, v117, v120, a3, v71, v72);
										v142 = v139;
										break 'b37;
									} else {
										v142 = 0u32;
										break 'b37;
									}
								}
								iff045e865c06f23c(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v111, v71, a3, v142);
								break 'b24;
							} else {
								break 'b24;
							}
						}
						if v60 {
							v145 = v64.wrapping_add(1u32);
							if v60 {
								if ((v145 < v44)) {
									v64 = v145;
									continue 'l8;
								} else {
									break 'b7;
								}
							} else {
								break 'b7;
							}
						} else {
							break 'b7;
						}
					}
				} else {
					break 'b7;
				}
			} else {
				break 'b7;
			}
		}
		if v60 {
			i50b85ae37046307f(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v59, a5, a3);
			return ;
		} else {
			return ;
		}
	} else {
		return ;
	}
}

/// `runs_claim`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i3d9de2e8f4eaa255(cx: Cx, k: R<1>, a0: u64, a1: u32) -> u32 {
	let mut v3: R<1>;
	let mut v8: u32;
	let mut v10: R<1>;
	let mut v11: u32;
	let mut v12: u32;
	let mut v15: u64;
	let mut v25: u32;
	let mut v21: u32;
	let mut v23: R<1>;
	'b5: {
		v3 = k;
		v8 = (((a0.wrapping_add(332u64) as u64)) as *const u32).read_unaligned();
		v10 = { let b = bits(&v3); let x = (a1 as u32); let o = if b == 0 { 0 } else { AtomicU32::from_ptr((a0.wrapping_add(336u64) as u64) as *mut u32).fetch_add(x.wrapping_mul(b.count_ones()), Relaxed) }; regs1(core::array::from_fn(|j| o.wrapping_add(x.wrapping_mul((b & ((1u32 << j) - 1)).count_ones())))) };
		v11 = (words1(v10)[first(&v3) & 7] as u32);
		v12 = v11.wrapping_add(a1);
		if ((v12 > v8)) {
			'b6: {
				v15 = a0.wrapping_add(340u64);
				if ((v11 > v8)) {
					v21 = v11;
					break 'b6;
				} else {
					v21 = v8;
					break 'b6;
				}
			}
			{ let b = bits(&v3); let x = (v12.wrapping_sub(v21) as u32); let o = if b == 0 { 0 } else { AtomicU32::from_ptr((v15 as u64) as *mut u32).fetch_add(x.wrapping_mul(b.count_ones()), Relaxed) }; regs1(core::array::from_fn(|j| o.wrapping_add(x.wrapping_mul((b & ((1u32 << j) - 1)).count_ones())))) };
			v25 = 4294967295u32;
			break 'b5;
		} else {
			v25 = v11;
			break 'b5;
		}
	}
	return v25;
}

/// `semi_change_clear_items`'s chunk of every lane.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i3debae2f457bd2e8(cx: Cx) {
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
	i6d2129a8c0494ad0(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64);
	return;
}

/// `consolidate_header_inner`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i3dfdf49ad7bb39d5(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u32, a28: R<1>) {
	let mut v5: R<1>;
	let mut v44: u32;
	let mut v46: u32;
	let mut v47: u32;
	let mut v48: u64;
	let mut v49: u64;
	let mut v51: u64;
	let mut v54: u32;
	let mut v58: u32;
	let mut v62: u64;
	let mut v65: u64;
	let mut v71: u64;
	let mut v72: u64;
	let mut v73: u64;
	let mut v76: R<1>;
	let mut v81: u32;
	let mut v82: R<1>;
	let mut v83: R<1>;
	let mut v84: R<1>;
	let mut v85: bool;
	let mut v88: u32;
	let mut v89: bool;
	let mut v92: R<1>;
	let mut v104: R<1>;
	let mut v100: u32;
	let mut v102: R<1>;
	let mut v93: R<1>;
	let mut v94: R<1>;
	let mut v95: R<1>;
	let mut v96: bool;
	let mut v105: R<1>;
	let mut v108: u32;
	let mut v109: u64;
	v5 = k;
	v44 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v46 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v47 = (((a3 as u64)) as *const u32).read_unaligned();
	v48 = (cx.fp as u64).wrapping_add(7936);
	v49 = (cx.fp as u64).wrapping_add(13568);
	ia1adea03a870c13e(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v5, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v51 = (cx.fp as u64).wrapping_add(37376);
	core::ptr::copy((v51 as u64) as *const u8, (v49 as u64) as *mut u8, 176);
	core::ptr::copy((v49 as u64) as *const u8, (v48 as u64) as *mut u8, 176);
	v54 = ie354262465c08638(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v5, a5, a3, a27);
	if ((v54 == 4294967295u32)) {
		return ;
	} else {
		'b7: {
			v58 = i8d3b75f757adcf0e(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v5, a5, a3, v54);
			v62 = a1.wrapping_add((((v54.wrapping_mul(v44) as u64)).wrapping_mul(4u64)));
			v65 = a2.wrapping_add(((v54.wrapping_mul(v46) as u64)));
			v71 = ((v54.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v72 = a4.wrapping_add(v71);
			v73 = a5.wrapping_add(v71);
			v76 = add_r(splat(a27.wrapping_sub(v58).wrapping_mul(8u32) as u32), a28);
			v81 = (((v72.wrapping_add((((0u32.wrapping_add(v47) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v82 = cge_r(v76, splat(v81 as u32));
			v83 = v82;
			v84 = bic_r(v5, v83);
			v85 = any(&v84);
			if v85 {
				'b8: {
					v88 = (((v73.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
					v89 = (v88 != 0u32);
					if v89 {
						v104 = splat(if v89 { u32::MAX } else { 0 });
						break 'b8;
					} else {
						v100 = (((v73.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
						v102 = bsl_r(v84, splat(if ((v100 != 0u32)) { u32::MAX } else { 0 }), splat(if v89 { u32::MAX } else { 0 }));
						v104 = v102;
						break 'b8;
					}
				}
				v105 = bsl_r(v84, v104, v82);
				v92 = v105;
				break 'b7;
			} else {
				v92 = v82;
				break 'b7;
			}
		}
		v93 = v92;
		v94 = and_r(v5, v93);
		v95 = bic_r(v5, v94);
		v96 = any(&v95);
		if v96 {
			v108 = (((v62.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
			v109 = i8ec47bca7c5dbbae(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v95, v48, v108);
			i973e6dbbfac8d5eb(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v95, v109, v65.wrapping_add(0u64), 1u32);
			return ;
		} else {
			return ;
		}
	}
}

/// `replace_rows_header_items_inner`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i3ecfb518391ee28e(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<1>) {
	let mut v6: R<1>;
	let mut v39: u32;
	let mut v40: u32;
	let mut v42: u32;
	let mut v43: u64;
	let mut v44: u64;
	let mut v46: u64;
	let mut v50: R<1>;
	let mut v51: R<1>;
	let mut v52: R<1>;
	let mut v53: bool;
	let mut v58: R<2>;
	let mut v60: u64;
	let mut v61: u64;
	let mut v74: u32;
	let mut v80: u64;
	let mut v81: u64;
	let mut v82: u64;
	let mut v87: u32;
	let mut v88: bool;
	let mut v98: u32;
	let mut v99: bool;
	let mut v102: R<1>;
	let mut v113: R<1>;
	let mut v109: u32;
	let mut v111: R<1>;
	let mut v103: R<1>;
	let mut v104: R<1>;
	let mut v105: bool;
	let mut v115: R<1>;
	let mut v120: u64;
	let mut v121: u32;
	let mut v126: R<1>;
	let mut v128: R<2>;
	let mut v132: u32;
	let mut v134: u32;
	let mut v137: u32;
	v6 = k;
	v39 = 0u32;
	v40 = (((a3 as u64)) as *const u32).read_unaligned();
	v42 = (((a3.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	v43 = (cx.fp as u64).wrapping_add(7680);
	v44 = (cx.fp as u64).wrapping_add(13312);
	ia1adea03a870c13e(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v6, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v46 = (cx.fp as u64).wrapping_add(37376);
	core::ptr::copy((v46 as u64) as *const u8, (v44 as u64) as *mut u8, 176);
	core::ptr::copy((v44 as u64) as *const u8, (v43 as u64) as *mut u8, 176);
	v50 = cne_r(a27, splat(0u32 as u32));
	v51 = and_r(v6, v50);
	v52 = bic_r(v6, v51);
	v53 = any(&v52);
	if v53 {
		'b7: {
			if ((v40 == 0u32)) {
				v58 = fla((cx.fp as u64).wrapping_add(20480), 176);
				cpy(at((cx.fp as u64).wrapping_add(20480), iota(0), 176), [(v43 as u64); 8], &v52, 176);
				v60 = (l64(v58)[first(&v52) & 7] as u64);
				v61 = i856ffa93f7073058(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v52, v60);
				if ((v61 != 0u64)) {
					(((v61.wrapping_add(0u64) as u64)) as *mut u32).write_unaligned(0u32);
					(((v61.wrapping_add(4u64) as u64)) as *mut u32).write_unaligned(0u32);
					(((v61.wrapping_add(8u64) as u64)) as *mut u32).write_unaligned(0u32);
					break 'b7;
				} else {
					break 'b7;
				}
			} else {
				break 'b7;
			}
		}
		'b12: {
			if v53 {
				if ((0u32 < v42)) {
					v74 = 0u32;
					'l13: loop {
						'b18: {
							v80 = ((v74.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
							v81 = a4.wrapping_add(v80);
							v82 = a5.wrapping_add(v80);
							v87 = (((v81.wrapping_add((((32u32.wrapping_add(v40) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
							v88 = (v87 != 0u32);
							if v88 {
								'b19: {
									v98 = (((v82.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
									v99 = (v98 != 0u32);
									if v99 {
										v113 = splat(if v99 { u32::MAX } else { 0 });
										break 'b19;
									} else {
										v109 = (((v82.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
										v111 = bsl_r(v52, splat(if ((v109 != 0u32)) { u32::MAX } else { 0 }), splat(if v99 { u32::MAX } else { 0 }));
										v113 = v111;
										break 'b19;
									}
								}
								v115 = bsl_r(v52, ceq_r(v113, R([vdupq_n_u32(0); 1])), splat(if v88 { u32::MAX } else { 0 }));
								v102 = v115;
								break 'b18;
							} else {
								v102 = splat(if v88 { u32::MAX } else { 0 });
								break 'b18;
							}
						}
						'b22: {
							v103 = v102;
							v104 = and_r(v52, v103);
							v105 = any(&v104);
							if v105 {
								v120 = v81.wrapping_add((((160u32.wrapping_add(v40) as u64)).wrapping_mul(4u64)));
								v121 = (((v120 as u64)) as *const u32).read_unaligned();
								(((v120 as u64)) as *mut u32).write_unaligned(v121.wrapping_add(1u32));
								break 'b22;
							} else {
								break 'b22;
							}
						}
						'b25: {
							v126 = bic_r(v52, v103);
							if v105 {
								v128 = fla((cx.fp as u64).wrapping_add(20480), 176);
								cpy(at((cx.fp as u64).wrapping_add(20480), iota(0), 176), [(v43 as u64); 8], &v104, 176);
								v132 = 1u32;
								break 'b25;
							} else {
								v132 = v39;
								break 'b25;
							}
						}
						v134 = (words1(bsl_r(v126, splat(0u32 as u32), splat(v132 as u32)))[first(&v52) & 7] as u32);
						iff045e865c06f23c(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v52, v81, a3, v134);
						if v53 {
							v137 = v74.wrapping_add(1u32);
							if v53 {
								if ((v137 < v42)) {
									v74 = v137;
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
		i50b85ae37046307f(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v52, a5, a3);
		return ;
	} else {
		return ;
	}
}

/// `probe_none`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i3f3273e98468bac1(cx: Cx, k: R<1>, a0: u64, a1: u32) {
	let mut v3: R<1>;
	let mut v9: u64;
	let mut v11: u64;
	let mut v13: u64;
	let mut v15: u64;
	let mut v17: u64;
	let mut v19: u64;
	let mut v21: u64;
	let mut v23: u64;
	let mut v25: u64;
	let mut v27: u64;
	let mut v29: u64;
	let mut v31: u64;
	let mut v33: u64;
	let mut v35: u64;
	let mut v37: u64;
	let mut v39: u64;
	let mut v41: u64;
	let mut v43: u64;
	let mut v45: u64;
	let mut v47: u64;
	let mut v49: u64;
	let mut v51: u64;
	v3 = k;
	v9 = (cx.fp as u64).wrapping_add(5888);
	core::ptr::copy((a0 as u64) as *const u8, (v9 as u64) as *mut u8, 176);
	v11 = (cx.fp as u64).wrapping_add(6196);
	(((v11 as u64)) as *mut u32).write_unaligned(a1);
	v13 = (cx.fp as u64).wrapping_add(6200);
	(((v13 as u64)) as *mut u32).write_unaligned(4294967295u32);
	v15 = (cx.fp as u64).wrapping_add(6204);
	(((v15 as u64)) as *mut u32).write_unaligned(a1);
	v17 = (cx.fp as u64).wrapping_add(6192);
	(((v17 as u64)) as *mut u32).write_unaligned(0u32);
	v19 = (cx.fp as u64).wrapping_add(6208);
	(((v19 as u64)) as *mut u32).write_unaligned(2u32);
	v21 = (cx.fp as u64).wrapping_add(6212);
	(((v21 as u64)) as *mut u32).write_unaligned(4294967295u32);
	v23 = (cx.fp as u64).wrapping_add(6216);
	(((v23 as u64)) as *mut u32).write_unaligned(0u32);
	v25 = (cx.fp as u64).wrapping_add(6220);
	(((v25 as u64)) as *mut u32).write_unaligned(0u32);
	v27 = (cx.fp as u64).wrapping_add(6224);
	(((v27 as u64)) as *mut u32).write_unaligned(0u32);
	v29 = (cx.fp as u64).wrapping_add(6228);
	(((v29 as u64)) as *mut u32).write_unaligned(0u32);
	v31 = (cx.fp as u64).wrapping_add(6232);
	(((v31 as u64)) as *mut u64).write_unaligned(0u64);
	v33 = (cx.fp as u64).wrapping_add(6240);
	(((v33 as u64)) as *mut u32).write_unaligned(4294967295u32);
	v35 = (cx.fp as u64).wrapping_add(6248);
	(((v35 as u64)) as *mut i64).write_unaligned((0i64 as i64));
	v37 = (cx.fp as u64).wrapping_add(6064);
	(((v37 as u64)) as *mut u64).write_unaligned(0u64);
	v39 = (cx.fp as u64).wrapping_add(6184);
	(((v39 as u64)) as *mut u32).write_unaligned(0u32);
	v41 = (cx.fp as u64).wrapping_add(6188);
	(((v41 as u64)) as *mut u32).write_unaligned(4294967295u32);
	v43 = (cx.fp as u64).wrapping_add(6152);
	(((v43 as u64)) as *mut i64).write_unaligned((0i64 as i64));
	v45 = (cx.fp as u64).wrapping_add(6160);
	(((v45 as u64)) as *mut i64).write_unaligned((0i64 as i64));
	v47 = (cx.fp as u64).wrapping_add(6168);
	(((v47 as u64)) as *mut u64).write_unaligned(0u64);
	v49 = (cx.fp as u64).wrapping_add(6176);
	(((v49 as u64)) as *mut u64).write_unaligned(0u64);
	v51 = (cx.fp as u64).wrapping_add(17920);
	core::ptr::copy((v9 as u64) as *const u8, (v51 as u64) as *mut u8, 368);
	return ;
}

/// `rl_col`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i3f9fc8ac75cf5e29(cx: Cx, k: R<1>, a0: u64, a1: R<1>, a2: R<1>) -> R<1> {
	let mut v0: R<1>;
	let mut v14: R<1>;
	let mut v17: R<1>;
	let mut v19: R<1>;
	let mut v20: R<1>;
	let mut v21: R<1>;
	let mut v23: R<1>;
	let mut v24: R<1>;
	let mut v26: R<1>;
	let mut v27: R<1>;
	v0 = k;
	v14 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(8u32 as u32), a1), splat(5u32 as u32))));
	v17 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v0, v14), 1);
	v19 = cne_r(v17, splat(1u32 as u32));
	v20 = and_r(v0, v19);
	v21 = bic_r(v0, v20);
	v23 = ceq_r(a2, splat(0u32 as u32));
	v24 = bic_r(v21, v23);
	v26 = ceq_r(a2, splat(1u32 as u32));
	v27 = bic_r(v24, v26);
	return bsl_r(v21, bsl_r(v24, bsl_r(v27, splat(4294967295u32 as u32), splat(1u32 as u32)), splat(0u32 as u32)), a2);
}

/// `sk_remove_rows`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i3fb27c1ee0184243(cx: Cx, k: R<1>, a0: u64, a1: R<2>, a2: u32, a3: u64, a4: u32, a5: u32, a6: u32, a7: u32) {
	let mut v1: R<1>;
	let mut v14: u32;
	let mut v16: R<2>;
	let mut v19: R<2>;
	let mut v21: bool;
	let mut v25: u32;
	v1 = k;
	if ((a6 < a7)) {
		v14 = a6;
		'l3: loop {
			v16 = i43a216a25fc8dd35(Cx { fp: cx.fp.wrapping_add(9728), ..cx }, v1, a3, a4.wrapping_add(40u32), v14, 1u32);
			v19 = i60c9bb958bfd2cec(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, a1, splat(a2 as u32), (lo::<1, 2>(v16)), splat(a5 as u32));
			i789ee2a421ac0de7(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, a0, v19, 1u64);
			v21 = any(&v1);
			if v21 {
				v25 = v14.wrapping_add(1u32);
				if v21 {
					if ((v25 < a7)) {
						v14 = v25;
						continue 'l3;
					} else {
						return ;
					}
				} else {
					return ;
				}
			} else {
				return ;
			}
		}
	} else {
		return ;
	}
}

/// `runs_net_at`, called.
#[inline]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i3fc5354a578e16a8(cx: Cx, k: R<1>, a0: u64, a1: R<1>) -> R<1> {
	let mut v1: R<1>;
	let mut v6: u64;
	let mut v8: u64;
	let mut v12: R<1>;
	v1 = k;
	v6 = (((a0.wrapping_add(624u64) as u64)) as *const u64).read_unaligned();
	v8 = a0.wrapping_add(((v6 as u64)));
	v12 = { let a = at(0u64.wrapping_add((v8 as u64)), a1, 4); let xs = [0; 8]; let ys = [0; 8]; let b = bits(&v1); let mut o = [0; 8]; for j in 0..8 { if b >> j & 1 != 0 { o[j] = AtomicU32::from_ptr(a[j] as *mut u32).load(Relaxed) as _; } } regs1(o) };
	return v12;
}

/// `wv_owner`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i40409016b43e81e4(cx: Cx, k: R<1>, a0: u64, a1: R<1>) -> R<1> {
	let mut v0: R<1>;
	let mut v11: R<2>;
	let mut v12: R<1>;
	let mut v13: R<1>;
	let mut v16: R<1>;
	let mut v17: R<1>;
	let mut v18: bool;
	let mut v20: R<1>;
	let mut v22: R<1>;
	let mut v23: R<1>;
	let mut v25: R<1>;
	let mut v26: R<1>;
	let mut v28: R<1>;
	let mut v29: R<1>;
	let mut v33: R<1>;
	let mut v36: R<1>;
	'b3: {
		v0 = k;
		v11 = add64(splat64(a0 as u64), cat_w(a1, R([vdupq_n_u32(0); 1])));
		v12 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v0, a1), 1);
		v13 = ceq_r(v12, splat(6u32 as u32));
		v16 = orr_r(v13, ceq_r(v12, splat(8u32 as u32)));
		v17 = bic_r(v0, v16);
		v18 = any(&v17);
		if v18 {
			v20 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v17, a1), 1);
			v22 = ceq_r(v20, splat(4u32 as u32));
			v23 = bic_r(v17, v22);
			v25 = ceq_r(v20, splat(7u32 as u32));
			v26 = bic_r(v23, v25);
			v28 = ceq_r(v20, splat(8u32 as u32));
			v29 = bic_r(v26, v28);
			v33 = bsl_r(v17, bsl_r(v23, bsl_r(v26, bsl_r(v29, v20, splat(6u32 as u32)), splat(1u32 as u32)), splat(3u32 as u32)), splat(5u32 as u32));
			v36 = v33;
			break 'b3;
		} else {
			v36 = splat(5u32 as u32);
			break 'b3;
		}
	}
	return v36;
}

