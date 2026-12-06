//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use core::arch::aarch64::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::neon::w8::*;
use super::shared::*;

/// `ch_lower`, called.
#[inline(never)]
pub(super) unsafe fn i6e5796a6615015d2(cx: Cx, k: R<2>, a0: R<4>, a1: R<4>, a2: R<2>, a3: R<2>, a4: R<2>, a5: R<4>, a6: R<2>, a7: R<2>, a8: bool) -> R<2> {
	let mut v24: R<2>;
	let mut v34: R<2>;
	let mut v37: u32;
	let mut v43: i64;
	let mut v59: u64;
	let mut v61: R<2>;
	let mut v62: R<2>;
	let mut v63: u64;
	let mut v65: R<2>;
	let mut v66: R<2>;
	let mut v67: R<2>;
	let mut v68: u64;
	let mut v70: R<2>;
	let mut v71: R<2>;
	let mut v72: R<2>;
	let mut v73: bool;
	let mut v75: R<2>;
	let mut v77: R<2>;
	let mut v78: R<2>;
	let mut v79: R<2>;
	let mut v80: bool;
	let mut v82: R<2>;
	let mut v84: R<2>;
	let mut v86: R<4>;
	let mut v87: R<2>;
	let mut v88: R<4>;
	let mut v89: R<2>;
	let mut v90: R<4>;
	let mut v91: R<2>;
	let mut v92: R<4>;
	let mut v93: R<2>;
	let mut v95: R<2>;
	let mut v96: R<4>;
	let mut v98: R<2>;
	let mut v99: R<4>;
	let mut v101: R<2>;
	let mut v102: R<4>;
	let mut v103: R<4>;
	let mut v104: R<2>;
	let mut v108: R<2>;
	let mut v109: R<4>;
	let mut v110: R<4>;
	let mut v111: R<2>;
	let mut v112: R<2>;
	let mut v113: R<2>;
	let mut v114: R<2>;
	let mut v115: R<2>;
	let mut v116: bool;
	let mut v154: R<2>;
	let mut v156: R<2>;
	let mut v157: R<2>;
	let mut v158: bool;
	let mut v118: R<2>;
	let mut v119: R<2>;
	let mut v120: R<2>;
	let mut v121: R<2>;
	let mut v161: R<2>;
	let mut v162: R<4>;
	let mut v163: R<2>;
	let mut v164: R<4>;
	let mut v165: R<4>;
	let mut v166: R<2>;
	let mut v167: R<2>;
	let mut v168: R<4>;
	let mut v169: R<4>;
	let mut v170: R<2>;
	let mut v171: R<2>;
	let mut v172: R<2>;
	let mut v173: R<4>;
	let mut v174: R<2>;
	let mut v176: R<2>;
	let mut v177: R<2>;
	let mut v179: R<2>;
	let mut v180: R<2>;
	let mut v183: R<2>;
	let mut v184: R<2>;
	let mut v185: R<2>;
	let mut v186: R<2>;
	let mut v187: R<2>;
	let mut v189: R<2>;
	let mut v190: R<2>;
	let mut v191: bool;
	let mut v122: R<2>;
	let mut v125: R<2>;
	let mut v126: i64;
	let mut v127: R<2>;
	let mut v130: R<4>;
	let mut v135: R<4>;
	let mut v140: R<4>;
	let mut v141: R<2>;
	let mut v145: R<4>;
	let mut v146: R<4>;
	let mut v147: R<2>;
	let mut v149: R<2>;
	let mut v150: R<2>;
	let mut v151: R<2>;
	let mut v152: bool;
	let mut v194: R<2>;
	let mut v198: R<2>;
	let mut v199: u32;
	let mut v200: R<2>;
	let mut v202: R<2>;
	let mut v203: R<2>;
	let mut v204: bool;
	let mut v207: R<2>;
	let mut v254: R<2>;
	let mut v255: R<4>;
	let mut v257: R<2>;
	let mut v260: R<2>;
	let mut v215: R<4>;
	let mut v216: R<2>;
	let mut v217: R<2>;
	let mut v218: R<2>;
	let mut v219: R<2>;
	let mut v225: R<4>;
	let mut v226: R<2>;
	let mut v232: R<4>;
	let mut v251: R<2>;
	let mut v252: bool;
	let mut v261: R<2>;
	let mut v300: R<2>;
	let mut v301: u32;
	let mut v302: R<2>;
	let mut v303: R<2>;
	let mut v304: R<2>;
	let mut v293: R<2>;
	let mut v294: R<2>;
	let mut v295: R<2>;
	let mut v296: R<2>;
	let mut v305: bool;
	let mut v297: R<2>;
	let mut v298: bool;
	let mut v314: R<2>;
	let mut v315: R<2>;
	let mut v316: bool;
	let mut v307: R<2>;
	let mut v308: R<2>;
	let mut v309: R<2>;
	let mut v443: R<2>;
	let mut v444: u32;
	let mut v445: R<4>;
	let mut v446: R<2>;
	let mut v447: R<2>;
	let mut v448: R<2>;
	let mut v449: R<2>;
	let mut v450: R<2>;
	let mut v451: R<2>;
	let mut v320: R<2>;
	let mut v322: R<2>;
	let mut v323: R<2>;
	let mut v324: R<2>;
	let mut v325: R<2>;
	let mut v326: R<2>;
	let mut v327: bool;
	let mut v310: R<2>;
	let mut v311: bool;
	let mut v452: bool;
	let mut v330: R<4>;
	let mut v331: R<4>;
	let mut v332: R<2>;
	let mut v334: u32;
	let mut v338: R<4>;
	let mut v341: R<2>;
	let mut v342: R<2>;
	let mut v343: R<2>;
	let mut v344: bool;
	let mut v347: R<2>;
	let mut v348: R<2>;
	let mut v349: R<2>;
	let mut v436: R<2>;
	let mut v438: R<2>;
	let mut v461: R<2>;
	let mut v462: R<2>;
	let mut v463: bool;
	let mut v454: R<2>;
	let mut v455: R<2>;
	let mut v456: R<2>;
	let mut v353: R<4>;
	let mut v354: R<2>;
	let mut v356: R<2>;
	let mut v357: R<2>;
	let mut v358: R<2>;
	let mut v359: R<2>;
	let mut v365: R<2>;
	let mut v366: R<2>;
	let mut v367: bool;
	let mut v370: R<2>;
	let mut v371: R<2>;
	let mut v350: R<2>;
	let mut v351: bool;
	let mut v466: bool;
	let mut v457: R<2>;
	let mut v458: bool;
	let mut v388: R<2>;
	let mut v373: R<2>;
	let mut v374: R<2>;
	let mut v375: R<2>;
	let mut v376: R<2>;
	let mut v377: R<2>;
	let mut v379: R<2>;
	let mut v380: R<2>;
	let mut v381: R<2>;
	let mut v382: R<2>;
	let mut v383: R<2>;
	let mut v384: bool;
	let mut v426: u32;
	let mut v470: R<2>;
	let mut v473: R<2>;
	let mut v1343: R<2>;
	let mut v1344: bool;
	let mut v391: R<2>;
	let mut v394: R<2>;
	let mut v395: R<2>;
	let mut v398: R<2>;
	let mut v410: R<4>;
	let mut v411: R<4>;
	let mut v418: R<4>;
	let mut v419: R<4>;
	let mut v474: R<2>;
	let mut v475: R<2>;
	let mut v476: R<2>;
	let mut v477: R<2>;
	let mut v478: bool;
	let mut v1394: R<2>;
	let mut v1396: R<2>;
	let mut v1397: R<2>;
	let mut v1400: R<2>;
	let mut v1401: R<2>;
	let mut v480: bool;
	let mut v483: R<2>;
	let mut v1402: R<2>;
	let mut v1403: bool;
	let mut v505: R<2>;
	let mut v503: R<2>;
	let mut v487: R<4>;
	let mut v488: R<2>;
	let mut v491: R<2>;
	let mut v492: R<2>;
	let mut v493: R<2>;
	let mut v498: R<2>;
	let mut v499: bool;
	let mut v1448: R<2>;
	let mut v1449: u32;
	let mut v1450: R<2>;
	let mut v1451: R<2>;
	let mut v1452: R<2>;
	let mut v506: R<2>;
	let mut v508: R<2>;
	let mut v509: u32;
	let mut v510: R<2>;
	let mut v511: R<2>;
	let mut v735: R<2>;
	let mut v736: R<2>;
	let mut v739: R<2>;
	let mut v1453: bool;
	let mut v512: bool;
	let mut v740: R<4>;
	let mut v741: R<4>;
	let mut v742: R<2>;
	let mut v743: R<4>;
	let mut v745: R<2>;
	let mut v746: R<4>;
	let mut v747: R<2>;
	let mut v748: R<4>;
	let mut v749: R<2>;
	let mut v750: R<4>;
	let mut v751: R<2>;
	let mut v753: R<2>;
	let mut v754: R<2>;
	let mut v755: bool;
	let mut v1462: R<2>;
	let mut v1463: R<2>;
	let mut v1464: bool;
	let mut v1455: R<2>;
	let mut v1456: R<2>;
	let mut v1457: R<2>;
	let mut v518: R<2>;
	let mut v522: R<2>;
	let mut v523: R<2>;
	let mut v524: bool;
	let mut v514: R<2>;
	let mut v757: R<4>;
	let mut v759: R<2>;
	let mut v761: R<2>;
	let mut v762: R<2>;
	let mut v763: R<2>;
	let mut v764: R<2>;
	let mut v765: R<2>;
	let mut v766: R<2>;
	let mut v767: R<2>;
	let mut v770: R<2>;
	let mut v771: R<2>;
	let mut v772: R<2>;
	let mut v773: R<2>;
	let mut v1468: R<2>;
	let mut v1470: R<2>;
	let mut v1471: R<2>;
	let mut v1472: R<2>;
	let mut v1473: R<2>;
	let mut v1474: R<2>;
	let mut v1475: bool;
	let mut v1458: R<2>;
	let mut v1459: bool;
	let mut v527: R<2>;
	let mut v528: R<2>;
	let mut v529: R<2>;
	let mut v530: R<2>;
	let mut v531: bool;
	let mut v515: R<2>;
	let mut v516: R<2>;
	let mut v593: R<2>;
	let mut v594: u32;
	let mut v595: R<2>;
	let mut v774: R<2>;
	let mut v775: R<2>;
	let mut v776: bool;
	let mut v1478: R<4>;
	let mut v1479: R<4>;
	let mut v1480: R<2>;
	let mut v1481: R<2>;
	let mut v1483: R<2>;
	let mut v1485: R<2>;
	let mut v1486: R<2>;
	let mut v1487: R<2>;
	let mut v1488: bool;
	let mut v1491: R<2>;
	let mut v1492: R<2>;
	let mut v1493: R<2>;
	let mut v1576: R<2>;
	let mut v1578: R<2>;
	let mut v536: R<2>;
	let mut v537: R<2>;
	let mut v538: R<2>;
	let mut v543: R<2>;
	let mut v544: bool;
	let mut v547: R<2>;
	let mut v596: bool;
	let mut v780: R<2>;
	let mut v781: R<2>;
	let mut v782: R<2>;
	let mut v783: R<2>;
	let mut v784: R<2>;
	let mut v785: R<2>;
	let mut v1497: R<4>;
	let mut v1498: R<2>;
	let mut v1500: R<2>;
	let mut v1501: R<2>;
	let mut v1502: R<2>;
	let mut v1503: R<2>;
	let mut v1504: R<2>;
	let mut v1505: R<2>;
	let mut v1511: R<2>;
	let mut v1512: R<2>;
	let mut v1515: R<2>;
	let mut v1516: R<2>;
	let mut v1517: R<2>;
	let mut v1518: R<2>;
	let mut v1494: R<2>;
	let mut v1495: bool;
	let mut v550: R<2>;
	let mut v551: R<2>;
	let mut v548: bool;
	let mut v607: R<2>;
	let mut v610: R<2>;
	let mut v611: R<2>;
	let mut v612: bool;
	let mut v598: R<2>;
	let mut v790: R<2>;
	let mut v793: R<2>;
	let mut v786: R<2>;
	let mut v787: bool;
	let mut v1520: R<2>;
	let mut v1521: R<2>;
	let mut v1522: R<2>;
	let mut v1523: R<2>;
	let mut v1524: R<2>;
	let mut v1526: R<2>;
	let mut v1527: R<2>;
	let mut v1528: R<2>;
	let mut v1529: R<2>;
	let mut v1530: R<2>;
	let mut v1531: bool;
	let mut v1567: u32;
	let mut v557: R<2>;
	let mut v615: u64;
	let mut v619: R<2>;
	let mut v620: R<2>;
	let mut v621: R<2>;
	let mut v622: R<2>;
	let mut v623: bool;
	let mut v600: R<2>;
	let mut v603: R<2>;
	let mut v604: R<2>;
	let mut v605: bool;
	let mut v794: R<2>;
	let mut v795: R<2>;
	let mut v797: R<2>;
	let mut v798: R<2>;
	let mut v799: R<2>;
	let mut v800: R<2>;
	let mut v802: R<2>;
	let mut v803: R<2>;
	let mut v806: R<2>;
	let mut v808: R<2>;
	let mut v809: u32;
	let mut v810: R<2>;
	let mut v811: R<2>;
	let mut v812: R<2>;
	let mut v813: R<2>;
	let mut v814: R<2>;
	let mut v1340: u32;
	let mut v1535: R<2>;
	let mut v1551: R<4>;
	let mut v1552: R<4>;
	let mut v1559: R<4>;
	let mut v1560: R<4>;
	let mut v567: R<2>;
	let mut v576: R<2>;
	let mut v569: R<4>;
	let mut v570: R<2>;
	let mut v571: R<4>;
	let mut v572: R<2>;
	let mut v573: R<4>;
	let mut v574: R<2>;
	let mut v558: R<2>;
	let mut v559: u64;
	let mut v562: R<2>;
	let mut v563: R<2>;
	let mut v564: R<2>;
	let mut v565: bool;
	let mut v626: u32;
	let mut v629: R<4>;
	let mut v630: R<2>;
	let mut v631: R<2>;
	let mut v634: R<2>;
	let mut v635: R<2>;
	let mut v636: R<2>;
	let mut v641: R<2>;
	let mut v642: bool;
	let mut v815: bool;
	let mut v577: R<2>;
	let mut v579: R<2>;
	let mut v580: R<2>;
	let mut v583: R<2>;
	let mut v645: R<2>;
	let mut v646: R<2>;
	let mut v649: R<2>;
	let mut v826: R<2>;
	let mut v827: R<2>;
	let mut v828: bool;
	let mut v817: R<2>;
	let mut v818: R<2>;
	let mut v819: R<2>;
	let mut v820: R<2>;
	let mut v821: R<2>;
	let mut v584: R<2>;
	let mut v585: R<2>;
	let mut v586: R<2>;
	let mut v587: R<2>;
	let mut v588: bool;
	let mut v650: R<4>;
	let mut v651: R<2>;
	let mut v653: R<2>;
	let mut v656: R<2>;
	let mut v657: R<2>;
	let mut v658: bool;
	let mut v831: R<4>;
	let mut v832: R<2>;
	let mut v833: R<2>;
	let mut v836: R<2>;
	let mut v837: R<2>;
	let mut v838: R<2>;
	let mut v839: R<2>;
	let mut v840: R<2>;
	let mut v841: bool;
	let mut v822: R<2>;
	let mut v823: bool;
	let mut v590: u32;
	let mut v660: R<2>;
	let mut v663: R<2>;
	let mut v664: u32;
	let mut v665: R<2>;
	let mut v844: R<2>;
	let mut v845: R<2>;
	let mut v846: R<2>;
	let mut v847: bool;
	let mut v850: R<2>;
	let mut v851: R<2>;
	let mut v871: R<2>;
	let mut v872: R<2>;
	let mut v873: bool;
	let mut v666: bool;
	let mut v853: R<4>;
	let mut v854: R<2>;
	let mut v856: R<2>;
	let mut v859: R<2>;
	let mut v876: R<2>;
	let mut v877: R<2>;
	let mut v880: R<2>;
	let mut v668: bool;
	let mut v860: R<2>;
	let mut v861: R<2>;
	let mut v862: R<2>;
	let mut v864: R<2>;
	let mut v865: R<2>;
	let mut v866: R<2>;
	let mut v868: u32;
	let mut v881: R<2>;
	let mut v882: bool;
	let mut v672: R<2>;
	let mut v675: R<2>;
	let mut v891: R<2>;
	let mut v892: u32;
	let mut v893: R<2>;
	let mut v886: R<2>;
	let mut v887: R<2>;
	let mut v888: R<2>;
	let mut v889: R<2>;
	let mut v676: R<2>;
	let mut v677: R<2>;
	let mut v678: bool;
	let mut v894: bool;
	let mut v683: R<2>;
	let mut v684: R<2>;
	let mut v685: R<2>;
	let mut v686: R<2>;
	let mut v687: R<2>;
	let mut v688: R<2>;
	let mut v689: bool;
	let mut v915: bool;
	let mut v896: R<2>;
	let mut v957: R<2>;
	let mut v958: R<2>;
	let mut v959: R<2>;
	let mut v962: R<2>;
	let mut v963: R<2>;
	let mut v964: R<2>;
	let mut v965: R<2>;
	let mut v966: R<2>;
	let mut v967: R<2>;
	let mut v968: R<2>;
	let mut v970: R<2>;
	let mut v972: R<2>;
	let mut v973: R<2>;
	let mut v975: R<2>;
	let mut v976: R<2>;
	let mut v977: bool;
	let mut v980: R<2>;
	let mut v981: R<2>;
	let mut v982: R<2>;
	let mut v983: R<2>;
	let mut v984: R<2>;
	let mut v692: R<2>;
	let mut v695: R<2>;
	let mut v696: R<2>;
	let mut v697: R<2>;
	let mut v702: R<2>;
	let mut v703: bool;
	let mut v706: R<4>;
	let mut v919: R<2>;
	let mut v922: R<2>;
	let mut v897: R<2>;
	let mut v899: R<2>;
	let mut v900: R<2>;
	let mut v901: R<2>;
	let mut v902: R<2>;
	let mut v903: R<2>;
	let mut v904: R<2>;
	let mut v906: R<2>;
	let mut v907: R<2>;
	let mut v908: R<2>;
	let mut v909: R<2>;
	let mut v910: R<2>;
	let mut v911: R<2>;
	let mut v912: R<2>;
	let mut v913: R<2>;
	let mut v989: R<2>;
	let mut v992: R<2>;
	let mut v993: R<2>;
	let mut v994: R<2>;
	let mut v995: bool;
	let mut v985: R<2>;
	let mut v986: R<2>;
	let mut v987: bool;
	let mut v725: R<2>;
	let mut v726: R<2>;
	let mut v729: R<2>;
	let mut v707: R<4>;
	let mut v712: R<2>;
	let mut v714: R<2>;
	let mut v716: R<2>;
	let mut v719: R<2>;
	let mut v720: R<2>;
	let mut v721: R<2>;
	let mut v722: R<2>;
	let mut v723: bool;
	let mut v923: R<2>;
	let mut v924: R<2>;
	let mut v925: bool;
	let mut v998: R<2>;
	let mut v999: R<2>;
	let mut v1000: bool;
	let mut v1003: R<2>;
	let mut v1033: R<2>;
	let mut v1036: R<2>;
	let mut v1037: R<2>;
	let mut v1038: bool;
	let mut v730: R<4>;
	let mut v732: u32;
	let mut v931: R<4>;
	let mut v932: R<2>;
	let mut v934: R<2>;
	let mut v935: R<2>;
	let mut v936: R<2>;
	let mut v937: bool;
	let mut v1017: R<2>;
	let mut v1018: R<2>;
	let mut v1019: R<2>;
	let mut v1020: bool;
	let mut v1023: R<2>;
	let mut v1006: R<2>;
	let mut v1007: R<2>;
	let mut v1008: R<2>;
	let mut v1009: R<2>;
	let mut v1012: R<2>;
	let mut v1013: R<2>;
	let mut v1015: R<2>;
	let mut v1042: R<2>;
	let mut v1043: R<2>;
	let mut v1044: bool;
	let mut v1047: R<2>;
	let mut v1048: R<2>;
	let mut v940: R<2>;
	let mut v943: R<2>;
	let mut v946: R<2>;
	let mut v1026: R<2>;
	let mut v1027: R<2>;
	let mut v1030: R<2>;
	let mut v1024: R<2>;
	let mut v1100: R<2>;
	let mut v1101: R<2>;
	let mut v1103: R<2>;
	let mut v1104: R<2>;
	let mut v1106: R<2>;
	let mut v1107: R<2>;
	let mut v1111: R<2>;
	let mut v1114: R<2>;
	let mut v1058: R<4>;
	let mut v1071: R<4>;
	let mut v1073: R<2>;
	let mut v1081: R<4>;
	let mut v1082: R<4>;
	let mut v1089: R<4>;
	let mut v1199: R<2>;
	let mut v1200: u32;
	let mut v1201: R<2>;
	let mut v947: R<2>;
	let mut v948: R<2>;
	let mut v949: R<2>;
	let mut v950: R<2>;
	let mut v951: bool;
	let mut v1031: R<2>;
	let mut v1116: R<2>;
	let mut v1117: R<2>;
	let mut v1118: bool;
	let mut v1202: bool;
	let mut v953: u32;
	let mut v1120: R<4>;
	let mut v1121: R<2>;
	let mut v1123: R<2>;
	let mut v1124: R<2>;
	let mut v1125: bool;
	let mut v1128: R<2>;
	let mut v1221: R<2>;
	let mut v1222: R<2>;
	let mut v1223: bool;
	let mut v1204: R<2>;
	let mut v1135: R<4>;
	let mut v1136: R<2>;
	let mut v1138: R<2>;
	let mut v1139: R<2>;
	let mut v1140: bool;
	let mut v1130: R<2>;
	let mut v1131: R<2>;
	let mut v1132: R<2>;
	let mut v1133: bool;
	let mut v1226: R<4>;
	let mut v1227: R<2>;
	let mut v1228: R<2>;
	let mut v1230: R<2>;
	let mut v1234: R<4>;
	let mut v1237: R<2>;
	let mut v1238: R<2>;
	let mut v1239: bool;
	let mut v1214: R<2>;
	let mut v1216: R<2>;
	let mut v1217: R<2>;
	let mut v1218: R<2>;
	let mut v1148: R<2>;
	let mut v1150: R<2>;
	let mut v1151: R<2>;
	let mut v1152: R<2>;
	let mut v1153: R<2>;
	let mut v1154: bool;
	let mut v1181: R<2>;
	let mut v1184: R<2>;
	let mut v1242: R<4>;
	let mut v1243: R<2>;
	let mut v1244: R<2>;
	let mut v1247: R<2>;
	let mut v1248: R<2>;
	let mut v1249: R<2>;
	let mut v1250: R<2>;
	let mut v1255: R<4>;
	let mut v1256: R<2>;
	let mut v1257: R<2>;
	let mut v1258: bool;
	let mut v1261: R<2>;
	let mut v1262: R<2>;
	let mut v1158: R<2>;
	let mut v1160: R<2>;
	let mut v1161: R<2>;
	let mut v1163: R<2>;
	let mut v1164: R<2>;
	let mut v1166: R<2>;
	let mut v1167: R<2>;
	let mut v1172: R<2>;
	let mut v1175: R<2>;
	let mut v1189: R<2>;
	let mut v1190: R<2>;
	let mut v1191: R<2>;
	let mut v1192: R<2>;
	let mut v1193: R<2>;
	let mut v1194: R<2>;
	let mut v1195: R<2>;
	let mut v1301: R<2>;
	let mut v1302: R<2>;
	let mut v1303: R<2>;
	let mut v1304: R<2>;
	let mut v1305: R<2>;
	let mut v1306: R<2>;
	let mut v1307: bool;
	let mut v1263: R<2>;
	let mut v1265: R<2>;
	let mut v1268: R<2>;
	let mut v1269: R<2>;
	let mut v1272: R<2>;
	let mut v1284: R<4>;
	let mut v1285: R<4>;
	let mut v1292: R<4>;
	let mut v1293: R<4>;
	let mut v1298: R<2>;
	let mut v1299: bool;
	let mut v1176: R<2>;
	let mut v1177: R<2>;
	let mut v1178: R<2>;
	let mut v1311: R<2>;
	let mut v1314: R<2>;
	let mut v1315: R<2>;
	let mut v1316: R<2>;
	let mut v1317: bool;
	let mut v1337: u32;
	let mut v1320: R<2>;
	let mut v1323: R<2>;
	let mut v1324: bool;
	let mut v1327: R<2>;
	let mut v1328: R<2>;
	let mut v1331: R<2>;
	let mut v1334: R<2>;
	'b5: {
		v24 = k;
		v34 = R([vdupq_n_u32(0); 2]);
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
			v75 = i30aac0c55507e090(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v24, a0, a2);
			v77 = ceq_r(v75, splat(4294967295u32 as u32));
			v78 = and_r(v24, v77);
			v79 = bic_r(v24, v78);
			v80 = any(&v79);
			if v80 {
				v86 = add64(a0, splat64(176u64 as u64));
				v87 = lda_u32(v86, v79);
				v88 = iea3dc74fa5441a43(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v79, a0, v87, a2, splat(0u32 as u32));
				v89 = lda_u32(v86, v79);
				v90 = iea3dc74fa5441a43(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v79, a0, v89, a2, splat(1u32 as u32));
				v91 = lda_u32(v86, v79);
				v92 = iea3dc74fa5441a43(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v79, a0, v91, a2, splat(2u32 as u32));
				v93 = ia6c995a91332acf9(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v79, a0, a1, v88, v90);
				v95 = lda_u32(add64(a1, splat64(436u64 as u64)), v79);
				v96 = cat_w(v95, R([vdupq_n_u32(0); 2]));
				v98 = lda_u32(add64(a1, splat64(432u64 as u64)), v79);
				v99 = cat_w(v98, R([vdupq_n_u32(0); 2]));
				v101 = lda_u32(add64(a1, splat64(440u64 as u64)), v79);
				v102 = cat_w(v101, R([vdupq_n_u32(0); 2]));
				v103 = fla((cx.fp as u64).wrapping_add(12544), 4);
				v104 = ib2abe83acfb07c2a(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v79, a0, v88, v90, splat(if true { u32::MAX } else { 0 }), splat64((0i64 as i64) as u64), splat64((0i64 as i64) as u64));
				{ let i = words2(iota(0)); stj_u32(v79, v104, |j| (((cx.fp as u64).wrapping_add(12544)).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
				(v108, v109, v110, v111, v112, v113, v114, v115) = (v79, splat64((0i64 as i64) as u64), splat64((0i64 as i64) as u64), splat(if true { u32::MAX } else { 0 }), splat(0u32 as u32), splat(4294967295u32 as u32), splat(0u32 as u32), splat(4294967295u32 as u32));
				'l6: loop {
					'b11: {
						v116 = any(&v108);
						if v116 {
							v154 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((cx.fp as u64).wrapping_add(12544)) as *const u32).add(4 * r))));
							v156 = cne_r(v154, splat(4294967295u32 as u32));
							v157 = and_r(v108, v156);
							v158 = any(&v157);
							if v158 {
								v161 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((cx.fp as u64).wrapping_add(12544)) as *const u32).add(4 * r))));
								v162 = add64(a0, splat64(180u64 as u64));
								v163 = lda_u32(v162, v157);
								v164 = iea3dc74fa5441a43(Cx { fp: cx.fp.wrapping_add(28160), ..cx }, v157, a0, v163, v161, splat(2u32 as u32));
								v165 = bsl_w(v157, v164, v109);
								v166 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((cx.fp as u64).wrapping_add(12544)) as *const u32).add(4 * r))));
								v167 = lda_u32(v162, v157);
								v168 = iea3dc74fa5441a43(Cx { fp: cx.fp.wrapping_add(28160), ..cx }, v157, a0, v167, v166, splat(3u32 as u32));
								v169 = bsl_w(v157, v168, v110);
								v170 = bsl_r(v157, splat(if false { u32::MAX } else { 0 }), v111);
								v171 = lda_u32(v162, v157);
								v172 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((cx.fp as u64).wrapping_add(12544)) as *const u32).add(4 * r))));
								v173 = iea3dc74fa5441a43(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v157, a0, v171, v172, splat(4u32 as u32));
								v174 = i6b012d75c4015a4a(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v157, a1, v173);
								v176 = ceq_r(v174, R([vdupq_n_u32(0); 2]));
								v177 = and_r(v157, v176);
								v179 = bsl_r(v177, add_r(v112, splat(1u32 as u32)), v112);
								v180 = cgt_r(a3, splat(0u32 as u32));
								v183 = and_r(v180, ceq_r(v179, a3));
								v184 = and_r(v177, v183);
								v185 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((cx.fp as u64).wrapping_add(12544)) as *const u32).add(4 * r))));
								v186 = bsl_r(v184, v185, v113);
								v187 = bsl_r(v184, v114, v115);
								v189 = bsl_r(v157, add_r(v114, splat(1u32 as u32)), v114);
								v190 = bic_r(v157, v78);
								v191 = any(&v190);
								if v191 {
									v194 = ib2abe83acfb07c2a(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v190, a0, v88, v90, v170, v165, v169);
									{ let i = words2(iota(0)); stj_u32(v190, v194, |j| (((cx.fp as u64).wrapping_add(12544)).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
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
						v122 = ceq_r(v93, R([vdupq_n_u32(0); 2]));
						v125 = and_r(v122, ceq_r(a3, add_r(v118, splat(1u32 as u32))));
						v126 = ((-1i64 as i32) as i64);
						v127 = i5172cce9ff50334d(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v79, a0, v88, v90, splat64(v126 as u64), splat64(v126 as u64));
						v130 = add64(a1, cat_w(add_r(a4, splat(0u32 as u32)), R([vdupq_n_u32(0); 2])));
						sta_u32(v130, v79, (lo::<2, 4>(v88)));
						v135 = add64(a1, cat_w(add_r(a4, splat(4u32 as u32)), R([vdupq_n_u32(0); 2])));
						sta_u32(v135, v79, (lo::<2, 4>(v90)));
						v140 = add64(a1, cat_w(add_r(a4, splat(8u32 as u32)), R([vdupq_n_u32(0); 2])));
						v141 = lo::<2, 4>(v92);
						sta_u32(v140, v79, v141);
						v145 = add64(a1, cat_w(add_r(a4, splat(12u32 as u32)), R([vdupq_n_u32(0); 2])));
						v146 = add64(a0, splat64(204u64 as u64));
						v147 = lda_u32(v146, v79);
						v149 = ceq_r(v147, splat(4294967295u32 as u32));
						v150 = and_r(v79, v149);
						v151 = bic_r(v79, v150);
						v152 = any(&v151);
						if v152 {
							'b19: {
								v198 = lda_u32(v146, v151);
								v199 = (words2(v198)[first(&v151) & 7] as u32);
								v200 = ibb0d02865c0ffc7b(Cx { fp: cx.fp.wrapping_add(28672), ..cx }, v151, a0, v199, 0u32, v88);
								v202 = ceq_r(v200, splat(4294967295u32 as u32));
								v203 = bic_r(v151, v202);
								v204 = any(&v203);
								if v204 {
									v254 = lda_u32(v146, v203);
									v255 = iea3dc74fa5441a43(Cx { fp: cx.fp.wrapping_add(28672), ..cx }, v203, a0, v254, v200, splat(1u32 as u32));
									v257 = bsl_r(v203, (lo::<2, 4>(v255)), splat(4294967295u32 as u32));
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
						sta_u32(add64(a1, cat_w(add_r(a4, splat(16u32 as u32)), R([vdupq_n_u32(0); 2]))), v79, v119);
						v215 = add64(a1, cat_w(add_r(a4, splat(20u32 as u32)), R([vdupq_n_u32(0); 2])));
						v216 = v93;
						v217 = bic_r(v79, v216);
						v218 = v125;
						v219 = bic_r(v217, v218);
						sta_u32(v215, v79, bsl_r(v217, bsl_r(v219, splat(1u32 as u32), splat(2u32 as u32)), splat(0u32 as u32)));
						v225 = add64(a1, cat_w(add_r(a4, splat(24u32 as u32)), R([vdupq_n_u32(0); 2])));
						v226 = bic_r(v79, v218);
						sta_u32(v225, v79, add_r(v120, bsl_r(v226, splat(0u32 as u32), splat(1u32 as u32))));
						v232 = add64(a1, cat_w(add_r(a4, splat(28u32 as u32)), R([vdupq_n_u32(0); 2])));
						sta_u32(v232, v79, splat(0u32 as u32));
						sta_u32(add64(a1, cat_w(add_r(a4, splat(32u32 as u32)), R([vdupq_n_u32(0); 2]))), v79, v127);
						sta_u32(add64(a1, cat_w(add_r(a4, splat(36u32 as u32)), R([vdupq_n_u32(0); 2]))), v79, a2);
						sta_u32(add64(a1, cat_w(add_r(a4, splat(40u32 as u32)), R([vdupq_n_u32(0); 2]))), v79, a3);
						sta_u32(add64(a1, cat_w(add_r(a4, splat(44u32 as u32)), R([vdupq_n_u32(0); 2]))), v79, splat(0u32 as u32));
						{ let i = words2(iota(0)); stj_u32(v79, splat(0u32 as u32), |j| (((cx.fp as u64).wrapping_add(12544)).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
						v251 = and_r(v79, v218);
						v252 = any(&v251);
						if v252 {
							sta_u32(add64(a1, cat_w(add_r(a4, splat(48u32 as u32)), R([vdupq_n_u32(0); 2]))), v251, splat(7u32 as u32));
							sta_u32(add64(a1, cat_w(add_r(a4, splat(52u32 as u32)), R([vdupq_n_u32(0); 2]))), v251, v141);
							sta_u32(add64(a1, cat_w(add_r(a4, splat(56u32 as u32)), R([vdupq_n_u32(0); 2]))), v251, v127);
							sta_u32(add64(a1, cat_w(add_r(a4, splat(60u32 as u32)), R([vdupq_n_u32(0); 2]))), v251, splat(511u32 as u32));
							sta_u32(add64(a1, cat_w(add_r(a4, splat(64u32 as u32)), R([vdupq_n_u32(0); 2]))), v251, splat(4294967295u32 as u32));
							sta_u32(add64(a1, cat_w(add_r(a4, splat(68u32 as u32)), R([vdupq_n_u32(0); 2]))), v251, splat(4294967295u32 as u32));
							sta_u32(add64(a1, cat_w(add_r(a4, splat(72u32 as u32)), R([vdupq_n_u32(0); 2]))), v251, splat(0u32 as u32));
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
												v320 = ib7aa6c94f4ccedba(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v315, a0, v88, v90, splat64(v126 as u64), splat64(v126 as u64), splat64(((v301 as i64)) as u64));
												v322 = ceq_r(v320, splat(4294967295u32 as u32));
												v323 = and_r(v315, v322);
												v324 = bsl_r(v323, splat(8u32 as u32), v302);
												v325 = orr_r(v303, v323);
												v326 = bic_r(v315, v325);
												v327 = any(&v326);
												if v327 {
													'b46: {
														v330 = cat_w(v320, R([vdupq_n_u32(0); 2]));
														v331 = fla((cx.fp as u64).wrapping_add(14080), 8);
														v332 = i89ef7a4b27c0bae2(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v326, a0, v88, v330, v331);
														v334 = 20u32.wrapping_add(4u32.wrapping_mul(v301));
														v338 = add64(a1, cat_w(add_r(a4, splat(4u32.wrapping_mul(v334) as u32)), R([vdupq_n_u32(0); 2])));
														sta_u32(v338, v326, splat(0u32 as u32));
														v341 = ceq_r(v332, splat(1u32 as u32));
														v342 = and_r(v326, v341);
														v343 = bic_r(v326, v341);
														v344 = any(&v342);
														if v344 {
															v353 = ld64n((cx.fp as u64).wrapping_add(14080) as u64);
															v354 = i7a6e86366fb94f1f(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v342, a1, a4, splat(v334 as u32), v353);
															v356 = cne_r(v354, splat(4294967295u32 as u32));
															v357 = and_r(v342, v356);
															v358 = bic_r(v342, v356);
															v359 = bsl_r(v357, splat(3u32 as u32), v332);
															v365 = lda_u32(add64(a1, cat_w(add_r(a4, mul_r(splat(4u32 as u32), add_r(v354, splat(1u32 as u32)))), R([vdupq_n_u32(0); 2]))), v357);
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
														sta_u32(add64(a1, cat_w(add_r(a4, splat(4u32.wrapping_mul(v334.wrapping_add(1u32)) as u32)), R([vdupq_n_u32(0); 2]))), v383, v371);
														v410 = add64(a1, cat_w(add_r(a4, splat(4u32.wrapping_mul(v334.wrapping_add(2u32)) as u32)), R([vdupq_n_u32(0); 2])));
														v411 = ld64n((cx.fp as u64).wrapping_add(14080) as u64);
														sta_u32(v410, v383, (lo::<2, 4>(v411)));
														v418 = add64(a1, cat_w(add_r(a4, splat(4u32.wrapping_mul(v334.wrapping_add(3u32)) as u32)), R([vdupq_n_u32(0); 2])));
														v419 = ld64n((cx.fp as u64).wrapping_add(14080) as u64);
														sta_u32(v418, v383, (lo::<2, 4>(shr64(v419, (32u64 as u32) % 64))));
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
									sta_u32(add64(a1, cat_w(add_r(a4, splat(76u32 as u32)), R([vdupq_n_u32(0); 2]))), v310, v308);
									v436 = bsl_r(v310, add_r(splat(12u32 as u32), add_r(splat(8u32 as u32), mul_r(splat(4u32 as u32), v127))), splat(12u32 as u32));
									{ let i = words2(iota(0)); stj_u32(v310, splat(1u32 as u32), |j| (((cx.fp as u64).wrapping_add(12544)).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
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
																		v543 = lda_u32(add64(a5, cat_w(add_r(a7, splat(4u32.wrapping_mul(v509) as u32)), R([vdupq_n_u32(0); 2]))), v537);
																		v544 = any(&v538);
																		if v544 {
																			v550 = if60de481ef1e3d71(Cx { fp: cx.fp.wrapping_add(29184), ..cx }, v538, a0, v88, v90, splat(v509 as u32));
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
																				v567 = ib2abe83acfb07c2a(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v530, a0, v88, v90, splat(if true { u32::MAX } else { 0 }), splat64((0i64 as i64) as u64), splat64((0i64 as i64) as u64));
																				v576 = v567;
																				break 'b126;
																			} else {
																				v569 = add64(a0, splat64(180u64 as u64));
																				v570 = lda_u32(v569, v530);
																				v571 = iea3dc74fa5441a43(Cx { fp: cx.fp.wrapping_add(28160), ..cx }, v530, a0, v570, v511, splat(2u32 as u32));
																				v572 = lda_u32(v569, v530);
																				v573 = iea3dc74fa5441a43(Cx { fp: cx.fp.wrapping_add(28160), ..cx }, v530, a0, v572, v511, splat(3u32 as u32));
																				v574 = ib2abe83acfb07c2a(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v530, a0, v88, v90, splat(if false { u32::MAX } else { 0 }), v571, v573);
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
																		v579 = ic0a4bdc203904b83(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v564, a0, a1, a4, v446, v88, v90, a5, a7, v509, v558, v93, v125, v92);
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
														v603 = and_r(v600, ceq_r(v516, R([vdupq_n_u32(0); 2])));
														v604 = and_r(v515, v603);
														v605 = any(&v604);
														if v605 {
															'b134: {
																v629 = add64(a0, splat64(180u64 as u64));
																v630 = lda_u32(v629, v604);
																v631 = cne_r(a7, splat(4294967295u32 as u32));
																v634 = and_r(v631, clt_r(v598, splat(64u32 as u32)));
																v635 = and_r(v604, v634);
																v636 = bic_r(v604, v634);
																v641 = lda_u32(add64(a5, cat_w(add_r(a7, mul_r(splat(4u32 as u32), v598)), R([vdupq_n_u32(0); 2]))), v635);
																v642 = any(&v636);
																if v642 {
																	v645 = if60de481ef1e3d71(Cx { fp: cx.fp.wrapping_add(29184), ..cx }, v636, a0, v88, v90, v598);
																	v646 = bsl_r(v636, v645, v641);
																	v649 = v646;
																	break 'b134;
																} else {
																	v649 = v641;
																	break 'b134;
																}
															}
															v650 = iea3dc74fa5441a43(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v604, a0, v630, v649, splat(4u32 as u32));
															v651 = ne64(v650, v96);
															v653 = and_r(v651, ne64(v650, v99));
															v656 = and_r(v653, ne64(v650, v102));
															v657 = and_r(v604, v656);
															v658 = any(&v657);
															if v658 {
																v660 = bsl_r(v657, splat(4294967295u32 as u32), v598);
																(v663, v664, v665) = (v657, 0u32, v660);
																'l146: loop {
																	v666 = any(&v663);
																	if v666 {
																		'b162: {
																			v668 = (v664 < 64u32);
																			if v668 {
																				v672 = bsl_r(v663, ceq_r(v665, splat(4294967295u32 as u32)), splat(if v668 { u32::MAX } else { 0 }));
																				v675 = v672;
																				break 'b162;
																			} else {
																				v675 = splat(if v668 { u32::MAX } else { 0 });
																				break 'b162;
																			}
																		}
																		v676 = v675;
																		v677 = and_r(v663, v676);
																		v678 = any(&v677);
																		if v678 {
																			'b181: {
																				v683 = lda_u8(add64(a5, cat_w(add_r(a6, splat(v664 as u32)), R([vdupq_n_u32(0); 2]))), v677);
																				v684 = v683;
																				v685 = clt_r(v684, v120);
																				v686 = v685;
																				v687 = and_r(v677, v686);
																				v688 = bic_r(v677, v686);
																				v689 = any(&v687);
																				if v689 {
																					'b187: {
																						v692 = lda_u32(v629, v687);
																						v695 = and_r(v631, clt_r(v684, splat(64u32 as u32)));
																						v696 = and_r(v687, v695);
																						v697 = bic_r(v687, v695);
																						v702 = lda_u32(add64(a5, cat_w(add_r(a7, mul_r(splat(4u32 as u32), v684)), R([vdupq_n_u32(0); 2]))), v696);
																						v703 = any(&v697);
																						if v703 {
																							v725 = if60de481ef1e3d71(Cx { fp: cx.fp.wrapping_add(29184), ..cx }, v697, a0, v88, v90, v684);
																							v726 = bsl_r(v697, v725, v702);
																							v729 = v726;
																							break 'b187;
																						} else {
																							v729 = v702;
																							break 'b187;
																						}
																					}
																					v730 = iea3dc74fa5441a43(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v687, a0, v692, v729, splat(4u32 as u32));
																					v706 = v730;
																					break 'b181;
																				} else {
																					v706 = splat64(v43 as u64);
																					break 'b181;
																				}
																			}
																			v707 = bsl_w(v688, v96, v706);
																			v712 = and_r(v685, eq64(and_r(shrv64(v445, and_r(lo::<2, 4>(cat_w(v683, R([vdupq_n_u32(0); 2]))), splat(63))), splat64(1u64 as u64)), splat64(0u64 as u64)));
																			v714 = and_r(v712, ne64(v707, v96));
																			v716 = and_r(v714, ne64(v707, v99));
																			v719 = and_r(v716, ne64(v707, v102));
																			v720 = and_r(v677, v719);
																			v721 = bsl_r(v720, v684, v665);
																			v722 = bic_r(v677, v447);
																			v723 = any(&v722);
																			if v723 {
																				v732 = v664.wrapping_add(1u32);
																				(v663, v664, v665) = (v722, v732, v721);
																				continue 'l146;
																			} else {
																				v483 = v721;
																				break 'b63;
																			}
																		} else {
																			v483 = v665;
																			break 'b63;
																		}
																	} else {
																		v483 = v665;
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
											v487 = bsl_w(v462, orr_r(v445, shlv64(splat64(1u64 as u64), and_r(lo::<2, 4>(cat_w(v483, R([vdupq_n_u32(0); 2]))), splat(63)))), v445);
											v488 = cne_r(a7, splat(4294967295u32 as u32));
											v491 = and_r(v488, clt_r(v483, splat(64u32 as u32)));
											v492 = and_r(v462, v491);
											v493 = bic_r(v462, v491);
											v498 = lda_u32(add64(a5, cat_w(add_r(a7, mul_r(splat(4u32 as u32), v483)), R([vdupq_n_u32(0); 2]))), v492);
											v499 = any(&v493);
											if v499 {
												v735 = if60de481ef1e3d71(Cx { fp: cx.fp.wrapping_add(29184), ..cx }, v493, a0, v88, v90, v483);
												v736 = bsl_r(v493, v735, v498);
												v739 = v736;
												break 'b71;
											} else {
												v739 = v498;
												break 'b71;
											}
										}
										'b84: {
											v740 = fla((cx.fp as u64).wrapping_add(14080), 8);
											v741 = add64(a0, splat64(180u64 as u64));
											v742 = lda_u32(v741, v462);
											v743 = iea3dc74fa5441a43(Cx { fp: cx.fp.wrapping_add(28160), ..cx }, v462, a0, v742, v739, splat(2u32 as u32));
											{ let i = words2(iota(0)); stj_u64(v462, v743, |j| (((cx.fp as u64).wrapping_add(14080)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
											v745 = lda_u32(v741, v462);
											v746 = iea3dc74fa5441a43(Cx { fp: cx.fp.wrapping_add(28160), ..cx }, v462, a0, v745, v739, splat(3u32 as u32));
											v747 = lda_u32(v741, v462);
											v748 = iea3dc74fa5441a43(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v462, a0, v747, v739, splat(4u32 as u32));
											v749 = lda_u32(v741, v462);
											v750 = iea3dc74fa5441a43(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v462, a0, v749, v739, splat(5u32 as u32));
											v751 = ibeff58bdef5067c3(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v462, a0, v88, v90, a5, a7, v483, v739);
											v753 = eq64(v748, v102);
											v754 = and_r(v462, v753);
											v755 = any(&v754);
											if v755 {
												v757 = fla((cx.fp as u64).wrapping_add(15360), 4);
												{ let i = words2(iota(0)); stj_u32(v754, v446, |j| (((cx.fp as u64).wrapping_add(15360)).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
												v759 = ibffa1d06061079e7(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v754, a0, a1, a4, v446, v88, v90, v739, v103, v757);
												v761 = cne_r(v759, splat(0u32 as u32));
												v762 = and_r(v754, v761);
												v763 = bsl_r(v762, v759, v448);
												v764 = orr_r(v447, v762);
												v765 = bic_r(v754, v764);
												v766 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((cx.fp as u64).wrapping_add(15360)) as *const u32).add(4 * r))));
												v767 = bsl_r(v765, v766, v446);
												(v770, v771, v772, v773) = (v765, v764, v767, v763);
												break 'b84;
											} else {
												(v770, v771, v772, v773) = (v34, v447, v446, v448);
												break 'b84;
											}
										}
										'b104: {
											v774 = bic_r(v462, v770);
											v775 = bic_r(v774, v771);
											v776 = any(&v775);
											if v776 {
												'b113: {
													if v466 {
														v790 = bsl_r(v775, cne_r(v121, splat(4294967295u32 as u32)), splat(if v466 { u32::MAX } else { 0 }));
														v793 = v790;
														break 'b113;
													} else {
														v793 = splat(if v466 { u32::MAX } else { 0 });
														break 'b113;
													}
												}
												v794 = ceq_r(v121, splat(4294967295u32 as u32));
												v795 = eq64(v748, v96);
												v797 = orr_r(v794, v795);
												v798 = bic_r(v775, v797);
												v799 = v793;
												v800 = bic_r(v798, v799);
												v802 = clt_r(v483, v119);
												v803 = bic_r(v800, v802);
												v806 = bsl_r(v798, bsl_r(v800, bsl_r(v803, splat(3u32 as u32), splat(4u32 as u32)), splat(2u32 as u32)), splat(0u32 as u32));
												(v808, v809, v810, v811, v812, v813, v814) = (v775, 0u32, v773, v771, splat(if false { u32::MAX } else { 0 }), splat(if false { u32::MAX } else { 0 }), v450);
												'l125: loop {
													'b137: {
														v815 = any(&v808);
														if v815 {
															v826 = clt_r(splat(v809 as u32), v751);
															v827 = and_r(v808, v826);
															v828 = any(&v827);
															if v828 {
																'b149: {
																	v831 = fla((cx.fp as u64).wrapping_add(16640), 8);
																	v832 = i03b982f79528b0af(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v827, a0, v88, v90, a5, a7, v483, v739, splat(v809 as u32), v831);
																	v833 = ceq_r(v832, splat(0u32 as u32));
																	v836 = orr_r(v833, ceq_r(v832, splat(254u32 as u32)));
																	v837 = and_r(v827, v836);
																	v838 = bsl_r(v837, splat(8u32 as u32), v810);
																	v839 = orr_r(v811, v837);
																	v840 = bic_r(v827, v839);
																	v841 = any(&v840);
																	if v841 {
																		'b154: {
																			v844 = ceq_r(v832, splat(1u32 as u32));
																			v845 = v844;
																			v846 = and_r(v840, v845);
																			v847 = any(&v846);
																			if v847 {
																				v853 = ld64n((cx.fp as u64).wrapping_add(16640) as u64);
																				v854 = i7a6e86366fb94f1f(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v846, a1, a4, v772, v853);
																				v856 = bsl_r(v846, ceq_r(v854, splat(4294967295u32 as u32)), v844);
																				v859 = v856;
																				break 'b154;
																			} else {
																				v859 = v844;
																				break 'b154;
																			}
																		}
																		v860 = v859;
																		v861 = and_r(v840, v860);
																		v862 = bsl_r(v861, splat(if true { u32::MAX } else { 0 }), v812);
																		v864 = ceq_r(v832, splat(6u32 as u32));
																		v865 = and_r(v840, v864);
																		v866 = bsl_r(v865, splat(if true { u32::MAX } else { 0 }), v813);
																		(v850, v851) = (v862, v866);
																		break 'b149;
																	} else {
																		(v850, v851) = (v812, v813);
																		break 'b149;
																	}
																}
																if v841 {
																	v868 = v809.wrapping_add(1u32);
																	(v808, v809, v810, v811, v812, v813, v814) = (v840, v868, v838, v839, v850, v851, v832);
																	continue 'l125;
																} else {
																	(v817, v818, v819, v820, v821) = (v839, v838, v850, v851, v832);
																	break 'b137;
																}
															} else {
																(v817, v818, v819, v820, v821) = (v811, v810, v812, v813, v814);
																break 'b137;
															}
														} else {
															(v817, v818, v819, v820, v821) = (v811, v810, v812, v813, v814);
															break 'b137;
														}
													}
													v822 = bic_r(v775, v817);
													v823 = any(&v822);
													if v823 {
														'b157: {
															v871 = v795;
															v872 = bic_r(v822, v871);
															v873 = any(&v872);
															if v873 {
																v876 = i068f0b70d8ae3707(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v872, a1, v750, v751);
																v877 = bsl_r(v872, v876, splat(4294967295u32 as u32));
																v880 = v877;
																break 'b157;
															} else {
																v880 = splat(4294967295u32 as u32);
																break 'b157;
															}
														}
														'b164: {
															v881 = and_r(v822, v871);
															v882 = any(&v881);
															if v882 {
																(v891, v892, v893) = (v881, 0u32, splat(4294967295u32 as u32));
																'l163: loop {
																	'b175: {
																		v894 = any(&v891);
																		if v894 {
																			'b182: {
																				v915 = (v892 < 6u32);
																				if v915 {
																					v919 = bsl_r(v891, ceq_r(v893, splat(4294967295u32 as u32)), splat(if v915 { u32::MAX } else { 0 }));
																					v922 = v919;
																					break 'b182;
																				} else {
																					v922 = splat(if v915 { u32::MAX } else { 0 });
																					break 'b182;
																				}
																			}
																			v923 = v922;
																			v924 = and_r(v891, v923);
																			v925 = any(&v924);
																			if v925 {
																				'b205: {
																					v931 = add64(a1, splat64(((320u32.wrapping_add(4u32.wrapping_mul(7u32.wrapping_add(v892))) as u64)) as u64));
																					v932 = lda_u32(v931, v924);
																					v934 = ne64(cat_w(v932, R([vdupq_n_u32(0); 2])), splat64((0i64 as i64) as u64));
																					v935 = v934;
																					v936 = and_r(v924, v935);
																					v937 = any(&v936);
																					if v937 {
																						v940 = lda_u32(v931, v936);
																						v943 = bsl_r(v936, eq64(cat_w(v940, R([vdupq_n_u32(0); 2])), v750), v934);
																						v946 = v943;
																						break 'b205;
																					} else {
																						v946 = v934;
																						break 'b205;
																					}
																				}
																				v947 = v946;
																				v948 = and_r(v924, v947);
																				v949 = bsl_r(v948, splat(v892 as u32), v893);
																				v950 = bic_r(v924, v817);
																				v951 = any(&v950);
																				if v951 {
																					v953 = v892.wrapping_add(1u32);
																					(v891, v892, v893) = (v950, v953, v949);
																					continue 'l163;
																				} else {
																					v896 = v949;
																					break 'b175;
																				}
																			} else {
																				v896 = v893;
																				break 'b175;
																			}
																		} else {
																			v896 = v893;
																			break 'b175;
																		}
																	}
																	v897 = bic_r(v881, v817);
																	v899 = ceq_r(v896, splat(4294967295u32 as u32));
																	v900 = and_r(v897, v899);
																	v901 = bsl_r(v900, splat(7u32 as u32), v818);
																	v902 = orr_r(v817, v900);
																	v903 = bic_r(v897, v770);
																	v904 = bic_r(v903, v902);
																	v906 = orr_r(v819, v820);
																	v907 = and_r(v904, v906);
																	v908 = bsl_r(v907, splat(5u32 as u32), v901);
																	v909 = orr_r(v902, v907);
																	v910 = bic_r(v904, v770);
																	v911 = bic_r(v910, v909);
																	v912 = bsl_r(v911, splat(5u32 as u32), v449);
																	v913 = bsl_r(v911, v896, v821);
																	(v886, v887, v888, v889) = (v908, v909, v912, v913);
																	break 'b164;
																}
															} else {
																(v886, v887, v888, v889) = (v818, v817, v449, v821);
																break 'b164;
															}
														}
														'b178: {
															if v873 {
																v957 = eq64(v748, v99);
																v958 = and_r(v872, v957);
																v959 = bic_r(v872, v957);
																v962 = and_r(ceq_r(v793, R([vdupq_n_u32(0); 2])), v819);
																v963 = and_r(v958, v962);
																v964 = bsl_r(v963, splat(4u32 as u32), v886);
																v965 = orr_r(v887, v963);
																v966 = bic_r(v958, v770);
																v967 = bic_r(v966, v965);
																v968 = bic_r(v967, v799);
																v970 = bsl_r(v967, bsl_r(v968, splat(4u32 as u32), splat(1u32 as u32)), v888);
																v972 = ceq_r(v880, splat(4294967295u32 as u32));
																v973 = bic_r(v967, v972);
																v975 = bsl_r(v967, bsl_r(v973, v880, splat(255u32 as u32)), v889);
																v976 = bsl_r(v967, splat(1u32 as u32), splat(0u32 as u32));
																v977 = any(&v959);
																if v977 {
																	'b194: {
																		v989 = and_r(v820, v122);
																		v992 = orr_r(v819, and_r(v989, ceq_r(v125, R([vdupq_n_u32(0); 2]))));
																		v993 = v992;
																		v994 = bic_r(v959, v993);
																		v995 = any(&v994);
																		if v995 {
																			'b201: {
																				v998 = v122;
																				v999 = and_r(v994, v998);
																				v1000 = any(&v999);
																				if v1000 {
																					'b206: {
																						v1017 = eq64(v750, v92);
																						v1018 = v1017;
																						v1019 = bic_r(v999, v1018);
																						v1020 = any(&v1019);
																						if v1020 {
																							v1026 = ifcbdc6c7cd943401(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v1019, a0, v750);
																							v1027 = bsl_r(v1019, v1026, v1017);
																							v1030 = v1027;
																							break 'b206;
																						} else {
																							v1030 = v1017;
																							break 'b206;
																						}
																					}
																					v1031 = bsl_r(v999, v1030, v122);
																					v1023 = v1031;
																					break 'b201;
																				} else {
																					v1023 = v122;
																					break 'b201;
																				}
																			}
																			v1024 = bsl_r(v994, v1023, v992);
																			v1003 = v1024;
																			break 'b194;
																		} else {
																			v1003 = v992;
																			break 'b194;
																		}
																	}
																	v1006 = orr_r(v793, and_r(v1003, v451));
																	v1007 = bic_r(v959, v1006);
																	v1008 = v1003;
																	v1009 = bic_r(v1007, v1008);
																	v1012 = bsl_r(v959, bsl_r(v1007, bsl_r(v1009, splat(3u32 as u32), splat(2u32 as u32)), splat(1u32 as u32)), v970);
																	v1013 = bic_r(v959, v972);
																	v1015 = bsl_r(v959, bsl_r(v1013, v880, splat(255u32 as u32)), v975);
																	(v980, v981, v982, v983, v984) = (v965, v1012, v1015, v976, v964);
																	break 'b178;
																} else {
																	(v980, v981, v982, v983, v984) = (v965, v970, v975, v976, v964);
																	break 'b178;
																}
															} else {
																(v980, v981, v982, v983, v984) = (v887, v888, v889, splat(0u32 as u32), v886);
																break 'b178;
															}
														}
														v985 = bic_r(v822, v770);
														v986 = bic_r(v985, v980);
														v987 = any(&v986);
														if v987 {
															'b204: {
																v1033 = ceq_r(v981, splat(1u32 as u32));
																v1036 = orr_r(v1033, ceq_r(v981, splat(2u32 as u32)));
																v1037 = and_r(v986, v1036);
																v1038 = any(&v1037);
																if v1038 {
																	'b207: {
																		v1042 = ceq_r(v880, splat(4294967295u32 as u32));
																		v1043 = bic_r(v1037, v1042);
																		v1044 = any(&v1043);
																		if v1044 {
																			v1100 = ceq_r(v880, splat(2u32 as u32));
																			v1101 = bic_r(v1043, v1100);
																			v1103 = ceq_r(v880, splat(3u32 as u32));
																			v1104 = bic_r(v1101, v1103);
																			v1106 = ceq_r(v880, splat(6u32 as u32));
																			v1107 = bic_r(v1104, v1106);
																			v1111 = bsl_r(v1043, bsl_r(v1101, bsl_r(v1104, bsl_r(v1107, splat(1u32 as u32), splat(4294967295u32 as u32)), splat(2u32 as u32)), splat(3u32 as u32)), splat(4294967295u32 as u32));
																			v1114 = v1111;
																			break 'b207;
																		} else {
																			v1114 = splat(4294967295u32 as u32);
																			break 'b207;
																		}
																	}
																	'b217: {
																		v1116 = cne_r(v1114, splat(4294967295u32 as u32));
																		v1117 = and_r(v1037, v1116);
																		v1118 = any(&v1117);
																		if v1118 {
																			v1120 = fla((cx.fp as u64).wrapping_add(18432), 8);
																			v1121 = i03b982f79528b0af(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v1117, a0, v88, v90, a5, a7, v483, v739, v1114, v1120);
																			v1123 = ceq_r(v1121, splat(1u32 as u32));
																			v1124 = and_r(v1117, v1123);
																			v1125 = any(&v1124);
																			if v1125 {
																				v1135 = ld64n((cx.fp as u64).wrapping_add(18432) as u64);
																				v1136 = i7a6e86366fb94f1f(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v1124, a1, a4, v772, v1135);
																				v1138 = cne_r(v1136, splat(4294967295u32 as u32));
																				v1139 = and_r(v1124, v1138);
																				v1140 = any(&v1139);
																				if v1140 {
																					'b233: {
																						v1148 = lda_u32(add64(a1, cat_w(add_r(a4, mul_r(splat(4u32 as u32), add_r(v1136, splat(1u32 as u32)))), R([vdupq_n_u32(0); 2]))), v1139);
																						v1150 = and_r(R(core::array::from_fn(|r| vshlq_u32(v1148.0[r], vdupq_n_s32(-(((8u32 as u32) % 32) as i32))))), splat(255u32 as u32));
																						v1151 = clt_r(v1150, splat(6u32 as u32));
																						v1152 = v1151;
																						v1153 = and_r(v1139, v1152);
																						v1154 = any(&v1153);
																						if v1154 {
																							v1158 = and_r(R(core::array::from_fn(|r| vshlq_u32(v1148.0[r], vdupq_n_s32(-(((16u32 as u32) % 32) as i32))))), splat(255u32 as u32));
																							v1160 = ceq_r(v1150, splat(2u32 as u32));
																							v1161 = bic_r(v1153, v1160);
																							v1163 = ceq_r(v1150, splat(3u32 as u32));
																							v1164 = bic_r(v1161, v1163);
																							v1166 = ceq_r(v1150, splat(6u32 as u32));
																							v1167 = bic_r(v1164, v1166);
																							v1172 = bsl_r(v1153, ceq_r(v1158, bsl_r(v1161, bsl_r(v1164, bsl_r(v1167, splat(1u32 as u32), splat(4294967295u32 as u32)), splat(2u32 as u32)), splat(3u32 as u32))), v1151);
																							v1175 = v1172;
																							break 'b233;
																						} else {
																							v1175 = v1151;
																							break 'b233;
																						}
																					}
																					v1176 = v1175;
																					v1177 = and_r(v1139, v1176);
																					v1178 = bsl_r(v1177, v1148, splat(4294967295u32 as u32));
																					v1128 = v1178;
																					break 'b217;
																				} else {
																					v1128 = splat(4294967295u32 as u32);
																					break 'b217;
																				}
																			} else {
																				v1128 = splat(4294967295u32 as u32);
																				break 'b217;
																			}
																		} else {
																			v1128 = splat(4294967295u32 as u32);
																			break 'b217;
																		}
																	}
																	'b229: {
																		v1130 = cne_r(v1128, splat(4294967295u32 as u32));
																		v1131 = and_r(v1037, v1130);
																		v1132 = bic_r(v1037, v1130);
																		v1133 = any(&v1131);
																		if v1133 {
																			v1181 = bsl_r(v1131, and_r(v1128, splat(255u32 as u32)), splat(255u32 as u32));
																			v1184 = v1181;
																			break 'b229;
																		} else {
																			v1184 = splat(255u32 as u32);
																			break 'b229;
																		}
																	}
																	v1189 = orr_r(ceq_r(and_r(v93, ceq_r(v880, splat(6u32 as u32))), R([vdupq_n_u32(0); 2])), v793);
																	v1190 = and_r(v1132, v1189);
																	v1191 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((cx.fp as u64).wrapping_add(12544)) as *const u32).add(4 * r))));
																	v1192 = bsl_r(v1190, v1191, splat(4294967295u32 as u32));
																	v1193 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((cx.fp as u64).wrapping_add(12544)) as *const u32).add(4 * r))));
																	v1194 = bsl_r(v1190, v1193, v1184);
																	v1195 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((cx.fp as u64).wrapping_add(12544)) as *const u32).add(4 * r))));
																	{ let i = words2(iota(0)); stj_u32(v1190, add_r(v1195, splat(1u32 as u32)), |j| (((cx.fp as u64).wrapping_add(12544)).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
																	(v1047, v1048) = (v1192, v1194);
																	break 'b204;
																} else {
																	(v1047, v1048) = (splat(4294967295u32 as u32), splat(255u32 as u32));
																	break 'b204;
																}
															}
															sta_u32(add64(a1, cat_w(add_r(a4, mul_r(splat(4u32 as u32), v772)), R([vdupq_n_u32(0); 2]))), v986, v981);
															v1058 = add64(a1, cat_w(add_r(a4, mul_r(splat(4u32 as u32), add_r(v772, splat(1u32 as u32)))), R([vdupq_n_u32(0); 2])));
															sta_u32(v1058, v986, (lo::<2, 4>(v750)));
															sta_u32(add64(a1, cat_w(add_r(a4, mul_r(splat(4u32 as u32), add_r(v772, splat(2u32 as u32)))), R([vdupq_n_u32(0); 2]))), v986, v751);
															v1071 = add64(a1, cat_w(add_r(a4, mul_r(splat(4u32 as u32), add_r(v772, splat(3u32 as u32)))), R([vdupq_n_u32(0); 2])));
															v1073 = orr_r(v982, R(core::array::from_fn(|r| vshlq_u32(v806.0[r], vdupq_n_s32((((8u32 as u32) % 32) as i32))))));
															sta_u32(v1071, v986, orr_r(v1073, R(core::array::from_fn(|r| vshlq_u32(v983.0[r], vdupq_n_s32((((16u32 as u32) % 32) as i32)))))));
															v1081 = add64(a1, cat_w(add_r(a4, mul_r(splat(4u32 as u32), add_r(v772, splat(4u32 as u32)))), R([vdupq_n_u32(0); 2])));
															v1082 = ld64n((cx.fp as u64).wrapping_add(14080) as u64);
															sta_u32(v1081, v986, (lo::<2, 4>(v1082)));
															v1089 = add64(a1, cat_w(add_r(a4, mul_r(splat(4u32 as u32), add_r(v772, splat(5u32 as u32)))), R([vdupq_n_u32(0); 2])));
															sta_u32(v1089, v986, (lo::<2, 4>(v746)));
															sta_u32(add64(a1, cat_w(add_r(a4, mul_r(splat(4u32 as u32), add_r(v772, splat(6u32 as u32)))), R([vdupq_n_u32(0); 2]))), v986, v1047);
															(v1199, v1200, v1201) = (v986, 0u32, splat(0u32 as u32));
															'l208: loop {
																'b220: {
																	v1202 = any(&v1199);
																	if v1202 {
																		v1221 = clt_r(splat(v1200 as u32), v751);
																		v1222 = and_r(v1199, v1221);
																		v1223 = any(&v1222);
																		if v1223 {
																			'b232: {
																				v1226 = fla((cx.fp as u64).wrapping_add(18432), 8);
																				v1227 = i03b982f79528b0af(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v1222, a0, v88, v90, a5, a7, v483, v739, splat(v1200 as u32), v1226);
																				v1228 = add_r(v772, splat(8u32 as u32));
																				v1230 = add_r(v1228, splat(4u32.wrapping_mul(v1200) as u32));
																				v1234 = add64(a1, cat_w(add_r(a4, mul_r(splat(4u32 as u32), v1230)), R([vdupq_n_u32(0); 2])));
																				sta_u32(v1234, v1222, splat(0u32 as u32));
																				v1237 = ceq_r(v1227, splat(1u32 as u32));
																				v1238 = and_r(v1222, v1237);
																				v1239 = any(&v1238);
																				if v1239 {
																					v1242 = ld64n((cx.fp as u64).wrapping_add(18432) as u64);
																					v1243 = i7a6e86366fb94f1f(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v1238, a1, a4, v1230, v1242);
																					v1244 = cne_r(v1243, splat(4294967295u32 as u32));
																					v1247 = and_r(v1244, cge_r(v1243, v772));
																					v1248 = and_r(v1238, v1247);
																					v1249 = bic_r(v1238, v1247);
																					v1250 = bsl_r(v1248, splat(3u32 as u32), v1227);
																					v1255 = add64(a1, cat_w(add_r(a4, mul_r(splat(4u32 as u32), add_r(v1243, splat(1u32 as u32)))), R([vdupq_n_u32(0); 2])));
																					v1256 = lda_u32(v1255, v1248);
																					v1257 = bsl_r(v1248, v1256, splat(0u32 as u32));
																					v1258 = any(&v1249);
																					if v1258 {
																						v1301 = v1244;
																						v1302 = and_r(v1249, v1301);
																						v1303 = bic_r(v1249, v1301);
																						v1304 = bsl_r(v1302, splat(2u32 as u32), v1250);
																						v1305 = lda_u32(v1255, v1302);
																						v1306 = bsl_r(v1302, v1305, v1257);
																						v1307 = any(&v1303);
																						if v1307 {
																							'b240: {
																								v1311 = and_r(v93, cne_r(v880, splat(4294967295u32 as u32)));
																								v1314 = and_r(v1311, splat(if ((v1200 == 0u32)) { u32::MAX } else { 0 }));
																								v1315 = and_r(v1303, v1314);
																								v1316 = bic_r(v1303, v1314);
																								v1317 = any(&v1315);
																								if v1317 {
																									v1320 = bsl_r(v1315, splat(65535u32 as u32), v1306);
																									v1323 = v1320;
																									break 'b240;
																								} else {
																									v1323 = v1306;
																									break 'b240;
																								}
																							}
																							v1324 = any(&v1316);
																							if v1324 {
																								v1327 = ceq_r(v880, splat(4294967295u32 as u32));
																								v1328 = bic_r(v1316, v1327);
																								v1331 = orr_r(v1048, R(core::array::from_fn(|r| vshlq_u32(bsl_r(v1328, v880, splat(254u32 as u32)).0[r], vdupq_n_s32((((8u32 as u32) % 32) as i32))))));
																								v1334 = bsl_r(v1316, orr_r(v1331, splat(v1200.wrapping_shl(16u32 as u32) as u32)), v1323);
																								(v1261, v1262) = (v1304, v1334);
																								break 'b232;
																							} else {
																								(v1261, v1262) = (v1304, v1323);
																								break 'b232;
																							}
																						} else {
																							(v1261, v1262) = (v1304, v1306);
																							break 'b232;
																						}
																					} else {
																						(v1261, v1262) = (v1250, v1257);
																						break 'b232;
																					}
																				} else {
																					(v1261, v1262) = (v1227, splat(0u32 as u32));
																					break 'b232;
																				}
																			}
																			v1263 = ceq_r(v1261, splat(2u32 as u32));
																			v1265 = orr_r(v1263, ceq_r(v1261, splat(4u32 as u32)));
																			v1268 = orr_r(v1265, ceq_r(v1261, splat(5u32 as u32)));
																			v1269 = and_r(v1222, v1268);
																			v1272 = bsl_r(v1269, orr_r(v1201, splat(1u32.wrapping_shl(v1200 as u32) as u32)), v1201);
																			sta_u32(v1234, v1222, v1261);
																			sta_u32(add64(a1, cat_w(add_r(a4, mul_r(splat(4u32 as u32), add_r(v1230, splat(1u32 as u32)))), R([vdupq_n_u32(0); 2]))), v1222, v1262);
																			v1284 = add64(a1, cat_w(add_r(a4, mul_r(splat(4u32 as u32), add_r(v1230, splat(2u32 as u32)))), R([vdupq_n_u32(0); 2])));
																			v1285 = ld64n((cx.fp as u64).wrapping_add(18432) as u64);
																			sta_u32(v1284, v1222, (lo::<2, 4>(v1285)));
																			v1292 = add64(a1, cat_w(add_r(a4, mul_r(splat(4u32 as u32), add_r(v1230, splat(3u32 as u32)))), R([vdupq_n_u32(0); 2])));
																			v1293 = ld64n((cx.fp as u64).wrapping_add(18432) as u64);
																			sta_u32(v1292, v1222, (lo::<2, 4>(shr64(v1293, (32u64 as u32) % 64))));
																			v1298 = bic_r(v1222, v980);
																			v1299 = any(&v1298);
																			if v1299 {
																				v1337 = v1200.wrapping_add(1u32);
																				(v1199, v1200, v1201) = (v1298, v1337, v1272);
																				continue 'l208;
																			} else {
																				v1204 = v1272;
																				break 'b220;
																			}
																		} else {
																			v1204 = v1201;
																			break 'b220;
																		}
																	} else {
																		v1204 = v1201;
																		break 'b220;
																	}
																}
																sta_u32(add64(a1, cat_w(add_r(a4, mul_r(splat(4u32 as u32), add_r(v772, splat(7u32 as u32)))), R([vdupq_n_u32(0); 2]))), v986, v1204);
																v1214 = bsl_r(v986, add_r(v772, add_r(splat(8u32 as u32), mul_r(splat(4u32 as u32), v751))), v772);
																v1216 = ne64(v748, v96);
																v1217 = and_r(v986, v1216);
																v1218 = bsl_r(v1217, splat(if false { u32::MAX } else { 0 }), v451);
																(v780, v781, v782, v783, v784, v785) = (v980, v1214, v984, v981, v982, v1218);
																break 'b104;
															}
														} else {
															(v780, v781, v782, v783, v784, v785) = (v980, v772, v984, v981, v982, v451);
															break 'b104;
														}
													} else {
														(v780, v781, v782, v783, v784, v785) = (v817, v772, v818, v449, v821, v451);
														break 'b104;
													}
												}
											} else {
												(v780, v781, v782, v783, v784, v785) = (v771, v772, v773, v449, v450, v451);
												break 'b104;
											}
										}
										v786 = bic_r(v462, v780);
										v787 = any(&v786);
										if v787 {
											v1340 = v444.wrapping_add(1u32);
											(v443, v444, v445, v446, v447, v448, v449, v450, v451) = (v786, v1340, v487, v781, v780, v782, v783, v784, v785);
											continue 'l31;
										} else {
											(v454, v455, v456) = (v780, v781, v782);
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
									v1343 = and_r(v457, v218);
									v1344 = any(&v1343);
									if v1344 {
										sta_u32(add64(a1, cat_w(add_r(a4, mul_r(splat(4u32 as u32), v455)), R([vdupq_n_u32(0); 2]))), v1343, splat(8u32 as u32));
										sta_u32(add64(a1, cat_w(add_r(a4, mul_r(splat(4u32 as u32), add_r(v455, splat(1u32 as u32)))), R([vdupq_n_u32(0); 2]))), v1343, v141);
										sta_u32(add64(a1, cat_w(add_r(a4, mul_r(splat(4u32 as u32), add_r(v455, splat(2u32 as u32)))), R([vdupq_n_u32(0); 2]))), v1343, splat(0u32 as u32));
										sta_u32(add64(a1, cat_w(add_r(a4, mul_r(splat(4u32 as u32), add_r(v455, splat(3u32 as u32)))), R([vdupq_n_u32(0); 2]))), v1343, splat(255u32 as u32));
										sta_u32(add64(a1, cat_w(add_r(a4, mul_r(splat(4u32 as u32), add_r(v455, splat(4u32 as u32)))), R([vdupq_n_u32(0); 2]))), v1343, splat(4294967295u32 as u32));
										sta_u32(add64(a1, cat_w(add_r(a4, mul_r(splat(4u32 as u32), add_r(v455, splat(5u32 as u32)))), R([vdupq_n_u32(0); 2]))), v1343, splat(4294967295u32 as u32));
										sta_u32(add64(a1, cat_w(add_r(a4, mul_r(splat(4u32 as u32), add_r(v455, splat(6u32 as u32)))), R([vdupq_n_u32(0); 2]))), v1343, splat(4294967295u32 as u32));
										sta_u32(add64(a1, cat_w(add_r(a4, mul_r(splat(4u32 as u32), add_r(v455, splat(7u32 as u32)))), R([vdupq_n_u32(0); 2]))), v1343, splat(0u32 as u32));
										v1394 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((cx.fp as u64).wrapping_add(12544)) as *const u32).add(4 * r))));
										sta_u32(v232, v1343, v1394);
										v1396 = bsl_r(v1343, splat(0u32 as u32), v456);
										v1397 = orr_r(v454, v1343);
										(v1400, v1401) = (v1397, v1396);
										break 'b60;
									} else {
										(v1400, v1401) = (v454, v456);
										break 'b60;
									}
								}
								v1402 = bic_r(v457, v1400);
								v1403 = any(&v1402);
								if v1403 {
									sta_u32(add64(a1, cat_w(add_r(a4, mul_r(splat(4u32 as u32), v455)), R([vdupq_n_u32(0); 2]))), v1402, splat(6u32 as u32));
									sta_u32(add64(a1, cat_w(add_r(a4, mul_r(splat(4u32 as u32), add_r(v455, splat(1u32 as u32)))), R([vdupq_n_u32(0); 2]))), v1402, v141);
									sta_u32(add64(a1, cat_w(add_r(a4, mul_r(splat(4u32 as u32), add_r(v455, splat(2u32 as u32)))), R([vdupq_n_u32(0); 2]))), v1402, v127);
									sta_u32(add64(a1, cat_w(add_r(a4, mul_r(splat(4u32 as u32), add_r(v455, splat(3u32 as u32)))), R([vdupq_n_u32(0); 2]))), v1402, splat(255u32 as u32));
									sta_u32(add64(a1, cat_w(add_r(a4, mul_r(splat(4u32 as u32), add_r(v455, splat(4u32 as u32)))), R([vdupq_n_u32(0); 2]))), v1402, splat(4294967295u32 as u32));
									sta_u32(add64(a1, cat_w(add_r(a4, mul_r(splat(4u32 as u32), add_r(v455, splat(5u32 as u32)))), R([vdupq_n_u32(0); 2]))), v1402, splat(4294967295u32 as u32));
									sta_u32(add64(a1, cat_w(add_r(a4, mul_r(splat(4u32 as u32), add_r(v455, splat(6u32 as u32)))), R([vdupq_n_u32(0); 2]))), v1402, splat(4294967295u32 as u32));
									(v1448, v1449, v1450, v1451, v1452) = (v1402, 0u32, v1401, v1400, splat(0u32 as u32));
									'l69: loop {
										'b80: {
											v1453 = any(&v1448);
											if v1453 {
												v1462 = clt_r(splat(v1449 as u32), v127);
												v1463 = and_r(v1448, v1462);
												v1464 = any(&v1463);
												if v1464 {
													'b96: {
														v1468 = ib7aa6c94f4ccedba(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v1463, a0, v88, v90, splat64(v126 as u64), splat64(v126 as u64), splat64(((v1449 as i64)) as u64));
														v1470 = ceq_r(v1468, splat(4294967295u32 as u32));
														v1471 = and_r(v1463, v1470);
														v1472 = bsl_r(v1471, splat(8u32 as u32), v1450);
														v1473 = orr_r(v1451, v1471);
														v1474 = bic_r(v1463, v1473);
														v1475 = any(&v1474);
														if v1475 {
															'b105: {
																v1478 = cat_w(v1468, R([vdupq_n_u32(0); 2]));
																v1479 = fla((cx.fp as u64).wrapping_add(14080), 8);
																v1480 = i89ef7a4b27c0bae2(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v1474, a0, v88, v1478, v1479);
																v1481 = add_r(v455, splat(8u32 as u32));
																v1483 = add_r(v1481, splat(4u32.wrapping_mul(v1449) as u32));
																v1485 = ceq_r(v1480, splat(1u32 as u32));
																v1486 = and_r(v1474, v1485);
																v1487 = bic_r(v1474, v1485);
																v1488 = any(&v1486);
																if v1488 {
																	v1497 = ld64n((cx.fp as u64).wrapping_add(14080) as u64);
																	v1498 = i7a6e86366fb94f1f(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v1486, a1, a4, v455, v1497);
																	v1500 = ceq_r(v1498, splat(4294967295u32 as u32));
																	v1501 = and_r(v1486, v1500);
																	v1502 = bsl_r(v1501, splat(6u32 as u32), v1472);
																	v1503 = orr_r(v1473, v1501);
																	v1504 = bic_r(v1486, v1503);
																	v1505 = bsl_r(v1504, splat(2u32 as u32), v1480);
																	v1511 = lda_u32(add64(a1, cat_w(add_r(a4, mul_r(splat(4u32 as u32), add_r(v1498, splat(1u32 as u32)))), R([vdupq_n_u32(0); 2]))), v1504);
																	v1512 = bsl_r(v1504, v1511, splat(0u32 as u32));
																	(v1515, v1516, v1517, v1518) = (v1505, v1502, v1503, v1512);
																	break 'b105;
																} else {
																	(v1515, v1516, v1517, v1518) = (v1480, v1472, v1473, splat(0u32 as u32));
																	break 'b105;
																}
															}
															v1520 = ceq_r(v1515, splat(6u32 as u32));
															v1521 = and_r(v1487, v1520);
															v1522 = bic_r(v1487, v1520);
															v1523 = bsl_r(v1521, splat(6u32 as u32), v1516);
															v1524 = orr_r(v1517, v1521);
															v1526 = ceq_r(v1515, splat(0u32 as u32));
															v1527 = and_r(v1522, v1526);
															v1528 = bsl_r(v1527, splat(8u32 as u32), v1523);
															v1529 = orr_r(v1524, v1527);
															v1530 = bic_r(v1474, v1529);
															v1531 = any(&v1530);
															if v1531 {
																v1535 = bsl_r(v1530, orr_r(v1452, splat(1u32.wrapping_shl(v1449 as u32) as u32)), v1452);
																sta_u32(add64(a1, cat_w(add_r(a4, mul_r(splat(4u32 as u32), v1483)), R([vdupq_n_u32(0); 2]))), v1530, v1515);
																sta_u32(add64(a1, cat_w(add_r(a4, mul_r(splat(4u32 as u32), add_r(v1483, splat(1u32 as u32)))), R([vdupq_n_u32(0); 2]))), v1530, v1518);
																v1551 = add64(a1, cat_w(add_r(a4, mul_r(splat(4u32 as u32), add_r(v1483, splat(2u32 as u32)))), R([vdupq_n_u32(0); 2])));
																v1552 = ld64n((cx.fp as u64).wrapping_add(14080) as u64);
																sta_u32(v1551, v1530, (lo::<2, 4>(v1552)));
																v1559 = add64(a1, cat_w(add_r(a4, mul_r(splat(4u32 as u32), add_r(v1483, splat(3u32 as u32)))), R([vdupq_n_u32(0); 2])));
																v1560 = ld64n((cx.fp as u64).wrapping_add(14080) as u64);
																sta_u32(v1559, v1530, (lo::<2, 4>(shr64(v1560, (32u64 as u32) % 64))));
																(v1491, v1492, v1493) = (v1529, v1528, v1535);
																break 'b96;
															} else {
																(v1491, v1492, v1493) = (v1529, v1528, v1452);
																break 'b96;
															}
														} else {
															(v1491, v1492, v1493) = (v1473, v1472, v1452);
															break 'b96;
														}
													}
													v1494 = bic_r(v1463, v1491);
													v1495 = any(&v1494);
													if v1495 {
														v1567 = v1449.wrapping_add(1u32);
														(v1448, v1449, v1450, v1451, v1452) = (v1494, v1567, v1492, v1491, v1493);
														continue 'l69;
													} else {
														(v1455, v1456, v1457) = (v1491, v1493, v1492);
														break 'b80;
													}
												} else {
													(v1455, v1456, v1457) = (v1451, v1452, v1450);
													break 'b80;
												}
											} else {
												(v1455, v1456, v1457) = (v1451, v1452, v1450);
												break 'b80;
											}
										}
										v1458 = bic_r(v1402, v1455);
										v1459 = any(&v1458);
										if v1459 {
											sta_u32(add64(a1, cat_w(add_r(a4, mul_r(splat(4u32 as u32), add_r(v455, splat(7u32 as u32)))), R([vdupq_n_u32(0); 2]))), v1458, v1456);
											v1576 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((cx.fp as u64).wrapping_add(12544)) as *const u32).add(4 * r))));
											sta_u32(v232, v1458, v1576);
											v1578 = bsl_r(v1458, splat(0u32 as u32), v1457);
											v84 = v1578;
											break 'b5;
										} else {
											v84 = v1457;
											break 'b5;
										}
									}
								} else {
									v84 = v1401;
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
			v82 = i0a7e7eaeb439fa6b(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v24, v59, v63, a2, a3, a4, v68, a6, a7, a8);
			v84 = v82;
			break 'b5;
		}
	}
	return v84;
}

/// `merge_encplan`'s chunk of every lane.
pub(super) unsafe fn i6e715c9dc96cdd02(cx: Cx) {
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
	i61814776b6dfb9de(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64, v65);
	return;
}

/// `wv_xprobe`, called.
pub(super) unsafe fn i6e808b3b0cf5ea44(cx: Cx, k: R<2>, a0: R<4>, a1: R<2>, a2: R<2>, a3: R<2>) {
	let mut v2: R<2>;
	let mut v15: R<2>;
	let mut v16: u32;
	let mut v17: R<2>;
	let mut v18: R<2>;
	let mut v19: R<4>;
	let mut v20: R<2>;
	let mut v21: R<4>;
	let mut v22: bool;
	let mut v38: R<4>;
	let mut v42: R<2>;
	let mut v43: R<2>;
	let mut v46: R<2>;
	let mut v47: R<2>;
	let mut v48: bool;
	let mut v24: R<2>;
	let mut v25: R<2>;
	let mut v26: R<2>;
	let mut v27: R<4>;
	let mut v28: R<4>;
	let mut v52: R<4>;
	let mut v53: R<2>;
	let mut v54: R<2>;
	let mut v55: R<2>;
	let mut v56: R<2>;
	let mut v57: bool;
	let mut v29: R<4>;
	let mut v30: R<4>;
	let mut v31: u64;
	let mut v33: R<2>;
	let mut v34: R<2>;
	let mut v35: bool;
	let mut v60: R<2>;
	let mut v62: R<2>;
	let mut v65: R<2>;
	let mut v107: R<4>;
	let mut v111: R<4>;
	let mut v66: R<2>;
	let mut v67: R<2>;
	let mut v68: R<2>;
	let mut v69: bool;
	let mut v115: R<4>;
	let mut v117: R<4>;
	let mut v118: R<4>;
	let mut v123: R<4>;
	let mut v125: R<4>;
	let mut v127: R<4>;
	let mut v72: R<2>;
	let mut v73: R<2>;
	let mut v74: R<2>;
	let mut v75: bool;
	let mut v78: R<2>;
	let mut v79: R<2>;
	let mut v80: R<4>;
	let mut v81: R<2>;
	let mut v82: R<4>;
	let mut v84: R<2>;
	let mut v85: R<4>;
	let mut v86: R<4>;
	let mut v89: R<2>;
	let mut v90: R<4>;
	let mut v91: bool;
	let mut v103: u32;
	let mut v93: R<2>;
	let mut v94: R<4>;
	let mut v95: R<4>;
	let mut v98: R<2>;
	let mut v99: R<4>;
	let mut v101: R<2>;
	v2 = k;
	(v15, v16, v17, v18, v19, v20, v21) = (v2, 0u32, splat(0u32 as u32), splat(0u32 as u32), splat64((0i64 as i64) as u64), splat(0u32 as u32), splat64((0i64 as i64) as u64));
	'l1: loop {
		'b6: {
			v22 = any(&v15);
			if v22 {
				v38 = lda_u64(add64(a0, splat64(176u64 as u64)), v15);
				v42 = lda_u32(add64(v38, cat_w(add_r(a1, splat(8u32 as u32)), R([vdupq_n_u32(0); 2]))), v15);
				v43 = clt_r(splat(v16 as u32), v42);
				v46 = and_r(v43, clt_r(v17, splat(2u32 as u32)));
				v47 = and_r(v15, v46);
				v48 = any(&v47);
				if v48 {
					'b11: {
						v52 = lda_u64(add64(a0, splat64(184u64 as u64)), v47);
						v53 = id34828185720a773(Cx { fp: cx.fp.wrapping_add(46592), ..cx }, v47, v52, a2, splat(v16 as u32));
						v54 = ceq_r(v53, splat(4294967295u32 as u32));
						v55 = v54;
						v56 = bic_r(v47, v55);
						v57 = any(&v56);
						if v57 {
							v60 = i705900e70e0bf373(Cx { fp: cx.fp.wrapping_add(46592), ..cx }, v56, a0, a1, v16);
							v62 = bsl_r(v56, ceq_r(v60, R([vdupq_n_u32(0); 2])), v54);
							v65 = v62;
							break 'b11;
						} else {
							v65 = v54;
							break 'b11;
						}
					}
					'b17: {
						v66 = v65;
						v67 = and_r(v47, v66);
						v68 = bic_r(v47, v67);
						v69 = any(&v68);
						if v69 {
							'b18: {
								v72 = ceq_r(v17, splat(0u32 as u32));
								v73 = and_r(v68, v72);
								v74 = bic_r(v68, v72);
								v75 = any(&v73);
								if v75 {
									v84 = bsl_r(v73, v53, v18);
									v85 = if62c6cf6674e77e2(Cx { fp: cx.fp.wrapping_add(46592), ..cx }, v73, a0, a1, v16);
									v86 = bsl_w(v73, v85, v19);
									(v89, v90) = (v84, v86);
									break 'b18;
								} else {
									(v89, v90) = (v18, v19);
									break 'b18;
								}
							}
							'b23: {
								v91 = any(&v74);
								if v91 {
									v93 = bsl_r(v74, v53, v20);
									v94 = if62c6cf6674e77e2(Cx { fp: cx.fp.wrapping_add(46592), ..cx }, v74, a0, a1, v16);
									v95 = bsl_w(v74, v94, v21);
									(v98, v99) = (v93, v95);
									break 'b23;
								} else {
									(v98, v99) = (v20, v21);
									break 'b23;
								}
							}
							v101 = bsl_r(v68, add_r(v17, splat(1u32 as u32)), v17);
							(v78, v79, v80, v81, v82) = (v101, v89, v90, v98, v99);
							break 'b17;
						} else {
							(v78, v79, v80, v81, v82) = (v17, v18, v19, v20, v21);
							break 'b17;
						}
					}
					if v48 {
						v103 = v16.wrapping_add(1u32);
						(v15, v16, v17, v18, v19, v20, v21) = (v47, v103, v78, v79, v80, v81, v82);
						continue 'l1;
					} else {
						(v24, v25, v26, v27, v28) = (v78, v79, v81, v80, v82);
						break 'b6;
					}
				} else {
					(v24, v25, v26, v27, v28) = (v17, v18, v20, v19, v21);
					break 'b6;
				}
			} else {
				(v24, v25, v26, v27, v28) = (v17, v18, v20, v19, v21);
				break 'b6;
			}
		}
		'b12: {
			v29 = fla((cx.fp as u64).wrapping_add(11264), 368);
			v30 = fla((cx.fp as u64).wrapping_add(23040), 368);
			v31 = (l64(a0)[first(&v2) & 7] as u64);
			v33 = eq64(a0, splat64(v31 as u64));
			v34 = bic_r(v2, v33);
			v35 = any(&v34);
			if v35 {
				i57dd984754dfcd06(Cx { fp: cx.fp.wrapping_add(46592), ..cx }, v2, a0, a3);
				v107 = fla((cx.fp as u64).wrapping_add(64512), 368);
				cpyb((cx.fp as u64).wrapping_add(23040), (cx.fp as u64).wrapping_add(64512), &v2, 368);
				break 'b12;
			} else {
				ic978fda851c43683(Cx { fp: cx.fp.wrapping_add(46592), ..cx }, v2, v31, a3);
				v111 = fla((cx.fp as u64).wrapping_add(64512), 368);
				cpyb((cx.fp as u64).wrapping_add(23040), (cx.fp as u64).wrapping_add(64512), &v2, 368);
				break 'b12;
			}
		}
		cpyb((cx.fp as u64).wrapping_add(11264), (cx.fp as u64).wrapping_add(23040), &v2, 368);
		v115 = fla((cx.fp as u64).wrapping_add(11568), 368);
		{ let i = words2(iota(0)); stj_u32(v2, v24, |j| (((cx.fp as u64).wrapping_add(11568)).wrapping_add(i[j] as u64 * 368)) as *mut u8); }
		v117 = fla((cx.fp as u64).wrapping_add(11544), 368);
		v118 = cat_w(v25, R([vdupq_n_u32(0); 2]));
		{ let i = words2(iota(0)); stj_u64(v2, orr_r(v118, shl64(cat_w(v26, R([vdupq_n_u32(0); 2])), (4u64 as u32) % 64)), |j| (((cx.fp as u64).wrapping_add(11544)).wrapping_add(i[j] as u64 * 368)) as *mut u8); }
		v123 = fla((cx.fp as u64).wrapping_add(11528), 368);
		{ let i = words2(iota(0)); stj_u64(v2, v27, |j| (((cx.fp as u64).wrapping_add(11528)).wrapping_add(i[j] as u64 * 368)) as *mut u8); }
		v125 = fla((cx.fp as u64).wrapping_add(11536), 368);
		{ let i = words2(iota(0)); stj_u64(v2, v28, |j| (((cx.fp as u64).wrapping_add(11536)).wrapping_add(i[j] as u64 * 368)) as *mut u8); }
		v127 = fla((cx.fp as u64).wrapping_add(34816), 368);
		cpyb((cx.fp as u64).wrapping_add(34816), (cx.fp as u64).wrapping_add(11264), &v2, 368);
		return ;
	}
}

/// `semi_change_semi_items`'s chunk of every lane.
pub(super) unsafe fn i6e87827265f0c27b(cx: Cx) {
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
	i682e0b71ac86ecf5(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64);
	return;
}

/// `claim`, called.
pub(super) unsafe fn i6f6e77cf99b2c312(cx: Cx, k: R<2>, a0: u64, a1: u32, a2: R<2>, a3: R<2>) -> R<2> {
	let mut v1: R<2>;
	let mut v7: R<2>;
	let mut v10: u32;
	let mut v14: u64;
	let mut v15: u32;
	let mut v17: R<2>;
	let mut v18: R<2>;
	let mut v19: R<2>;
	let mut v20: R<2>;
	let mut v22: R<2>;
	let mut v25: R<2>;
	let mut v26: R<4>;
	let mut v29: R<2>;
	let mut v31: R<2>;
	let mut v32: R<2>;
	let mut v33: R<2>;
	let mut v34: R<2>;
	let mut v35: R<2>;
	let mut v36: bool;
	let mut v39: R<2>;
	let mut v41: R<2>;
	let mut v42: R<2>;
	let mut v43: R<2>;
	let mut v44: R<2>;
	let mut v45: R<2>;
	let mut v46: R<2>;
	let mut v49: R<2>;
	let mut v50: R<2>;
	let mut v51: R<2>;
	let mut v52: R<2>;
	let mut v53: bool;
	v1 = k;
	v7 = R([vdupq_n_u32(0); 2]);
	v10 = 0u32;
	v14 = a0.wrapping_add((((60u32.wrapping_add(a1) as u64)).wrapping_mul(4u64)));
	v15 = (((v14 as u64)) as *const u32).read_unaligned();
	(v17, v18, v19, v20) = (v1, splat(v15 as u32), splat(v10 as u32), v7);
	'l1: loop {
		'b4: {
			v22 = sub_r(add_r(v18, a3), splat(1u32 as u32));
			v25 = and_r(v22, mvn_r(sub_r(a3, splat(1u32 as u32))));
			v26 = cat_w(v25, R([vdupq_n_u32(0); 2]));
			v29 = if3c3f1fec38a7e9d(Cx { fp: cx.fp.wrapping_add(2560), ..cx }, v17, a0, a1, add64(v26, cat_w(a2, R([vdupq_n_u32(0); 2]))));
			v31 = ceq_r(v29, R([vdupq_n_u32(0); 2]));
			v32 = and_r(v17, v31);
			v33 = bsl_r(v32, splat(4294967295u32 as u32), v19);
			v34 = orr_r(v20, v32);
			v35 = bic_r(v17, v34);
			v36 = any(&v35);
			if v36 {
				v39 = { let a = [(v14 as u64); 8]; let xs = words2(v18); let ys = words2(add_r(v25, a2)); let b = bits(&v35); let mut o = [0; 8]; for j in 0..8 { if b >> j & 1 != 0 { o[j] = match AtomicU32::from_ptr(a[j] as *mut u32).compare_exchange((xs[j] as u32), (ys[j] as u32), Relaxed, Relaxed) { Ok(o) | Err(o) => o } as _; } } regs2(o) };
				v41 = ceq_r(v39, v18);
				v42 = and_r(v35, v41);
				v43 = bsl_r(v42, v25, v33);
				v44 = orr_r(v34, v42);
				v45 = bic_r(v35, v44);
				v46 = bsl_r(v45, v39, v18);
				(v49, v50, v51) = (v44, v46, v43);
				break 'b4;
			} else {
				(v49, v50, v51) = (v34, v18, v33);
				break 'b4;
			}
		}
		v52 = bic_r(v17, v49);
		v53 = any(&v52);
		if v53 {
			(v17, v18, v19, v20) = (v52, v50, v51, v49);
			continue 'l1;
		} else {
			return v51;
		}
	}
}

/// `k0_reindex`, called.
pub(super) unsafe fn i6f6ef0edf3e7f50a(cx: Cx, k: R<2>, a0: u64, a1: u32, a2: R<2>, a3: u32) {
	let mut v6: R<2>;
	let mut v23: u64;
	let mut v24: u64;
	let mut v26: u32;
	let mut v28: R<2>;
	let mut v29: R<2>;
	let mut v30: bool;
	let mut v39: R<2>;
	let mut v40: R<2>;
	let mut v41: bool;
	let mut v44: u32;
	let mut v46: R<2>;
	let mut v34: R<2>;
	let mut v35: R<2>;
	let mut v36: bool;
	let mut v52: R<2>;
	let mut v56: u64;
	let mut v66: u32;
	let mut v67: u64;
	let mut v81: u32;
	let mut v87: u64;
	let mut v95: u32;
	let mut v103: u32;
	let mut v107: u32;
	let mut v118: u32;
	let mut v128: u32;
	let mut v132: u32;
	let mut v133: u32;
	let mut v135: u32;
	let mut v138: u32;
	let mut v140: u32;
	v6 = k;
	v23 = a0.wrapping_add(352u64);
	v24 = (((v23 as u64)) as *const u64).read_unaligned();
	v26 = 384u32.wrapping_add(((v24 as u32)));
	(v28, v29) = (v6, a2);
	'l1: loop {
		'b6: {
			v30 = any(&v28);
			if v30 {
				v39 = clt_r(v29, splat(a1 as u32));
				v40 = and_r(v28, v39);
				v41 = any(&v40);
				if v41 {
					v44 = v26.wrapping_add(32u32);
					v46 = add_r(splat(v44 as u32), mul_r(splat(4u32 as u32), v29));
					{ let i = words2(v46); stj_u32(v40, splat(0u32 as u32), |j| ((0u64.wrapping_add((a0 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
					if v41 {
						v52 = add_r(v29, splat(a3 as u32));
						(v28, v29) = (v40, v52);
						continue 'l1;
					} else {
						break 'b6;
					}
				} else {
					break 'b6;
				}
			} else {
				break 'b6;
			}
		}
		'b13: {
			v34 = ceq_r(a2, splat(0u32 as u32));
			v35 = and_r(v6, v34);
			v36 = any(&v35);
			if v36 {
				'b15: {
					v56 = a0.wrapping_add(((v26 as u64)));
					(((v56 as u64)) as *mut u32).write_unaligned(0u32);
					(((a0.wrapping_add(((v26.wrapping_add(4u32) as u64))) as u64)) as *mut u32).write_unaligned(5u32);
					if v36 {
						v66 = 0u32;
						'l14: loop {
							v67 = v56.wrapping_add(8u64);
							(((v67.wrapping_add(((2u32.wrapping_mul(v66) as u64))) as u64)) as *mut u16).write_unaligned(0u16);
							if v36 {
								v95 = v66.wrapping_add(1u32);
								if v36 {
									if ((v95 < 4u32)) {
										v66 = v95;
										continue 'l14;
									} else {
										break 'b15;
									}
								} else {
									break 'b15;
								}
							} else {
								break 'b15;
							}
						}
					} else {
						break 'b15;
					}
				}
				(((a0.wrapping_add(((v26.wrapping_add(24u32) as u64))) as u64)) as *mut u32).write_unaligned(a1);
				(((a0.wrapping_add(((v26.wrapping_add(28u32) as u64))) as u64)) as *mut u32).write_unaligned(0u32);
				v81 = v26.wrapping_add(32u32);
				(((v23 as u64)) as *mut u64).write_unaligned(((v81.wrapping_add(4u32.wrapping_mul(a1)).wrapping_sub(384u32) as u64)));
				v87 = a0.wrapping_add(360u64);
				(((v87 as u64)) as *mut u64).write_unaligned(((v26 as u64)));
				(((a0.wrapping_add(368u64) as u64)) as *mut u64).write_unaligned(0u64);
				if v36 {
					if ((384u32 < v26)) {
						v103 = 384u32;
						'l26: loop {
							'b31: {
								v107 = (((a0.wrapping_add(((v103.wrapping_add(4u32) as u64))) as u64)) as *const u32).read_unaligned();
								if ((v107 <= 4u32)) {
									v118 = (((a0.wrapping_add(((v103 as u64))) as u64)) as *const u32).read_unaligned();
									if ((v118 != 4294967295u32)) {
										i584233b67fc90e6a(Cx { fp: cx.fp.wrapping_add(2048), ..cx }, v35, a0, v103);
										break 'b31;
									} else {
										break 'b31;
									}
								} else {
									break 'b31;
								}
							}
							if v36 {
								v128 = (((a0.wrapping_add(((v103.wrapping_add(24u32) as u64))) as u64)) as *const u32).read_unaligned();
								v132 = (((a0.wrapping_add(((v103.wrapping_add(28u32) as u64))) as u64)) as *const u32).read_unaligned();
								v133 = v103.wrapping_add(32u32);
								v135 = 4u32.wrapping_mul(v128).wrapping_add(7u32);
								v138 = v133.wrapping_add(((v135 & ((!7u32)))));
								v140 = v138.wrapping_add(8u32.wrapping_mul(v132));
								if v36 {
									if ((v140 < v26)) {
										v103 = v140;
										continue 'l26;
									} else {
										break 'b13;
									}
								} else {
									break 'b13;
								}
							} else {
								break 'b13;
							}
						}
					} else {
						break 'b13;
					}
				} else {
					break 'b13;
				}
			} else {
				break 'b13;
			}
		}
		return ;
	}
}

/// `wave_retract_write_items`'s chunk of every lane.
pub(super) unsafe fn i6f9a5bbcd19c6a54(cx: Cx) {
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
	i56d2bd11c390fa29(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64);
	return;
}

/// `probe_val`, called.
pub(super) unsafe fn i6fa7e84a90514410(cx: Cx, k: R<2>, a0: u64, a1: u32) -> i64 {
	let mut v2: R<2>;
	let mut v15: u64;
	let mut v16: u64;
	let mut v21: u64;
	let mut v22: u32;
	let mut v26: i64;
	let mut v31: i64;
	let mut v29: i64;
	let mut v33: u64;
	let mut v34: u32;
	let mut v39: i64;
	let mut v41: u64;
	let mut v43: u32;
	let mut v45: u64;
	let mut v51: i64;
	'b7: {
		v2 = k;
		v15 = a0.wrapping_add(176u64);
		v16 = (((v15 as u64)) as *const u64).read_unaligned();
		if ((v16 == 0u64)) {
			if ((a1 == 0u32)) {
				v26 = (((a0.wrapping_add(264u64) as u64)) as *const i64).read_unaligned();
				v31 = v26;
				break 'b7;
			} else {
				v29 = (((a0.wrapping_add(272u64) as u64)) as *const i64).read_unaligned();
				v31 = v29;
				break 'b7;
			}
		} else {
			v21 = a0.wrapping_add(300u64);
			v22 = (((v21 as u64)) as *const u32).read_unaligned();
			if ((v22 != 4294967295u32)) {
				v33 = (((v15 as u64)) as *const u64).read_unaligned();
				v34 = (((v21 as u64)) as *const u32).read_unaligned();
				v39 = (((v33.wrapping_add(((v34.wrapping_add(8u32.wrapping_mul(a1)) as u64))) as u64)) as *const i64).read_unaligned();
				v31 = v39;
				break 'b7;
			} else {
				v41 = (((v15 as u64)) as *const u64).read_unaligned();
				v43 = (((a0.wrapping_add(296u64) as u64)) as *const u32).read_unaligned();
				v45 = (((a0.wrapping_add(288u64) as u64)) as *const u64).read_unaligned();
				v51 = i43a07b67cb6eb116(Cx { fp: cx.fp.wrapping_add(1024), ..cx }, v2, v41, v43, ((((v45.wrapping_shr(((4u32.wrapping_mul(a1) as u64)) as u32) as u32)) & 15u32)));
				v31 = v51;
				break 'b7;
			}
		}
	}
	return v31;
}

/// `wv_holds`, called.
#[inline(never)]
pub(super) unsafe fn i6fb9fdf8f387cd8f(cx: Cx, k: R<2>, a0: R<4>, a1: R<4>, a2: R<4>, a3: R<4>, a4: R<2>, a5: R<2>) -> R<2> {
	let mut v2: R<2>;
	let mut v17: R<4>;
	let mut v19: R<4>;
	let mut v23: R<2>;
	let mut v24: R<2>;
	let mut v26: R<2>;
	let mut v27: R<2>;
	let mut v28: R<2>;
	let mut v29: R<2>;
	let mut v30: bool;
	let mut v33: R<2>;
	let mut v34: R<2>;
	let mut v36: R<2>;
	let mut v37: R<2>;
	let mut v38: R<2>;
	let mut v39: bool;
	let mut v42: R<2>;
	let mut v45: R<2>;
	let mut v46: R<2>;
	let mut v48: R<2>;
	let mut v49: R<2>;
	let mut v50: R<2>;
	let mut v52: R<2>;
	let mut v53: R<2>;
	let mut v55: R<2>;
	let mut v56: R<2>;
	let mut v57: R<2>;
	let mut v59: R<2>;
	let mut v60: R<2>;
	let mut v62: R<2>;
	let mut v63: R<2>;
	let mut v64: R<2>;
	let mut v66: R<2>;
	'b5: {
		v2 = k;
		v17 = i12a2869bfd9a81eb(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v2, a0, a1, a2, a3, a4, add_r(a5, splat(32u32 as u32)));
		v19 = i12a2869bfd9a81eb(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v2, a0, a1, a2, a3, a4, add_r(a5, splat(48u32 as u32)));
		v23 = lda_u32(add64(a0, cat_w(add_r(a5, splat(12u32 as u32)), R([vdupq_n_u32(0); 2]))), v2);
		v24 = and_r(v23, splat(255u32 as u32));
		v26 = ceq_r(v24, splat(0u32 as u32));
		v27 = and_r(v2, v26);
		v28 = eq64(v17, v19);
		v29 = bic_r(v2, v27);
		v30 = any(&v29);
		if v30 {
			v33 = ceq_r(v24, splat(1u32 as u32));
			v34 = and_r(v29, v33);
			v36 = bsl_r(v34, ne64(v17, v19), v28);
			v37 = orr_r(v27, v34);
			v38 = bic_r(v29, v37);
			v39 = any(&v38);
			if v39 {
				v45 = ceq_r(v24, splat(2u32 as u32));
				v46 = and_r(v38, v45);
				v48 = bsl_r(v46, lt64s(v17, v19), v36);
				v49 = orr_r(v37, v46);
				v50 = bic_r(v38, v49);
				v52 = ceq_r(v24, splat(3u32 as u32));
				v53 = and_r(v50, v52);
				v55 = bsl_r(v53, ge64s(v19, v17), v48);
				v56 = orr_r(v49, v53);
				v57 = bic_r(v50, v56);
				v59 = ceq_r(v24, splat(4u32 as u32));
				v60 = and_r(v57, v59);
				v62 = bsl_r(v60, lt64s(v19, v17), v55);
				v63 = orr_r(v56, v60);
				v64 = bic_r(v57, v63);
				v66 = bsl_r(v64, ge64s(v17, v19), v62);
				v42 = v66;
				break 'b5;
			} else {
				v42 = v36;
				break 'b5;
			}
		} else {
			v42 = v28;
			break 'b5;
		}
	}
	return v42;
}

/// `src_item`, called.
pub(super) unsafe fn i6fc1f28735150c8e(cx: Cx, k: R<2>, a0: R<4>, a1: R<2>, a2: R<4>, a3: R<4>) {
	let mut v2: R<2>;
	let mut v8: R<2>;
	let mut v16: u32;
	let mut v17: R<4>;
	let mut v19: R<2>;
	let mut v20: R<4>;
	let mut v21: u64;
	let mut v23: R<2>;
	let mut v24: R<2>;
	let mut v25: bool;
	let mut v28: R<4>;
	let mut v32: R<4>;
	let mut v37: R<4>;
	let mut v39: R<2>;
	let mut v41: R<2>;
	let mut v43: R<2>;
	let mut v45: R<2>;
	let mut v46: R<2>;
	let mut v47: R<2>;
	let mut v48: R<2>;
	let mut v49: u32;
	let mut v50: R<4>;
	let mut v51: R<2>;
	let mut v52: R<2>;
	let mut v53: R<2>;
	let mut v54: R<2>;
	let mut v55: R<2>;
	let mut v56: R<2>;
	let mut v57: R<2>;
	let mut v58: R<2>;
	let mut v59: u32;
	let mut v61: R<2>;
	let mut v64: R<2>;
	let mut v65: R<2>;
	let mut v66: bool;
	let mut v70: R<2>;
	let mut v71: R<2>;
	let mut v72: R<2>;
	let mut v73: R<2>;
	let mut v74: bool;
	let mut v77: R<2>;
	let mut v82: R<2>;
	let mut v85: R<4>;
	let mut v87: R<2>;
	let mut v90: R<2>;
	let mut v78: R<2>;
	let mut v79: bool;
	let mut v94: R<4>;
	let mut v96: R<2>;
	let mut v99: R<2>;
	let mut v100: R<4>;
	let mut v101: u64;
	let mut v103: R<2>;
	let mut v104: R<2>;
	let mut v105: bool;
	let mut v108: R<2>;
	let mut v109: R<2>;
	let mut v110: R<2>;
	let mut v111: R<4>;
	let mut v112: R<2>;
	let mut v115: R<4>;
	let mut v119: R<4>;
	let mut v124: R<4>;
	let mut v126: R<2>;
	let mut v128: R<2>;
	let mut v130: R<2>;
	let mut v131: R<4>;
	let mut v132: R<2>;
	let mut v133: R<2>;
	let mut v134: R<2>;
	'b3: {
		v2 = k;
		v8 = R([vdupq_n_u32(0); 2]);
		v16 = 0u32;
		v17 = fla((cx.fp as u64).wrapping_add(7680), 80);
		v19 = lda_u32(add64(a0, splat64(200u64 as u64)), v2);
		v20 = fla((cx.fp as u64).wrapping_add(10240), 80);
		v21 = (l64(a0)[first(&v2) & 7] as u64);
		v23 = eq64(a0, splat64(v21 as u64));
		v24 = bic_r(v2, v23);
		v25 = any(&v24);
		if v25 {
			i1ffe82143349197e(Cx { fp: cx.fp.wrapping_add(18944), ..cx }, v2, a0, v19);
			v28 = fla((cx.fp as u64).wrapping_add(27648), 80);
			cpyb((cx.fp as u64).wrapping_add(10240), (cx.fp as u64).wrapping_add(27648), &v2, 80);
			break 'b3;
		} else {
			i1dc32ed0aa14eea3(Cx { fp: cx.fp.wrapping_add(18944), ..cx }, v2, v21, v19);
			v32 = fla((cx.fp as u64).wrapping_add(27648), 80);
			cpyb((cx.fp as u64).wrapping_add(10240), (cx.fp as u64).wrapping_add(27648), &v2, 80);
			break 'b3;
		}
	}
	cpyb((cx.fp as u64).wrapping_add(7680), (cx.fp as u64).wrapping_add(10240), &v2, 80);
	v37 = ld_u64(((cx.fp as u64).wrapping_add(10240).wrapping_add(16u64)) as *const u8, iota(0), 80);
	v39 = ld_u32(((cx.fp as u64).wrapping_add(10240).wrapping_add(44u64)) as *const u8, iota(0), 80);
	v41 = ld_u32(((cx.fp as u64).wrapping_add(10240).wrapping_add(48u64)) as *const u8, iota(0), 80);
	v43 = ld_u32(((cx.fp as u64).wrapping_add(10240).wrapping_add(52u64)) as *const u8, iota(0), 80);
	(v45, v46, v47, v48, v49, v50, v51, v52) = (v2, v41, v39, a1, 0u32, v37, v8, v43);
	'l4: loop {
		'b9: {
			v53 = sub_r(v46, v47);
			v54 = ib1f84f8a683b9341(Cx { fp: cx.fp.wrapping_add(18944), ..cx }, v45, v17);
			v55 = add_r(v53, v54);
			v56 = clt_r(v48, v55);
			v57 = v56;
			v58 = bic_r(v45, v57);
			v59 = v49.wrapping_add(1u32);
			v61 = lda_u32(add64(a0, splat64(204u64 as u64)), v58);
			v64 = orr_r(v56, ceq_r(splat(v59 as u32), v61));
			v65 = and_r(v45, v64);
			v66 = any(&v65);
			if v66 {
				'b10: {
					sta_u8(a3, v65, and_r(cge_r(v48, v53), splat(1)));
					v70 = cne_r(lda_u8(a3, v65), R([vdupq_n_u32(0); 2]));
					v71 = v70;
					v72 = and_r(v65, v71);
					v73 = bic_r(v65, v71);
					v74 = any(&v72);
					if v74 {
						v82 = lda_u32(add64(v50, splat64(8u64 as u64)), v72);
						v85 = i5c3fafb5cd586474(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v72, v50, 0u32, sub_r(add_r(v82, v48), v53), splat(1u32 as u32), 0u64);
						v87 = lo::<2, 4>(v85);
						v90 = v87;
						break 'b10;
					} else {
						v90 = splat(v16 as u32);
						break 'b10;
					}
				}
				sta_u32(a2, v65, bsl_r(v73, add_r(v47, v48), v90));
				v94 = fla((cx.fp as u64).wrapping_add(16384), 80);
				cpyb((cx.fp as u64).wrapping_add(16384), (cx.fp as u64).wrapping_add(7680), &v65, 80);
				v96 = orr_r(v51, v65);
				v77 = v96;
				break 'b9;
			} else {
				v77 = v51;
				break 'b9;
			}
		}
		'b15: {
			v78 = bic_r(v45, v77);
			v79 = any(&v78);
			if v79 {
				'b16: {
					v99 = bsl_r(v78, sub_r(v48, v55), v48);
					v100 = fla((cx.fp as u64).wrapping_add(13568), 80);
					v101 = (l64(a0)[first(&v78) & 7] as u64);
					v103 = eq64(a0, splat64(v101 as u64));
					v104 = bic_r(v78, v103);
					v105 = any(&v104);
					if v105 {
						i1ffe82143349197e(Cx { fp: cx.fp.wrapping_add(18944), ..cx }, v78, a0, v52);
						v115 = fla((cx.fp as u64).wrapping_add(27648), 80);
						cpyb((cx.fp as u64).wrapping_add(13568), (cx.fp as u64).wrapping_add(27648), &v78, 80);
						break 'b16;
					} else {
						i1dc32ed0aa14eea3(Cx { fp: cx.fp.wrapping_add(18944), ..cx }, v78, v101, v52);
						v119 = fla((cx.fp as u64).wrapping_add(27648), 80);
						cpyb((cx.fp as u64).wrapping_add(13568), (cx.fp as u64).wrapping_add(27648), &v78, 80);
						break 'b16;
					}
				}
				cpyb((cx.fp as u64).wrapping_add(7680), (cx.fp as u64).wrapping_add(13568), &v78, 80);
				v124 = ld_u64(((cx.fp as u64).wrapping_add(13568).wrapping_add(16u64)) as *const u8, iota(0), 80);
				v126 = ld_u32(((cx.fp as u64).wrapping_add(13568).wrapping_add(44u64)) as *const u8, iota(0), 80);
				v128 = ld_u32(((cx.fp as u64).wrapping_add(13568).wrapping_add(48u64)) as *const u8, iota(0), 80);
				v130 = ld_u32(((cx.fp as u64).wrapping_add(13568).wrapping_add(52u64)) as *const u8, iota(0), 80);
				v131 = bsl_w(v78, v124, v50);
				v132 = bsl_r(v78, v126, v47);
				v133 = bsl_r(v78, v128, v46);
				v134 = bsl_r(v78, v130, v52);
				(v108, v109, v110, v111, v112) = (v133, v132, v99, v131, v134);
				break 'b15;
			} else {
				(v108, v109, v110, v111, v112) = (v46, v47, v48, v50, v52);
				break 'b15;
			}
		}
		if v79 {
			if v79 {
				(v45, v46, v47, v48, v49, v50, v51, v52) = (v78, v108, v109, v110, v59, v111, v77, v112);
				continue 'l4;
			} else {
				return ;
			}
		} else {
			return ;
		}
	}
}

