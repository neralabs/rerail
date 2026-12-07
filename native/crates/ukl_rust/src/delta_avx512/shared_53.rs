//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, improper_ctypes_definitions, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use rerail_ukl_lanes::x86::avx512::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::x86::avx512_w16::*;
use super::shared::*;

/// `ch_lower`, called.
#[inline(never)]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ia20995509cdd4f0c(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: u64, a2: R<1>, a3: R<1>, a4: R<1>, a5: u64, a6: R<1>, a7: R<1>, a8: bool) -> R<1> {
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
	let mut v1538: u64;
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
	let mut v154: R<1>;
	let mut v157: R<1>;
	let mut v158: R<1>;
	let mut v159: R<1>;
	let mut v160: R<1>;
	let mut v161: R<1>;
	let mut v163: R<1>;
	let mut v164: R<1>;
	let mut v165: bool;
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
	let mut v168: R<1>;
	let mut v174: R<1>;
	let mut v176: R<1>;
	let mut v180: R<1>;
	let mut v182: R<2>;
	let mut v183: R<1>;
	let mut v184: R<1>;
	let mut v185: R<1>;
	let mut v186: R<1>;
	let mut v190: R<1>;
	let mut v192: R<2>;
	let mut v193: R<1>;
	let mut v197: R<1>;
	let mut v199: R<2>;
	let mut v201: R<1>;
	let mut v205: R<1>;
	let mut v209: R<1>;
	let mut v213: R<1>;
	let mut v218: R<1>;
	let mut v219: bool;
	let mut v221: R<1>;
	let mut v223: R<1>;
	let mut v224: R<1>;
	let mut v225: bool;
	let mut v233: R<1>;
	let mut v237: R<1>;
	let mut v241: R<1>;
	let mut v245: R<1>;
	let mut v249: R<1>;
	let mut v253: R<1>;
	let mut v257: R<1>;
	let mut v270: R<1>;
	let mut v271: u32;
	let mut v272: R<1>;
	let mut v273: R<1>;
	let mut v274: R<1>;
	let mut v263: R<1>;
	let mut v264: R<1>;
	let mut v265: R<1>;
	let mut v266: R<1>;
	let mut v228: R<2>;
	let mut v230: R<1>;
	let mut v275: bool;
	let mut v267: R<1>;
	let mut v268: bool;
	let mut v284: R<1>;
	let mut v285: R<1>;
	let mut v286: bool;
	let mut v277: R<1>;
	let mut v278: R<1>;
	let mut v279: R<1>;
	let mut v413: R<1>;
	let mut v414: u32;
	let mut v415: R<2>;
	let mut v416: R<1>;
	let mut v417: R<1>;
	let mut v418: R<1>;
	let mut v419: R<1>;
	let mut v420: R<1>;
	let mut v421: R<1>;
	let mut v290: R<1>;
	let mut v292: R<1>;
	let mut v293: R<1>;
	let mut v294: R<1>;
	let mut v295: R<1>;
	let mut v296: R<1>;
	let mut v297: bool;
	let mut v280: R<1>;
	let mut v281: bool;
	let mut v422: bool;
	let mut v300: R<2>;
	let mut v301: R<2>;
	let mut v1537: u64;
	let mut v302: R<1>;
	let mut v304: u32;
	let mut v305: u32;
	let mut v306: R<1>;
	let mut v308: R<2>;
	let mut v311: R<1>;
	let mut v312: R<1>;
	let mut v313: R<1>;
	let mut v314: bool;
	let mut v317: R<1>;
	let mut v318: R<1>;
	let mut v319: R<1>;
	let mut v399: R<1>;
	let mut v406: R<1>;
	let mut v408: R<1>;
	let mut v431: R<1>;
	let mut v432: R<1>;
	let mut v433: bool;
	let mut v424: R<1>;
	let mut v425: R<1>;
	let mut v426: R<1>;
	let mut v323: R<2>;
	let mut v324: R<1>;
	let mut v326: R<1>;
	let mut v327: R<1>;
	let mut v328: R<1>;
	let mut v329: R<1>;
	let mut v332: R<1>;
	let mut v335: R<1>;
	let mut v336: R<1>;
	let mut v337: bool;
	let mut v340: R<1>;
	let mut v341: R<1>;
	let mut v320: R<1>;
	let mut v321: bool;
	let mut v436: bool;
	let mut v427: R<1>;
	let mut v428: bool;
	let mut v358: R<1>;
	let mut v343: R<1>;
	let mut v344: R<1>;
	let mut v345: R<1>;
	let mut v346: R<1>;
	let mut v347: R<1>;
	let mut v349: R<1>;
	let mut v350: R<1>;
	let mut v351: R<1>;
	let mut v352: R<1>;
	let mut v353: R<1>;
	let mut v354: bool;
	let mut v396: u32;
	let mut v440: R<1>;
	let mut v443: R<1>;
	let mut v1299: R<1>;
	let mut v1300: bool;
	let mut v361: R<1>;
	let mut v364: R<1>;
	let mut v365: R<1>;
	let mut v368: R<1>;
	let mut v371: u32;
	let mut v372: R<1>;
	let mut v377: u32;
	let mut v378: R<1>;
	let mut v380: R<2>;
	let mut v381: R<2>;
	let mut v385: u32;
	let mut v386: R<1>;
	let mut v388: R<2>;
	let mut v389: R<2>;
	let mut v444: R<1>;
	let mut v445: R<1>;
	let mut v446: R<1>;
	let mut v447: R<1>;
	let mut v448: bool;
	let mut v1304: R<1>;
	let mut v1310: R<1>;
	let mut v1316: R<1>;
	let mut v1322: R<1>;
	let mut v1328: R<1>;
	let mut v1334: R<1>;
	let mut v1340: R<1>;
	let mut v1346: R<1>;
	let mut v1350: R<1>;
	let mut v1352: R<1>;
	let mut v1353: R<1>;
	let mut v1356: R<1>;
	let mut v1357: R<1>;
	let mut v450: bool;
	let mut v453: R<1>;
	let mut v1358: R<1>;
	let mut v1359: bool;
	let mut v475: R<1>;
	let mut v473: R<1>;
	let mut v457: R<2>;
	let mut v458: R<1>;
	let mut v461: R<1>;
	let mut v462: R<1>;
	let mut v463: R<1>;
	let mut v465: R<1>;
	let mut v468: R<1>;
	let mut v469: bool;
	let mut v1362: R<1>;
	let mut v1368: R<1>;
	let mut v1374: R<1>;
	let mut v1380: R<1>;
	let mut v1386: R<1>;
	let mut v1392: R<1>;
	let mut v1398: R<1>;
	let mut v1404: R<1>;
	let mut v1405: u32;
	let mut v1406: R<1>;
	let mut v1407: R<1>;
	let mut v1408: R<1>;
	let mut v476: R<1>;
	let mut v478: R<1>;
	let mut v479: u32;
	let mut v480: R<1>;
	let mut v481: R<1>;
	let mut v699: R<1>;
	let mut v700: R<1>;
	let mut v703: R<1>;
	let mut v1409: bool;
	let mut v482: bool;
	let mut v704: R<2>;
	let mut v705: R<2>;
	let mut v707: R<2>;
	let mut v708: R<2>;
	let mut v709: R<2>;
	let mut v710: R<1>;
	let mut v712: R<1>;
	let mut v713: R<1>;
	let mut v714: bool;
	let mut v1418: R<1>;
	let mut v1419: R<1>;
	let mut v1420: bool;
	let mut v1411: R<1>;
	let mut v1412: R<1>;
	let mut v1413: R<1>;
	let mut v488: R<1>;
	let mut v492: R<1>;
	let mut v493: R<1>;
	let mut v494: bool;
	let mut v484: R<1>;
	let mut v716: R<2>;
	let mut v1539: u64;
	let mut v718: R<1>;
	let mut v720: R<1>;
	let mut v721: R<1>;
	let mut v722: R<1>;
	let mut v723: R<1>;
	let mut v724: R<1>;
	let mut v725: R<1>;
	let mut v726: R<1>;
	let mut v729: R<1>;
	let mut v730: R<1>;
	let mut v731: R<1>;
	let mut v732: R<1>;
	let mut v1424: R<1>;
	let mut v1426: R<1>;
	let mut v1427: R<1>;
	let mut v1428: R<1>;
	let mut v1429: R<1>;
	let mut v1430: R<1>;
	let mut v1431: bool;
	let mut v1414: R<1>;
	let mut v1415: bool;
	let mut v497: R<1>;
	let mut v498: R<1>;
	let mut v499: R<1>;
	let mut v500: R<1>;
	let mut v501: bool;
	let mut v485: R<1>;
	let mut v486: R<1>;
	let mut v560: R<1>;
	let mut v561: u32;
	let mut v562: R<1>;
	let mut v733: R<1>;
	let mut v734: R<1>;
	let mut v735: bool;
	let mut v1434: R<2>;
	let mut v1435: R<2>;
	let mut v1543: u64;
	let mut v1436: R<1>;
	let mut v1437: R<1>;
	let mut v1439: R<1>;
	let mut v1441: R<1>;
	let mut v1442: R<1>;
	let mut v1443: R<1>;
	let mut v1444: bool;
	let mut v1447: R<1>;
	let mut v1448: R<1>;
	let mut v1449: R<1>;
	let mut v1528: R<1>;
	let mut v1532: R<1>;
	let mut v1534: R<1>;
	let mut v506: R<1>;
	let mut v507: R<1>;
	let mut v508: R<1>;
	let mut v509: u32;
	let mut v510: R<1>;
	let mut v513: R<1>;
	let mut v514: bool;
	let mut v517: R<1>;
	let mut v563: bool;
	let mut v739: R<1>;
	let mut v740: R<1>;
	let mut v741: R<1>;
	let mut v742: R<1>;
	let mut v743: R<1>;
	let mut v744: R<1>;
	let mut v1453: R<2>;
	let mut v1454: R<1>;
	let mut v1456: R<1>;
	let mut v1457: R<1>;
	let mut v1458: R<1>;
	let mut v1459: R<1>;
	let mut v1460: R<1>;
	let mut v1461: R<1>;
	let mut v1464: R<1>;
	let mut v1467: R<1>;
	let mut v1468: R<1>;
	let mut v1471: R<1>;
	let mut v1472: R<1>;
	let mut v1473: R<1>;
	let mut v1474: R<1>;
	let mut v1450: R<1>;
	let mut v1451: bool;
	let mut v520: R<1>;
	let mut v521: R<1>;
	let mut v518: bool;
	let mut v574: R<1>;
	let mut v577: R<1>;
	let mut v578: R<1>;
	let mut v579: bool;
	let mut v565: R<1>;
	let mut v749: R<1>;
	let mut v752: R<1>;
	let mut v745: R<1>;
	let mut v746: bool;
	let mut v1476: R<1>;
	let mut v1477: R<1>;
	let mut v1478: R<1>;
	let mut v1479: R<1>;
	let mut v1480: R<1>;
	let mut v1482: R<1>;
	let mut v1483: R<1>;
	let mut v1484: R<1>;
	let mut v1485: R<1>;
	let mut v1486: R<1>;
	let mut v1487: bool;
	let mut v1523: u32;
	let mut v527: R<1>;
	let mut v582: u64;
	let mut v586: R<1>;
	let mut v587: R<1>;
	let mut v588: R<1>;
	let mut v589: R<1>;
	let mut v590: bool;
	let mut v567: R<1>;
	let mut v570: R<1>;
	let mut v571: R<1>;
	let mut v572: bool;
	let mut v753: R<1>;
	let mut v754: R<1>;
	let mut v756: R<1>;
	let mut v757: R<1>;
	let mut v758: R<1>;
	let mut v759: R<1>;
	let mut v761: R<1>;
	let mut v762: R<1>;
	let mut v765: R<1>;
	let mut v767: R<1>;
	let mut v768: u32;
	let mut v769: R<1>;
	let mut v770: R<1>;
	let mut v771: R<1>;
	let mut v772: R<1>;
	let mut v773: R<1>;
	let mut v1296: u32;
	let mut v1491: R<1>;
	let mut v1493: R<1>;
	let mut v1499: R<1>;
	let mut v1505: R<1>;
	let mut v1507: R<2>;
	let mut v1508: R<2>;
	let mut v1513: R<1>;
	let mut v1515: R<2>;
	let mut v1516: R<2>;
	let mut v537: R<1>;
	let mut v543: R<1>;
	let mut v539: R<2>;
	let mut v540: R<2>;
	let mut v541: R<1>;
	let mut v528: R<1>;
	let mut v529: u64;
	let mut v532: R<1>;
	let mut v533: R<1>;
	let mut v534: R<1>;
	let mut v535: bool;
	let mut v593: u32;
	let mut v596: R<1>;
	let mut v599: R<1>;
	let mut v600: R<1>;
	let mut v601: R<1>;
	let mut v603: R<1>;
	let mut v606: R<1>;
	let mut v607: bool;
	let mut v774: bool;
	let mut v544: R<1>;
	let mut v546: R<1>;
	let mut v547: R<1>;
	let mut v550: R<1>;
	let mut v610: R<1>;
	let mut v611: R<1>;
	let mut v614: R<1>;
	let mut v785: R<1>;
	let mut v786: R<1>;
	let mut v787: bool;
	let mut v776: R<1>;
	let mut v777: R<1>;
	let mut v778: R<1>;
	let mut v779: R<1>;
	let mut v780: R<1>;
	let mut v551: R<1>;
	let mut v552: R<1>;
	let mut v553: R<1>;
	let mut v554: R<1>;
	let mut v555: bool;
	let mut v615: R<2>;
	let mut v616: R<1>;
	let mut v618: R<1>;
	let mut v621: R<1>;
	let mut v622: R<1>;
	let mut v623: bool;
	let mut v790: R<2>;
	let mut v1540: u64;
	let mut v791: R<1>;
	let mut v792: R<1>;
	let mut v795: R<1>;
	let mut v796: R<1>;
	let mut v797: R<1>;
	let mut v798: R<1>;
	let mut v799: R<1>;
	let mut v800: bool;
	let mut v781: R<1>;
	let mut v782: bool;
	let mut v557: u32;
	let mut v625: R<1>;
	let mut v628: R<1>;
	let mut v629: u32;
	let mut v630: R<1>;
	let mut v803: R<1>;
	let mut v804: R<1>;
	let mut v805: R<1>;
	let mut v806: bool;
	let mut v809: R<1>;
	let mut v810: R<1>;
	let mut v830: R<1>;
	let mut v831: R<1>;
	let mut v832: bool;
	let mut v631: bool;
	let mut v812: R<2>;
	let mut v813: R<1>;
	let mut v815: R<1>;
	let mut v818: R<1>;
	let mut v835: R<1>;
	let mut v836: R<1>;
	let mut v839: R<1>;
	let mut v633: bool;
	let mut v819: R<1>;
	let mut v820: R<1>;
	let mut v821: R<1>;
	let mut v823: R<1>;
	let mut v824: R<1>;
	let mut v825: R<1>;
	let mut v827: u32;
	let mut v840: R<1>;
	let mut v841: bool;
	let mut v637: R<1>;
	let mut v640: R<1>;
	let mut v850: R<1>;
	let mut v851: u32;
	let mut v852: R<1>;
	let mut v845: R<1>;
	let mut v846: R<1>;
	let mut v847: R<1>;
	let mut v848: R<1>;
	let mut v641: R<1>;
	let mut v642: R<1>;
	let mut v643: bool;
	let mut v853: bool;
	let mut v645: R<1>;
	let mut v648: R<1>;
	let mut v649: R<1>;
	let mut v650: R<1>;
	let mut v651: R<1>;
	let mut v652: R<1>;
	let mut v653: R<1>;
	let mut v654: bool;
	let mut v874: bool;
	let mut v855: R<1>;
	let mut v913: R<1>;
	let mut v914: R<1>;
	let mut v915: R<1>;
	let mut v918: R<1>;
	let mut v919: R<1>;
	let mut v920: R<1>;
	let mut v921: R<1>;
	let mut v922: R<1>;
	let mut v923: R<1>;
	let mut v924: R<1>;
	let mut v926: R<1>;
	let mut v928: R<1>;
	let mut v929: R<1>;
	let mut v931: R<1>;
	let mut v932: R<1>;
	let mut v933: bool;
	let mut v936: R<1>;
	let mut v937: R<1>;
	let mut v938: R<1>;
	let mut v939: R<1>;
	let mut v940: R<1>;
	let mut v659: R<1>;
	let mut v660: R<1>;
	let mut v661: R<1>;
	let mut v663: R<1>;
	let mut v666: R<1>;
	let mut v667: bool;
	let mut v670: R<2>;
	let mut v878: R<1>;
	let mut v881: R<1>;
	let mut v856: R<1>;
	let mut v858: R<1>;
	let mut v859: R<1>;
	let mut v860: R<1>;
	let mut v861: R<1>;
	let mut v862: R<1>;
	let mut v863: R<1>;
	let mut v865: R<1>;
	let mut v866: R<1>;
	let mut v867: R<1>;
	let mut v868: R<1>;
	let mut v869: R<1>;
	let mut v870: R<1>;
	let mut v871: R<1>;
	let mut v872: R<1>;
	let mut v945: R<1>;
	let mut v948: R<1>;
	let mut v949: R<1>;
	let mut v950: R<1>;
	let mut v951: bool;
	let mut v941: R<1>;
	let mut v942: R<1>;
	let mut v943: bool;
	let mut v689: R<1>;
	let mut v690: R<1>;
	let mut v693: R<1>;
	let mut v671: R<2>;
	let mut v676: R<1>;
	let mut v678: R<1>;
	let mut v680: R<1>;
	let mut v683: R<1>;
	let mut v684: R<1>;
	let mut v685: R<1>;
	let mut v686: R<1>;
	let mut v687: bool;
	let mut v882: R<1>;
	let mut v883: R<1>;
	let mut v884: bool;
	let mut v954: R<1>;
	let mut v955: R<1>;
	let mut v956: bool;
	let mut v959: R<1>;
	let mut v989: R<1>;
	let mut v992: R<1>;
	let mut v993: R<1>;
	let mut v994: bool;
	let mut v694: R<2>;
	let mut v696: u32;
	let mut v890: u64;
	let mut v891: u32;
	let mut v893: bool;
	let mut v973: R<1>;
	let mut v974: R<1>;
	let mut v975: R<1>;
	let mut v976: bool;
	let mut v979: R<1>;
	let mut v962: R<1>;
	let mut v963: R<1>;
	let mut v964: R<1>;
	let mut v965: R<1>;
	let mut v968: R<1>;
	let mut v969: R<1>;
	let mut v971: R<1>;
	let mut v998: R<1>;
	let mut v999: R<1>;
	let mut v1000: bool;
	let mut v1003: R<1>;
	let mut v1004: R<1>;
	let mut v896: u32;
	let mut v899: R<1>;
	let mut v902: R<1>;
	let mut v982: R<1>;
	let mut v983: R<1>;
	let mut v986: R<1>;
	let mut v980: R<1>;
	let mut v1056: R<1>;
	let mut v1057: R<1>;
	let mut v1059: R<1>;
	let mut v1060: R<1>;
	let mut v1062: R<1>;
	let mut v1063: R<1>;
	let mut v1067: R<1>;
	let mut v1070: R<1>;
	let mut v1006: R<1>;
	let mut v1012: R<1>;
	let mut v1014: R<2>;
	let mut v1019: R<1>;
	let mut v1025: R<1>;
	let mut v1027: R<2>;
	let mut v1029: R<1>;
	let mut v1035: R<1>;
	let mut v1037: R<2>;
	let mut v1038: R<2>;
	let mut v1043: R<1>;
	let mut v1045: R<2>;
	let mut v1050: R<1>;
	let mut v1155: R<1>;
	let mut v1156: u32;
	let mut v1157: R<1>;
	let mut v903: R<1>;
	let mut v904: R<1>;
	let mut v905: R<1>;
	let mut v906: R<1>;
	let mut v907: bool;
	let mut v987: R<1>;
	let mut v1072: R<1>;
	let mut v1073: R<1>;
	let mut v1074: bool;
	let mut v1158: bool;
	let mut v909: u32;
	let mut v1076: R<2>;
	let mut v1541: u64;
	let mut v1077: R<1>;
	let mut v1079: R<1>;
	let mut v1080: R<1>;
	let mut v1081: bool;
	let mut v1084: R<1>;
	let mut v1177: R<1>;
	let mut v1178: R<1>;
	let mut v1179: bool;
	let mut v1160: R<1>;
	let mut v1091: R<2>;
	let mut v1092: R<1>;
	let mut v1094: R<1>;
	let mut v1095: R<1>;
	let mut v1096: bool;
	let mut v1086: R<1>;
	let mut v1087: R<1>;
	let mut v1088: R<1>;
	let mut v1089: bool;
	let mut v1182: R<2>;
	let mut v1542: u64;
	let mut v1183: R<1>;
	let mut v1184: R<1>;
	let mut v1186: R<1>;
	let mut v1188: R<1>;
	let mut v1190: R<2>;
	let mut v1193: R<1>;
	let mut v1194: R<1>;
	let mut v1195: bool;
	let mut v1163: R<1>;
	let mut v1170: R<1>;
	let mut v1172: R<1>;
	let mut v1173: R<1>;
	let mut v1174: R<1>;
	let mut v1101: R<1>;
	let mut v1104: R<1>;
	let mut v1106: R<1>;
	let mut v1107: R<1>;
	let mut v1108: R<1>;
	let mut v1109: R<1>;
	let mut v1110: bool;
	let mut v1137: R<1>;
	let mut v1140: R<1>;
	let mut v1198: R<2>;
	let mut v1199: R<1>;
	let mut v1200: R<1>;
	let mut v1203: R<1>;
	let mut v1204: R<1>;
	let mut v1205: R<1>;
	let mut v1206: R<1>;
	let mut v1209: R<1>;
	let mut v1211: R<2>;
	let mut v1212: R<1>;
	let mut v1213: R<1>;
	let mut v1214: bool;
	let mut v1217: R<1>;
	let mut v1218: R<1>;
	let mut v1114: R<1>;
	let mut v1116: R<1>;
	let mut v1117: R<1>;
	let mut v1119: R<1>;
	let mut v1120: R<1>;
	let mut v1122: R<1>;
	let mut v1123: R<1>;
	let mut v1128: R<1>;
	let mut v1131: R<1>;
	let mut v1145: R<1>;
	let mut v1146: R<1>;
	let mut v1147: R<1>;
	let mut v1148: R<1>;
	let mut v1149: R<1>;
	let mut v1150: R<1>;
	let mut v1151: R<1>;
	let mut v1257: R<1>;
	let mut v1258: R<1>;
	let mut v1259: R<1>;
	let mut v1260: R<1>;
	let mut v1261: R<1>;
	let mut v1262: R<1>;
	let mut v1263: bool;
	let mut v1219: R<1>;
	let mut v1221: R<1>;
	let mut v1224: R<1>;
	let mut v1225: R<1>;
	let mut v1228: R<1>;
	let mut v1232: R<1>;
	let mut v1238: R<1>;
	let mut v1240: R<2>;
	let mut v1241: R<2>;
	let mut v1246: R<1>;
	let mut v1248: R<2>;
	let mut v1249: R<2>;
	let mut v1254: R<1>;
	let mut v1255: bool;
	let mut v1132: R<1>;
	let mut v1133: R<1>;
	let mut v1134: R<1>;
	let mut v1267: R<1>;
	let mut v1270: R<1>;
	let mut v1271: R<1>;
	let mut v1272: R<1>;
	let mut v1273: bool;
	let mut v1293: u32;
	let mut v1276: R<1>;
	let mut v1279: R<1>;
	let mut v1280: bool;
	let mut v1283: R<1>;
	let mut v1284: R<1>;
	let mut v1287: R<1>;
	let mut v1290: R<1>;
	'b4: {
		v24 = k;
		v35 = R([vdupq_n_u32(0); 1]);
		v37 = 0u32;
		v43 = 0i64;
		v60 = (((a0.wrapping_add(176u64) as u64)) as *const u32).read_unaligned();
		v62 = (((a0.wrapping_add(180u64) as u64)) as *const u32).read_unaligned();
		v64 = (((a0.wrapping_add(204u64) as u64)) as *const u32).read_unaligned();
		v65 = i013c60aeda74ca4d(cx, fp.wrapping_add(20480), v24, a0, a2);
		v67 = ceq_r(v65, splat(4294967295u32 as u32));
		v68 = and_r(v24, v67);
		v69 = bic_r(v24, v68);
		v70 = any(&v69);
		if v70 {
			v72 = i31ef6102826fb309(cx, fp.wrapping_add(20480), v69, a0, v60, a2, 0u32);
			v73 = i31ef6102826fb309(cx, fp.wrapping_add(20480), v69, a0, v60, a2, 1u32);
			v74 = i31ef6102826fb309(cx, fp.wrapping_add(20480), v69, a0, v60, a2, 2u32);
			v75 = ida40e4e0ef603c44(cx, fp.wrapping_add(20480), v69, a0, a1, v72, v73);
			v77 = (((a1.wrapping_add(436u64) as u64)) as *const u32).read_unaligned();
			v78 = (v77 as i64);
			v80 = (((a1.wrapping_add(432u64) as u64)) as *const u32).read_unaligned();
			v81 = (v80 as i64);
			v83 = (((a1.wrapping_add(440u64) as u64)) as *const u32).read_unaligned();
			v84 = (v83 as i64);
			v85 = fla((fp as u64).wrapping_add(12544), 4);
			v1538 = (fp as u64).wrapping_add(12544);
			v86 = i2e6a273cad5bd509(cx, fp.wrapping_add(20480), v69, a0, v72, v73, true, (0i64 as i64), (0i64 as i64));
			{ let v = v86; { let o: R<1> = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(12544)).wrapping_add(0) as *const u32).add(16 * r)) }]); let w: R<1> = bsl_r(v69, v, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(12544)).wrapping_add(0) as *mut u32).add(16 * r), w.0[r]); } } }
			(v92, v93, v94, v95, v96, v97, v98, v99) = (v69, splat64((0i64 as i64) as u64), splat64((0i64 as i64) as u64), splat(if true { u32::MAX } else { 0 }), splat(0u32 as u32), splat(4294967295u32 as u32), splat(0u32 as u32), splat(4294967295u32 as u32));
			'l3: loop {
				'b9: {
					v100 = any(&v92);
					if v100 {
						v132 = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(12544)).wrapping_add(0) as *const u32).add(16 * r)) }]);
						v134 = cne_r(v132, splat(4294967295u32 as u32));
						v135 = and_r(v92, v134);
						v136 = any(&v135);
						if v136 {
							v139 = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(12544)).wrapping_add(0) as *const u32).add(16 * r)) }]);
							v140 = i4a0c317ed7bcc2bd(cx, fp.wrapping_add(28160), v135, a0, splat(v62 as u32), v139, splat(2u32 as u32));
							v141 = bsl_w(v135, v140, v93);
							v142 = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(12544)).wrapping_add(0) as *const u32).add(16 * r)) }]);
							v143 = i4a0c317ed7bcc2bd(cx, fp.wrapping_add(28160), v135, a0, splat(v62 as u32), v142, splat(3u32 as u32));
							v144 = bsl_w(v135, v143, v94);
							v145 = bsl_r(v135, splat(if false { u32::MAX } else { 0 }), v95);
							v146 = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(12544)).wrapping_add(0) as *const u32).add(16 * r)) }]);
							v147 = i4a0c317ed7bcc2bd(cx, fp.wrapping_add(20480), v135, a0, splat(v62 as u32), v146, splat(4u32 as u32));
							v148 = id22391e8c74a7e81(cx, fp.wrapping_add(20480), v135, a1, v147);
							v150 = ceq_r(v148, R([vdupq_n_u32(0); 1]));
							v151 = and_r(v135, v150);
							v153 = bsl_r(v151, add_r(v96, splat(1u32 as u32)), v96);
							v154 = cgt_r(a3, splat(0u32 as u32));
							v157 = and_r(v154, ceq_r(v153, a3));
							v158 = and_r(v151, v157);
							v159 = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(12544)).wrapping_add(0) as *const u32).add(16 * r)) }]);
							v160 = bsl_r(v158, v159, v97);
							v161 = bsl_r(v158, v98, v99);
							v163 = bsl_r(v135, add_r(v98, splat(1u32 as u32)), v98);
							v164 = bic_r(v135, v68);
							v165 = any(&v164);
							if v165 {
								v168 = i5c1f2cd1eac868f1(cx, fp.wrapping_add(20480), v164, a0, v72, v73, v145, v141, v144);
								{ let v = v168; { let o: R<1> = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(12544)).wrapping_add(0) as *const u32).add(16 * r)) }]); let w: R<1> = bsl_r(v164, v, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(12544)).wrapping_add(0) as *mut u32).add(16 * r), w.0[r]); } } }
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
					v106 = ceq_r(v75, R([vdupq_n_u32(0); 1]));
					v109 = and_r(v106, ceq_r(a3, add_r(v102, splat(1u32 as u32))));
					v110 = ((-1i64 as i32) as i64);
					v111 = i318b8e517ac12996(cx, fp.wrapping_add(20480), v69, a0, v72, v73, v110, v110);
					v112 = add_r(a4, splat(0u32 as u32));
					v114 = add64(splat64(a1 as u64), cat_w(v112, R([vdupq_n_u32(0); 1])));
					stg_u32_o((0u64.wrapping_add((a1 as u64))) as *mut u8, v112, 1, v69, (lo::<1, 2>(v72)));
					v117 = add_r(a4, splat(4u32 as u32));
					v119 = add64(splat64(a1 as u64), cat_w(v117, R([vdupq_n_u32(0); 1])));
					stg_u32_o((0u64.wrapping_add((a1 as u64))) as *mut u8, v117, 1, v69, (lo::<1, 2>(v73)));
					v122 = add_r(a4, splat(8u32 as u32));
					v124 = add64(splat64(a1 as u64), cat_w(v122, R([vdupq_n_u32(0); 1])));
					v125 = lo::<1, 2>(v74);
					stg_u32_o((0u64.wrapping_add((a1 as u64))) as *mut u8, v122, 1, v69, v125);
					v127 = add_r(a4, splat(12u32 as u32));
					v129 = add64(splat64(a1 as u64), cat_w(v127, R([vdupq_n_u32(0); 1])));
					if ((v64 == 4294967295u32)) {
						v174 = splat(4294967295u32 as u32);
						break 'b14;
					} else {
						if v70 {
							v221 = i5b0bbb055ca788da(cx, fp.wrapping_add(28672), v69, splat64(a0 as u64), v64, 0u32, v72);
							v223 = ceq_r(v221, splat(4294967295u32 as u32));
							v224 = bic_r(v69, v223);
							v225 = any(&v224);
							if v225 {
								v228 = i31ef6102826fb309(cx, fp.wrapping_add(28672), v224, a0, v64, v221, 1u32);
								v230 = bsl_r(v224, (lo::<1, 2>(v228)), splat(4294967295u32 as u32));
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
					stg_u32_o((0u64.wrapping_add((a1 as u64))) as *mut u8, v127, 1, v69, v174);
					v176 = add_r(a4, splat(16u32 as u32));
					stg_u32_o((0u64.wrapping_add((a1 as u64))) as *mut u8, v176, 1, v69, v103);
					v180 = add_r(a4, splat(20u32 as u32));
					v182 = add64(splat64(a1 as u64), cat_w(v180, R([vdupq_n_u32(0); 1])));
					v183 = v75;
					v184 = bic_r(v69, v183);
					v185 = v109;
					v186 = bic_r(v184, v185);
					stg_u32_o((0u64.wrapping_add((a1 as u64))) as *mut u8, v180, 1, v69, bsl_r(v184, bsl_r(v186, splat(1u32 as u32), splat(2u32 as u32)), splat(0u32 as u32)));
					v190 = add_r(a4, splat(24u32 as u32));
					v192 = add64(splat64(a1 as u64), cat_w(v190, R([vdupq_n_u32(0); 1])));
					v193 = bic_r(v69, v185);
					stg_u32_o((0u64.wrapping_add((a1 as u64))) as *mut u8, v190, 1, v69, add_r(v104, bsl_r(v193, splat(0u32 as u32), splat(1u32 as u32))));
					v197 = add_r(a4, splat(28u32 as u32));
					v199 = add64(splat64(a1 as u64), cat_w(v197, R([vdupq_n_u32(0); 1])));
					{ let i = words1(v197); stj_u32(v69, splat(0u32 as u32), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
					v201 = add_r(a4, splat(32u32 as u32));
					stg_u32_o((0u64.wrapping_add((a1 as u64))) as *mut u8, v201, 1, v69, v111);
					v205 = add_r(a4, splat(36u32 as u32));
					stg_u32_o((0u64.wrapping_add((a1 as u64))) as *mut u8, v205, 1, v69, a2);
					v209 = add_r(a4, splat(40u32 as u32));
					stg_u32_o((0u64.wrapping_add((a1 as u64))) as *mut u8, v209, 1, v69, a3);
					v213 = add_r(a4, splat(44u32 as u32));
					stg_u32_o((0u64.wrapping_add((a1 as u64))) as *mut u8, v213, 1, v69, splat(0u32 as u32));
					{ let v = splat(0u32 as u32); { let o: R<1> = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(12544)).wrapping_add(0) as *const u32).add(16 * r)) }]); let w: R<1> = bsl_r(v69, v, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(12544)).wrapping_add(0) as *mut u32).add(16 * r), w.0[r]); } } }
					v218 = and_r(v69, v185);
					v219 = any(&v218);
					if v219 {
						v233 = add_r(a4, splat(48u32 as u32));
						stg_u32_o((0u64.wrapping_add((a1 as u64))) as *mut u8, v233, 1, v218, splat(7u32 as u32));
						v237 = add_r(a4, splat(52u32 as u32));
						stg_u32_o((0u64.wrapping_add((a1 as u64))) as *mut u8, v237, 1, v218, v125);
						v241 = add_r(a4, splat(56u32 as u32));
						stg_u32_o((0u64.wrapping_add((a1 as u64))) as *mut u8, v241, 1, v218, v111);
						v245 = add_r(a4, splat(60u32 as u32));
						stg_u32_o((0u64.wrapping_add((a1 as u64))) as *mut u8, v245, 1, v218, splat(511u32 as u32));
						v249 = add_r(a4, splat(64u32 as u32));
						stg_u32_o((0u64.wrapping_add((a1 as u64))) as *mut u8, v249, 1, v218, splat(4294967295u32 as u32));
						v253 = add_r(a4, splat(68u32 as u32));
						stg_u32_o((0u64.wrapping_add((a1 as u64))) as *mut u8, v253, 1, v218, splat(4294967295u32 as u32));
						v257 = add_r(a4, splat(72u32 as u32));
						stg_u32_o((0u64.wrapping_add((a1 as u64))) as *mut u8, v257, 1, v218, splat(0u32 as u32));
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
											v290 = i5e4f7aa74665caf5(cx, fp.wrapping_add(20480), v285, a0, v72, v73, v110, v110, ((v271 as i64)));
											v292 = ceq_r(v290, splat(4294967295u32 as u32));
											v293 = and_r(v285, v292);
											v294 = bsl_r(v293, splat(8u32 as u32), v272);
											v295 = orr_r(v273, v293);
											v296 = bic_r(v285, v295);
											v297 = any(&v296);
											if v297 {
												'b45: {
													v300 = cat_w(v290, R([vdupq_n_u32(0); 1]));
													v301 = fla((fp as u64).wrapping_add(14080), 4);
													v1537 = (fp as u64).wrapping_add(14080);
													v302 = ifaeb8eb17d9b185c(cx, fp.wrapping_add(20480), v296, splat64(a0 as u64), v72, v300, v1537);
													v304 = 20u32.wrapping_add(4u32.wrapping_mul(v271));
													v305 = 4u32.wrapping_mul(v304);
													v306 = add_r(a4, splat(v305 as u32));
													v308 = add64(splat64(a1 as u64), cat_w(v306, R([vdupq_n_u32(0); 1])));
													{ let i = words1(v306); stj_u32(v296, splat(0u32 as u32), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
													v311 = ceq_r(v302, splat(1u32 as u32));
													v312 = and_r(v296, v311);
													v313 = bic_r(v296, v311);
													v314 = any(&v312);
													if v314 {
														v323 = { let lo: R<1> = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(14080)).wrapping_add(0) as *const u32).add(16 * r)) }]); let hi: R<1> = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(14080)).wrapping_add(128) as *const u32).add(16 * r)) }]); { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = if r < 1 { lo.0[r] } else { hi.0[r - 1] }; r += 1; } R(_o) } };
														v324 = i063c1a788acef3ac(cx, fp.wrapping_add(20480), v312, a1, a4, splat(v304 as u32), v323);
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
													{ let i = words1(v306); stj_u32(v353, v340, |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
													v371 = 4u32.wrapping_mul(v304.wrapping_add(1u32));
													v372 = add_r(a4, splat(v371 as u32));
													{ let i = words1(v372); stj_u32(v353, v341, |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
													v377 = 4u32.wrapping_mul(v304.wrapping_add(2u32));
													v378 = add_r(a4, splat(v377 as u32));
													v380 = add64(splat64(a1 as u64), cat_w(v378, R([vdupq_n_u32(0); 1])));
													v381 = { let lo: R<1> = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(14080)).wrapping_add(0) as *const u32).add(16 * r)) }]); let hi: R<1> = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(14080)).wrapping_add(128) as *const u32).add(16 * r)) }]); { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = if r < 1 { lo.0[r] } else { hi.0[r - 1] }; r += 1; } R(_o) } };
													{ let i = words1(v378); stj_u32(v353, (lo::<1, 2>(v381)), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
													v385 = 4u32.wrapping_mul(v304.wrapping_add(3u32));
													v386 = add_r(a4, splat(v385 as u32));
													v388 = add64(splat64(a1 as u64), cat_w(v386, R([vdupq_n_u32(0); 1])));
													v389 = { let lo: R<1> = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(14080)).wrapping_add(0) as *const u32).add(16 * r)) }]); let hi: R<1> = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(14080)).wrapping_add(128) as *const u32).add(16 * r)) }]); { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = if r < 1 { lo.0[r] } else { hi.0[r - 1] }; r += 1; } R(_o) } };
													{ let i = words1(v386); stj_u32(v353, (lo::<1, 2>(shr64(v389, (32u64 as u32) % 64))), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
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
								stg_u32_o((0u64.wrapping_add((a1 as u64))) as *mut u8, v399, 1, v280, v278);
								v406 = bsl_r(v280, add_r(splat(12u32 as u32), add_r(splat(8u32 as u32), mul_r(splat(4u32 as u32), v111))), splat(12u32 as u32));
								{ let v = splat(1u32 as u32); { let o: R<1> = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(12544)).wrapping_add(0) as *const u32).add(16 * r)) }]); let w: R<1> = bsl_r(v280, v, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(12544)).wrapping_add(0) as *mut u32).add(16 * r), w.0[r]); } } }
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
																		v520 = ifa945e9d78f2e035(cx, fp.wrapping_add(29184), v508, a0, v72, v73, splat(v479 as u32));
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
																			v537 = i2e6a273cad5bd509(cx, fp.wrapping_add(20480), v500, a0, v72, v73, true, (0i64 as i64), (0i64 as i64));
																			v543 = v537;
																			break 'b125;
																		} else {
																			v539 = i4a0c317ed7bcc2bd(cx, fp.wrapping_add(28160), v500, a0, splat(v62 as u32), v481, splat(2u32 as u32));
																			v540 = i4a0c317ed7bcc2bd(cx, fp.wrapping_add(28160), v500, a0, splat(v62 as u32), v481, splat(3u32 as u32));
																			v541 = iaf02776f57d1a3dd(cx, fp.wrapping_add(20480), v500, a0, v72, v73, false, v539, v540);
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
																	v546 = i3fa86bdb2eb42d62(cx, fp.wrapping_add(20480), v534, a0, a1, a4, v416, v72, v73, a5, a7, v479, v528, v75, v109, v74);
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
													v570 = and_r(v567, ceq_r(v486, R([vdupq_n_u32(0); 1])));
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
																v610 = ifa945e9d78f2e035(cx, fp.wrapping_add(29184), v601, a0, v72, v73, v565);
																v611 = bsl_r(v601, v610, v606);
																v614 = v611;
																break 'b133;
															} else {
																v614 = v606;
																break 'b133;
															}
														}
														v615 = i84718c9ac1ae4ed7(cx, fp.wrapping_add(20480), v571, a0, a5, a7, v565, v614);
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
																	'b161: {
																		v633 = (v629 < 64u32);
																		if v633 {
																			v637 = bsl_r(v628, ceq_r(v630, splat(4294967295u32 as u32)), splat(if v633 { u32::MAX } else { 0 }));
																			v640 = v637;
																			break 'b161;
																		} else {
																			v640 = splat(if v633 { u32::MAX } else { 0 });
																			break 'b161;
																		}
																	}
																	v641 = v640;
																	v642 = and_r(v628, v641);
																	v643 = any(&v642);
																	if v643 {
																		'b180: {
																			v645 = add_r(a6, splat(v629 as u32));
																			v648 = ld_u8((0u64.wrapping_add((a5 as u64))) as *const u8, ix_on(v642, v645), 1);
																			v649 = v648;
																			v650 = clt_r(v649, v104);
																			v651 = v650;
																			v652 = and_r(v642, v651);
																			v653 = bic_r(v642, v651);
																			v654 = any(&v652);
																			if v654 {
																				'b186: {
																					v659 = and_r(v596, clt_r(v649, splat(64u32 as u32)));
																					v660 = and_r(v652, v659);
																					v661 = bic_r(v652, v659);
																					v663 = add_r(a7, mul_r(splat(4u32 as u32), v649));
																					v666 = ld_u32(base_on(&v660, 0u64.wrapping_add((a5 as u64))), ix_on(v660, v663), 1);
																					v667 = any(&v661);
																					if v667 {
																						v689 = ifa945e9d78f2e035(cx, fp.wrapping_add(29184), v661, a0, v72, v73, v649);
																						v690 = bsl_r(v661, v689, v666);
																						v693 = v690;
																						break 'b186;
																					} else {
																						v693 = v666;
																						break 'b186;
																					}
																				}
																				v694 = i84718c9ac1ae4ed7(cx, fp.wrapping_add(20480), v652, a0, a5, a7, v649, v693);
																				v670 = v694;
																				break 'b180;
																			} else {
																				v670 = splat64(v43 as u64);
																				break 'b180;
																			}
																		}
																		v671 = bsl_w(v653, splat64(v78 as u64), v670);
																		v676 = and_r(v650, eq64(and_r(shrv64(v415, and_r(lo::<1, 2>(cat_w(v648, R([vdupq_n_u32(0); 1]))), splat(63))), splat64(1u64 as u64)), splat64(0u64 as u64)));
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
										v457 = bsl_w(v432, orr_r(v415, shlv64(splat64(1u64 as u64), and_r(lo::<1, 2>(cat_w(v453, R([vdupq_n_u32(0); 1]))), splat(63)))), v415);
										v458 = cne_r(a7, splat(4294967295u32 as u32));
										v461 = and_r(v458, clt_r(v453, splat(64u32 as u32)));
										v462 = and_r(v432, v461);
										v463 = bic_r(v432, v461);
										v465 = add_r(a7, mul_r(splat(4u32 as u32), v453));
										v468 = ld_u32(base_on(&v462, 0u64.wrapping_add((a5 as u64))), ix_on(v462, v465), 1);
										v469 = any(&v463);
										if v469 {
											v699 = ifa945e9d78f2e035(cx, fp.wrapping_add(29184), v463, a0, v72, v73, v453);
											v700 = bsl_r(v463, v699, v468);
											v703 = v700;
											break 'b70;
										} else {
											v703 = v468;
											break 'b70;
										}
									}
									'b83: {
										v704 = fla((fp as u64).wrapping_add(14080), 4);
										v705 = i4a0c317ed7bcc2bd(cx, fp.wrapping_add(28160), v432, a0, splat(v62 as u32), v703, splat(2u32 as u32));
										{ let v: R<2> = v705; let lo: R<1> = R([{ let r = 0usize; v.0[r] }]); let hi: R<1> = R([{ let r = 0usize; v.0[r + 1] }]); { let o: R<1> = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(14080)).wrapping_add(0) as *const u32).add(16 * r)) }]); let w: R<1> = bsl_r(v432, lo, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(14080)).wrapping_add(0) as *mut u32).add(16 * r), w.0[r]); } } { let o: R<1> = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(14080)).wrapping_add(128) as *const u32).add(16 * r)) }]); let w: R<1> = bsl_r(v432, hi, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(14080)).wrapping_add(128) as *mut u32).add(16 * r), w.0[r]); } } }
										v707 = i4a0c317ed7bcc2bd(cx, fp.wrapping_add(28160), v432, a0, splat(v62 as u32), v703, splat(3u32 as u32));
										v708 = i84718c9ac1ae4ed7(cx, fp.wrapping_add(20480), v432, a0, a5, a7, v453, v703);
										v709 = iffd27dfdf21ad5d6(cx, fp.wrapping_add(20480), v432, a0, a5, a7, v453, v703);
										v710 = ib34b834607e8b86f(cx, fp.wrapping_add(20480), v432, splat64(a0 as u64), v72, v73, a5, a7, v453, v703);
										v712 = eq64(v708, splat64(v84 as u64));
										v713 = and_r(v432, v712);
										v714 = any(&v713);
										if v714 {
											v716 = fla((fp as u64).wrapping_add(15360), 4);
											v1539 = (fp as u64).wrapping_add(15360);
											{ let v = v416; { let o: R<1> = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(15360)).wrapping_add(0) as *const u32).add(16 * r)) }]); let w: R<1> = bsl_r(v713, v, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(15360)).wrapping_add(0) as *mut u32).add(16 * r), w.0[r]); } } }
											v718 = ib2d8db92f9a2f896(cx, fp.wrapping_add(20480), v713, splat64(a0 as u64), splat64(a1 as u64), a4, v416, v72, v73, splat64(a5 as u64), a7, v453, v703, v1538, v1539);
											v720 = cne_r(v718, splat(0u32 as u32));
											v721 = and_r(v713, v720);
											v722 = bsl_r(v721, v718, v418);
											v723 = orr_r(v417, v721);
											v724 = bic_r(v713, v723);
											v725 = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(15360)).wrapping_add(0) as *const u32).add(16 * r)) }]);
											v726 = bsl_r(v724, v725, v416);
											(v729, v730, v731, v732) = (v724, v723, v726, v722);
											break 'b83;
										} else {
											(v729, v730, v731, v732) = (v35, v417, v416, v418);
											break 'b83;
										}
									}
									'b103: {
										v733 = bic_r(v432, v729);
										v734 = bic_r(v733, v730);
										v735 = any(&v734);
										if v735 {
											'b112: {
												if v436 {
													v749 = bsl_r(v734, cne_r(v105, splat(4294967295u32 as u32)), splat(if v436 { u32::MAX } else { 0 }));
													v752 = v749;
													break 'b112;
												} else {
													v752 = splat(if v436 { u32::MAX } else { 0 });
													break 'b112;
												}
											}
											v753 = ceq_r(v105, splat(4294967295u32 as u32));
											v754 = eq64(v708, splat64(v78 as u64));
											v756 = orr_r(v753, v754);
											v757 = bic_r(v734, v756);
											v758 = v752;
											v759 = bic_r(v757, v758);
											v761 = clt_r(v453, v103);
											v762 = bic_r(v759, v761);
											v765 = bsl_r(v757, bsl_r(v759, bsl_r(v762, splat(3u32 as u32), splat(4u32 as u32)), splat(2u32 as u32)), splat(0u32 as u32));
											(v767, v768, v769, v770, v771, v772, v773) = (v734, 0u32, v732, v730, splat(if false { u32::MAX } else { 0 }), splat(if false { u32::MAX } else { 0 }), v420);
											'l124: loop {
												'b136: {
													v774 = any(&v767);
													if v774 {
														v785 = clt_r(splat(v768 as u32), v710);
														v786 = and_r(v767, v785);
														v787 = any(&v786);
														if v787 {
															'b148: {
																v790 = fla((fp as u64).wrapping_add(16640), 4);
																v1540 = (fp as u64).wrapping_add(16640);
																v791 = i8220aacdd0ec9fcb(cx, fp.wrapping_add(20480), v786, splat64(a0 as u64), splat64(a1 as u64), v72, v73, splat64(a5 as u64), a7, v453, v703, splat(v768 as u32), v1540);
																v792 = ceq_r(v791, splat(0u32 as u32));
																v795 = orr_r(v792, ceq_r(v791, splat(254u32 as u32)));
																v796 = and_r(v786, v795);
																v797 = bsl_r(v796, splat(8u32 as u32), v769);
																v798 = orr_r(v770, v796);
																v799 = bic_r(v786, v798);
																v800 = any(&v799);
																if v800 {
																	'b153: {
																		v803 = ceq_r(v791, splat(1u32 as u32));
																		v804 = v803;
																		v805 = and_r(v799, v804);
																		v806 = any(&v805);
																		if v806 {
																			v812 = { let lo: R<1> = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(16640)).wrapping_add(0) as *const u32).add(16 * r)) }]); let hi: R<1> = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(16640)).wrapping_add(128) as *const u32).add(16 * r)) }]); { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = if r < 1 { lo.0[r] } else { hi.0[r - 1] }; r += 1; } R(_o) } };
																			v813 = i063c1a788acef3ac(cx, fp.wrapping_add(20480), v805, a1, a4, v731, v812);
																			v815 = bsl_r(v805, ceq_r(v813, splat(4294967295u32 as u32)), v803);
																			v818 = v815;
																			break 'b153;
																		} else {
																			v818 = v803;
																			break 'b153;
																		}
																	}
																	v819 = v818;
																	v820 = and_r(v799, v819);
																	v821 = bsl_r(v820, splat(if true { u32::MAX } else { 0 }), v771);
																	v823 = ceq_r(v791, splat(6u32 as u32));
																	v824 = and_r(v799, v823);
																	v825 = bsl_r(v824, splat(if true { u32::MAX } else { 0 }), v772);
																	(v809, v810) = (v821, v825);
																	break 'b148;
																} else {
																	(v809, v810) = (v771, v772);
																	break 'b148;
																}
															}
															if v800 {
																v827 = v768.wrapping_add(1u32);
																(v767, v768, v769, v770, v771, v772, v773) = (v799, v827, v797, v798, v809, v810, v791);
																continue 'l124;
															} else {
																(v776, v777, v778, v779, v780) = (v798, v797, v809, v810, v791);
																break 'b136;
															}
														} else {
															(v776, v777, v778, v779, v780) = (v770, v769, v771, v772, v773);
															break 'b136;
														}
													} else {
														(v776, v777, v778, v779, v780) = (v770, v769, v771, v772, v773);
														break 'b136;
													}
												}
												v781 = bic_r(v734, v776);
												v782 = any(&v781);
												if v782 {
													'b156: {
														v830 = v754;
														v831 = bic_r(v781, v830);
														v832 = any(&v831);
														if v832 {
															v835 = i739bcc51bf7f2e50(cx, fp.wrapping_add(20480), v831, a1, v709, v710);
															v836 = bsl_r(v831, v835, splat(4294967295u32 as u32));
															v839 = v836;
															break 'b156;
														} else {
															v839 = splat(4294967295u32 as u32);
															break 'b156;
														}
													}
													'b163: {
														v840 = and_r(v781, v830);
														v841 = any(&v840);
														if v841 {
															(v850, v851, v852) = (v840, 0u32, splat(4294967295u32 as u32));
															'l162: loop {
																'b174: {
																	v853 = any(&v850);
																	if v853 {
																		'b181: {
																			v874 = (v851 < 6u32);
																			if v874 {
																				v878 = bsl_r(v850, ceq_r(v852, splat(4294967295u32 as u32)), splat(if v874 { u32::MAX } else { 0 }));
																				v881 = v878;
																				break 'b181;
																			} else {
																				v881 = splat(if v874 { u32::MAX } else { 0 });
																				break 'b181;
																			}
																		}
																		v882 = v881;
																		v883 = and_r(v850, v882);
																		v884 = any(&v883);
																		if v884 {
																			'b204: {
																				v890 = a1.wrapping_add(((320u32.wrapping_add(4u32.wrapping_mul(7u32.wrapping_add(v851))) as u64)));
																				v891 = (((v890 as u64)) as *const u32).read_unaligned();
																				v893 = (((v891 as i64)) != (0i64 as i64));
																				if v893 {
																					v896 = (((v890 as u64)) as *const u32).read_unaligned();
																					v899 = bsl_r(v883, eq64(splat64(((v896 as i64)) as u64), v709), splat(if v893 { u32::MAX } else { 0 }));
																					v902 = v899;
																					break 'b204;
																				} else {
																					v902 = splat(if v893 { u32::MAX } else { 0 });
																					break 'b204;
																				}
																			}
																			v903 = v902;
																			v904 = and_r(v883, v903);
																			v905 = bsl_r(v904, splat(v851 as u32), v852);
																			v906 = bic_r(v883, v776);
																			v907 = any(&v906);
																			if v907 {
																				v909 = v851.wrapping_add(1u32);
																				(v850, v851, v852) = (v906, v909, v905);
																				continue 'l162;
																			} else {
																				v855 = v905;
																				break 'b174;
																			}
																		} else {
																			v855 = v852;
																			break 'b174;
																		}
																	} else {
																		v855 = v852;
																		break 'b174;
																	}
																}
																v856 = bic_r(v840, v776);
																v858 = ceq_r(v855, splat(4294967295u32 as u32));
																v859 = and_r(v856, v858);
																v860 = bsl_r(v859, splat(7u32 as u32), v777);
																v861 = orr_r(v776, v859);
																v862 = bic_r(v856, v729);
																v863 = bic_r(v862, v861);
																v865 = orr_r(v778, v779);
																v866 = and_r(v863, v865);
																v867 = bsl_r(v866, splat(5u32 as u32), v860);
																v868 = orr_r(v861, v866);
																v869 = bic_r(v863, v729);
																v870 = bic_r(v869, v868);
																v871 = bsl_r(v870, splat(5u32 as u32), v419);
																v872 = bsl_r(v870, v855, v780);
																(v845, v846, v847, v848) = (v867, v868, v871, v872);
																break 'b163;
															}
														} else {
															(v845, v846, v847, v848) = (v777, v776, v419, v780);
															break 'b163;
														}
													}
													'b177: {
														if v832 {
															v913 = eq64(v708, splat64(v81 as u64));
															v914 = and_r(v831, v913);
															v915 = bic_r(v831, v913);
															v918 = and_r(ceq_r(v752, R([vdupq_n_u32(0); 1])), v778);
															v919 = and_r(v914, v918);
															v920 = bsl_r(v919, splat(4u32 as u32), v845);
															v921 = orr_r(v846, v919);
															v922 = bic_r(v914, v729);
															v923 = bic_r(v922, v921);
															v924 = bic_r(v923, v758);
															v926 = bsl_r(v923, bsl_r(v924, splat(4u32 as u32), splat(1u32 as u32)), v847);
															v928 = ceq_r(v839, splat(4294967295u32 as u32));
															v929 = bic_r(v923, v928);
															v931 = bsl_r(v923, bsl_r(v929, v839, splat(255u32 as u32)), v848);
															v932 = bsl_r(v923, splat(1u32 as u32), splat(0u32 as u32));
															v933 = any(&v915);
															if v933 {
																'b193: {
																	v945 = and_r(v779, v106);
																	v948 = orr_r(v778, and_r(v945, ceq_r(v109, R([vdupq_n_u32(0); 1]))));
																	v949 = v948;
																	v950 = bic_r(v915, v949);
																	v951 = any(&v950);
																	if v951 {
																		'b200: {
																			v954 = v106;
																			v955 = and_r(v950, v954);
																			v956 = any(&v955);
																			if v956 {
																				'b205: {
																					v973 = eq64(v709, v74);
																					v974 = v973;
																					v975 = bic_r(v955, v974);
																					v976 = any(&v975);
																					if v976 {
																						v982 = i0245fce1c50dc7aa(cx, fp.wrapping_add(20480), v975, a0, a5, a7, v453, v709);
																						v983 = bsl_r(v975, v982, v973);
																						v986 = v983;
																						break 'b205;
																					} else {
																						v986 = v973;
																						break 'b205;
																					}
																				}
																				v987 = bsl_r(v955, v986, v106);
																				v979 = v987;
																				break 'b200;
																			} else {
																				v979 = v106;
																				break 'b200;
																			}
																		}
																		v980 = bsl_r(v950, v979, v948);
																		v959 = v980;
																		break 'b193;
																	} else {
																		v959 = v948;
																		break 'b193;
																	}
																}
																v962 = orr_r(v752, and_r(v959, v421));
																v963 = bic_r(v915, v962);
																v964 = v959;
																v965 = bic_r(v963, v964);
																v968 = bsl_r(v915, bsl_r(v963, bsl_r(v965, splat(3u32 as u32), splat(2u32 as u32)), splat(1u32 as u32)), v926);
																v969 = bic_r(v915, v928);
																v971 = bsl_r(v915, bsl_r(v969, v839, splat(255u32 as u32)), v931);
																(v936, v937, v938, v939, v940) = (v921, v968, v971, v932, v920);
																break 'b177;
															} else {
																(v936, v937, v938, v939, v940) = (v921, v926, v931, v932, v920);
																break 'b177;
															}
														} else {
															(v936, v937, v938, v939, v940) = (v846, v847, v848, splat(0u32 as u32), v845);
															break 'b177;
														}
													}
													v941 = bic_r(v781, v729);
													v942 = bic_r(v941, v936);
													v943 = any(&v942);
													if v943 {
														'b203: {
															v989 = ceq_r(v937, splat(1u32 as u32));
															v992 = orr_r(v989, ceq_r(v937, splat(2u32 as u32)));
															v993 = and_r(v942, v992);
															v994 = any(&v993);
															if v994 {
																'b206: {
																	v998 = ceq_r(v839, splat(4294967295u32 as u32));
																	v999 = bic_r(v993, v998);
																	v1000 = any(&v999);
																	if v1000 {
																		v1056 = ceq_r(v839, splat(2u32 as u32));
																		v1057 = bic_r(v999, v1056);
																		v1059 = ceq_r(v839, splat(3u32 as u32));
																		v1060 = bic_r(v1057, v1059);
																		v1062 = ceq_r(v839, splat(6u32 as u32));
																		v1063 = bic_r(v1060, v1062);
																		v1067 = bsl_r(v999, bsl_r(v1057, bsl_r(v1060, bsl_r(v1063, splat(1u32 as u32), splat(4294967295u32 as u32)), splat(2u32 as u32)), splat(3u32 as u32)), splat(4294967295u32 as u32));
																		v1070 = v1067;
																		break 'b206;
																	} else {
																		v1070 = splat(4294967295u32 as u32);
																		break 'b206;
																	}
																}
																'b216: {
																	v1072 = cne_r(v1070, splat(4294967295u32 as u32));
																	v1073 = and_r(v993, v1072);
																	v1074 = any(&v1073);
																	if v1074 {
																		v1076 = fla((fp as u64).wrapping_add(18432), 4);
																		v1541 = (fp as u64).wrapping_add(18432);
																		v1077 = i8220aacdd0ec9fcb(cx, fp.wrapping_add(20480), v1073, splat64(a0 as u64), splat64(a1 as u64), v72, v73, splat64(a5 as u64), a7, v453, v703, v1070, v1541);
																		v1079 = ceq_r(v1077, splat(1u32 as u32));
																		v1080 = and_r(v1073, v1079);
																		v1081 = any(&v1080);
																		if v1081 {
																			v1091 = { let lo: R<1> = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(18432)).wrapping_add(0) as *const u32).add(16 * r)) }]); let hi: R<1> = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(18432)).wrapping_add(128) as *const u32).add(16 * r)) }]); { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = if r < 1 { lo.0[r] } else { hi.0[r - 1] }; r += 1; } R(_o) } };
																			v1092 = i063c1a788acef3ac(cx, fp.wrapping_add(20480), v1080, a1, a4, v731, v1091);
																			v1094 = cne_r(v1092, splat(4294967295u32 as u32));
																			v1095 = and_r(v1080, v1094);
																			v1096 = any(&v1095);
																			if v1096 {
																				'b232: {
																					v1101 = add_r(a4, mul_r(splat(4u32 as u32), add_r(v1092, splat(1u32 as u32))));
																					v1104 = ld_u32((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v1095, v1101), 1);
																					v1106 = and_r(R([{ let r = 0usize; vshlq_u32(v1104.0[r], vdupq_n_s32(-(((8u32 as u32) % 32) as i32))) }]), splat(255u32 as u32));
																					v1107 = clt_r(v1106, splat(6u32 as u32));
																					v1108 = v1107;
																					v1109 = and_r(v1095, v1108);
																					v1110 = any(&v1109);
																					if v1110 {
																						v1114 = and_r(R([{ let r = 0usize; vshlq_u32(v1104.0[r], vdupq_n_s32(-(((16u32 as u32) % 32) as i32))) }]), splat(255u32 as u32));
																						v1116 = ceq_r(v1106, splat(2u32 as u32));
																						v1117 = bic_r(v1109, v1116);
																						v1119 = ceq_r(v1106, splat(3u32 as u32));
																						v1120 = bic_r(v1117, v1119);
																						v1122 = ceq_r(v1106, splat(6u32 as u32));
																						v1123 = bic_r(v1120, v1122);
																						v1128 = bsl_r(v1109, ceq_r(v1114, bsl_r(v1117, bsl_r(v1120, bsl_r(v1123, splat(1u32 as u32), splat(4294967295u32 as u32)), splat(2u32 as u32)), splat(3u32 as u32))), v1107);
																						v1131 = v1128;
																						break 'b232;
																					} else {
																						v1131 = v1107;
																						break 'b232;
																					}
																				}
																				v1132 = v1131;
																				v1133 = and_r(v1095, v1132);
																				v1134 = bsl_r(v1133, v1104, splat(4294967295u32 as u32));
																				v1084 = v1134;
																				break 'b216;
																			} else {
																				v1084 = splat(4294967295u32 as u32);
																				break 'b216;
																			}
																		} else {
																			v1084 = splat(4294967295u32 as u32);
																			break 'b216;
																		}
																	} else {
																		v1084 = splat(4294967295u32 as u32);
																		break 'b216;
																	}
																}
																'b228: {
																	v1086 = cne_r(v1084, splat(4294967295u32 as u32));
																	v1087 = and_r(v993, v1086);
																	v1088 = bic_r(v993, v1086);
																	v1089 = any(&v1087);
																	if v1089 {
																		v1137 = bsl_r(v1087, and_r(v1084, splat(255u32 as u32)), splat(255u32 as u32));
																		v1140 = v1137;
																		break 'b228;
																	} else {
																		v1140 = splat(255u32 as u32);
																		break 'b228;
																	}
																}
																v1145 = orr_r(ceq_r(and_r(v75, ceq_r(v839, splat(6u32 as u32))), R([vdupq_n_u32(0); 1])), v752);
																v1146 = and_r(v1088, v1145);
																v1147 = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(12544)).wrapping_add(0) as *const u32).add(16 * r)) }]);
																v1148 = bsl_r(v1146, v1147, splat(4294967295u32 as u32));
																v1149 = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(12544)).wrapping_add(0) as *const u32).add(16 * r)) }]);
																v1150 = bsl_r(v1146, v1149, v1140);
																v1151 = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(12544)).wrapping_add(0) as *const u32).add(16 * r)) }]);
																{ let v = add_r(v1151, splat(1u32 as u32)); { let o: R<1> = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(12544)).wrapping_add(0) as *const u32).add(16 * r)) }]); let w: R<1> = bsl_r(v1146, v, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(12544)).wrapping_add(0) as *mut u32).add(16 * r), w.0[r]); } } }
																(v1003, v1004) = (v1148, v1150);
																break 'b203;
															} else {
																(v1003, v1004) = (splat(4294967295u32 as u32), splat(255u32 as u32));
																break 'b203;
															}
														}
														v1006 = add_r(a4, mul_r(splat(4u32 as u32), v731));
														{ let i = words1(v1006); stj_u32(v942, v937, |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
														v1012 = add_r(a4, mul_r(splat(4u32 as u32), add_r(v731, splat(1u32 as u32))));
														v1014 = add64(splat64(a1 as u64), cat_w(v1012, R([vdupq_n_u32(0); 1])));
														{ let i = words1(v1012); stj_u32(v942, (lo::<1, 2>(v709)), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
														v1019 = add_r(a4, mul_r(splat(4u32 as u32), add_r(v731, splat(2u32 as u32))));
														{ let i = words1(v1019); stj_u32(v942, v710, |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
														v1025 = add_r(a4, mul_r(splat(4u32 as u32), add_r(v731, splat(3u32 as u32))));
														v1027 = add64(splat64(a1 as u64), cat_w(v1025, R([vdupq_n_u32(0); 1])));
														v1029 = orr_r(v938, R([{ let r = 0usize; vshlq_u32(v765.0[r], vdupq_n_s32((((8u32 as u32) % 32) as i32))) }]));
														{ let i = words1(v1025); stj_u32(v942, orr_r(v1029, R([{ let r = 0usize; vshlq_u32(v939.0[r], vdupq_n_s32((((16u32 as u32) % 32) as i32))) }])), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
														v1035 = add_r(a4, mul_r(splat(4u32 as u32), add_r(v731, splat(4u32 as u32))));
														v1037 = add64(splat64(a1 as u64), cat_w(v1035, R([vdupq_n_u32(0); 1])));
														v1038 = { let lo: R<1> = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(14080)).wrapping_add(0) as *const u32).add(16 * r)) }]); let hi: R<1> = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(14080)).wrapping_add(128) as *const u32).add(16 * r)) }]); { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = if r < 1 { lo.0[r] } else { hi.0[r - 1] }; r += 1; } R(_o) } };
														{ let i = words1(v1035); stj_u32(v942, (lo::<1, 2>(v1038)), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
														v1043 = add_r(a4, mul_r(splat(4u32 as u32), add_r(v731, splat(5u32 as u32))));
														v1045 = add64(splat64(a1 as u64), cat_w(v1043, R([vdupq_n_u32(0); 1])));
														{ let i = words1(v1043); stj_u32(v942, (lo::<1, 2>(v707)), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
														v1050 = add_r(a4, mul_r(splat(4u32 as u32), add_r(v731, splat(6u32 as u32))));
														{ let i = words1(v1050); stj_u32(v942, v1003, |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
														(v1155, v1156, v1157) = (v942, 0u32, splat(0u32 as u32));
														'l207: loop {
															'b219: {
																v1158 = any(&v1155);
																if v1158 {
																	v1177 = clt_r(splat(v1156 as u32), v710);
																	v1178 = and_r(v1155, v1177);
																	v1179 = any(&v1178);
																	if v1179 {
																		'b231: {
																			v1182 = fla((fp as u64).wrapping_add(18432), 4);
																			v1542 = (fp as u64).wrapping_add(18432);
																			v1183 = i8220aacdd0ec9fcb(cx, fp.wrapping_add(20480), v1178, splat64(a0 as u64), splat64(a1 as u64), v72, v73, splat64(a5 as u64), a7, v453, v703, splat(v1156 as u32), v1542);
																			v1184 = add_r(v731, splat(8u32 as u32));
																			v1186 = add_r(v1184, splat(4u32.wrapping_mul(v1156) as u32));
																			v1188 = add_r(a4, mul_r(splat(4u32 as u32), v1186));
																			v1190 = add64(splat64(a1 as u64), cat_w(v1188, R([vdupq_n_u32(0); 1])));
																			{ let i = words1(v1188); stj_u32(v1178, splat(0u32 as u32), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																			v1193 = ceq_r(v1183, splat(1u32 as u32));
																			v1194 = and_r(v1178, v1193);
																			v1195 = any(&v1194);
																			if v1195 {
																				v1198 = { let lo: R<1> = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(18432)).wrapping_add(0) as *const u32).add(16 * r)) }]); let hi: R<1> = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(18432)).wrapping_add(128) as *const u32).add(16 * r)) }]); { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = if r < 1 { lo.0[r] } else { hi.0[r - 1] }; r += 1; } R(_o) } };
																				v1199 = i063c1a788acef3ac(cx, fp.wrapping_add(20480), v1194, a1, a4, v1186, v1198);
																				v1200 = cne_r(v1199, splat(4294967295u32 as u32));
																				v1203 = and_r(v1200, cge_r(v1199, v731));
																				v1204 = and_r(v1194, v1203);
																				v1205 = bic_r(v1194, v1203);
																				v1206 = bsl_r(v1204, splat(3u32 as u32), v1183);
																				v1209 = add_r(a4, mul_r(splat(4u32 as u32), add_r(v1199, splat(1u32 as u32))));
																				v1211 = add64(splat64(a1 as u64), cat_w(v1209, R([vdupq_n_u32(0); 1])));
																				v1212 = ld_u32(base_on(&v1204, 0u64.wrapping_add((a1 as u64))), ix_on(v1204, v1209), 1);
																				v1213 = bsl_r(v1204, v1212, splat(0u32 as u32));
																				v1214 = any(&v1205);
																				if v1214 {
																					v1257 = v1200;
																					v1258 = and_r(v1205, v1257);
																					v1259 = bic_r(v1205, v1257);
																					v1260 = bsl_r(v1258, splat(2u32 as u32), v1206);
																					v1261 = ld_u32(base_on(&v1258, 0u64.wrapping_add((a1 as u64))), ix_on(v1258, v1209), 1);
																					v1262 = bsl_r(v1258, v1261, v1213);
																					v1263 = any(&v1259);
																					if v1263 {
																						'b239: {
																							v1267 = and_r(v75, cne_r(v839, splat(4294967295u32 as u32)));
																							v1270 = and_r(v1267, splat(if ((v1156 == 0u32)) { u32::MAX } else { 0 }));
																							v1271 = and_r(v1259, v1270);
																							v1272 = bic_r(v1259, v1270);
																							v1273 = any(&v1271);
																							if v1273 {
																								v1276 = bsl_r(v1271, splat(65535u32 as u32), v1262);
																								v1279 = v1276;
																								break 'b239;
																							} else {
																								v1279 = v1262;
																								break 'b239;
																							}
																						}
																						v1280 = any(&v1272);
																						if v1280 {
																							v1283 = ceq_r(v839, splat(4294967295u32 as u32));
																							v1284 = bic_r(v1272, v1283);
																							v1287 = orr_r(v1004, R([{ let r = 0usize; vshlq_u32(bsl_r(v1284, v839, splat(254u32 as u32)).0[r], vdupq_n_s32((((8u32 as u32) % 32) as i32))) }]));
																							v1290 = bsl_r(v1272, orr_r(v1287, splat(v1156.wrapping_shl(16u32 as u32) as u32)), v1279);
																							(v1217, v1218) = (v1260, v1290);
																							break 'b231;
																						} else {
																							(v1217, v1218) = (v1260, v1279);
																							break 'b231;
																						}
																					} else {
																						(v1217, v1218) = (v1260, v1262);
																						break 'b231;
																					}
																				} else {
																					(v1217, v1218) = (v1206, v1213);
																					break 'b231;
																				}
																			} else {
																				(v1217, v1218) = (v1183, splat(0u32 as u32));
																				break 'b231;
																			}
																		}
																		v1219 = ceq_r(v1217, splat(2u32 as u32));
																		v1221 = orr_r(v1219, ceq_r(v1217, splat(4u32 as u32)));
																		v1224 = orr_r(v1221, ceq_r(v1217, splat(5u32 as u32)));
																		v1225 = and_r(v1178, v1224);
																		v1228 = bsl_r(v1225, orr_r(v1157, splat(1u32.wrapping_shl(v1156 as u32) as u32)), v1157);
																		{ let i = words1(v1188); stj_u32(v1178, v1217, |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																		v1232 = add_r(a4, mul_r(splat(4u32 as u32), add_r(v1186, splat(1u32 as u32))));
																		{ let i = words1(v1232); stj_u32(v1178, v1218, |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																		v1238 = add_r(a4, mul_r(splat(4u32 as u32), add_r(v1186, splat(2u32 as u32))));
																		v1240 = add64(splat64(a1 as u64), cat_w(v1238, R([vdupq_n_u32(0); 1])));
																		v1241 = { let lo: R<1> = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(18432)).wrapping_add(0) as *const u32).add(16 * r)) }]); let hi: R<1> = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(18432)).wrapping_add(128) as *const u32).add(16 * r)) }]); { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = if r < 1 { lo.0[r] } else { hi.0[r - 1] }; r += 1; } R(_o) } };
																		{ let i = words1(v1238); stj_u32(v1178, (lo::<1, 2>(v1241)), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																		v1246 = add_r(a4, mul_r(splat(4u32 as u32), add_r(v1186, splat(3u32 as u32))));
																		v1248 = add64(splat64(a1 as u64), cat_w(v1246, R([vdupq_n_u32(0); 1])));
																		v1249 = { let lo: R<1> = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(18432)).wrapping_add(0) as *const u32).add(16 * r)) }]); let hi: R<1> = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(18432)).wrapping_add(128) as *const u32).add(16 * r)) }]); { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = if r < 1 { lo.0[r] } else { hi.0[r - 1] }; r += 1; } R(_o) } };
																		{ let i = words1(v1246); stj_u32(v1178, (lo::<1, 2>(shr64(v1249, (32u64 as u32) % 64))), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																		v1254 = bic_r(v1178, v936);
																		v1255 = any(&v1254);
																		if v1255 {
																			v1293 = v1156.wrapping_add(1u32);
																			(v1155, v1156, v1157) = (v1254, v1293, v1228);
																			continue 'l207;
																		} else {
																			v1160 = v1228;
																			break 'b219;
																		}
																	} else {
																		v1160 = v1157;
																		break 'b219;
																	}
																} else {
																	v1160 = v1157;
																	break 'b219;
																}
															}
															v1163 = add_r(a4, mul_r(splat(4u32 as u32), add_r(v731, splat(7u32 as u32))));
															{ let i = words1(v1163); stj_u32(v942, v1160, |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
															v1170 = bsl_r(v942, add_r(v731, add_r(splat(8u32 as u32), mul_r(splat(4u32 as u32), v710))), v731);
															v1172 = ne64(v708, splat64(v78 as u64));
															v1173 = and_r(v942, v1172);
															v1174 = bsl_r(v1173, splat(if false { u32::MAX } else { 0 }), v421);
															(v739, v740, v741, v742, v743, v744) = (v936, v1170, v940, v937, v938, v1174);
															break 'b103;
														}
													} else {
														(v739, v740, v741, v742, v743, v744) = (v936, v731, v940, v937, v938, v421);
														break 'b103;
													}
												} else {
													(v739, v740, v741, v742, v743, v744) = (v776, v731, v777, v419, v780, v421);
													break 'b103;
												}
											}
										} else {
											(v739, v740, v741, v742, v743, v744) = (v730, v731, v732, v419, v420, v421);
											break 'b103;
										}
									}
									v745 = bic_r(v432, v739);
									v746 = any(&v745);
									if v746 {
										v1296 = v414.wrapping_add(1u32);
										(v413, v414, v415, v416, v417, v418, v419, v420, v421) = (v745, v1296, v457, v740, v739, v741, v742, v743, v744);
										continue 'l30;
									} else {
										(v424, v425, v426) = (v739, v740, v741);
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
								v1299 = and_r(v427, v185);
								v1300 = any(&v1299);
								if v1300 {
									v1304 = add_r(a4, mul_r(splat(4u32 as u32), v425));
									stg_u32_o((0u64.wrapping_add((a1 as u64))) as *mut u8, v1304, 1, v1299, splat(8u32 as u32));
									v1310 = add_r(a4, mul_r(splat(4u32 as u32), add_r(v425, splat(1u32 as u32))));
									stg_u32_o((0u64.wrapping_add((a1 as u64))) as *mut u8, v1310, 1, v1299, v125);
									v1316 = add_r(a4, mul_r(splat(4u32 as u32), add_r(v425, splat(2u32 as u32))));
									stg_u32_o((0u64.wrapping_add((a1 as u64))) as *mut u8, v1316, 1, v1299, splat(0u32 as u32));
									v1322 = add_r(a4, mul_r(splat(4u32 as u32), add_r(v425, splat(3u32 as u32))));
									stg_u32_o((0u64.wrapping_add((a1 as u64))) as *mut u8, v1322, 1, v1299, splat(255u32 as u32));
									v1328 = add_r(a4, mul_r(splat(4u32 as u32), add_r(v425, splat(4u32 as u32))));
									stg_u32_o((0u64.wrapping_add((a1 as u64))) as *mut u8, v1328, 1, v1299, splat(4294967295u32 as u32));
									v1334 = add_r(a4, mul_r(splat(4u32 as u32), add_r(v425, splat(5u32 as u32))));
									stg_u32_o((0u64.wrapping_add((a1 as u64))) as *mut u8, v1334, 1, v1299, splat(4294967295u32 as u32));
									v1340 = add_r(a4, mul_r(splat(4u32 as u32), add_r(v425, splat(6u32 as u32))));
									stg_u32_o((0u64.wrapping_add((a1 as u64))) as *mut u8, v1340, 1, v1299, splat(4294967295u32 as u32));
									v1346 = add_r(a4, mul_r(splat(4u32 as u32), add_r(v425, splat(7u32 as u32))));
									stg_u32_o((0u64.wrapping_add((a1 as u64))) as *mut u8, v1346, 1, v1299, splat(0u32 as u32));
									v1350 = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(12544)).wrapping_add(0) as *const u32).add(16 * r)) }]);
									{ let i = words1(v197); stj_u32(v1299, v1350, |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
									v1352 = bsl_r(v1299, splat(0u32 as u32), v426);
									v1353 = orr_r(v424, v1299);
									(v1356, v1357) = (v1353, v1352);
									break 'b59;
								} else {
									(v1356, v1357) = (v424, v426);
									break 'b59;
								}
							}
							v1358 = bic_r(v427, v1356);
							v1359 = any(&v1358);
							if v1359 {
								v1362 = add_r(a4, mul_r(splat(4u32 as u32), v425));
								stg_u32_o((0u64.wrapping_add((a1 as u64))) as *mut u8, v1362, 1, v1358, splat(6u32 as u32));
								v1368 = add_r(a4, mul_r(splat(4u32 as u32), add_r(v425, splat(1u32 as u32))));
								stg_u32_o((0u64.wrapping_add((a1 as u64))) as *mut u8, v1368, 1, v1358, v125);
								v1374 = add_r(a4, mul_r(splat(4u32 as u32), add_r(v425, splat(2u32 as u32))));
								stg_u32_o((0u64.wrapping_add((a1 as u64))) as *mut u8, v1374, 1, v1358, v111);
								v1380 = add_r(a4, mul_r(splat(4u32 as u32), add_r(v425, splat(3u32 as u32))));
								stg_u32_o((0u64.wrapping_add((a1 as u64))) as *mut u8, v1380, 1, v1358, splat(255u32 as u32));
								v1386 = add_r(a4, mul_r(splat(4u32 as u32), add_r(v425, splat(4u32 as u32))));
								stg_u32_o((0u64.wrapping_add((a1 as u64))) as *mut u8, v1386, 1, v1358, splat(4294967295u32 as u32));
								v1392 = add_r(a4, mul_r(splat(4u32 as u32), add_r(v425, splat(5u32 as u32))));
								stg_u32_o((0u64.wrapping_add((a1 as u64))) as *mut u8, v1392, 1, v1358, splat(4294967295u32 as u32));
								v1398 = add_r(a4, mul_r(splat(4u32 as u32), add_r(v425, splat(6u32 as u32))));
								stg_u32_o((0u64.wrapping_add((a1 as u64))) as *mut u8, v1398, 1, v1358, splat(4294967295u32 as u32));
								(v1404, v1405, v1406, v1407, v1408) = (v1358, 0u32, v1357, v1356, splat(0u32 as u32));
								'l68: loop {
									'b79: {
										v1409 = any(&v1404);
										if v1409 {
											v1418 = clt_r(splat(v1405 as u32), v111);
											v1419 = and_r(v1404, v1418);
											v1420 = any(&v1419);
											if v1420 {
												'b95: {
													v1424 = i5e4f7aa74665caf5(cx, fp.wrapping_add(20480), v1419, a0, v72, v73, v110, v110, ((v1405 as i64)));
													v1426 = ceq_r(v1424, splat(4294967295u32 as u32));
													v1427 = and_r(v1419, v1426);
													v1428 = bsl_r(v1427, splat(8u32 as u32), v1406);
													v1429 = orr_r(v1407, v1427);
													v1430 = bic_r(v1419, v1429);
													v1431 = any(&v1430);
													if v1431 {
														'b104: {
															v1434 = cat_w(v1424, R([vdupq_n_u32(0); 1]));
															v1435 = fla((fp as u64).wrapping_add(14080), 4);
															v1543 = (fp as u64).wrapping_add(14080);
															v1436 = ifaeb8eb17d9b185c(cx, fp.wrapping_add(20480), v1430, splat64(a0 as u64), v72, v1434, v1543);
															v1437 = add_r(v425, splat(8u32 as u32));
															v1439 = add_r(v1437, splat(4u32.wrapping_mul(v1405) as u32));
															v1441 = ceq_r(v1436, splat(1u32 as u32));
															v1442 = and_r(v1430, v1441);
															v1443 = bic_r(v1430, v1441);
															v1444 = any(&v1442);
															if v1444 {
																v1453 = { let lo: R<1> = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(14080)).wrapping_add(0) as *const u32).add(16 * r)) }]); let hi: R<1> = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(14080)).wrapping_add(128) as *const u32).add(16 * r)) }]); { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = if r < 1 { lo.0[r] } else { hi.0[r - 1] }; r += 1; } R(_o) } };
																v1454 = i063c1a788acef3ac(cx, fp.wrapping_add(20480), v1442, a1, a4, v425, v1453);
																v1456 = ceq_r(v1454, splat(4294967295u32 as u32));
																v1457 = and_r(v1442, v1456);
																v1458 = bsl_r(v1457, splat(6u32 as u32), v1428);
																v1459 = orr_r(v1429, v1457);
																v1460 = bic_r(v1442, v1459);
																v1461 = bsl_r(v1460, splat(2u32 as u32), v1436);
																v1464 = add_r(a4, mul_r(splat(4u32 as u32), add_r(v1454, splat(1u32 as u32))));
																v1467 = ld_u32(base_on(&v1460, 0u64.wrapping_add((a1 as u64))), ix_on(v1460, v1464), 1);
																v1468 = bsl_r(v1460, v1467, splat(0u32 as u32));
																(v1471, v1472, v1473, v1474) = (v1461, v1458, v1459, v1468);
																break 'b104;
															} else {
																(v1471, v1472, v1473, v1474) = (v1436, v1428, v1429, splat(0u32 as u32));
																break 'b104;
															}
														}
														v1476 = ceq_r(v1471, splat(6u32 as u32));
														v1477 = and_r(v1443, v1476);
														v1478 = bic_r(v1443, v1476);
														v1479 = bsl_r(v1477, splat(6u32 as u32), v1472);
														v1480 = orr_r(v1473, v1477);
														v1482 = ceq_r(v1471, splat(0u32 as u32));
														v1483 = and_r(v1478, v1482);
														v1484 = bsl_r(v1483, splat(8u32 as u32), v1479);
														v1485 = orr_r(v1480, v1483);
														v1486 = bic_r(v1430, v1485);
														v1487 = any(&v1486);
														if v1487 {
															v1491 = bsl_r(v1486, orr_r(v1408, splat(1u32.wrapping_shl(v1405 as u32) as u32)), v1408);
															v1493 = add_r(a4, mul_r(splat(4u32 as u32), v1439));
															{ let i = words1(v1493); stj_u32(v1486, v1471, |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
															v1499 = add_r(a4, mul_r(splat(4u32 as u32), add_r(v1439, splat(1u32 as u32))));
															{ let i = words1(v1499); stj_u32(v1486, v1474, |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
															v1505 = add_r(a4, mul_r(splat(4u32 as u32), add_r(v1439, splat(2u32 as u32))));
															v1507 = add64(splat64(a1 as u64), cat_w(v1505, R([vdupq_n_u32(0); 1])));
															v1508 = { let lo: R<1> = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(14080)).wrapping_add(0) as *const u32).add(16 * r)) }]); let hi: R<1> = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(14080)).wrapping_add(128) as *const u32).add(16 * r)) }]); { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = if r < 1 { lo.0[r] } else { hi.0[r - 1] }; r += 1; } R(_o) } };
															{ let i = words1(v1505); stj_u32(v1486, (lo::<1, 2>(v1508)), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
															v1513 = add_r(a4, mul_r(splat(4u32 as u32), add_r(v1439, splat(3u32 as u32))));
															v1515 = add64(splat64(a1 as u64), cat_w(v1513, R([vdupq_n_u32(0); 1])));
															v1516 = { let lo: R<1> = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(14080)).wrapping_add(0) as *const u32).add(16 * r)) }]); let hi: R<1> = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(14080)).wrapping_add(128) as *const u32).add(16 * r)) }]); { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = if r < 1 { lo.0[r] } else { hi.0[r - 1] }; r += 1; } R(_o) } };
															{ let i = words1(v1513); stj_u32(v1486, (lo::<1, 2>(shr64(v1516, (32u64 as u32) % 64))), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
															(v1447, v1448, v1449) = (v1485, v1484, v1491);
															break 'b95;
														} else {
															(v1447, v1448, v1449) = (v1485, v1484, v1408);
															break 'b95;
														}
													} else {
														(v1447, v1448, v1449) = (v1429, v1428, v1408);
														break 'b95;
													}
												}
												v1450 = bic_r(v1419, v1447);
												v1451 = any(&v1450);
												if v1451 {
													v1523 = v1405.wrapping_add(1u32);
													(v1404, v1405, v1406, v1407, v1408) = (v1450, v1523, v1448, v1447, v1449);
													continue 'l68;
												} else {
													(v1411, v1412, v1413) = (v1447, v1449, v1448);
													break 'b79;
												}
											} else {
												(v1411, v1412, v1413) = (v1407, v1408, v1406);
												break 'b79;
											}
										} else {
											(v1411, v1412, v1413) = (v1407, v1408, v1406);
											break 'b79;
										}
									}
									v1414 = bic_r(v1358, v1411);
									v1415 = any(&v1414);
									if v1415 {
										v1528 = add_r(a4, mul_r(splat(4u32 as u32), add_r(v425, splat(7u32 as u32))));
										stg_u32_o((0u64.wrapping_add((a1 as u64))) as *mut u8, v1528, 1, v1414, v1412);
										v1532 = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(12544)).wrapping_add(0) as *const u32).add(16 * r)) }]);
										{ let i = words1(v197); stj_u32(v1414, v1532, |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
										v1534 = bsl_r(v1414, splat(0u32 as u32), v1413);
										v90 = v1534;
										break 'b4;
									} else {
										v90 = v1413;
										break 'b4;
									}
								}
							} else {
								v90 = v1357;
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

/// `probe_cmp`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ia20d109f5ed89651(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: u64, a2: R<1>, a3: u32) -> R<1> {
	let mut v1: R<1>;
	let mut v7: R<1>;
	let mut v12: i32;
	let mut v17: R<1>;
	let mut v18: u32;
	let mut v19: R<1>;
	let mut v20: R<1>;
	let mut v42: R<1>;
	let mut v43: R<1>;
	let mut v22: u64;
	let mut v28: R<2>;
	let mut v29: i64;
	let mut v31: R<1>;
	let mut v32: R<1>;
	let mut v34: R<1>;
	let mut v35: R<1>;
	let mut v37: R<1>;
	let mut v38: R<1>;
	let mut v39: R<1>;
	let mut v40: bool;
	let mut v44: R<1>;
	let mut v49: u32;
	'b4: {
		v1 = k;
		v7 = R([vdupq_n_u32(0); 1]);
		v12 = 0i32;
		if ((0u32 < a3)) {
			(v17, v18, v19, v20) = (v1, 0u32, splat(v12 as u32), v7);
			'l3: loop {
				v22 = (((base_on(&v17, (a0.wrapping_add(280u64) as u64)) as u64)) as *const u64).read_unaligned();
				v28 = i5db299ae1026003b(cx, fp.wrapping_add(4608), v17, a1, a2, ((((v22.wrapping_shr(((4u32.wrapping_mul(v18) as u64)) as u32) as u32)) & 15u32)));
				v29 = ifb0ebf1c9554a379(cx, fp.wrapping_add(4608), v17, a0, v18);
				v31 = ne64(v28, splat64(v29 as u64));
				v32 = and_r(v17, v31);
				v34 = lt64s(v28, splat64(v29 as u64));
				v35 = bic_r(v32, v34);
				v37 = bsl_r(v32, bsl_r(v35, splat((1i64 as i32) as u32), splat((-1i64 as i32) as u32)), v19);
				v38 = orr_r(v20, v32);
				v39 = bic_r(v17, v38);
				v40 = any(&v39);
				if v40 {
					v49 = v18.wrapping_add(1u32);
					if v40 {
						if ((v49 < a3)) {
							(v17, v18, v19, v20) = (v39, v49, v37, v38);
							continue 'l3;
						} else {
							(v42, v43) = (v38, v37);
							break 'b4;
						}
					} else {
						(v42, v43) = (v38, v37);
						break 'b4;
					}
				} else {
					(v42, v43) = (v38, v37);
					break 'b4;
				}
			}
		} else {
			(v42, v43) = (v7, splat(v12 as u32));
			break 'b4;
		}
	}
	v44 = bic_r(v1, v42);
	return bsl_r(v44, splat((0i64 as i32) as u32), v43);
}

/// `cache_is_key`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ia22c1fe3bc81bb05(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: u32, a2: u32, a3: u32, a4: u64) -> bool {
	let mut v3: R<1>;
	let mut v10: R<1>;
	let mut v15: bool;
	let mut v17: u64;
	let mut v18: u32;
	let mut v31: bool;
	let mut v25: u32;
	let mut v33: u32;
	let mut v34: R<1>;
	let mut v35: bool;
	let mut v48: R<1>;
	let mut v49: bool;
	let mut v36: u64;
	let mut v40: u16;
	let mut v41: u32;
	let mut v45: u32;
	let mut v50: R<1>;
	let mut v51: bool;
	let mut v55: R<1>;
	let mut v58: R<1>;
	let mut v59: bool;
	let mut v60: R<1>;
	let mut v61: bool;
	let mut v63: u32;
	'b3: {
		v3 = k;
		v10 = R([vdupq_n_u32(0); 1]);
		v15 = false;
		v17 = a0.wrapping_add(((a1 as u64)));
		v18 = (((v17 as u64)) as *const u32).read_unaligned();
		if ((v18 != a2)) {
			v31 = false;
			break 'b3;
		} else {
			v25 = (((a0.wrapping_add(((a1.wrapping_add(4u32) as u64))) as u64)) as *const u32).read_unaligned();
			if ((v25 != a3)) {
				v31 = false;
				break 'b3;
			} else {
				'b9: {
					if ((0u32 < a3)) {
						(v33, v34, v35) = (0u32, v10, v15);
						'l8: loop {
							'b12: {
								v36 = v17.wrapping_add(8u64);
								v40 = (((v36.wrapping_add(((2u32.wrapping_mul(v33) as u64))) as u64)) as *const u16).read_unaligned();
								v41 = (v40 as u32);
								v45 = (((a4.wrapping_add((((v33 as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
								if ((v41 != v45)) {
									v55 = orr_r(v34, v3);
									(v58, v59) = (v55, false);
									break 'b12;
								} else {
									(v58, v59) = (v34, v35);
									break 'b12;
								}
							}
							v60 = bic_r(v3, v58);
							v61 = any(&v60);
							if v61 {
								v63 = v33.wrapping_add(1u32);
								if v61 {
									if ((v63 < a3)) {
										(v33, v34, v35) = (v63, v58, v59);
										continue 'l8;
									} else {
										(v48, v49) = (v58, v59);
										break 'b9;
									}
								} else {
									(v48, v49) = (v58, v59);
									break 'b9;
								}
							} else {
								(v48, v49) = (v58, v59);
								break 'b9;
							}
						}
					} else {
						(v48, v49) = (v10, v15);
						break 'b9;
					}
				}
				v50 = bic_r(v3, v48);
				v51 = if any(&v50) { true } else { v49 };
				v31 = v51;
				break 'b3;
			}
		}
	}
	return v31;
}

/// `delta_start`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ia28bc1045620eceb(cx: &Cx, fp: *mut u8, k: R<1>, a0: R<2>, a1: R<1>) -> R<1> {
	let mut v6: R<1>;
	let mut v9: R<1>;
	let mut v13: u32;
	let mut v15: u64;
	let mut v17: R<1>;
	let mut v18: R<1>;
	let mut v19: bool;
	let mut v26: R<1>;
	let mut v27: R<1>;
	let mut v28: R<1>;
	let mut v29: R<1>;
	let mut v30: R<1>;
	let mut v22: R<1>;
	let mut v24: R<1>;
	let mut v31: bool;
	let mut v37: R<1>;
	let mut v38: R<1>;
	let mut v39: bool;
	let mut v42: R<2>;
	let mut v44: R<1>;
	let mut v47: R<1>;
	let mut v48: R<1>;
	let mut v49: bool;
	let mut v33: R<1>;
	let mut v34: R<1>;
	let mut v52: R<1>;
	let mut v54: R<1>;
	let mut v55: R<1>;
	let mut v58: R<1>;
	let mut v59: R<1>;
	let mut v60: R<1>;
	let mut v61: bool;
	let mut v64: R<1>;
	let mut v66: R<1>;
	let mut v68: R<1>;
	let mut v69: R<1>;
	let mut v72: R<1>;
	let mut v74: R<1>;
	let mut v75: R<1>;
	let mut v76: R<1>;
	let mut v77: R<1>;
	let mut v79: R<1>;
	let mut v82: R<1>;
	let mut v83: R<1>;
	let mut v84: R<1>;
	let mut v86: R<1>;
	let mut v88: R<1>;
	'b4: {
		v6 = k;
		v9 = R([vdupq_n_u32(0); 1]);
		v13 = 0u32;
		v15 = (l64(a0)[first(&v6) & 15] as u64);
		v17 = eq64(a0, splat64(v15 as u64));
		v18 = bic_r(v6, v17);
		v19 = any(&v18);
		if v19 {
			(v26, v27, v28, v29, v30) = (v6, a1, splat(0u32 as u32), splat(v13 as u32), v9);
			'l3: loop {
				'b9: {
					v31 = any(&v26);
					if v31 {
						v37 = cne_r(v27, splat(4294967295u32 as u32));
						v38 = and_r(v26, v37);
						v39 = any(&v38);
						if v39 {
							'b12: {
								v42 = ie4f6a8738f4bdd35(cx, fp.wrapping_add(7168), v38, a0, v27);
								v44 = lda_u32(add64(v42, splat64(328u64 as u64)), v38);
								v47 = ceq_r(ceq_r(v44, splat(810440018u32 as u32)), R([vdupq_n_u32(0); 1]));
								v48 = and_r(v38, v47);
								v49 = any(&v48);
								if v49 {
									v52 = ib3620f85b849fb06(cx, fp.wrapping_add(7168), v48, v42);
									v54 = bsl_r(v48, add_r(v28, v52), v29);
									v55 = orr_r(v30, v48);
									(v58, v59) = (v55, v54);
									break 'b12;
								} else {
									(v58, v59) = (v30, v29);
									break 'b12;
								}
							}
							v60 = bic_r(v38, v58);
							v61 = any(&v60);
							if v61 {
								v64 = lda_u32(add64(v42, splat64(336u64 as u64)), v60);
								v66 = lda_u32(add64(v42, splat64(332u64 as u64)), v60);
								v68 = clt_r(v64, v66);
								v69 = bic_r(v60, v68);
								v72 = bsl_r(v60, add_r(v28, bsl_r(v69, v66, v64)), v28);
								v74 = lda_u32(add64(v42, splat64(64u64 as u64)), v60);
								v75 = ceq_r(v74, splat(809911634u32 as u32));
								v76 = v75;
								v77 = and_r(v60, v76);
								v79 = lda_u32(add64(v42, splat64(68u64 as u64)), v77);
								v82 = and_r(v75, cgt_r(v79, splat(0u32 as u32)));
								v83 = and_r(v60, v82);
								v84 = bic_r(v60, v82);
								v86 = lda_u32(add64(v42, splat64(72u64 as u64)), v83);
								v88 = bsl_r(v60, bsl_r(v84, splat(4294967295u32 as u32), v86), v27);
								(v26, v27, v28, v29, v30) = (v60, v88, v72, v59, v58);
								continue 'l3;
							} else {
								(v26, v27, v28, v29, v30) = (v60, v27, v28, v59, v58);
								continue 'l3;
							}
						} else {
							break 'b9;
						}
					} else {
						break 'b9;
					}
				}
				v33 = bic_r(v6, v30);
				v34 = bsl_r(v33, v28, v29);
				v24 = v34;
				break 'b4;
			}
		} else {
			v22 = i476f61c3e29224d2(cx, fp.wrapping_add(0), v6, v15, a1);
			v24 = v22;
			break 'b4;
		}
	}
	return v24;
}

/// `probe_of2`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ia324e76e9192b00f(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: u32, a2: u32, a3: R<2>, a4: u32, a5: R<2>, a6: u64) {
	let mut v1: R<1>;
	let mut v10: u64;
	let mut v11: u64;
	let mut v14: R<2>;
	let mut v16: R<2>;
	let mut v17: u64;
	let mut v22: R<2>;
	let mut v24: R<2>;
	let mut v26: R<2>;
	let mut v27: R<2>;
	v1 = k;
	v10 = (fp as u64).wrapping_add(6912);
	v11 = (fp as u64).wrapping_add(60416);
	i3ca1345d6d0bad49(cx, fp.wrapping_add(42496), v1, a0, a1, v10.wrapping_sub(v11));
	v14 = fla((fp as u64).wrapping_add(7216), 368);
	stj_u32(v1, splat(2u32 as u32), |j| (((fp as u64).wrapping_add(7216)).wrapping_add(j as u64 * 368)) as *mut u8);
	v16 = fla((fp as u64).wrapping_add(7192), 368);
	v17 = (a2 as u64);
	stj_u64(v1, splat64(((v17 | (((a4 as u64)).wrapping_shl(4u64 as u32)))) as u64), |j| (((fp as u64).wrapping_add(7192)).wrapping_add(j as u64 * 368)) as *mut u8);
	v22 = fla((fp as u64).wrapping_add(7176), 368);
	stj_u64(v1, a3, |j| (((fp as u64).wrapping_add(7176)).wrapping_add(j as u64 * 368)) as *mut u8);
	v24 = fla((fp as u64).wrapping_add(7184), 368);
	stj_u64(v1, a5, |j| (((fp as u64).wrapping_add(7184)).wrapping_add(j as u64 * 368)) as *mut u8);
	v26 = fla((fp as u64).wrapping_add(6912), 368);
	v27 = fla((fp as u64).wrapping_add(30720), 368);
	cpyb((fp as u64).wrapping_add(30720).wrapping_add((a6 as u64)), (fp as u64).wrapping_add(6912), &v1, 368);
	return ;
}

/// `layer_get`, called.
#[inline(never)]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ia32f69db62a5bd15(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: u32, a2: u32) -> R<2> {
	let mut v2: R<1>;
	let mut v15: u64;
	let mut v17: bool;
	let mut v18: u64;
	let mut v20: u32;
	let mut v22: u64;
	let mut v24: u32;
	let mut v27: R<1>;
	let mut v32: i64;
	let mut v36: R<2>;
	let mut v38: R<2>;
	let mut v39: R<2>;
	let mut v44: i64;
	let mut v47: i64;
	'b3: {
		v2 = k;
		v15 = (((a0.wrapping_add(72u64) as u64)) as *const u64).read_unaligned();
		v17 = ((((a0.wrapping_add(64u64) as u64)) as *const u8).read_unaligned() != 0);
		v18 = (((a0 as u64)) as *const u64).read_unaligned();
		v20 = (((a0.wrapping_add(44u64) as u64)) as *const u32).read_unaligned();
		v22 = (((a0.wrapping_add(32u64) as u64)) as *const u64).read_unaligned();
		v24 = (((a0.wrapping_add(40u64) as u64)) as *const u32).read_unaligned();
		if ((v15 != 0u64)) {
			{ let b = bits(&v2); if b != 0 { let x = (1u32 as u32); let _ = AtomicU32::from_ptr((v15 as u64) as *mut u32).fetch_add(x.wrapping_mul(b.count_ones()), Relaxed); } }
			break 'b3;
		} else {
			break 'b3;
		}
	}
	'b6: {
		if v17 {
			v32 = ib5053ce2072de78e(cx, fp.wrapping_add(3584), v2, v18, a1.wrapping_sub(v20), a2);
			v36 = splat64(v32 as u64);
			break 'b6;
		} else {
			if ((v22 == 0u64)) {
				v38 = i06532b7f8679ea1c(cx, fp.wrapping_add(5120), v2, v18, 0u32, a1, a2, 0u64);
				v39 = v38;
				v36 = v39;
				break 'b6;
			} else {
				if ((v24 == 2u32)) {
					v44 = i8921a907d81c8bd6(cx, fp.wrapping_add(3584), v2, v22, a1.wrapping_sub(v20), a2);
					v36 = splat64(v44 as u64);
					break 'b6;
				} else {
					v47 = i2d640b7e84721731(cx, fp.wrapping_add(3584), v2, v22, a1.wrapping_sub(v20), a2);
					v36 = splat64(v47 as u64);
					break 'b6;
				}
			}
		}
	}
	return v36;
}

/// `clif_rel_key_mix`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ia36bd51a904162b8(cx: &Cx, fp: *mut u8, k: R<1>, a0: R<2>, a1: u32, a2: R<2>, a3: R<2>) -> R<2> {
	let mut v4: R<1>;
	let mut v11: u64;
	let mut v13: R<1>;
	let mut v14: R<1>;
	let mut v15: bool;
	let mut v17: R<2>;
	let mut v18: R<1>;
	let mut v20: R<1>;
	let mut v21: R<1>;
	let mut v23: R<1>;
	let mut v24: R<1>;
	let mut v26: R<1>;
	let mut v27: R<1>;
	let mut v29: R<1>;
	let mut v30: R<1>;
	let mut v32: R<1>;
	let mut v34: R<1>;
	let mut v36: R<1>;
	let mut v38: R<1>;
	let mut v40: R<1>;
	let mut v41: R<2>;
	let mut v44: R<2>;
	let mut v48: R<2>;
	let mut v46: R<2>;
	'b3: {
		v4 = k;
		v11 = (l64(a0)[first(&v4) & 15] as u64);
		v13 = eq64(a0, splat64(v11 as u64));
		v14 = bic_r(v4, v13);
		v15 = any(&v14);
		if v15 {
			v17 = eor_r(a2, a3);
			v18 = lo::<1, 2>(v17);
			v20 = lo::<1, 2>(shr64(v17, (32u64 as u32) % 64));
			v21 = R([{ let r = 0usize; vshlq_u32(v20.0[r], vdupq_n_s32((((16u32 as u32) % 32) as i32))) }]);
			v23 = orr_r(v21, R([{ let r = 0usize; vshlq_u32(v20.0[r], vdupq_n_s32(-(((16u32 as u32) % 32) as i32))) }]));
			v24 = R([{ let r = 0usize; vshlq_u32(v18.0[r], vdupq_n_s32((((16u32 as u32) % 32) as i32))) }]);
			v26 = orr_r(v24, R([{ let r = 0usize; vshlq_u32(v18.0[r], vdupq_n_s32(-(((16u32 as u32) % 32) as i32))) }]));
			v27 = eor_r(v18, v23);
			v29 = mul_r(v27, splat(((18446744072069020081u64 as u32)) as u32));
			v30 = eor_r(v20, v26);
			v32 = mul_r(v30, splat(((18446744071661406839u64 as u32)) as u32));
			v34 = eor_r(v29, R([{ let r = 0usize; vshlq_u32(v29.0[r], vdupq_n_s32(-(((15u32 as u32) % 32) as i32))) }]));
			v36 = eor_r(v32, R([{ let r = 0usize; vshlq_u32(v32.0[r], vdupq_n_s32(-(((13u32 as u32) % 32) as i32))) }]));
			v38 = eor_r(v34, R([{ let r = 0usize; vshlq_u32(v36.0[r], vdupq_n_s32(-(((16u32 as u32) % 32) as i32))) }]));
			v40 = eor_r(v36, R([{ let r = 0usize; vshlq_u32(v34.0[r], vdupq_n_s32(-(((16u32 as u32) % 32) as i32))) }]));
			v41 = cat_w(v38, R([vdupq_n_u32(0); 1]));
			v44 = orr_r(shl64(cat_w(v40, R([vdupq_n_u32(0); 1])), (32u64 as u32) % 64), v41);
			v48 = v44;
			break 'b3;
		} else {
			v46 = id3c63ca5a0079aac(cx, fp.wrapping_add(0), v4, v11, a1, a2, a3);
			v48 = v46;
			break 'b3;
		}
	}
	return v48;
}

/// `pl_kf`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ia39b79d28c48195d(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: u64, a2: u64) {
	let mut v0: R<1>;
	let mut v24: u64;
	let mut v26: u64;
	let mut v28: u64;
	let mut v30: u64;
	let mut v32: u64;
	let mut v34: u64;
	let mut v36: u64;
	let mut v38: u64;
	let mut v40: u64;
	let mut v41: u64;
	let mut v48: u32;
	let mut v46: u32;
	let mut v54: u32;
	let mut v52: u32;
	let mut v60: u32;
	let mut v58: u32;
	let mut v66: u32;
	let mut v64: u32;
	let mut v72: u32;
	let mut v70: u32;
	let mut v78: u32;
	let mut v76: u32;
	let mut v84: u32;
	let mut v82: u32;
	let mut v90: u32;
	let mut v88: u32;
	let mut v96: u32;
	let mut v94: u32;
	let mut v97: R<2>;
	let mut v98: R<2>;
	let mut v99: R<2>;
	'b3: {
		v0 = k;
		v24 = (((a1 as u64)) as *const u64).read_unaligned();
		v26 = (((a1.wrapping_add(8u64) as u64)) as *const u64).read_unaligned();
		v28 = (((a1.wrapping_add(16u64) as u64)) as *const u64).read_unaligned();
		v30 = (((a1.wrapping_add(24u64) as u64)) as *const u64).read_unaligned();
		v32 = (((a1.wrapping_add(32u64) as u64)) as *const u64).read_unaligned();
		v34 = (((a1.wrapping_add(40u64) as u64)) as *const u64).read_unaligned();
		v36 = (((a1.wrapping_add(48u64) as u64)) as *const u64).read_unaligned();
		v38 = (((a1.wrapping_add(56u64) as u64)) as *const u64).read_unaligned();
		v40 = (((a1.wrapping_add(64u64) as u64)) as *const u64).read_unaligned();
		v41 = (fp as u64).wrapping_add(8192);
		core::ptr::copy((a0 as u64) as *const u8, (v41 as u64) as *mut u8, 176);
		if ((v24 == 18446744073709551615u64)) {
			v48 = 4294967295u32;
			break 'b3;
		} else {
			v46 = (v24 as u32);
			v48 = v46;
			break 'b3;
		}
	}
	'b6: {
		if ((v26 == 18446744073709551615u64)) {
			v54 = 4294967295u32;
			break 'b6;
		} else {
			v52 = (v26 as u32);
			v54 = v52;
			break 'b6;
		}
	}
	'b9: {
		if ((v28 == 18446744073709551615u64)) {
			v60 = 4294967295u32;
			break 'b9;
		} else {
			v58 = (v28 as u32);
			v60 = v58;
			break 'b9;
		}
	}
	'b12: {
		if ((v30 == 18446744073709551615u64)) {
			v66 = 4294967295u32;
			break 'b12;
		} else {
			v64 = (v30 as u32);
			v66 = v64;
			break 'b12;
		}
	}
	'b15: {
		if ((v32 == 18446744073709551615u64)) {
			v72 = 4294967295u32;
			break 'b15;
		} else {
			v70 = (v32 as u32);
			v72 = v70;
			break 'b15;
		}
	}
	'b18: {
		if ((v34 == 18446744073709551615u64)) {
			v78 = 4294967295u32;
			break 'b18;
		} else {
			v76 = (v34 as u32);
			v78 = v76;
			break 'b18;
		}
	}
	'b21: {
		if ((v36 == 18446744073709551615u64)) {
			v84 = 4294967295u32;
			break 'b21;
		} else {
			v82 = (v36 as u32);
			v84 = v82;
			break 'b21;
		}
	}
	'b24: {
		if ((v38 == 18446744073709551615u64)) {
			v90 = 4294967295u32;
			break 'b24;
		} else {
			v88 = (v38 as u32);
			v90 = v88;
			break 'b24;
		}
	}
	'b27: {
		if ((v40 == 18446744073709551615u64)) {
			v96 = 4294967295u32;
			break 'b27;
		} else {
			v94 = (v40 as u32);
			v96 = v94;
			break 'b27;
		}
	}
	v97 = fla((fp as u64).wrapping_add(15360), 216);
	v98 = add64(splat64(a2 as u64), v97);
	v99 = add64(v98, splat64(0u64 as u64));
	cpy(at((fp as u64).wrapping_add(15360).wrapping_add((a2 as u64)).wrapping_add(0u64), iota(0), 216), [(v41.wrapping_add(0u64) as u64); 16], &v0, 176);
	stj_u32(v0, splat(v48 as u32), |j| (((fp as u64).wrapping_add(15360).wrapping_add((a2 as u64)).wrapping_add(176u64)).wrapping_add(j as u64 * 216)) as *mut u8);
	stj_u32(v0, splat(v54 as u32), |j| (((fp as u64).wrapping_add(15360).wrapping_add((a2 as u64)).wrapping_add(180u64)).wrapping_add(j as u64 * 216)) as *mut u8);
	stj_u32(v0, splat(v60 as u32), |j| (((fp as u64).wrapping_add(15360).wrapping_add((a2 as u64)).wrapping_add(184u64)).wrapping_add(j as u64 * 216)) as *mut u8);
	stj_u32(v0, splat(v66 as u32), |j| (((fp as u64).wrapping_add(15360).wrapping_add((a2 as u64)).wrapping_add(188u64)).wrapping_add(j as u64 * 216)) as *mut u8);
	stj_u32(v0, splat(v72 as u32), |j| (((fp as u64).wrapping_add(15360).wrapping_add((a2 as u64)).wrapping_add(192u64)).wrapping_add(j as u64 * 216)) as *mut u8);
	stj_u32(v0, splat(v78 as u32), |j| (((fp as u64).wrapping_add(15360).wrapping_add((a2 as u64)).wrapping_add(196u64)).wrapping_add(j as u64 * 216)) as *mut u8);
	stj_u32(v0, splat(v84 as u32), |j| (((fp as u64).wrapping_add(15360).wrapping_add((a2 as u64)).wrapping_add(200u64)).wrapping_add(j as u64 * 216)) as *mut u8);
	stj_u32(v0, splat(v90 as u32), |j| (((fp as u64).wrapping_add(15360).wrapping_add((a2 as u64)).wrapping_add(204u64)).wrapping_add(j as u64 * 216)) as *mut u8);
	stj_u32(v0, splat(v96 as u32), |j| (((fp as u64).wrapping_add(15360).wrapping_add((a2 as u64)).wrapping_add(208u64)).wrapping_add(j as u64 * 216)) as *mut u8);
	return ;
}

/// `sk_byte`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ia3c5a389cfe2a2b9(cx: &Cx, fp: *mut u8, k: R<1>, a0: R<2>) -> R<1> {
	let mut v2: R<1>;
	let mut v4: R<1>;
	let mut v8: u8;
	let mut v10: u64;
	let mut v12: R<1>;
	let mut v13: R<1>;
	let mut v14: bool;
	let mut v16: R<2>;
	let mut v17: R<1>;
	let mut v19: R<1>;
	let mut v21: R<1>;
	let mut v22: R<1>;
	let mut v23: bool;
	let mut v25: u8;
	let mut v27: R<1>;
	let mut v33: R<1>;
	let mut v34: u8;
	let mut v35: R<1>;
	let mut v36: bool;
	let mut v38: R<2>;
	let mut v39: R<1>;
	let mut v44: R<1>;
	let mut v45: R<1>;
	'b5: {
		v2 = k;
		v4 = R([vdupq_n_u32(0); 1]);
		v8 = 0u8;
		v10 = (l64(a0)[first(&v2) & 15] as u64);
		v12 = eq64(a0, splat64(v10 as u64));
		v13 = bic_r(v2, v12);
		v14 = any(&v13);
		if v14 {
			'b6: {
				v16 = add64(a0, splat64(8u64 as u64));
				v17 = lda_u32(v16, v2);
				v19 = lda_u32(add64(a0, splat64(12u64 as u64)), v2);
				v21 = cge_r(v17, v19);
				v22 = and_r(v2, v21);
				v23 = any(&v22);
				if v23 {
					sta_u8(add64(a0, splat64(16u64 as u64)), v22, and_r(splat(if false { u32::MAX } else { 0 }), splat(1)));
					(v33, v34) = (v22, 0u8);
					break 'b6;
				} else {
					(v33, v34) = (v4, v8);
					break 'b6;
				}
			}
			v35 = bic_r(v2, v33);
			v36 = any(&v35);
			if v36 {
				v38 = lda_u64(a0, v35);
				v39 = lda_u32(v16, v35);
				sta_u32(v16, v35, add_r(v39, splat(1u32 as u32)));
				v44 = lda_u8_o(add64(v38, cat_w(v39, R([vdupq_n_u32(0); 1]))), v35);
				v45 = bsl_r(v35, v44, splat(v34 as u32));
				v27 = v45;
				break 'b5;
			} else {
				v27 = splat(v34 as u32);
				break 'b5;
			}
		} else {
			v25 = i0c5c49a0392bc3e0(cx, fp.wrapping_add(0), v2, v10);
			v27 = splat(v25 as u32);
			break 'b5;
		}
	}
	return v27;
}

