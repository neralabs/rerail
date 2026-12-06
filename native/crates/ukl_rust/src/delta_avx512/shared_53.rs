//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use rerail_ukl_lanes::x86::avx512::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::x86::avx512_w16::*;
use super::shared::*;

/// `ch_lower`, called.
#[inline(never)]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ib3cd8f75a6db8f71(cx: Cx, k: R<1>, a0: R<2>, a1: R<2>, a2: R<1>, a3: R<1>, a4: R<1>, a5: R<2>, a6: R<1>, a7: R<1>, a8: bool) -> R<1> {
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
	let mut v1377: R<1>;
	let mut v1378: bool;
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
	let mut v1428: R<1>;
	let mut v1430: R<1>;
	let mut v1431: R<1>;
	let mut v1434: R<1>;
	let mut v1435: R<1>;
	let mut v480: bool;
	let mut v483: R<1>;
	let mut v1436: R<1>;
	let mut v1437: bool;
	let mut v505: R<1>;
	let mut v503: R<1>;
	let mut v487: R<2>;
	let mut v488: R<1>;
	let mut v491: R<1>;
	let mut v492: R<1>;
	let mut v493: R<1>;
	let mut v498: R<1>;
	let mut v499: bool;
	let mut v1482: R<1>;
	let mut v1483: u32;
	let mut v1484: R<1>;
	let mut v1485: R<1>;
	let mut v1486: R<1>;
	let mut v506: R<1>;
	let mut v508: R<1>;
	let mut v509: u32;
	let mut v510: R<1>;
	let mut v511: R<1>;
	let mut v735: R<1>;
	let mut v736: R<1>;
	let mut v739: R<1>;
	let mut v1487: bool;
	let mut v512: bool;
	let mut v740: R<2>;
	let mut v741: R<2>;
	let mut v742: R<1>;
	let mut v743: R<2>;
	let mut v745: R<1>;
	let mut v746: R<2>;
	let mut v747: R<1>;
	let mut v748: R<2>;
	let mut v749: R<1>;
	let mut v750: R<2>;
	let mut v751: R<2>;
	let mut v752: R<1>;
	let mut v754: R<1>;
	let mut v755: R<1>;
	let mut v756: bool;
	let mut v1496: R<1>;
	let mut v1497: R<1>;
	let mut v1498: bool;
	let mut v1489: R<1>;
	let mut v1490: R<1>;
	let mut v1491: R<1>;
	let mut v518: R<1>;
	let mut v522: R<1>;
	let mut v523: R<1>;
	let mut v524: bool;
	let mut v514: R<1>;
	let mut v758: R<2>;
	let mut v760: R<1>;
	let mut v762: R<1>;
	let mut v763: R<1>;
	let mut v764: R<1>;
	let mut v765: R<1>;
	let mut v766: R<1>;
	let mut v767: R<1>;
	let mut v768: R<1>;
	let mut v771: R<1>;
	let mut v772: R<1>;
	let mut v773: R<1>;
	let mut v774: R<1>;
	let mut v1502: R<1>;
	let mut v1504: R<1>;
	let mut v1505: R<1>;
	let mut v1506: R<1>;
	let mut v1507: R<1>;
	let mut v1508: R<1>;
	let mut v1509: bool;
	let mut v1492: R<1>;
	let mut v1493: bool;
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
	let mut v775: R<1>;
	let mut v776: R<1>;
	let mut v777: bool;
	let mut v1512: R<2>;
	let mut v1513: R<2>;
	let mut v1514: R<1>;
	let mut v1515: R<1>;
	let mut v1517: R<1>;
	let mut v1519: R<1>;
	let mut v1520: R<1>;
	let mut v1521: R<1>;
	let mut v1522: bool;
	let mut v1525: R<1>;
	let mut v1526: R<1>;
	let mut v1527: R<1>;
	let mut v1610: R<1>;
	let mut v1612: R<1>;
	let mut v536: R<1>;
	let mut v537: R<1>;
	let mut v538: R<1>;
	let mut v543: R<1>;
	let mut v544: bool;
	let mut v547: R<1>;
	let mut v596: bool;
	let mut v781: R<1>;
	let mut v782: R<1>;
	let mut v783: R<1>;
	let mut v784: R<1>;
	let mut v785: R<1>;
	let mut v786: R<1>;
	let mut v1531: R<2>;
	let mut v1532: R<1>;
	let mut v1534: R<1>;
	let mut v1535: R<1>;
	let mut v1536: R<1>;
	let mut v1537: R<1>;
	let mut v1538: R<1>;
	let mut v1539: R<1>;
	let mut v1545: R<1>;
	let mut v1546: R<1>;
	let mut v1549: R<1>;
	let mut v1550: R<1>;
	let mut v1551: R<1>;
	let mut v1552: R<1>;
	let mut v1528: R<1>;
	let mut v1529: bool;
	let mut v550: R<1>;
	let mut v551: R<1>;
	let mut v548: bool;
	let mut v607: R<1>;
	let mut v610: R<1>;
	let mut v611: R<1>;
	let mut v612: bool;
	let mut v598: R<1>;
	let mut v791: R<1>;
	let mut v794: R<1>;
	let mut v787: R<1>;
	let mut v788: bool;
	let mut v1554: R<1>;
	let mut v1555: R<1>;
	let mut v1556: R<1>;
	let mut v1557: R<1>;
	let mut v1558: R<1>;
	let mut v1560: R<1>;
	let mut v1561: R<1>;
	let mut v1562: R<1>;
	let mut v1563: R<1>;
	let mut v1564: R<1>;
	let mut v1565: bool;
	let mut v1601: u32;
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
	let mut v795: R<1>;
	let mut v796: R<1>;
	let mut v798: R<1>;
	let mut v799: R<1>;
	let mut v800: R<1>;
	let mut v801: R<1>;
	let mut v803: R<1>;
	let mut v804: R<1>;
	let mut v807: R<1>;
	let mut v809: R<1>;
	let mut v810: u32;
	let mut v811: R<1>;
	let mut v812: R<1>;
	let mut v813: R<1>;
	let mut v814: R<1>;
	let mut v815: R<1>;
	let mut v1374: u32;
	let mut v1569: R<1>;
	let mut v1585: R<2>;
	let mut v1586: R<2>;
	let mut v1593: R<2>;
	let mut v1594: R<2>;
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
	let mut v629: R<2>;
	let mut v630: R<1>;
	let mut v631: R<1>;
	let mut v634: R<1>;
	let mut v635: R<1>;
	let mut v636: R<1>;
	let mut v641: R<1>;
	let mut v642: bool;
	let mut v816: bool;
	let mut v577: R<1>;
	let mut v579: R<1>;
	let mut v580: R<1>;
	let mut v583: R<1>;
	let mut v645: R<1>;
	let mut v646: R<1>;
	let mut v649: R<1>;
	let mut v827: R<1>;
	let mut v828: R<1>;
	let mut v829: bool;
	let mut v818: R<1>;
	let mut v819: R<1>;
	let mut v820: R<1>;
	let mut v821: R<1>;
	let mut v822: R<1>;
	let mut v584: R<1>;
	let mut v585: R<1>;
	let mut v586: R<1>;
	let mut v587: R<1>;
	let mut v588: bool;
	let mut v650: R<2>;
	let mut v651: R<1>;
	let mut v653: R<1>;
	let mut v656: R<1>;
	let mut v657: R<1>;
	let mut v658: bool;
	let mut v832: R<2>;
	let mut v834: R<1>;
	let mut v836: R<1>;
	let mut v837: R<1>;
	let mut v838: R<1>;
	let mut v839: R<1>;
	let mut v840: R<1>;
	let mut v841: bool;
	let mut v823: R<1>;
	let mut v824: bool;
	let mut v590: u32;
	let mut v660: R<1>;
	let mut v663: R<1>;
	let mut v664: u32;
	let mut v665: R<1>;
	let mut v844: R<2>;
	let mut v845: R<2>;
	let mut v846: R<1>;
	let mut v848: R<1>;
	let mut v849: R<1>;
	let mut v850: R<1>;
	let mut v851: R<1>;
	let mut v852: R<1>;
	let mut v853: bool;
	let mut v856: R<1>;
	let mut v857: R<1>;
	let mut v858: R<1>;
	let mut v859: R<1>;
	let mut v887: R<1>;
	let mut v888: R<1>;
	let mut v889: bool;
	let mut v666: bool;
	let mut v863: R<1>;
	let mut v864: R<1>;
	let mut v865: R<1>;
	let mut v866: bool;
	let mut v860: R<1>;
	let mut v861: bool;
	let mut v892: R<1>;
	let mut v893: R<1>;
	let mut v896: R<1>;
	let mut v668: bool;
	let mut v869: R<2>;
	let mut v870: R<1>;
	let mut v872: R<1>;
	let mut v875: R<1>;
	let mut v884: u32;
	let mut v897: R<1>;
	let mut v898: bool;
	let mut v672: R<1>;
	let mut v675: R<1>;
	let mut v876: R<1>;
	let mut v877: R<1>;
	let mut v878: R<1>;
	let mut v880: R<1>;
	let mut v881: R<1>;
	let mut v882: R<1>;
	let mut v907: R<1>;
	let mut v908: u32;
	let mut v909: R<1>;
	let mut v902: R<1>;
	let mut v903: R<1>;
	let mut v904: R<1>;
	let mut v905: R<1>;
	let mut v676: R<1>;
	let mut v677: R<1>;
	let mut v678: bool;
	let mut v910: bool;
	let mut v683: R<1>;
	let mut v684: R<1>;
	let mut v685: R<1>;
	let mut v686: R<1>;
	let mut v687: R<1>;
	let mut v688: R<1>;
	let mut v689: bool;
	let mut v931: bool;
	let mut v912: R<1>;
	let mut v973: R<1>;
	let mut v974: R<1>;
	let mut v975: R<1>;
	let mut v978: R<1>;
	let mut v979: R<1>;
	let mut v980: R<1>;
	let mut v981: R<1>;
	let mut v982: R<1>;
	let mut v983: R<1>;
	let mut v984: R<1>;
	let mut v986: R<1>;
	let mut v988: R<1>;
	let mut v989: R<1>;
	let mut v991: R<1>;
	let mut v992: R<1>;
	let mut v993: bool;
	let mut v996: R<1>;
	let mut v997: R<1>;
	let mut v998: R<1>;
	let mut v999: R<1>;
	let mut v1000: R<1>;
	let mut v692: R<1>;
	let mut v695: R<1>;
	let mut v696: R<1>;
	let mut v697: R<1>;
	let mut v702: R<1>;
	let mut v703: bool;
	let mut v706: R<2>;
	let mut v935: R<1>;
	let mut v938: R<1>;
	let mut v913: R<1>;
	let mut v915: R<1>;
	let mut v916: R<1>;
	let mut v917: R<1>;
	let mut v918: R<1>;
	let mut v919: R<1>;
	let mut v920: R<1>;
	let mut v922: R<1>;
	let mut v923: R<1>;
	let mut v924: R<1>;
	let mut v925: R<1>;
	let mut v926: R<1>;
	let mut v927: R<1>;
	let mut v928: R<1>;
	let mut v929: R<1>;
	let mut v1005: R<1>;
	let mut v1008: R<1>;
	let mut v1009: R<1>;
	let mut v1010: R<1>;
	let mut v1011: bool;
	let mut v1001: R<1>;
	let mut v1002: R<1>;
	let mut v1003: bool;
	let mut v725: R<1>;
	let mut v726: R<1>;
	let mut v729: R<1>;
	let mut v707: R<2>;
	let mut v712: R<1>;
	let mut v714: R<1>;
	let mut v716: R<1>;
	let mut v719: R<1>;
	let mut v720: R<1>;
	let mut v721: R<1>;
	let mut v722: R<1>;
	let mut v723: bool;
	let mut v939: R<1>;
	let mut v940: R<1>;
	let mut v941: bool;
	let mut v1014: R<1>;
	let mut v1015: R<1>;
	let mut v1016: bool;
	let mut v1019: R<1>;
	let mut v1049: R<1>;
	let mut v1052: R<1>;
	let mut v1053: R<1>;
	let mut v1054: bool;
	let mut v730: R<2>;
	let mut v732: u32;
	let mut v947: R<2>;
	let mut v948: R<1>;
	let mut v950: R<1>;
	let mut v951: R<1>;
	let mut v952: R<1>;
	let mut v953: bool;
	let mut v1033: R<1>;
	let mut v1034: R<1>;
	let mut v1035: R<1>;
	let mut v1036: bool;
	let mut v1039: R<1>;
	let mut v1022: R<1>;
	let mut v1023: R<1>;
	let mut v1024: R<1>;
	let mut v1025: R<1>;
	let mut v1028: R<1>;
	let mut v1029: R<1>;
	let mut v1031: R<1>;
	let mut v1058: R<1>;
	let mut v1059: R<1>;
	let mut v1060: bool;
	let mut v1063: R<1>;
	let mut v1064: R<1>;
	let mut v956: R<1>;
	let mut v959: R<1>;
	let mut v962: R<1>;
	let mut v1042: R<1>;
	let mut v1043: R<1>;
	let mut v1046: R<1>;
	let mut v1040: R<1>;
	let mut v1116: R<1>;
	let mut v1117: R<1>;
	let mut v1119: R<1>;
	let mut v1120: R<1>;
	let mut v1122: R<1>;
	let mut v1123: R<1>;
	let mut v1127: R<1>;
	let mut v1130: R<1>;
	let mut v1074: R<2>;
	let mut v1087: R<2>;
	let mut v1089: R<1>;
	let mut v1097: R<2>;
	let mut v1098: R<2>;
	let mut v1105: R<2>;
	let mut v1229: R<1>;
	let mut v1230: u32;
	let mut v1231: R<1>;
	let mut v963: R<1>;
	let mut v964: R<1>;
	let mut v965: R<1>;
	let mut v966: R<1>;
	let mut v967: bool;
	let mut v1047: R<1>;
	let mut v1132: R<1>;
	let mut v1133: R<1>;
	let mut v1134: bool;
	let mut v1232: bool;
	let mut v969: u32;
	let mut v1136: R<2>;
	let mut v1138: R<1>;
	let mut v1139: R<1>;
	let mut v1140: R<1>;
	let mut v1141: R<1>;
	let mut v1142: bool;
	let mut v1145: R<1>;
	let mut v1251: R<1>;
	let mut v1252: R<1>;
	let mut v1253: bool;
	let mut v1234: R<1>;
	let mut v1152: R<2>;
	let mut v1153: R<2>;
	let mut v1154: R<1>;
	let mut v1156: R<1>;
	let mut v1159: R<1>;
	let mut v1147: R<1>;
	let mut v1148: R<1>;
	let mut v1149: R<1>;
	let mut v1150: bool;
	let mut v1256: R<2>;
	let mut v1258: R<1>;
	let mut v1259: R<2>;
	let mut v1260: R<2>;
	let mut v1261: R<1>;
	let mut v1262: R<1>;
	let mut v1264: R<1>;
	let mut v1268: R<2>;
	let mut v1271: R<1>;
	let mut v1272: R<1>;
	let mut v1273: bool;
	let mut v1244: R<1>;
	let mut v1246: R<1>;
	let mut v1247: R<1>;
	let mut v1248: R<1>;
	let mut v1160: R<1>;
	let mut v1161: R<1>;
	let mut v1162: bool;
	let mut v1211: R<1>;
	let mut v1214: R<1>;
	let mut v1276: R<2>;
	let mut v1277: R<1>;
	let mut v1278: R<1>;
	let mut v1281: R<1>;
	let mut v1282: R<1>;
	let mut v1283: R<1>;
	let mut v1284: R<1>;
	let mut v1289: R<2>;
	let mut v1290: R<1>;
	let mut v1291: R<1>;
	let mut v1292: bool;
	let mut v1295: R<1>;
	let mut v1296: R<1>;
	let mut v1164: R<2>;
	let mut v1165: R<2>;
	let mut v1166: R<1>;
	let mut v1168: R<1>;
	let mut v1169: R<1>;
	let mut v1170: bool;
	let mut v1219: R<1>;
	let mut v1220: R<1>;
	let mut v1221: R<1>;
	let mut v1222: R<1>;
	let mut v1223: R<1>;
	let mut v1224: R<1>;
	let mut v1225: R<1>;
	let mut v1335: R<1>;
	let mut v1336: R<1>;
	let mut v1337: R<1>;
	let mut v1338: R<1>;
	let mut v1339: R<1>;
	let mut v1340: R<1>;
	let mut v1341: bool;
	let mut v1297: R<1>;
	let mut v1299: R<1>;
	let mut v1302: R<1>;
	let mut v1303: R<1>;
	let mut v1306: R<1>;
	let mut v1318: R<2>;
	let mut v1319: R<2>;
	let mut v1326: R<2>;
	let mut v1327: R<2>;
	let mut v1332: R<1>;
	let mut v1333: bool;
	let mut v1178: R<1>;
	let mut v1180: R<1>;
	let mut v1181: R<1>;
	let mut v1182: R<1>;
	let mut v1183: R<1>;
	let mut v1184: bool;
	let mut v1345: R<1>;
	let mut v1348: R<1>;
	let mut v1349: R<1>;
	let mut v1350: R<1>;
	let mut v1351: bool;
	let mut v1371: u32;
	let mut v1188: R<1>;
	let mut v1190: R<1>;
	let mut v1191: R<1>;
	let mut v1193: R<1>;
	let mut v1194: R<1>;
	let mut v1196: R<1>;
	let mut v1197: R<1>;
	let mut v1202: R<1>;
	let mut v1205: R<1>;
	let mut v1354: R<1>;
	let mut v1357: R<1>;
	let mut v1206: R<1>;
	let mut v1207: R<1>;
	let mut v1208: R<1>;
	let mut v1358: bool;
	let mut v1361: R<1>;
	let mut v1362: R<1>;
	let mut v1365: R<1>;
	let mut v1368: R<1>;
	'b5: {
		v24 = k;
		v34 = R([vdupq_n_u32(0); 1]);
		v37 = 0u32;
		v43 = 0i64;
		v59 = (l64(a0)[first(&v24) & 15] as u64);
		v61 = eq64(a0, splat64(v59 as u64));
		v62 = bic_r(v24, v61);
		v63 = (l64(a1)[first(&v24) & 15] as u64);
		v65 = eq64(a1, splat64(v63 as u64));
		v66 = bic_r(v24, v65);
		v67 = orr_r(v62, v66);
		v68 = (l64(a5)[first(&v24) & 15] as u64);
		v70 = eq64(a5, splat64(v68 as u64));
		v71 = bic_r(v24, v70);
		v72 = orr_r(v67, v71);
		v73 = any(&v72);
		if v73 {
			v75 = i809844974eacd83e(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v24, a0, a2);
			v77 = ceq_r(v75, splat(4294967295u32 as u32));
			v78 = and_r(v24, v77);
			v79 = bic_r(v24, v78);
			v80 = any(&v79);
			if v80 {
				v86 = add64(a0, splat64(176u64 as u64));
				v87 = lda_u32(v86, v79);
				v88 = id865d4f34f0c8584(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v79, a0, v87, a2, splat(0u32 as u32));
				v89 = lda_u32(v86, v79);
				v90 = id865d4f34f0c8584(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v79, a0, v89, a2, splat(1u32 as u32));
				v91 = lda_u32(v86, v79);
				v92 = id865d4f34f0c8584(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v79, a0, v91, a2, splat(2u32 as u32));
				v93 = id6c955fad6661798(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v79, a0, a1, v88, v90);
				v95 = lda_u32(add64(a1, splat64(436u64 as u64)), v79);
				v96 = cat_w(v95, R([vdupq_n_u32(0); 1]));
				v98 = lda_u32(add64(a1, splat64(432u64 as u64)), v79);
				v99 = cat_w(v98, R([vdupq_n_u32(0); 1]));
				v101 = lda_u32(add64(a1, splat64(440u64 as u64)), v79);
				v102 = cat_w(v101, R([vdupq_n_u32(0); 1]));
				v103 = fla((cx.fp as u64).wrapping_add(12544), 4);
				v104 = ic9baf0eed8a2313e(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v79, a0, v88, v90, splat(if true { u32::MAX } else { 0 }), splat64((0i64 as i64) as u64), splat64((0i64 as i64) as u64));
				{ let i = words1(iota(0)); stj_u32(v79, v104, |j| (((cx.fp as u64).wrapping_add(12544)).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
				(v108, v109, v110, v111, v112, v113, v114, v115) = (v79, splat64((0i64 as i64) as u64), splat64((0i64 as i64) as u64), splat(if true { u32::MAX } else { 0 }), splat(0u32 as u32), splat(4294967295u32 as u32), splat(0u32 as u32), splat(4294967295u32 as u32));
				'l6: loop {
					'b11: {
						v116 = any(&v108);
						if v116 {
							v154 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64).wrapping_add(12544)) as *const u32).add(16 * r))));
							v156 = cne_r(v154, splat(4294967295u32 as u32));
							v157 = and_r(v108, v156);
							v158 = any(&v157);
							if v158 {
								v161 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64).wrapping_add(12544)) as *const u32).add(16 * r))));
								v162 = add64(a0, splat64(180u64 as u64));
								v163 = lda_u32(v162, v157);
								v164 = id865d4f34f0c8584(Cx { fp: cx.fp.wrapping_add(28160), ..cx }, v157, a0, v163, v161, splat(2u32 as u32));
								v165 = bsl_w(v157, v164, v109);
								v166 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64).wrapping_add(12544)) as *const u32).add(16 * r))));
								v167 = lda_u32(v162, v157);
								v168 = id865d4f34f0c8584(Cx { fp: cx.fp.wrapping_add(28160), ..cx }, v157, a0, v167, v166, splat(3u32 as u32));
								v169 = bsl_w(v157, v168, v110);
								v170 = bsl_r(v157, splat(if false { u32::MAX } else { 0 }), v111);
								v171 = lda_u32(v162, v157);
								v172 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64).wrapping_add(12544)) as *const u32).add(16 * r))));
								v173 = id865d4f34f0c8584(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v157, a0, v171, v172, splat(4u32 as u32));
								v174 = i96648e0ebe123a3c(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v157, a1, v173);
								v176 = ceq_r(v174, R([vdupq_n_u32(0); 1]));
								v177 = and_r(v157, v176);
								v179 = bsl_r(v177, add_r(v112, splat(1u32 as u32)), v112);
								v180 = cgt_r(a3, splat(0u32 as u32));
								v183 = and_r(v180, ceq_r(v179, a3));
								v184 = and_r(v177, v183);
								v185 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64).wrapping_add(12544)) as *const u32).add(16 * r))));
								v186 = bsl_r(v184, v185, v113);
								v187 = bsl_r(v184, v114, v115);
								v189 = bsl_r(v157, add_r(v114, splat(1u32 as u32)), v114);
								v190 = bic_r(v157, v78);
								v191 = any(&v190);
								if v191 {
									v194 = ic9baf0eed8a2313e(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v190, a0, v88, v90, v170, v165, v169);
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
						v127 = i8e52061ce7b80010(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v79, a0, v88, v90, splat64(v126 as u64), splat64(v126 as u64));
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
								v199 = (words1(v198)[first(&v151) & 15] as u32);
								v200 = i76a222cd9d40d4e7(Cx { fp: cx.fp.wrapping_add(28672), ..cx }, v151, a0, v199, 0u32, v88);
								v202 = ceq_r(v200, splat(4294967295u32 as u32));
								v203 = bic_r(v151, v202);
								v204 = any(&v203);
								if v204 {
									v254 = lda_u32(v146, v203);
									v255 = id865d4f34f0c8584(Cx { fp: cx.fp.wrapping_add(28672), ..cx }, v203, a0, v254, v200, splat(1u32 as u32));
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
												v320 = ib72dab857cc60ed3(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v315, a0, v88, v90, splat64(v126 as u64), splat64(v126 as u64), splat64(((v301 as i64)) as u64));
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
														v332 = i34dbff918d7ddb4a(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v326, a0, v88, v330, v331);
														v334 = 20u32.wrapping_add(4u32.wrapping_mul(v301));
														v338 = add64(a1, cat_w(add_r(a4, splat(4u32.wrapping_mul(v334) as u32)), R([vdupq_n_u32(0); 1])));
														sta_u32(v338, v326, splat(0u32 as u32));
														v341 = ceq_r(v332, splat(1u32 as u32));
														v342 = and_r(v326, v341);
														v343 = bic_r(v326, v341);
														v344 = any(&v342);
														if v344 {
															v353 = ld64n((cx.fp as u64).wrapping_add(14080) as u64);
															v354 = i14f37b582d2034fc(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v342, a1, a4, splat(v334 as u32), v353);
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
																			v550 = i3062d5e6fc5ef634(Cx { fp: cx.fp.wrapping_add(29184), ..cx }, v538, a0, v88, v90, splat(v509 as u32));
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
																				v567 = ic9baf0eed8a2313e(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v530, a0, v88, v90, splat(if true { u32::MAX } else { 0 }), splat64((0i64 as i64) as u64), splat64((0i64 as i64) as u64));
																				v576 = v567;
																				break 'b126;
																			} else {
																				v569 = add64(a0, splat64(180u64 as u64));
																				v570 = lda_u32(v569, v530);
																				v571 = id865d4f34f0c8584(Cx { fp: cx.fp.wrapping_add(28160), ..cx }, v530, a0, v570, v511, splat(2u32 as u32));
																				v572 = lda_u32(v569, v530);
																				v573 = id865d4f34f0c8584(Cx { fp: cx.fp.wrapping_add(28160), ..cx }, v530, a0, v572, v511, splat(3u32 as u32));
																				v574 = ic9baf0eed8a2313e(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v530, a0, v88, v90, splat(if false { u32::MAX } else { 0 }), v571, v573);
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
																		v579 = iaf4aa101a0363b78(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v564, a0, a1, a4, v446, v88, v90, v558, v93, v125, v92);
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
																v629 = add64(a0, splat64(180u64 as u64));
																v630 = lda_u32(v629, v604);
																v631 = cne_r(a7, splat(4294967295u32 as u32));
																v634 = and_r(v631, clt_r(v598, splat(64u32 as u32)));
																v635 = and_r(v604, v634);
																v636 = bic_r(v604, v634);
																v641 = lda_u32(add64(a5, cat_w(add_r(a7, mul_r(splat(4u32 as u32), v598)), R([vdupq_n_u32(0); 1]))), v635);
																v642 = any(&v636);
																if v642 {
																	v645 = i3062d5e6fc5ef634(Cx { fp: cx.fp.wrapping_add(29184), ..cx }, v636, a0, v88, v90, v598);
																	v646 = bsl_r(v636, v645, v641);
																	v649 = v646;
																	break 'b134;
																} else {
																	v649 = v641;
																	break 'b134;
																}
															}
															v650 = id865d4f34f0c8584(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v604, a0, v630, v649, splat(4u32 as u32));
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
																				v683 = lda_u8(add64(a5, cat_w(add_r(a6, splat(v664 as u32)), R([vdupq_n_u32(0); 1]))), v677);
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
																						v702 = lda_u32(add64(a5, cat_w(add_r(a7, mul_r(splat(4u32 as u32), v684)), R([vdupq_n_u32(0); 1]))), v696);
																						v703 = any(&v697);
																						if v703 {
																							v725 = i3062d5e6fc5ef634(Cx { fp: cx.fp.wrapping_add(29184), ..cx }, v697, a0, v88, v90, v684);
																							v726 = bsl_r(v697, v725, v702);
																							v729 = v726;
																							break 'b189;
																						} else {
																							v729 = v702;
																							break 'b189;
																						}
																					}
																					v730 = id865d4f34f0c8584(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v687, a0, v692, v729, splat(4u32 as u32));
																					v706 = v730;
																					break 'b183;
																				} else {
																					v706 = splat64(v43 as u64);
																					break 'b183;
																				}
																			}
																			v707 = bsl_w(v688, v96, v706);
																			v712 = and_r(v685, eq64(and_r(shrv64(v445, and_r(lo::<1, 2>(cat_w(v683, R([vdupq_n_u32(0); 1]))), splat(63))), splat64(1u64 as u64)), splat64(0u64 as u64)));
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
											v487 = bsl_w(v462, orr_r(v445, shlv64(splat64(1u64 as u64), and_r(lo::<1, 2>(cat_w(v483, R([vdupq_n_u32(0); 1]))), splat(63)))), v445);
											v488 = cne_r(a7, splat(4294967295u32 as u32));
											v491 = and_r(v488, clt_r(v483, splat(64u32 as u32)));
											v492 = and_r(v462, v491);
											v493 = bic_r(v462, v491);
											v498 = lda_u32(add64(a5, cat_w(add_r(a7, mul_r(splat(4u32 as u32), v483)), R([vdupq_n_u32(0); 1]))), v492);
											v499 = any(&v493);
											if v499 {
												v735 = i3062d5e6fc5ef634(Cx { fp: cx.fp.wrapping_add(29184), ..cx }, v493, a0, v88, v90, v483);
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
											v743 = id865d4f34f0c8584(Cx { fp: cx.fp.wrapping_add(28160), ..cx }, v462, a0, v742, v739, splat(2u32 as u32));
											{ let i = words1(iota(0)); stj_u64(v462, v743, |j| (((cx.fp as u64).wrapping_add(14080)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
											v745 = lda_u32(v741, v462);
											v746 = id865d4f34f0c8584(Cx { fp: cx.fp.wrapping_add(28160), ..cx }, v462, a0, v745, v739, splat(3u32 as u32));
											v747 = lda_u32(v741, v462);
											v748 = id865d4f34f0c8584(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v462, a0, v747, v739, splat(4u32 as u32));
											v749 = lda_u32(v741, v462);
											v750 = id865d4f34f0c8584(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v462, a0, v749, v739, splat(5u32 as u32));
											v751 = ld64n((cx.fp as u64).wrapping_add(14080) as u64);
											v752 = i8e52061ce7b80010(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v462, a0, v88, v90, v751, v746);
											v754 = eq64(v748, v102);
											v755 = and_r(v462, v754);
											v756 = any(&v755);
											if v756 {
												v758 = fla((cx.fp as u64).wrapping_add(15360), 4);
												{ let i = words1(iota(0)); stj_u32(v755, v446, |j| (((cx.fp as u64).wrapping_add(15360)).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
												v760 = ibc78ca6a8bde243f(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v755, a0, a1, a4, v446, v88, v90, v739, v103, v758);
												v762 = cne_r(v760, splat(0u32 as u32));
												v763 = and_r(v755, v762);
												v764 = bsl_r(v763, v760, v448);
												v765 = orr_r(v447, v763);
												v766 = bic_r(v755, v765);
												v767 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64).wrapping_add(15360)) as *const u32).add(16 * r))));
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
																	v834 = ib72dab857cc60ed3(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v828, a0, v88, v90, v832, v746, splat64(((v810 as i64)) as u64));
																	v836 = ceq_r(v834, splat(4294967295u32 as u32));
																	v837 = and_r(v828, v836);
																	v838 = bsl_r(v837, splat(8u32 as u32), v811);
																	v839 = orr_r(v812, v837);
																	v840 = bic_r(v828, v839);
																	v841 = any(&v840);
																	if v841 {
																		v844 = cat_w(v834, R([vdupq_n_u32(0); 1]));
																		v845 = fla((cx.fp as u64).wrapping_add(16896), 8);
																		v846 = i34dbff918d7ddb4a(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v840, a0, v88, v844, v845);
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
																					v870 = i14f37b582d2034fc(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v865, a1, a4, v773, v869);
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
																v892 = ib6f9c133e7beed22(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v888, a1, v750, v752);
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
																					v950 = ne64(cat_w(v948, R([vdupq_n_u32(0); 1])), splat64((0i64 as i64) as u64));
																					v951 = v950;
																					v952 = and_r(v940, v951);
																					v953 = any(&v952);
																					if v953 {
																						v956 = lda_u32(v947, v952);
																						v959 = bsl_r(v952, eq64(cat_w(v956, R([vdupq_n_u32(0); 1])), v750), v950);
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
																v978 = and_r(ceq_r(v794, R([vdupq_n_u32(0); 1])), v820);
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
																		v1008 = orr_r(v820, and_r(v1005, ceq_r(v125, R([vdupq_n_u32(0); 1]))));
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
																							v1042 = i2ac3e7c9c42b55a2(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v1035, a0, v750);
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
																				v1138 = ib72dab857cc60ed3(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v1133, a0, v88, v90, v1136, v746, cat_w(v1130, R([vdupq_n_u32(0); 1])));
																				v1139 = cne_r(v1138, splat(4294967295u32 as u32));
																				v1140 = v1139;
																				v1141 = and_r(v1133, v1140);
																				v1142 = any(&v1141);
																				if v1142 {
																					v1152 = cat_w(v1138, R([vdupq_n_u32(0); 1]));
																					v1153 = fla((cx.fp as u64).wrapping_add(18688), 8);
																					v1154 = i34dbff918d7ddb4a(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v1141, a0, v88, v1152, v1153);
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
																				v1166 = i14f37b582d2034fc(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v1161, a1, a4, v773, v1165);
																				v1168 = cne_r(v1166, splat(4294967295u32 as u32));
																				v1169 = and_r(v1161, v1168);
																				v1170 = any(&v1169);
																				if v1170 {
																					'b244: {
																						v1178 = lda_u32(add64(a1, cat_w(add_r(a4, mul_r(splat(4u32 as u32), add_r(v1166, splat(1u32 as u32)))), R([vdupq_n_u32(0); 1]))), v1169);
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
																	v1219 = orr_r(ceq_r(and_r(v93, ceq_r(v896, splat(6u32 as u32))), R([vdupq_n_u32(0); 1])), v794);
																	v1220 = and_r(v1149, v1219);
																	v1221 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64).wrapping_add(12544)) as *const u32).add(16 * r))));
																	v1222 = bsl_r(v1220, v1221, splat(4294967295u32 as u32));
																	v1223 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64).wrapping_add(12544)) as *const u32).add(16 * r))));
																	v1224 = bsl_r(v1220, v1223, v1214);
																	v1225 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64).wrapping_add(12544)) as *const u32).add(16 * r))));
																	{ let i = words1(iota(0)); stj_u32(v1220, add_r(v1225, splat(1u32 as u32)), |j| (((cx.fp as u64).wrapping_add(12544)).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
																	(v1063, v1064) = (v1222, v1224);
																	break 'b206;
																} else {
																	(v1063, v1064) = (splat(4294967295u32 as u32), splat(255u32 as u32));
																	break 'b206;
																}
															}
															sta_u32(add64(a1, cat_w(add_r(a4, mul_r(splat(4u32 as u32), v773)), R([vdupq_n_u32(0); 1]))), v1002, v997);
															v1074 = add64(a1, cat_w(add_r(a4, mul_r(splat(4u32 as u32), add_r(v773, splat(1u32 as u32)))), R([vdupq_n_u32(0); 1])));
															sta_u32(v1074, v1002, (lo::<1, 2>(v750)));
															sta_u32(add64(a1, cat_w(add_r(a4, mul_r(splat(4u32 as u32), add_r(v773, splat(2u32 as u32)))), R([vdupq_n_u32(0); 1]))), v1002, v752);
															v1087 = add64(a1, cat_w(add_r(a4, mul_r(splat(4u32 as u32), add_r(v773, splat(3u32 as u32)))), R([vdupq_n_u32(0); 1])));
															v1089 = orr_r(v998, R(core::array::from_fn(|r| vshlq_u32(v807.0[r], vdupq_n_s32((((8u32 as u32) % 32) as i32))))));
															sta_u32(v1087, v1002, orr_r(v1089, R(core::array::from_fn(|r| vshlq_u32(v999.0[r], vdupq_n_s32((((16u32 as u32) % 32) as i32)))))));
															v1097 = add64(a1, cat_w(add_r(a4, mul_r(splat(4u32 as u32), add_r(v773, splat(4u32 as u32)))), R([vdupq_n_u32(0); 1])));
															v1098 = ld64n((cx.fp as u64).wrapping_add(14080) as u64);
															sta_u32(v1097, v1002, (lo::<1, 2>(v1098)));
															v1105 = add64(a1, cat_w(add_r(a4, mul_r(splat(4u32 as u32), add_r(v773, splat(5u32 as u32)))), R([vdupq_n_u32(0); 1])));
															sta_u32(v1105, v1002, (lo::<1, 2>(v746)));
															sta_u32(add64(a1, cat_w(add_r(a4, mul_r(splat(4u32 as u32), add_r(v773, splat(6u32 as u32)))), R([vdupq_n_u32(0); 1]))), v1002, v1063);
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
																				v1258 = ib72dab857cc60ed3(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v1252, a0, v88, v90, v1256, v746, splat64(((v1230 as i64)) as u64));
																				v1259 = cat_w(v1258, R([vdupq_n_u32(0); 1]));
																				v1260 = fla((cx.fp as u64).wrapping_add(18688), 8);
																				v1261 = i34dbff918d7ddb4a(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v1252, a0, v88, v1259, v1260);
																				v1262 = add_r(v773, splat(8u32 as u32));
																				v1264 = add_r(v1262, splat(4u32.wrapping_mul(v1230) as u32));
																				v1268 = add64(a1, cat_w(add_r(a4, mul_r(splat(4u32 as u32), v1264)), R([vdupq_n_u32(0); 1])));
																				sta_u32(v1268, v1252, splat(0u32 as u32));
																				v1271 = ceq_r(v1261, splat(1u32 as u32));
																				v1272 = and_r(v1252, v1271);
																				v1273 = any(&v1272);
																				if v1273 {
																					v1276 = ld64n((cx.fp as u64).wrapping_add(18688) as u64);
																					v1277 = i14f37b582d2034fc(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v1272, a1, a4, v1264, v1276);
																					v1278 = cne_r(v1277, splat(4294967295u32 as u32));
																					v1281 = and_r(v1278, cge_r(v1277, v773));
																					v1282 = and_r(v1272, v1281);
																					v1283 = bic_r(v1272, v1281);
																					v1284 = bsl_r(v1282, splat(3u32 as u32), v1261);
																					v1289 = add64(a1, cat_w(add_r(a4, mul_r(splat(4u32 as u32), add_r(v1277, splat(1u32 as u32)))), R([vdupq_n_u32(0); 1])));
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
																			sta_u32(add64(a1, cat_w(add_r(a4, mul_r(splat(4u32 as u32), add_r(v1264, splat(1u32 as u32)))), R([vdupq_n_u32(0); 1]))), v1252, v1296);
																			v1318 = add64(a1, cat_w(add_r(a4, mul_r(splat(4u32 as u32), add_r(v1264, splat(2u32 as u32)))), R([vdupq_n_u32(0); 1])));
																			v1319 = ld64n((cx.fp as u64).wrapping_add(18688) as u64);
																			sta_u32(v1318, v1252, (lo::<1, 2>(v1319)));
																			v1326 = add64(a1, cat_w(add_r(a4, mul_r(splat(4u32 as u32), add_r(v1264, splat(3u32 as u32)))), R([vdupq_n_u32(0); 1])));
																			v1327 = ld64n((cx.fp as u64).wrapping_add(18688) as u64);
																			sta_u32(v1326, v1252, (lo::<1, 2>(shr64(v1327, (32u64 as u32) % 64))));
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
																sta_u32(add64(a1, cat_w(add_r(a4, mul_r(splat(4u32 as u32), add_r(v773, splat(7u32 as u32)))), R([vdupq_n_u32(0); 1]))), v1002, v1234);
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
										sta_u32(add64(a1, cat_w(add_r(a4, mul_r(splat(4u32 as u32), v455)), R([vdupq_n_u32(0); 1]))), v1377, splat(8u32 as u32));
										sta_u32(add64(a1, cat_w(add_r(a4, mul_r(splat(4u32 as u32), add_r(v455, splat(1u32 as u32)))), R([vdupq_n_u32(0); 1]))), v1377, v141);
										sta_u32(add64(a1, cat_w(add_r(a4, mul_r(splat(4u32 as u32), add_r(v455, splat(2u32 as u32)))), R([vdupq_n_u32(0); 1]))), v1377, splat(0u32 as u32));
										sta_u32(add64(a1, cat_w(add_r(a4, mul_r(splat(4u32 as u32), add_r(v455, splat(3u32 as u32)))), R([vdupq_n_u32(0); 1]))), v1377, splat(255u32 as u32));
										sta_u32(add64(a1, cat_w(add_r(a4, mul_r(splat(4u32 as u32), add_r(v455, splat(4u32 as u32)))), R([vdupq_n_u32(0); 1]))), v1377, splat(4294967295u32 as u32));
										sta_u32(add64(a1, cat_w(add_r(a4, mul_r(splat(4u32 as u32), add_r(v455, splat(5u32 as u32)))), R([vdupq_n_u32(0); 1]))), v1377, splat(4294967295u32 as u32));
										sta_u32(add64(a1, cat_w(add_r(a4, mul_r(splat(4u32 as u32), add_r(v455, splat(6u32 as u32)))), R([vdupq_n_u32(0); 1]))), v1377, splat(4294967295u32 as u32));
										sta_u32(add64(a1, cat_w(add_r(a4, mul_r(splat(4u32 as u32), add_r(v455, splat(7u32 as u32)))), R([vdupq_n_u32(0); 1]))), v1377, splat(0u32 as u32));
										v1428 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64).wrapping_add(12544)) as *const u32).add(16 * r))));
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
									sta_u32(add64(a1, cat_w(add_r(a4, mul_r(splat(4u32 as u32), v455)), R([vdupq_n_u32(0); 1]))), v1436, splat(6u32 as u32));
									sta_u32(add64(a1, cat_w(add_r(a4, mul_r(splat(4u32 as u32), add_r(v455, splat(1u32 as u32)))), R([vdupq_n_u32(0); 1]))), v1436, v141);
									sta_u32(add64(a1, cat_w(add_r(a4, mul_r(splat(4u32 as u32), add_r(v455, splat(2u32 as u32)))), R([vdupq_n_u32(0); 1]))), v1436, v127);
									sta_u32(add64(a1, cat_w(add_r(a4, mul_r(splat(4u32 as u32), add_r(v455, splat(3u32 as u32)))), R([vdupq_n_u32(0); 1]))), v1436, splat(255u32 as u32));
									sta_u32(add64(a1, cat_w(add_r(a4, mul_r(splat(4u32 as u32), add_r(v455, splat(4u32 as u32)))), R([vdupq_n_u32(0); 1]))), v1436, splat(4294967295u32 as u32));
									sta_u32(add64(a1, cat_w(add_r(a4, mul_r(splat(4u32 as u32), add_r(v455, splat(5u32 as u32)))), R([vdupq_n_u32(0); 1]))), v1436, splat(4294967295u32 as u32));
									sta_u32(add64(a1, cat_w(add_r(a4, mul_r(splat(4u32 as u32), add_r(v455, splat(6u32 as u32)))), R([vdupq_n_u32(0); 1]))), v1436, splat(4294967295u32 as u32));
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
														v1502 = ib72dab857cc60ed3(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v1497, a0, v88, v90, splat64(v126 as u64), splat64(v126 as u64), splat64(((v1483 as i64)) as u64));
														v1504 = ceq_r(v1502, splat(4294967295u32 as u32));
														v1505 = and_r(v1497, v1504);
														v1506 = bsl_r(v1505, splat(8u32 as u32), v1484);
														v1507 = orr_r(v1485, v1505);
														v1508 = bic_r(v1497, v1507);
														v1509 = any(&v1508);
														if v1509 {
															'b105: {
																v1512 = cat_w(v1502, R([vdupq_n_u32(0); 1]));
																v1513 = fla((cx.fp as u64).wrapping_add(14080), 8);
																v1514 = i34dbff918d7ddb4a(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v1508, a0, v88, v1512, v1513);
																v1515 = add_r(v455, splat(8u32 as u32));
																v1517 = add_r(v1515, splat(4u32.wrapping_mul(v1483) as u32));
																v1519 = ceq_r(v1514, splat(1u32 as u32));
																v1520 = and_r(v1508, v1519);
																v1521 = bic_r(v1508, v1519);
																v1522 = any(&v1520);
																if v1522 {
																	v1531 = ld64n((cx.fp as u64).wrapping_add(14080) as u64);
																	v1532 = i14f37b582d2034fc(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v1520, a1, a4, v455, v1531);
																	v1534 = ceq_r(v1532, splat(4294967295u32 as u32));
																	v1535 = and_r(v1520, v1534);
																	v1536 = bsl_r(v1535, splat(6u32 as u32), v1506);
																	v1537 = orr_r(v1507, v1535);
																	v1538 = bic_r(v1520, v1537);
																	v1539 = bsl_r(v1538, splat(2u32 as u32), v1514);
																	v1545 = lda_u32(add64(a1, cat_w(add_r(a4, mul_r(splat(4u32 as u32), add_r(v1532, splat(1u32 as u32)))), R([vdupq_n_u32(0); 1]))), v1538);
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
																sta_u32(add64(a1, cat_w(add_r(a4, mul_r(splat(4u32 as u32), v1517)), R([vdupq_n_u32(0); 1]))), v1564, v1549);
																sta_u32(add64(a1, cat_w(add_r(a4, mul_r(splat(4u32 as u32), add_r(v1517, splat(1u32 as u32)))), R([vdupq_n_u32(0); 1]))), v1564, v1552);
																v1585 = add64(a1, cat_w(add_r(a4, mul_r(splat(4u32 as u32), add_r(v1517, splat(2u32 as u32)))), R([vdupq_n_u32(0); 1])));
																v1586 = ld64n((cx.fp as u64).wrapping_add(14080) as u64);
																sta_u32(v1585, v1564, (lo::<1, 2>(v1586)));
																v1593 = add64(a1, cat_w(add_r(a4, mul_r(splat(4u32 as u32), add_r(v1517, splat(3u32 as u32)))), R([vdupq_n_u32(0); 1])));
																v1594 = ld64n((cx.fp as u64).wrapping_add(14080) as u64);
																sta_u32(v1593, v1564, (lo::<1, 2>(shr64(v1594, (32u64 as u32) % 64))));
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
											sta_u32(add64(a1, cat_w(add_r(a4, mul_r(splat(4u32 as u32), add_r(v455, splat(7u32 as u32)))), R([vdupq_n_u32(0); 1]))), v1492, v1490);
											v1610 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64).wrapping_add(12544)) as *const u32).add(16 * r))));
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
			v82 = i311e72d7dac89a00(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v24, v59, v63, a2, a3, a4, v68, a6, a7, a8);
			v84 = v82;
			break 'b5;
		}
	}
	return v84;
}

/// `wave_filter_write_items_inner`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ib3cdaabc3aed2cdf(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<1>) {
	let mut v7: R<1>;
	let mut v42: u32;
	let mut v43: u32;
	let mut v45: u32;
	let mut v47: u32;
	let mut v48: u64;
	let mut v49: u64;
	let mut v51: u64;
	let mut v55: R<1>;
	let mut v56: R<1>;
	let mut v57: R<1>;
	let mut v58: bool;
	let mut v63: R<2>;
	let mut v65: u64;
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
	let mut v137: R<2>;
	let mut v140: u32;
	let mut v141: u64;
	let mut v142: u64;
	let mut v144: u32;
	let mut v147: u32;
	let mut v149: u32;
	let mut v152: u32;
	v7 = k;
	v42 = 0u32;
	v43 = (((a3 as u64)) as *const u32).read_unaligned();
	v45 = (((a3.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	v47 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v48 = (cx.fp as u64).wrapping_add(7680);
	v49 = (cx.fp as u64).wrapping_add(13312);
	i90027e66aae944ab(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v7, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v51 = (cx.fp as u64).wrapping_add(37376);
	core::ptr::copy((v51 as u64) as *const u8, (v49 as u64) as *mut u8, 176);
	core::ptr::copy((v49 as u64) as *const u8, (v48 as u64) as *mut u8, 176);
	v55 = cne_r(a27, splat(0u32 as u32));
	v56 = and_r(v7, v55);
	v57 = bic_r(v7, v56);
	v58 = any(&v57);
	if v58 {
		'b7: {
			if ((v43 == 0u32)) {
				v63 = fla((cx.fp as u64).wrapping_add(20480), 176);
				cpy(at((cx.fp as u64).wrapping_add(20480), iota(0), 176), [(v48 as u64); 16], &v57, 176);
				v65 = (l64(v63)[first(&v57) & 15] as u64);
				v66 = iaa91ebe6f01ebd58(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v57, v65);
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
			if v58 {
				if ((0u32 < v45)) {
					v79 = 0u32;
					'l13: loop {
						'b18: {
							v85 = ((v79.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
							v86 = a4.wrapping_add(v85);
							v87 = a5.wrapping_add(v85);
							v92 = (((v86.wrapping_add((((32u32.wrapping_add(v43) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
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
										v116 = bsl_r(v57, splat(if ((v114 != 0u32)) { u32::MAX } else { 0 }), splat(if v104 { u32::MAX } else { 0 }));
										v118 = v116;
										break 'b19;
									}
								}
								v120 = bsl_r(v57, ceq_r(v118, R([vdupq_n_u32(0); 1])), splat(if v93 { u32::MAX } else { 0 }));
								v107 = v120;
								break 'b18;
							} else {
								v107 = splat(if v93 { u32::MAX } else { 0 });
								break 'b18;
							}
						}
						'b22: {
							v108 = v107;
							v109 = and_r(v57, v108);
							v110 = any(&v109);
							if v110 {
								v125 = v86.wrapping_add((((160u32.wrapping_add(v43) as u64)).wrapping_mul(4u64)));
								v126 = (((v125 as u64)) as *const u32).read_unaligned();
								(((v125 as u64)) as *mut u32).write_unaligned(v126.wrapping_add(1u32));
								break 'b22;
							} else {
								break 'b22;
							}
						}
						'b25: {
							v131 = bic_r(v57, v108);
							if v110 {
								v136 = a1.wrapping_add((((v79.wrapping_mul(v47) as u64)).wrapping_mul(4u64)));
								v137 = fla((cx.fp as u64).wrapping_add(20480), 176);
								cpy(at((cx.fp as u64).wrapping_add(20480), iota(0), 176), [(v48 as u64); 16], &v109, 176);
								v140 = (((v136.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
								v141 = (l64(v137)[first(&v109) & 15] as u64);
								v142 = i11be2fa113c414de(Cx { fp: cx.fp.wrapping_add(28672), ..cx }, v109, v141, v140);
								v144 = (((v142.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
								v147 = v144;
								break 'b25;
							} else {
								v147 = v42;
								break 'b25;
							}
						}
						v149 = (words1(bsl_r(v131, splat(0u32 as u32), splat(v147 as u32)))[first(&v57) & 15] as u32);
						i3162c420fef433e4(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v57, v86, a3, v149);
						if v58 {
							v152 = v79.wrapping_add(1u32);
							if v58 {
								if ((v152 < v45)) {
									v79 = v152;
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
		i7e9a1fe775a52a1f(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v57, a5, a3);
		return ;
	} else {
		return ;
	}
}

/// `wv_same`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ib3d1cd0d7adfa50a(cx: Cx, k: R<1>, a0: R<2>, a1: R<2>, a2: R<2>, a3: R<2>, a4: R<2>, a5: R<2>, a6: R<2>, a7: R<1>, a8: R<1>, a9: R<1>, a10: R<1>, a11: u32, a12: u32) -> R<1> {
	let mut v1: R<1>;
	let mut v20: u64;
	let mut v22: R<1>;
	let mut v23: R<1>;
	let mut v24: u64;
	let mut v26: R<1>;
	let mut v27: R<1>;
	let mut v28: R<1>;
	let mut v29: u64;
	let mut v31: R<1>;
	let mut v32: R<1>;
	let mut v33: R<1>;
	let mut v34: u64;
	let mut v36: R<1>;
	let mut v37: R<1>;
	let mut v38: R<1>;
	let mut v39: u64;
	let mut v41: R<1>;
	let mut v42: R<1>;
	let mut v43: R<1>;
	let mut v44: u64;
	let mut v46: R<1>;
	let mut v47: R<1>;
	let mut v48: R<1>;
	let mut v49: u64;
	let mut v51: R<1>;
	let mut v52: R<1>;
	let mut v53: R<1>;
	let mut v54: bool;
	let mut v57: R<1>;
	let mut v64: R<1>;
	let mut v65: R<1>;
	let mut v66: R<1>;
	let mut v67: R<1>;
	let mut v68: R<1>;
	let mut v69: R<1>;
	let mut v70: bool;
	let mut v72: R<1>;
	let mut v74: R<1>;
	let mut v79: R<1>;
	let mut v83: R<1>;
	let mut v85: R<1>;
	let mut v88: R<1>;
	let mut v89: u32;
	let mut v90: R<1>;
	let mut v91: bool;
	let mut v96: R<1>;
	let mut v99: R<1>;
	let mut v100: R<1>;
	let mut v101: bool;
	let mut v104: R<2>;
	let mut v105: R<2>;
	let mut v107: R<1>;
	let mut v110: u32;
	'b5: {
		v1 = k;
		v20 = (l64(a0)[first(&v1) & 15] as u64);
		v22 = eq64(a0, splat64(v20 as u64));
		v23 = bic_r(v1, v22);
		v24 = (l64(a1)[first(&v1) & 15] as u64);
		v26 = eq64(a1, splat64(v24 as u64));
		v27 = bic_r(v1, v26);
		v28 = orr_r(v23, v27);
		v29 = (l64(a2)[first(&v1) & 15] as u64);
		v31 = eq64(a2, splat64(v29 as u64));
		v32 = bic_r(v1, v31);
		v33 = orr_r(v28, v32);
		v34 = (l64(a3)[first(&v1) & 15] as u64);
		v36 = eq64(a3, splat64(v34 as u64));
		v37 = bic_r(v1, v36);
		v38 = orr_r(v33, v37);
		v39 = (l64(a4)[first(&v1) & 15] as u64);
		v41 = eq64(a4, splat64(v39 as u64));
		v42 = bic_r(v1, v41);
		v43 = orr_r(v38, v42);
		v44 = (l64(a5)[first(&v1) & 15] as u64);
		v46 = eq64(a5, splat64(v44 as u64));
		v47 = bic_r(v1, v46);
		v48 = orr_r(v43, v47);
		v49 = (l64(a6)[first(&v1) & 15] as u64);
		v51 = eq64(a6, splat64(v49 as u64));
		v52 = bic_r(v1, v51);
		v53 = orr_r(v48, v52);
		v54 = any(&v53);
		if v54 {
			'b6: {
				v57 = lda_u32(add64(a6, splat64(324u64 as u64)), v1);
				v64 = lda_u32(add64(a6, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(v57, a10), splat(0u32 as u32)))), R([vdupq_n_u32(0); 1]))), v1);
				v65 = i10a3085794c25439(Cx { fp: cx.fp.wrapping_add(11776), ..cx }, v1, a1, v64, splat(a11 as u32));
				v66 = i923e6b0af856544d(Cx { fp: cx.fp.wrapping_add(11776), ..cx }, v1, a1, a4, a6, a10, a11, a12);
				v67 = ceq_r(v66, a9);
				v68 = v67;
				v69 = and_r(v1, v68);
				v70 = any(&v69);
				if v70 {
					v79 = lda_u32(add64(a1, cat_w(add_r(v65, splat(8u32 as u32)), R([vdupq_n_u32(0); 1]))), v69);
					v83 = lda_u32(add64(a1, cat_w(add_r(a8, splat(8u32 as u32)), R([vdupq_n_u32(0); 1]))), v69);
					v85 = bsl_r(v69, ceq_r(v79, v83), v67);
					(v88, v89, v90) = (v1, 0u32, v85);
					break 'b6;
				} else {
					(v88, v89, v90) = (v1, 0u32, v67);
					break 'b6;
				}
			}
			'l6: loop {
				v91 = any(&v88);
				if v91 {
					v96 = lda_u32(add64(a1, cat_w(add_r(a8, splat(8u32 as u32)), R([vdupq_n_u32(0); 1]))), v88);
					v99 = and_r(clt_r(splat(v89 as u32), v96), v90);
					v100 = and_r(v88, v99);
					v101 = any(&v100);
					if v101 {
						v104 = ie68ae278c670d31c(Cx { fp: cx.fp.wrapping_add(11776), ..cx }, v100, a0, a1, a2, a3, a4, a5, a6, a7, a8, v89);
						v105 = ie68ae278c670d31c(Cx { fp: cx.fp.wrapping_add(11776), ..cx }, v100, a0, a1, a2, a3, a4, a5, a6, a10, v65, v89);
						v107 = bsl_r(v100, eq64(v104, v105), v90);
						if v101 {
							v110 = v89.wrapping_add(1u32);
							(v88, v89, v90) = (v100, v110, v107);
							continue 'l6;
						} else {
							v74 = v107;
							break 'b5;
						}
					} else {
						v74 = v90;
						break 'b5;
					}
				} else {
					v74 = v90;
					break 'b5;
				}
			}
		} else {
			v72 = i094a215e8671d04f(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v1, v20, v24, v29, v34, v39, v44, v49, a7, a8, a9, a10, a11, a12);
			v74 = v72;
			break 'b5;
		}
	}
	return v74;
}

/// `consolidate_encruns`'s chunk of every lane.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ib3f66a0e330c73df(cx: Cx) {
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
	let mut v64: u32;
	let mut v65: R<1>;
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
	v64 = (if (0u32 as usize) < 3 { cx.l.group[(0u32 as usize)] } else { 0 }) as u32;
	v65 = iota(cx.lid0);
	i6e292fe393a6458e(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64, v65);
	return;
}

/// `clif_f17_first_child`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ib4757302cc42e61a(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u32) -> R<1> {
	let mut v1: R<1>;
	let mut v9: u64;
	let mut v11: u32;
	let mut v13: R<1>;
	let mut v15: R<1>;
	let mut v16: R<1>;
	let mut v19: R<1>;
	let mut v20: R<1>;
	v1 = k;
	v9 = i1ec06c078bd0d199(Cx { fp: cx.fp.wrapping_add(3584), ..cx }, v1, a0, a1, a2, a3);
	v11 = (v9.wrapping_shr(32u64 as u32) as u32);
	v13 = i0d98a148de643398(Cx { fp: cx.fp.wrapping_add(3584), ..cx }, v1, a0, a1, a2, v11, ((v9 as u32)), 0u32, 1u32, a3);
	v15 = clt_r(v13, splat(1u32 as u32));
	v16 = bic_r(v1, v15);
	v19 = cgt_r(bsl_r(v16, v13, splat(1u32 as u32)), splat(1u32 as u32));
	v20 = bic_r(v1, v19);
	return bsl_r(v20, splat(4294967295u32 as u32), splat(a3.wrapping_add(1u32) as u32));
}

/// `plan_order_order`'s chunk of every lane.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ib48b373d87b7942e(cx: Cx) {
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
	let mut v64: u32;
	let mut v65: R<1>;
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
	v64 = (if (0u32 as usize) < 3 { cx.l.group[(0u32 as usize)] } else { 0 }) as u32;
	v65 = iota(cx.lid0);
	i21553707dee610b0(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64, v65);
	return;
}

/// `wv_pcol`, called.
#[inline(never)]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ib52d0d0680f4bb64(cx: Cx, k: R<1>, a0: R<2>, a1: u32) -> R<1> {
	let mut v0: R<1>;
	let mut v14: R<2>;
	let mut v15: R<1>;
	let mut v17: R<1>;
	let mut v18: R<1>;
	let mut v19: R<1>;
	let mut v20: bool;
	let mut v26: R<1>;
	let mut v27: u32;
	let mut v28: R<1>;
	let mut v29: R<1>;
	let mut v24: R<1>;
	let mut v30: bool;
	let mut v37: R<2>;
	let mut v38: R<2>;
	let mut v39: R<1>;
	let mut v43: R<1>;
	let mut v45: R<1>;
	let mut v46: R<1>;
	let mut v47: bool;
	let mut v32: R<1>;
	let mut v33: R<1>;
	let mut v50: R<1>;
	let mut v54: R<1>;
	let mut v55: R<2>;
	let mut v59: R<1>;
	let mut v60: R<2>;
	let mut v63: R<1>;
	let mut v64: R<1>;
	let mut v65: R<1>;
	let mut v66: R<1>;
	let mut v67: R<1>;
	let mut v69: R<1>;
	let mut v71: R<1>;
	let mut v76: R<1>;
	let mut v77: R<1>;
	let mut v78: R<1>;
	let mut v79: R<1>;
	let mut v80: R<1>;
	let mut v81: bool;
	let mut v34: R<1>;
	let mut v35: R<1>;
	let mut v84: u32;
	'b4: {
		v0 = k;
		v14 = add64(a0, splat64(268u64 as u64));
		v15 = lda_u32(v14, v0);
		v17 = ceq_r(v15, splat(4294967295u32 as u32));
		v18 = and_r(v0, v17);
		v19 = bic_r(v0, v18);
		v20 = any(&v19);
		if v20 {
			(v26, v27, v28, v29) = (v19, 0u32, splat(4294967295u32 as u32), v18);
			'l3: loop {
				'b9: {
					v30 = any(&v26);
					if v30 {
						v37 = add64(a0, splat64(176u64 as u64));
						v38 = lda_u64(v37, v26);
						v39 = lda_u32(v14, v26);
						v43 = lda_u32(add64(v38, cat_w(add_r(v39, splat(8u32 as u32)), R([vdupq_n_u32(0); 1]))), v26);
						v45 = clt_r(splat(v27 as u32), v43);
						v46 = and_r(v26, v45);
						v47 = any(&v46);
						if v47 {
							v50 = lda_u32(v14, v46);
							v54 = add_r(v50, splat(4u32.wrapping_mul(8u32.wrapping_add(4u32.wrapping_mul(v27))) as u32));
							v55 = lda_u64(v37, v46);
							v59 = lda_u32(add64(v55, cat_w(add_r(v54, splat(4u32 as u32)), R([vdupq_n_u32(0); 1]))), v46);
							v60 = lda_u64(v37, v46);
							v63 = lda_u32(add64(v60, cat_w(v54, R([vdupq_n_u32(0); 1]))), v46);
							v64 = ceq_r(v63, splat(2u32 as u32));
							v65 = v64;
							v66 = and_r(v46, v65);
							v67 = and_r(v59, splat(255u32 as u32));
							v69 = lda_u32(add64(a0, splat64(284u64 as u64)), v66);
							v71 = and_r(v64, ceq_r(v67, v69));
							v76 = and_r(v71, ceq_r(and_r(R(core::array::from_fn(|r| vshlq_u32(v59.0[r], vdupq_n_s32(-(((16u32 as u32) % 32) as i32))))), splat(255u32 as u32)), splat(a1 as u32)));
							v77 = and_r(v46, v76);
							v78 = bsl_r(v77, splat(v27 as u32), v28);
							v79 = orr_r(v29, v77);
							v80 = bic_r(v46, v79);
							v81 = any(&v80);
							if v81 {
								v84 = v27.wrapping_add(1u32);
								(v26, v27, v28, v29) = (v80, v84, v78, v79);
								continue 'l3;
							} else {
								(v32, v33) = (v79, v78);
								break 'b9;
							}
						} else {
							(v32, v33) = (v29, v28);
							break 'b9;
						}
					} else {
						(v32, v33) = (v29, v28);
						break 'b9;
					}
				}
				v34 = bic_r(v19, v32);
				v35 = bsl_r(v34, splat(4294967295u32 as u32), v33);
				v24 = v35;
				break 'b4;
			}
		} else {
			v24 = splat(4294967295u32 as u32);
			break 'b4;
		}
	}
	return v24;
}

/// `atom_is`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ib55ab3c23b41a08d(cx: Cx, k: R<1>, a0: u64, a1: u32, a2: u64) -> bool {
	let mut v2: R<1>;
	let mut v8: R<1>;
	let mut v14: bool;
	let mut v16: u32;
	let mut v17: u64;
	let mut v19: u32;
	let mut v20: u32;
	let mut v23: i32;
	let mut v26: i32;
	let mut v29: u32;
	let mut v36: u32;
	let mut v34: u32;
	let mut v37: u32;
	let mut v38: u64;
	let mut v40: u64;
	let mut v41: u32;
	let mut v42: bool;
	let mut v57: bool;
	let mut v60: bool;
	let mut v44: u32;
	let mut v45: u32;
	let mut v46: R<1>;
	let mut v47: bool;
	let mut v50: R<1>;
	let mut v51: u32;
	let mut v52: u32;
	let mut v53: bool;
	let mut v54: R<1>;
	let mut v55: bool;
	let mut v64: u32;
	let mut v65: u32;
	let mut v66: R<1>;
	let mut v67: bool;
	let mut v70: R<1>;
	let mut v71: u32;
	let mut v72: bool;
	let mut v122: bool;
	let mut v125: bool;
	let mut v73: R<1>;
	let mut v74: bool;
	let mut v84: u8;
	let mut v85: u32;
	let mut v86: u32;
	let mut v109: u32;
	let mut v110: u32;
	let mut v111: bool;
	let mut v78: R<1>;
	let mut v94: R<1>;
	let mut v95: bool;
	let mut v115: bool;
	let mut v118: bool;
	let mut v96: R<1>;
	let mut v97: bool;
	let mut v99: u32;
	let mut v101: u32;
	'b3: {
		v2 = k;
		v8 = R([vdupq_n_u32(0); 1]);
		v14 = false;
		v16 = (((a0.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
		v17 = (((a0 as u64)) as *const u64).read_unaligned();
		v19 = (((a2.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
		v20 = v16.wrapping_add(88u32);
		v23 = (((v20 & ((!0u32)))) as i32);
		v26 = (((v17.wrapping_add(((v20 as u64))) as u64)) as *const i32).read_unaligned();
		v29 = (v23.wrapping_add(v26.wrapping_mul((1i64 as i32))) as u32);
		if ((a1 == 0u32)) {
			v36 = 0u32;
			break 'b3;
		} else {
			v34 = ida0d9d663afe4310(Cx { fp: cx.fp.wrapping_add(4096), ..cx }, v2, a0, a1.wrapping_sub(1u32));
			v36 = v34;
			break 'b3;
		}
	}
	'b6: {
		v37 = ida0d9d663afe4310(Cx { fp: cx.fp.wrapping_add(4096), ..cx }, v2, a0, a1);
		v38 = (cx.fp as u64).wrapping_add(2304);
		(((v38 as u64)) as *mut u32).write_unaligned(v19);
		v40 = (cx.fp as u64).wrapping_add(2560);
		v41 = i8d5d041ef7c9b27c(Cx { fp: cx.fp.wrapping_add(4096), ..cx }, v2, a2, v38, v40);
		v42 = (v41 != 0u32);
		if v42 {
			v57 = (v41 != 4294967295u32);
			v60 = v57;
			break 'b6;
		} else {
			v60 = v42;
			break 'b6;
		}
	}
	'b10: {
		if v60 {
			(v44, v45, v46, v47) = (v41, v36, v8, v14);
			'l9: loop {
				'b16: {
					if ((0u32 < v44)) {
						(v64, v65, v66, v67) = (v45, 0u32, v46, v47);
						'l15: loop {
							'b27: {
								'b22: {
									if ((v64 >= v37)) {
										break 'b22;
									} else {
										v84 = (((v17.wrapping_add(((v29.wrapping_add(v64) as u64))) as u64)) as *const u8).read_unaligned();
										v85 = (v84 as u32);
										v86 = (((v40 as u64)) as *const u32).read_unaligned();
										if ((v85 != ((v86.wrapping_shr(8u32.wrapping_mul(v65) as u32) & 255u32)))) {
											break 'b22;
										} else {
											(v94, v95) = (v66, v67);
											break 'b27;
										}
									}
								}
								v78 = orr_r(v66, v2);
								(v94, v95) = (v78, false);
								break 'b27;
							}
							v96 = bic_r(v2, v94);
							v97 = any(&v96);
							if v97 {
								v99 = v65.wrapping_add(1u32);
								v101 = if any(&v96) { v64.wrapping_add(1u32) } else { v64 };
								if v97 {
									if ((v99 < v44)) {
										(v64, v65, v66, v67) = (v101, v99, v94, v95);
										continue 'l15;
									} else {
										(v70, v71, v72) = (v94, v101, v95);
										break 'b16;
									}
								} else {
									(v70, v71, v72) = (v94, v101, v95);
									break 'b16;
								}
							} else {
								(v70, v71, v72) = (v94, v64, v95);
								break 'b16;
							}
						}
					} else {
						(v70, v71, v72) = (v46, v45, v47);
						break 'b16;
					}
				}
				v73 = bic_r(v2, v70);
				v74 = any(&v73);
				if v74 {
					'b28: {
						v109 = i8d5d041ef7c9b27c(Cx { fp: cx.fp.wrapping_add(4096), ..cx }, v73, a2, v38, v40);
						v110 = if any(&v73) { v109 } else { v44 };
						v111 = (v109 != 0u32);
						if v111 {
							v115 = if any(&v73) { ((v110 != 4294967295u32)) } else { v111 };
							v118 = v115;
							break 'b28;
						} else {
							v118 = v111;
							break 'b28;
						}
					}
					if v118 {
						(v44, v45, v46, v47) = (v110, v71, v70, v72);
						continue 'l9;
					} else {
						(v50, v51, v52, v53) = (v70, v110, v71, v72);
						break 'b10;
					}
				} else {
					(v50, v51, v52, v53) = (v70, v44, v71, v72);
					break 'b10;
				}
			}
		} else {
			(v50, v51, v52, v53) = (v8, v41, v36, v14);
			break 'b10;
		}
	}
	'b17: {
		v54 = bic_r(v2, v50);
		v55 = (v51 == 0u32);
		if v55 {
			v122 = (v52 == v37);
			v125 = v122;
			break 'b17;
		} else {
			v125 = v55;
			break 'b17;
		}
	}
	return (if any(&v54) { v125 } else { v53 });
}

/// `rx_out`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ib56fda9443dbee68(cx: Cx, k: R<1>, a0: R<2>, a1: R<1>) {
	let mut v3: R<1>;
	let mut v13: R<1>;
	let mut v14: R<1>;
	let mut v15: R<1>;
	let mut v16: bool;
	let mut v22: bool;
	let mut v25: R<1>;
	let mut v26: R<1>;
	let mut v27: R<1>;
	let mut v28: bool;
	let mut v37: bool;
	let mut v40: R<1>;
	let mut v41: R<1>;
	let mut v42: R<1>;
	let mut v43: bool;
	let mut v50: bool;
	'b3: {
		v3 = k;
		v13 = ceq_r(a1, splat(92u32 as u32));
		v14 = and_r(v3, v13);
		v15 = bic_r(v3, v13);
		v16 = any(&v14);
		if v16 {
			sta_u32(add64(a0, splat64(40u64 as u64)), v14, splat(1u32 as u32));
			break 'b3;
		} else {
			break 'b3;
		}
	}
	v22 = any(&v15);
	if v22 {
		'b8: {
			v25 = ceq_r(a1, splat(91u32 as u32));
			v26 = and_r(v15, v25);
			v27 = bic_r(v15, v25);
			v28 = any(&v26);
			if v28 {
				sta_u32(add64(a0, splat64(44u64 as u64)), v26, splat(1u32 as u32));
				sta_u32(add64(a0, splat64(40u64 as u64)), v26, splat(7u32 as u32));
				break 'b8;
			} else {
				break 'b8;
			}
		}
		v37 = any(&v27);
		if v37 {
			'b13: {
				v40 = ceq_r(a1, splat(40u32 as u32));
				v41 = and_r(v27, v40);
				v42 = bic_r(v27, v40);
				v43 = any(&v41);
				if v43 {
					sta_u32(add64(a0, splat64(40u64 as u64)), v41, splat(2u32 as u32));
					break 'b13;
				} else {
					break 'b13;
				}
			}
			v50 = any(&v42);
			if v50 {
				sta_u32(add64(a0, splat64(40u64 as u64)), v42, splat(0u32 as u32));
				return ;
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

/// `k0_pass_count_items_n`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ib63f34c5f15adb1f(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64) -> u32 {
	let mut v4: R<1>;
	let mut v10: u32;
	let mut v11: u64;
	let mut v12: u64;
	let mut v14: u64;
	let mut v16: u32;
	let mut v17: u64;
	let mut v19: u64;
	let mut v25: u32;
	v4 = k;
	v10 = (((a1.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	v11 = i11be2fa113c414de(Cx { fp: cx.fp.wrapping_add(9216), ..cx }, v4, a0, v10);
	v12 = (((a2 as u64)) as *const u64).read_unaligned();
	v14 = i11be2fa113c414de(Cx { fp: cx.fp.wrapping_add(15872), ..cx }, v4, a0, ((v12 as u32)));
	v16 = (((a1.wrapping_add(56u64) as u64)) as *const u32).read_unaligned();
	v17 = i11be2fa113c414de(Cx { fp: cx.fp.wrapping_add(9216), ..cx }, v4, a0, v16);
	v19 = (((v14.wrapping_add(328u64) as u64)) as *const u64).read_unaligned();
	v25 = (((v11.wrapping_add(((436u32.wrapping_add(4u32.wrapping_mul(((v19 as u32)))) as u64))) as u64)) as *const u32).read_unaligned();
	return v25;
}

/// `merge_segments_items`'s chunk of every lane.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ib642d1e5bff21eb2(cx: Cx) {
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
	i68d7df11abd44cf7(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64);
	return;
}

