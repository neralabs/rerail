//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use core::arch::aarch64::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::neon::w8::*;
use super::shared::*;

/// `ch_lower`, called.
#[inline(never)]
pub(super) unsafe fn i76c4ce0831b8f183(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: R<2>, a3: R<2>, a4: R<2>, a5: u64, a6: R<2>, a7: R<2>, a8: bool) -> R<2> {
	let mut v24: R<2>;
	let mut v35: R<2>;
	let mut v37: u32;
	let mut v43: i64;
	let mut v60: u32;
	let mut v62: u32;
	let mut v64: u32;
	let mut v65: R<2>;
	let mut v67: R<2>;
	let mut v68: R<2>;
	let mut v69: R<2>;
	let mut v70: bool;
	let mut v72: R<4>;
	let mut v73: R<4>;
	let mut v74: R<4>;
	let mut v75: R<2>;
	let mut v77: u32;
	let mut v78: i64;
	let mut v80: u32;
	let mut v81: i64;
	let mut v83: u32;
	let mut v84: i64;
	let mut v85: R<4>;
	let mut v86: R<2>;
	let mut v92: R<2>;
	let mut v93: R<4>;
	let mut v94: R<4>;
	let mut v95: R<2>;
	let mut v96: R<2>;
	let mut v97: R<2>;
	let mut v98: R<2>;
	let mut v99: R<2>;
	let mut v90: R<2>;
	let mut v100: bool;
	let mut v132: R<2>;
	let mut v134: R<2>;
	let mut v135: R<2>;
	let mut v136: bool;
	let mut v102: R<2>;
	let mut v103: R<2>;
	let mut v104: R<2>;
	let mut v105: R<2>;
	let mut v139: R<2>;
	let mut v140: R<4>;
	let mut v141: R<4>;
	let mut v142: R<2>;
	let mut v143: R<4>;
	let mut v144: R<4>;
	let mut v145: R<2>;
	let mut v146: R<2>;
	let mut v147: R<4>;
	let mut v148: R<2>;
	let mut v150: R<2>;
	let mut v151: R<2>;
	let mut v153: R<2>;
	let mut v154: R<2>;
	let mut v157: R<2>;
	let mut v158: R<2>;
	let mut v159: R<2>;
	let mut v160: R<2>;
	let mut v161: R<2>;
	let mut v163: R<2>;
	let mut v164: R<2>;
	let mut v165: bool;
	let mut v106: R<2>;
	let mut v109: R<2>;
	let mut v110: i64;
	let mut v111: R<2>;
	let mut v112: R<2>;
	let mut v114: R<4>;
	let mut v117: R<2>;
	let mut v119: R<4>;
	let mut v122: R<2>;
	let mut v124: R<4>;
	let mut v125: R<2>;
	let mut v127: R<2>;
	let mut v129: R<4>;
	let mut v168: R<2>;
	let mut v174: R<2>;
	let mut v176: R<2>;
	let mut v180: R<2>;
	let mut v182: R<4>;
	let mut v183: R<2>;
	let mut v184: R<2>;
	let mut v185: R<2>;
	let mut v186: R<2>;
	let mut v190: R<2>;
	let mut v192: R<4>;
	let mut v193: R<2>;
	let mut v197: R<2>;
	let mut v199: R<4>;
	let mut v201: R<2>;
	let mut v205: R<2>;
	let mut v209: R<2>;
	let mut v213: R<2>;
	let mut v218: R<2>;
	let mut v219: bool;
	let mut v221: R<2>;
	let mut v223: R<2>;
	let mut v224: R<2>;
	let mut v225: bool;
	let mut v233: R<2>;
	let mut v237: R<2>;
	let mut v241: R<2>;
	let mut v245: R<2>;
	let mut v249: R<2>;
	let mut v253: R<2>;
	let mut v257: R<2>;
	let mut v270: R<2>;
	let mut v271: u32;
	let mut v272: R<2>;
	let mut v273: R<2>;
	let mut v274: R<2>;
	let mut v263: R<2>;
	let mut v264: R<2>;
	let mut v265: R<2>;
	let mut v266: R<2>;
	let mut v228: R<4>;
	let mut v230: R<2>;
	let mut v275: bool;
	let mut v267: R<2>;
	let mut v268: bool;
	let mut v284: R<2>;
	let mut v285: R<2>;
	let mut v286: bool;
	let mut v277: R<2>;
	let mut v278: R<2>;
	let mut v279: R<2>;
	let mut v413: R<2>;
	let mut v414: u32;
	let mut v415: R<4>;
	let mut v416: R<2>;
	let mut v417: R<2>;
	let mut v418: R<2>;
	let mut v419: R<2>;
	let mut v420: R<2>;
	let mut v421: R<2>;
	let mut v290: R<2>;
	let mut v292: R<2>;
	let mut v293: R<2>;
	let mut v294: R<2>;
	let mut v295: R<2>;
	let mut v296: R<2>;
	let mut v297: bool;
	let mut v280: R<2>;
	let mut v281: bool;
	let mut v422: bool;
	let mut v300: R<4>;
	let mut v301: R<4>;
	let mut v302: R<2>;
	let mut v304: u32;
	let mut v305: u32;
	let mut v306: R<2>;
	let mut v308: R<4>;
	let mut v311: R<2>;
	let mut v312: R<2>;
	let mut v313: R<2>;
	let mut v314: bool;
	let mut v317: R<2>;
	let mut v318: R<2>;
	let mut v319: R<2>;
	let mut v399: R<2>;
	let mut v406: R<2>;
	let mut v408: R<2>;
	let mut v431: R<2>;
	let mut v432: R<2>;
	let mut v433: bool;
	let mut v424: R<2>;
	let mut v425: R<2>;
	let mut v426: R<2>;
	let mut v323: R<4>;
	let mut v324: R<2>;
	let mut v326: R<2>;
	let mut v327: R<2>;
	let mut v328: R<2>;
	let mut v329: R<2>;
	let mut v332: R<2>;
	let mut v335: R<2>;
	let mut v336: R<2>;
	let mut v337: bool;
	let mut v340: R<2>;
	let mut v341: R<2>;
	let mut v320: R<2>;
	let mut v321: bool;
	let mut v436: bool;
	let mut v427: R<2>;
	let mut v428: bool;
	let mut v358: R<2>;
	let mut v343: R<2>;
	let mut v344: R<2>;
	let mut v345: R<2>;
	let mut v346: R<2>;
	let mut v347: R<2>;
	let mut v349: R<2>;
	let mut v350: R<2>;
	let mut v351: R<2>;
	let mut v352: R<2>;
	let mut v353: R<2>;
	let mut v354: bool;
	let mut v396: u32;
	let mut v440: R<2>;
	let mut v443: R<2>;
	let mut v1333: R<2>;
	let mut v1334: bool;
	let mut v361: R<2>;
	let mut v364: R<2>;
	let mut v365: R<2>;
	let mut v368: R<2>;
	let mut v371: u32;
	let mut v372: R<2>;
	let mut v377: u32;
	let mut v378: R<2>;
	let mut v380: R<4>;
	let mut v381: R<4>;
	let mut v385: u32;
	let mut v386: R<2>;
	let mut v388: R<4>;
	let mut v389: R<4>;
	let mut v444: R<2>;
	let mut v445: R<2>;
	let mut v446: R<2>;
	let mut v447: R<2>;
	let mut v448: bool;
	let mut v1338: R<2>;
	let mut v1344: R<2>;
	let mut v1350: R<2>;
	let mut v1356: R<2>;
	let mut v1362: R<2>;
	let mut v1368: R<2>;
	let mut v1374: R<2>;
	let mut v1380: R<2>;
	let mut v1384: R<2>;
	let mut v1386: R<2>;
	let mut v1387: R<2>;
	let mut v1390: R<2>;
	let mut v1391: R<2>;
	let mut v450: bool;
	let mut v453: R<2>;
	let mut v1392: R<2>;
	let mut v1393: bool;
	let mut v475: R<2>;
	let mut v473: R<2>;
	let mut v457: R<4>;
	let mut v458: R<2>;
	let mut v461: R<2>;
	let mut v462: R<2>;
	let mut v463: R<2>;
	let mut v465: R<2>;
	let mut v468: R<2>;
	let mut v469: bool;
	let mut v1396: R<2>;
	let mut v1402: R<2>;
	let mut v1408: R<2>;
	let mut v1414: R<2>;
	let mut v1420: R<2>;
	let mut v1426: R<2>;
	let mut v1432: R<2>;
	let mut v1438: R<2>;
	let mut v1439: u32;
	let mut v1440: R<2>;
	let mut v1441: R<2>;
	let mut v1442: R<2>;
	let mut v476: R<2>;
	let mut v478: R<2>;
	let mut v479: u32;
	let mut v480: R<2>;
	let mut v481: R<2>;
	let mut v699: R<2>;
	let mut v700: R<2>;
	let mut v703: R<2>;
	let mut v1443: bool;
	let mut v482: bool;
	let mut v704: R<4>;
	let mut v705: R<4>;
	let mut v707: R<4>;
	let mut v708: R<4>;
	let mut v709: R<4>;
	let mut v710: R<4>;
	let mut v711: R<2>;
	let mut v713: R<2>;
	let mut v714: R<2>;
	let mut v715: bool;
	let mut v1452: R<2>;
	let mut v1453: R<2>;
	let mut v1454: bool;
	let mut v1445: R<2>;
	let mut v1446: R<2>;
	let mut v1447: R<2>;
	let mut v488: R<2>;
	let mut v492: R<2>;
	let mut v493: R<2>;
	let mut v494: bool;
	let mut v484: R<2>;
	let mut v717: R<4>;
	let mut v719: R<2>;
	let mut v721: R<2>;
	let mut v722: R<2>;
	let mut v723: R<2>;
	let mut v724: R<2>;
	let mut v725: R<2>;
	let mut v726: R<2>;
	let mut v727: R<2>;
	let mut v730: R<2>;
	let mut v731: R<2>;
	let mut v732: R<2>;
	let mut v733: R<2>;
	let mut v1458: R<2>;
	let mut v1460: R<2>;
	let mut v1461: R<2>;
	let mut v1462: R<2>;
	let mut v1463: R<2>;
	let mut v1464: R<2>;
	let mut v1465: bool;
	let mut v1448: R<2>;
	let mut v1449: bool;
	let mut v497: R<2>;
	let mut v498: R<2>;
	let mut v499: R<2>;
	let mut v500: R<2>;
	let mut v501: bool;
	let mut v485: R<2>;
	let mut v486: R<2>;
	let mut v560: R<2>;
	let mut v561: u32;
	let mut v562: R<2>;
	let mut v734: R<2>;
	let mut v735: R<2>;
	let mut v736: bool;
	let mut v1468: R<4>;
	let mut v1469: R<4>;
	let mut v1470: R<2>;
	let mut v1471: R<2>;
	let mut v1473: R<2>;
	let mut v1475: R<2>;
	let mut v1476: R<2>;
	let mut v1477: R<2>;
	let mut v1478: bool;
	let mut v1481: R<2>;
	let mut v1482: R<2>;
	let mut v1483: R<2>;
	let mut v1562: R<2>;
	let mut v1566: R<2>;
	let mut v1568: R<2>;
	let mut v506: R<2>;
	let mut v507: R<2>;
	let mut v508: R<2>;
	let mut v509: u32;
	let mut v510: R<2>;
	let mut v513: R<2>;
	let mut v514: bool;
	let mut v517: R<2>;
	let mut v563: bool;
	let mut v740: R<2>;
	let mut v741: R<2>;
	let mut v742: R<2>;
	let mut v743: R<2>;
	let mut v744: R<2>;
	let mut v745: R<2>;
	let mut v1487: R<4>;
	let mut v1488: R<2>;
	let mut v1490: R<2>;
	let mut v1491: R<2>;
	let mut v1492: R<2>;
	let mut v1493: R<2>;
	let mut v1494: R<2>;
	let mut v1495: R<2>;
	let mut v1498: R<2>;
	let mut v1501: R<2>;
	let mut v1502: R<2>;
	let mut v1505: R<2>;
	let mut v1506: R<2>;
	let mut v1507: R<2>;
	let mut v1508: R<2>;
	let mut v1484: R<2>;
	let mut v1485: bool;
	let mut v520: R<2>;
	let mut v521: R<2>;
	let mut v518: bool;
	let mut v574: R<2>;
	let mut v577: R<2>;
	let mut v578: R<2>;
	let mut v579: bool;
	let mut v565: R<2>;
	let mut v750: R<2>;
	let mut v753: R<2>;
	let mut v746: R<2>;
	let mut v747: bool;
	let mut v1510: R<2>;
	let mut v1511: R<2>;
	let mut v1512: R<2>;
	let mut v1513: R<2>;
	let mut v1514: R<2>;
	let mut v1516: R<2>;
	let mut v1517: R<2>;
	let mut v1518: R<2>;
	let mut v1519: R<2>;
	let mut v1520: R<2>;
	let mut v1521: bool;
	let mut v1557: u32;
	let mut v527: R<2>;
	let mut v582: u64;
	let mut v586: R<2>;
	let mut v587: R<2>;
	let mut v588: R<2>;
	let mut v589: R<2>;
	let mut v590: bool;
	let mut v567: R<2>;
	let mut v570: R<2>;
	let mut v571: R<2>;
	let mut v572: bool;
	let mut v754: R<2>;
	let mut v755: R<2>;
	let mut v757: R<2>;
	let mut v758: R<2>;
	let mut v759: R<2>;
	let mut v760: R<2>;
	let mut v762: R<2>;
	let mut v763: R<2>;
	let mut v766: R<2>;
	let mut v768: R<2>;
	let mut v769: u32;
	let mut v770: R<2>;
	let mut v771: R<2>;
	let mut v772: R<2>;
	let mut v773: R<2>;
	let mut v774: R<2>;
	let mut v1330: u32;
	let mut v1525: R<2>;
	let mut v1527: R<2>;
	let mut v1533: R<2>;
	let mut v1539: R<2>;
	let mut v1541: R<4>;
	let mut v1542: R<4>;
	let mut v1547: R<2>;
	let mut v1549: R<4>;
	let mut v1550: R<4>;
	let mut v537: R<2>;
	let mut v543: R<2>;
	let mut v539: R<4>;
	let mut v540: R<4>;
	let mut v541: R<2>;
	let mut v528: R<2>;
	let mut v529: u64;
	let mut v532: R<2>;
	let mut v533: R<2>;
	let mut v534: R<2>;
	let mut v535: bool;
	let mut v593: u32;
	let mut v596: R<2>;
	let mut v599: R<2>;
	let mut v600: R<2>;
	let mut v601: R<2>;
	let mut v603: R<2>;
	let mut v606: R<2>;
	let mut v607: bool;
	let mut v775: bool;
	let mut v544: R<2>;
	let mut v546: R<2>;
	let mut v547: R<2>;
	let mut v550: R<2>;
	let mut v610: R<2>;
	let mut v611: R<2>;
	let mut v614: R<2>;
	let mut v786: R<2>;
	let mut v787: R<2>;
	let mut v788: bool;
	let mut v777: R<2>;
	let mut v778: R<2>;
	let mut v779: R<2>;
	let mut v780: R<2>;
	let mut v781: R<2>;
	let mut v551: R<2>;
	let mut v552: R<2>;
	let mut v553: R<2>;
	let mut v554: R<2>;
	let mut v555: bool;
	let mut v615: R<4>;
	let mut v616: R<2>;
	let mut v618: R<2>;
	let mut v621: R<2>;
	let mut v622: R<2>;
	let mut v623: bool;
	let mut v791: R<4>;
	let mut v793: R<2>;
	let mut v795: R<2>;
	let mut v796: R<2>;
	let mut v797: R<2>;
	let mut v798: R<2>;
	let mut v799: R<2>;
	let mut v800: bool;
	let mut v782: R<2>;
	let mut v783: bool;
	let mut v557: u32;
	let mut v625: R<2>;
	let mut v628: R<2>;
	let mut v629: u32;
	let mut v630: R<2>;
	let mut v803: R<4>;
	let mut v804: R<4>;
	let mut v805: R<2>;
	let mut v807: R<2>;
	let mut v808: R<2>;
	let mut v809: R<2>;
	let mut v810: R<2>;
	let mut v811: R<2>;
	let mut v812: bool;
	let mut v815: R<2>;
	let mut v816: R<2>;
	let mut v817: R<2>;
	let mut v818: R<2>;
	let mut v846: R<2>;
	let mut v847: R<2>;
	let mut v848: bool;
	let mut v631: bool;
	let mut v822: R<2>;
	let mut v823: R<2>;
	let mut v824: R<2>;
	let mut v825: bool;
	let mut v819: R<2>;
	let mut v820: bool;
	let mut v851: R<2>;
	let mut v852: R<2>;
	let mut v855: R<2>;
	let mut v633: bool;
	let mut v828: R<4>;
	let mut v829: R<2>;
	let mut v831: R<2>;
	let mut v834: R<2>;
	let mut v843: u32;
	let mut v856: R<2>;
	let mut v857: bool;
	let mut v637: R<2>;
	let mut v640: R<2>;
	let mut v835: R<2>;
	let mut v836: R<2>;
	let mut v837: R<2>;
	let mut v839: R<2>;
	let mut v840: R<2>;
	let mut v841: R<2>;
	let mut v866: R<2>;
	let mut v867: u32;
	let mut v868: R<2>;
	let mut v861: R<2>;
	let mut v862: R<2>;
	let mut v863: R<2>;
	let mut v864: R<2>;
	let mut v641: R<2>;
	let mut v642: R<2>;
	let mut v643: bool;
	let mut v869: bool;
	let mut v645: R<2>;
	let mut v648: R<2>;
	let mut v649: R<2>;
	let mut v650: R<2>;
	let mut v651: R<2>;
	let mut v652: R<2>;
	let mut v653: R<2>;
	let mut v654: bool;
	let mut v890: bool;
	let mut v871: R<2>;
	let mut v929: R<2>;
	let mut v930: R<2>;
	let mut v931: R<2>;
	let mut v934: R<2>;
	let mut v935: R<2>;
	let mut v936: R<2>;
	let mut v937: R<2>;
	let mut v938: R<2>;
	let mut v939: R<2>;
	let mut v940: R<2>;
	let mut v942: R<2>;
	let mut v944: R<2>;
	let mut v945: R<2>;
	let mut v947: R<2>;
	let mut v948: R<2>;
	let mut v949: bool;
	let mut v952: R<2>;
	let mut v953: R<2>;
	let mut v954: R<2>;
	let mut v955: R<2>;
	let mut v956: R<2>;
	let mut v659: R<2>;
	let mut v660: R<2>;
	let mut v661: R<2>;
	let mut v663: R<2>;
	let mut v666: R<2>;
	let mut v667: bool;
	let mut v670: R<4>;
	let mut v894: R<2>;
	let mut v897: R<2>;
	let mut v872: R<2>;
	let mut v874: R<2>;
	let mut v875: R<2>;
	let mut v876: R<2>;
	let mut v877: R<2>;
	let mut v878: R<2>;
	let mut v879: R<2>;
	let mut v881: R<2>;
	let mut v882: R<2>;
	let mut v883: R<2>;
	let mut v884: R<2>;
	let mut v885: R<2>;
	let mut v886: R<2>;
	let mut v887: R<2>;
	let mut v888: R<2>;
	let mut v961: R<2>;
	let mut v964: R<2>;
	let mut v965: R<2>;
	let mut v966: R<2>;
	let mut v967: bool;
	let mut v957: R<2>;
	let mut v958: R<2>;
	let mut v959: bool;
	let mut v689: R<2>;
	let mut v690: R<2>;
	let mut v693: R<2>;
	let mut v671: R<4>;
	let mut v676: R<2>;
	let mut v678: R<2>;
	let mut v680: R<2>;
	let mut v683: R<2>;
	let mut v684: R<2>;
	let mut v685: R<2>;
	let mut v686: R<2>;
	let mut v687: bool;
	let mut v898: R<2>;
	let mut v899: R<2>;
	let mut v900: bool;
	let mut v970: R<2>;
	let mut v971: R<2>;
	let mut v972: bool;
	let mut v975: R<2>;
	let mut v1005: R<2>;
	let mut v1008: R<2>;
	let mut v1009: R<2>;
	let mut v1010: bool;
	let mut v694: R<4>;
	let mut v696: u32;
	let mut v906: u64;
	let mut v907: u32;
	let mut v909: bool;
	let mut v989: R<2>;
	let mut v990: R<2>;
	let mut v991: R<2>;
	let mut v992: bool;
	let mut v995: R<2>;
	let mut v978: R<2>;
	let mut v979: R<2>;
	let mut v980: R<2>;
	let mut v981: R<2>;
	let mut v984: R<2>;
	let mut v985: R<2>;
	let mut v987: R<2>;
	let mut v1014: R<2>;
	let mut v1015: R<2>;
	let mut v1016: bool;
	let mut v1019: R<2>;
	let mut v1020: R<2>;
	let mut v912: u32;
	let mut v915: R<2>;
	let mut v918: R<2>;
	let mut v998: R<2>;
	let mut v999: R<2>;
	let mut v1002: R<2>;
	let mut v996: R<2>;
	let mut v1072: R<2>;
	let mut v1073: R<2>;
	let mut v1075: R<2>;
	let mut v1076: R<2>;
	let mut v1078: R<2>;
	let mut v1079: R<2>;
	let mut v1083: R<2>;
	let mut v1086: R<2>;
	let mut v1022: R<2>;
	let mut v1028: R<2>;
	let mut v1030: R<4>;
	let mut v1035: R<2>;
	let mut v1041: R<2>;
	let mut v1043: R<4>;
	let mut v1045: R<2>;
	let mut v1051: R<2>;
	let mut v1053: R<4>;
	let mut v1054: R<4>;
	let mut v1059: R<2>;
	let mut v1061: R<4>;
	let mut v1066: R<2>;
	let mut v1185: R<2>;
	let mut v1186: u32;
	let mut v1187: R<2>;
	let mut v919: R<2>;
	let mut v920: R<2>;
	let mut v921: R<2>;
	let mut v922: R<2>;
	let mut v923: bool;
	let mut v1003: R<2>;
	let mut v1088: R<2>;
	let mut v1089: R<2>;
	let mut v1090: bool;
	let mut v1188: bool;
	let mut v925: u32;
	let mut v1092: R<4>;
	let mut v1094: R<2>;
	let mut v1095: R<2>;
	let mut v1096: R<2>;
	let mut v1097: R<2>;
	let mut v1098: bool;
	let mut v1101: R<2>;
	let mut v1207: R<2>;
	let mut v1208: R<2>;
	let mut v1209: bool;
	let mut v1190: R<2>;
	let mut v1108: R<4>;
	let mut v1109: R<4>;
	let mut v1110: R<2>;
	let mut v1112: R<2>;
	let mut v1115: R<2>;
	let mut v1103: R<2>;
	let mut v1104: R<2>;
	let mut v1105: R<2>;
	let mut v1106: bool;
	let mut v1212: R<4>;
	let mut v1214: R<2>;
	let mut v1215: R<4>;
	let mut v1216: R<4>;
	let mut v1217: R<2>;
	let mut v1218: R<2>;
	let mut v1220: R<2>;
	let mut v1222: R<2>;
	let mut v1224: R<4>;
	let mut v1227: R<2>;
	let mut v1228: R<2>;
	let mut v1229: bool;
	let mut v1193: R<2>;
	let mut v1200: R<2>;
	let mut v1202: R<2>;
	let mut v1203: R<2>;
	let mut v1204: R<2>;
	let mut v1116: R<2>;
	let mut v1117: R<2>;
	let mut v1118: bool;
	let mut v1167: R<2>;
	let mut v1170: R<2>;
	let mut v1232: R<4>;
	let mut v1233: R<2>;
	let mut v1234: R<2>;
	let mut v1237: R<2>;
	let mut v1238: R<2>;
	let mut v1239: R<2>;
	let mut v1240: R<2>;
	let mut v1243: R<2>;
	let mut v1245: R<4>;
	let mut v1246: R<2>;
	let mut v1247: R<2>;
	let mut v1248: bool;
	let mut v1251: R<2>;
	let mut v1252: R<2>;
	let mut v1120: R<4>;
	let mut v1121: R<4>;
	let mut v1122: R<2>;
	let mut v1124: R<2>;
	let mut v1125: R<2>;
	let mut v1126: bool;
	let mut v1175: R<2>;
	let mut v1176: R<2>;
	let mut v1177: R<2>;
	let mut v1178: R<2>;
	let mut v1179: R<2>;
	let mut v1180: R<2>;
	let mut v1181: R<2>;
	let mut v1291: R<2>;
	let mut v1292: R<2>;
	let mut v1293: R<2>;
	let mut v1294: R<2>;
	let mut v1295: R<2>;
	let mut v1296: R<2>;
	let mut v1297: bool;
	let mut v1253: R<2>;
	let mut v1255: R<2>;
	let mut v1258: R<2>;
	let mut v1259: R<2>;
	let mut v1262: R<2>;
	let mut v1266: R<2>;
	let mut v1272: R<2>;
	let mut v1274: R<4>;
	let mut v1275: R<4>;
	let mut v1280: R<2>;
	let mut v1282: R<4>;
	let mut v1283: R<4>;
	let mut v1288: R<2>;
	let mut v1289: bool;
	let mut v1131: R<2>;
	let mut v1134: R<2>;
	let mut v1136: R<2>;
	let mut v1137: R<2>;
	let mut v1138: R<2>;
	let mut v1139: R<2>;
	let mut v1140: bool;
	let mut v1301: R<2>;
	let mut v1304: R<2>;
	let mut v1305: R<2>;
	let mut v1306: R<2>;
	let mut v1307: bool;
	let mut v1327: u32;
	let mut v1144: R<2>;
	let mut v1146: R<2>;
	let mut v1147: R<2>;
	let mut v1149: R<2>;
	let mut v1150: R<2>;
	let mut v1152: R<2>;
	let mut v1153: R<2>;
	let mut v1158: R<2>;
	let mut v1161: R<2>;
	let mut v1310: R<2>;
	let mut v1313: R<2>;
	let mut v1162: R<2>;
	let mut v1163: R<2>;
	let mut v1164: R<2>;
	let mut v1314: bool;
	let mut v1317: R<2>;
	let mut v1318: R<2>;
	let mut v1321: R<2>;
	let mut v1324: R<2>;
	'b4: {
		v24 = k;
		v35 = R([vdupq_n_u32(0); 2]);
		v37 = 0u32;
		v43 = 0i64;
		v60 = (((a0.wrapping_add(176u64) as u64)) as *const u32).read_unaligned();
		v62 = (((a0.wrapping_add(180u64) as u64)) as *const u32).read_unaligned();
		v64 = (((a0.wrapping_add(204u64) as u64)) as *const u32).read_unaligned();
		v65 = iac44db21dde5e404(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v24, a0, a2);
		v67 = ceq_r(v65, splat(4294967295u32 as u32));
		v68 = and_r(v24, v67);
		v69 = bic_r(v24, v68);
		v70 = any(&v69);
		if v70 {
			v72 = ie0f89437ccfcbe23(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v69, a0, v60, a2, 0u32);
			v73 = ie0f89437ccfcbe23(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v69, a0, v60, a2, 1u32);
			v74 = ie0f89437ccfcbe23(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v69, a0, v60, a2, 2u32);
			v75 = i23f966e2dba00a9f(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v69, a0, a1, v72, v73);
			v77 = (((a1.wrapping_add(436u64) as u64)) as *const u32).read_unaligned();
			v78 = (v77 as i64);
			v80 = (((a1.wrapping_add(432u64) as u64)) as *const u32).read_unaligned();
			v81 = (v80 as i64);
			v83 = (((a1.wrapping_add(440u64) as u64)) as *const u32).read_unaligned();
			v84 = (v83 as i64);
			v85 = fla((cx.fp as u64).wrapping_add(12544), 4);
			v86 = i47ea1d40516c4a2c(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v69, a0, v72, v73, true, (0i64 as i64), (0i64 as i64));
			{ let i = words2(iota(0)); stj_u32(v69, v86, |j| (((cx.fp as u64).wrapping_add(12544)).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
			(v92, v93, v94, v95, v96, v97, v98, v99) = (v69, splat64((0i64 as i64) as u64), splat64((0i64 as i64) as u64), splat(if true { u32::MAX } else { 0 }), splat(0u32 as u32), splat(4294967295u32 as u32), splat(0u32 as u32), splat(4294967295u32 as u32));
			'l3: loop {
				'b9: {
					v100 = any(&v92);
					if v100 {
						v132 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((cx.fp as u64).wrapping_add(12544)) as *const u32).add(4 * r))));
						v134 = cne_r(v132, splat(4294967295u32 as u32));
						v135 = and_r(v92, v134);
						v136 = any(&v135);
						if v136 {
							v139 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((cx.fp as u64).wrapping_add(12544)) as *const u32).add(4 * r))));
							v140 = ie0f89437ccfcbe23(Cx { fp: cx.fp.wrapping_add(28160), ..cx }, v135, a0, v62, v139, 2u32);
							v141 = bsl_w(v135, v140, v93);
							v142 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((cx.fp as u64).wrapping_add(12544)) as *const u32).add(4 * r))));
							v143 = ie0f89437ccfcbe23(Cx { fp: cx.fp.wrapping_add(28160), ..cx }, v135, a0, v62, v142, 3u32);
							v144 = bsl_w(v135, v143, v94);
							v145 = bsl_r(v135, splat(if false { u32::MAX } else { 0 }), v95);
							v146 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((cx.fp as u64).wrapping_add(12544)) as *const u32).add(4 * r))));
							v147 = ie0f89437ccfcbe23(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v135, a0, v62, v146, 4u32);
							v148 = i6cb1b1828b1e6a1d(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v135, a1, v147);
							v150 = ceq_r(v148, R([vdupq_n_u32(0); 2]));
							v151 = and_r(v135, v150);
							v153 = bsl_r(v151, add_r(v96, splat(1u32 as u32)), v96);
							v154 = cgt_r(a3, splat(0u32 as u32));
							v157 = and_r(v154, ceq_r(v153, a3));
							v158 = and_r(v151, v157);
							v159 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((cx.fp as u64).wrapping_add(12544)) as *const u32).add(4 * r))));
							v160 = bsl_r(v158, v159, v97);
							v161 = bsl_r(v158, v98, v99);
							v163 = bsl_r(v135, add_r(v98, splat(1u32 as u32)), v98);
							v164 = bic_r(v135, v68);
							v165 = any(&v164);
							if v165 {
								v168 = i36be244e1c77d776(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v164, a0, v72, v73, v145, v141, v144);
								{ let i = words2(iota(0)); stj_u32(v164, v168, |j| (((cx.fp as u64).wrapping_add(12544)).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
								(v92, v93, v94, v95, v96, v97, v98, v99) = (v164, v141, v144, v145, v153, v160, v163, v161);
								continue 'l3;
							} else {
								(v102, v103, v104, v105) = (v153, v161, v163, v160);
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
				'b14: {
					v106 = ceq_r(v75, R([vdupq_n_u32(0); 2]));
					v109 = and_r(v106, ceq_r(a3, add_r(v102, splat(1u32 as u32))));
					v110 = ((-1i64 as i32) as i64);
					v111 = i42e799a6fa7da395(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v69, a0, v72, v73, v110, v110);
					v112 = add_r(a4, splat(0u32 as u32));
					v114 = add64(splat64(a1 as u64), cat_w(v112, R([vdupq_n_u32(0); 2])));
					{ let i = words2(v112); stj_u32(v69, (lo::<2, 4>(v72)), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
					v117 = add_r(a4, splat(4u32 as u32));
					v119 = add64(splat64(a1 as u64), cat_w(v117, R([vdupq_n_u32(0); 2])));
					{ let i = words2(v117); stj_u32(v69, (lo::<2, 4>(v73)), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
					v122 = add_r(a4, splat(8u32 as u32));
					v124 = add64(splat64(a1 as u64), cat_w(v122, R([vdupq_n_u32(0); 2])));
					v125 = lo::<2, 4>(v74);
					{ let i = words2(v122); stj_u32(v69, v125, |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
					v127 = add_r(a4, splat(12u32 as u32));
					v129 = add64(splat64(a1 as u64), cat_w(v127, R([vdupq_n_u32(0); 2])));
					if ((v64 == 4294967295u32)) {
						v174 = splat(4294967295u32 as u32);
						break 'b14;
					} else {
						if v70 {
							v221 = ied1cfa233c6d4684(Cx { fp: cx.fp.wrapping_add(28672), ..cx }, v69, a0, v64, 0u32, v72);
							v223 = ceq_r(v221, splat(4294967295u32 as u32));
							v224 = bic_r(v69, v223);
							v225 = any(&v224);
							if v225 {
								v228 = ie0f89437ccfcbe23(Cx { fp: cx.fp.wrapping_add(28672), ..cx }, v224, a0, v64, v221, 1u32);
								v230 = bsl_r(v224, (lo::<2, 4>(v228)), splat(4294967295u32 as u32));
								v174 = v230;
								break 'b14;
							} else {
								v174 = splat(4294967295u32 as u32);
								break 'b14;
							}
						} else {
							v174 = splat(v37 as u32);
							break 'b14;
						}
					}
				}
				'b22: {
					{ let i = words2(v127); stj_u32(v69, v174, |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
					v176 = add_r(a4, splat(16u32 as u32));
					{ let i = words2(v176); stj_u32(v69, v103, |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
					v180 = add_r(a4, splat(20u32 as u32));
					v182 = add64(splat64(a1 as u64), cat_w(v180, R([vdupq_n_u32(0); 2])));
					v183 = v75;
					v184 = bic_r(v69, v183);
					v185 = v109;
					v186 = bic_r(v184, v185);
					{ let i = words2(v180); stj_u32(v69, bsl_r(v184, bsl_r(v186, splat(1u32 as u32), splat(2u32 as u32)), splat(0u32 as u32)), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
					v190 = add_r(a4, splat(24u32 as u32));
					v192 = add64(splat64(a1 as u64), cat_w(v190, R([vdupq_n_u32(0); 2])));
					v193 = bic_r(v69, v185);
					{ let i = words2(v190); stj_u32(v69, add_r(v104, bsl_r(v193, splat(0u32 as u32), splat(1u32 as u32))), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
					v197 = add_r(a4, splat(28u32 as u32));
					v199 = add64(splat64(a1 as u64), cat_w(v197, R([vdupq_n_u32(0); 2])));
					{ let i = words2(v197); stj_u32(v69, splat(0u32 as u32), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
					v201 = add_r(a4, splat(32u32 as u32));
					{ let i = words2(v201); stj_u32(v69, v111, |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
					v205 = add_r(a4, splat(36u32 as u32));
					{ let i = words2(v205); stj_u32(v69, a2, |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
					v209 = add_r(a4, splat(40u32 as u32));
					{ let i = words2(v209); stj_u32(v69, a3, |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
					v213 = add_r(a4, splat(44u32 as u32));
					{ let i = words2(v213); stj_u32(v69, splat(0u32 as u32), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
					{ let i = words2(iota(0)); stj_u32(v69, splat(0u32 as u32), |j| (((cx.fp as u64).wrapping_add(12544)).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
					v218 = and_r(v69, v185);
					v219 = any(&v218);
					if v219 {
						v233 = add_r(a4, splat(48u32 as u32));
						{ let i = words2(v233); stj_u32(v218, splat(7u32 as u32), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
						v237 = add_r(a4, splat(52u32 as u32));
						{ let i = words2(v237); stj_u32(v218, v125, |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
						v241 = add_r(a4, splat(56u32 as u32));
						{ let i = words2(v241); stj_u32(v218, v111, |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
						v245 = add_r(a4, splat(60u32 as u32));
						{ let i = words2(v245); stj_u32(v218, splat(511u32 as u32), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
						v249 = add_r(a4, splat(64u32 as u32));
						{ let i = words2(v249); stj_u32(v218, splat(4294967295u32 as u32), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
						v253 = add_r(a4, splat(68u32 as u32));
						{ let i = words2(v253); stj_u32(v218, splat(4294967295u32 as u32), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
						v257 = add_r(a4, splat(72u32 as u32));
						{ let i = words2(v257); stj_u32(v218, splat(0u32 as u32), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
						(v270, v271, v272, v273, v274) = (v218, 0u32, splat(0u32 as u32), v68, splat(0u32 as u32));
						'l21: loop {
							'b29: {
								v275 = any(&v270);
								if v275 {
									v284 = clt_r(splat(v271 as u32), v111);
									v285 = and_r(v270, v284);
									v286 = any(&v285);
									if v286 {
										'b39: {
											v290 = i687d1a6c0ad97d6c(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v285, a0, v72, v73, v110, v110, ((v271 as i64)));
											v292 = ceq_r(v290, splat(4294967295u32 as u32));
											v293 = and_r(v285, v292);
											v294 = bsl_r(v293, splat(8u32 as u32), v272);
											v295 = orr_r(v273, v293);
											v296 = bic_r(v285, v295);
											v297 = any(&v296);
											if v297 {
												'b45: {
													v300 = cat_w(v290, R([vdupq_n_u32(0); 2]));
													v301 = fla((cx.fp as u64).wrapping_add(14080), 8);
													v302 = i0f04477417e2dcda(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v296, splat64(a0 as u64), v72, v300, v301);
													v304 = 20u32.wrapping_add(4u32.wrapping_mul(v271));
													v305 = 4u32.wrapping_mul(v304);
													v306 = add_r(a4, splat(v305 as u32));
													v308 = add64(splat64(a1 as u64), cat_w(v306, R([vdupq_n_u32(0); 2])));
													{ let i = words2(v306); stj_u32(v296, splat(0u32 as u32), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
													v311 = ceq_r(v302, splat(1u32 as u32));
													v312 = and_r(v296, v311);
													v313 = bic_r(v296, v311);
													v314 = any(&v312);
													if v314 {
														v323 = ld64n((cx.fp as u64).wrapping_add(14080) as u64);
														v324 = i5c04c2a5b4cbcde2(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v312, a1, a4, v304, v323);
														v326 = cne_r(v324, splat(4294967295u32 as u32));
														v327 = and_r(v312, v326);
														v328 = bic_r(v312, v326);
														v329 = bsl_r(v327, splat(3u32 as u32), v302);
														v332 = add_r(a4, mul_r(splat(4u32 as u32), add_r(v324, splat(1u32 as u32))));
														v335 = ld_u32(base_on(&v327, 0u64.wrapping_add((a1 as u64))), ix_on(v327, v332), 1);
														v336 = bsl_r(v327, v335, splat(0u32 as u32));
														v337 = any(&v328);
														if v337 {
															v358 = bsl_r(v328, splat(((65024u32 | v271.wrapping_shl(16u32 as u32))) as u32), v336);
															(v340, v341) = (v329, v358);
															break 'b45;
														} else {
															(v340, v341) = (v329, v336);
															break 'b45;
														}
													} else {
														(v340, v341) = (v302, splat(0u32 as u32));
														break 'b45;
													}
												}
												v343 = ceq_r(v340, splat(6u32 as u32));
												v344 = and_r(v313, v343);
												v345 = bic_r(v313, v343);
												v346 = bsl_r(v344, splat(6u32 as u32), v294);
												v347 = orr_r(v295, v344);
												v349 = ceq_r(v340, splat(0u32 as u32));
												v350 = and_r(v345, v349);
												v351 = bsl_r(v350, splat(8u32 as u32), v346);
												v352 = orr_r(v347, v350);
												v353 = bic_r(v296, v352);
												v354 = any(&v353);
												if v354 {
													v361 = ceq_r(v340, splat(4u32 as u32));
													v364 = orr_r(v361, ceq_r(v340, splat(5u32 as u32)));
													v365 = and_r(v353, v364);
													v368 = bsl_r(v365, orr_r(v274, splat(1u32.wrapping_shl(v271 as u32) as u32)), v274);
													{ let i = words2(v306); stj_u32(v353, v340, |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
													v371 = 4u32.wrapping_mul(v304.wrapping_add(1u32));
													v372 = add_r(a4, splat(v371 as u32));
													{ let i = words2(v372); stj_u32(v353, v341, |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
													v377 = 4u32.wrapping_mul(v304.wrapping_add(2u32));
													v378 = add_r(a4, splat(v377 as u32));
													v380 = add64(splat64(a1 as u64), cat_w(v378, R([vdupq_n_u32(0); 2])));
													v381 = ld64n((cx.fp as u64).wrapping_add(14080) as u64);
													{ let i = words2(v378); stj_u32(v353, (lo::<2, 4>(v381)), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
													v385 = 4u32.wrapping_mul(v304.wrapping_add(3u32));
													v386 = add_r(a4, splat(v385 as u32));
													v388 = add64(splat64(a1 as u64), cat_w(v386, R([vdupq_n_u32(0); 2])));
													v389 = ld64n((cx.fp as u64).wrapping_add(14080) as u64);
													{ let i = words2(v386); stj_u32(v353, (lo::<2, 4>(shr64(v389, (32u64 as u32) % 64))), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
													(v317, v318, v319) = (v352, v351, v368);
													break 'b39;
												} else {
													(v317, v318, v319) = (v352, v351, v274);
													break 'b39;
												}
											} else {
												(v317, v318, v319) = (v295, v294, v274);
												break 'b39;
											}
										}
										v320 = bic_r(v285, v317);
										v321 = any(&v320);
										if v321 {
											v396 = v271.wrapping_add(1u32);
											(v270, v271, v272, v273, v274) = (v320, v396, v318, v317, v319);
											continue 'l21;
										} else {
											(v277, v278, v279) = (v317, v319, v318);
											break 'b29;
										}
									} else {
										(v277, v278, v279) = (v273, v274, v272);
										break 'b29;
									}
								} else {
									(v277, v278, v279) = (v273, v274, v272);
									break 'b29;
								}
							}
							v280 = bic_r(v218, v277);
							v281 = any(&v280);
							if v281 {
								v399 = add_r(a4, splat(76u32 as u32));
								{ let i = words2(v399); stj_u32(v280, v278, |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
								v406 = bsl_r(v280, add_r(splat(12u32 as u32), add_r(splat(8u32 as u32), mul_r(splat(4u32 as u32), v111))), splat(12u32 as u32));
								{ let i = words2(iota(0)); stj_u32(v280, splat(1u32 as u32), |j| (((cx.fp as u64).wrapping_add(12544)).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
								v408 = bsl_r(v280, splat(if false { u32::MAX } else { 0 }), splat(if true { u32::MAX } else { 0 }));
								(v263, v264, v265, v266) = (v277, v406, v279, v408);
								break 'b22;
							} else {
								(v263, v264, v265, v266) = (v277, splat(12u32 as u32), v279, splat(if true { u32::MAX } else { 0 }));
								break 'b22;
							}
						}
					} else {
						(v263, v264, v265, v266) = (v68, splat(12u32 as u32), splat(0u32 as u32), splat(if true { u32::MAX } else { 0 }));
						break 'b22;
					}
				}
				v267 = bic_r(v69, v263);
				v268 = any(&v267);
				if v268 {
					(v413, v414, v415, v416, v417, v418, v419, v420, v421) = (v267, 0u32, splat64(0u64 as u64), v264, v263, v265, splat(v37 as u32), splat(v37 as u32), v266);
					'l30: loop {
						'b42: {
							v422 = any(&v413);
							if v422 {
								v431 = clt_r(splat(v414 as u32), v104);
								v432 = and_r(v413, v431);
								v433 = any(&v432);
								if v433 {
									'b54: {
										v436 = (v414 == 0u32);
										if v436 {
											v440 = bsl_r(v432, cne_r(v105, splat(4294967295u32 as u32)), splat(if v436 { u32::MAX } else { 0 }));
											v443 = v440;
											break 'b54;
										} else {
											v443 = splat(if v436 { u32::MAX } else { 0 });
											break 'b54;
										}
									}
									'b62: {
										v444 = v443;
										v445 = and_r(v432, v444);
										v446 = bic_r(v432, v444);
										v447 = bsl_r(v445, v103, splat(4294967295u32 as u32));
										v448 = any(&v446);
										if v448 {
											'b65: {
												v450 = (v414 > 0u32);
												if v450 {
													v475 = splat(if v450 { u32::MAX } else { 0 });
													break 'b65;
												} else {
													v473 = bsl_r(v446, cne_r(v105, splat(4294967295u32 as u32)), splat(if v450 { u32::MAX } else { 0 }));
													v475 = v473;
													break 'b65;
												}
											}
											v476 = orr_r(v475, v109);
											(v478, v479, v480, v481) = (v446, 0u32, v447, splat(4294967295u32 as u32));
											'l69: loop {
												'b82: {
													v482 = any(&v478);
													if v482 {
														v488 = clt_r(splat(v479 as u32), v104);
														v492 = and_r(and_r(v488, ceq_r(v480, splat(4294967295u32 as u32))), v476);
														v493 = and_r(v478, v492);
														v494 = any(&v493);
														if v494 {
															'b98: {
																v497 = cne_r(a7, splat(4294967295u32 as u32));
																v498 = v497;
																v499 = and_r(v493, v498);
																v500 = bic_r(v493, v498);
																v501 = any(&v499);
																if v501 {
																	v506 = and_r(v497, splat(if ((v479 < 64u32)) { u32::MAX } else { 0 }));
																	v507 = and_r(v499, v506);
																	v508 = bic_r(v499, v506);
																	v509 = 4u32.wrapping_mul(v479);
																	v510 = add_r(a7, splat(v509 as u32));
																	v513 = ld_u32(base_on(&v507, 0u64.wrapping_add((a5 as u64))), ix_on(v507, v510), 1);
																	v514 = any(&v508);
																	if v514 {
																		v520 = ib1b269ffa79b0317(Cx { fp: cx.fp.wrapping_add(29184), ..cx }, v508, a0, v72, v73, splat(v479 as u32));
																		v521 = bsl_r(v508, v520, v513);
																		v517 = v521;
																		break 'b98;
																	} else {
																		v517 = v513;
																		break 'b98;
																	}
																} else {
																	v517 = splat(v37 as u32);
																	break 'b98;
																}
															}
															'b119: {
																v518 = any(&v500);
																if v518 {
																	'b125: {
																		if ((v479 == 0u32)) {
																			v537 = i47ea1d40516c4a2c(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v500, a0, v72, v73, true, (0i64 as i64), (0i64 as i64));
																			v543 = v537;
																			break 'b125;
																		} else {
																			v539 = ie0f89437ccfcbe23(Cx { fp: cx.fp.wrapping_add(28160), ..cx }, v500, a0, v62, v481, 2u32);
																			v540 = ie0f89437ccfcbe23(Cx { fp: cx.fp.wrapping_add(28160), ..cx }, v500, a0, v62, v481, 3u32);
																			v541 = ifd0043e015508954(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v500, a0, v72, v73, false, v539, v540);
																			v543 = v541;
																			break 'b125;
																		}
																	}
																	v544 = bsl_r(v500, v543, v517);
																	v527 = v544;
																	break 'b119;
																} else {
																	v527 = v517;
																	break 'b119;
																}
															}
															'b132: {
																v528 = bsl_r(v493, v527, v481);
																v529 = (v479 as u64);
																v532 = eq64(and_r(shr64(v415, (v529 as u32) % 64), splat64(1u64 as u64)), splat64(0u64 as u64));
																v533 = v532;
																v534 = and_r(v493, v533);
																v535 = any(&v534);
																if v535 {
																	v546 = idd5f36796f9057ad(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v534, a0, a1, a4, v416, v72, v73, v528, v75, v109, v74);
																	v547 = bsl_r(v534, v546, v532);
																	v550 = v547;
																	break 'b132;
																} else {
																	v550 = v532;
																	break 'b132;
																}
															}
															v551 = v550;
															v552 = and_r(v493, v551);
															v553 = bsl_r(v552, splat(v479 as u32), v480);
															v554 = bic_r(v493, v417);
															v555 = any(&v554);
															if v555 {
																v557 = v479.wrapping_add(1u32);
																(v478, v479, v480, v481) = (v554, v557, v553, v528);
																continue 'l69;
															} else {
																v484 = v553;
																break 'b82;
															}
														} else {
															v484 = v480;
															break 'b82;
														}
													} else {
														v484 = v480;
														break 'b82;
													}
												}
												v485 = bic_r(v446, v417);
												v486 = cne_r(v484, splat(4294967295u32 as u32));
												(v560, v561, v562) = (v485, 0u32, v484);
												'l90: loop {
													'b111: {
														v563 = any(&v560);
														if v563 {
															v574 = clt_r(splat(v561 as u32), v104);
															v577 = and_r(v574, ceq_r(v562, splat(4294967295u32 as u32)));
															v578 = and_r(v560, v577);
															v579 = any(&v578);
															if v579 {
																v582 = (v561 as u64);
																v586 = eq64(and_r(shr64(v415, (v582 as u32) % 64), splat64(1u64 as u64)), splat64(0u64 as u64));
																v587 = and_r(v578, v586);
																v588 = bsl_r(v587, splat(v561 as u32), v562);
																v589 = bic_r(v578, v417);
																v590 = any(&v589);
																if v590 {
																	v593 = v561.wrapping_add(1u32);
																	(v560, v561, v562) = (v589, v593, v588);
																	continue 'l90;
																} else {
																	v565 = v588;
																	break 'b111;
																}
															} else {
																v565 = v562;
																break 'b111;
															}
														} else {
															v565 = v562;
															break 'b111;
														}
													}
													v567 = and_r(cne_r(v565, splat(4294967295u32 as u32)), splat(if a8 { u32::MAX } else { 0 }));
													v570 = and_r(v567, ceq_r(v486, R([vdupq_n_u32(0); 2])));
													v571 = and_r(v485, v570);
													v572 = any(&v571);
													if v572 {
														'b133: {
															v596 = cne_r(a7, splat(4294967295u32 as u32));
															v599 = and_r(v596, clt_r(v565, splat(64u32 as u32)));
															v600 = and_r(v571, v599);
															v601 = bic_r(v571, v599);
															v603 = add_r(a7, mul_r(splat(4u32 as u32), v565));
															v606 = ld_u32(base_on(&v600, 0u64.wrapping_add((a5 as u64))), ix_on(v600, v603), 1);
															v607 = any(&v601);
															if v607 {
																v610 = ib1b269ffa79b0317(Cx { fp: cx.fp.wrapping_add(29184), ..cx }, v601, a0, v72, v73, v565);
																v611 = bsl_r(v601, v610, v606);
																v614 = v611;
																break 'b133;
															} else {
																v614 = v606;
																break 'b133;
															}
														}
														v615 = ie0f89437ccfcbe23(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v571, a0, v62, v614, 4u32);
														v616 = ne64(v615, splat64(v78 as u64));
														v618 = and_r(v616, ne64(v615, splat64(v81 as u64)));
														v621 = and_r(v618, ne64(v615, splat64(v84 as u64)));
														v622 = and_r(v571, v621);
														v623 = any(&v622);
														if v623 {
															v625 = bsl_r(v622, splat(4294967295u32 as u32), v565);
															(v628, v629, v630) = (v622, 0u32, v625);
															'l145: loop {
																v631 = any(&v628);
																if v631 {
																	'b163: {
																		v633 = (v629 < 64u32);
																		if v633 {
																			v637 = bsl_r(v628, ceq_r(v630, splat(4294967295u32 as u32)), splat(if v633 { u32::MAX } else { 0 }));
																			v640 = v637;
																			break 'b163;
																		} else {
																			v640 = splat(if v633 { u32::MAX } else { 0 });
																			break 'b163;
																		}
																	}
																	v641 = v640;
																	v642 = and_r(v628, v641);
																	v643 = any(&v642);
																	if v643 {
																		'b182: {
																			v645 = add_r(a6, splat(v629 as u32));
																			v648 = ld_u8((0u64.wrapping_add((a5 as u64))) as *const u8, ix_on(v642, v645), 1);
																			v649 = v648;
																			v650 = clt_r(v649, v104);
																			v651 = v650;
																			v652 = and_r(v642, v651);
																			v653 = bic_r(v642, v651);
																			v654 = any(&v652);
																			if v654 {
																				'b188: {
																					v659 = and_r(v596, clt_r(v649, splat(64u32 as u32)));
																					v660 = and_r(v652, v659);
																					v661 = bic_r(v652, v659);
																					v663 = add_r(a7, mul_r(splat(4u32 as u32), v649));
																					v666 = ld_u32(base_on(&v660, 0u64.wrapping_add((a5 as u64))), ix_on(v660, v663), 1);
																					v667 = any(&v661);
																					if v667 {
																						v689 = ib1b269ffa79b0317(Cx { fp: cx.fp.wrapping_add(29184), ..cx }, v661, a0, v72, v73, v649);
																						v690 = bsl_r(v661, v689, v666);
																						v693 = v690;
																						break 'b188;
																					} else {
																						v693 = v666;
																						break 'b188;
																					}
																				}
																				v694 = ie0f89437ccfcbe23(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v652, a0, v62, v693, 4u32);
																				v670 = v694;
																				break 'b182;
																			} else {
																				v670 = splat64(v43 as u64);
																				break 'b182;
																			}
																		}
																		v671 = bsl_w(v653, splat64(v78 as u64), v670);
																		v676 = and_r(v650, eq64(and_r(shrv64(v415, and_r(lo::<2, 4>(cat_w(v648, R([vdupq_n_u32(0); 2]))), splat(63))), splat64(1u64 as u64)), splat64(0u64 as u64)));
																		v678 = and_r(v676, ne64(v671, splat64(v78 as u64)));
																		v680 = and_r(v678, ne64(v671, splat64(v81 as u64)));
																		v683 = and_r(v680, ne64(v671, splat64(v84 as u64)));
																		v684 = and_r(v642, v683);
																		v685 = bsl_r(v684, v649, v630);
																		v686 = bic_r(v642, v417);
																		v687 = any(&v686);
																		if v687 {
																			v696 = v629.wrapping_add(1u32);
																			(v628, v629, v630) = (v686, v696, v685);
																			continue 'l145;
																		} else {
																			v453 = v685;
																			break 'b62;
																		}
																	} else {
																		v453 = v630;
																		break 'b62;
																	}
																} else {
																	v453 = v630;
																	break 'b62;
																}
															}
														} else {
															v453 = v565;
															break 'b62;
														}
													} else {
														v453 = v565;
														break 'b62;
													}
												}
											}
										} else {
											v453 = v447;
											break 'b62;
										}
									}
									'b70: {
										v457 = bsl_w(v432, orr_r(v415, shlv64(splat64(1u64 as u64), and_r(lo::<2, 4>(cat_w(v453, R([vdupq_n_u32(0); 2]))), splat(63)))), v415);
										v458 = cne_r(a7, splat(4294967295u32 as u32));
										v461 = and_r(v458, clt_r(v453, splat(64u32 as u32)));
										v462 = and_r(v432, v461);
										v463 = bic_r(v432, v461);
										v465 = add_r(a7, mul_r(splat(4u32 as u32), v453));
										v468 = ld_u32(base_on(&v462, 0u64.wrapping_add((a5 as u64))), ix_on(v462, v465), 1);
										v469 = any(&v463);
										if v469 {
											v699 = ib1b269ffa79b0317(Cx { fp: cx.fp.wrapping_add(29184), ..cx }, v463, a0, v72, v73, v453);
											v700 = bsl_r(v463, v699, v468);
											v703 = v700;
											break 'b70;
										} else {
											v703 = v468;
											break 'b70;
										}
									}
									'b83: {
										v704 = fla((cx.fp as u64).wrapping_add(14080), 8);
										v705 = ie0f89437ccfcbe23(Cx { fp: cx.fp.wrapping_add(28160), ..cx }, v432, a0, v62, v703, 2u32);
										{ let i = words2(iota(0)); stj_u64(v432, v705, |j| (((cx.fp as u64).wrapping_add(14080)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
										v707 = ie0f89437ccfcbe23(Cx { fp: cx.fp.wrapping_add(28160), ..cx }, v432, a0, v62, v703, 3u32);
										v708 = ie0f89437ccfcbe23(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v432, a0, v62, v703, 4u32);
										v709 = ie0f89437ccfcbe23(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v432, a0, v62, v703, 5u32);
										v710 = ld64n((cx.fp as u64).wrapping_add(14080) as u64);
										v711 = i3480571d1c4d59ed(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v432, a0, v72, v73, v710, v707);
										v713 = eq64(v708, splat64(v84 as u64));
										v714 = and_r(v432, v713);
										v715 = any(&v714);
										if v715 {
											v717 = fla((cx.fp as u64).wrapping_add(15360), 4);
											{ let i = words2(iota(0)); stj_u32(v714, v416, |j| (((cx.fp as u64).wrapping_add(15360)).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
											v719 = i10729f06d0cb8754(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v714, splat64(a0 as u64), splat64(a1 as u64), a4, v416, v72, v73, v703, v85, v717);
											v721 = cne_r(v719, splat(0u32 as u32));
											v722 = and_r(v714, v721);
											v723 = bsl_r(v722, v719, v418);
											v724 = orr_r(v417, v722);
											v725 = bic_r(v714, v724);
											v726 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((cx.fp as u64).wrapping_add(15360)) as *const u32).add(4 * r))));
											v727 = bsl_r(v725, v726, v416);
											(v730, v731, v732, v733) = (v725, v724, v727, v723);
											break 'b83;
										} else {
											(v730, v731, v732, v733) = (v35, v417, v416, v418);
											break 'b83;
										}
									}
									'b103: {
										v734 = bic_r(v432, v730);
										v735 = bic_r(v734, v731);
										v736 = any(&v735);
										if v736 {
											'b112: {
												if v436 {
													v750 = bsl_r(v735, cne_r(v105, splat(4294967295u32 as u32)), splat(if v436 { u32::MAX } else { 0 }));
													v753 = v750;
													break 'b112;
												} else {
													v753 = splat(if v436 { u32::MAX } else { 0 });
													break 'b112;
												}
											}
											v754 = ceq_r(v105, splat(4294967295u32 as u32));
											v755 = eq64(v708, splat64(v78 as u64));
											v757 = orr_r(v754, v755);
											v758 = bic_r(v735, v757);
											v759 = v753;
											v760 = bic_r(v758, v759);
											v762 = clt_r(v453, v103);
											v763 = bic_r(v760, v762);
											v766 = bsl_r(v758, bsl_r(v760, bsl_r(v763, splat(3u32 as u32), splat(4u32 as u32)), splat(2u32 as u32)), splat(0u32 as u32));
											(v768, v769, v770, v771, v772, v773, v774) = (v735, 0u32, v733, v731, splat(if false { u32::MAX } else { 0 }), splat(if false { u32::MAX } else { 0 }), v419);
											'l124: loop {
												'b136: {
													v775 = any(&v768);
													if v775 {
														v786 = clt_r(splat(v769 as u32), v711);
														v787 = and_r(v768, v786);
														v788 = any(&v787);
														if v788 {
															'b148: {
																v791 = ld64n((cx.fp as u64).wrapping_add(14080) as u64);
																v793 = i02a47badb9b6716c(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v787, a0, v72, v73, v791, v707, ((v769 as i64)));
																v795 = ceq_r(v793, splat(4294967295u32 as u32));
																v796 = and_r(v787, v795);
																v797 = bsl_r(v796, splat(8u32 as u32), v770);
																v798 = orr_r(v771, v796);
																v799 = bic_r(v787, v798);
																v800 = any(&v799);
																if v800 {
																	v803 = cat_w(v793, R([vdupq_n_u32(0); 2]));
																	v804 = fla((cx.fp as u64).wrapping_add(16896), 8);
																	v805 = i0f04477417e2dcda(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v799, splat64(a0 as u64), v72, v803, v804);
																	v807 = ceq_r(v805, splat(0u32 as u32));
																	v808 = and_r(v799, v807);
																	v809 = bsl_r(v808, splat(8u32 as u32), v797);
																	v810 = orr_r(v798, v808);
																	v811 = bic_r(v799, v810);
																	v812 = any(&v811);
																	if v812 {
																		'b160: {
																			v822 = ceq_r(v805, splat(1u32 as u32));
																			v823 = v822;
																			v824 = and_r(v811, v823);
																			v825 = any(&v824);
																			if v825 {
																				v828 = ld64n((cx.fp as u64).wrapping_add(16896) as u64);
																				v829 = iad623a22340fbd12(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v824, a1, a4, v732, v828);
																				v831 = bsl_r(v824, ceq_r(v829, splat(4294967295u32 as u32)), v822);
																				v834 = v831;
																				break 'b160;
																			} else {
																				v834 = v822;
																				break 'b160;
																			}
																		}
																		v835 = v834;
																		v836 = and_r(v811, v835);
																		v837 = bsl_r(v836, splat(if true { u32::MAX } else { 0 }), v772);
																		v839 = ceq_r(v805, splat(6u32 as u32));
																		v840 = and_r(v811, v839);
																		v841 = bsl_r(v840, splat(if true { u32::MAX } else { 0 }), v773);
																		(v815, v816, v817, v818) = (v810, v809, v837, v841);
																		break 'b148;
																	} else {
																		(v815, v816, v817, v818) = (v810, v809, v772, v773);
																		break 'b148;
																	}
																} else {
																	(v815, v816, v817, v818) = (v798, v797, v772, v773);
																	break 'b148;
																}
															}
															v819 = bic_r(v787, v815);
															v820 = any(&v819);
															if v820 {
																v843 = v769.wrapping_add(1u32);
																(v768, v769, v770, v771, v772, v773, v774) = (v819, v843, v816, v815, v817, v818, v793);
																continue 'l124;
															} else {
																(v777, v778, v779, v780, v781) = (v815, v816, v817, v818, v793);
																break 'b136;
															}
														} else {
															(v777, v778, v779, v780, v781) = (v771, v770, v772, v773, v774);
															break 'b136;
														}
													} else {
														(v777, v778, v779, v780, v781) = (v771, v770, v772, v773, v774);
														break 'b136;
													}
												}
												v782 = bic_r(v735, v777);
												v783 = any(&v782);
												if v783 {
													'b157: {
														v846 = v755;
														v847 = bic_r(v782, v846);
														v848 = any(&v847);
														if v848 {
															v851 = if7db5af535b9c39b(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v847, a1, v709, v711);
															v852 = bsl_r(v847, v851, splat(4294967295u32 as u32));
															v855 = v852;
															break 'b157;
														} else {
															v855 = splat(4294967295u32 as u32);
															break 'b157;
														}
													}
													'b165: {
														v856 = and_r(v782, v846);
														v857 = any(&v856);
														if v857 {
															(v866, v867, v868) = (v856, 0u32, splat(4294967295u32 as u32));
															'l164: loop {
																'b176: {
																	v869 = any(&v866);
																	if v869 {
																		'b183: {
																			v890 = (v867 < 6u32);
																			if v890 {
																				v894 = bsl_r(v866, ceq_r(v868, splat(4294967295u32 as u32)), splat(if v890 { u32::MAX } else { 0 }));
																				v897 = v894;
																				break 'b183;
																			} else {
																				v897 = splat(if v890 { u32::MAX } else { 0 });
																				break 'b183;
																			}
																		}
																		v898 = v897;
																		v899 = and_r(v866, v898);
																		v900 = any(&v899);
																		if v900 {
																			'b206: {
																				v906 = a1.wrapping_add(((320u32.wrapping_add(4u32.wrapping_mul(7u32.wrapping_add(v867))) as u64)));
																				v907 = (((v906 as u64)) as *const u32).read_unaligned();
																				v909 = (((v907 as i64)) != (0i64 as i64));
																				if v909 {
																					v912 = (((v906 as u64)) as *const u32).read_unaligned();
																					v915 = bsl_r(v899, eq64(splat64(((v912 as i64)) as u64), v709), splat(if v909 { u32::MAX } else { 0 }));
																					v918 = v915;
																					break 'b206;
																				} else {
																					v918 = splat(if v909 { u32::MAX } else { 0 });
																					break 'b206;
																				}
																			}
																			v919 = v918;
																			v920 = and_r(v899, v919);
																			v921 = bsl_r(v920, splat(v867 as u32), v868);
																			v922 = bic_r(v899, v777);
																			v923 = any(&v922);
																			if v923 {
																				v925 = v867.wrapping_add(1u32);
																				(v866, v867, v868) = (v922, v925, v921);
																				continue 'l164;
																			} else {
																				v871 = v921;
																				break 'b176;
																			}
																		} else {
																			v871 = v868;
																			break 'b176;
																		}
																	} else {
																		v871 = v868;
																		break 'b176;
																	}
																}
																v872 = bic_r(v856, v777);
																v874 = ceq_r(v871, splat(4294967295u32 as u32));
																v875 = and_r(v872, v874);
																v876 = bsl_r(v875, splat(7u32 as u32), v778);
																v877 = orr_r(v777, v875);
																v878 = bic_r(v872, v730);
																v879 = bic_r(v878, v877);
																v881 = orr_r(v779, v780);
																v882 = and_r(v879, v881);
																v883 = bsl_r(v882, splat(5u32 as u32), v876);
																v884 = orr_r(v877, v882);
																v885 = bic_r(v879, v730);
																v886 = bic_r(v885, v884);
																v887 = bsl_r(v886, splat(5u32 as u32), v781);
																v888 = bsl_r(v886, v871, v420);
																(v861, v862, v863, v864) = (v883, v884, v887, v888);
																break 'b165;
															}
														} else {
															(v861, v862, v863, v864) = (v778, v777, v781, v420);
															break 'b165;
														}
													}
													'b179: {
														if v848 {
															v929 = eq64(v708, splat64(v81 as u64));
															v930 = and_r(v847, v929);
															v931 = bic_r(v847, v929);
															v934 = and_r(ceq_r(v753, R([vdupq_n_u32(0); 2])), v779);
															v935 = and_r(v930, v934);
															v936 = bsl_r(v935, splat(4u32 as u32), v861);
															v937 = orr_r(v862, v935);
															v938 = bic_r(v930, v730);
															v939 = bic_r(v938, v937);
															v940 = bic_r(v939, v759);
															v942 = bsl_r(v939, bsl_r(v940, splat(4u32 as u32), splat(1u32 as u32)), v863);
															v944 = ceq_r(v855, splat(4294967295u32 as u32));
															v945 = bic_r(v939, v944);
															v947 = bsl_r(v939, bsl_r(v945, v855, splat(255u32 as u32)), v864);
															v948 = bsl_r(v939, splat(1u32 as u32), splat(0u32 as u32));
															v949 = any(&v931);
															if v949 {
																'b195: {
																	v961 = and_r(v780, v106);
																	v964 = orr_r(v779, and_r(v961, ceq_r(v109, R([vdupq_n_u32(0); 2]))));
																	v965 = v964;
																	v966 = bic_r(v931, v965);
																	v967 = any(&v966);
																	if v967 {
																		'b202: {
																			v970 = v106;
																			v971 = and_r(v966, v970);
																			v972 = any(&v971);
																			if v972 {
																				'b207: {
																					v989 = eq64(v709, v74);
																					v990 = v989;
																					v991 = bic_r(v971, v990);
																					v992 = any(&v991);
																					if v992 {
																						v998 = iaffda75f34593dfa(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v991, a0, v709);
																						v999 = bsl_r(v991, v998, v989);
																						v1002 = v999;
																						break 'b207;
																					} else {
																						v1002 = v989;
																						break 'b207;
																					}
																				}
																				v1003 = bsl_r(v971, v1002, v106);
																				v995 = v1003;
																				break 'b202;
																			} else {
																				v995 = v106;
																				break 'b202;
																			}
																		}
																		v996 = bsl_r(v966, v995, v964);
																		v975 = v996;
																		break 'b195;
																	} else {
																		v975 = v964;
																		break 'b195;
																	}
																}
																v978 = orr_r(v753, and_r(v975, v421));
																v979 = bic_r(v931, v978);
																v980 = v975;
																v981 = bic_r(v979, v980);
																v984 = bsl_r(v931, bsl_r(v979, bsl_r(v981, splat(3u32 as u32), splat(2u32 as u32)), splat(1u32 as u32)), v942);
																v985 = bic_r(v931, v944);
																v987 = bsl_r(v931, bsl_r(v985, v855, splat(255u32 as u32)), v947);
																(v952, v953, v954, v955, v956) = (v937, v984, v987, v948, v936);
																break 'b179;
															} else {
																(v952, v953, v954, v955, v956) = (v937, v942, v947, v948, v936);
																break 'b179;
															}
														} else {
															(v952, v953, v954, v955, v956) = (v862, v863, v864, splat(0u32 as u32), v861);
															break 'b179;
														}
													}
													v957 = bic_r(v782, v730);
													v958 = bic_r(v957, v952);
													v959 = any(&v958);
													if v959 {
														'b205: {
															v1005 = ceq_r(v953, splat(1u32 as u32));
															v1008 = orr_r(v1005, ceq_r(v953, splat(2u32 as u32)));
															v1009 = and_r(v958, v1008);
															v1010 = any(&v1009);
															if v1010 {
																'b208: {
																	v1014 = ceq_r(v855, splat(4294967295u32 as u32));
																	v1015 = bic_r(v1009, v1014);
																	v1016 = any(&v1015);
																	if v1016 {
																		v1072 = ceq_r(v855, splat(2u32 as u32));
																		v1073 = bic_r(v1015, v1072);
																		v1075 = ceq_r(v855, splat(3u32 as u32));
																		v1076 = bic_r(v1073, v1075);
																		v1078 = ceq_r(v855, splat(6u32 as u32));
																		v1079 = bic_r(v1076, v1078);
																		v1083 = bsl_r(v1015, bsl_r(v1073, bsl_r(v1076, bsl_r(v1079, splat(1u32 as u32), splat(4294967295u32 as u32)), splat(2u32 as u32)), splat(3u32 as u32)), splat(4294967295u32 as u32));
																		v1086 = v1083;
																		break 'b208;
																	} else {
																		v1086 = splat(4294967295u32 as u32);
																		break 'b208;
																	}
																}
																'b218: {
																	v1088 = cne_r(v1086, splat(4294967295u32 as u32));
																	v1089 = and_r(v1009, v1088);
																	v1090 = any(&v1089);
																	if v1090 {
																		'b222: {
																			v1092 = ld64n((cx.fp as u64).wrapping_add(14080) as u64);
																			v1094 = i9cf921746b60fa3d(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v1089, a0, v72, v73, v1092, v707, cat_w(v1086, R([vdupq_n_u32(0); 2])));
																			v1095 = cne_r(v1094, splat(4294967295u32 as u32));
																			v1096 = v1095;
																			v1097 = and_r(v1089, v1096);
																			v1098 = any(&v1097);
																			if v1098 {
																				v1108 = cat_w(v1094, R([vdupq_n_u32(0); 2]));
																				v1109 = fla((cx.fp as u64).wrapping_add(18688), 8);
																				v1110 = i0f04477417e2dcda(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v1097, splat64(a0 as u64), v72, v1108, v1109);
																				v1112 = bsl_r(v1097, ceq_r(v1110, splat(1u32 as u32)), v1095);
																				v1115 = v1112;
																				break 'b222;
																			} else {
																				v1115 = v1095;
																				break 'b222;
																			}
																		}
																		v1116 = v1115;
																		v1117 = and_r(v1089, v1116);
																		v1118 = any(&v1117);
																		if v1118 {
																			v1120 = fla((cx.fp as u64).wrapping_add(18688), 8);
																			v1121 = ld64n((cx.fp as u64).wrapping_add(18688) as u64);
																			v1122 = iad623a22340fbd12(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v1117, a1, a4, v732, v1121);
																			v1124 = cne_r(v1122, splat(4294967295u32 as u32));
																			v1125 = and_r(v1117, v1124);
																			v1126 = any(&v1125);
																			if v1126 {
																				'b243: {
																					v1131 = add_r(a4, mul_r(splat(4u32 as u32), add_r(v1122, splat(1u32 as u32))));
																					v1134 = ld_u32((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v1125, v1131), 1);
																					v1136 = and_r(R(core::array::from_fn(|r| vshlq_u32(v1134.0[r], vdupq_n_s32(-(((8u32 as u32) % 32) as i32))))), splat(255u32 as u32));
																					v1137 = clt_r(v1136, splat(6u32 as u32));
																					v1138 = v1137;
																					v1139 = and_r(v1125, v1138);
																					v1140 = any(&v1139);
																					if v1140 {
																						v1144 = and_r(R(core::array::from_fn(|r| vshlq_u32(v1134.0[r], vdupq_n_s32(-(((16u32 as u32) % 32) as i32))))), splat(255u32 as u32));
																						v1146 = ceq_r(v1136, splat(2u32 as u32));
																						v1147 = bic_r(v1139, v1146);
																						v1149 = ceq_r(v1136, splat(3u32 as u32));
																						v1150 = bic_r(v1147, v1149);
																						v1152 = ceq_r(v1136, splat(6u32 as u32));
																						v1153 = bic_r(v1150, v1152);
																						v1158 = bsl_r(v1139, ceq_r(v1144, bsl_r(v1147, bsl_r(v1150, bsl_r(v1153, splat(1u32 as u32), splat(4294967295u32 as u32)), splat(2u32 as u32)), splat(3u32 as u32))), v1137);
																						v1161 = v1158;
																						break 'b243;
																					} else {
																						v1161 = v1137;
																						break 'b243;
																					}
																				}
																				v1162 = v1161;
																				v1163 = and_r(v1125, v1162);
																				v1164 = bsl_r(v1163, v1134, splat(4294967295u32 as u32));
																				v1101 = v1164;
																				break 'b218;
																			} else {
																				v1101 = splat(4294967295u32 as u32);
																				break 'b218;
																			}
																		} else {
																			v1101 = splat(4294967295u32 as u32);
																			break 'b218;
																		}
																	} else {
																		v1101 = splat(4294967295u32 as u32);
																		break 'b218;
																	}
																}
																'b229: {
																	v1103 = cne_r(v1101, splat(4294967295u32 as u32));
																	v1104 = and_r(v1009, v1103);
																	v1105 = bic_r(v1009, v1103);
																	v1106 = any(&v1104);
																	if v1106 {
																		v1167 = bsl_r(v1104, and_r(v1101, splat(255u32 as u32)), splat(255u32 as u32));
																		v1170 = v1167;
																		break 'b229;
																	} else {
																		v1170 = splat(255u32 as u32);
																		break 'b229;
																	}
																}
																v1175 = orr_r(ceq_r(and_r(v75, ceq_r(v855, splat(6u32 as u32))), R([vdupq_n_u32(0); 2])), v753);
																v1176 = and_r(v1105, v1175);
																v1177 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((cx.fp as u64).wrapping_add(12544)) as *const u32).add(4 * r))));
																v1178 = bsl_r(v1176, v1177, splat(4294967295u32 as u32));
																v1179 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((cx.fp as u64).wrapping_add(12544)) as *const u32).add(4 * r))));
																v1180 = bsl_r(v1176, v1179, v1170);
																v1181 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((cx.fp as u64).wrapping_add(12544)) as *const u32).add(4 * r))));
																{ let i = words2(iota(0)); stj_u32(v1176, add_r(v1181, splat(1u32 as u32)), |j| (((cx.fp as u64).wrapping_add(12544)).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
																(v1019, v1020) = (v1178, v1180);
																break 'b205;
															} else {
																(v1019, v1020) = (splat(4294967295u32 as u32), splat(255u32 as u32));
																break 'b205;
															}
														}
														v1022 = add_r(a4, mul_r(splat(4u32 as u32), v732));
														{ let i = words2(v1022); stj_u32(v958, v953, |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
														v1028 = add_r(a4, mul_r(splat(4u32 as u32), add_r(v732, splat(1u32 as u32))));
														v1030 = add64(splat64(a1 as u64), cat_w(v1028, R([vdupq_n_u32(0); 2])));
														{ let i = words2(v1028); stj_u32(v958, (lo::<2, 4>(v709)), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
														v1035 = add_r(a4, mul_r(splat(4u32 as u32), add_r(v732, splat(2u32 as u32))));
														{ let i = words2(v1035); stj_u32(v958, v711, |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
														v1041 = add_r(a4, mul_r(splat(4u32 as u32), add_r(v732, splat(3u32 as u32))));
														v1043 = add64(splat64(a1 as u64), cat_w(v1041, R([vdupq_n_u32(0); 2])));
														v1045 = orr_r(v954, R(core::array::from_fn(|r| vshlq_u32(v766.0[r], vdupq_n_s32((((8u32 as u32) % 32) as i32))))));
														{ let i = words2(v1041); stj_u32(v958, orr_r(v1045, R(core::array::from_fn(|r| vshlq_u32(v955.0[r], vdupq_n_s32((((16u32 as u32) % 32) as i32)))))), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
														v1051 = add_r(a4, mul_r(splat(4u32 as u32), add_r(v732, splat(4u32 as u32))));
														v1053 = add64(splat64(a1 as u64), cat_w(v1051, R([vdupq_n_u32(0); 2])));
														v1054 = ld64n((cx.fp as u64).wrapping_add(14080) as u64);
														{ let i = words2(v1051); stj_u32(v958, (lo::<2, 4>(v1054)), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
														v1059 = add_r(a4, mul_r(splat(4u32 as u32), add_r(v732, splat(5u32 as u32))));
														v1061 = add64(splat64(a1 as u64), cat_w(v1059, R([vdupq_n_u32(0); 2])));
														{ let i = words2(v1059); stj_u32(v958, (lo::<2, 4>(v707)), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
														v1066 = add_r(a4, mul_r(splat(4u32 as u32), add_r(v732, splat(6u32 as u32))));
														{ let i = words2(v1066); stj_u32(v958, v1019, |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
														(v1185, v1186, v1187) = (v958, 0u32, splat(0u32 as u32));
														'l209: loop {
															'b221: {
																v1188 = any(&v1185);
																if v1188 {
																	v1207 = clt_r(splat(v1186 as u32), v711);
																	v1208 = and_r(v1185, v1207);
																	v1209 = any(&v1208);
																	if v1209 {
																		'b232: {
																			v1212 = ld64n((cx.fp as u64).wrapping_add(14080) as u64);
																			v1214 = i02a47badb9b6716c(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v1208, a0, v72, v73, v1212, v707, ((v1186 as i64)));
																			v1215 = cat_w(v1214, R([vdupq_n_u32(0); 2]));
																			v1216 = fla((cx.fp as u64).wrapping_add(18688), 8);
																			v1217 = i0f04477417e2dcda(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v1208, splat64(a0 as u64), v72, v1215, v1216);
																			v1218 = add_r(v732, splat(8u32 as u32));
																			v1220 = add_r(v1218, splat(4u32.wrapping_mul(v1186) as u32));
																			v1222 = add_r(a4, mul_r(splat(4u32 as u32), v1220));
																			v1224 = add64(splat64(a1 as u64), cat_w(v1222, R([vdupq_n_u32(0); 2])));
																			{ let i = words2(v1222); stj_u32(v1208, splat(0u32 as u32), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																			v1227 = ceq_r(v1217, splat(1u32 as u32));
																			v1228 = and_r(v1208, v1227);
																			v1229 = any(&v1228);
																			if v1229 {
																				v1232 = ld64n((cx.fp as u64).wrapping_add(18688) as u64);
																				v1233 = iad623a22340fbd12(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v1228, a1, a4, v1220, v1232);
																				v1234 = cne_r(v1233, splat(4294967295u32 as u32));
																				v1237 = and_r(v1234, cge_r(v1233, v732));
																				v1238 = and_r(v1228, v1237);
																				v1239 = bic_r(v1228, v1237);
																				v1240 = bsl_r(v1238, splat(3u32 as u32), v1217);
																				v1243 = add_r(a4, mul_r(splat(4u32 as u32), add_r(v1233, splat(1u32 as u32))));
																				v1245 = add64(splat64(a1 as u64), cat_w(v1243, R([vdupq_n_u32(0); 2])));
																				v1246 = ld_u32(base_on(&v1238, 0u64.wrapping_add((a1 as u64))), ix_on(v1238, v1243), 1);
																				v1247 = bsl_r(v1238, v1246, splat(0u32 as u32));
																				v1248 = any(&v1239);
																				if v1248 {
																					v1291 = v1234;
																					v1292 = and_r(v1239, v1291);
																					v1293 = bic_r(v1239, v1291);
																					v1294 = bsl_r(v1292, splat(2u32 as u32), v1240);
																					v1295 = ld_u32(base_on(&v1292, 0u64.wrapping_add((a1 as u64))), ix_on(v1292, v1243), 1);
																					v1296 = bsl_r(v1292, v1295, v1247);
																					v1297 = any(&v1293);
																					if v1297 {
																						'b244: {
																							v1301 = and_r(v75, cne_r(v855, splat(4294967295u32 as u32)));
																							v1304 = and_r(v1301, splat(if ((v1186 == 0u32)) { u32::MAX } else { 0 }));
																							v1305 = and_r(v1293, v1304);
																							v1306 = bic_r(v1293, v1304);
																							v1307 = any(&v1305);
																							if v1307 {
																								v1310 = bsl_r(v1305, splat(65535u32 as u32), v1296);
																								v1313 = v1310;
																								break 'b244;
																							} else {
																								v1313 = v1296;
																								break 'b244;
																							}
																						}
																						v1314 = any(&v1306);
																						if v1314 {
																							v1317 = ceq_r(v855, splat(4294967295u32 as u32));
																							v1318 = bic_r(v1306, v1317);
																							v1321 = orr_r(v1020, R(core::array::from_fn(|r| vshlq_u32(bsl_r(v1318, v855, splat(254u32 as u32)).0[r], vdupq_n_s32((((8u32 as u32) % 32) as i32))))));
																							v1324 = bsl_r(v1306, orr_r(v1321, splat(v1186.wrapping_shl(16u32 as u32) as u32)), v1313);
																							(v1251, v1252) = (v1294, v1324);
																							break 'b232;
																						} else {
																							(v1251, v1252) = (v1294, v1313);
																							break 'b232;
																						}
																					} else {
																						(v1251, v1252) = (v1294, v1296);
																						break 'b232;
																					}
																				} else {
																					(v1251, v1252) = (v1240, v1247);
																					break 'b232;
																				}
																			} else {
																				(v1251, v1252) = (v1217, splat(0u32 as u32));
																				break 'b232;
																			}
																		}
																		v1253 = ceq_r(v1251, splat(2u32 as u32));
																		v1255 = orr_r(v1253, ceq_r(v1251, splat(4u32 as u32)));
																		v1258 = orr_r(v1255, ceq_r(v1251, splat(5u32 as u32)));
																		v1259 = and_r(v1208, v1258);
																		v1262 = bsl_r(v1259, orr_r(v1187, splat(1u32.wrapping_shl(v1186 as u32) as u32)), v1187);
																		{ let i = words2(v1222); stj_u32(v1208, v1251, |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																		v1266 = add_r(a4, mul_r(splat(4u32 as u32), add_r(v1220, splat(1u32 as u32))));
																		{ let i = words2(v1266); stj_u32(v1208, v1252, |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																		v1272 = add_r(a4, mul_r(splat(4u32 as u32), add_r(v1220, splat(2u32 as u32))));
																		v1274 = add64(splat64(a1 as u64), cat_w(v1272, R([vdupq_n_u32(0); 2])));
																		v1275 = ld64n((cx.fp as u64).wrapping_add(18688) as u64);
																		{ let i = words2(v1272); stj_u32(v1208, (lo::<2, 4>(v1275)), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																		v1280 = add_r(a4, mul_r(splat(4u32 as u32), add_r(v1220, splat(3u32 as u32))));
																		v1282 = add64(splat64(a1 as u64), cat_w(v1280, R([vdupq_n_u32(0); 2])));
																		v1283 = ld64n((cx.fp as u64).wrapping_add(18688) as u64);
																		{ let i = words2(v1280); stj_u32(v1208, (lo::<2, 4>(shr64(v1283, (32u64 as u32) % 64))), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																		v1288 = bic_r(v1208, v952);
																		v1289 = any(&v1288);
																		if v1289 {
																			v1327 = v1186.wrapping_add(1u32);
																			(v1185, v1186, v1187) = (v1288, v1327, v1262);
																			continue 'l209;
																		} else {
																			v1190 = v1262;
																			break 'b221;
																		}
																	} else {
																		v1190 = v1187;
																		break 'b221;
																	}
																} else {
																	v1190 = v1187;
																	break 'b221;
																}
															}
															v1193 = add_r(a4, mul_r(splat(4u32 as u32), add_r(v732, splat(7u32 as u32))));
															{ let i = words2(v1193); stj_u32(v958, v1190, |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
															v1200 = bsl_r(v958, add_r(v732, add_r(splat(8u32 as u32), mul_r(splat(4u32 as u32), v711))), v732);
															v1202 = ne64(v708, splat64(v78 as u64));
															v1203 = and_r(v958, v1202);
															v1204 = bsl_r(v1203, splat(if false { u32::MAX } else { 0 }), v421);
															(v740, v741, v742, v743, v744, v745) = (v952, v1200, v956, v953, v954, v1204);
															break 'b103;
														}
													} else {
														(v740, v741, v742, v743, v744, v745) = (v952, v732, v956, v953, v954, v421);
														break 'b103;
													}
												} else {
													(v740, v741, v742, v743, v744, v745) = (v777, v732, v778, v781, v420, v421);
													break 'b103;
												}
											}
										} else {
											(v740, v741, v742, v743, v744, v745) = (v731, v732, v733, v419, v420, v421);
											break 'b103;
										}
									}
									v746 = bic_r(v432, v740);
									v747 = any(&v746);
									if v747 {
										v1330 = v414.wrapping_add(1u32);
										(v413, v414, v415, v416, v417, v418, v419, v420, v421) = (v746, v1330, v457, v741, v740, v742, v743, v744, v745);
										continue 'l30;
									} else {
										(v424, v425, v426) = (v740, v741, v742);
										break 'b42;
									}
								} else {
									(v424, v425, v426) = (v417, v416, v418);
									break 'b42;
								}
							} else {
								(v424, v425, v426) = (v417, v416, v418);
								break 'b42;
							}
						}
						v427 = bic_r(v267, v424);
						v428 = any(&v427);
						if v428 {
							'b59: {
								v1333 = and_r(v427, v185);
								v1334 = any(&v1333);
								if v1334 {
									v1338 = add_r(a4, mul_r(splat(4u32 as u32), v425));
									{ let i = words2(v1338); stj_u32(v1333, splat(8u32 as u32), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
									v1344 = add_r(a4, mul_r(splat(4u32 as u32), add_r(v425, splat(1u32 as u32))));
									{ let i = words2(v1344); stj_u32(v1333, v125, |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
									v1350 = add_r(a4, mul_r(splat(4u32 as u32), add_r(v425, splat(2u32 as u32))));
									{ let i = words2(v1350); stj_u32(v1333, splat(0u32 as u32), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
									v1356 = add_r(a4, mul_r(splat(4u32 as u32), add_r(v425, splat(3u32 as u32))));
									{ let i = words2(v1356); stj_u32(v1333, splat(255u32 as u32), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
									v1362 = add_r(a4, mul_r(splat(4u32 as u32), add_r(v425, splat(4u32 as u32))));
									{ let i = words2(v1362); stj_u32(v1333, splat(4294967295u32 as u32), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
									v1368 = add_r(a4, mul_r(splat(4u32 as u32), add_r(v425, splat(5u32 as u32))));
									{ let i = words2(v1368); stj_u32(v1333, splat(4294967295u32 as u32), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
									v1374 = add_r(a4, mul_r(splat(4u32 as u32), add_r(v425, splat(6u32 as u32))));
									{ let i = words2(v1374); stj_u32(v1333, splat(4294967295u32 as u32), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
									v1380 = add_r(a4, mul_r(splat(4u32 as u32), add_r(v425, splat(7u32 as u32))));
									{ let i = words2(v1380); stj_u32(v1333, splat(0u32 as u32), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
									v1384 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((cx.fp as u64).wrapping_add(12544)) as *const u32).add(4 * r))));
									{ let i = words2(v197); stj_u32(v1333, v1384, |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
									v1386 = bsl_r(v1333, splat(0u32 as u32), v426);
									v1387 = orr_r(v424, v1333);
									(v1390, v1391) = (v1387, v1386);
									break 'b59;
								} else {
									(v1390, v1391) = (v424, v426);
									break 'b59;
								}
							}
							v1392 = bic_r(v427, v1390);
							v1393 = any(&v1392);
							if v1393 {
								v1396 = add_r(a4, mul_r(splat(4u32 as u32), v425));
								{ let i = words2(v1396); stj_u32(v1392, splat(6u32 as u32), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
								v1402 = add_r(a4, mul_r(splat(4u32 as u32), add_r(v425, splat(1u32 as u32))));
								{ let i = words2(v1402); stj_u32(v1392, v125, |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
								v1408 = add_r(a4, mul_r(splat(4u32 as u32), add_r(v425, splat(2u32 as u32))));
								{ let i = words2(v1408); stj_u32(v1392, v111, |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
								v1414 = add_r(a4, mul_r(splat(4u32 as u32), add_r(v425, splat(3u32 as u32))));
								{ let i = words2(v1414); stj_u32(v1392, splat(255u32 as u32), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
								v1420 = add_r(a4, mul_r(splat(4u32 as u32), add_r(v425, splat(4u32 as u32))));
								{ let i = words2(v1420); stj_u32(v1392, splat(4294967295u32 as u32), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
								v1426 = add_r(a4, mul_r(splat(4u32 as u32), add_r(v425, splat(5u32 as u32))));
								{ let i = words2(v1426); stj_u32(v1392, splat(4294967295u32 as u32), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
								v1432 = add_r(a4, mul_r(splat(4u32 as u32), add_r(v425, splat(6u32 as u32))));
								{ let i = words2(v1432); stj_u32(v1392, splat(4294967295u32 as u32), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
								(v1438, v1439, v1440, v1441, v1442) = (v1392, 0u32, v1391, v1390, splat(0u32 as u32));
								'l68: loop {
									'b79: {
										v1443 = any(&v1438);
										if v1443 {
											v1452 = clt_r(splat(v1439 as u32), v111);
											v1453 = and_r(v1438, v1452);
											v1454 = any(&v1453);
											if v1454 {
												'b95: {
													v1458 = i687d1a6c0ad97d6c(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v1453, a0, v72, v73, v110, v110, ((v1439 as i64)));
													v1460 = ceq_r(v1458, splat(4294967295u32 as u32));
													v1461 = and_r(v1453, v1460);
													v1462 = bsl_r(v1461, splat(8u32 as u32), v1440);
													v1463 = orr_r(v1441, v1461);
													v1464 = bic_r(v1453, v1463);
													v1465 = any(&v1464);
													if v1465 {
														'b104: {
															v1468 = cat_w(v1458, R([vdupq_n_u32(0); 2]));
															v1469 = fla((cx.fp as u64).wrapping_add(14080), 8);
															v1470 = i0f04477417e2dcda(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v1464, splat64(a0 as u64), v72, v1468, v1469);
															v1471 = add_r(v425, splat(8u32 as u32));
															v1473 = add_r(v1471, splat(4u32.wrapping_mul(v1439) as u32));
															v1475 = ceq_r(v1470, splat(1u32 as u32));
															v1476 = and_r(v1464, v1475);
															v1477 = bic_r(v1464, v1475);
															v1478 = any(&v1476);
															if v1478 {
																v1487 = ld64n((cx.fp as u64).wrapping_add(14080) as u64);
																v1488 = iad623a22340fbd12(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v1476, a1, a4, v425, v1487);
																v1490 = ceq_r(v1488, splat(4294967295u32 as u32));
																v1491 = and_r(v1476, v1490);
																v1492 = bsl_r(v1491, splat(6u32 as u32), v1462);
																v1493 = orr_r(v1463, v1491);
																v1494 = bic_r(v1476, v1493);
																v1495 = bsl_r(v1494, splat(2u32 as u32), v1470);
																v1498 = add_r(a4, mul_r(splat(4u32 as u32), add_r(v1488, splat(1u32 as u32))));
																v1501 = ld_u32(base_on(&v1494, 0u64.wrapping_add((a1 as u64))), ix_on(v1494, v1498), 1);
																v1502 = bsl_r(v1494, v1501, splat(0u32 as u32));
																(v1505, v1506, v1507, v1508) = (v1495, v1492, v1493, v1502);
																break 'b104;
															} else {
																(v1505, v1506, v1507, v1508) = (v1470, v1462, v1463, splat(0u32 as u32));
																break 'b104;
															}
														}
														v1510 = ceq_r(v1505, splat(6u32 as u32));
														v1511 = and_r(v1477, v1510);
														v1512 = bic_r(v1477, v1510);
														v1513 = bsl_r(v1511, splat(6u32 as u32), v1506);
														v1514 = orr_r(v1507, v1511);
														v1516 = ceq_r(v1505, splat(0u32 as u32));
														v1517 = and_r(v1512, v1516);
														v1518 = bsl_r(v1517, splat(8u32 as u32), v1513);
														v1519 = orr_r(v1514, v1517);
														v1520 = bic_r(v1464, v1519);
														v1521 = any(&v1520);
														if v1521 {
															v1525 = bsl_r(v1520, orr_r(v1442, splat(1u32.wrapping_shl(v1439 as u32) as u32)), v1442);
															v1527 = add_r(a4, mul_r(splat(4u32 as u32), v1473));
															{ let i = words2(v1527); stj_u32(v1520, v1505, |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
															v1533 = add_r(a4, mul_r(splat(4u32 as u32), add_r(v1473, splat(1u32 as u32))));
															{ let i = words2(v1533); stj_u32(v1520, v1508, |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
															v1539 = add_r(a4, mul_r(splat(4u32 as u32), add_r(v1473, splat(2u32 as u32))));
															v1541 = add64(splat64(a1 as u64), cat_w(v1539, R([vdupq_n_u32(0); 2])));
															v1542 = ld64n((cx.fp as u64).wrapping_add(14080) as u64);
															{ let i = words2(v1539); stj_u32(v1520, (lo::<2, 4>(v1542)), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
															v1547 = add_r(a4, mul_r(splat(4u32 as u32), add_r(v1473, splat(3u32 as u32))));
															v1549 = add64(splat64(a1 as u64), cat_w(v1547, R([vdupq_n_u32(0); 2])));
															v1550 = ld64n((cx.fp as u64).wrapping_add(14080) as u64);
															{ let i = words2(v1547); stj_u32(v1520, (lo::<2, 4>(shr64(v1550, (32u64 as u32) % 64))), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
															(v1481, v1482, v1483) = (v1519, v1518, v1525);
															break 'b95;
														} else {
															(v1481, v1482, v1483) = (v1519, v1518, v1442);
															break 'b95;
														}
													} else {
														(v1481, v1482, v1483) = (v1463, v1462, v1442);
														break 'b95;
													}
												}
												v1484 = bic_r(v1453, v1481);
												v1485 = any(&v1484);
												if v1485 {
													v1557 = v1439.wrapping_add(1u32);
													(v1438, v1439, v1440, v1441, v1442) = (v1484, v1557, v1482, v1481, v1483);
													continue 'l68;
												} else {
													(v1445, v1446, v1447) = (v1481, v1483, v1482);
													break 'b79;
												}
											} else {
												(v1445, v1446, v1447) = (v1441, v1442, v1440);
												break 'b79;
											}
										} else {
											(v1445, v1446, v1447) = (v1441, v1442, v1440);
											break 'b79;
										}
									}
									v1448 = bic_r(v1392, v1445);
									v1449 = any(&v1448);
									if v1449 {
										v1562 = add_r(a4, mul_r(splat(4u32 as u32), add_r(v425, splat(7u32 as u32))));
										{ let i = words2(v1562); stj_u32(v1448, v1446, |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
										v1566 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((cx.fp as u64).wrapping_add(12544)) as *const u32).add(4 * r))));
										{ let i = words2(v197); stj_u32(v1448, v1566, |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
										v1568 = bsl_r(v1448, splat(0u32 as u32), v1447);
										v90 = v1568;
										break 'b4;
									} else {
										v90 = v1447;
										break 'b4;
									}
								}
							} else {
								v90 = v1391;
								break 'b4;
							}
						} else {
							v90 = v426;
							break 'b4;
						}
					}
				} else {
					v90 = v265;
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

/// `by_cols`, called.
pub(super) unsafe fn i76e4bc409c13352e(cx: Cx, k: R<2>, a0: R<4>, a1: R<2>, a2: R<2>) -> R<2> {
	let mut v0: R<2>;
	let mut v5: R<2>;
	let mut v9: bool;
	let mut v10: R<4>;
	let mut v13: R<2>;
	let mut v14: u32;
	let mut v15: R<2>;
	let mut v16: R<2>;
	let mut v17: bool;
	let mut v25: R<4>;
	let mut v26: R<2>;
	let mut v28: R<2>;
	let mut v29: R<2>;
	let mut v30: bool;
	let mut v19: R<2>;
	let mut v20: R<2>;
	let mut v33: R<4>;
	let mut v35: u64;
	let mut v36: R<4>;
	let mut v37: R<2>;
	let mut v38: R<4>;
	let mut v39: R<2>;
	let mut v40: R<4>;
	let mut v42: R<2>;
	let mut v43: R<2>;
	let mut v45: R<2>;
	let mut v46: R<2>;
	let mut v47: R<2>;
	let mut v48: bool;
	let mut v21: R<2>;
	let mut v51: u32;
	v0 = k;
	v5 = R([vdupq_n_u32(0); 2]);
	v9 = false;
	v10 = fla((cx.fp as u64).wrapping_add(0), 104);
	cpy(at((cx.fp as u64).wrapping_add(0), iota(0), 104), l64(a0), &v0, 104);
	(v13, v14, v15, v16) = (v0, 0u32, splat(if v9 { u32::MAX } else { 0 }), v5);
	'l1: loop {
		'b6: {
			v17 = any(&v13);
			if v17 {
				v25 = fla((cx.fp as u64).wrapping_add(96), 104);
				v26 = ld_u32(((cx.fp as u64).wrapping_add(96)) as *const u8, iota(0), 104);
				v28 = clt_r(splat(v14 as u32), v26);
				v29 = and_r(v13, v28);
				v30 = any(&v29);
				if v30 {
					v33 = add64(v10, splat64(80u64 as u64));
					v35 = ((v14 as u64)).wrapping_mul(4u64);
					v36 = add64(v33, splat64(v35 as u64));
					v37 = ld_u32(((cx.fp as u64).wrapping_add(0).wrapping_add(80u64).wrapping_add((v35 as u64))) as *const u8, iota(0), 104);
					v38 = i9436e2294987fa3c(Cx { fp: cx.fp.wrapping_add(5120), ..cx }, v29, v10, a1, v37);
					v39 = ld_u32(((cx.fp as u64).wrapping_add(0).wrapping_add(80u64).wrapping_add((v35 as u64))) as *const u8, iota(0), 104);
					v40 = i9436e2294987fa3c(Cx { fp: cx.fp.wrapping_add(5120), ..cx }, v29, v10, a2, v39);
					v42 = ne64(v38, v40);
					v43 = and_r(v29, v42);
					v45 = bsl_r(v43, lt64s(v38, v40), v15);
					v46 = orr_r(v16, v43);
					v47 = bic_r(v29, v46);
					v48 = any(&v47);
					if v48 {
						v51 = v14.wrapping_add(1u32);
						(v13, v14, v15, v16) = (v47, v51, v45, v46);
						continue 'l1;
					} else {
						(v19, v20) = (v46, v45);
						break 'b6;
					}
				} else {
					(v19, v20) = (v16, v15);
					break 'b6;
				}
			} else {
				(v19, v20) = (v16, v15);
				break 'b6;
			}
		}
		v21 = bic_r(v0, v19);
		return bsl_r(v21, clt_r(a1, a2), v20);
	}
}

/// `k0_own`, called.
pub(super) unsafe fn i770ecbbfcad30c62(cx: Cx, k: R<2>, a0: u64, a1: R<2>) -> R<2> {
	let mut v0: R<2>;
	let mut v7: u64;
	let mut v10: u64;
	let mut v12: u64;
	let mut v14: u64;
	let mut v16: R<2>;
	let mut v17: R<2>;
	let mut v18: R<2>;
	let mut v19: R<2>;
	let mut v20: R<2>;
	let mut v23: R<2>;
	let mut v26: R<2>;
	let mut v27: R<2>;
	v0 = k;
	v7 = (cx.fp as u64).wrapping_add(2048);
	core::ptr::write_bytes((v7 as u64) as *mut u8, 0, 16);
	(((v7 as u64)) as *mut u32).write_unaligned(0u32);
	v10 = (cx.fp as u64).wrapping_add(2052);
	(((v10 as u64)) as *mut u32).write_unaligned(0u32);
	v12 = (cx.fp as u64).wrapping_add(2056);
	(((v12 as u64)) as *mut u32).write_unaligned(0u32);
	v14 = (cx.fp as u64).wrapping_add(2060);
	(((v14 as u64)) as *mut u32).write_unaligned(0u32);
	v16 = ifbe6ac1acf264180(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v0, a0, a1, 0u32, v7);
	v17 = cne_r(v16, splat(4294967295u32 as u32));
	v18 = v17;
	v19 = and_r(v0, v18);
	v20 = add_r(v16, splat(24u32 as u32));
	v23 = ld_u32(base_on(&v19, 0u64.wrapping_add((a0 as u64))), ix_on(v19, v20), 1);
	v26 = and_r(v17, ceq_r(v23, splat(9u32 as u32)));
	v27 = bic_r(v0, v26);
	return bsl_r(v27, splat(4294967295u32 as u32), v16);
}

/// `consolidate_ranks`'s chunk of every lane.
pub(super) unsafe fn i7764b084d215c510(cx: Cx) {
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
	let mut v36: u32;
	let mut v40: u32;
	let mut v45: u32;
	let mut v50: u32;
	let mut v64: u32;
	let mut v65: R<2>;
	let mut v54: u32;
	let mut v59: u32;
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
	id292cf315a61dbf0(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64, v65);
	return;
}

/// `k0_pass_header_items_inner`, called.
pub(super) unsafe fn i778a2b6ccdd66368(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<2>) {
	let mut v6: R<2>;
	let mut v39: u32;
	let mut v40: u32;
	let mut v42: u32;
	let mut v43: u64;
	let mut v44: u64;
	let mut v46: u64;
	let mut v50: R<2>;
	let mut v51: R<2>;
	let mut v52: R<2>;
	let mut v53: bool;
	let mut v58: R<4>;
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
	let mut v102: R<2>;
	let mut v113: R<2>;
	let mut v109: u32;
	let mut v111: R<2>;
	let mut v103: R<2>;
	let mut v104: R<2>;
	let mut v105: bool;
	let mut v115: R<2>;
	let mut v120: u64;
	let mut v121: u32;
	let mut v126: R<2>;
	let mut v128: R<4>;
	let mut v132: u32;
	let mut v134: u32;
	let mut v137: u32;
	v6 = k;
	v39 = 0u32;
	v40 = (((a3 as u64)) as *const u32).read_unaligned();
	v42 = (((a3.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	v43 = (cx.fp as u64).wrapping_add(7680);
	v44 = (cx.fp as u64).wrapping_add(13312);
	i3d46fec9996062f8(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v6, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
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
				v61 = icc3af96d88238ef3(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v52, v60);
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
								v115 = bsl_r(v52, ceq_r(v113, R([vdupq_n_u32(0); 2])), splat(if v88 { u32::MAX } else { 0 }));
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
						v134 = (words2(bsl_r(v126, splat(0u32 as u32), splat(v132 as u32)))[first(&v52) & 7] as u32);
						i0dbac3a01379c123(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v52, v81, a3, v134);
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
		i19f46376ece71108(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v52, a5, a3);
		return ;
	} else {
		return ;
	}
}

/// `merge_encwords_items`'s chunk of every lane.
pub(super) unsafe fn i778bb86839f6983a(cx: Cx) {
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
	let mut v36: u32;
	let mut v40: u32;
	let mut v45: u32;
	let mut v50: u32;
	let mut v64: R<2>;
	let mut v54: u32;
	let mut v59: u32;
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
	i4709353d143819f2(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64);
	return;
}

/// `layer_part`, called.
pub(super) unsafe fn i7793a34eac5d2d27(cx: Cx, k: R<2>, a0: u64, a1: R<4>) -> R<2> {
	let mut v1: R<2>;
	let mut v10: u64;
	let mut v12: u32;
	let mut v13: u32;
	let mut v15: R<2>;
	let mut v16: R<2>;
	let mut v17: R<2>;
	let mut v18: bool;
	let mut v26: R<2>;
	let mut v27: R<2>;
	let mut v28: bool;
	let mut v32: R<2>;
	let mut v33: R<4>;
	let mut v36: R<2>;
	let mut v37: R<2>;
	let mut v38: R<2>;
	let mut v40: R<2>;
	let mut v41: R<2>;
	let mut v20: R<2>;
	let mut v21: R<2>;
	let mut v22: R<2>;
	let mut v23: bool;
	let mut v44: R<4>;
	let mut v47: R<2>;
	let mut v50: R<2>;
	let mut v51: R<2>;
	let mut v52: R<2>;
	v1 = k;
	v10 = (((a0.wrapping_add(8u64) as u64)) as *const u64).read_unaligned();
	v12 = (((v10.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	v13 = id59c7ae05c93466d(Cx { fp: cx.fp.wrapping_add(4608), ..cx }, v1, v10);
	(v15, v16, v17) = (v1, splat(v12 as u32), splat(v13 as u32));
	'l1: loop {
		'b6: {
			v18 = any(&v15);
			if v18 {
				v26 = clt_r(v16, v17);
				v27 = and_r(v15, v26);
				v28 = any(&v27);
				if v28 {
					v32 = R(core::array::from_fn(|r| vshlq_u32(add_r(v16, v17).0[r], vdupq_n_s32(-1))));
					v33 = i31bb9a796b0b0a89(Cx { fp: cx.fp.wrapping_add(6144), ..cx }, v27, v10, 0u32, v32, 0u32, 0u64);
					v36 = lt64s(v33, a1);
					v37 = and_r(v27, v36);
					v38 = bic_r(v27, v36);
					v40 = bsl_r(v37, add_r(v32, splat(1u32 as u32)), v16);
					v41 = bsl_r(v38, v32, v17);
					(v15, v16, v17) = (v27, v40, v41);
					continue 'l1;
				} else {
					break 'b6;
				}
			} else {
				break 'b6;
			}
		}
		'b9: {
			v20 = clt_r(v16, splat(v13 as u32));
			v21 = v20;
			v22 = and_r(v1, v21);
			v23 = any(&v22);
			if v23 {
				v44 = i31bb9a796b0b0a89(Cx { fp: cx.fp.wrapping_add(6144), ..cx }, v22, v10, 0u32, v16, 0u32, 0u64);
				v47 = bsl_r(v22, eq64(v44, a1), v20);
				v50 = v47;
				break 'b9;
			} else {
				v50 = v20;
				break 'b9;
			}
		}
		v51 = v50;
		v52 = bic_r(v1, v51);
		return bsl_r(v52, splat(4294967295u32 as u32), v16);
	}
}

/// `enc_run_start`, called.
pub(super) unsafe fn i77a2ace5c8b37724(cx: Cx, k: R<2>, a0: R<4>, a1: R<4>, a2: R<2>) -> R<2> {
	let mut v1: R<2>;
	let mut v10: R<2>;
	let mut v15: u32;
	let mut v16: i64;
	let mut v18: R<4>;
	let mut v19: R<4>;
	let mut v20: R<2>;
	let mut v23: R<2>;
	let mut v25: R<2>;
	let mut v26: R<2>;
	let mut v27: R<2>;
	let mut v28: bool;
	let mut v55: R<2>;
	let mut v56: R<2>;
	let mut v57: bool;
	let mut v61: R<2>;
	let mut v63: R<2>;
	let mut v65: R<2>;
	let mut v71: R<2>;
	let mut v73: R<2>;
	let mut v74: R<2>;
	let mut v75: R<2>;
	let mut v76: R<2>;
	let mut v77: R<2>;
	let mut v30: R<2>;
	let mut v31: R<2>;
	let mut v32: R<2>;
	let mut v34: R<2>;
	let mut v35: R<2>;
	let mut v36: R<2>;
	let mut v38: R<2>;
	let mut v40: R<2>;
	let mut v46: R<2>;
	let mut v48: R<2>;
	let mut v49: R<2>;
	let mut v50: R<2>;
	let mut v51: bool;
	let mut v81: R<4>;
	let mut v84: R<4>;
	let mut v85: R<4>;
	let mut v87: R<2>;
	let mut v88: R<2>;
	let mut v89: R<4>;
	let mut v90: R<2>;
	let mut v91: R<2>;
	let mut v92: R<2>;
	let mut v93: bool;
	let mut v101: R<2>;
	let mut v102: R<2>;
	let mut v103: bool;
	let mut v95: R<2>;
	let mut v96: R<2>;
	let mut v106: R<4>;
	let mut v107: R<2>;
	let mut v110: R<2>;
	let mut v111: R<2>;
	let mut v113: R<2>;
	let mut v114: R<2>;
	let mut v115: R<2>;
	let mut v116: R<2>;
	let mut v117: R<2>;
	let mut v119: R<2>;
	let mut v120: R<2>;
	let mut v121: R<4>;
	let mut v122: bool;
	let mut v97: R<2>;
	let mut v125: R<2>;
	v1 = k;
	v10 = R([vdupq_n_u32(0); 2]);
	v15 = 0u32;
	v16 = 0i64;
	v18 = lda_u64(add64(a0, splat64(248u64 as u64)), v1);
	v19 = add64(a1, splat64(20u64 as u64));
	v20 = lda_u32(v19, v1);
	v23 = R(core::array::from_fn(|r| vshlq_u32(sub_r(add_r(v20, splat(128u32 as u32)), splat(1u32 as u32)).0[r], vdupq_n_s32(-7))));
	(v25, v26, v27) = (v1, v23, splat(0u32 as u32));
	'l1: loop {
		'b6: {
			v28 = any(&v25);
			if v28 {
				v55 = cgt_r(sub_r(v26, v27), splat(1u32 as u32));
				v56 = and_r(v25, v55);
				v57 = any(&v56);
				if v57 {
					v61 = R(core::array::from_fn(|r| vshlq_u32(add_r(v27, v26).0[r], vdupq_n_s32(-1))));
					v63 = lda_u32(add64(a1, splat64(24u64 as u64)), v56);
					v65 = lda_u32(add64(a1, splat64(28u64 as u64)), v56);
					v71 = lda_u32(add64(v18, cat_w(add_r(add_r(v63, mul_r(v61, v65)), splat(60u32 as u32)), R([vdupq_n_u32(0); 2]))), v56);
					v73 = cle_r(v71, a2);
					v74 = and_r(v56, v73);
					v75 = bic_r(v56, v73);
					v76 = bsl_r(v74, v61, v27);
					v77 = bsl_r(v75, v61, v26);
					(v25, v26, v27) = (v56, v77, v76);
					continue 'l1;
				} else {
					break 'b6;
				}
			} else {
				break 'b6;
			}
		}
		'b9: {
			v30 = mul_r(v27, splat(128u32 as u32));
			v31 = lda_u32(v19, v1);
			v32 = add_r(v30, splat(128u32 as u32));
			v34 = clt_r(v31, v32);
			v35 = bic_r(v1, v34);
			v36 = bsl_r(v35, v32, v31);
			v38 = lda_u32(add64(a1, splat64(24u64 as u64)), v1);
			v40 = lda_u32(add64(a1, splat64(28u64 as u64)), v1);
			v46 = lda_u32(add64(v18, cat_w(add_r(add_r(v38, mul_r(v27, v40)), splat(60u32 as u32)), R([vdupq_n_u32(0); 2]))), v1);
			v48 = cgt_r(v30, splat(0u32 as u32));
			v49 = and_r(v1, v48);
			v50 = bic_r(v1, v48);
			v51 = any(&v49);
			if v51 {
				v81 = ibb4af31eb9093f0d(Cx { fp: cx.fp.wrapping_add(15872), ..cx }, v49, a0, a1, sub_r(v30, splat(1u32 as u32)));
				v84 = v81;
				break 'b9;
			} else {
				v84 = splat64(v16 as u64);
				break 'b9;
			}
		}
		v85 = bsl_w(v50, splat64((0i64 as i64) as u64), v84);
		(v87, v88, v89, v90, v91, v92) = (v1, v30, v85, v46, splat(v15 as u32), v10);
		'l10: loop {
			'b15: {
				v93 = any(&v87);
				if v93 {
					v101 = clt_r(v88, v36);
					v102 = and_r(v87, v101);
					v103 = any(&v102);
					if v103 {
						v106 = ibb4af31eb9093f0d(Cx { fp: cx.fp.wrapping_add(15872), ..cx }, v102, a0, a1, v88);
						v107 = ceq_r(v88, splat(0u32 as u32));
						v110 = orr_r(v107, ne64(v106, v89));
						v111 = and_r(v102, v110);
						v113 = ceq_r(v90, a2);
						v114 = and_r(v111, v113);
						v115 = bsl_r(v114, v88, v91);
						v116 = orr_r(v92, v114);
						v117 = bic_r(v111, v116);
						v119 = bsl_r(v117, add_r(v90, splat(1u32 as u32)), v90);
						v120 = bic_r(v102, v116);
						v121 = bsl_w(v120, v106, v89);
						v122 = any(&v120);
						if v122 {
							v125 = add_r(v88, splat(1u32 as u32));
							(v87, v88, v89, v90, v91, v92) = (v120, v125, v121, v119, v115, v116);
							continue 'l10;
						} else {
							(v95, v96) = (v116, v115);
							break 'b15;
						}
					} else {
						(v95, v96) = (v92, v91);
						break 'b15;
					}
				} else {
					(v95, v96) = (v92, v91);
					break 'b15;
				}
			}
			v97 = bic_r(v1, v95);
			return bsl_r(v97, v36, v96);
		}
	}
}

/// `i128_min`, called.
pub(super) unsafe fn i77e9c29e3eb22874(cx: Cx, k: R<2>, a0: R<4>, a1: R<4>) {
	let mut v0: R<2>;
	let mut v5: R<4>;
	let mut v6: R<4>;
	let mut v7: R<4>;
	let mut v8: R<4>;
	let mut v9: R<2>;
	let mut v10: R<2>;
	let mut v11: R<2>;
	let mut v12: R<4>;
	let mut v13: R<4>;
	let mut v14: R<2>;
	let mut v15: R<2>;
	let mut v16: R<2>;
	let mut v17: R<4>;
	let mut v18: R<4>;
	let mut v22: R<2>;
	let mut v23: R<2>;
	let mut v24: R<2>;
	let mut v25: R<4>;
	let mut v26: R<4>;
	let mut v27: R<4>;
	let mut v28: R<4>;
	let mut v29: R<4>;
	let mut v30: R<4>;
	let mut v31: R<4>;
	let mut v36: R<4>;
	let mut v38: R<4>;
	v0 = k;
	v5 = add64(a1, splat64(8u64 as u64));
	v6 = lda_u64(v5, v0);
	v7 = add64(a0, splat64(8u64 as u64));
	v8 = lda_u64(v7, v0);
	v9 = lt64s(v6, v8);
	v10 = v9;
	v11 = bic_r(v0, v10);
	v12 = lda_u64(v5, v11);
	v13 = lda_u64(v7, v11);
	v14 = eq64(v12, v13);
	v15 = v14;
	v16 = and_r(v11, v15);
	v17 = lda_u64(a1, v16);
	v18 = lda_u64(a0, v16);
	v22 = orr_r(v9, and_r(v14, lt64(v17, v18)));
	v23 = and_r(v0, v22);
	v24 = bic_r(v0, v22);
	v25 = lda_u64(a1, v23);
	v26 = lda_u64(a0, v24);
	v27 = bsl_w(v24, v26, v25);
	v28 = lda_u64(v5, v23);
	v29 = lda_u64(v7, v24);
	v30 = bsl_w(v24, v29, v28);
	v31 = fla((cx.fp as u64).wrapping_add(4096), 16);
	{ let i = words2(iota(0)); stj_u64(v0, v27, |j| (((cx.fp as u64).wrapping_add(4096).wrapping_add(0u64)).wrapping_add(i[j] as u64 * 16)) as *mut u8); }
	{ let i = words2(iota(0)); stj_u64(v0, v30, |j| (((cx.fp as u64).wrapping_add(4096).wrapping_add(8u64)).wrapping_add(i[j] as u64 * 16)) as *mut u8); }
	v36 = fla((cx.fp as u64).wrapping_add(1024), 16);
	cpyb((cx.fp as u64).wrapping_add(1024), (cx.fp as u64).wrapping_add(4096), &v0, 16);
	v38 = fla((cx.fp as u64).wrapping_add(1536), 16);
	cpyb((cx.fp as u64).wrapping_add(1536), (cx.fp as u64).wrapping_add(1024), &v0, 16);
	return ;
}

/// `wave_filter_count`'s chunk of every lane.
pub(super) unsafe fn i782fb556deddcc4b(cx: Cx) {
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
	let mut v36: u32;
	let mut v40: u32;
	let mut v45: u32;
	let mut v50: u32;
	let mut v64: u32;
	let mut v65: R<2>;
	let mut v54: u32;
	let mut v59: u32;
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
	i5b12f9c908bc732e(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64, v65);
	return;
}

