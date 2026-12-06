//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use rerail_ukl_lanes::wasm::simd128::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::wasm::w8::*;
use super::shared::*;

/// `ch_lower`, called.
#[inline(never)]
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i754b379db8c2fcd5(cx: Cx, k: R<2>, a0: R<4>, a1: R<4>, a2: R<2>, a3: R<2>, a4: R<2>, a5: R<4>, a6: R<2>, a7: R<2>, a8: bool) -> R<2> {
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
	let mut v1377: R<2>;
	let mut v1378: bool;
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
	let mut v1428: R<2>;
	let mut v1430: R<2>;
	let mut v1431: R<2>;
	let mut v1434: R<2>;
	let mut v1435: R<2>;
	let mut v480: bool;
	let mut v483: R<2>;
	let mut v1436: R<2>;
	let mut v1437: bool;
	let mut v505: R<2>;
	let mut v503: R<2>;
	let mut v487: R<4>;
	let mut v488: R<2>;
	let mut v491: R<2>;
	let mut v492: R<2>;
	let mut v493: R<2>;
	let mut v498: R<2>;
	let mut v499: bool;
	let mut v1482: R<2>;
	let mut v1483: u32;
	let mut v1484: R<2>;
	let mut v1485: R<2>;
	let mut v1486: R<2>;
	let mut v506: R<2>;
	let mut v508: R<2>;
	let mut v509: u32;
	let mut v510: R<2>;
	let mut v511: R<2>;
	let mut v735: R<2>;
	let mut v736: R<2>;
	let mut v739: R<2>;
	let mut v1487: bool;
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
	let mut v751: R<4>;
	let mut v752: R<2>;
	let mut v754: R<2>;
	let mut v755: R<2>;
	let mut v756: bool;
	let mut v1496: R<2>;
	let mut v1497: R<2>;
	let mut v1498: bool;
	let mut v1489: R<2>;
	let mut v1490: R<2>;
	let mut v1491: R<2>;
	let mut v518: R<2>;
	let mut v522: R<2>;
	let mut v523: R<2>;
	let mut v524: bool;
	let mut v514: R<2>;
	let mut v758: R<4>;
	let mut v760: R<2>;
	let mut v762: R<2>;
	let mut v763: R<2>;
	let mut v764: R<2>;
	let mut v765: R<2>;
	let mut v766: R<2>;
	let mut v767: R<2>;
	let mut v768: R<2>;
	let mut v771: R<2>;
	let mut v772: R<2>;
	let mut v773: R<2>;
	let mut v774: R<2>;
	let mut v1502: R<2>;
	let mut v1504: R<2>;
	let mut v1505: R<2>;
	let mut v1506: R<2>;
	let mut v1507: R<2>;
	let mut v1508: R<2>;
	let mut v1509: bool;
	let mut v1492: R<2>;
	let mut v1493: bool;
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
	let mut v775: R<2>;
	let mut v776: R<2>;
	let mut v777: bool;
	let mut v1512: R<4>;
	let mut v1513: R<4>;
	let mut v1514: R<2>;
	let mut v1515: R<2>;
	let mut v1517: R<2>;
	let mut v1519: R<2>;
	let mut v1520: R<2>;
	let mut v1521: R<2>;
	let mut v1522: bool;
	let mut v1525: R<2>;
	let mut v1526: R<2>;
	let mut v1527: R<2>;
	let mut v1610: R<2>;
	let mut v1612: R<2>;
	let mut v536: R<2>;
	let mut v537: R<2>;
	let mut v538: R<2>;
	let mut v543: R<2>;
	let mut v544: bool;
	let mut v547: R<2>;
	let mut v596: bool;
	let mut v781: R<2>;
	let mut v782: R<2>;
	let mut v783: R<2>;
	let mut v784: R<2>;
	let mut v785: R<2>;
	let mut v786: R<2>;
	let mut v1531: R<4>;
	let mut v1532: R<2>;
	let mut v1534: R<2>;
	let mut v1535: R<2>;
	let mut v1536: R<2>;
	let mut v1537: R<2>;
	let mut v1538: R<2>;
	let mut v1539: R<2>;
	let mut v1545: R<2>;
	let mut v1546: R<2>;
	let mut v1549: R<2>;
	let mut v1550: R<2>;
	let mut v1551: R<2>;
	let mut v1552: R<2>;
	let mut v1528: R<2>;
	let mut v1529: bool;
	let mut v550: R<2>;
	let mut v551: R<2>;
	let mut v548: bool;
	let mut v607: R<2>;
	let mut v610: R<2>;
	let mut v611: R<2>;
	let mut v612: bool;
	let mut v598: R<2>;
	let mut v791: R<2>;
	let mut v794: R<2>;
	let mut v787: R<2>;
	let mut v788: bool;
	let mut v1554: R<2>;
	let mut v1555: R<2>;
	let mut v1556: R<2>;
	let mut v1557: R<2>;
	let mut v1558: R<2>;
	let mut v1560: R<2>;
	let mut v1561: R<2>;
	let mut v1562: R<2>;
	let mut v1563: R<2>;
	let mut v1564: R<2>;
	let mut v1565: bool;
	let mut v1601: u32;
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
	let mut v795: R<2>;
	let mut v796: R<2>;
	let mut v798: R<2>;
	let mut v799: R<2>;
	let mut v800: R<2>;
	let mut v801: R<2>;
	let mut v803: R<2>;
	let mut v804: R<2>;
	let mut v807: R<2>;
	let mut v809: R<2>;
	let mut v810: u32;
	let mut v811: R<2>;
	let mut v812: R<2>;
	let mut v813: R<2>;
	let mut v814: R<2>;
	let mut v815: R<2>;
	let mut v1374: u32;
	let mut v1569: R<2>;
	let mut v1585: R<4>;
	let mut v1586: R<4>;
	let mut v1593: R<4>;
	let mut v1594: R<4>;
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
	let mut v816: bool;
	let mut v577: R<2>;
	let mut v579: R<2>;
	let mut v580: R<2>;
	let mut v583: R<2>;
	let mut v645: R<2>;
	let mut v646: R<2>;
	let mut v649: R<2>;
	let mut v827: R<2>;
	let mut v828: R<2>;
	let mut v829: bool;
	let mut v818: R<2>;
	let mut v819: R<2>;
	let mut v820: R<2>;
	let mut v821: R<2>;
	let mut v822: R<2>;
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
	let mut v832: R<4>;
	let mut v834: R<2>;
	let mut v836: R<2>;
	let mut v837: R<2>;
	let mut v838: R<2>;
	let mut v839: R<2>;
	let mut v840: R<2>;
	let mut v841: bool;
	let mut v823: R<2>;
	let mut v824: bool;
	let mut v590: u32;
	let mut v660: R<2>;
	let mut v663: R<2>;
	let mut v664: u32;
	let mut v665: R<2>;
	let mut v844: R<4>;
	let mut v845: R<4>;
	let mut v846: R<2>;
	let mut v848: R<2>;
	let mut v849: R<2>;
	let mut v850: R<2>;
	let mut v851: R<2>;
	let mut v852: R<2>;
	let mut v853: bool;
	let mut v856: R<2>;
	let mut v857: R<2>;
	let mut v858: R<2>;
	let mut v859: R<2>;
	let mut v887: R<2>;
	let mut v888: R<2>;
	let mut v889: bool;
	let mut v666: bool;
	let mut v863: R<2>;
	let mut v864: R<2>;
	let mut v865: R<2>;
	let mut v866: bool;
	let mut v860: R<2>;
	let mut v861: bool;
	let mut v892: R<2>;
	let mut v893: R<2>;
	let mut v896: R<2>;
	let mut v668: bool;
	let mut v869: R<4>;
	let mut v870: R<2>;
	let mut v872: R<2>;
	let mut v875: R<2>;
	let mut v884: u32;
	let mut v897: R<2>;
	let mut v898: bool;
	let mut v672: R<2>;
	let mut v675: R<2>;
	let mut v876: R<2>;
	let mut v877: R<2>;
	let mut v878: R<2>;
	let mut v880: R<2>;
	let mut v881: R<2>;
	let mut v882: R<2>;
	let mut v907: R<2>;
	let mut v908: u32;
	let mut v909: R<2>;
	let mut v902: R<2>;
	let mut v903: R<2>;
	let mut v904: R<2>;
	let mut v905: R<2>;
	let mut v676: R<2>;
	let mut v677: R<2>;
	let mut v678: bool;
	let mut v910: bool;
	let mut v683: R<2>;
	let mut v684: R<2>;
	let mut v685: R<2>;
	let mut v686: R<2>;
	let mut v687: R<2>;
	let mut v688: R<2>;
	let mut v689: bool;
	let mut v931: bool;
	let mut v912: R<2>;
	let mut v973: R<2>;
	let mut v974: R<2>;
	let mut v975: R<2>;
	let mut v978: R<2>;
	let mut v979: R<2>;
	let mut v980: R<2>;
	let mut v981: R<2>;
	let mut v982: R<2>;
	let mut v983: R<2>;
	let mut v984: R<2>;
	let mut v986: R<2>;
	let mut v988: R<2>;
	let mut v989: R<2>;
	let mut v991: R<2>;
	let mut v992: R<2>;
	let mut v993: bool;
	let mut v996: R<2>;
	let mut v997: R<2>;
	let mut v998: R<2>;
	let mut v999: R<2>;
	let mut v1000: R<2>;
	let mut v692: R<2>;
	let mut v695: R<2>;
	let mut v696: R<2>;
	let mut v697: R<2>;
	let mut v702: R<2>;
	let mut v703: bool;
	let mut v706: R<4>;
	let mut v935: R<2>;
	let mut v938: R<2>;
	let mut v913: R<2>;
	let mut v915: R<2>;
	let mut v916: R<2>;
	let mut v917: R<2>;
	let mut v918: R<2>;
	let mut v919: R<2>;
	let mut v920: R<2>;
	let mut v922: R<2>;
	let mut v923: R<2>;
	let mut v924: R<2>;
	let mut v925: R<2>;
	let mut v926: R<2>;
	let mut v927: R<2>;
	let mut v928: R<2>;
	let mut v929: R<2>;
	let mut v1005: R<2>;
	let mut v1008: R<2>;
	let mut v1009: R<2>;
	let mut v1010: R<2>;
	let mut v1011: bool;
	let mut v1001: R<2>;
	let mut v1002: R<2>;
	let mut v1003: bool;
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
	let mut v939: R<2>;
	let mut v940: R<2>;
	let mut v941: bool;
	let mut v1014: R<2>;
	let mut v1015: R<2>;
	let mut v1016: bool;
	let mut v1019: R<2>;
	let mut v1049: R<2>;
	let mut v1052: R<2>;
	let mut v1053: R<2>;
	let mut v1054: bool;
	let mut v730: R<4>;
	let mut v732: u32;
	let mut v947: R<4>;
	let mut v948: R<2>;
	let mut v950: R<2>;
	let mut v951: R<2>;
	let mut v952: R<2>;
	let mut v953: bool;
	let mut v1033: R<2>;
	let mut v1034: R<2>;
	let mut v1035: R<2>;
	let mut v1036: bool;
	let mut v1039: R<2>;
	let mut v1022: R<2>;
	let mut v1023: R<2>;
	let mut v1024: R<2>;
	let mut v1025: R<2>;
	let mut v1028: R<2>;
	let mut v1029: R<2>;
	let mut v1031: R<2>;
	let mut v1058: R<2>;
	let mut v1059: R<2>;
	let mut v1060: bool;
	let mut v1063: R<2>;
	let mut v1064: R<2>;
	let mut v956: R<2>;
	let mut v959: R<2>;
	let mut v962: R<2>;
	let mut v1042: R<2>;
	let mut v1043: R<2>;
	let mut v1046: R<2>;
	let mut v1040: R<2>;
	let mut v1116: R<2>;
	let mut v1117: R<2>;
	let mut v1119: R<2>;
	let mut v1120: R<2>;
	let mut v1122: R<2>;
	let mut v1123: R<2>;
	let mut v1127: R<2>;
	let mut v1130: R<2>;
	let mut v1074: R<4>;
	let mut v1087: R<4>;
	let mut v1089: R<2>;
	let mut v1097: R<4>;
	let mut v1098: R<4>;
	let mut v1105: R<4>;
	let mut v1229: R<2>;
	let mut v1230: u32;
	let mut v1231: R<2>;
	let mut v963: R<2>;
	let mut v964: R<2>;
	let mut v965: R<2>;
	let mut v966: R<2>;
	let mut v967: bool;
	let mut v1047: R<2>;
	let mut v1132: R<2>;
	let mut v1133: R<2>;
	let mut v1134: bool;
	let mut v1232: bool;
	let mut v969: u32;
	let mut v1136: R<4>;
	let mut v1138: R<2>;
	let mut v1139: R<2>;
	let mut v1140: R<2>;
	let mut v1141: R<2>;
	let mut v1142: bool;
	let mut v1145: R<2>;
	let mut v1251: R<2>;
	let mut v1252: R<2>;
	let mut v1253: bool;
	let mut v1234: R<2>;
	let mut v1152: R<4>;
	let mut v1153: R<4>;
	let mut v1154: R<2>;
	let mut v1156: R<2>;
	let mut v1159: R<2>;
	let mut v1147: R<2>;
	let mut v1148: R<2>;
	let mut v1149: R<2>;
	let mut v1150: bool;
	let mut v1256: R<4>;
	let mut v1258: R<2>;
	let mut v1259: R<4>;
	let mut v1260: R<4>;
	let mut v1261: R<2>;
	let mut v1262: R<2>;
	let mut v1264: R<2>;
	let mut v1268: R<4>;
	let mut v1271: R<2>;
	let mut v1272: R<2>;
	let mut v1273: bool;
	let mut v1244: R<2>;
	let mut v1246: R<2>;
	let mut v1247: R<2>;
	let mut v1248: R<2>;
	let mut v1160: R<2>;
	let mut v1161: R<2>;
	let mut v1162: bool;
	let mut v1211: R<2>;
	let mut v1214: R<2>;
	let mut v1276: R<4>;
	let mut v1277: R<2>;
	let mut v1278: R<2>;
	let mut v1281: R<2>;
	let mut v1282: R<2>;
	let mut v1283: R<2>;
	let mut v1284: R<2>;
	let mut v1289: R<4>;
	let mut v1290: R<2>;
	let mut v1291: R<2>;
	let mut v1292: bool;
	let mut v1295: R<2>;
	let mut v1296: R<2>;
	let mut v1164: R<4>;
	let mut v1165: R<4>;
	let mut v1166: R<2>;
	let mut v1168: R<2>;
	let mut v1169: R<2>;
	let mut v1170: bool;
	let mut v1219: R<2>;
	let mut v1220: R<2>;
	let mut v1221: R<2>;
	let mut v1222: R<2>;
	let mut v1223: R<2>;
	let mut v1224: R<2>;
	let mut v1225: R<2>;
	let mut v1335: R<2>;
	let mut v1336: R<2>;
	let mut v1337: R<2>;
	let mut v1338: R<2>;
	let mut v1339: R<2>;
	let mut v1340: R<2>;
	let mut v1341: bool;
	let mut v1297: R<2>;
	let mut v1299: R<2>;
	let mut v1302: R<2>;
	let mut v1303: R<2>;
	let mut v1306: R<2>;
	let mut v1318: R<4>;
	let mut v1319: R<4>;
	let mut v1326: R<4>;
	let mut v1327: R<4>;
	let mut v1332: R<2>;
	let mut v1333: bool;
	let mut v1178: R<2>;
	let mut v1180: R<2>;
	let mut v1181: R<2>;
	let mut v1182: R<2>;
	let mut v1183: R<2>;
	let mut v1184: bool;
	let mut v1345: R<2>;
	let mut v1348: R<2>;
	let mut v1349: R<2>;
	let mut v1350: R<2>;
	let mut v1351: bool;
	let mut v1371: u32;
	let mut v1188: R<2>;
	let mut v1190: R<2>;
	let mut v1191: R<2>;
	let mut v1193: R<2>;
	let mut v1194: R<2>;
	let mut v1196: R<2>;
	let mut v1197: R<2>;
	let mut v1202: R<2>;
	let mut v1205: R<2>;
	let mut v1354: R<2>;
	let mut v1357: R<2>;
	let mut v1206: R<2>;
	let mut v1207: R<2>;
	let mut v1208: R<2>;
	let mut v1358: bool;
	let mut v1361: R<2>;
	let mut v1362: R<2>;
	let mut v1365: R<2>;
	let mut v1368: R<2>;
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
			v75 = i94958e2e818b194b(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v24, a0, a2);
			v77 = ceq_r(v75, splat(4294967295u32 as u32));
			v78 = and_r(v24, v77);
			v79 = bic_r(v24, v78);
			v80 = any(&v79);
			if v80 {
				v86 = add64(a0, splat64(176u64 as u64));
				v87 = lda_u32(v86, v79);
				v88 = i5d83fee86b5c4c99(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v79, a0, v87, a2, splat(0u32 as u32));
				v89 = lda_u32(v86, v79);
				v90 = i5d83fee86b5c4c99(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v79, a0, v89, a2, splat(1u32 as u32));
				v91 = lda_u32(v86, v79);
				v92 = i5d83fee86b5c4c99(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v79, a0, v91, a2, splat(2u32 as u32));
				v93 = ib58aabe68a35d2ce(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v79, a0, a1, v88, v90);
				v95 = lda_u32(add64(a1, splat64(436u64 as u64)), v79);
				v96 = cat_w(v95, R([vdupq_n_u32(0); 2]));
				v98 = lda_u32(add64(a1, splat64(432u64 as u64)), v79);
				v99 = cat_w(v98, R([vdupq_n_u32(0); 2]));
				v101 = lda_u32(add64(a1, splat64(440u64 as u64)), v79);
				v102 = cat_w(v101, R([vdupq_n_u32(0); 2]));
				v103 = fla((cx.fp as u64).wrapping_add(12544), 4);
				v104 = i787b4e3889e15776(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v79, a0, v88, v90, splat(if true { u32::MAX } else { 0 }), splat64((0i64 as i64) as u64), splat64((0i64 as i64) as u64));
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
								v164 = i5d83fee86b5c4c99(Cx { fp: cx.fp.wrapping_add(28160), ..cx }, v157, a0, v163, v161, splat(2u32 as u32));
								v165 = bsl_w(v157, v164, v109);
								v166 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((cx.fp as u64).wrapping_add(12544)) as *const u32).add(4 * r))));
								v167 = lda_u32(v162, v157);
								v168 = i5d83fee86b5c4c99(Cx { fp: cx.fp.wrapping_add(28160), ..cx }, v157, a0, v167, v166, splat(3u32 as u32));
								v169 = bsl_w(v157, v168, v110);
								v170 = bsl_r(v157, splat(if false { u32::MAX } else { 0 }), v111);
								v171 = lda_u32(v162, v157);
								v172 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((cx.fp as u64).wrapping_add(12544)) as *const u32).add(4 * r))));
								v173 = i5d83fee86b5c4c99(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v157, a0, v171, v172, splat(4u32 as u32));
								v174 = if65833995c6fc834(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v157, a1, v173);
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
									v194 = i787b4e3889e15776(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v190, a0, v88, v90, v170, v165, v169);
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
						v127 = i6425cbd36bd29bc5(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v79, a0, v88, v90, splat64(v126 as u64), splat64(v126 as u64));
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
								v200 = i3bb9bfd15b86a7c7(Cx { fp: cx.fp.wrapping_add(28672), ..cx }, v151, a0, v199, 0u32, v88);
								v202 = ceq_r(v200, splat(4294967295u32 as u32));
								v203 = bic_r(v151, v202);
								v204 = any(&v203);
								if v204 {
									v254 = lda_u32(v146, v203);
									v255 = i5d83fee86b5c4c99(Cx { fp: cx.fp.wrapping_add(28672), ..cx }, v203, a0, v254, v200, splat(1u32 as u32));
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
												v320 = i44d1ee691d2131c2(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v315, a0, v88, v90, splat64(v126 as u64), splat64(v126 as u64), splat64(((v301 as i64)) as u64));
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
														v332 = icd9069b3b1809b11(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v326, a0, v88, v330, v331);
														v334 = 20u32.wrapping_add(4u32.wrapping_mul(v301));
														v338 = add64(a1, cat_w(add_r(a4, splat(4u32.wrapping_mul(v334) as u32)), R([vdupq_n_u32(0); 2])));
														sta_u32(v338, v326, splat(0u32 as u32));
														v341 = ceq_r(v332, splat(1u32 as u32));
														v342 = and_r(v326, v341);
														v343 = bic_r(v326, v341);
														v344 = any(&v342);
														if v344 {
															v353 = ld64n((cx.fp as u64).wrapping_add(14080) as u64);
															v354 = id867a7affe1def07(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v342, a1, a4, splat(v334 as u32), v353);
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
																			v550 = icb434ce01828c263(Cx { fp: cx.fp.wrapping_add(29184), ..cx }, v538, a0, v88, v90, splat(v509 as u32));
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
																				v567 = i787b4e3889e15776(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v530, a0, v88, v90, splat(if true { u32::MAX } else { 0 }), splat64((0i64 as i64) as u64), splat64((0i64 as i64) as u64));
																				v576 = v567;
																				break 'b126;
																			} else {
																				v569 = add64(a0, splat64(180u64 as u64));
																				v570 = lda_u32(v569, v530);
																				v571 = i5d83fee86b5c4c99(Cx { fp: cx.fp.wrapping_add(28160), ..cx }, v530, a0, v570, v511, splat(2u32 as u32));
																				v572 = lda_u32(v569, v530);
																				v573 = i5d83fee86b5c4c99(Cx { fp: cx.fp.wrapping_add(28160), ..cx }, v530, a0, v572, v511, splat(3u32 as u32));
																				v574 = i787b4e3889e15776(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v530, a0, v88, v90, splat(if false { u32::MAX } else { 0 }), v571, v573);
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
																		v579 = i9fecb056dec36ddd(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v564, a0, a1, a4, v446, v88, v90, v558, v93, v125, v92);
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
																	v645 = icb434ce01828c263(Cx { fp: cx.fp.wrapping_add(29184), ..cx }, v636, a0, v88, v90, v598);
																	v646 = bsl_r(v636, v645, v641);
																	v649 = v646;
																	break 'b134;
																} else {
																	v649 = v641;
																	break 'b134;
																}
															}
															v650 = i5d83fee86b5c4c99(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v604, a0, v630, v649, splat(4u32 as u32));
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
																		'b164: {
																			v668 = (v664 < 64u32);
																			if v668 {
																				v672 = bsl_r(v663, ceq_r(v665, splat(4294967295u32 as u32)), splat(if v668 { u32::MAX } else { 0 }));
																				v675 = v672;
																				break 'b164;
																			} else {
																				v675 = splat(if v668 { u32::MAX } else { 0 });
																				break 'b164;
																			}
																		}
																		v676 = v675;
																		v677 = and_r(v663, v676);
																		v678 = any(&v677);
																		if v678 {
																			'b183: {
																				v683 = lda_u8(add64(a5, cat_w(add_r(a6, splat(v664 as u32)), R([vdupq_n_u32(0); 2]))), v677);
																				v684 = v683;
																				v685 = clt_r(v684, v120);
																				v686 = v685;
																				v687 = and_r(v677, v686);
																				v688 = bic_r(v677, v686);
																				v689 = any(&v687);
																				if v689 {
																					'b189: {
																						v692 = lda_u32(v629, v687);
																						v695 = and_r(v631, clt_r(v684, splat(64u32 as u32)));
																						v696 = and_r(v687, v695);
																						v697 = bic_r(v687, v695);
																						v702 = lda_u32(add64(a5, cat_w(add_r(a7, mul_r(splat(4u32 as u32), v684)), R([vdupq_n_u32(0); 2]))), v696);
																						v703 = any(&v697);
																						if v703 {
																							v725 = icb434ce01828c263(Cx { fp: cx.fp.wrapping_add(29184), ..cx }, v697, a0, v88, v90, v684);
																							v726 = bsl_r(v697, v725, v702);
																							v729 = v726;
																							break 'b189;
																						} else {
																							v729 = v702;
																							break 'b189;
																						}
																					}
																					v730 = i5d83fee86b5c4c99(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v687, a0, v692, v729, splat(4u32 as u32));
																					v706 = v730;
																					break 'b183;
																				} else {
																					v706 = splat64(v43 as u64);
																					break 'b183;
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
												v735 = icb434ce01828c263(Cx { fp: cx.fp.wrapping_add(29184), ..cx }, v493, a0, v88, v90, v483);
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
											v743 = i5d83fee86b5c4c99(Cx { fp: cx.fp.wrapping_add(28160), ..cx }, v462, a0, v742, v739, splat(2u32 as u32));
											{ let i = words2(iota(0)); stj_u64(v462, v743, |j| (((cx.fp as u64).wrapping_add(14080)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
											v745 = lda_u32(v741, v462);
											v746 = i5d83fee86b5c4c99(Cx { fp: cx.fp.wrapping_add(28160), ..cx }, v462, a0, v745, v739, splat(3u32 as u32));
											v747 = lda_u32(v741, v462);
											v748 = i5d83fee86b5c4c99(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v462, a0, v747, v739, splat(4u32 as u32));
											v749 = lda_u32(v741, v462);
											v750 = i5d83fee86b5c4c99(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v462, a0, v749, v739, splat(5u32 as u32));
											v751 = ld64n((cx.fp as u64).wrapping_add(14080) as u64);
											v752 = i6425cbd36bd29bc5(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v462, a0, v88, v90, v751, v746);
											v754 = eq64(v748, v102);
											v755 = and_r(v462, v754);
											v756 = any(&v755);
											if v756 {
												v758 = fla((cx.fp as u64).wrapping_add(15360), 4);
												{ let i = words2(iota(0)); stj_u32(v755, v446, |j| (((cx.fp as u64).wrapping_add(15360)).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
												v760 = id84b94eb30bf5591(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v755, a0, a1, a4, v446, v88, v90, v739, v103, v758);
												v762 = cne_r(v760, splat(0u32 as u32));
												v763 = and_r(v755, v762);
												v764 = bsl_r(v763, v760, v448);
												v765 = orr_r(v447, v763);
												v766 = bic_r(v755, v765);
												v767 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((cx.fp as u64).wrapping_add(15360)) as *const u32).add(4 * r))));
												v768 = bsl_r(v766, v767, v446);
												(v771, v772, v773, v774) = (v766, v765, v768, v764);
												break 'b84;
											} else {
												(v771, v772, v773, v774) = (v34, v447, v446, v448);
												break 'b84;
											}
										}
										'b104: {
											v775 = bic_r(v462, v771);
											v776 = bic_r(v775, v772);
											v777 = any(&v776);
											if v777 {
												'b113: {
													if v466 {
														v791 = bsl_r(v776, cne_r(v121, splat(4294967295u32 as u32)), splat(if v466 { u32::MAX } else { 0 }));
														v794 = v791;
														break 'b113;
													} else {
														v794 = splat(if v466 { u32::MAX } else { 0 });
														break 'b113;
													}
												}
												v795 = ceq_r(v121, splat(4294967295u32 as u32));
												v796 = eq64(v748, v96);
												v798 = orr_r(v795, v796);
												v799 = bic_r(v776, v798);
												v800 = v794;
												v801 = bic_r(v799, v800);
												v803 = clt_r(v483, v119);
												v804 = bic_r(v801, v803);
												v807 = bsl_r(v799, bsl_r(v801, bsl_r(v804, splat(3u32 as u32), splat(4u32 as u32)), splat(2u32 as u32)), splat(0u32 as u32));
												(v809, v810, v811, v812, v813, v814, v815) = (v776, 0u32, v774, v772, splat(if false { u32::MAX } else { 0 }), splat(if false { u32::MAX } else { 0 }), v449);
												'l125: loop {
													'b137: {
														v816 = any(&v809);
														if v816 {
															v827 = clt_r(splat(v810 as u32), v752);
															v828 = and_r(v809, v827);
															v829 = any(&v828);
															if v829 {
																'b149: {
																	v832 = ld64n((cx.fp as u64).wrapping_add(14080) as u64);
																	v834 = i44d1ee691d2131c2(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v828, a0, v88, v90, v832, v746, splat64(((v810 as i64)) as u64));
																	v836 = ceq_r(v834, splat(4294967295u32 as u32));
																	v837 = and_r(v828, v836);
																	v838 = bsl_r(v837, splat(8u32 as u32), v811);
																	v839 = orr_r(v812, v837);
																	v840 = bic_r(v828, v839);
																	v841 = any(&v840);
																	if v841 {
																		v844 = cat_w(v834, R([vdupq_n_u32(0); 2]));
																		v845 = fla((cx.fp as u64).wrapping_add(16896), 8);
																		v846 = icd9069b3b1809b11(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v840, a0, v88, v844, v845);
																		v848 = ceq_r(v846, splat(0u32 as u32));
																		v849 = and_r(v840, v848);
																		v850 = bsl_r(v849, splat(8u32 as u32), v838);
																		v851 = orr_r(v839, v849);
																		v852 = bic_r(v840, v851);
																		v853 = any(&v852);
																		if v853 {
																			'b161: {
																				v863 = ceq_r(v846, splat(1u32 as u32));
																				v864 = v863;
																				v865 = and_r(v852, v864);
																				v866 = any(&v865);
																				if v866 {
																					v869 = ld64n((cx.fp as u64).wrapping_add(16896) as u64);
																					v870 = id867a7affe1def07(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v865, a1, a4, v773, v869);
																					v872 = bsl_r(v865, ceq_r(v870, splat(4294967295u32 as u32)), v863);
																					v875 = v872;
																					break 'b161;
																				} else {
																					v875 = v863;
																					break 'b161;
																				}
																			}
																			v876 = v875;
																			v877 = and_r(v852, v876);
																			v878 = bsl_r(v877, splat(if true { u32::MAX } else { 0 }), v813);
																			v880 = ceq_r(v846, splat(6u32 as u32));
																			v881 = and_r(v852, v880);
																			v882 = bsl_r(v881, splat(if true { u32::MAX } else { 0 }), v814);
																			(v856, v857, v858, v859) = (v851, v850, v878, v882);
																			break 'b149;
																		} else {
																			(v856, v857, v858, v859) = (v851, v850, v813, v814);
																			break 'b149;
																		}
																	} else {
																		(v856, v857, v858, v859) = (v839, v838, v813, v814);
																		break 'b149;
																	}
																}
																v860 = bic_r(v828, v856);
																v861 = any(&v860);
																if v861 {
																	v884 = v810.wrapping_add(1u32);
																	(v809, v810, v811, v812, v813, v814, v815) = (v860, v884, v857, v856, v858, v859, v834);
																	continue 'l125;
																} else {
																	(v818, v819, v820, v821, v822) = (v856, v857, v858, v859, v834);
																	break 'b137;
																}
															} else {
																(v818, v819, v820, v821, v822) = (v812, v811, v813, v814, v815);
																break 'b137;
															}
														} else {
															(v818, v819, v820, v821, v822) = (v812, v811, v813, v814, v815);
															break 'b137;
														}
													}
													v823 = bic_r(v776, v818);
													v824 = any(&v823);
													if v824 {
														'b158: {
															v887 = v796;
															v888 = bic_r(v823, v887);
															v889 = any(&v888);
															if v889 {
																v892 = iabe8cc8c17c29fb6(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v888, a1, v750, v752);
																v893 = bsl_r(v888, v892, splat(4294967295u32 as u32));
																v896 = v893;
																break 'b158;
															} else {
																v896 = splat(4294967295u32 as u32);
																break 'b158;
															}
														}
														'b166: {
															v897 = and_r(v823, v887);
															v898 = any(&v897);
															if v898 {
																(v907, v908, v909) = (v897, 0u32, splat(4294967295u32 as u32));
																'l165: loop {
																	'b177: {
																		v910 = any(&v907);
																		if v910 {
																			'b184: {
																				v931 = (v908 < 6u32);
																				if v931 {
																					v935 = bsl_r(v907, ceq_r(v909, splat(4294967295u32 as u32)), splat(if v931 { u32::MAX } else { 0 }));
																					v938 = v935;
																					break 'b184;
																				} else {
																					v938 = splat(if v931 { u32::MAX } else { 0 });
																					break 'b184;
																				}
																			}
																			v939 = v938;
																			v940 = and_r(v907, v939);
																			v941 = any(&v940);
																			if v941 {
																				'b207: {
																					v947 = add64(a1, splat64(((320u32.wrapping_add(4u32.wrapping_mul(7u32.wrapping_add(v908))) as u64)) as u64));
																					v948 = lda_u32(v947, v940);
																					v950 = ne64(cat_w(v948, R([vdupq_n_u32(0); 2])), splat64((0i64 as i64) as u64));
																					v951 = v950;
																					v952 = and_r(v940, v951);
																					v953 = any(&v952);
																					if v953 {
																						v956 = lda_u32(v947, v952);
																						v959 = bsl_r(v952, eq64(cat_w(v956, R([vdupq_n_u32(0); 2])), v750), v950);
																						v962 = v959;
																						break 'b207;
																					} else {
																						v962 = v950;
																						break 'b207;
																					}
																				}
																				v963 = v962;
																				v964 = and_r(v940, v963);
																				v965 = bsl_r(v964, splat(v908 as u32), v909);
																				v966 = bic_r(v940, v818);
																				v967 = any(&v966);
																				if v967 {
																					v969 = v908.wrapping_add(1u32);
																					(v907, v908, v909) = (v966, v969, v965);
																					continue 'l165;
																				} else {
																					v912 = v965;
																					break 'b177;
																				}
																			} else {
																				v912 = v909;
																				break 'b177;
																			}
																		} else {
																			v912 = v909;
																			break 'b177;
																		}
																	}
																	v913 = bic_r(v897, v818);
																	v915 = ceq_r(v912, splat(4294967295u32 as u32));
																	v916 = and_r(v913, v915);
																	v917 = bsl_r(v916, splat(7u32 as u32), v819);
																	v918 = orr_r(v818, v916);
																	v919 = bic_r(v913, v771);
																	v920 = bic_r(v919, v918);
																	v922 = orr_r(v820, v821);
																	v923 = and_r(v920, v922);
																	v924 = bsl_r(v923, splat(5u32 as u32), v917);
																	v925 = orr_r(v918, v923);
																	v926 = bic_r(v920, v771);
																	v927 = bic_r(v926, v925);
																	v928 = bsl_r(v927, splat(5u32 as u32), v822);
																	v929 = bsl_r(v927, v912, v450);
																	(v902, v903, v904, v905) = (v924, v925, v928, v929);
																	break 'b166;
																}
															} else {
																(v902, v903, v904, v905) = (v819, v818, v822, v450);
																break 'b166;
															}
														}
														'b180: {
															if v889 {
																v973 = eq64(v748, v99);
																v974 = and_r(v888, v973);
																v975 = bic_r(v888, v973);
																v978 = and_r(ceq_r(v794, R([vdupq_n_u32(0); 2])), v820);
																v979 = and_r(v974, v978);
																v980 = bsl_r(v979, splat(4u32 as u32), v902);
																v981 = orr_r(v903, v979);
																v982 = bic_r(v974, v771);
																v983 = bic_r(v982, v981);
																v984 = bic_r(v983, v800);
																v986 = bsl_r(v983, bsl_r(v984, splat(4u32 as u32), splat(1u32 as u32)), v904);
																v988 = ceq_r(v896, splat(4294967295u32 as u32));
																v989 = bic_r(v983, v988);
																v991 = bsl_r(v983, bsl_r(v989, v896, splat(255u32 as u32)), v905);
																v992 = bsl_r(v983, splat(1u32 as u32), splat(0u32 as u32));
																v993 = any(&v975);
																if v993 {
																	'b196: {
																		v1005 = and_r(v821, v122);
																		v1008 = orr_r(v820, and_r(v1005, ceq_r(v125, R([vdupq_n_u32(0); 2]))));
																		v1009 = v1008;
																		v1010 = bic_r(v975, v1009);
																		v1011 = any(&v1010);
																		if v1011 {
																			'b203: {
																				v1014 = v122;
																				v1015 = and_r(v1010, v1014);
																				v1016 = any(&v1015);
																				if v1016 {
																					'b208: {
																						v1033 = eq64(v750, v92);
																						v1034 = v1033;
																						v1035 = bic_r(v1015, v1034);
																						v1036 = any(&v1035);
																						if v1036 {
																							v1042 = i4e1555bb93ac1805(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v1035, a0, v750);
																							v1043 = bsl_r(v1035, v1042, v1033);
																							v1046 = v1043;
																							break 'b208;
																						} else {
																							v1046 = v1033;
																							break 'b208;
																						}
																					}
																					v1047 = bsl_r(v1015, v1046, v122);
																					v1039 = v1047;
																					break 'b203;
																				} else {
																					v1039 = v122;
																					break 'b203;
																				}
																			}
																			v1040 = bsl_r(v1010, v1039, v1008);
																			v1019 = v1040;
																			break 'b196;
																		} else {
																			v1019 = v1008;
																			break 'b196;
																		}
																	}
																	v1022 = orr_r(v794, and_r(v1019, v451));
																	v1023 = bic_r(v975, v1022);
																	v1024 = v1019;
																	v1025 = bic_r(v1023, v1024);
																	v1028 = bsl_r(v975, bsl_r(v1023, bsl_r(v1025, splat(3u32 as u32), splat(2u32 as u32)), splat(1u32 as u32)), v986);
																	v1029 = bic_r(v975, v988);
																	v1031 = bsl_r(v975, bsl_r(v1029, v896, splat(255u32 as u32)), v991);
																	(v996, v997, v998, v999, v1000) = (v981, v1028, v1031, v992, v980);
																	break 'b180;
																} else {
																	(v996, v997, v998, v999, v1000) = (v981, v986, v991, v992, v980);
																	break 'b180;
																}
															} else {
																(v996, v997, v998, v999, v1000) = (v903, v904, v905, splat(0u32 as u32), v902);
																break 'b180;
															}
														}
														v1001 = bic_r(v823, v771);
														v1002 = bic_r(v1001, v996);
														v1003 = any(&v1002);
														if v1003 {
															'b206: {
																v1049 = ceq_r(v997, splat(1u32 as u32));
																v1052 = orr_r(v1049, ceq_r(v997, splat(2u32 as u32)));
																v1053 = and_r(v1002, v1052);
																v1054 = any(&v1053);
																if v1054 {
																	'b209: {
																		v1058 = ceq_r(v896, splat(4294967295u32 as u32));
																		v1059 = bic_r(v1053, v1058);
																		v1060 = any(&v1059);
																		if v1060 {
																			v1116 = ceq_r(v896, splat(2u32 as u32));
																			v1117 = bic_r(v1059, v1116);
																			v1119 = ceq_r(v896, splat(3u32 as u32));
																			v1120 = bic_r(v1117, v1119);
																			v1122 = ceq_r(v896, splat(6u32 as u32));
																			v1123 = bic_r(v1120, v1122);
																			v1127 = bsl_r(v1059, bsl_r(v1117, bsl_r(v1120, bsl_r(v1123, splat(1u32 as u32), splat(4294967295u32 as u32)), splat(2u32 as u32)), splat(3u32 as u32)), splat(4294967295u32 as u32));
																			v1130 = v1127;
																			break 'b209;
																		} else {
																			v1130 = splat(4294967295u32 as u32);
																			break 'b209;
																		}
																	}
																	'b219: {
																		v1132 = cne_r(v1130, splat(4294967295u32 as u32));
																		v1133 = and_r(v1053, v1132);
																		v1134 = any(&v1133);
																		if v1134 {
																			'b223: {
																				v1136 = ld64n((cx.fp as u64).wrapping_add(14080) as u64);
																				v1138 = i44d1ee691d2131c2(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v1133, a0, v88, v90, v1136, v746, cat_w(v1130, R([vdupq_n_u32(0); 2])));
																				v1139 = cne_r(v1138, splat(4294967295u32 as u32));
																				v1140 = v1139;
																				v1141 = and_r(v1133, v1140);
																				v1142 = any(&v1141);
																				if v1142 {
																					v1152 = cat_w(v1138, R([vdupq_n_u32(0); 2]));
																					v1153 = fla((cx.fp as u64).wrapping_add(18688), 8);
																					v1154 = icd9069b3b1809b11(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v1141, a0, v88, v1152, v1153);
																					v1156 = bsl_r(v1141, ceq_r(v1154, splat(1u32 as u32)), v1139);
																					v1159 = v1156;
																					break 'b223;
																				} else {
																					v1159 = v1139;
																					break 'b223;
																				}
																			}
																			v1160 = v1159;
																			v1161 = and_r(v1133, v1160);
																			v1162 = any(&v1161);
																			if v1162 {
																				v1164 = fla((cx.fp as u64).wrapping_add(18688), 8);
																				v1165 = ld64n((cx.fp as u64).wrapping_add(18688) as u64);
																				v1166 = id867a7affe1def07(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v1161, a1, a4, v773, v1165);
																				v1168 = cne_r(v1166, splat(4294967295u32 as u32));
																				v1169 = and_r(v1161, v1168);
																				v1170 = any(&v1169);
																				if v1170 {
																					'b244: {
																						v1178 = lda_u32(add64(a1, cat_w(add_r(a4, mul_r(splat(4u32 as u32), add_r(v1166, splat(1u32 as u32)))), R([vdupq_n_u32(0); 2]))), v1169);
																						v1180 = and_r(R(core::array::from_fn(|r| vshlq_u32(v1178.0[r], vdupq_n_s32(-(((8u32 as u32) % 32) as i32))))), splat(255u32 as u32));
																						v1181 = clt_r(v1180, splat(6u32 as u32));
																						v1182 = v1181;
																						v1183 = and_r(v1169, v1182);
																						v1184 = any(&v1183);
																						if v1184 {
																							v1188 = and_r(R(core::array::from_fn(|r| vshlq_u32(v1178.0[r], vdupq_n_s32(-(((16u32 as u32) % 32) as i32))))), splat(255u32 as u32));
																							v1190 = ceq_r(v1180, splat(2u32 as u32));
																							v1191 = bic_r(v1183, v1190);
																							v1193 = ceq_r(v1180, splat(3u32 as u32));
																							v1194 = bic_r(v1191, v1193);
																							v1196 = ceq_r(v1180, splat(6u32 as u32));
																							v1197 = bic_r(v1194, v1196);
																							v1202 = bsl_r(v1183, ceq_r(v1188, bsl_r(v1191, bsl_r(v1194, bsl_r(v1197, splat(1u32 as u32), splat(4294967295u32 as u32)), splat(2u32 as u32)), splat(3u32 as u32))), v1181);
																							v1205 = v1202;
																							break 'b244;
																						} else {
																							v1205 = v1181;
																							break 'b244;
																						}
																					}
																					v1206 = v1205;
																					v1207 = and_r(v1169, v1206);
																					v1208 = bsl_r(v1207, v1178, splat(4294967295u32 as u32));
																					v1145 = v1208;
																					break 'b219;
																				} else {
																					v1145 = splat(4294967295u32 as u32);
																					break 'b219;
																				}
																			} else {
																				v1145 = splat(4294967295u32 as u32);
																				break 'b219;
																			}
																		} else {
																			v1145 = splat(4294967295u32 as u32);
																			break 'b219;
																		}
																	}
																	'b230: {
																		v1147 = cne_r(v1145, splat(4294967295u32 as u32));
																		v1148 = and_r(v1053, v1147);
																		v1149 = bic_r(v1053, v1147);
																		v1150 = any(&v1148);
																		if v1150 {
																			v1211 = bsl_r(v1148, and_r(v1145, splat(255u32 as u32)), splat(255u32 as u32));
																			v1214 = v1211;
																			break 'b230;
																		} else {
																			v1214 = splat(255u32 as u32);
																			break 'b230;
																		}
																	}
																	v1219 = orr_r(ceq_r(and_r(v93, ceq_r(v896, splat(6u32 as u32))), R([vdupq_n_u32(0); 2])), v794);
																	v1220 = and_r(v1149, v1219);
																	v1221 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((cx.fp as u64).wrapping_add(12544)) as *const u32).add(4 * r))));
																	v1222 = bsl_r(v1220, v1221, splat(4294967295u32 as u32));
																	v1223 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((cx.fp as u64).wrapping_add(12544)) as *const u32).add(4 * r))));
																	v1224 = bsl_r(v1220, v1223, v1214);
																	v1225 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((cx.fp as u64).wrapping_add(12544)) as *const u32).add(4 * r))));
																	{ let i = words2(iota(0)); stj_u32(v1220, add_r(v1225, splat(1u32 as u32)), |j| (((cx.fp as u64).wrapping_add(12544)).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
																	(v1063, v1064) = (v1222, v1224);
																	break 'b206;
																} else {
																	(v1063, v1064) = (splat(4294967295u32 as u32), splat(255u32 as u32));
																	break 'b206;
																}
															}
															sta_u32(add64(a1, cat_w(add_r(a4, mul_r(splat(4u32 as u32), v773)), R([vdupq_n_u32(0); 2]))), v1002, v997);
															v1074 = add64(a1, cat_w(add_r(a4, mul_r(splat(4u32 as u32), add_r(v773, splat(1u32 as u32)))), R([vdupq_n_u32(0); 2])));
															sta_u32(v1074, v1002, (lo::<2, 4>(v750)));
															sta_u32(add64(a1, cat_w(add_r(a4, mul_r(splat(4u32 as u32), add_r(v773, splat(2u32 as u32)))), R([vdupq_n_u32(0); 2]))), v1002, v752);
															v1087 = add64(a1, cat_w(add_r(a4, mul_r(splat(4u32 as u32), add_r(v773, splat(3u32 as u32)))), R([vdupq_n_u32(0); 2])));
															v1089 = orr_r(v998, R(core::array::from_fn(|r| vshlq_u32(v807.0[r], vdupq_n_s32((((8u32 as u32) % 32) as i32))))));
															sta_u32(v1087, v1002, orr_r(v1089, R(core::array::from_fn(|r| vshlq_u32(v999.0[r], vdupq_n_s32((((16u32 as u32) % 32) as i32)))))));
															v1097 = add64(a1, cat_w(add_r(a4, mul_r(splat(4u32 as u32), add_r(v773, splat(4u32 as u32)))), R([vdupq_n_u32(0); 2])));
															v1098 = ld64n((cx.fp as u64).wrapping_add(14080) as u64);
															sta_u32(v1097, v1002, (lo::<2, 4>(v1098)));
															v1105 = add64(a1, cat_w(add_r(a4, mul_r(splat(4u32 as u32), add_r(v773, splat(5u32 as u32)))), R([vdupq_n_u32(0); 2])));
															sta_u32(v1105, v1002, (lo::<2, 4>(v746)));
															sta_u32(add64(a1, cat_w(add_r(a4, mul_r(splat(4u32 as u32), add_r(v773, splat(6u32 as u32)))), R([vdupq_n_u32(0); 2]))), v1002, v1063);
															(v1229, v1230, v1231) = (v1002, 0u32, splat(0u32 as u32));
															'l210: loop {
																'b222: {
																	v1232 = any(&v1229);
																	if v1232 {
																		v1251 = clt_r(splat(v1230 as u32), v752);
																		v1252 = and_r(v1229, v1251);
																		v1253 = any(&v1252);
																		if v1253 {
																			'b233: {
																				v1256 = ld64n((cx.fp as u64).wrapping_add(14080) as u64);
																				v1258 = i44d1ee691d2131c2(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v1252, a0, v88, v90, v1256, v746, splat64(((v1230 as i64)) as u64));
																				v1259 = cat_w(v1258, R([vdupq_n_u32(0); 2]));
																				v1260 = fla((cx.fp as u64).wrapping_add(18688), 8);
																				v1261 = icd9069b3b1809b11(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v1252, a0, v88, v1259, v1260);
																				v1262 = add_r(v773, splat(8u32 as u32));
																				v1264 = add_r(v1262, splat(4u32.wrapping_mul(v1230) as u32));
																				v1268 = add64(a1, cat_w(add_r(a4, mul_r(splat(4u32 as u32), v1264)), R([vdupq_n_u32(0); 2])));
																				sta_u32(v1268, v1252, splat(0u32 as u32));
																				v1271 = ceq_r(v1261, splat(1u32 as u32));
																				v1272 = and_r(v1252, v1271);
																				v1273 = any(&v1272);
																				if v1273 {
																					v1276 = ld64n((cx.fp as u64).wrapping_add(18688) as u64);
																					v1277 = id867a7affe1def07(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v1272, a1, a4, v1264, v1276);
																					v1278 = cne_r(v1277, splat(4294967295u32 as u32));
																					v1281 = and_r(v1278, cge_r(v1277, v773));
																					v1282 = and_r(v1272, v1281);
																					v1283 = bic_r(v1272, v1281);
																					v1284 = bsl_r(v1282, splat(3u32 as u32), v1261);
																					v1289 = add64(a1, cat_w(add_r(a4, mul_r(splat(4u32 as u32), add_r(v1277, splat(1u32 as u32)))), R([vdupq_n_u32(0); 2])));
																					v1290 = lda_u32(v1289, v1282);
																					v1291 = bsl_r(v1282, v1290, splat(0u32 as u32));
																					v1292 = any(&v1283);
																					if v1292 {
																						v1335 = v1278;
																						v1336 = and_r(v1283, v1335);
																						v1337 = bic_r(v1283, v1335);
																						v1338 = bsl_r(v1336, splat(2u32 as u32), v1284);
																						v1339 = lda_u32(v1289, v1336);
																						v1340 = bsl_r(v1336, v1339, v1291);
																						v1341 = any(&v1337);
																						if v1341 {
																							'b245: {
																								v1345 = and_r(v93, cne_r(v896, splat(4294967295u32 as u32)));
																								v1348 = and_r(v1345, splat(if ((v1230 == 0u32)) { u32::MAX } else { 0 }));
																								v1349 = and_r(v1337, v1348);
																								v1350 = bic_r(v1337, v1348);
																								v1351 = any(&v1349);
																								if v1351 {
																									v1354 = bsl_r(v1349, splat(65535u32 as u32), v1340);
																									v1357 = v1354;
																									break 'b245;
																								} else {
																									v1357 = v1340;
																									break 'b245;
																								}
																							}
																							v1358 = any(&v1350);
																							if v1358 {
																								v1361 = ceq_r(v896, splat(4294967295u32 as u32));
																								v1362 = bic_r(v1350, v1361);
																								v1365 = orr_r(v1064, R(core::array::from_fn(|r| vshlq_u32(bsl_r(v1362, v896, splat(254u32 as u32)).0[r], vdupq_n_s32((((8u32 as u32) % 32) as i32))))));
																								v1368 = bsl_r(v1350, orr_r(v1365, splat(v1230.wrapping_shl(16u32 as u32) as u32)), v1357);
																								(v1295, v1296) = (v1338, v1368);
																								break 'b233;
																							} else {
																								(v1295, v1296) = (v1338, v1357);
																								break 'b233;
																							}
																						} else {
																							(v1295, v1296) = (v1338, v1340);
																							break 'b233;
																						}
																					} else {
																						(v1295, v1296) = (v1284, v1291);
																						break 'b233;
																					}
																				} else {
																					(v1295, v1296) = (v1261, splat(0u32 as u32));
																					break 'b233;
																				}
																			}
																			v1297 = ceq_r(v1295, splat(2u32 as u32));
																			v1299 = orr_r(v1297, ceq_r(v1295, splat(4u32 as u32)));
																			v1302 = orr_r(v1299, ceq_r(v1295, splat(5u32 as u32)));
																			v1303 = and_r(v1252, v1302);
																			v1306 = bsl_r(v1303, orr_r(v1231, splat(1u32.wrapping_shl(v1230 as u32) as u32)), v1231);
																			sta_u32(v1268, v1252, v1295);
																			sta_u32(add64(a1, cat_w(add_r(a4, mul_r(splat(4u32 as u32), add_r(v1264, splat(1u32 as u32)))), R([vdupq_n_u32(0); 2]))), v1252, v1296);
																			v1318 = add64(a1, cat_w(add_r(a4, mul_r(splat(4u32 as u32), add_r(v1264, splat(2u32 as u32)))), R([vdupq_n_u32(0); 2])));
																			v1319 = ld64n((cx.fp as u64).wrapping_add(18688) as u64);
																			sta_u32(v1318, v1252, (lo::<2, 4>(v1319)));
																			v1326 = add64(a1, cat_w(add_r(a4, mul_r(splat(4u32 as u32), add_r(v1264, splat(3u32 as u32)))), R([vdupq_n_u32(0); 2])));
																			v1327 = ld64n((cx.fp as u64).wrapping_add(18688) as u64);
																			sta_u32(v1326, v1252, (lo::<2, 4>(shr64(v1327, (32u64 as u32) % 64))));
																			v1332 = bic_r(v1252, v996);
																			v1333 = any(&v1332);
																			if v1333 {
																				v1371 = v1230.wrapping_add(1u32);
																				(v1229, v1230, v1231) = (v1332, v1371, v1306);
																				continue 'l210;
																			} else {
																				v1234 = v1306;
																				break 'b222;
																			}
																		} else {
																			v1234 = v1231;
																			break 'b222;
																		}
																	} else {
																		v1234 = v1231;
																		break 'b222;
																	}
																}
																sta_u32(add64(a1, cat_w(add_r(a4, mul_r(splat(4u32 as u32), add_r(v773, splat(7u32 as u32)))), R([vdupq_n_u32(0); 2]))), v1002, v1234);
																v1244 = bsl_r(v1002, add_r(v773, add_r(splat(8u32 as u32), mul_r(splat(4u32 as u32), v752))), v773);
																v1246 = ne64(v748, v96);
																v1247 = and_r(v1002, v1246);
																v1248 = bsl_r(v1247, splat(if false { u32::MAX } else { 0 }), v451);
																(v781, v782, v783, v784, v785, v786) = (v996, v1244, v1000, v997, v998, v1248);
																break 'b104;
															}
														} else {
															(v781, v782, v783, v784, v785, v786) = (v996, v773, v1000, v997, v998, v451);
															break 'b104;
														}
													} else {
														(v781, v782, v783, v784, v785, v786) = (v818, v773, v819, v822, v450, v451);
														break 'b104;
													}
												}
											} else {
												(v781, v782, v783, v784, v785, v786) = (v772, v773, v774, v449, v450, v451);
												break 'b104;
											}
										}
										v787 = bic_r(v462, v781);
										v788 = any(&v787);
										if v788 {
											v1374 = v444.wrapping_add(1u32);
											(v443, v444, v445, v446, v447, v448, v449, v450, v451) = (v787, v1374, v487, v782, v781, v783, v784, v785, v786);
											continue 'l31;
										} else {
											(v454, v455, v456) = (v781, v782, v783);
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
									v1377 = and_r(v457, v218);
									v1378 = any(&v1377);
									if v1378 {
										sta_u32(add64(a1, cat_w(add_r(a4, mul_r(splat(4u32 as u32), v455)), R([vdupq_n_u32(0); 2]))), v1377, splat(8u32 as u32));
										sta_u32(add64(a1, cat_w(add_r(a4, mul_r(splat(4u32 as u32), add_r(v455, splat(1u32 as u32)))), R([vdupq_n_u32(0); 2]))), v1377, v141);
										sta_u32(add64(a1, cat_w(add_r(a4, mul_r(splat(4u32 as u32), add_r(v455, splat(2u32 as u32)))), R([vdupq_n_u32(0); 2]))), v1377, splat(0u32 as u32));
										sta_u32(add64(a1, cat_w(add_r(a4, mul_r(splat(4u32 as u32), add_r(v455, splat(3u32 as u32)))), R([vdupq_n_u32(0); 2]))), v1377, splat(255u32 as u32));
										sta_u32(add64(a1, cat_w(add_r(a4, mul_r(splat(4u32 as u32), add_r(v455, splat(4u32 as u32)))), R([vdupq_n_u32(0); 2]))), v1377, splat(4294967295u32 as u32));
										sta_u32(add64(a1, cat_w(add_r(a4, mul_r(splat(4u32 as u32), add_r(v455, splat(5u32 as u32)))), R([vdupq_n_u32(0); 2]))), v1377, splat(4294967295u32 as u32));
										sta_u32(add64(a1, cat_w(add_r(a4, mul_r(splat(4u32 as u32), add_r(v455, splat(6u32 as u32)))), R([vdupq_n_u32(0); 2]))), v1377, splat(4294967295u32 as u32));
										sta_u32(add64(a1, cat_w(add_r(a4, mul_r(splat(4u32 as u32), add_r(v455, splat(7u32 as u32)))), R([vdupq_n_u32(0); 2]))), v1377, splat(0u32 as u32));
										v1428 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((cx.fp as u64).wrapping_add(12544)) as *const u32).add(4 * r))));
										sta_u32(v232, v1377, v1428);
										v1430 = bsl_r(v1377, splat(0u32 as u32), v456);
										v1431 = orr_r(v454, v1377);
										(v1434, v1435) = (v1431, v1430);
										break 'b60;
									} else {
										(v1434, v1435) = (v454, v456);
										break 'b60;
									}
								}
								v1436 = bic_r(v457, v1434);
								v1437 = any(&v1436);
								if v1437 {
									sta_u32(add64(a1, cat_w(add_r(a4, mul_r(splat(4u32 as u32), v455)), R([vdupq_n_u32(0); 2]))), v1436, splat(6u32 as u32));
									sta_u32(add64(a1, cat_w(add_r(a4, mul_r(splat(4u32 as u32), add_r(v455, splat(1u32 as u32)))), R([vdupq_n_u32(0); 2]))), v1436, v141);
									sta_u32(add64(a1, cat_w(add_r(a4, mul_r(splat(4u32 as u32), add_r(v455, splat(2u32 as u32)))), R([vdupq_n_u32(0); 2]))), v1436, v127);
									sta_u32(add64(a1, cat_w(add_r(a4, mul_r(splat(4u32 as u32), add_r(v455, splat(3u32 as u32)))), R([vdupq_n_u32(0); 2]))), v1436, splat(255u32 as u32));
									sta_u32(add64(a1, cat_w(add_r(a4, mul_r(splat(4u32 as u32), add_r(v455, splat(4u32 as u32)))), R([vdupq_n_u32(0); 2]))), v1436, splat(4294967295u32 as u32));
									sta_u32(add64(a1, cat_w(add_r(a4, mul_r(splat(4u32 as u32), add_r(v455, splat(5u32 as u32)))), R([vdupq_n_u32(0); 2]))), v1436, splat(4294967295u32 as u32));
									sta_u32(add64(a1, cat_w(add_r(a4, mul_r(splat(4u32 as u32), add_r(v455, splat(6u32 as u32)))), R([vdupq_n_u32(0); 2]))), v1436, splat(4294967295u32 as u32));
									(v1482, v1483, v1484, v1485, v1486) = (v1436, 0u32, v1435, v1434, splat(0u32 as u32));
									'l69: loop {
										'b80: {
											v1487 = any(&v1482);
											if v1487 {
												v1496 = clt_r(splat(v1483 as u32), v127);
												v1497 = and_r(v1482, v1496);
												v1498 = any(&v1497);
												if v1498 {
													'b96: {
														v1502 = i44d1ee691d2131c2(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v1497, a0, v88, v90, splat64(v126 as u64), splat64(v126 as u64), splat64(((v1483 as i64)) as u64));
														v1504 = ceq_r(v1502, splat(4294967295u32 as u32));
														v1505 = and_r(v1497, v1504);
														v1506 = bsl_r(v1505, splat(8u32 as u32), v1484);
														v1507 = orr_r(v1485, v1505);
														v1508 = bic_r(v1497, v1507);
														v1509 = any(&v1508);
														if v1509 {
															'b105: {
																v1512 = cat_w(v1502, R([vdupq_n_u32(0); 2]));
																v1513 = fla((cx.fp as u64).wrapping_add(14080), 8);
																v1514 = icd9069b3b1809b11(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v1508, a0, v88, v1512, v1513);
																v1515 = add_r(v455, splat(8u32 as u32));
																v1517 = add_r(v1515, splat(4u32.wrapping_mul(v1483) as u32));
																v1519 = ceq_r(v1514, splat(1u32 as u32));
																v1520 = and_r(v1508, v1519);
																v1521 = bic_r(v1508, v1519);
																v1522 = any(&v1520);
																if v1522 {
																	v1531 = ld64n((cx.fp as u64).wrapping_add(14080) as u64);
																	v1532 = id867a7affe1def07(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v1520, a1, a4, v455, v1531);
																	v1534 = ceq_r(v1532, splat(4294967295u32 as u32));
																	v1535 = and_r(v1520, v1534);
																	v1536 = bsl_r(v1535, splat(6u32 as u32), v1506);
																	v1537 = orr_r(v1507, v1535);
																	v1538 = bic_r(v1520, v1537);
																	v1539 = bsl_r(v1538, splat(2u32 as u32), v1514);
																	v1545 = lda_u32(add64(a1, cat_w(add_r(a4, mul_r(splat(4u32 as u32), add_r(v1532, splat(1u32 as u32)))), R([vdupq_n_u32(0); 2]))), v1538);
																	v1546 = bsl_r(v1538, v1545, splat(0u32 as u32));
																	(v1549, v1550, v1551, v1552) = (v1539, v1536, v1537, v1546);
																	break 'b105;
																} else {
																	(v1549, v1550, v1551, v1552) = (v1514, v1506, v1507, splat(0u32 as u32));
																	break 'b105;
																}
															}
															v1554 = ceq_r(v1549, splat(6u32 as u32));
															v1555 = and_r(v1521, v1554);
															v1556 = bic_r(v1521, v1554);
															v1557 = bsl_r(v1555, splat(6u32 as u32), v1550);
															v1558 = orr_r(v1551, v1555);
															v1560 = ceq_r(v1549, splat(0u32 as u32));
															v1561 = and_r(v1556, v1560);
															v1562 = bsl_r(v1561, splat(8u32 as u32), v1557);
															v1563 = orr_r(v1558, v1561);
															v1564 = bic_r(v1508, v1563);
															v1565 = any(&v1564);
															if v1565 {
																v1569 = bsl_r(v1564, orr_r(v1486, splat(1u32.wrapping_shl(v1483 as u32) as u32)), v1486);
																sta_u32(add64(a1, cat_w(add_r(a4, mul_r(splat(4u32 as u32), v1517)), R([vdupq_n_u32(0); 2]))), v1564, v1549);
																sta_u32(add64(a1, cat_w(add_r(a4, mul_r(splat(4u32 as u32), add_r(v1517, splat(1u32 as u32)))), R([vdupq_n_u32(0); 2]))), v1564, v1552);
																v1585 = add64(a1, cat_w(add_r(a4, mul_r(splat(4u32 as u32), add_r(v1517, splat(2u32 as u32)))), R([vdupq_n_u32(0); 2])));
																v1586 = ld64n((cx.fp as u64).wrapping_add(14080) as u64);
																sta_u32(v1585, v1564, (lo::<2, 4>(v1586)));
																v1593 = add64(a1, cat_w(add_r(a4, mul_r(splat(4u32 as u32), add_r(v1517, splat(3u32 as u32)))), R([vdupq_n_u32(0); 2])));
																v1594 = ld64n((cx.fp as u64).wrapping_add(14080) as u64);
																sta_u32(v1593, v1564, (lo::<2, 4>(shr64(v1594, (32u64 as u32) % 64))));
																(v1525, v1526, v1527) = (v1563, v1562, v1569);
																break 'b96;
															} else {
																(v1525, v1526, v1527) = (v1563, v1562, v1486);
																break 'b96;
															}
														} else {
															(v1525, v1526, v1527) = (v1507, v1506, v1486);
															break 'b96;
														}
													}
													v1528 = bic_r(v1497, v1525);
													v1529 = any(&v1528);
													if v1529 {
														v1601 = v1483.wrapping_add(1u32);
														(v1482, v1483, v1484, v1485, v1486) = (v1528, v1601, v1526, v1525, v1527);
														continue 'l69;
													} else {
														(v1489, v1490, v1491) = (v1525, v1527, v1526);
														break 'b80;
													}
												} else {
													(v1489, v1490, v1491) = (v1485, v1486, v1484);
													break 'b80;
												}
											} else {
												(v1489, v1490, v1491) = (v1485, v1486, v1484);
												break 'b80;
											}
										}
										v1492 = bic_r(v1436, v1489);
										v1493 = any(&v1492);
										if v1493 {
											sta_u32(add64(a1, cat_w(add_r(a4, mul_r(splat(4u32 as u32), add_r(v455, splat(7u32 as u32)))), R([vdupq_n_u32(0); 2]))), v1492, v1490);
											v1610 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((cx.fp as u64).wrapping_add(12544)) as *const u32).add(4 * r))));
											sta_u32(v232, v1492, v1610);
											v1612 = bsl_r(v1492, splat(0u32 as u32), v1491);
											v84 = v1612;
											break 'b5;
										} else {
											v84 = v1491;
											break 'b5;
										}
									}
								} else {
									v84 = v1435;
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
			v82 = i9f786f152f5d160d(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v24, v59, v63, a2, a3, a4, v68, a6, a7, a8);
			v84 = v82;
			break 'b5;
		}
	}
	return v84;
}

/// `wv_writer`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i759c6d8f90e77a44(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u32, a4: u32, a5: u32) -> u32 {
	let mut v2: R<2>;
	let mut v17: u32;
	let mut v24: u32;
	let mut v31: u32;
	let mut v28: u32;
	let mut v29: bool;
	let mut v33: bool;
	let mut v36: bool;
	let mut v38: bool;
	let mut v41: bool;
	let mut v43: bool;
	let mut v46: bool;
	'b3: {
		v2 = k;
		v17 = (((a2.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
		v24 = (((a2.wrapping_add(((384u32.wrapping_add(4u32.wrapping_mul(v17.wrapping_mul(a3).wrapping_add(3u32))) as u64))) as u64)) as *const u32).read_unaligned();
		if ((v24 != 1610612737u32)) {
			v31 = 4294967295u32;
			break 'b3;
		} else {
			'b6: {
				v28 = id281e61484cba69d(Cx { fp: cx.fp.wrapping_add(2560), ..cx }, v2, a0, a1, a2, a3, a4, a5);
				v29 = (v28 != 4294967295u32);
				if v29 {
					v33 = (v28 != 4294967294u32);
					v36 = v33;
					break 'b6;
				} else {
					v36 = v29;
					break 'b6;
				}
			}
			'b9: {
				if v36 {
					v38 = (v28 != 4294967293u32);
					v41 = v38;
					break 'b9;
				} else {
					v41 = v36;
					break 'b9;
				}
			}
			'b12: {
				if v41 {
					v43 = (v28 != 4294967292u32);
					v46 = v43;
					break 'b12;
				} else {
					v46 = v41;
					break 'b12;
				}
			}
			if v46 {
				v31 = v28;
				break 'b3;
			} else {
				v31 = 4294967295u32;
				break 'b3;
			}
		}
	}
	return v31;
}

/// `clif_tape_end`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i75e585e43ded33a2(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u32) -> u32 {
	let mut v0: R<2>;
	let mut v13: u32;
	let mut v16: u32;
	let mut v20: u32;
	let mut v18: u32;
	'b3: {
		v0 = k;
		v13 = (((a1.wrapping_add((((12u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
		if ((v13 == 17u32)) {
			v16 = i485d5508a418cfdc(Cx { fp: cx.fp.wrapping_add(1536), ..cx }, v0, a0, a1, a2, a3);
			v20 = v16;
			break 'b3;
		} else {
			v18 = i7243aa0dd10c9b78(Cx { fp: cx.fp.wrapping_add(1536), ..cx }, v0, a0, a1, a2, a3);
			v20 = v18;
			break 'b3;
		}
	}
	return v20;
}

/// `wv_run_key`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i763d98c7fe225ab6(cx: Cx, k: R<2>, a0: R<4>, a1: R<2>, a2: R<4>, a3: R<2>) -> R<2> {
	let mut v1: R<2>;
	let mut v11: R<4>;
	let mut v12: R<4>;
	let mut v13: R<2>;
	let mut v15: R<2>;
	let mut v16: u32;
	let mut v17: R<2>;
	let mut v18: bool;
	let mut v22: R<4>;
	let mut v26: R<2>;
	let mut v29: R<2>;
	let mut v30: R<2>;
	let mut v31: bool;
	let mut v20: R<2>;
	let mut v37: R<2>;
	let mut v38: R<2>;
	let mut v39: bool;
	let mut v42: R<4>;
	let mut v47: R<4>;
	let mut v49: R<2>;
	let mut v52: R<2>;
	let mut v54: u32;
	v1 = k;
	v11 = add64(a0, splat64(176u64 as u64));
	v12 = lda_u64(v11, v1);
	v13 = i9034f6859ee09846(Cx { fp: cx.fp.wrapping_add(11264), ..cx }, v1, v12, a1);
	(v15, v16, v17) = (v1, 0u32, splat(if true { u32::MAX } else { 0 }));
	'l1: loop {
		'b6: {
			v18 = any(&v15);
			if v18 {
				v22 = lda_u64(v11, v15);
				v26 = lda_u32(add64(v22, cat_w(add_r(a1, splat(8u32 as u32)), R([vdupq_n_u32(0); 2]))), v15);
				v29 = and_r(clt_r(splat(v16 as u32), v26), v17);
				v30 = and_r(v15, v29);
				v31 = any(&v30);
				if v31 {
					'b9: {
						v37 = cne_r(and_r(R(core::array::from_fn(|r| vshlq_u32(v13.0[r], vdupq_n_s32(-(((v16 as u32) % 32) as i32))))), splat(1u32 as u32)), splat(0u32 as u32));
						v38 = and_r(v30, v37);
						v39 = any(&v38);
						if v39 {
							v42 = i641b7f3de9ab6951(Cx { fp: cx.fp.wrapping_add(11264), ..cx }, v38, a2, a3, splat(v16 as u32));
							v47 = i038f4699d7e7b64c(Cx { fp: cx.fp.wrapping_add(11264), ..cx }, v38, a0, add_r(a1, splat(4u32.wrapping_mul(8u32.wrapping_add(4u32.wrapping_mul(v16))) as u32)));
							v49 = bsl_r(v38, eq64(v42, v47), v17);
							v52 = v49;
							break 'b9;
						} else {
							v52 = v17;
							break 'b9;
						}
					}
					if v31 {
						v54 = v16.wrapping_add(1u32);
						(v15, v16, v17) = (v30, v54, v52);
						continue 'l1;
					} else {
						v20 = v52;
						break 'b6;
					}
				} else {
					v20 = v17;
					break 'b6;
				}
			} else {
				v20 = v17;
				break 'b6;
			}
		}
		return v20;
	}
}

/// `wave_gate_pick_items_inner`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i7656e58d1ceb2665(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<2>) {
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
	v51 = (cx.fp as u64).wrapping_add(7680);
	v52 = (cx.fp as u64).wrapping_add(13312);
	i0481b8215dde34d6(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v6, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v54 = (cx.fp as u64).wrapping_add(37376);
	core::ptr::copy((v54 as u64) as *const u8, (v52 as u64) as *mut u8, 176);
	core::ptr::copy((v52 as u64) as *const u8, (v51 as u64) as *mut u8, 176);
	v58 = cne_r(a27, splat(0u32 as u32));
	v59 = and_r(v6, v58);
	v60 = bic_r(v6, v59);
	v61 = any(&v60);
	if v61 {
		'b7: {
			if ((v44 == 0u32)) {
				v66 = (cx.fp as u64).wrapping_add(20480);
				core::ptr::copy((v51 as u64) as *const u8, (v66 as u64) as *mut u8, 176);
				v68 = ic6879dd2dc1c322f(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v60, v66);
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
								v142 = iaae04778c1f64080(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v111, v51, v138, a2.wrapping_add(((v81.wrapping_mul(v50) as u64))), a3, v88, v89);
								v145 = v142;
								break 'b25;
							} else {
								v145 = v43;
								break 'b25;
							}
						}
						v147 = (words2(bsl_r(v133, splat(0u32 as u32), splat(v145 as u32)))[first(&v60) & 7] as u32);
						i917b8eeae670424b(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v60, v88, a3, v147);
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
		i63f7d9c53b1abaac(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v60, a5, a3);
		return ;
	} else {
		return ;
	}
}

/// `merge_digests`'s chunk of every lane.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i766225a57676aa65(cx: Cx) {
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
		v2 = ((*cx.argv.add(0) as *const usize).read_unaligned() as u64);
		v3 = ((*cx.argv.add(1) as *const usize).read_unaligned() as u64);
		v4 = ((*cx.argv.add(2) as *const usize).read_unaligned() as u64);
		v5 = (*cx.argv.add(3) as u64);
		v6 = ((*cx.argv.add(4) as *const usize).read_unaligned() as u64);
		v7 = ((*cx.argv.add(5) as *const usize).read_unaligned() as u64);
		v8 = ((*cx.argv.add(6) as *const usize).read_unaligned() as u64);
		v9 = ((*cx.argv.add(7) as *const usize).read_unaligned() as u64);
		v10 = ((*cx.argv.add(8) as *const usize).read_unaligned() as u64);
		v11 = ((*cx.argv.add(9) as *const usize).read_unaligned() as u64);
		v12 = ((*cx.argv.add(10) as *const usize).read_unaligned() as u64);
		v13 = ((*cx.argv.add(11) as *const usize).read_unaligned() as u64);
		v14 = ((*cx.argv.add(12) as *const usize).read_unaligned() as u64);
		v15 = ((*cx.argv.add(13) as *const usize).read_unaligned() as u64);
		v16 = ((*cx.argv.add(14) as *const usize).read_unaligned() as u64);
		v17 = ((*cx.argv.add(15) as *const usize).read_unaligned() as u64);
		v18 = ((*cx.argv.add(16) as *const usize).read_unaligned() as u64);
		v19 = ((*cx.argv.add(17) as *const usize).read_unaligned() as u64);
		v20 = ((*cx.argv.add(18) as *const usize).read_unaligned() as u64);
		v21 = ((*cx.argv.add(19) as *const usize).read_unaligned() as u64);
		v22 = ((*cx.argv.add(20) as *const usize).read_unaligned() as u64);
		v23 = ((*cx.argv.add(21) as *const usize).read_unaligned() as u64);
		v24 = ((*cx.argv.add(22) as *const usize).read_unaligned() as u64);
		v25 = ((*cx.argv.add(23) as *const usize).read_unaligned() as u64);
		v26 = ((*cx.argv.add(24) as *const usize).read_unaligned() as u64);
		v27 = ((*cx.argv.add(25) as *const usize).read_unaligned() as u64);
		v28 = ((*cx.argv.add(26) as *const usize).read_unaligned() as u64);
		v29 = ((*cx.argv.add(27) as *const usize).read_unaligned() as u64);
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
	i5a8304ffa2c1c090(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v34, v35, v66, v67, v68);
	return;
}

/// `state_reading`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i76aa2c56875c416b(cx: Cx, k: R<2>, a0: R<4>, a1: R<2>, a2: u32, a3: R<4>) {
	let mut v1: R<2>;
	let mut v8: R<2>;
	let mut v12: bool;
	let mut v13: u32;
	let mut v15: R<4>;
	let mut v17: R<4>;
	let mut v20: R<2>;
	let mut v21: R<2>;
	let mut v22: R<2>;
	let mut v23: R<2>;
	let mut v24: R<2>;
	let mut v25: bool;
	let mut v28: R<2>;
	let mut v29: R<2>;
	let mut v30: bool;
	let mut v33: R<4>;
	let mut v34: R<4>;
	let mut v35: u64;
	let mut v37: R<2>;
	let mut v38: R<2>;
	let mut v39: bool;
	let mut v43: R<4>;
	let mut v47: R<4>;
	let mut v52: R<2>;
	let mut v54: R<2>;
	let mut v55: R<2>;
	let mut v56: R<2>;
	let mut v58: R<2>;
	let mut v59: R<2>;
	let mut v60: bool;
	let mut v62: R<4>;
	let mut v64: R<4>;
	let mut v65: R<4>;
	let mut v66: R<2>;
	let mut v67: R<2>;
	let mut v68: R<2>;
	let mut v69: bool;
	let mut v72: R<2>;
	let mut v76: R<4>;
	let mut v77: R<2>;
	let mut v78: R<2>;
	let mut v79: R<2>;
	let mut v80: R<2>;
	let mut v83: R<2>;
	let mut v73: R<2>;
	let mut v74: R<2>;
	let mut v85: R<2>;
	let mut v86: R<2>;
	let mut v87: bool;
	let mut v94: R<2>;
	v1 = k;
	v8 = R([vdupq_n_u32(0); 2]);
	v12 = false;
	v13 = 0u32;
	sta_u64(a3, v1, splat64(0u64 as u64));
	v15 = add64(a3, splat64(8u64 as u64));
	sta_u64(v15, v1, splat64(0u64 as u64));
	v17 = add64(a3, splat64(16u64 as u64));
	sta_u64(v17, v1, splat64(0u64 as u64));
	(v20, v21, v22, v23, v24) = (v1, a1, splat(v13 as u32), splat(if v12 { u32::MAX } else { 0 }), v8);
	'l1: loop {
		v25 = any(&v20);
		if v25 {
			v28 = cne_r(v21, splat(4294967295u32 as u32));
			v29 = and_r(v20, v28);
			v30 = any(&v29);
			if v30 {
				'b8: {
					v33 = fla((cx.fp as u64).wrapping_add(6656), 80);
					v34 = fla((cx.fp as u64).wrapping_add(9216), 80);
					v35 = (l64(a0)[first(&v29) & 7] as u64);
					v37 = eq64(a0, splat64(v35 as u64));
					v38 = bic_r(v29, v37);
					v39 = any(&v38);
					if v39 {
						i4645fe5f6341f6c1(Cx { fp: cx.fp.wrapping_add(12288), ..cx }, v29, a0, v21);
						v43 = fla((cx.fp as u64).wrapping_add(20992), 80);
						cpyb((cx.fp as u64).wrapping_add(9216), (cx.fp as u64).wrapping_add(20992), &v29, 80);
						break 'b8;
					} else {
						i4a076a391f9fa6f9(Cx { fp: cx.fp.wrapping_add(12288), ..cx }, v29, v35, v21);
						v47 = fla((cx.fp as u64).wrapping_add(20992), 80);
						cpyb((cx.fp as u64).wrapping_add(9216), (cx.fp as u64).wrapping_add(20992), &v29, 80);
						break 'b8;
					}
				}
				'b13: {
					cpyb((cx.fp as u64).wrapping_add(6656), (cx.fp as u64).wrapping_add(9216), &v29, 80);
					v52 = ld_u32(((cx.fp as u64).wrapping_add(9216).wrapping_add(52u64)) as *const u8, iota(0), 80);
					v54 = cne_r(ld_u8(((cx.fp as u64).wrapping_add(9216).wrapping_add(64u64)) as *const u8, iota(0), 80), R([vdupq_n_u32(0); 2]));
					v55 = bsl_r(v29, v52, v22);
					v56 = bsl_r(v29, v54, v23);
					v58 = ceq_r(v56, R([vdupq_n_u32(0); 2]));
					v59 = and_r(v29, v58);
					v60 = any(&v59);
					if v60 {
						'b14: {
							v62 = fla((cx.fp as u64).wrapping_add(12288), 80);
							cpyb((cx.fp as u64).wrapping_add(12288), (cx.fp as u64).wrapping_add(6656), &v59, 80);
							v64 = fla((cx.fp as u64).wrapping_add(15360), 4);
							v65 = fla((cx.fp as u64).wrapping_add(15616), 4);
							v66 = ib0c207b94eba8ff3(Cx { fp: cx.fp.wrapping_add(16384), ..cx }, v59, v62, a2, v64, v65);
							v67 = v66;
							v68 = and_r(v59, v67);
							v69 = any(&v68);
							if v69 {
								v76 = ld_u64(((cx.fp as u64).wrapping_add(12288)) as *const u8, iota(0), 80);
								v77 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((cx.fp as u64).wrapping_add(15360)) as *const u32).add(4 * r))));
								v78 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((cx.fp as u64).wrapping_add(15616)) as *const u32).add(4 * r))));
								v79 = ia6ec1781cffe996b(Cx { fp: cx.fp.wrapping_add(16384), ..cx }, v68, v76, v77, v78, a3);
								v80 = bsl_r(v68, v79, v66);
								v83 = v80;
								break 'b14;
							} else {
								v83 = v66;
								break 'b14;
							}
						}
						'b17: {
							v85 = ceq_r(v83, R([vdupq_n_u32(0); 2]));
							v86 = and_r(v59, v85);
							v87 = any(&v86);
							if v87 {
								sta_u64(a3, v86, splat64(0u64 as u64));
								sta_u64(v15, v86, splat64(0u64 as u64));
								sta_u64(v17, v86, splat64(0u64 as u64));
								break 'b17;
							} else {
								break 'b17;
							}
						}
						v94 = orr_r(v24, v59);
						v72 = v94;
						break 'b13;
					} else {
						v72 = v24;
						break 'b13;
					}
				}
				v73 = bic_r(v29, v72);
				v74 = bsl_r(v73, v55, v21);
				(v20, v21, v22, v23, v24) = (v73, v74, v55, v56, v72);
				continue 'l1;
			} else {
				return ;
			}
		} else {
			return ;
		}
	}
}

/// `merge_segments_items`'s chunk of every lane.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i76d4b1dc63689a8b(cx: Cx) {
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
		v2 = ((*cx.argv.add(0) as *const usize).read_unaligned() as u64);
		v3 = ((*cx.argv.add(1) as *const usize).read_unaligned() as u64);
		v4 = ((*cx.argv.add(2) as *const usize).read_unaligned() as u64);
		v5 = (*cx.argv.add(3) as u64);
		v6 = ((*cx.argv.add(4) as *const usize).read_unaligned() as u64);
		v7 = ((*cx.argv.add(5) as *const usize).read_unaligned() as u64);
		v8 = ((*cx.argv.add(6) as *const usize).read_unaligned() as u64);
		v9 = ((*cx.argv.add(7) as *const usize).read_unaligned() as u64);
		v10 = ((*cx.argv.add(8) as *const usize).read_unaligned() as u64);
		v11 = ((*cx.argv.add(9) as *const usize).read_unaligned() as u64);
		v12 = ((*cx.argv.add(10) as *const usize).read_unaligned() as u64);
		v13 = ((*cx.argv.add(11) as *const usize).read_unaligned() as u64);
		v14 = ((*cx.argv.add(12) as *const usize).read_unaligned() as u64);
		v15 = ((*cx.argv.add(13) as *const usize).read_unaligned() as u64);
		v16 = ((*cx.argv.add(14) as *const usize).read_unaligned() as u64);
		v17 = ((*cx.argv.add(15) as *const usize).read_unaligned() as u64);
		v18 = ((*cx.argv.add(16) as *const usize).read_unaligned() as u64);
		v19 = ((*cx.argv.add(17) as *const usize).read_unaligned() as u64);
		v20 = ((*cx.argv.add(18) as *const usize).read_unaligned() as u64);
		v21 = ((*cx.argv.add(19) as *const usize).read_unaligned() as u64);
		v22 = ((*cx.argv.add(20) as *const usize).read_unaligned() as u64);
		v23 = ((*cx.argv.add(21) as *const usize).read_unaligned() as u64);
		v24 = ((*cx.argv.add(22) as *const usize).read_unaligned() as u64);
		v25 = ((*cx.argv.add(23) as *const usize).read_unaligned() as u64);
		v26 = ((*cx.argv.add(24) as *const usize).read_unaligned() as u64);
		v27 = ((*cx.argv.add(25) as *const usize).read_unaligned() as u64);
		v28 = ((*cx.argv.add(26) as *const usize).read_unaligned() as u64);
		v29 = ((*cx.argv.add(27) as *const usize).read_unaligned() as u64);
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
	i330d1b2016744be2(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64);
	return;
}

/// `clif_col_at`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i76f7d17ef318463d(cx: Cx, k: R<2>, a0: u64, a1: u32, a2: u32, a3: u32) -> u32 {
	let mut v3: R<2>;
	let mut v18: u32;
	let mut v19: u64;
	let mut v21: u64;
	let mut v24: u64;
	let mut v26: u32;
	let mut v32: u64;
	let mut v33: u32;
	let mut v35: u32;
	let mut v36: u32;
	let mut v39: u32;
	let mut v41: u32;
	let mut v45: u32;
	let mut v48: u32;
	let mut v50: u32;
	let mut v52: u32;
	let mut v58: u32;
	let mut v59: u32;
	'b3: {
		v3 = k;
		v18 = (((a0.wrapping_add(((a1 as u64))) as u64)) as *const u32).read_unaligned();
		v19 = (a3 as u64);
		v21 = (((a2 & 63u32)) as u64);
		v24 = (v19.wrapping_shr(v21 as u32).wrapping_add(1u64).leading_zeros() as u64);
		v26 = 63u32.wrapping_sub(((v24 as u32)));
		v32 = v19.wrapping_sub(1u64.wrapping_shl(((((v26 & 63u32)) as u64)) as u32).wrapping_add(18446744073709551615u64).wrapping_shl(v21 as u32));
		v33 = a2.wrapping_add(v26);
		v35 = v33.wrapping_add(((18446744073709551614u64 as u32)));
		v36 = (v35 & 63u32);
		v39 = (v32.wrapping_shr(((v36 as u64)) as u32) as u32);
		v41 = v26.wrapping_shl(2u32 as u32).wrapping_add(v39);
		if ((v36 < 32u32)) {
			v45 = 1u32.wrapping_shl(((v35 & 31u32)) as u32);
			v48 = v45;
			break 'b3;
		} else {
			v48 = 0u32;
			break 'b3;
		}
	}
	v50 = v48.wrapping_add(((18446744073709551615u64 as u32)));
	v52 = (((v32 as u32)) & v50);
	v58 = (((a0.wrapping_add(((a1.wrapping_add(v41.wrapping_shl(3u32 as u32)).wrapping_add(8u32) as u64))) as u64)) as *const u32).read_unaligned();
	v59 = a1.wrapping_add(v58);
	return v59.wrapping_add(v52.wrapping_mul(v18));
}

/// `clif_f16_start_stated`, called.
#[inline(never)]
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i772d453434a18546(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u32) -> u32 {
	let mut v8: R<2>;
	let mut v27: u32;
	let mut v28: u64;
	let mut v29: u32;
	let mut v30: u32;
	let mut v33: u32;
	let mut v44: u32;
	let mut v39: u32;
	let mut v47: u32;
	let mut v49: u64;
	let mut v50: u64;
	let mut v54: u64;
	let mut v56: u64;
	let mut v57: u64;
	let mut v58: u64;
	let mut v71: u64;
	let mut v74: u64;
	let mut v75: u64;
	let mut v78: u64;
	let mut v79: u64;
	let mut v83: u32;
	let mut v68: u32;
	let mut v86: u32;
	let mut v87: u64;
	let mut v92: u64;
	let mut v88: u64;
	let mut v89: u64;
	let mut v90: bool;
	let mut v93: u32;
	let mut v97: u32;
	'b3: {
		v8 = k;
		v27 = a3.wrapping_shr(3u32 as u32);
		v28 = ia0bb85e1eee56480(Cx { fp: cx.fp.wrapping_add(3584), ..cx }, v8, a0, a1, a2, v27);
		v29 = v27.wrapping_mul(8u32);
		v30 = a3.wrapping_sub(v29);
		if ((v30 == 0u32)) {
			v33 = (v28 as u32);
			v44 = v33;
			break 'b3;
		} else {
			'b8: {
				v39 = (((a1.wrapping_add((((16u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
				if ((((v39.wrapping_shr(4u32 as u32) & 15u32)) == 1u32)) {
					v47 = ie3331b49fb76389c(Cx { fp: cx.fp.wrapping_add(3584), ..cx }, v8, a0, a1, a2, 2u32, v29.wrapping_shr(10u32 as u32));
					v49 = i185960f8fc1070ab(Cx { fp: cx.fp.wrapping_add(5632), ..cx }, v8, a0, v47, ((v29 & 1023u32)), 8u32);
					v50 = (!0u64);
					v54 = v50.wrapping_shr(((7u32.wrapping_sub(v30).wrapping_mul(8u32) as u64)) as u32);
					v56 = (v54 & ((!255u64)));
					v57 = (v49 & v56);
					v58 = (!v57);
					if ((((((((!(((((v58 & 9187201950435737471u64)).wrapping_add(9187201950435737471u64)) | v58)))) & 9259542123273814144u64)) & v56)) == 0u64)) {
						v71 = (v57 & 71777214294589695u64);
						v74 = v71.wrapping_add(((v57.wrapping_shr(8u64 as u32) & 71777214294589695u64)));
						v75 = (v74 & 281470681808895u64);
						v78 = v75.wrapping_add(((v74.wrapping_shr(16u64 as u32) & 281470681808895u64)));
						v79 = (v78 & 4294967295u64);
						v83 = (v28.wrapping_add(v79.wrapping_add(v78.wrapping_shr(32u64 as u32))) as u32);
						v44 = v83;
						break 'b3;
					} else {
						break 'b8;
					}
				} else {
					break 'b8;
				}
			}
			'b12: {
				v68 = v29.wrapping_add(1u32);
				if ((v68 <= a3)) {
					(v86, v87) = (v68, v28);
					'l11: loop {
						v88 = id7ff708704c521b1(Cx { fp: cx.fp.wrapping_add(3584), ..cx }, v8, a0, a1, a2, 1u32, v86);
						v89 = v87.wrapping_add(v88);
						v90 = any(&v8);
						if v90 {
							v97 = v86.wrapping_add(1u32);
							if v90 {
								if ((v97 <= a3)) {
									(v86, v87) = (v97, v89);
									continue 'l11;
								} else {
									v92 = v89;
									break 'b12;
								}
							} else {
								v92 = v89;
								break 'b12;
							}
						} else {
							v92 = v89;
							break 'b12;
						}
					}
				} else {
					v92 = v28;
					break 'b12;
				}
			}
			v93 = (v92 as u32);
			v44 = v93;
			break 'b3;
		}
	}
	return v44;
}

/// `state_get`, called.
#[inline(never)]
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i777fb320f0df40d2(cx: Cx, k: R<2>, a0: u64, a1: R<2>, a2: R<2>, a3: u32) -> R<4> {
	let mut v0: R<2>;
	let mut v5: R<2>;
	let mut v6: R<4>;
	let mut v8: R<4>;
	let mut v10: R<4>;
	v0 = k;
	v5 = i97b1f2ec80379b3b(Cx { fp: cx.fp.wrapping_add(9728), ..cx }, v0, a0, a1, a2);
	v6 = fla((cx.fp as u64).wrapping_add(6400), 80);
	i4a076a391f9fa6f9(Cx { fp: cx.fp.wrapping_add(9728), ..cx }, v0, a0, v5);
	v8 = fla((cx.fp as u64).wrapping_add(18432), 80);
	cpyb((cx.fp as u64).wrapping_add(6400), (cx.fp as u64).wrapping_add(18432), &v0, 80);
	v10 = i6be8f2d22acb69a0(Cx { fp: cx.fp.wrapping_add(9728), ..cx }, v0, v6, a2, splat(a3 as u32));
	return v10;
}

/// `clif_t_ld`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i7810da58c679e4dd(cx: Cx, k: R<2>, a0: u64, a1: R<2>, a2: R<2>, a3: u32) -> R<4> {
	let mut v2: R<2>;
	let mut v9: R<4>;
	let mut v12: R<4>;
	let mut v19: R<4>;
	let mut v16: u32;
	let mut v21: u64;
	let mut v27: u64;
	let mut v25: u64;
	let mut v28: R<4>;
	'b3: {
		v2 = k;
		v9 = cat_w(a1, R([vdupq_n_u32(0); 2]));
		v12 = ife290dc6785afce4(Cx { fp: cx.fp.wrapping_add(2048), ..cx }, v2, a0, add64(v9, cat_w(a2, R([vdupq_n_u32(0); 2]))), a3);
		if ((a3 >= 8u32)) {
			v19 = v12;
			break 'b3;
		} else {
			'b6: {
				v16 = 8u32.wrapping_mul(a3);
				if ((v16 >= 64u32)) {
					v21 = (!0u64);
					v27 = v21;
					break 'b6;
				} else {
					v25 = 1u64.wrapping_shl(((v16 as u64)) as u32).wrapping_sub(1u64);
					v27 = v25;
					break 'b6;
				}
			}
			v28 = and_r(v12, splat64(v27 as u64));
			v19 = v28;
			break 'b3;
		}
	}
	return v19;
}

/// `clif_tape_end`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i783c9e6182a2a272(cx: Cx, k: R<2>, a0: R<4>, a1: R<4>, a2: R<4>, a3: R<2>) -> R<2> {
	let mut v0: R<2>;
	let mut v5: R<2>;
	let mut v10: u32;
	let mut v11: u64;
	let mut v13: R<2>;
	let mut v14: R<2>;
	let mut v15: u64;
	let mut v17: R<2>;
	let mut v18: R<2>;
	let mut v19: R<2>;
	let mut v20: u64;
	let mut v22: R<2>;
	let mut v23: R<2>;
	let mut v24: R<2>;
	let mut v25: bool;
	let mut v31: R<2>;
	let mut v33: R<2>;
	let mut v34: R<2>;
	let mut v35: bool;
	let mut v37: R<2>;
	let mut v39: R<2>;
	let mut v41: R<2>;
	let mut v44: R<2>;
	let mut v45: R<2>;
	let mut v46: R<2>;
	let mut v47: bool;
	let mut v49: R<2>;
	let mut v50: R<2>;
	'b5: {
		v0 = k;
		v5 = R([vdupq_n_u32(0); 2]);
		v10 = 0u32;
		v11 = (l64(a0)[first(&v0) & 7] as u64);
		v13 = eq64(a0, splat64(v11 as u64));
		v14 = bic_r(v0, v13);
		v15 = (l64(a1)[first(&v0) & 7] as u64);
		v17 = eq64(a1, splat64(v15 as u64));
		v18 = bic_r(v0, v17);
		v19 = orr_r(v14, v18);
		v20 = (l64(a2)[first(&v0) & 7] as u64);
		v22 = eq64(a2, splat64(v20 as u64));
		v23 = bic_r(v0, v22);
		v24 = orr_r(v19, v23);
		v25 = any(&v24);
		if v25 {
			'b6: {
				v31 = lda_u32(add64(a1, splat64((((12u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64)) as u64)), v0);
				v33 = ceq_r(v31, splat(17u32 as u32));
				v34 = and_r(v0, v33);
				v35 = any(&v34);
				if v35 {
					v41 = i7cc1c8d8e76c6991(Cx { fp: cx.fp.wrapping_add(1536), ..cx }, v34, a0, a1, a2, a3);
					(v44, v45) = (v34, v41);
					break 'b6;
				} else {
					(v44, v45) = (v5, splat(v10 as u32));
					break 'b6;
				}
			}
			v46 = bic_r(v0, v44);
			v47 = any(&v46);
			if v47 {
				v49 = i1a59f9efe00a6f75(Cx { fp: cx.fp.wrapping_add(1536), ..cx }, v46, a0, a1, a2, a3);
				v50 = bsl_r(v46, v49, v45);
				v39 = v50;
				break 'b5;
			} else {
				v39 = v45;
				break 'b5;
			}
		} else {
			v37 = ibab55ca5b5d3b5fc(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v0, v11, v15, v20, a3);
			v39 = v37;
			break 'b5;
		}
	}
	return v39;
}

/// `wv_terms_from`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i7879674360f84e1f(cx: Cx, k: R<2>, a0: u64, a1: u64) -> u32 {
	let mut v5: R<2>;
	let mut v15: u32;
	let mut v16: bool;
	let mut v18: u32;
	let mut v19: bool;
	let mut v21: u32;
	let mut v24: u32;
	let mut v34: u32;
	let mut v37: u32;
	let mut v38: u32;
	let mut v42: u32;
	let mut v47: bool;
	let mut v48: bool;
	let mut v50: u32;
	let mut v27: u32;
	let mut v28: bool;
	let mut v60: bool;
	let mut v63: u32;
	let mut v66: u32;
	v5 = k;
	v15 = (((a1.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
	v16 = (v15 == 1u32);
	(v18, v19) = (0u32, true);
	'l1: loop {
		'b4: {
			v21 = 384u32.wrapping_add(8u32.wrapping_mul(v18));
			v24 = (((a1.wrapping_add(((v21 as u64))) as u64)) as *const u32).read_unaligned();
			if v16 {
				v34 = (((a1.wrapping_add(((448u32.wrapping_add(4u32.wrapping_mul(v18)) as u64))) as u64)) as *const u32).read_unaligned();
				v37 = v34;
				break 'b4;
			} else {
				v37 = 0u32;
				break 'b4;
			}
		}
		'b7: {
			v38 = v24.wrapping_add(v37);
			v42 = (((a1.wrapping_add(((v21.wrapping_add(4u32) as u64))) as u64)) as *const u32).read_unaligned();
			if ((v38 < v42)) {
				v47 = false;
				break 'b7;
			} else {
				v47 = v19;
				break 'b7;
			}
		}
		'b12: {
			v48 = any(&v5);
			if v48 {
				v50 = v18.wrapping_add(1u32);
				if v48 {
					if ((v50 < 8u32)) {
						(v18, v19) = (v50, v47);
						continue 'l1;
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
		'b17: {
			v27 = (((a1.wrapping_add(352u64) as u64)) as *const u32).read_unaligned();
			v28 = (v27 == 1u32);
			if v28 {
				v60 = v28;
				break 'b17;
			} else {
				v60 = v47;
				break 'b17;
			}
		}
		'b20: {
			if v60 {
				v63 = (((a0.wrapping_add(536u64) as u64)) as *const u32).read_unaligned();
				v66 = v63;
				break 'b20;
			} else {
				v66 = 0u32;
				break 'b20;
			}
		}
		return v66;
	}
}

