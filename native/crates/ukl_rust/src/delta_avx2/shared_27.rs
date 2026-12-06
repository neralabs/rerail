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
pub(super) unsafe fn i581c82791c434416(cx: Cx, k: R<1>, a0: R<2>, a1: R<2>, a2: R<1>, a3: R<1>, a4: R<1>, a5: R<2>, a6: R<1>, a7: R<1>, a8: bool) -> R<1> {
	let mut v24: R<1>;
	let mut v34: R<1>;
	let mut v37: u32;
	let mut v43: i64;
	let mut v59: u64;
	let mut v61: R<1>;
	let mut v62: R<1>;
	let mut v63: u64;
	let mut v65: R<1>;
	let mut v66: R<1>;
	let mut v67: R<1>;
	let mut v68: u64;
	let mut v70: R<1>;
	let mut v71: R<1>;
	let mut v72: R<1>;
	let mut v73: bool;
	let mut v75: R<1>;
	let mut v77: R<1>;
	let mut v78: R<1>;
	let mut v79: R<1>;
	let mut v80: bool;
	let mut v82: R<1>;
	let mut v84: R<1>;
	let mut v86: R<2>;
	let mut v87: R<1>;
	let mut v88: R<2>;
	let mut v89: R<1>;
	let mut v90: R<2>;
	let mut v91: R<1>;
	let mut v92: R<2>;
	let mut v93: R<1>;
	let mut v95: R<1>;
	let mut v96: R<2>;
	let mut v98: R<1>;
	let mut v99: R<2>;
	let mut v101: R<1>;
	let mut v102: R<2>;
	let mut v103: R<2>;
	let mut v104: R<1>;
	let mut v108: R<1>;
	let mut v109: R<2>;
	let mut v110: R<2>;
	let mut v111: R<1>;
	let mut v112: R<1>;
	let mut v113: R<1>;
	let mut v114: R<1>;
	let mut v115: R<1>;
	let mut v116: bool;
	let mut v154: R<1>;
	let mut v156: R<1>;
	let mut v157: R<1>;
	let mut v158: bool;
	let mut v118: R<1>;
	let mut v119: R<1>;
	let mut v120: R<1>;
	let mut v121: R<1>;
	let mut v161: R<1>;
	let mut v162: R<2>;
	let mut v163: R<1>;
	let mut v164: R<2>;
	let mut v165: R<2>;
	let mut v166: R<1>;
	let mut v167: R<1>;
	let mut v168: R<2>;
	let mut v169: R<2>;
	let mut v170: R<1>;
	let mut v171: R<1>;
	let mut v172: R<1>;
	let mut v173: R<2>;
	let mut v174: R<1>;
	let mut v176: R<1>;
	let mut v177: R<1>;
	let mut v179: R<1>;
	let mut v180: R<1>;
	let mut v183: R<1>;
	let mut v184: R<1>;
	let mut v185: R<1>;
	let mut v186: R<1>;
	let mut v187: R<1>;
	let mut v189: R<1>;
	let mut v190: R<1>;
	let mut v191: bool;
	let mut v122: R<1>;
	let mut v125: R<1>;
	let mut v126: i64;
	let mut v127: R<1>;
	let mut v130: R<2>;
	let mut v135: R<2>;
	let mut v140: R<2>;
	let mut v141: R<1>;
	let mut v145: R<2>;
	let mut v146: R<2>;
	let mut v147: R<1>;
	let mut v149: R<1>;
	let mut v150: R<1>;
	let mut v151: R<1>;
	let mut v152: bool;
	let mut v194: R<1>;
	let mut v198: R<1>;
	let mut v199: u32;
	let mut v200: R<1>;
	let mut v202: R<1>;
	let mut v203: R<1>;
	let mut v204: bool;
	let mut v207: R<1>;
	let mut v254: R<1>;
	let mut v255: R<2>;
	let mut v257: R<1>;
	let mut v260: R<1>;
	let mut v215: R<2>;
	let mut v216: R<1>;
	let mut v217: R<1>;
	let mut v218: R<1>;
	let mut v219: R<1>;
	let mut v225: R<2>;
	let mut v226: R<1>;
	let mut v232: R<2>;
	let mut v251: R<1>;
	let mut v252: bool;
	let mut v261: R<1>;
	let mut v300: R<1>;
	let mut v301: u32;
	let mut v302: R<1>;
	let mut v303: R<1>;
	let mut v304: R<1>;
	let mut v293: R<1>;
	let mut v294: R<1>;
	let mut v295: R<1>;
	let mut v296: R<1>;
	let mut v305: bool;
	let mut v297: R<1>;
	let mut v298: bool;
	let mut v314: R<1>;
	let mut v315: R<1>;
	let mut v316: bool;
	let mut v307: R<1>;
	let mut v308: R<1>;
	let mut v309: R<1>;
	let mut v443: R<1>;
	let mut v444: u32;
	let mut v445: R<2>;
	let mut v446: R<1>;
	let mut v447: R<1>;
	let mut v448: R<1>;
	let mut v449: R<1>;
	let mut v450: R<1>;
	let mut v451: R<1>;
	let mut v320: R<1>;
	let mut v322: R<1>;
	let mut v323: R<1>;
	let mut v324: R<1>;
	let mut v325: R<1>;
	let mut v326: R<1>;
	let mut v327: bool;
	let mut v310: R<1>;
	let mut v311: bool;
	let mut v452: bool;
	let mut v330: R<2>;
	let mut v331: R<2>;
	let mut v332: R<1>;
	let mut v334: u32;
	let mut v338: R<2>;
	let mut v341: R<1>;
	let mut v342: R<1>;
	let mut v343: R<1>;
	let mut v344: bool;
	let mut v347: R<1>;
	let mut v348: R<1>;
	let mut v349: R<1>;
	let mut v436: R<1>;
	let mut v438: R<1>;
	let mut v461: R<1>;
	let mut v462: R<1>;
	let mut v463: bool;
	let mut v454: R<1>;
	let mut v455: R<1>;
	let mut v456: R<1>;
	let mut v353: R<2>;
	let mut v354: R<1>;
	let mut v356: R<1>;
	let mut v357: R<1>;
	let mut v358: R<1>;
	let mut v359: R<1>;
	let mut v365: R<1>;
	let mut v366: R<1>;
	let mut v367: bool;
	let mut v370: R<1>;
	let mut v371: R<1>;
	let mut v350: R<1>;
	let mut v351: bool;
	let mut v466: bool;
	let mut v457: R<1>;
	let mut v458: bool;
	let mut v388: R<1>;
	let mut v373: R<1>;
	let mut v374: R<1>;
	let mut v375: R<1>;
	let mut v376: R<1>;
	let mut v377: R<1>;
	let mut v379: R<1>;
	let mut v380: R<1>;
	let mut v381: R<1>;
	let mut v382: R<1>;
	let mut v383: R<1>;
	let mut v384: bool;
	let mut v426: u32;
	let mut v470: R<1>;
	let mut v473: R<1>;
	let mut v1338: R<1>;
	let mut v1339: bool;
	let mut v391: R<1>;
	let mut v394: R<1>;
	let mut v395: R<1>;
	let mut v398: R<1>;
	let mut v410: R<2>;
	let mut v411: R<2>;
	let mut v418: R<2>;
	let mut v419: R<2>;
	let mut v474: R<1>;
	let mut v475: R<1>;
	let mut v476: R<1>;
	let mut v477: R<1>;
	let mut v478: bool;
	let mut v1389: R<1>;
	let mut v1391: R<1>;
	let mut v1392: R<1>;
	let mut v1395: R<1>;
	let mut v1396: R<1>;
	let mut v480: bool;
	let mut v483: R<1>;
	let mut v1397: R<1>;
	let mut v1398: bool;
	let mut v505: R<1>;
	let mut v503: R<1>;
	let mut v487: R<2>;
	let mut v488: R<1>;
	let mut v491: R<1>;
	let mut v492: R<1>;
	let mut v493: R<1>;
	let mut v498: R<1>;
	let mut v499: bool;
	let mut v1443: R<1>;
	let mut v1444: u32;
	let mut v1445: R<1>;
	let mut v1446: R<1>;
	let mut v1447: R<1>;
	let mut v506: R<1>;
	let mut v508: R<1>;
	let mut v509: u32;
	let mut v510: R<1>;
	let mut v511: R<1>;
	let mut v732: R<1>;
	let mut v733: R<1>;
	let mut v736: R<1>;
	let mut v1448: bool;
	let mut v512: bool;
	let mut v737: R<2>;
	let mut v738: R<2>;
	let mut v739: R<1>;
	let mut v740: R<2>;
	let mut v742: R<1>;
	let mut v743: R<2>;
	let mut v744: R<2>;
	let mut v745: R<2>;
	let mut v746: R<1>;
	let mut v748: R<1>;
	let mut v749: R<1>;
	let mut v750: bool;
	let mut v1457: R<1>;
	let mut v1458: R<1>;
	let mut v1459: bool;
	let mut v1450: R<1>;
	let mut v1451: R<1>;
	let mut v1452: R<1>;
	let mut v518: R<1>;
	let mut v522: R<1>;
	let mut v523: R<1>;
	let mut v524: bool;
	let mut v514: R<1>;
	let mut v752: R<2>;
	let mut v754: R<1>;
	let mut v756: R<1>;
	let mut v757: R<1>;
	let mut v758: R<1>;
	let mut v759: R<1>;
	let mut v760: R<1>;
	let mut v761: R<1>;
	let mut v762: R<1>;
	let mut v765: R<1>;
	let mut v766: R<1>;
	let mut v767: R<1>;
	let mut v768: R<1>;
	let mut v1463: R<1>;
	let mut v1465: R<1>;
	let mut v1466: R<1>;
	let mut v1467: R<1>;
	let mut v1468: R<1>;
	let mut v1469: R<1>;
	let mut v1470: bool;
	let mut v1453: R<1>;
	let mut v1454: bool;
	let mut v527: R<1>;
	let mut v528: R<1>;
	let mut v529: R<1>;
	let mut v530: R<1>;
	let mut v531: bool;
	let mut v515: R<1>;
	let mut v516: R<1>;
	let mut v593: R<1>;
	let mut v594: u32;
	let mut v595: R<1>;
	let mut v769: R<1>;
	let mut v770: R<1>;
	let mut v771: bool;
	let mut v1473: R<2>;
	let mut v1474: R<2>;
	let mut v1475: R<1>;
	let mut v1476: R<1>;
	let mut v1478: R<1>;
	let mut v1480: R<1>;
	let mut v1481: R<1>;
	let mut v1482: R<1>;
	let mut v1483: bool;
	let mut v1486: R<1>;
	let mut v1487: R<1>;
	let mut v1488: R<1>;
	let mut v1571: R<1>;
	let mut v1573: R<1>;
	let mut v536: R<1>;
	let mut v537: R<1>;
	let mut v538: R<1>;
	let mut v543: R<1>;
	let mut v544: bool;
	let mut v547: R<1>;
	let mut v596: bool;
	let mut v775: R<1>;
	let mut v776: R<1>;
	let mut v777: R<1>;
	let mut v778: R<1>;
	let mut v779: R<1>;
	let mut v780: R<1>;
	let mut v1492: R<2>;
	let mut v1493: R<1>;
	let mut v1495: R<1>;
	let mut v1496: R<1>;
	let mut v1497: R<1>;
	let mut v1498: R<1>;
	let mut v1499: R<1>;
	let mut v1500: R<1>;
	let mut v1506: R<1>;
	let mut v1507: R<1>;
	let mut v1510: R<1>;
	let mut v1511: R<1>;
	let mut v1512: R<1>;
	let mut v1513: R<1>;
	let mut v1489: R<1>;
	let mut v1490: bool;
	let mut v550: R<1>;
	let mut v551: R<1>;
	let mut v548: bool;
	let mut v607: R<1>;
	let mut v610: R<1>;
	let mut v611: R<1>;
	let mut v612: bool;
	let mut v598: R<1>;
	let mut v785: R<1>;
	let mut v788: R<1>;
	let mut v781: R<1>;
	let mut v782: bool;
	let mut v1515: R<1>;
	let mut v1516: R<1>;
	let mut v1517: R<1>;
	let mut v1518: R<1>;
	let mut v1519: R<1>;
	let mut v1521: R<1>;
	let mut v1522: R<1>;
	let mut v1523: R<1>;
	let mut v1524: R<1>;
	let mut v1525: R<1>;
	let mut v1526: bool;
	let mut v1562: u32;
	let mut v557: R<1>;
	let mut v615: u64;
	let mut v619: R<1>;
	let mut v620: R<1>;
	let mut v621: R<1>;
	let mut v622: R<1>;
	let mut v623: bool;
	let mut v600: R<1>;
	let mut v603: R<1>;
	let mut v604: R<1>;
	let mut v605: bool;
	let mut v789: R<1>;
	let mut v790: R<1>;
	let mut v792: R<1>;
	let mut v793: R<1>;
	let mut v794: R<1>;
	let mut v795: R<1>;
	let mut v797: R<1>;
	let mut v798: R<1>;
	let mut v801: R<1>;
	let mut v803: R<1>;
	let mut v804: u32;
	let mut v805: R<1>;
	let mut v806: R<1>;
	let mut v807: R<1>;
	let mut v808: R<1>;
	let mut v809: R<1>;
	let mut v1335: u32;
	let mut v1530: R<1>;
	let mut v1546: R<2>;
	let mut v1547: R<2>;
	let mut v1554: R<2>;
	let mut v1555: R<2>;
	let mut v567: R<1>;
	let mut v576: R<1>;
	let mut v569: R<2>;
	let mut v570: R<1>;
	let mut v571: R<2>;
	let mut v572: R<1>;
	let mut v573: R<2>;
	let mut v574: R<1>;
	let mut v558: R<1>;
	let mut v559: u64;
	let mut v562: R<1>;
	let mut v563: R<1>;
	let mut v564: R<1>;
	let mut v565: bool;
	let mut v626: u32;
	let mut v629: R<1>;
	let mut v632: R<1>;
	let mut v633: R<1>;
	let mut v634: R<1>;
	let mut v639: R<1>;
	let mut v640: bool;
	let mut v810: bool;
	let mut v577: R<1>;
	let mut v579: R<1>;
	let mut v580: R<1>;
	let mut v583: R<1>;
	let mut v643: R<1>;
	let mut v644: R<1>;
	let mut v647: R<1>;
	let mut v821: R<1>;
	let mut v822: R<1>;
	let mut v823: bool;
	let mut v812: R<1>;
	let mut v813: R<1>;
	let mut v814: R<1>;
	let mut v815: R<1>;
	let mut v816: R<1>;
	let mut v584: R<1>;
	let mut v585: R<1>;
	let mut v586: R<1>;
	let mut v587: R<1>;
	let mut v588: bool;
	let mut v648: R<2>;
	let mut v649: R<1>;
	let mut v651: R<1>;
	let mut v654: R<1>;
	let mut v655: R<1>;
	let mut v656: bool;
	let mut v826: R<2>;
	let mut v827: R<1>;
	let mut v828: R<1>;
	let mut v831: R<1>;
	let mut v832: R<1>;
	let mut v833: R<1>;
	let mut v834: R<1>;
	let mut v835: R<1>;
	let mut v836: bool;
	let mut v817: R<1>;
	let mut v818: bool;
	let mut v590: u32;
	let mut v658: R<1>;
	let mut v661: R<1>;
	let mut v662: u32;
	let mut v663: R<1>;
	let mut v839: R<1>;
	let mut v840: R<1>;
	let mut v841: R<1>;
	let mut v842: bool;
	let mut v845: R<1>;
	let mut v846: R<1>;
	let mut v866: R<1>;
	let mut v867: R<1>;
	let mut v868: bool;
	let mut v664: bool;
	let mut v848: R<2>;
	let mut v849: R<1>;
	let mut v851: R<1>;
	let mut v854: R<1>;
	let mut v871: R<1>;
	let mut v872: R<1>;
	let mut v875: R<1>;
	let mut v666: bool;
	let mut v855: R<1>;
	let mut v856: R<1>;
	let mut v857: R<1>;
	let mut v859: R<1>;
	let mut v860: R<1>;
	let mut v861: R<1>;
	let mut v863: u32;
	let mut v876: R<1>;
	let mut v877: bool;
	let mut v670: R<1>;
	let mut v673: R<1>;
	let mut v886: R<1>;
	let mut v887: u32;
	let mut v888: R<1>;
	let mut v881: R<1>;
	let mut v882: R<1>;
	let mut v883: R<1>;
	let mut v884: R<1>;
	let mut v674: R<1>;
	let mut v675: R<1>;
	let mut v676: bool;
	let mut v889: bool;
	let mut v681: R<1>;
	let mut v682: R<1>;
	let mut v683: R<1>;
	let mut v684: R<1>;
	let mut v685: R<1>;
	let mut v686: R<1>;
	let mut v687: bool;
	let mut v910: bool;
	let mut v891: R<1>;
	let mut v952: R<1>;
	let mut v953: R<1>;
	let mut v954: R<1>;
	let mut v957: R<1>;
	let mut v958: R<1>;
	let mut v959: R<1>;
	let mut v960: R<1>;
	let mut v961: R<1>;
	let mut v962: R<1>;
	let mut v963: R<1>;
	let mut v965: R<1>;
	let mut v967: R<1>;
	let mut v968: R<1>;
	let mut v970: R<1>;
	let mut v971: R<1>;
	let mut v972: bool;
	let mut v975: R<1>;
	let mut v976: R<1>;
	let mut v977: R<1>;
	let mut v978: R<1>;
	let mut v979: R<1>;
	let mut v692: R<1>;
	let mut v693: R<1>;
	let mut v694: R<1>;
	let mut v699: R<1>;
	let mut v700: bool;
	let mut v703: R<2>;
	let mut v914: R<1>;
	let mut v917: R<1>;
	let mut v892: R<1>;
	let mut v894: R<1>;
	let mut v895: R<1>;
	let mut v896: R<1>;
	let mut v897: R<1>;
	let mut v898: R<1>;
	let mut v899: R<1>;
	let mut v901: R<1>;
	let mut v902: R<1>;
	let mut v903: R<1>;
	let mut v904: R<1>;
	let mut v905: R<1>;
	let mut v906: R<1>;
	let mut v907: R<1>;
	let mut v908: R<1>;
	let mut v984: R<1>;
	let mut v987: R<1>;
	let mut v988: R<1>;
	let mut v989: R<1>;
	let mut v990: bool;
	let mut v980: R<1>;
	let mut v981: R<1>;
	let mut v982: bool;
	let mut v722: R<1>;
	let mut v723: R<1>;
	let mut v726: R<1>;
	let mut v704: R<2>;
	let mut v709: R<1>;
	let mut v711: R<1>;
	let mut v713: R<1>;
	let mut v716: R<1>;
	let mut v717: R<1>;
	let mut v718: R<1>;
	let mut v719: R<1>;
	let mut v720: bool;
	let mut v918: R<1>;
	let mut v919: R<1>;
	let mut v920: bool;
	let mut v993: R<1>;
	let mut v994: R<1>;
	let mut v995: bool;
	let mut v998: R<1>;
	let mut v1028: R<1>;
	let mut v1031: R<1>;
	let mut v1032: R<1>;
	let mut v1033: bool;
	let mut v727: R<2>;
	let mut v729: u32;
	let mut v926: R<2>;
	let mut v927: R<1>;
	let mut v929: R<1>;
	let mut v930: R<1>;
	let mut v931: R<1>;
	let mut v932: bool;
	let mut v1012: R<1>;
	let mut v1013: R<1>;
	let mut v1014: R<1>;
	let mut v1015: bool;
	let mut v1018: R<1>;
	let mut v1001: R<1>;
	let mut v1002: R<1>;
	let mut v1003: R<1>;
	let mut v1004: R<1>;
	let mut v1007: R<1>;
	let mut v1008: R<1>;
	let mut v1010: R<1>;
	let mut v1037: R<1>;
	let mut v1038: R<1>;
	let mut v1039: bool;
	let mut v1042: R<1>;
	let mut v1043: R<1>;
	let mut v935: R<1>;
	let mut v938: R<1>;
	let mut v941: R<1>;
	let mut v1021: R<1>;
	let mut v1022: R<1>;
	let mut v1025: R<1>;
	let mut v1019: R<1>;
	let mut v1095: R<1>;
	let mut v1096: R<1>;
	let mut v1098: R<1>;
	let mut v1099: R<1>;
	let mut v1101: R<1>;
	let mut v1102: R<1>;
	let mut v1106: R<1>;
	let mut v1109: R<1>;
	let mut v1053: R<2>;
	let mut v1066: R<2>;
	let mut v1068: R<1>;
	let mut v1076: R<2>;
	let mut v1077: R<2>;
	let mut v1084: R<2>;
	let mut v1194: R<1>;
	let mut v1195: u32;
	let mut v1196: R<1>;
	let mut v942: R<1>;
	let mut v943: R<1>;
	let mut v944: R<1>;
	let mut v945: R<1>;
	let mut v946: bool;
	let mut v1026: R<1>;
	let mut v1111: R<1>;
	let mut v1112: R<1>;
	let mut v1113: bool;
	let mut v1197: bool;
	let mut v948: u32;
	let mut v1115: R<2>;
	let mut v1116: R<1>;
	let mut v1118: R<1>;
	let mut v1119: R<1>;
	let mut v1120: bool;
	let mut v1123: R<1>;
	let mut v1216: R<1>;
	let mut v1217: R<1>;
	let mut v1218: bool;
	let mut v1199: R<1>;
	let mut v1130: R<2>;
	let mut v1131: R<1>;
	let mut v1133: R<1>;
	let mut v1134: R<1>;
	let mut v1135: bool;
	let mut v1125: R<1>;
	let mut v1126: R<1>;
	let mut v1127: R<1>;
	let mut v1128: bool;
	let mut v1221: R<2>;
	let mut v1222: R<1>;
	let mut v1223: R<1>;
	let mut v1225: R<1>;
	let mut v1229: R<2>;
	let mut v1232: R<1>;
	let mut v1233: R<1>;
	let mut v1234: bool;
	let mut v1209: R<1>;
	let mut v1211: R<1>;
	let mut v1212: R<1>;
	let mut v1213: R<1>;
	let mut v1143: R<1>;
	let mut v1145: R<1>;
	let mut v1146: R<1>;
	let mut v1147: R<1>;
	let mut v1148: R<1>;
	let mut v1149: bool;
	let mut v1176: R<1>;
	let mut v1179: R<1>;
	let mut v1237: R<2>;
	let mut v1238: R<1>;
	let mut v1239: R<1>;
	let mut v1242: R<1>;
	let mut v1243: R<1>;
	let mut v1244: R<1>;
	let mut v1245: R<1>;
	let mut v1250: R<2>;
	let mut v1251: R<1>;
	let mut v1252: R<1>;
	let mut v1253: bool;
	let mut v1256: R<1>;
	let mut v1257: R<1>;
	let mut v1153: R<1>;
	let mut v1155: R<1>;
	let mut v1156: R<1>;
	let mut v1158: R<1>;
	let mut v1159: R<1>;
	let mut v1161: R<1>;
	let mut v1162: R<1>;
	let mut v1167: R<1>;
	let mut v1170: R<1>;
	let mut v1184: R<1>;
	let mut v1185: R<1>;
	let mut v1186: R<1>;
	let mut v1187: R<1>;
	let mut v1188: R<1>;
	let mut v1189: R<1>;
	let mut v1190: R<1>;
	let mut v1296: R<1>;
	let mut v1297: R<1>;
	let mut v1298: R<1>;
	let mut v1299: R<1>;
	let mut v1300: R<1>;
	let mut v1301: R<1>;
	let mut v1302: bool;
	let mut v1258: R<1>;
	let mut v1260: R<1>;
	let mut v1263: R<1>;
	let mut v1264: R<1>;
	let mut v1267: R<1>;
	let mut v1279: R<2>;
	let mut v1280: R<2>;
	let mut v1287: R<2>;
	let mut v1288: R<2>;
	let mut v1293: R<1>;
	let mut v1294: bool;
	let mut v1171: R<1>;
	let mut v1172: R<1>;
	let mut v1173: R<1>;
	let mut v1306: R<1>;
	let mut v1309: R<1>;
	let mut v1310: R<1>;
	let mut v1311: R<1>;
	let mut v1312: bool;
	let mut v1332: u32;
	let mut v1315: R<1>;
	let mut v1318: R<1>;
	let mut v1319: bool;
	let mut v1322: R<1>;
	let mut v1323: R<1>;
	let mut v1326: R<1>;
	let mut v1329: R<1>;
	'b5: {
		v24 = k;
		v34 = R([vdupq_n_u32(0); 1]);
		v37 = 0u32;
		v43 = 0i64;
		v59 = (l64(a0)[first(&v24) & 7] as u64);
		v61 = eq64(a0, splat64(v59 as u64));
		v62 = bic_r(v24, v61);
		v63 = (l64(a1)[first(&v24) & 7] as u64);
		v65 = eq64(a1, splat64(v63 as u64));
		v66 = bic_r(v24, v65);
		v67 = orr_r(v62, v66);
		v68 = (l64(a5)[first(&v24) & 7] as u64);
		v70 = eq64(a5, splat64(v68 as u64));
		v71 = bic_r(v24, v70);
		v72 = orr_r(v67, v71);
		v73 = any(&v72);
		if v73 {
			v75 = i82d0f35fa34633f4(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v24, a0, a2);
			v77 = ceq_r(v75, splat(4294967295u32 as u32));
			v78 = and_r(v24, v77);
			v79 = bic_r(v24, v78);
			v80 = any(&v79);
			if v80 {
				v86 = add64(a0, splat64(176u64 as u64));
				v87 = lda_u32(v86, v79);
				v88 = i60c9bb958bfd2cec(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v79, a0, v87, a2, splat(0u32 as u32));
				v89 = lda_u32(v86, v79);
				v90 = i60c9bb958bfd2cec(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v79, a0, v89, a2, splat(1u32 as u32));
				v91 = lda_u32(v86, v79);
				v92 = i60c9bb958bfd2cec(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v79, a0, v91, a2, splat(2u32 as u32));
				v93 = i927b11cdbe3bd432(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v79, a0, a1, v88, v90);
				v95 = lda_u32(add64(a1, splat64(436u64 as u64)), v79);
				v96 = cat_w(v95, R([vdupq_n_u32(0); 1]));
				v98 = lda_u32(add64(a1, splat64(432u64 as u64)), v79);
				v99 = cat_w(v98, R([vdupq_n_u32(0); 1]));
				v101 = lda_u32(add64(a1, splat64(440u64 as u64)), v79);
				v102 = cat_w(v101, R([vdupq_n_u32(0); 1]));
				v103 = fla((cx.fp as u64).wrapping_add(12544), 4);
				v104 = icc6933eb2c64ddef(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v79, a0, v88, v90, splat(if true { u32::MAX } else { 0 }), splat64((0i64 as i64) as u64), splat64((0i64 as i64) as u64));
				{ let i = words1(iota(0)); stj_u32(v79, v104, |j| (((cx.fp as u64).wrapping_add(12544)).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
				(v108, v109, v110, v111, v112, v113, v114, v115) = (v79, splat64((0i64 as i64) as u64), splat64((0i64 as i64) as u64), splat(if true { u32::MAX } else { 0 }), splat(0u32 as u32), splat(4294967295u32 as u32), splat(0u32 as u32), splat(4294967295u32 as u32));
				'l6: loop {
					'b11: {
						v116 = any(&v108);
						if v116 {
							v154 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64).wrapping_add(12544)) as *const u32).add(8 * r))));
							v156 = cne_r(v154, splat(4294967295u32 as u32));
							v157 = and_r(v108, v156);
							v158 = any(&v157);
							if v158 {
								v161 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64).wrapping_add(12544)) as *const u32).add(8 * r))));
								v162 = add64(a0, splat64(180u64 as u64));
								v163 = lda_u32(v162, v157);
								v164 = i60c9bb958bfd2cec(Cx { fp: cx.fp.wrapping_add(28160), ..cx }, v157, a0, v163, v161, splat(2u32 as u32));
								v165 = bsl_w(v157, v164, v109);
								v166 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64).wrapping_add(12544)) as *const u32).add(8 * r))));
								v167 = lda_u32(v162, v157);
								v168 = i60c9bb958bfd2cec(Cx { fp: cx.fp.wrapping_add(28160), ..cx }, v157, a0, v167, v166, splat(3u32 as u32));
								v169 = bsl_w(v157, v168, v110);
								v170 = bsl_r(v157, splat(if false { u32::MAX } else { 0 }), v111);
								v171 = lda_u32(v162, v157);
								v172 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64).wrapping_add(12544)) as *const u32).add(8 * r))));
								v173 = i60c9bb958bfd2cec(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v157, a0, v171, v172, splat(4u32 as u32));
								v174 = ibf0aac7b214b037d(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v157, a1, v173);
								v176 = ceq_r(v174, R([vdupq_n_u32(0); 1]));
								v177 = and_r(v157, v176);
								v179 = bsl_r(v177, add_r(v112, splat(1u32 as u32)), v112);
								v180 = cgt_r(a3, splat(0u32 as u32));
								v183 = and_r(v180, ceq_r(v179, a3));
								v184 = and_r(v177, v183);
								v185 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64).wrapping_add(12544)) as *const u32).add(8 * r))));
								v186 = bsl_r(v184, v185, v113);
								v187 = bsl_r(v184, v114, v115);
								v189 = bsl_r(v157, add_r(v114, splat(1u32 as u32)), v114);
								v190 = bic_r(v157, v78);
								v191 = any(&v190);
								if v191 {
									v194 = icc6933eb2c64ddef(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v190, a0, v88, v90, v170, v165, v169);
									{ let i = words1(iota(0)); stj_u32(v190, v194, |j| (((cx.fp as u64).wrapping_add(12544)).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
									(v108, v109, v110, v111, v112, v113, v114, v115) = (v190, v165, v169, v170, v179, v186, v189, v187);
									continue 'l6;
								} else {
									(v118, v119, v120, v121) = (v179, v187, v189, v186);
									break 'b11;
								}
							} else {
								(v118, v119, v120, v121) = (v112, v115, v114, v113);
								break 'b11;
							}
						} else {
							(v118, v119, v120, v121) = (v112, v115, v114, v113);
							break 'b11;
						}
					}
					'b18: {
						v122 = ceq_r(v93, R([vdupq_n_u32(0); 1]));
						v125 = and_r(v122, ceq_r(a3, add_r(v118, splat(1u32 as u32))));
						v126 = ((-1i64 as i32) as i64);
						v127 = iab7a5e3bae83f580(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v79, a0, v88, v90, splat64(v126 as u64), splat64(v126 as u64));
						v130 = add64(a1, cat_w(add_r(a4, splat(0u32 as u32)), R([vdupq_n_u32(0); 1])));
						sta_u32(v130, v79, (lo::<1, 2>(v88)));
						v135 = add64(a1, cat_w(add_r(a4, splat(4u32 as u32)), R([vdupq_n_u32(0); 1])));
						sta_u32(v135, v79, (lo::<1, 2>(v90)));
						v140 = add64(a1, cat_w(add_r(a4, splat(8u32 as u32)), R([vdupq_n_u32(0); 1])));
						v141 = lo::<1, 2>(v92);
						sta_u32(v140, v79, v141);
						v145 = add64(a1, cat_w(add_r(a4, splat(12u32 as u32)), R([vdupq_n_u32(0); 1])));
						v146 = add64(a0, splat64(204u64 as u64));
						v147 = lda_u32(v146, v79);
						v149 = ceq_r(v147, splat(4294967295u32 as u32));
						v150 = and_r(v79, v149);
						v151 = bic_r(v79, v150);
						v152 = any(&v151);
						if v152 {
							'b19: {
								v198 = lda_u32(v146, v151);
								v199 = (words1(v198)[first(&v151) & 7] as u32);
								v200 = icb3c9e06de8c1b7d(Cx { fp: cx.fp.wrapping_add(28672), ..cx }, v151, a0, v199, 0u32, v88);
								v202 = ceq_r(v200, splat(4294967295u32 as u32));
								v203 = bic_r(v151, v202);
								v204 = any(&v203);
								if v204 {
									v254 = lda_u32(v146, v203);
									v255 = i60c9bb958bfd2cec(Cx { fp: cx.fp.wrapping_add(28672), ..cx }, v203, a0, v254, v200, splat(1u32 as u32));
									v257 = bsl_r(v203, (lo::<1, 2>(v255)), splat(4294967295u32 as u32));
									v260 = v257;
									break 'b19;
								} else {
									v260 = splat(4294967295u32 as u32);
									break 'b19;
								}
							}
							v261 = bsl_r(v151, v260, splat(4294967295u32 as u32));
							v207 = v261;
							break 'b18;
						} else {
							v207 = splat(4294967295u32 as u32);
							break 'b18;
						}
					}
					'b23: {
						sta_u32(v145, v79, v207);
						sta_u32(add64(a1, cat_w(add_r(a4, splat(16u32 as u32)), R([vdupq_n_u32(0); 1]))), v79, v119);
						v215 = add64(a1, cat_w(add_r(a4, splat(20u32 as u32)), R([vdupq_n_u32(0); 1])));
						v216 = v93;
						v217 = bic_r(v79, v216);
						v218 = v125;
						v219 = bic_r(v217, v218);
						sta_u32(v215, v79, bsl_r(v217, bsl_r(v219, splat(1u32 as u32), splat(2u32 as u32)), splat(0u32 as u32)));
						v225 = add64(a1, cat_w(add_r(a4, splat(24u32 as u32)), R([vdupq_n_u32(0); 1])));
						v226 = bic_r(v79, v218);
						sta_u32(v225, v79, add_r(v120, bsl_r(v226, splat(0u32 as u32), splat(1u32 as u32))));
						v232 = add64(a1, cat_w(add_r(a4, splat(28u32 as u32)), R([vdupq_n_u32(0); 1])));
						sta_u32(v232, v79, splat(0u32 as u32));
						sta_u32(add64(a1, cat_w(add_r(a4, splat(32u32 as u32)), R([vdupq_n_u32(0); 1]))), v79, v127);
						sta_u32(add64(a1, cat_w(add_r(a4, splat(36u32 as u32)), R([vdupq_n_u32(0); 1]))), v79, a2);
						sta_u32(add64(a1, cat_w(add_r(a4, splat(40u32 as u32)), R([vdupq_n_u32(0); 1]))), v79, a3);
						sta_u32(add64(a1, cat_w(add_r(a4, splat(44u32 as u32)), R([vdupq_n_u32(0); 1]))), v79, splat(0u32 as u32));
						{ let i = words1(iota(0)); stj_u32(v79, splat(0u32 as u32), |j| (((cx.fp as u64).wrapping_add(12544)).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
						v251 = and_r(v79, v218);
						v252 = any(&v251);
						if v252 {
							sta_u32(add64(a1, cat_w(add_r(a4, splat(48u32 as u32)), R([vdupq_n_u32(0); 1]))), v251, splat(7u32 as u32));
							sta_u32(add64(a1, cat_w(add_r(a4, splat(52u32 as u32)), R([vdupq_n_u32(0); 1]))), v251, v141);
							sta_u32(add64(a1, cat_w(add_r(a4, splat(56u32 as u32)), R([vdupq_n_u32(0); 1]))), v251, v127);
							sta_u32(add64(a1, cat_w(add_r(a4, splat(60u32 as u32)), R([vdupq_n_u32(0); 1]))), v251, splat(511u32 as u32));
							sta_u32(add64(a1, cat_w(add_r(a4, splat(64u32 as u32)), R([vdupq_n_u32(0); 1]))), v251, splat(4294967295u32 as u32));
							sta_u32(add64(a1, cat_w(add_r(a4, splat(68u32 as u32)), R([vdupq_n_u32(0); 1]))), v251, splat(4294967295u32 as u32));
							sta_u32(add64(a1, cat_w(add_r(a4, splat(72u32 as u32)), R([vdupq_n_u32(0); 1]))), v251, splat(0u32 as u32));
							(v300, v301, v302, v303, v304) = (v251, 0u32, splat(0u32 as u32), v78, splat(0u32 as u32));
							'l22: loop {
								'b30: {
									v305 = any(&v300);
									if v305 {
										v314 = clt_r(splat(v301 as u32), v127);
										v315 = and_r(v300, v314);
										v316 = any(&v315);
										if v316 {
											'b40: {
												v320 = i48572d7a11f34cb2(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v315, a0, v88, v90, splat64(v126 as u64), splat64(v126 as u64), splat64(((v301 as i64)) as u64));
												v322 = ceq_r(v320, splat(4294967295u32 as u32));
												v323 = and_r(v315, v322);
												v324 = bsl_r(v323, splat(8u32 as u32), v302);
												v325 = orr_r(v303, v323);
												v326 = bic_r(v315, v325);
												v327 = any(&v326);
												if v327 {
													'b46: {
														v330 = cat_w(v320, R([vdupq_n_u32(0); 1]));
														v331 = fla((cx.fp as u64).wrapping_add(14080), 8);
														v332 = i97a8947ee13eed71(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v326, a0, v88, v330, v331);
														v334 = 20u32.wrapping_add(4u32.wrapping_mul(v301));
														v338 = add64(a1, cat_w(add_r(a4, splat(4u32.wrapping_mul(v334) as u32)), R([vdupq_n_u32(0); 1])));
														sta_u32(v338, v326, splat(0u32 as u32));
														v341 = ceq_r(v332, splat(1u32 as u32));
														v342 = and_r(v326, v341);
														v343 = bic_r(v326, v341);
														v344 = any(&v342);
														if v344 {
															v353 = ld64n((cx.fp as u64).wrapping_add(14080) as u64);
															v354 = i6980326f0bbfdfc8(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v342, a1, a4, splat(v334 as u32), v353);
															v356 = cne_r(v354, splat(4294967295u32 as u32));
															v357 = and_r(v342, v356);
															v358 = bic_r(v342, v356);
															v359 = bsl_r(v357, splat(3u32 as u32), v332);
															v365 = lda_u32(add64(a1, cat_w(add_r(a4, mul_r(splat(4u32 as u32), add_r(v354, splat(1u32 as u32)))), R([vdupq_n_u32(0); 1]))), v357);
															v366 = bsl_r(v357, v365, splat(0u32 as u32));
															v367 = any(&v358);
															if v367 {
																v388 = bsl_r(v358, splat(((65024u32 | v301.wrapping_shl(16u32 as u32))) as u32), v366);
																(v370, v371) = (v359, v388);
																break 'b46;
															} else {
																(v370, v371) = (v359, v366);
																break 'b46;
															}
														} else {
															(v370, v371) = (v332, splat(0u32 as u32));
															break 'b46;
														}
													}
													v373 = ceq_r(v370, splat(6u32 as u32));
													v374 = and_r(v343, v373);
													v375 = bic_r(v343, v373);
													v376 = bsl_r(v374, splat(6u32 as u32), v324);
													v377 = orr_r(v325, v374);
													v379 = ceq_r(v370, splat(0u32 as u32));
													v380 = and_r(v375, v379);
													v381 = bsl_r(v380, splat(8u32 as u32), v376);
													v382 = orr_r(v377, v380);
													v383 = bic_r(v326, v382);
													v384 = any(&v383);
													if v384 {
														v391 = ceq_r(v370, splat(4u32 as u32));
														v394 = orr_r(v391, ceq_r(v370, splat(5u32 as u32)));
														v395 = and_r(v383, v394);
														v398 = bsl_r(v395, orr_r(v304, splat(1u32.wrapping_shl(v301 as u32) as u32)), v304);
														sta_u32(v338, v383, v370);
														sta_u32(add64(a1, cat_w(add_r(a4, splat(4u32.wrapping_mul(v334.wrapping_add(1u32)) as u32)), R([vdupq_n_u32(0); 1]))), v383, v371);
														v410 = add64(a1, cat_w(add_r(a4, splat(4u32.wrapping_mul(v334.wrapping_add(2u32)) as u32)), R([vdupq_n_u32(0); 1])));
														v411 = ld64n((cx.fp as u64).wrapping_add(14080) as u64);
														sta_u32(v410, v383, (lo::<1, 2>(v411)));
														v418 = add64(a1, cat_w(add_r(a4, splat(4u32.wrapping_mul(v334.wrapping_add(3u32)) as u32)), R([vdupq_n_u32(0); 1])));
														v419 = ld64n((cx.fp as u64).wrapping_add(14080) as u64);
														sta_u32(v418, v383, (lo::<1, 2>(shr64(v419, (32u64 as u32) % 64))));
														(v347, v348, v349) = (v382, v381, v398);
														break 'b40;
													} else {
														(v347, v348, v349) = (v382, v381, v304);
														break 'b40;
													}
												} else {
													(v347, v348, v349) = (v325, v324, v304);
													break 'b40;
												}
											}
											v350 = bic_r(v315, v347);
											v351 = any(&v350);
											if v351 {
												v426 = v301.wrapping_add(1u32);
												(v300, v301, v302, v303, v304) = (v350, v426, v348, v347, v349);
												continue 'l22;
											} else {
												(v307, v308, v309) = (v347, v349, v348);
												break 'b30;
											}
										} else {
											(v307, v308, v309) = (v303, v304, v302);
											break 'b30;
										}
									} else {
										(v307, v308, v309) = (v303, v304, v302);
										break 'b30;
									}
								}
								v310 = bic_r(v251, v307);
								v311 = any(&v310);
								if v311 {
									sta_u32(add64(a1, cat_w(add_r(a4, splat(76u32 as u32)), R([vdupq_n_u32(0); 1]))), v310, v308);
									v436 = bsl_r(v310, add_r(splat(12u32 as u32), add_r(splat(8u32 as u32), mul_r(splat(4u32 as u32), v127))), splat(12u32 as u32));
									{ let i = words1(iota(0)); stj_u32(v310, splat(1u32 as u32), |j| (((cx.fp as u64).wrapping_add(12544)).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
									v438 = bsl_r(v310, splat(if false { u32::MAX } else { 0 }), splat(if true { u32::MAX } else { 0 }));
									(v293, v294, v295, v296) = (v307, v436, v309, v438);
									break 'b23;
								} else {
									(v293, v294, v295, v296) = (v307, splat(12u32 as u32), v309, splat(if true { u32::MAX } else { 0 }));
									break 'b23;
								}
							}
						} else {
							(v293, v294, v295, v296) = (v78, splat(12u32 as u32), splat(0u32 as u32), splat(if true { u32::MAX } else { 0 }));
							break 'b23;
						}
					}
					v297 = bic_r(v79, v293);
					v298 = any(&v297);
					if v298 {
						(v443, v444, v445, v446, v447, v448, v449, v450, v451) = (v297, 0u32, splat64(0u64 as u64), v294, v293, v295, splat(v37 as u32), splat(v37 as u32), v296);
						'l31: loop {
							'b43: {
								v452 = any(&v443);
								if v452 {
									v461 = clt_r(splat(v444 as u32), v120);
									v462 = and_r(v443, v461);
									v463 = any(&v462);
									if v463 {
										'b55: {
											v466 = (v444 == 0u32);
											if v466 {
												v470 = bsl_r(v462, cne_r(v121, splat(4294967295u32 as u32)), splat(if v466 { u32::MAX } else { 0 }));
												v473 = v470;
												break 'b55;
											} else {
												v473 = splat(if v466 { u32::MAX } else { 0 });
												break 'b55;
											}
										}
										'b63: {
											v474 = v473;
											v475 = and_r(v462, v474);
											v476 = bic_r(v462, v474);
											v477 = bsl_r(v475, v119, splat(4294967295u32 as u32));
											v478 = any(&v476);
											if v478 {
												'b66: {
													v480 = (v444 > 0u32);
													if v480 {
														v505 = splat(if v480 { u32::MAX } else { 0 });
														break 'b66;
													} else {
														v503 = bsl_r(v476, cne_r(v121, splat(4294967295u32 as u32)), splat(if v480 { u32::MAX } else { 0 }));
														v505 = v503;
														break 'b66;
													}
												}
												v506 = orr_r(v505, v125);
												(v508, v509, v510, v511) = (v476, 0u32, v477, splat(4294967295u32 as u32));
												'l70: loop {
													'b83: {
														v512 = any(&v508);
														if v512 {
															v518 = clt_r(splat(v509 as u32), v120);
															v522 = and_r(and_r(v518, ceq_r(v510, splat(4294967295u32 as u32))), v506);
															v523 = and_r(v508, v522);
															v524 = any(&v523);
															if v524 {
																'b99: {
																	v527 = cne_r(a7, splat(4294967295u32 as u32));
																	v528 = v527;
																	v529 = and_r(v523, v528);
																	v530 = bic_r(v523, v528);
																	v531 = any(&v529);
																	if v531 {
																		v536 = and_r(v527, splat(if ((v509 < 64u32)) { u32::MAX } else { 0 }));
																		v537 = and_r(v529, v536);
																		v538 = bic_r(v529, v536);
																		v543 = lda_u32(add64(a5, cat_w(add_r(a7, splat(4u32.wrapping_mul(v509) as u32)), R([vdupq_n_u32(0); 1]))), v537);
																		v544 = any(&v538);
																		if v544 {
																			v550 = i8775a0da821a8fb9(Cx { fp: cx.fp.wrapping_add(29184), ..cx }, v538, a0, v88, v90, splat(v509 as u32));
																			v551 = bsl_r(v538, v550, v543);
																			v547 = v551;
																			break 'b99;
																		} else {
																			v547 = v543;
																			break 'b99;
																		}
																	} else {
																		v547 = splat(v37 as u32);
																		break 'b99;
																	}
																}
																'b120: {
																	v548 = any(&v530);
																	if v548 {
																		'b126: {
																			if ((v509 == 0u32)) {
																				v567 = icc6933eb2c64ddef(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v530, a0, v88, v90, splat(if true { u32::MAX } else { 0 }), splat64((0i64 as i64) as u64), splat64((0i64 as i64) as u64));
																				v576 = v567;
																				break 'b126;
																			} else {
																				v569 = add64(a0, splat64(180u64 as u64));
																				v570 = lda_u32(v569, v530);
																				v571 = i60c9bb958bfd2cec(Cx { fp: cx.fp.wrapping_add(28160), ..cx }, v530, a0, v570, v511, splat(2u32 as u32));
																				v572 = lda_u32(v569, v530);
																				v573 = i60c9bb958bfd2cec(Cx { fp: cx.fp.wrapping_add(28160), ..cx }, v530, a0, v572, v511, splat(3u32 as u32));
																				v574 = icc6933eb2c64ddef(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v530, a0, v88, v90, splat(if false { u32::MAX } else { 0 }), v571, v573);
																				v576 = v574;
																				break 'b126;
																			}
																		}
																		v577 = bsl_r(v530, v576, v547);
																		v557 = v577;
																		break 'b120;
																	} else {
																		v557 = v547;
																		break 'b120;
																	}
																}
																'b133: {
																	v558 = bsl_r(v523, v557, v511);
																	v559 = (v509 as u64);
																	v562 = eq64(and_r(shr64(v445, (v559 as u32) % 64), splat64(1u64 as u64)), splat64(0u64 as u64));
																	v563 = v562;
																	v564 = and_r(v523, v563);
																	v565 = any(&v564);
																	if v565 {
																		v579 = i9e31592877bb48e2(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v564, a0, a1, a4, v446, v88, v90, a5, a7, v509, v558, v93, v125, v92);
																		v580 = bsl_r(v564, v579, v562);
																		v583 = v580;
																		break 'b133;
																	} else {
																		v583 = v562;
																		break 'b133;
																	}
																}
																v584 = v583;
																v585 = and_r(v523, v584);
																v586 = bsl_r(v585, splat(v509 as u32), v510);
																v587 = bic_r(v523, v447);
																v588 = any(&v587);
																if v588 {
																	v590 = v509.wrapping_add(1u32);
																	(v508, v509, v510, v511) = (v587, v590, v586, v558);
																	continue 'l70;
																} else {
																	v514 = v586;
																	break 'b83;
																}
															} else {
																v514 = v510;
																break 'b83;
															}
														} else {
															v514 = v510;
															break 'b83;
														}
													}
													v515 = bic_r(v476, v447);
													v516 = cne_r(v514, splat(4294967295u32 as u32));
													(v593, v594, v595) = (v515, 0u32, v514);
													'l91: loop {
														'b112: {
															v596 = any(&v593);
															if v596 {
																v607 = clt_r(splat(v594 as u32), v120);
																v610 = and_r(v607, ceq_r(v595, splat(4294967295u32 as u32)));
																v611 = and_r(v593, v610);
																v612 = any(&v611);
																if v612 {
																	v615 = (v594 as u64);
																	v619 = eq64(and_r(shr64(v445, (v615 as u32) % 64), splat64(1u64 as u64)), splat64(0u64 as u64));
																	v620 = and_r(v611, v619);
																	v621 = bsl_r(v620, splat(v594 as u32), v595);
																	v622 = bic_r(v611, v447);
																	v623 = any(&v622);
																	if v623 {
																		v626 = v594.wrapping_add(1u32);
																		(v593, v594, v595) = (v622, v626, v621);
																		continue 'l91;
																	} else {
																		v598 = v621;
																		break 'b112;
																	}
																} else {
																	v598 = v595;
																	break 'b112;
																}
															} else {
																v598 = v595;
																break 'b112;
															}
														}
														v600 = and_r(cne_r(v598, splat(4294967295u32 as u32)), splat(if a8 { u32::MAX } else { 0 }));
														v603 = and_r(v600, ceq_r(v516, R([vdupq_n_u32(0); 1])));
														v604 = and_r(v515, v603);
														v605 = any(&v604);
														if v605 {
															'b134: {
																v629 = cne_r(a7, splat(4294967295u32 as u32));
																v632 = and_r(v629, clt_r(v598, splat(64u32 as u32)));
																v633 = and_r(v604, v632);
																v634 = bic_r(v604, v632);
																v639 = lda_u32(add64(a5, cat_w(add_r(a7, mul_r(splat(4u32 as u32), v598)), R([vdupq_n_u32(0); 1]))), v633);
																v640 = any(&v634);
																if v640 {
																	v643 = i8775a0da821a8fb9(Cx { fp: cx.fp.wrapping_add(29184), ..cx }, v634, a0, v88, v90, v598);
																	v644 = bsl_r(v634, v643, v639);
																	v647 = v644;
																	break 'b134;
																} else {
																	v647 = v639;
																	break 'b134;
																}
															}
															v648 = i70e3d41c762c3ed2(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v604, a0, a5, a7, v598, v647);
															v649 = ne64(v648, v96);
															v651 = and_r(v649, ne64(v648, v99));
															v654 = and_r(v651, ne64(v648, v102));
															v655 = and_r(v604, v654);
															v656 = any(&v655);
															if v656 {
																v658 = bsl_r(v655, splat(4294967295u32 as u32), v598);
																(v661, v662, v663) = (v655, 0u32, v658);
																'l146: loop {
																	v664 = any(&v661);
																	if v664 {
																		'b162: {
																			v666 = (v662 < 64u32);
																			if v666 {
																				v670 = bsl_r(v661, ceq_r(v663, splat(4294967295u32 as u32)), splat(if v666 { u32::MAX } else { 0 }));
																				v673 = v670;
																				break 'b162;
																			} else {
																				v673 = splat(if v666 { u32::MAX } else { 0 });
																				break 'b162;
																			}
																		}
																		v674 = v673;
																		v675 = and_r(v661, v674);
																		v676 = any(&v675);
																		if v676 {
																			'b181: {
																				v681 = lda_u8(add64(a5, cat_w(add_r(a6, splat(v662 as u32)), R([vdupq_n_u32(0); 1]))), v675);
																				v682 = v681;
																				v683 = clt_r(v682, v120);
																				v684 = v683;
																				v685 = and_r(v675, v684);
																				v686 = bic_r(v675, v684);
																				v687 = any(&v685);
																				if v687 {
																					'b187: {
																						v692 = and_r(v629, clt_r(v682, splat(64u32 as u32)));
																						v693 = and_r(v685, v692);
																						v694 = bic_r(v685, v692);
																						v699 = lda_u32(add64(a5, cat_w(add_r(a7, mul_r(splat(4u32 as u32), v682)), R([vdupq_n_u32(0); 1]))), v693);
																						v700 = any(&v694);
																						if v700 {
																							v722 = i8775a0da821a8fb9(Cx { fp: cx.fp.wrapping_add(29184), ..cx }, v694, a0, v88, v90, v682);
																							v723 = bsl_r(v694, v722, v699);
																							v726 = v723;
																							break 'b187;
																						} else {
																							v726 = v699;
																							break 'b187;
																						}
																					}
																					v727 = i70e3d41c762c3ed2(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v685, a0, a5, a7, v682, v726);
																					v703 = v727;
																					break 'b181;
																				} else {
																					v703 = splat64(v43 as u64);
																					break 'b181;
																				}
																			}
																			v704 = bsl_w(v686, v96, v703);
																			v709 = and_r(v683, eq64(and_r(shrv64(v445, and_r(lo::<1, 2>(cat_w(v681, R([vdupq_n_u32(0); 1]))), splat(63))), splat64(1u64 as u64)), splat64(0u64 as u64)));
																			v711 = and_r(v709, ne64(v704, v96));
																			v713 = and_r(v711, ne64(v704, v99));
																			v716 = and_r(v713, ne64(v704, v102));
																			v717 = and_r(v675, v716);
																			v718 = bsl_r(v717, v682, v663);
																			v719 = bic_r(v675, v447);
																			v720 = any(&v719);
																			if v720 {
																				v729 = v662.wrapping_add(1u32);
																				(v661, v662, v663) = (v719, v729, v718);
																				continue 'l146;
																			} else {
																				v483 = v718;
																				break 'b63;
																			}
																		} else {
																			v483 = v663;
																			break 'b63;
																		}
																	} else {
																		v483 = v663;
																		break 'b63;
																	}
																}
															} else {
																v483 = v598;
																break 'b63;
															}
														} else {
															v483 = v598;
															break 'b63;
														}
													}
												}
											} else {
												v483 = v477;
												break 'b63;
											}
										}
										'b71: {
											v487 = bsl_w(v462, orr_r(v445, shlv64(splat64(1u64 as u64), and_r(lo::<1, 2>(cat_w(v483, R([vdupq_n_u32(0); 1]))), splat(63)))), v445);
											v488 = cne_r(a7, splat(4294967295u32 as u32));
											v491 = and_r(v488, clt_r(v483, splat(64u32 as u32)));
											v492 = and_r(v462, v491);
											v493 = bic_r(v462, v491);
											v498 = lda_u32(add64(a5, cat_w(add_r(a7, mul_r(splat(4u32 as u32), v483)), R([vdupq_n_u32(0); 1]))), v492);
											v499 = any(&v493);
											if v499 {
												v732 = i8775a0da821a8fb9(Cx { fp: cx.fp.wrapping_add(29184), ..cx }, v493, a0, v88, v90, v483);
												v733 = bsl_r(v493, v732, v498);
												v736 = v733;
												break 'b71;
											} else {
												v736 = v498;
												break 'b71;
											}
										}
										'b84: {
											v737 = fla((cx.fp as u64).wrapping_add(14080), 8);
											v738 = add64(a0, splat64(180u64 as u64));
											v739 = lda_u32(v738, v462);
											v740 = i60c9bb958bfd2cec(Cx { fp: cx.fp.wrapping_add(28160), ..cx }, v462, a0, v739, v736, splat(2u32 as u32));
											{ let i = words1(iota(0)); stj_u64(v462, v740, |j| (((cx.fp as u64).wrapping_add(14080)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
											v742 = lda_u32(v738, v462);
											v743 = i60c9bb958bfd2cec(Cx { fp: cx.fp.wrapping_add(28160), ..cx }, v462, a0, v742, v736, splat(3u32 as u32));
											v744 = i70e3d41c762c3ed2(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v462, a0, a5, a7, v483, v736);
											v745 = ia09ca3d58fdc2a30(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v462, a0, a5, a7, v483, v736);
											v746 = ia1a64ebe4700b643(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v462, a0, v88, v90, a5, a7, v483, v736);
											v748 = eq64(v744, v102);
											v749 = and_r(v462, v748);
											v750 = any(&v749);
											if v750 {
												v752 = fla((cx.fp as u64).wrapping_add(15360), 4);
												{ let i = words1(iota(0)); stj_u32(v749, v446, |j| (((cx.fp as u64).wrapping_add(15360)).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
												v754 = ibdc7056eadb5be3b(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v749, a0, a1, a4, v446, v88, v90, a5, a7, v483, v736, v103, v752);
												v756 = cne_r(v754, splat(0u32 as u32));
												v757 = and_r(v749, v756);
												v758 = bsl_r(v757, v754, v448);
												v759 = orr_r(v447, v757);
												v760 = bic_r(v749, v759);
												v761 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64).wrapping_add(15360)) as *const u32).add(8 * r))));
												v762 = bsl_r(v760, v761, v446);
												(v765, v766, v767, v768) = (v760, v759, v762, v758);
												break 'b84;
											} else {
												(v765, v766, v767, v768) = (v34, v447, v446, v448);
												break 'b84;
											}
										}
										'b104: {
											v769 = bic_r(v462, v765);
											v770 = bic_r(v769, v766);
											v771 = any(&v770);
											if v771 {
												'b113: {
													if v466 {
														v785 = bsl_r(v770, cne_r(v121, splat(4294967295u32 as u32)), splat(if v466 { u32::MAX } else { 0 }));
														v788 = v785;
														break 'b113;
													} else {
														v788 = splat(if v466 { u32::MAX } else { 0 });
														break 'b113;
													}
												}
												v789 = ceq_r(v121, splat(4294967295u32 as u32));
												v790 = eq64(v744, v96);
												v792 = orr_r(v789, v790);
												v793 = bic_r(v770, v792);
												v794 = v788;
												v795 = bic_r(v793, v794);
												v797 = clt_r(v483, v119);
												v798 = bic_r(v795, v797);
												v801 = bsl_r(v793, bsl_r(v795, bsl_r(v798, splat(3u32 as u32), splat(4u32 as u32)), splat(2u32 as u32)), splat(0u32 as u32));
												(v803, v804, v805, v806, v807, v808, v809) = (v770, 0u32, v768, v766, splat(if false { u32::MAX } else { 0 }), splat(if false { u32::MAX } else { 0 }), v450);
												'l125: loop {
													'b137: {
														v810 = any(&v803);
														if v810 {
															v821 = clt_r(splat(v804 as u32), v746);
															v822 = and_r(v803, v821);
															v823 = any(&v822);
															if v823 {
																'b149: {
																	v826 = fla((cx.fp as u64).wrapping_add(16640), 8);
																	v827 = i6986c13b14dd688e(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v822, a0, a1, v88, v90, a5, a7, v483, v736, splat(v804 as u32), v826);
																	v828 = ceq_r(v827, splat(0u32 as u32));
																	v831 = orr_r(v828, ceq_r(v827, splat(254u32 as u32)));
																	v832 = and_r(v822, v831);
																	v833 = bsl_r(v832, splat(8u32 as u32), v805);
																	v834 = orr_r(v806, v832);
																	v835 = bic_r(v822, v834);
																	v836 = any(&v835);
																	if v836 {
																		'b154: {
																			v839 = ceq_r(v827, splat(1u32 as u32));
																			v840 = v839;
																			v841 = and_r(v835, v840);
																			v842 = any(&v841);
																			if v842 {
																				v848 = ld64n((cx.fp as u64).wrapping_add(16640) as u64);
																				v849 = i6980326f0bbfdfc8(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v841, a1, a4, v767, v848);
																				v851 = bsl_r(v841, ceq_r(v849, splat(4294967295u32 as u32)), v839);
																				v854 = v851;
																				break 'b154;
																			} else {
																				v854 = v839;
																				break 'b154;
																			}
																		}
																		v855 = v854;
																		v856 = and_r(v835, v855);
																		v857 = bsl_r(v856, splat(if true { u32::MAX } else { 0 }), v807);
																		v859 = ceq_r(v827, splat(6u32 as u32));
																		v860 = and_r(v835, v859);
																		v861 = bsl_r(v860, splat(if true { u32::MAX } else { 0 }), v808);
																		(v845, v846) = (v857, v861);
																		break 'b149;
																	} else {
																		(v845, v846) = (v807, v808);
																		break 'b149;
																	}
																}
																if v836 {
																	v863 = v804.wrapping_add(1u32);
																	(v803, v804, v805, v806, v807, v808, v809) = (v835, v863, v833, v834, v845, v846, v827);
																	continue 'l125;
																} else {
																	(v812, v813, v814, v815, v816) = (v834, v833, v845, v846, v827);
																	break 'b137;
																}
															} else {
																(v812, v813, v814, v815, v816) = (v806, v805, v807, v808, v809);
																break 'b137;
															}
														} else {
															(v812, v813, v814, v815, v816) = (v806, v805, v807, v808, v809);
															break 'b137;
														}
													}
													v817 = bic_r(v770, v812);
													v818 = any(&v817);
													if v818 {
														'b157: {
															v866 = v790;
															v867 = bic_r(v817, v866);
															v868 = any(&v867);
															if v868 {
																v871 = i1f2cbef78739ecbd(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v867, a1, v745, v746);
																v872 = bsl_r(v867, v871, splat(4294967295u32 as u32));
																v875 = v872;
																break 'b157;
															} else {
																v875 = splat(4294967295u32 as u32);
																break 'b157;
															}
														}
														'b164: {
															v876 = and_r(v817, v866);
															v877 = any(&v876);
															if v877 {
																(v886, v887, v888) = (v876, 0u32, splat(4294967295u32 as u32));
																'l163: loop {
																	'b175: {
																		v889 = any(&v886);
																		if v889 {
																			'b182: {
																				v910 = (v887 < 6u32);
																				if v910 {
																					v914 = bsl_r(v886, ceq_r(v888, splat(4294967295u32 as u32)), splat(if v910 { u32::MAX } else { 0 }));
																					v917 = v914;
																					break 'b182;
																				} else {
																					v917 = splat(if v910 { u32::MAX } else { 0 });
																					break 'b182;
																				}
																			}
																			v918 = v917;
																			v919 = and_r(v886, v918);
																			v920 = any(&v919);
																			if v920 {
																				'b205: {
																					v926 = add64(a1, splat64(((320u32.wrapping_add(4u32.wrapping_mul(7u32.wrapping_add(v887))) as u64)) as u64));
																					v927 = lda_u32(v926, v919);
																					v929 = ne64(cat_w(v927, R([vdupq_n_u32(0); 1])), splat64((0i64 as i64) as u64));
																					v930 = v929;
																					v931 = and_r(v919, v930);
																					v932 = any(&v931);
																					if v932 {
																						v935 = lda_u32(v926, v931);
																						v938 = bsl_r(v931, eq64(cat_w(v935, R([vdupq_n_u32(0); 1])), v745), v929);
																						v941 = v938;
																						break 'b205;
																					} else {
																						v941 = v929;
																						break 'b205;
																					}
																				}
																				v942 = v941;
																				v943 = and_r(v919, v942);
																				v944 = bsl_r(v943, splat(v887 as u32), v888);
																				v945 = bic_r(v919, v812);
																				v946 = any(&v945);
																				if v946 {
																					v948 = v887.wrapping_add(1u32);
																					(v886, v887, v888) = (v945, v948, v944);
																					continue 'l163;
																				} else {
																					v891 = v944;
																					break 'b175;
																				}
																			} else {
																				v891 = v888;
																				break 'b175;
																			}
																		} else {
																			v891 = v888;
																			break 'b175;
																		}
																	}
																	v892 = bic_r(v876, v812);
																	v894 = ceq_r(v891, splat(4294967295u32 as u32));
																	v895 = and_r(v892, v894);
																	v896 = bsl_r(v895, splat(7u32 as u32), v813);
																	v897 = orr_r(v812, v895);
																	v898 = bic_r(v892, v765);
																	v899 = bic_r(v898, v897);
																	v901 = orr_r(v814, v815);
																	v902 = and_r(v899, v901);
																	v903 = bsl_r(v902, splat(5u32 as u32), v896);
																	v904 = orr_r(v897, v902);
																	v905 = bic_r(v899, v765);
																	v906 = bic_r(v905, v904);
																	v907 = bsl_r(v906, splat(5u32 as u32), v449);
																	v908 = bsl_r(v906, v891, v816);
																	(v881, v882, v883, v884) = (v903, v904, v907, v908);
																	break 'b164;
																}
															} else {
																(v881, v882, v883, v884) = (v813, v812, v449, v816);
																break 'b164;
															}
														}
														'b178: {
															if v868 {
																v952 = eq64(v744, v99);
																v953 = and_r(v867, v952);
																v954 = bic_r(v867, v952);
																v957 = and_r(ceq_r(v788, R([vdupq_n_u32(0); 1])), v814);
																v958 = and_r(v953, v957);
																v959 = bsl_r(v958, splat(4u32 as u32), v881);
																v960 = orr_r(v882, v958);
																v961 = bic_r(v953, v765);
																v962 = bic_r(v961, v960);
																v963 = bic_r(v962, v794);
																v965 = bsl_r(v962, bsl_r(v963, splat(4u32 as u32), splat(1u32 as u32)), v883);
																v967 = ceq_r(v875, splat(4294967295u32 as u32));
																v968 = bic_r(v962, v967);
																v970 = bsl_r(v962, bsl_r(v968, v875, splat(255u32 as u32)), v884);
																v971 = bsl_r(v962, splat(1u32 as u32), splat(0u32 as u32));
																v972 = any(&v954);
																if v972 {
																	'b194: {
																		v984 = and_r(v815, v122);
																		v987 = orr_r(v814, and_r(v984, ceq_r(v125, R([vdupq_n_u32(0); 1]))));
																		v988 = v987;
																		v989 = bic_r(v954, v988);
																		v990 = any(&v989);
																		if v990 {
																			'b201: {
																				v993 = v122;
																				v994 = and_r(v989, v993);
																				v995 = any(&v994);
																				if v995 {
																					'b206: {
																						v1012 = eq64(v745, v92);
																						v1013 = v1012;
																						v1014 = bic_r(v994, v1013);
																						v1015 = any(&v1014);
																						if v1015 {
																							v1021 = i9acca7b34e3b2938(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v1014, a0, a5, a7, v483, v745);
																							v1022 = bsl_r(v1014, v1021, v1012);
																							v1025 = v1022;
																							break 'b206;
																						} else {
																							v1025 = v1012;
																							break 'b206;
																						}
																					}
																					v1026 = bsl_r(v994, v1025, v122);
																					v1018 = v1026;
																					break 'b201;
																				} else {
																					v1018 = v122;
																					break 'b201;
																				}
																			}
																			v1019 = bsl_r(v989, v1018, v987);
																			v998 = v1019;
																			break 'b194;
																		} else {
																			v998 = v987;
																			break 'b194;
																		}
																	}
																	v1001 = orr_r(v788, and_r(v998, v451));
																	v1002 = bic_r(v954, v1001);
																	v1003 = v998;
																	v1004 = bic_r(v1002, v1003);
																	v1007 = bsl_r(v954, bsl_r(v1002, bsl_r(v1004, splat(3u32 as u32), splat(2u32 as u32)), splat(1u32 as u32)), v965);
																	v1008 = bic_r(v954, v967);
																	v1010 = bsl_r(v954, bsl_r(v1008, v875, splat(255u32 as u32)), v970);
																	(v975, v976, v977, v978, v979) = (v960, v1007, v1010, v971, v959);
																	break 'b178;
																} else {
																	(v975, v976, v977, v978, v979) = (v960, v965, v970, v971, v959);
																	break 'b178;
																}
															} else {
																(v975, v976, v977, v978, v979) = (v882, v883, v884, splat(0u32 as u32), v881);
																break 'b178;
															}
														}
														v980 = bic_r(v817, v765);
														v981 = bic_r(v980, v975);
														v982 = any(&v981);
														if v982 {
															'b204: {
																v1028 = ceq_r(v976, splat(1u32 as u32));
																v1031 = orr_r(v1028, ceq_r(v976, splat(2u32 as u32)));
																v1032 = and_r(v981, v1031);
																v1033 = any(&v1032);
																if v1033 {
																	'b207: {
																		v1037 = ceq_r(v875, splat(4294967295u32 as u32));
																		v1038 = bic_r(v1032, v1037);
																		v1039 = any(&v1038);
																		if v1039 {
																			v1095 = ceq_r(v875, splat(2u32 as u32));
																			v1096 = bic_r(v1038, v1095);
																			v1098 = ceq_r(v875, splat(3u32 as u32));
																			v1099 = bic_r(v1096, v1098);
																			v1101 = ceq_r(v875, splat(6u32 as u32));
																			v1102 = bic_r(v1099, v1101);
																			v1106 = bsl_r(v1038, bsl_r(v1096, bsl_r(v1099, bsl_r(v1102, splat(1u32 as u32), splat(4294967295u32 as u32)), splat(2u32 as u32)), splat(3u32 as u32)), splat(4294967295u32 as u32));
																			v1109 = v1106;
																			break 'b207;
																		} else {
																			v1109 = splat(4294967295u32 as u32);
																			break 'b207;
																		}
																	}
																	'b217: {
																		v1111 = cne_r(v1109, splat(4294967295u32 as u32));
																		v1112 = and_r(v1032, v1111);
																		v1113 = any(&v1112);
																		if v1113 {
																			v1115 = fla((cx.fp as u64).wrapping_add(18432), 8);
																			v1116 = i6986c13b14dd688e(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v1112, a0, a1, v88, v90, a5, a7, v483, v736, v1109, v1115);
																			v1118 = ceq_r(v1116, splat(1u32 as u32));
																			v1119 = and_r(v1112, v1118);
																			v1120 = any(&v1119);
																			if v1120 {
																				v1130 = ld64n((cx.fp as u64).wrapping_add(18432) as u64);
																				v1131 = i6980326f0bbfdfc8(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v1119, a1, a4, v767, v1130);
																				v1133 = cne_r(v1131, splat(4294967295u32 as u32));
																				v1134 = and_r(v1119, v1133);
																				v1135 = any(&v1134);
																				if v1135 {
																					'b233: {
																						v1143 = lda_u32(add64(a1, cat_w(add_r(a4, mul_r(splat(4u32 as u32), add_r(v1131, splat(1u32 as u32)))), R([vdupq_n_u32(0); 1]))), v1134);
																						v1145 = and_r(R(core::array::from_fn(|r| vshlq_u32(v1143.0[r], vdupq_n_s32(-(((8u32 as u32) % 32) as i32))))), splat(255u32 as u32));
																						v1146 = clt_r(v1145, splat(6u32 as u32));
																						v1147 = v1146;
																						v1148 = and_r(v1134, v1147);
																						v1149 = any(&v1148);
																						if v1149 {
																							v1153 = and_r(R(core::array::from_fn(|r| vshlq_u32(v1143.0[r], vdupq_n_s32(-(((16u32 as u32) % 32) as i32))))), splat(255u32 as u32));
																							v1155 = ceq_r(v1145, splat(2u32 as u32));
																							v1156 = bic_r(v1148, v1155);
																							v1158 = ceq_r(v1145, splat(3u32 as u32));
																							v1159 = bic_r(v1156, v1158);
																							v1161 = ceq_r(v1145, splat(6u32 as u32));
																							v1162 = bic_r(v1159, v1161);
																							v1167 = bsl_r(v1148, ceq_r(v1153, bsl_r(v1156, bsl_r(v1159, bsl_r(v1162, splat(1u32 as u32), splat(4294967295u32 as u32)), splat(2u32 as u32)), splat(3u32 as u32))), v1146);
																							v1170 = v1167;
																							break 'b233;
																						} else {
																							v1170 = v1146;
																							break 'b233;
																						}
																					}
																					v1171 = v1170;
																					v1172 = and_r(v1134, v1171);
																					v1173 = bsl_r(v1172, v1143, splat(4294967295u32 as u32));
																					v1123 = v1173;
																					break 'b217;
																				} else {
																					v1123 = splat(4294967295u32 as u32);
																					break 'b217;
																				}
																			} else {
																				v1123 = splat(4294967295u32 as u32);
																				break 'b217;
																			}
																		} else {
																			v1123 = splat(4294967295u32 as u32);
																			break 'b217;
																		}
																	}
																	'b229: {
																		v1125 = cne_r(v1123, splat(4294967295u32 as u32));
																		v1126 = and_r(v1032, v1125);
																		v1127 = bic_r(v1032, v1125);
																		v1128 = any(&v1126);
																		if v1128 {
																			v1176 = bsl_r(v1126, and_r(v1123, splat(255u32 as u32)), splat(255u32 as u32));
																			v1179 = v1176;
																			break 'b229;
																		} else {
																			v1179 = splat(255u32 as u32);
																			break 'b229;
																		}
																	}
																	v1184 = orr_r(ceq_r(and_r(v93, ceq_r(v875, splat(6u32 as u32))), R([vdupq_n_u32(0); 1])), v788);
																	v1185 = and_r(v1127, v1184);
																	v1186 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64).wrapping_add(12544)) as *const u32).add(8 * r))));
																	v1187 = bsl_r(v1185, v1186, splat(4294967295u32 as u32));
																	v1188 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64).wrapping_add(12544)) as *const u32).add(8 * r))));
																	v1189 = bsl_r(v1185, v1188, v1179);
																	v1190 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64).wrapping_add(12544)) as *const u32).add(8 * r))));
																	{ let i = words1(iota(0)); stj_u32(v1185, add_r(v1190, splat(1u32 as u32)), |j| (((cx.fp as u64).wrapping_add(12544)).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
																	(v1042, v1043) = (v1187, v1189);
																	break 'b204;
																} else {
																	(v1042, v1043) = (splat(4294967295u32 as u32), splat(255u32 as u32));
																	break 'b204;
																}
															}
															sta_u32(add64(a1, cat_w(add_r(a4, mul_r(splat(4u32 as u32), v767)), R([vdupq_n_u32(0); 1]))), v981, v976);
															v1053 = add64(a1, cat_w(add_r(a4, mul_r(splat(4u32 as u32), add_r(v767, splat(1u32 as u32)))), R([vdupq_n_u32(0); 1])));
															sta_u32(v1053, v981, (lo::<1, 2>(v745)));
															sta_u32(add64(a1, cat_w(add_r(a4, mul_r(splat(4u32 as u32), add_r(v767, splat(2u32 as u32)))), R([vdupq_n_u32(0); 1]))), v981, v746);
															v1066 = add64(a1, cat_w(add_r(a4, mul_r(splat(4u32 as u32), add_r(v767, splat(3u32 as u32)))), R([vdupq_n_u32(0); 1])));
															v1068 = orr_r(v977, R(core::array::from_fn(|r| vshlq_u32(v801.0[r], vdupq_n_s32((((8u32 as u32) % 32) as i32))))));
															sta_u32(v1066, v981, orr_r(v1068, R(core::array::from_fn(|r| vshlq_u32(v978.0[r], vdupq_n_s32((((16u32 as u32) % 32) as i32)))))));
															v1076 = add64(a1, cat_w(add_r(a4, mul_r(splat(4u32 as u32), add_r(v767, splat(4u32 as u32)))), R([vdupq_n_u32(0); 1])));
															v1077 = ld64n((cx.fp as u64).wrapping_add(14080) as u64);
															sta_u32(v1076, v981, (lo::<1, 2>(v1077)));
															v1084 = add64(a1, cat_w(add_r(a4, mul_r(splat(4u32 as u32), add_r(v767, splat(5u32 as u32)))), R([vdupq_n_u32(0); 1])));
															sta_u32(v1084, v981, (lo::<1, 2>(v743)));
															sta_u32(add64(a1, cat_w(add_r(a4, mul_r(splat(4u32 as u32), add_r(v767, splat(6u32 as u32)))), R([vdupq_n_u32(0); 1]))), v981, v1042);
															(v1194, v1195, v1196) = (v981, 0u32, splat(0u32 as u32));
															'l208: loop {
																'b220: {
																	v1197 = any(&v1194);
																	if v1197 {
																		v1216 = clt_r(splat(v1195 as u32), v746);
																		v1217 = and_r(v1194, v1216);
																		v1218 = any(&v1217);
																		if v1218 {
																			'b232: {
																				v1221 = fla((cx.fp as u64).wrapping_add(18432), 8);
																				v1222 = i6986c13b14dd688e(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v1217, a0, a1, v88, v90, a5, a7, v483, v736, splat(v1195 as u32), v1221);
																				v1223 = add_r(v767, splat(8u32 as u32));
																				v1225 = add_r(v1223, splat(4u32.wrapping_mul(v1195) as u32));
																				v1229 = add64(a1, cat_w(add_r(a4, mul_r(splat(4u32 as u32), v1225)), R([vdupq_n_u32(0); 1])));
																				sta_u32(v1229, v1217, splat(0u32 as u32));
																				v1232 = ceq_r(v1222, splat(1u32 as u32));
																				v1233 = and_r(v1217, v1232);
																				v1234 = any(&v1233);
																				if v1234 {
																					v1237 = ld64n((cx.fp as u64).wrapping_add(18432) as u64);
																					v1238 = i6980326f0bbfdfc8(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v1233, a1, a4, v1225, v1237);
																					v1239 = cne_r(v1238, splat(4294967295u32 as u32));
																					v1242 = and_r(v1239, cge_r(v1238, v767));
																					v1243 = and_r(v1233, v1242);
																					v1244 = bic_r(v1233, v1242);
																					v1245 = bsl_r(v1243, splat(3u32 as u32), v1222);
																					v1250 = add64(a1, cat_w(add_r(a4, mul_r(splat(4u32 as u32), add_r(v1238, splat(1u32 as u32)))), R([vdupq_n_u32(0); 1])));
																					v1251 = lda_u32(v1250, v1243);
																					v1252 = bsl_r(v1243, v1251, splat(0u32 as u32));
																					v1253 = any(&v1244);
																					if v1253 {
																						v1296 = v1239;
																						v1297 = and_r(v1244, v1296);
																						v1298 = bic_r(v1244, v1296);
																						v1299 = bsl_r(v1297, splat(2u32 as u32), v1245);
																						v1300 = lda_u32(v1250, v1297);
																						v1301 = bsl_r(v1297, v1300, v1252);
																						v1302 = any(&v1298);
																						if v1302 {
																							'b240: {
																								v1306 = and_r(v93, cne_r(v875, splat(4294967295u32 as u32)));
																								v1309 = and_r(v1306, splat(if ((v1195 == 0u32)) { u32::MAX } else { 0 }));
																								v1310 = and_r(v1298, v1309);
																								v1311 = bic_r(v1298, v1309);
																								v1312 = any(&v1310);
																								if v1312 {
																									v1315 = bsl_r(v1310, splat(65535u32 as u32), v1301);
																									v1318 = v1315;
																									break 'b240;
																								} else {
																									v1318 = v1301;
																									break 'b240;
																								}
																							}
																							v1319 = any(&v1311);
																							if v1319 {
																								v1322 = ceq_r(v875, splat(4294967295u32 as u32));
																								v1323 = bic_r(v1311, v1322);
																								v1326 = orr_r(v1043, R(core::array::from_fn(|r| vshlq_u32(bsl_r(v1323, v875, splat(254u32 as u32)).0[r], vdupq_n_s32((((8u32 as u32) % 32) as i32))))));
																								v1329 = bsl_r(v1311, orr_r(v1326, splat(v1195.wrapping_shl(16u32 as u32) as u32)), v1318);
																								(v1256, v1257) = (v1299, v1329);
																								break 'b232;
																							} else {
																								(v1256, v1257) = (v1299, v1318);
																								break 'b232;
																							}
																						} else {
																							(v1256, v1257) = (v1299, v1301);
																							break 'b232;
																						}
																					} else {
																						(v1256, v1257) = (v1245, v1252);
																						break 'b232;
																					}
																				} else {
																					(v1256, v1257) = (v1222, splat(0u32 as u32));
																					break 'b232;
																				}
																			}
																			v1258 = ceq_r(v1256, splat(2u32 as u32));
																			v1260 = orr_r(v1258, ceq_r(v1256, splat(4u32 as u32)));
																			v1263 = orr_r(v1260, ceq_r(v1256, splat(5u32 as u32)));
																			v1264 = and_r(v1217, v1263);
																			v1267 = bsl_r(v1264, orr_r(v1196, splat(1u32.wrapping_shl(v1195 as u32) as u32)), v1196);
																			sta_u32(v1229, v1217, v1256);
																			sta_u32(add64(a1, cat_w(add_r(a4, mul_r(splat(4u32 as u32), add_r(v1225, splat(1u32 as u32)))), R([vdupq_n_u32(0); 1]))), v1217, v1257);
																			v1279 = add64(a1, cat_w(add_r(a4, mul_r(splat(4u32 as u32), add_r(v1225, splat(2u32 as u32)))), R([vdupq_n_u32(0); 1])));
																			v1280 = ld64n((cx.fp as u64).wrapping_add(18432) as u64);
																			sta_u32(v1279, v1217, (lo::<1, 2>(v1280)));
																			v1287 = add64(a1, cat_w(add_r(a4, mul_r(splat(4u32 as u32), add_r(v1225, splat(3u32 as u32)))), R([vdupq_n_u32(0); 1])));
																			v1288 = ld64n((cx.fp as u64).wrapping_add(18432) as u64);
																			sta_u32(v1287, v1217, (lo::<1, 2>(shr64(v1288, (32u64 as u32) % 64))));
																			v1293 = bic_r(v1217, v975);
																			v1294 = any(&v1293);
																			if v1294 {
																				v1332 = v1195.wrapping_add(1u32);
																				(v1194, v1195, v1196) = (v1293, v1332, v1267);
																				continue 'l208;
																			} else {
																				v1199 = v1267;
																				break 'b220;
																			}
																		} else {
																			v1199 = v1196;
																			break 'b220;
																		}
																	} else {
																		v1199 = v1196;
																		break 'b220;
																	}
																}
																sta_u32(add64(a1, cat_w(add_r(a4, mul_r(splat(4u32 as u32), add_r(v767, splat(7u32 as u32)))), R([vdupq_n_u32(0); 1]))), v981, v1199);
																v1209 = bsl_r(v981, add_r(v767, add_r(splat(8u32 as u32), mul_r(splat(4u32 as u32), v746))), v767);
																v1211 = ne64(v744, v96);
																v1212 = and_r(v981, v1211);
																v1213 = bsl_r(v1212, splat(if false { u32::MAX } else { 0 }), v451);
																(v775, v776, v777, v778, v779, v780) = (v975, v1209, v979, v976, v977, v1213);
																break 'b104;
															}
														} else {
															(v775, v776, v777, v778, v779, v780) = (v975, v767, v979, v976, v977, v451);
															break 'b104;
														}
													} else {
														(v775, v776, v777, v778, v779, v780) = (v812, v767, v813, v449, v816, v451);
														break 'b104;
													}
												}
											} else {
												(v775, v776, v777, v778, v779, v780) = (v766, v767, v768, v449, v450, v451);
												break 'b104;
											}
										}
										v781 = bic_r(v462, v775);
										v782 = any(&v781);
										if v782 {
											v1335 = v444.wrapping_add(1u32);
											(v443, v444, v445, v446, v447, v448, v449, v450, v451) = (v781, v1335, v487, v776, v775, v777, v778, v779, v780);
											continue 'l31;
										} else {
											(v454, v455, v456) = (v775, v776, v777);
											break 'b43;
										}
									} else {
										(v454, v455, v456) = (v447, v446, v448);
										break 'b43;
									}
								} else {
									(v454, v455, v456) = (v447, v446, v448);
									break 'b43;
								}
							}
							v457 = bic_r(v297, v454);
							v458 = any(&v457);
							if v458 {
								'b60: {
									v1338 = and_r(v457, v218);
									v1339 = any(&v1338);
									if v1339 {
										sta_u32(add64(a1, cat_w(add_r(a4, mul_r(splat(4u32 as u32), v455)), R([vdupq_n_u32(0); 1]))), v1338, splat(8u32 as u32));
										sta_u32(add64(a1, cat_w(add_r(a4, mul_r(splat(4u32 as u32), add_r(v455, splat(1u32 as u32)))), R([vdupq_n_u32(0); 1]))), v1338, v141);
										sta_u32(add64(a1, cat_w(add_r(a4, mul_r(splat(4u32 as u32), add_r(v455, splat(2u32 as u32)))), R([vdupq_n_u32(0); 1]))), v1338, splat(0u32 as u32));
										sta_u32(add64(a1, cat_w(add_r(a4, mul_r(splat(4u32 as u32), add_r(v455, splat(3u32 as u32)))), R([vdupq_n_u32(0); 1]))), v1338, splat(255u32 as u32));
										sta_u32(add64(a1, cat_w(add_r(a4, mul_r(splat(4u32 as u32), add_r(v455, splat(4u32 as u32)))), R([vdupq_n_u32(0); 1]))), v1338, splat(4294967295u32 as u32));
										sta_u32(add64(a1, cat_w(add_r(a4, mul_r(splat(4u32 as u32), add_r(v455, splat(5u32 as u32)))), R([vdupq_n_u32(0); 1]))), v1338, splat(4294967295u32 as u32));
										sta_u32(add64(a1, cat_w(add_r(a4, mul_r(splat(4u32 as u32), add_r(v455, splat(6u32 as u32)))), R([vdupq_n_u32(0); 1]))), v1338, splat(4294967295u32 as u32));
										sta_u32(add64(a1, cat_w(add_r(a4, mul_r(splat(4u32 as u32), add_r(v455, splat(7u32 as u32)))), R([vdupq_n_u32(0); 1]))), v1338, splat(0u32 as u32));
										v1389 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64).wrapping_add(12544)) as *const u32).add(8 * r))));
										sta_u32(v232, v1338, v1389);
										v1391 = bsl_r(v1338, splat(0u32 as u32), v456);
										v1392 = orr_r(v454, v1338);
										(v1395, v1396) = (v1392, v1391);
										break 'b60;
									} else {
										(v1395, v1396) = (v454, v456);
										break 'b60;
									}
								}
								v1397 = bic_r(v457, v1395);
								v1398 = any(&v1397);
								if v1398 {
									sta_u32(add64(a1, cat_w(add_r(a4, mul_r(splat(4u32 as u32), v455)), R([vdupq_n_u32(0); 1]))), v1397, splat(6u32 as u32));
									sta_u32(add64(a1, cat_w(add_r(a4, mul_r(splat(4u32 as u32), add_r(v455, splat(1u32 as u32)))), R([vdupq_n_u32(0); 1]))), v1397, v141);
									sta_u32(add64(a1, cat_w(add_r(a4, mul_r(splat(4u32 as u32), add_r(v455, splat(2u32 as u32)))), R([vdupq_n_u32(0); 1]))), v1397, v127);
									sta_u32(add64(a1, cat_w(add_r(a4, mul_r(splat(4u32 as u32), add_r(v455, splat(3u32 as u32)))), R([vdupq_n_u32(0); 1]))), v1397, splat(255u32 as u32));
									sta_u32(add64(a1, cat_w(add_r(a4, mul_r(splat(4u32 as u32), add_r(v455, splat(4u32 as u32)))), R([vdupq_n_u32(0); 1]))), v1397, splat(4294967295u32 as u32));
									sta_u32(add64(a1, cat_w(add_r(a4, mul_r(splat(4u32 as u32), add_r(v455, splat(5u32 as u32)))), R([vdupq_n_u32(0); 1]))), v1397, splat(4294967295u32 as u32));
									sta_u32(add64(a1, cat_w(add_r(a4, mul_r(splat(4u32 as u32), add_r(v455, splat(6u32 as u32)))), R([vdupq_n_u32(0); 1]))), v1397, splat(4294967295u32 as u32));
									(v1443, v1444, v1445, v1446, v1447) = (v1397, 0u32, v1396, v1395, splat(0u32 as u32));
									'l69: loop {
										'b80: {
											v1448 = any(&v1443);
											if v1448 {
												v1457 = clt_r(splat(v1444 as u32), v127);
												v1458 = and_r(v1443, v1457);
												v1459 = any(&v1458);
												if v1459 {
													'b96: {
														v1463 = i48572d7a11f34cb2(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v1458, a0, v88, v90, splat64(v126 as u64), splat64(v126 as u64), splat64(((v1444 as i64)) as u64));
														v1465 = ceq_r(v1463, splat(4294967295u32 as u32));
														v1466 = and_r(v1458, v1465);
														v1467 = bsl_r(v1466, splat(8u32 as u32), v1445);
														v1468 = orr_r(v1446, v1466);
														v1469 = bic_r(v1458, v1468);
														v1470 = any(&v1469);
														if v1470 {
															'b105: {
																v1473 = cat_w(v1463, R([vdupq_n_u32(0); 1]));
																v1474 = fla((cx.fp as u64).wrapping_add(14080), 8);
																v1475 = i97a8947ee13eed71(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v1469, a0, v88, v1473, v1474);
																v1476 = add_r(v455, splat(8u32 as u32));
																v1478 = add_r(v1476, splat(4u32.wrapping_mul(v1444) as u32));
																v1480 = ceq_r(v1475, splat(1u32 as u32));
																v1481 = and_r(v1469, v1480);
																v1482 = bic_r(v1469, v1480);
																v1483 = any(&v1481);
																if v1483 {
																	v1492 = ld64n((cx.fp as u64).wrapping_add(14080) as u64);
																	v1493 = i6980326f0bbfdfc8(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v1481, a1, a4, v455, v1492);
																	v1495 = ceq_r(v1493, splat(4294967295u32 as u32));
																	v1496 = and_r(v1481, v1495);
																	v1497 = bsl_r(v1496, splat(6u32 as u32), v1467);
																	v1498 = orr_r(v1468, v1496);
																	v1499 = bic_r(v1481, v1498);
																	v1500 = bsl_r(v1499, splat(2u32 as u32), v1475);
																	v1506 = lda_u32(add64(a1, cat_w(add_r(a4, mul_r(splat(4u32 as u32), add_r(v1493, splat(1u32 as u32)))), R([vdupq_n_u32(0); 1]))), v1499);
																	v1507 = bsl_r(v1499, v1506, splat(0u32 as u32));
																	(v1510, v1511, v1512, v1513) = (v1500, v1497, v1498, v1507);
																	break 'b105;
																} else {
																	(v1510, v1511, v1512, v1513) = (v1475, v1467, v1468, splat(0u32 as u32));
																	break 'b105;
																}
															}
															v1515 = ceq_r(v1510, splat(6u32 as u32));
															v1516 = and_r(v1482, v1515);
															v1517 = bic_r(v1482, v1515);
															v1518 = bsl_r(v1516, splat(6u32 as u32), v1511);
															v1519 = orr_r(v1512, v1516);
															v1521 = ceq_r(v1510, splat(0u32 as u32));
															v1522 = and_r(v1517, v1521);
															v1523 = bsl_r(v1522, splat(8u32 as u32), v1518);
															v1524 = orr_r(v1519, v1522);
															v1525 = bic_r(v1469, v1524);
															v1526 = any(&v1525);
															if v1526 {
																v1530 = bsl_r(v1525, orr_r(v1447, splat(1u32.wrapping_shl(v1444 as u32) as u32)), v1447);
																sta_u32(add64(a1, cat_w(add_r(a4, mul_r(splat(4u32 as u32), v1478)), R([vdupq_n_u32(0); 1]))), v1525, v1510);
																sta_u32(add64(a1, cat_w(add_r(a4, mul_r(splat(4u32 as u32), add_r(v1478, splat(1u32 as u32)))), R([vdupq_n_u32(0); 1]))), v1525, v1513);
																v1546 = add64(a1, cat_w(add_r(a4, mul_r(splat(4u32 as u32), add_r(v1478, splat(2u32 as u32)))), R([vdupq_n_u32(0); 1])));
																v1547 = ld64n((cx.fp as u64).wrapping_add(14080) as u64);
																sta_u32(v1546, v1525, (lo::<1, 2>(v1547)));
																v1554 = add64(a1, cat_w(add_r(a4, mul_r(splat(4u32 as u32), add_r(v1478, splat(3u32 as u32)))), R([vdupq_n_u32(0); 1])));
																v1555 = ld64n((cx.fp as u64).wrapping_add(14080) as u64);
																sta_u32(v1554, v1525, (lo::<1, 2>(shr64(v1555, (32u64 as u32) % 64))));
																(v1486, v1487, v1488) = (v1524, v1523, v1530);
																break 'b96;
															} else {
																(v1486, v1487, v1488) = (v1524, v1523, v1447);
																break 'b96;
															}
														} else {
															(v1486, v1487, v1488) = (v1468, v1467, v1447);
															break 'b96;
														}
													}
													v1489 = bic_r(v1458, v1486);
													v1490 = any(&v1489);
													if v1490 {
														v1562 = v1444.wrapping_add(1u32);
														(v1443, v1444, v1445, v1446, v1447) = (v1489, v1562, v1487, v1486, v1488);
														continue 'l69;
													} else {
														(v1450, v1451, v1452) = (v1486, v1488, v1487);
														break 'b80;
													}
												} else {
													(v1450, v1451, v1452) = (v1446, v1447, v1445);
													break 'b80;
												}
											} else {
												(v1450, v1451, v1452) = (v1446, v1447, v1445);
												break 'b80;
											}
										}
										v1453 = bic_r(v1397, v1450);
										v1454 = any(&v1453);
										if v1454 {
											sta_u32(add64(a1, cat_w(add_r(a4, mul_r(splat(4u32 as u32), add_r(v455, splat(7u32 as u32)))), R([vdupq_n_u32(0); 1]))), v1453, v1451);
											v1571 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64).wrapping_add(12544)) as *const u32).add(8 * r))));
											sta_u32(v232, v1453, v1571);
											v1573 = bsl_r(v1453, splat(0u32 as u32), v1452);
											v84 = v1573;
											break 'b5;
										} else {
											v84 = v1452;
											break 'b5;
										}
									}
								} else {
									v84 = v1396;
									break 'b5;
								}
							} else {
								v84 = v456;
								break 'b5;
							}
						}
					} else {
						v84 = v295;
						break 'b5;
					}
				}
			} else {
				v84 = splat(0u32 as u32);
				break 'b5;
			}
		} else {
			v82 = i961c7fda2d7fac4c(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v24, v59, v63, a2, a3, a4, v68, a6, a7, a8);
			v84 = v82;
			break 'b5;
		}
	}
	return v84;
}

/// `wave_retract_clear_items_n`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i58af0bb6d37e455f(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64) -> u32 {
	let mut v10: R<1>;
	let mut v23: u64;
	let mut v24: u32;
	let mut v30: u32;
	let mut v31: u64;
	let mut v33: u32;
	let mut v34: u32;
	let mut v36: u32;
	let mut v38: u32;
	let mut v41: u32;
	let mut v46: u32;
	let mut v47: u32;
	let mut v53: u32;
	let mut v54: u64;
	let mut v56: u32;
	let mut v57: u32;
	let mut v59: u32;
	let mut v61: u32;
	let mut v64: u32;
	let mut v69: u32;
	let mut v70: u32;
	let mut v76: u32;
	let mut v77: u64;
	let mut v79: u32;
	let mut v80: u32;
	let mut v82: u32;
	let mut v84: u32;
	let mut v87: u32;
	let mut v92: u32;
	let mut v93: u32;
	let mut v99: u32;
	let mut v100: u64;
	let mut v102: u32;
	let mut v103: u32;
	let mut v105: u32;
	let mut v107: u32;
	let mut v110: u32;
	let mut v115: u32;
	let mut v116: u32;
	let mut v122: u32;
	let mut v123: u64;
	let mut v125: u32;
	let mut v126: u32;
	let mut v128: u32;
	let mut v130: u32;
	let mut v133: u32;
	let mut v138: u32;
	let mut v139: u32;
	let mut v145: u32;
	let mut v146: u64;
	let mut v148: u32;
	let mut v149: u32;
	let mut v151: u32;
	let mut v153: u32;
	let mut v156: u32;
	let mut v161: u32;
	let mut v162: u32;
	let mut v168: u32;
	let mut v169: u64;
	let mut v171: u32;
	let mut v172: u32;
	let mut v174: u32;
	let mut v176: u32;
	let mut v179: u32;
	let mut v184: u32;
	let mut v185: u32;
	let mut v191: u32;
	let mut v192: u64;
	let mut v194: u32;
	let mut v195: u32;
	let mut v197: u32;
	let mut v199: u32;
	let mut v202: u32;
	let mut v207: u32;
	'b3: {
		v10 = k;
		v23 = a2.wrapping_add(20u64);
		v24 = (((v23 as u64)) as *const u32).read_unaligned();
		if ((((v24.wrapping_shr(0u32 as u32) & 1u32)) != 0u32)) {
			v30 = (((a1.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
			v31 = i8ec47bca7c5dbbae(Cx { fp: cx.fp.wrapping_add(10240), ..cx }, v10, a0, v30);
			v33 = (((v31.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
			v34 = 320u32.wrapping_add(v33);
			v36 = (((v31.wrapping_add(616u64) as u64)) as *const u32).read_unaligned();
			v38 = v34.wrapping_sub(v36).checked_div(4u32).unwrap_or(0);
			v41 = v38;
			break 'b3;
		} else {
			v41 = 0u32;
			break 'b3;
		}
	}
	'b6: {
		if ((v41 > 0u32)) {
			v46 = v41;
			break 'b6;
		} else {
			v46 = 0u32;
			break 'b6;
		}
	}
	'b9: {
		v47 = (((v23 as u64)) as *const u32).read_unaligned();
		if ((((v47.wrapping_shr(1u32 as u32) & 1u32)) != 0u32)) {
			v53 = (((a1.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
			v54 = i8ec47bca7c5dbbae(Cx { fp: cx.fp.wrapping_add(10240), ..cx }, v10, a0, v53);
			v56 = (((v54.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
			v57 = 320u32.wrapping_add(v56);
			v59 = (((v54.wrapping_add(616u64) as u64)) as *const u32).read_unaligned();
			v61 = v57.wrapping_sub(v59).checked_div(4u32).unwrap_or(0);
			v64 = v61;
			break 'b9;
		} else {
			v64 = 0u32;
			break 'b9;
		}
	}
	'b12: {
		if ((v64 > v46)) {
			v69 = v64;
			break 'b12;
		} else {
			v69 = v46;
			break 'b12;
		}
	}
	'b15: {
		v70 = (((v23 as u64)) as *const u32).read_unaligned();
		if ((((v70.wrapping_shr(2u32 as u32) & 1u32)) != 0u32)) {
			v76 = (((a1.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
			v77 = i8ec47bca7c5dbbae(Cx { fp: cx.fp.wrapping_add(10240), ..cx }, v10, a0, v76);
			v79 = (((v77.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
			v80 = 320u32.wrapping_add(v79);
			v82 = (((v77.wrapping_add(616u64) as u64)) as *const u32).read_unaligned();
			v84 = v80.wrapping_sub(v82).checked_div(4u32).unwrap_or(0);
			v87 = v84;
			break 'b15;
		} else {
			v87 = 0u32;
			break 'b15;
		}
	}
	'b18: {
		if ((v87 > v69)) {
			v92 = v87;
			break 'b18;
		} else {
			v92 = v69;
			break 'b18;
		}
	}
	'b21: {
		v93 = (((v23 as u64)) as *const u32).read_unaligned();
		if ((((v93.wrapping_shr(3u32 as u32) & 1u32)) != 0u32)) {
			v99 = (((a1.wrapping_add(20u64) as u64)) as *const u32).read_unaligned();
			v100 = i8ec47bca7c5dbbae(Cx { fp: cx.fp.wrapping_add(10240), ..cx }, v10, a0, v99);
			v102 = (((v100.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
			v103 = 320u32.wrapping_add(v102);
			v105 = (((v100.wrapping_add(616u64) as u64)) as *const u32).read_unaligned();
			v107 = v103.wrapping_sub(v105).checked_div(4u32).unwrap_or(0);
			v110 = v107;
			break 'b21;
		} else {
			v110 = 0u32;
			break 'b21;
		}
	}
	'b24: {
		if ((v110 > v92)) {
			v115 = v110;
			break 'b24;
		} else {
			v115 = v92;
			break 'b24;
		}
	}
	'b27: {
		v116 = (((v23 as u64)) as *const u32).read_unaligned();
		if ((((v116.wrapping_shr(4u32 as u32) & 1u32)) != 0u32)) {
			v122 = (((a1.wrapping_add(24u64) as u64)) as *const u32).read_unaligned();
			v123 = i8ec47bca7c5dbbae(Cx { fp: cx.fp.wrapping_add(10240), ..cx }, v10, a0, v122);
			v125 = (((v123.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
			v126 = 320u32.wrapping_add(v125);
			v128 = (((v123.wrapping_add(616u64) as u64)) as *const u32).read_unaligned();
			v130 = v126.wrapping_sub(v128).checked_div(4u32).unwrap_or(0);
			v133 = v130;
			break 'b27;
		} else {
			v133 = 0u32;
			break 'b27;
		}
	}
	'b30: {
		if ((v133 > v115)) {
			v138 = v133;
			break 'b30;
		} else {
			v138 = v115;
			break 'b30;
		}
	}
	'b33: {
		v139 = (((v23 as u64)) as *const u32).read_unaligned();
		if ((((v139.wrapping_shr(5u32 as u32) & 1u32)) != 0u32)) {
			v145 = (((a1.wrapping_add(28u64) as u64)) as *const u32).read_unaligned();
			v146 = i8ec47bca7c5dbbae(Cx { fp: cx.fp.wrapping_add(10240), ..cx }, v10, a0, v145);
			v148 = (((v146.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
			v149 = 320u32.wrapping_add(v148);
			v151 = (((v146.wrapping_add(616u64) as u64)) as *const u32).read_unaligned();
			v153 = v149.wrapping_sub(v151).checked_div(4u32).unwrap_or(0);
			v156 = v153;
			break 'b33;
		} else {
			v156 = 0u32;
			break 'b33;
		}
	}
	'b36: {
		if ((v156 > v138)) {
			v161 = v156;
			break 'b36;
		} else {
			v161 = v138;
			break 'b36;
		}
	}
	'b39: {
		v162 = (((v23 as u64)) as *const u32).read_unaligned();
		if ((((v162.wrapping_shr(6u32 as u32) & 1u32)) != 0u32)) {
			v168 = (((a1.wrapping_add(32u64) as u64)) as *const u32).read_unaligned();
			v169 = i8ec47bca7c5dbbae(Cx { fp: cx.fp.wrapping_add(10240), ..cx }, v10, a0, v168);
			v171 = (((v169.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
			v172 = 320u32.wrapping_add(v171);
			v174 = (((v169.wrapping_add(616u64) as u64)) as *const u32).read_unaligned();
			v176 = v172.wrapping_sub(v174).checked_div(4u32).unwrap_or(0);
			v179 = v176;
			break 'b39;
		} else {
			v179 = 0u32;
			break 'b39;
		}
	}
	'b42: {
		if ((v179 > v161)) {
			v184 = v179;
			break 'b42;
		} else {
			v184 = v161;
			break 'b42;
		}
	}
	'b45: {
		v185 = (((v23 as u64)) as *const u32).read_unaligned();
		if ((((v185.wrapping_shr(7u32 as u32) & 1u32)) != 0u32)) {
			v191 = (((a1.wrapping_add(36u64) as u64)) as *const u32).read_unaligned();
			v192 = i8ec47bca7c5dbbae(Cx { fp: cx.fp.wrapping_add(10240), ..cx }, v10, a0, v191);
			v194 = (((v192.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
			v195 = 320u32.wrapping_add(v194);
			v197 = (((v192.wrapping_add(616u64) as u64)) as *const u32).read_unaligned();
			v199 = v195.wrapping_sub(v197).checked_div(4u32).unwrap_or(0);
			v202 = v199;
			break 'b45;
		} else {
			v202 = 0u32;
			break 'b45;
		}
	}
	'b48: {
		if ((v202 > v184)) {
			v207 = v202;
			break 'b48;
		} else {
			v207 = v184;
			break 'b48;
		}
	}
	return v207;
}

/// `wave_head_header_inner`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i58b403c4e032f0a9(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u32, a28: R<1>) {
	let mut v13: R<1>;
	let mut v63: u32;
	let mut v65: u32;
	let mut v66: u32;
	let mut v67: u64;
	let mut v68: u64;
	let mut v70: u64;
	let mut v74: u64;
	let mut v75: u32;
	let mut v79: u32;
	let mut v83: u64;
	let mut v86: u64;
	let mut v92: u64;
	let mut v93: u64;
	let mut v94: u64;
	let mut v97: R<1>;
	let mut v102: u32;
	let mut v103: R<1>;
	let mut v104: R<1>;
	let mut v105: R<1>;
	let mut v106: bool;
	let mut v109: u32;
	let mut v110: bool;
	let mut v113: R<1>;
	let mut v125: R<1>;
	let mut v121: u32;
	let mut v123: R<1>;
	let mut v114: R<1>;
	let mut v115: R<1>;
	let mut v116: R<1>;
	let mut v117: bool;
	let mut v126: R<1>;
	let mut v128: u64;
	let mut v129: u32;
	let mut v135: u64;
	let mut v136: u32;
	let mut v137: u64;
	let mut v139: u32;
	let mut v141: u32;
	let mut v145: u32;
	let mut v153: u32;
	let mut v148: u32;
	let mut v155: u32;
	let mut v156: u64;
	let mut v157: u32;
	let mut v160: u64;
	let mut v161: u32;
	let mut v162: u64;
	let mut v166: u32;
	let mut v169: u64;
	let mut v170: u32;
	let mut v171: u64;
	let mut v172: u32;
	let mut v173: u64;
	let mut v175: u64;
	let mut v188: u64;
	let mut v189: u32;
	let mut v190: u64;
	let mut v192: u32;
	let mut v194: u32;
	let mut v198: u32;
	let mut v180: u32;
	let mut v206: u32;
	let mut v201: u32;
	let mut v208: u32;
	let mut v209: u64;
	let mut v210: u32;
	let mut v213: u64;
	let mut v214: u32;
	let mut v215: u64;
	let mut v219: u32;
	let mut v222: u64;
	let mut v223: u32;
	let mut v224: u64;
	let mut v225: u32;
	let mut v226: u64;
	let mut v228: u64;
	let mut v241: u64;
	let mut v242: u32;
	let mut v243: u64;
	let mut v245: u32;
	let mut v247: u32;
	let mut v251: u32;
	let mut v233: u32;
	let mut v259: u32;
	let mut v254: u32;
	let mut v261: u32;
	let mut v262: u64;
	let mut v263: u32;
	let mut v266: u64;
	let mut v267: u32;
	let mut v268: u64;
	let mut v272: u32;
	let mut v275: u64;
	let mut v276: u32;
	let mut v277: u64;
	let mut v278: u32;
	let mut v279: u64;
	let mut v281: u64;
	let mut v294: u64;
	let mut v295: u32;
	let mut v296: u64;
	let mut v298: u32;
	let mut v300: u32;
	let mut v304: u32;
	let mut v286: u32;
	let mut v312: u32;
	let mut v307: u32;
	let mut v314: u32;
	let mut v315: u64;
	let mut v316: u32;
	let mut v319: u64;
	let mut v320: u32;
	let mut v321: u64;
	let mut v325: u32;
	let mut v328: u64;
	let mut v329: u32;
	let mut v330: u64;
	let mut v331: u32;
	let mut v332: u64;
	let mut v334: u64;
	let mut v347: u64;
	let mut v348: u32;
	let mut v349: u64;
	let mut v351: u32;
	let mut v353: u32;
	let mut v357: u32;
	let mut v339: u32;
	let mut v365: u32;
	let mut v360: u32;
	let mut v367: u32;
	let mut v368: u64;
	let mut v369: u32;
	let mut v372: u64;
	let mut v373: u32;
	let mut v374: u64;
	let mut v378: u32;
	let mut v381: u64;
	let mut v382: u32;
	let mut v383: u64;
	let mut v384: u32;
	let mut v385: u64;
	let mut v387: u64;
	let mut v400: u64;
	let mut v401: u32;
	let mut v402: u64;
	let mut v404: u32;
	let mut v406: u32;
	let mut v410: u32;
	let mut v392: u32;
	let mut v418: u32;
	let mut v413: u32;
	let mut v420: u32;
	let mut v421: u64;
	let mut v422: u32;
	let mut v425: u64;
	let mut v426: u32;
	let mut v427: u64;
	let mut v431: u32;
	let mut v434: u64;
	let mut v435: u32;
	let mut v436: u64;
	let mut v437: u32;
	let mut v438: u64;
	let mut v440: u64;
	let mut v453: u64;
	let mut v454: u32;
	let mut v455: u64;
	let mut v457: u32;
	let mut v459: u32;
	let mut v463: u32;
	let mut v445: u32;
	let mut v471: u32;
	let mut v466: u32;
	let mut v473: u32;
	let mut v474: u64;
	let mut v475: u32;
	let mut v478: u64;
	let mut v479: u32;
	let mut v480: u64;
	let mut v484: u32;
	let mut v487: u64;
	let mut v488: u32;
	let mut v489: u64;
	let mut v490: u32;
	let mut v491: u64;
	let mut v493: u64;
	let mut v506: u64;
	let mut v507: u32;
	let mut v508: u64;
	let mut v510: u32;
	let mut v512: u32;
	let mut v516: u32;
	let mut v498: u32;
	let mut v519: u32;
	let mut v521: u32;
	let mut v522: u64;
	let mut v523: u32;
	let mut v526: u64;
	let mut v527: u32;
	let mut v528: u64;
	let mut v532: u32;
	let mut v535: u64;
	let mut v536: u32;
	let mut v537: u64;
	let mut v538: u32;
	let mut v539: u64;
	let mut v541: u64;
	let mut v546: u32;
	v13 = k;
	v63 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v65 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v66 = (((a3 as u64)) as *const u32).read_unaligned();
	v67 = (cx.fp as u64).wrapping_add(7936);
	v68 = (cx.fp as u64).wrapping_add(13568);
	ia1adea03a870c13e(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v13, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v70 = (cx.fp as u64).wrapping_add(37888);
	core::ptr::copy((v70 as u64) as *const u8, (v68 as u64) as *mut u8, 176);
	core::ptr::copy((v68 as u64) as *const u8, (v67 as u64) as *mut u8, 176);
	v74 = (((v68.wrapping_add(0u64) as u64)) as *const u64).read_unaligned();
	v75 = ie354262465c08638(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v13, a5, a3, a27);
	if ((v75 == 4294967295u32)) {
		return ;
	} else {
		'b7: {
			v79 = i8d3b75f757adcf0e(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v13, a5, a3, v75);
			v83 = a1.wrapping_add((((v75.wrapping_mul(v63) as u64)).wrapping_mul(4u64)));
			v86 = a2.wrapping_add(((v75.wrapping_mul(v65) as u64)));
			v92 = ((v75.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v93 = a4.wrapping_add(v92);
			v94 = a5.wrapping_add(v92);
			v97 = add_r(splat(a27.wrapping_sub(v79).wrapping_mul(8u32) as u32), a28);
			v102 = (((v93.wrapping_add((((0u32.wrapping_add(v66) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v103 = cge_r(v97, splat(v102 as u32));
			v104 = v103;
			v105 = bic_r(v13, v104);
			v106 = any(&v105);
			if v106 {
				'b8: {
					v109 = (((v94.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
					v110 = (v109 != 0u32);
					if v110 {
						v125 = splat(if v110 { u32::MAX } else { 0 });
						break 'b8;
					} else {
						v121 = (((v94.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
						v123 = bsl_r(v105, splat(if ((v121 != 0u32)) { u32::MAX } else { 0 }), splat(if v110 { u32::MAX } else { 0 }));
						v125 = v123;
						break 'b8;
					}
				}
				v126 = bsl_r(v105, v125, v103);
				v113 = v126;
				break 'b7;
			} else {
				v113 = v103;
				break 'b7;
			}
		}
		v114 = v113;
		v115 = and_r(v13, v114);
		v116 = bic_r(v13, v115);
		v117 = any(&v116);
		if v117 {
			'b15: {
				v128 = v86.wrapping_add(16u64);
				v129 = (((v128 as u64)) as *const u32).read_unaligned();
				if ((((v129.wrapping_shr(0u32 as u32) & 1u32)) != 0)) {
					'b17: {
						v135 = v83.wrapping_add(52u64);
						v136 = (((v135 as u64)) as *const u32).read_unaligned();
						v137 = i8ec47bca7c5dbbae(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v116, v67, v136);
						v139 = (((v137.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
						v141 = (((v86.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
						v145 = v139.wrapping_add(128u32.wrapping_mul(v141.wrapping_mul(8u32).wrapping_add(0u32)));
						if v117 {
							v153 = 0u32;
							'l16: loop {
								v155 = (((v83.wrapping_add(20u64) as u64)) as *const u32).read_unaligned();
								v156 = i8ec47bca7c5dbbae(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v116, v67, v155);
								v157 = 4u32.wrapping_mul(v153);
								v160 = v156.wrapping_add(((344u32.wrapping_add(v157) as u64)));
								v161 = (((v135 as u64)) as *const u32).read_unaligned();
								v162 = i8ec47bca7c5dbbae(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v116, v67, v161);
								v166 = (((v162.wrapping_add(((v145.wrapping_add(v157) as u64))) as u64)) as *const u32).read_unaligned();
								(((v160 as u64)) as *mut u32).write_unaligned(v166);
								if v117 {
									v180 = v153.wrapping_add(1u32);
									if v117 {
										if ((v180 < 32u32)) {
											v153 = v180;
											continue 'l16;
										} else {
											break 'b17;
										}
									} else {
										break 'b17;
									}
								} else {
									break 'b17;
								}
							}
						} else {
							break 'b17;
						}
					}
					v169 = v83.wrapping_add(20u64);
					v170 = (((v169 as u64)) as *const u32).read_unaligned();
					v171 = i8ec47bca7c5dbbae(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v116, v67, v170);
					v172 = (((v169 as u64)) as *const u32).read_unaligned();
					v173 = i8315dd7b4d9df540(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v116, v74, v172);
					v175 = (((v173.wrapping_add(24u64) as u64)) as *const u64).read_unaligned();
					i9f90c162bf397842(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v116, v171, v175);
					break 'b15;
				} else {
					break 'b15;
				}
			}
			'b24: {
				v148 = (((v128 as u64)) as *const u32).read_unaligned();
				if ((((v148.wrapping_shr(1u32 as u32) & 1u32)) != 0)) {
					'b28: {
						v188 = v83.wrapping_add(52u64);
						v189 = (((v188 as u64)) as *const u32).read_unaligned();
						v190 = i8ec47bca7c5dbbae(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v116, v67, v189);
						v192 = (((v190.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
						v194 = (((v86.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
						v198 = v192.wrapping_add(128u32.wrapping_mul(v194.wrapping_mul(8u32).wrapping_add(1u32)));
						if v117 {
							v206 = 0u32;
							'l27: loop {
								v208 = (((v83.wrapping_add(24u64) as u64)) as *const u32).read_unaligned();
								v209 = i8ec47bca7c5dbbae(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v116, v67, v208);
								v210 = 4u32.wrapping_mul(v206);
								v213 = v209.wrapping_add(((344u32.wrapping_add(v210) as u64)));
								v214 = (((v188 as u64)) as *const u32).read_unaligned();
								v215 = i8ec47bca7c5dbbae(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v116, v67, v214);
								v219 = (((v215.wrapping_add(((v198.wrapping_add(v210) as u64))) as u64)) as *const u32).read_unaligned();
								(((v213 as u64)) as *mut u32).write_unaligned(v219);
								if v117 {
									v233 = v206.wrapping_add(1u32);
									if v117 {
										if ((v233 < 32u32)) {
											v206 = v233;
											continue 'l27;
										} else {
											break 'b28;
										}
									} else {
										break 'b28;
									}
								} else {
									break 'b28;
								}
							}
						} else {
							break 'b28;
						}
					}
					v222 = v83.wrapping_add(24u64);
					v223 = (((v222 as u64)) as *const u32).read_unaligned();
					v224 = i8ec47bca7c5dbbae(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v116, v67, v223);
					v225 = (((v222 as u64)) as *const u32).read_unaligned();
					v226 = i8315dd7b4d9df540(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v116, v74, v225);
					v228 = (((v226.wrapping_add(24u64) as u64)) as *const u64).read_unaligned();
					i9f90c162bf397842(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v116, v224, v228);
					break 'b24;
				} else {
					break 'b24;
				}
			}
			'b37: {
				v201 = (((v128 as u64)) as *const u32).read_unaligned();
				if ((((v201.wrapping_shr(2u32 as u32) & 1u32)) != 0)) {
					'b41: {
						v241 = v83.wrapping_add(52u64);
						v242 = (((v241 as u64)) as *const u32).read_unaligned();
						v243 = i8ec47bca7c5dbbae(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v116, v67, v242);
						v245 = (((v243.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
						v247 = (((v86.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
						v251 = v245.wrapping_add(128u32.wrapping_mul(v247.wrapping_mul(8u32).wrapping_add(2u32)));
						if v117 {
							v259 = 0u32;
							'l40: loop {
								v261 = (((v83.wrapping_add(28u64) as u64)) as *const u32).read_unaligned();
								v262 = i8ec47bca7c5dbbae(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v116, v67, v261);
								v263 = 4u32.wrapping_mul(v259);
								v266 = v262.wrapping_add(((344u32.wrapping_add(v263) as u64)));
								v267 = (((v241 as u64)) as *const u32).read_unaligned();
								v268 = i8ec47bca7c5dbbae(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v116, v67, v267);
								v272 = (((v268.wrapping_add(((v251.wrapping_add(v263) as u64))) as u64)) as *const u32).read_unaligned();
								(((v266 as u64)) as *mut u32).write_unaligned(v272);
								if v117 {
									v286 = v259.wrapping_add(1u32);
									if v117 {
										if ((v286 < 32u32)) {
											v259 = v286;
											continue 'l40;
										} else {
											break 'b41;
										}
									} else {
										break 'b41;
									}
								} else {
									break 'b41;
								}
							}
						} else {
							break 'b41;
						}
					}
					v275 = v83.wrapping_add(28u64);
					v276 = (((v275 as u64)) as *const u32).read_unaligned();
					v277 = i8ec47bca7c5dbbae(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v116, v67, v276);
					v278 = (((v275 as u64)) as *const u32).read_unaligned();
					v279 = i8315dd7b4d9df540(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v116, v74, v278);
					v281 = (((v279.wrapping_add(24u64) as u64)) as *const u64).read_unaligned();
					i9f90c162bf397842(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v116, v277, v281);
					break 'b37;
				} else {
					break 'b37;
				}
			}
			'b50: {
				v254 = (((v128 as u64)) as *const u32).read_unaligned();
				if ((((v254.wrapping_shr(3u32 as u32) & 1u32)) != 0)) {
					'b54: {
						v294 = v83.wrapping_add(52u64);
						v295 = (((v294 as u64)) as *const u32).read_unaligned();
						v296 = i8ec47bca7c5dbbae(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v116, v67, v295);
						v298 = (((v296.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
						v300 = (((v86.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
						v304 = v298.wrapping_add(128u32.wrapping_mul(v300.wrapping_mul(8u32).wrapping_add(3u32)));
						if v117 {
							v312 = 0u32;
							'l53: loop {
								v314 = (((v83.wrapping_add(32u64) as u64)) as *const u32).read_unaligned();
								v315 = i8ec47bca7c5dbbae(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v116, v67, v314);
								v316 = 4u32.wrapping_mul(v312);
								v319 = v315.wrapping_add(((344u32.wrapping_add(v316) as u64)));
								v320 = (((v294 as u64)) as *const u32).read_unaligned();
								v321 = i8ec47bca7c5dbbae(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v116, v67, v320);
								v325 = (((v321.wrapping_add(((v304.wrapping_add(v316) as u64))) as u64)) as *const u32).read_unaligned();
								(((v319 as u64)) as *mut u32).write_unaligned(v325);
								if v117 {
									v339 = v312.wrapping_add(1u32);
									if v117 {
										if ((v339 < 32u32)) {
											v312 = v339;
											continue 'l53;
										} else {
											break 'b54;
										}
									} else {
										break 'b54;
									}
								} else {
									break 'b54;
								}
							}
						} else {
							break 'b54;
						}
					}
					v328 = v83.wrapping_add(32u64);
					v329 = (((v328 as u64)) as *const u32).read_unaligned();
					v330 = i8ec47bca7c5dbbae(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v116, v67, v329);
					v331 = (((v328 as u64)) as *const u32).read_unaligned();
					v332 = i8315dd7b4d9df540(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v116, v74, v331);
					v334 = (((v332.wrapping_add(24u64) as u64)) as *const u64).read_unaligned();
					i9f90c162bf397842(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v116, v330, v334);
					break 'b50;
				} else {
					break 'b50;
				}
			}
			'b63: {
				v307 = (((v128 as u64)) as *const u32).read_unaligned();
				if ((((v307.wrapping_shr(4u32 as u32) & 1u32)) != 0)) {
					'b67: {
						v347 = v83.wrapping_add(52u64);
						v348 = (((v347 as u64)) as *const u32).read_unaligned();
						v349 = i8ec47bca7c5dbbae(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v116, v67, v348);
						v351 = (((v349.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
						v353 = (((v86.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
						v357 = v351.wrapping_add(128u32.wrapping_mul(v353.wrapping_mul(8u32).wrapping_add(4u32)));
						if v117 {
							v365 = 0u32;
							'l66: loop {
								v367 = (((v83.wrapping_add(36u64) as u64)) as *const u32).read_unaligned();
								v368 = i8ec47bca7c5dbbae(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v116, v67, v367);
								v369 = 4u32.wrapping_mul(v365);
								v372 = v368.wrapping_add(((344u32.wrapping_add(v369) as u64)));
								v373 = (((v347 as u64)) as *const u32).read_unaligned();
								v374 = i8ec47bca7c5dbbae(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v116, v67, v373);
								v378 = (((v374.wrapping_add(((v357.wrapping_add(v369) as u64))) as u64)) as *const u32).read_unaligned();
								(((v372 as u64)) as *mut u32).write_unaligned(v378);
								if v117 {
									v392 = v365.wrapping_add(1u32);
									if v117 {
										if ((v392 < 32u32)) {
											v365 = v392;
											continue 'l66;
										} else {
											break 'b67;
										}
									} else {
										break 'b67;
									}
								} else {
									break 'b67;
								}
							}
						} else {
							break 'b67;
						}
					}
					v381 = v83.wrapping_add(36u64);
					v382 = (((v381 as u64)) as *const u32).read_unaligned();
					v383 = i8ec47bca7c5dbbae(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v116, v67, v382);
					v384 = (((v381 as u64)) as *const u32).read_unaligned();
					v385 = i8315dd7b4d9df540(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v116, v74, v384);
					v387 = (((v385.wrapping_add(24u64) as u64)) as *const u64).read_unaligned();
					i9f90c162bf397842(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v116, v383, v387);
					break 'b63;
				} else {
					break 'b63;
				}
			}
			'b76: {
				v360 = (((v128 as u64)) as *const u32).read_unaligned();
				if ((((v360.wrapping_shr(5u32 as u32) & 1u32)) != 0)) {
					'b80: {
						v400 = v83.wrapping_add(52u64);
						v401 = (((v400 as u64)) as *const u32).read_unaligned();
						v402 = i8ec47bca7c5dbbae(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v116, v67, v401);
						v404 = (((v402.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
						v406 = (((v86.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
						v410 = v404.wrapping_add(128u32.wrapping_mul(v406.wrapping_mul(8u32).wrapping_add(5u32)));
						if v117 {
							v418 = 0u32;
							'l79: loop {
								v420 = (((v83.wrapping_add(40u64) as u64)) as *const u32).read_unaligned();
								v421 = i8ec47bca7c5dbbae(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v116, v67, v420);
								v422 = 4u32.wrapping_mul(v418);
								v425 = v421.wrapping_add(((344u32.wrapping_add(v422) as u64)));
								v426 = (((v400 as u64)) as *const u32).read_unaligned();
								v427 = i8ec47bca7c5dbbae(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v116, v67, v426);
								v431 = (((v427.wrapping_add(((v410.wrapping_add(v422) as u64))) as u64)) as *const u32).read_unaligned();
								(((v425 as u64)) as *mut u32).write_unaligned(v431);
								if v117 {
									v445 = v418.wrapping_add(1u32);
									if v117 {
										if ((v445 < 32u32)) {
											v418 = v445;
											continue 'l79;
										} else {
											break 'b80;
										}
									} else {
										break 'b80;
									}
								} else {
									break 'b80;
								}
							}
						} else {
							break 'b80;
						}
					}
					v434 = v83.wrapping_add(40u64);
					v435 = (((v434 as u64)) as *const u32).read_unaligned();
					v436 = i8ec47bca7c5dbbae(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v116, v67, v435);
					v437 = (((v434 as u64)) as *const u32).read_unaligned();
					v438 = i8315dd7b4d9df540(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v116, v74, v437);
					v440 = (((v438.wrapping_add(24u64) as u64)) as *const u64).read_unaligned();
					i9f90c162bf397842(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v116, v436, v440);
					break 'b76;
				} else {
					break 'b76;
				}
			}
			'b89: {
				v413 = (((v128 as u64)) as *const u32).read_unaligned();
				if ((((v413.wrapping_shr(6u32 as u32) & 1u32)) != 0)) {
					'b93: {
						v453 = v83.wrapping_add(52u64);
						v454 = (((v453 as u64)) as *const u32).read_unaligned();
						v455 = i8ec47bca7c5dbbae(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v116, v67, v454);
						v457 = (((v455.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
						v459 = (((v86.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
						v463 = v457.wrapping_add(128u32.wrapping_mul(v459.wrapping_mul(8u32).wrapping_add(6u32)));
						if v117 {
							v471 = 0u32;
							'l92: loop {
								v473 = (((v83.wrapping_add(44u64) as u64)) as *const u32).read_unaligned();
								v474 = i8ec47bca7c5dbbae(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v116, v67, v473);
								v475 = 4u32.wrapping_mul(v471);
								v478 = v474.wrapping_add(((344u32.wrapping_add(v475) as u64)));
								v479 = (((v453 as u64)) as *const u32).read_unaligned();
								v480 = i8ec47bca7c5dbbae(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v116, v67, v479);
								v484 = (((v480.wrapping_add(((v463.wrapping_add(v475) as u64))) as u64)) as *const u32).read_unaligned();
								(((v478 as u64)) as *mut u32).write_unaligned(v484);
								if v117 {
									v498 = v471.wrapping_add(1u32);
									if v117 {
										if ((v498 < 32u32)) {
											v471 = v498;
											continue 'l92;
										} else {
											break 'b93;
										}
									} else {
										break 'b93;
									}
								} else {
									break 'b93;
								}
							}
						} else {
							break 'b93;
						}
					}
					v487 = v83.wrapping_add(44u64);
					v488 = (((v487 as u64)) as *const u32).read_unaligned();
					v489 = i8ec47bca7c5dbbae(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v116, v67, v488);
					v490 = (((v487 as u64)) as *const u32).read_unaligned();
					v491 = i8315dd7b4d9df540(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v116, v74, v490);
					v493 = (((v491.wrapping_add(24u64) as u64)) as *const u64).read_unaligned();
					i9f90c162bf397842(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v116, v489, v493);
					break 'b89;
				} else {
					break 'b89;
				}
			}
			v466 = (((v128 as u64)) as *const u32).read_unaligned();
			if ((((v466.wrapping_shr(7u32 as u32) & 1u32)) != 0)) {
				'b105: {
					v506 = v83.wrapping_add(52u64);
					v507 = (((v506 as u64)) as *const u32).read_unaligned();
					v508 = i8ec47bca7c5dbbae(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v116, v67, v507);
					v510 = (((v508.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
					v512 = (((v86.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
					v516 = v510.wrapping_add(128u32.wrapping_mul(v512.wrapping_mul(8u32).wrapping_add(7u32)));
					if v117 {
						v519 = 0u32;
						'l104: loop {
							v521 = (((v83.wrapping_add(48u64) as u64)) as *const u32).read_unaligned();
							v522 = i8ec47bca7c5dbbae(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v116, v67, v521);
							v523 = 4u32.wrapping_mul(v519);
							v526 = v522.wrapping_add(((344u32.wrapping_add(v523) as u64)));
							v527 = (((v506 as u64)) as *const u32).read_unaligned();
							v528 = i8ec47bca7c5dbbae(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v116, v67, v527);
							v532 = (((v528.wrapping_add(((v516.wrapping_add(v523) as u64))) as u64)) as *const u32).read_unaligned();
							(((v526 as u64)) as *mut u32).write_unaligned(v532);
							if v117 {
								v546 = v519.wrapping_add(1u32);
								if v117 {
									if ((v546 < 32u32)) {
										v519 = v546;
										continue 'l104;
									} else {
										break 'b105;
									}
								} else {
									break 'b105;
								}
							} else {
								break 'b105;
							}
						}
					} else {
						break 'b105;
					}
				}
				v535 = v83.wrapping_add(48u64);
				v536 = (((v535 as u64)) as *const u32).read_unaligned();
				v537 = i8ec47bca7c5dbbae(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v116, v67, v536);
				v538 = (((v535 as u64)) as *const u32).read_unaligned();
				v539 = i8315dd7b4d9df540(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v116, v74, v538);
				v541 = (((v539.wrapping_add(24u64) as u64)) as *const u64).read_unaligned();
				i9f90c162bf397842(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v116, v537, v541);
				return ;
			} else {
				return ;
			}
		} else {
			return ;
		}
	}
}

