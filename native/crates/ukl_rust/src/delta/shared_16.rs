//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, improper_ctypes_definitions, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use core::arch::aarch64::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::neon::w8::*;
use super::shared::*;

/// `ch_lower`, called.
#[inline(never)]
pub(super) unsafe extern "C" fn i30ce68047e0c01cd(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0_0: uint32x4_t, a0_1: uint32x4_t, a0_2: uint32x4_t, a0_3: uint32x4_t, a1_0: uint32x4_t, a1_1: uint32x4_t, a1_2: uint32x4_t, a1_3: uint32x4_t, a2_0: uint32x4_t, a2_1: uint32x4_t, a3_0: uint32x4_t, a3_1: uint32x4_t, a4_0: uint32x4_t, a4_1: uint32x4_t, a5_0: uint32x4_t, a5_1: uint32x4_t, a5_2: uint32x4_t, a5_3: uint32x4_t, a6_0: uint32x4_t, a6_1: uint32x4_t, a7_0: uint32x4_t, a7_1: uint32x4_t, a8: bool) -> R<2> {
	let k = R([k_0, k_1]);
	let a0 = R([a0_0, a0_1, a0_2, a0_3]);
	let a1 = R([a1_0, a1_1, a1_2, a1_3]);
	let a2 = R([a2_0, a2_1]);
	let a3 = R([a3_0, a3_1]);
	let a4 = R([a4_0, a4_1]);
	let a5 = R([a5_0, a5_1, a5_2, a5_3]);
	let a6 = R([a6_0, a6_1]);
	let a7 = R([a7_0, a7_1]);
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
	let mut v1591: u64;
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
	let mut v1590: u64;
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
	let mut v1352: R<2>;
	let mut v1353: bool;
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
	let mut v1403: R<2>;
	let mut v1405: R<2>;
	let mut v1406: R<2>;
	let mut v1409: R<2>;
	let mut v1410: R<2>;
	let mut v480: bool;
	let mut v483: R<2>;
	let mut v1411: R<2>;
	let mut v1412: bool;
	let mut v505: R<2>;
	let mut v503: R<2>;
	let mut v487: R<4>;
	let mut v488: R<2>;
	let mut v491: R<2>;
	let mut v492: R<2>;
	let mut v493: R<2>;
	let mut v498: R<2>;
	let mut v499: bool;
	let mut v1457: R<2>;
	let mut v1458: u32;
	let mut v1459: R<2>;
	let mut v1460: R<2>;
	let mut v1461: R<2>;
	let mut v506: R<2>;
	let mut v508: R<2>;
	let mut v509: u32;
	let mut v510: R<2>;
	let mut v511: R<2>;
	let mut v732: R<2>;
	let mut v733: R<2>;
	let mut v736: R<2>;
	let mut v1462: bool;
	let mut v512: bool;
	let mut v737: R<4>;
	let mut v738: R<4>;
	let mut v739: R<2>;
	let mut v740: R<4>;
	let mut v742: R<2>;
	let mut v743: R<4>;
	let mut v744: R<4>;
	let mut v745: R<4>;
	let mut v746: R<2>;
	let mut v748: R<2>;
	let mut v749: R<2>;
	let mut v750: bool;
	let mut v1471: R<2>;
	let mut v1472: R<2>;
	let mut v1473: bool;
	let mut v1464: R<2>;
	let mut v1465: R<2>;
	let mut v1466: R<2>;
	let mut v518: R<2>;
	let mut v522: R<2>;
	let mut v523: R<2>;
	let mut v524: bool;
	let mut v514: R<2>;
	let mut v752: R<4>;
	let mut v1592: u64;
	let mut v754: R<2>;
	let mut v756: R<2>;
	let mut v757: R<2>;
	let mut v758: R<2>;
	let mut v759: R<2>;
	let mut v760: R<2>;
	let mut v761: R<2>;
	let mut v762: R<2>;
	let mut v765: R<2>;
	let mut v766: R<2>;
	let mut v767: R<2>;
	let mut v768: R<2>;
	let mut v1477: R<2>;
	let mut v1479: R<2>;
	let mut v1480: R<2>;
	let mut v1481: R<2>;
	let mut v1482: R<2>;
	let mut v1483: R<2>;
	let mut v1484: bool;
	let mut v1467: R<2>;
	let mut v1468: bool;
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
	let mut v769: R<2>;
	let mut v770: R<2>;
	let mut v771: bool;
	let mut v1487: R<4>;
	let mut v1488: R<4>;
	let mut v1596: u64;
	let mut v1489: R<2>;
	let mut v1490: R<2>;
	let mut v1492: R<2>;
	let mut v1494: R<2>;
	let mut v1495: R<2>;
	let mut v1496: R<2>;
	let mut v1497: bool;
	let mut v1500: R<2>;
	let mut v1501: R<2>;
	let mut v1502: R<2>;
	let mut v1585: R<2>;
	let mut v1587: R<2>;
	let mut v536: R<2>;
	let mut v537: R<2>;
	let mut v538: R<2>;
	let mut v543: R<2>;
	let mut v544: bool;
	let mut v547: R<2>;
	let mut v596: bool;
	let mut v775: R<2>;
	let mut v776: R<2>;
	let mut v777: R<2>;
	let mut v778: R<2>;
	let mut v779: R<2>;
	let mut v780: R<2>;
	let mut v1506: R<4>;
	let mut v1507: R<2>;
	let mut v1509: R<2>;
	let mut v1510: R<2>;
	let mut v1511: R<2>;
	let mut v1512: R<2>;
	let mut v1513: R<2>;
	let mut v1514: R<2>;
	let mut v1520: R<2>;
	let mut v1521: R<2>;
	let mut v1524: R<2>;
	let mut v1525: R<2>;
	let mut v1526: R<2>;
	let mut v1527: R<2>;
	let mut v1503: R<2>;
	let mut v1504: bool;
	let mut v550: R<2>;
	let mut v551: R<2>;
	let mut v548: bool;
	let mut v607: R<2>;
	let mut v610: R<2>;
	let mut v611: R<2>;
	let mut v612: bool;
	let mut v598: R<2>;
	let mut v785: R<2>;
	let mut v788: R<2>;
	let mut v781: R<2>;
	let mut v782: bool;
	let mut v1529: R<2>;
	let mut v1530: R<2>;
	let mut v1531: R<2>;
	let mut v1532: R<2>;
	let mut v1533: R<2>;
	let mut v1535: R<2>;
	let mut v1536: R<2>;
	let mut v1537: R<2>;
	let mut v1538: R<2>;
	let mut v1539: R<2>;
	let mut v1540: bool;
	let mut v1576: u32;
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
	let mut v789: R<2>;
	let mut v790: R<2>;
	let mut v792: R<2>;
	let mut v793: R<2>;
	let mut v794: R<2>;
	let mut v795: R<2>;
	let mut v797: R<2>;
	let mut v798: R<2>;
	let mut v801: R<2>;
	let mut v803: R<2>;
	let mut v804: u32;
	let mut v805: R<2>;
	let mut v806: R<2>;
	let mut v807: R<2>;
	let mut v808: R<2>;
	let mut v809: R<2>;
	let mut v1349: u32;
	let mut v1544: R<2>;
	let mut v1560: R<4>;
	let mut v1561: R<4>;
	let mut v1568: R<4>;
	let mut v1569: R<4>;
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
	let mut v629: R<2>;
	let mut v632: R<2>;
	let mut v633: R<2>;
	let mut v634: R<2>;
	let mut v639: R<2>;
	let mut v640: bool;
	let mut v810: bool;
	let mut v577: R<2>;
	let mut v579: R<2>;
	let mut v580: R<2>;
	let mut v583: R<2>;
	let mut v643: R<2>;
	let mut v644: R<2>;
	let mut v647: R<2>;
	let mut v821: R<2>;
	let mut v822: R<2>;
	let mut v823: bool;
	let mut v812: R<2>;
	let mut v813: R<2>;
	let mut v814: R<2>;
	let mut v815: R<2>;
	let mut v816: R<2>;
	let mut v584: R<2>;
	let mut v585: R<2>;
	let mut v586: R<2>;
	let mut v587: R<2>;
	let mut v588: bool;
	let mut v648: R<4>;
	let mut v649: R<2>;
	let mut v651: R<2>;
	let mut v654: R<2>;
	let mut v655: R<2>;
	let mut v656: bool;
	let mut v826: R<4>;
	let mut v1593: u64;
	let mut v827: R<2>;
	let mut v828: R<2>;
	let mut v831: R<2>;
	let mut v832: R<2>;
	let mut v833: R<2>;
	let mut v834: R<2>;
	let mut v835: R<2>;
	let mut v836: bool;
	let mut v817: R<2>;
	let mut v818: bool;
	let mut v590: u32;
	let mut v658: R<2>;
	let mut v661: R<2>;
	let mut v662: u32;
	let mut v663: R<2>;
	let mut v839: R<2>;
	let mut v840: R<2>;
	let mut v841: R<2>;
	let mut v842: bool;
	let mut v845: R<2>;
	let mut v846: R<2>;
	let mut v866: R<2>;
	let mut v867: R<2>;
	let mut v868: bool;
	let mut v664: bool;
	let mut v848: R<4>;
	let mut v849: R<2>;
	let mut v851: R<2>;
	let mut v854: R<2>;
	let mut v871: R<2>;
	let mut v872: R<2>;
	let mut v875: R<2>;
	let mut v666: bool;
	let mut v855: R<2>;
	let mut v856: R<2>;
	let mut v857: R<2>;
	let mut v859: R<2>;
	let mut v860: R<2>;
	let mut v861: R<2>;
	let mut v863: u32;
	let mut v876: R<2>;
	let mut v877: bool;
	let mut v670: R<2>;
	let mut v673: R<2>;
	let mut v886: R<2>;
	let mut v887: u32;
	let mut v888: R<2>;
	let mut v881: R<2>;
	let mut v882: R<2>;
	let mut v883: R<2>;
	let mut v884: R<2>;
	let mut v674: R<2>;
	let mut v675: R<2>;
	let mut v676: bool;
	let mut v889: bool;
	let mut v681: R<2>;
	let mut v682: R<2>;
	let mut v683: R<2>;
	let mut v684: R<2>;
	let mut v685: R<2>;
	let mut v686: R<2>;
	let mut v687: bool;
	let mut v910: bool;
	let mut v891: R<2>;
	let mut v952: R<2>;
	let mut v953: R<2>;
	let mut v954: R<2>;
	let mut v955: bool;
	let mut v958: R<2>;
	let mut v959: R<2>;
	let mut v960: R<2>;
	let mut v961: R<2>;
	let mut v962: R<2>;
	let mut v692: R<2>;
	let mut v693: R<2>;
	let mut v694: R<2>;
	let mut v699: R<2>;
	let mut v700: bool;
	let mut v703: R<4>;
	let mut v914: R<2>;
	let mut v917: R<2>;
	let mut v892: R<2>;
	let mut v894: R<2>;
	let mut v895: R<2>;
	let mut v896: R<2>;
	let mut v897: R<2>;
	let mut v898: R<2>;
	let mut v899: R<2>;
	let mut v901: R<2>;
	let mut v902: R<2>;
	let mut v903: R<2>;
	let mut v904: R<2>;
	let mut v905: R<2>;
	let mut v906: R<2>;
	let mut v907: R<2>;
	let mut v908: R<2>;
	let mut v969: R<2>;
	let mut v970: R<2>;
	let mut v971: R<2>;
	let mut v972: R<2>;
	let mut v973: R<2>;
	let mut v974: R<2>;
	let mut v975: R<2>;
	let mut v977: R<2>;
	let mut v979: R<2>;
	let mut v980: R<2>;
	let mut v982: R<2>;
	let mut v983: R<2>;
	let mut v986: R<2>;
	let mut v987: R<2>;
	let mut v988: R<2>;
	let mut v989: R<2>;
	let mut v990: R<2>;
	let mut v963: R<2>;
	let mut v964: R<2>;
	let mut v965: bool;
	let mut v722: R<2>;
	let mut v723: R<2>;
	let mut v726: R<2>;
	let mut v704: R<4>;
	let mut v709: R<2>;
	let mut v711: R<2>;
	let mut v713: R<2>;
	let mut v716: R<2>;
	let mut v717: R<2>;
	let mut v718: R<2>;
	let mut v719: R<2>;
	let mut v720: bool;
	let mut v918: R<2>;
	let mut v919: R<2>;
	let mut v920: bool;
	let mut v991: bool;
	let mut v1039: R<2>;
	let mut v1042: R<2>;
	let mut v1043: R<2>;
	let mut v1044: bool;
	let mut v727: R<4>;
	let mut v729: u32;
	let mut v926: R<4>;
	let mut v927: R<2>;
	let mut v929: R<2>;
	let mut v930: R<2>;
	let mut v931: R<2>;
	let mut v932: bool;
	let mut v993: R<2>;
	let mut v996: R<2>;
	let mut v997: R<2>;
	let mut v998: R<2>;
	let mut v999: bool;
	let mut v1048: R<2>;
	let mut v1049: R<2>;
	let mut v1050: bool;
	let mut v1053: R<2>;
	let mut v1054: R<2>;
	let mut v935: R<2>;
	let mut v938: R<2>;
	let mut v941: R<2>;
	let mut v1002: R<2>;
	let mut v1003: R<2>;
	let mut v1004: bool;
	let mut v1007: R<2>;
	let mut v1106: R<2>;
	let mut v1107: R<2>;
	let mut v1109: R<2>;
	let mut v1110: R<2>;
	let mut v1112: R<2>;
	let mut v1113: R<2>;
	let mut v1117: R<2>;
	let mut v1120: R<2>;
	let mut v1064: R<4>;
	let mut v1077: R<4>;
	let mut v1079: R<2>;
	let mut v1087: R<4>;
	let mut v1088: R<4>;
	let mut v1095: R<4>;
	let mut v1208: R<2>;
	let mut v1209: u32;
	let mut v1210: R<2>;
	let mut v942: R<2>;
	let mut v943: R<2>;
	let mut v944: R<2>;
	let mut v945: R<2>;
	let mut v946: bool;
	let mut v1023: R<2>;
	let mut v1024: R<2>;
	let mut v1025: R<2>;
	let mut v1026: bool;
	let mut v1029: R<2>;
	let mut v1010: R<2>;
	let mut v1011: R<2>;
	let mut v1012: R<2>;
	let mut v1013: R<2>;
	let mut v1016: R<2>;
	let mut v1018: R<2>;
	let mut v1019: R<2>;
	let mut v1021: R<2>;
	let mut v1122: R<2>;
	let mut v1123: R<2>;
	let mut v1124: bool;
	let mut v1211: bool;
	let mut v948: u32;
	let mut v1032: R<2>;
	let mut v1033: R<2>;
	let mut v1036: R<2>;
	let mut v1030: R<2>;
	let mut v1126: R<4>;
	let mut v1594: u64;
	let mut v1127: R<2>;
	let mut v1129: R<2>;
	let mut v1130: R<2>;
	let mut v1131: bool;
	let mut v1134: R<2>;
	let mut v1230: R<2>;
	let mut v1231: R<2>;
	let mut v1232: bool;
	let mut v1213: R<2>;
	let mut v1037: R<2>;
	let mut v1141: R<4>;
	let mut v1142: R<2>;
	let mut v1144: R<2>;
	let mut v1145: R<2>;
	let mut v1146: bool;
	let mut v1136: R<2>;
	let mut v1137: R<2>;
	let mut v1138: R<2>;
	let mut v1139: bool;
	let mut v1235: R<4>;
	let mut v1595: u64;
	let mut v1236: R<2>;
	let mut v1237: R<2>;
	let mut v1239: R<2>;
	let mut v1243: R<4>;
	let mut v1246: R<2>;
	let mut v1247: R<2>;
	let mut v1248: bool;
	let mut v1223: R<2>;
	let mut v1225: R<2>;
	let mut v1226: R<2>;
	let mut v1227: R<2>;
	let mut v1154: R<2>;
	let mut v1156: R<2>;
	let mut v1157: R<2>;
	let mut v1158: R<2>;
	let mut v1159: R<2>;
	let mut v1160: bool;
	let mut v1187: R<2>;
	let mut v1190: R<2>;
	let mut v1251: R<4>;
	let mut v1252: R<2>;
	let mut v1253: R<2>;
	let mut v1256: R<2>;
	let mut v1257: R<2>;
	let mut v1258: R<2>;
	let mut v1259: R<2>;
	let mut v1264: R<4>;
	let mut v1265: R<2>;
	let mut v1266: R<2>;
	let mut v1267: bool;
	let mut v1270: R<2>;
	let mut v1271: R<2>;
	let mut v1164: R<2>;
	let mut v1166: R<2>;
	let mut v1167: R<2>;
	let mut v1169: R<2>;
	let mut v1170: R<2>;
	let mut v1172: R<2>;
	let mut v1173: R<2>;
	let mut v1178: R<2>;
	let mut v1181: R<2>;
	let mut v1191: bool;
	let mut v1310: R<2>;
	let mut v1311: R<2>;
	let mut v1312: R<2>;
	let mut v1313: R<2>;
	let mut v1314: R<2>;
	let mut v1315: R<2>;
	let mut v1316: bool;
	let mut v1272: R<2>;
	let mut v1274: R<2>;
	let mut v1277: R<2>;
	let mut v1278: R<2>;
	let mut v1281: R<2>;
	let mut v1293: R<4>;
	let mut v1294: R<4>;
	let mut v1301: R<4>;
	let mut v1302: R<4>;
	let mut v1307: R<2>;
	let mut v1308: bool;
	let mut v1182: R<2>;
	let mut v1183: R<2>;
	let mut v1184: R<2>;
	let mut v1197: R<2>;
	let mut v1198: R<2>;
	let mut v1199: R<2>;
	let mut v1200: R<2>;
	let mut v1201: R<2>;
	let mut v1202: R<2>;
	let mut v1203: R<2>;
	let mut v1320: R<2>;
	let mut v1323: R<2>;
	let mut v1324: R<2>;
	let mut v1325: R<2>;
	let mut v1326: bool;
	let mut v1346: u32;
	let mut v1329: R<2>;
	let mut v1332: R<2>;
	let mut v1333: bool;
	let mut v1336: R<2>;
	let mut v1337: R<2>;
	let mut v1340: R<2>;
	let mut v1343: R<2>;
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
			v75 = i0f3684e343706a13(cx, fp.wrapping_add(20480), v24[0], v24[1], a0[0], a0[1], a0[2], a0[3], a2[0], a2[1]);
			v77 = ceq_r(v75, splat(4294967295u32 as u32));
			v78 = and_r(v24, v77);
			v79 = bic_r(v24, v78);
			v80 = any(&v79);
			if v80 {
				v86 = add64(a0, splat64(176u64 as u64));
				v87 = lda_u32(v86, v79);
				v88 = { let c0: R<2> = splat(0u32 as u32); i5157ee72f11176f6(cx, fp.wrapping_add(20480), v79[0], v79[1], a0[0], a0[1], a0[2], a0[3], v87[0], v87[1], a2[0], a2[1], c0[0], c0[1]) };
				v89 = lda_u32(v86, v79);
				v90 = { let c0: R<2> = splat(1u32 as u32); i5157ee72f11176f6(cx, fp.wrapping_add(20480), v79[0], v79[1], a0[0], a0[1], a0[2], a0[3], v89[0], v89[1], a2[0], a2[1], c0[0], c0[1]) };
				v91 = lda_u32(v86, v79);
				v92 = { let c0: R<2> = splat(2u32 as u32); i5157ee72f11176f6(cx, fp.wrapping_add(20480), v79[0], v79[1], a0[0], a0[1], a0[2], a0[3], v91[0], v91[1], a2[0], a2[1], c0[0], c0[1]) };
				v93 = id2981126d5e5b84c(cx, fp.wrapping_add(20480), v79[0], v79[1], a0[0], a0[1], a0[2], a0[3], a1[0], a1[1], a1[2], a1[3], v88[0], v88[1], v88[2], v88[3], v90[0], v90[1], v90[2], v90[3]);
				v95 = lda_u32(add64(a1, splat64(436u64 as u64)), v79);
				v96 = cat_w(v95, R([vdupq_n_u32(0); 2]));
				v98 = lda_u32(add64(a1, splat64(432u64 as u64)), v79);
				v99 = cat_w(v98, R([vdupq_n_u32(0); 2]));
				v101 = lda_u32(add64(a1, splat64(440u64 as u64)), v79);
				v102 = cat_w(v101, R([vdupq_n_u32(0); 2]));
				v103 = fla((fp as u64).wrapping_add(12544), 4);
				v1591 = (fp as u64).wrapping_add(12544);
				v104 = { let c0: R<2> = splat(if true { u32::MAX } else { 0 }); let c1: R<4> = splat64((0i64 as i64) as u64); let c2: R<4> = splat64((0i64 as i64) as u64); i665104bccc086811(cx, fp.wrapping_add(20480), v79[0], v79[1], a0[0], a0[1], a0[2], a0[3], v88[0], v88[1], v88[2], v88[3], v90[0], v90[1], v90[2], v90[3], c0[0], c0[1], c1[0], c1[1], c1[2], c1[3], c2[0], c2[1], c2[2], c2[3]) };
				{ let v = v104; { let o: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(12544)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let w: R<2> = bsl_r(v79, v, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(12544)).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } }
				(v108, v109, v110, v111, v112, v113, v114, v115) = (v79, splat64((0i64 as i64) as u64), splat64((0i64 as i64) as u64), splat(if true { u32::MAX } else { 0 }), splat(0u32 as u32), splat(4294967295u32 as u32), splat(0u32 as u32), splat(4294967295u32 as u32));
				'l6: loop {
					'b11: {
						v116 = any(&v108);
						if v116 {
							v154 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(12544)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) };
							v156 = cne_r(v154, splat(4294967295u32 as u32));
							v157 = and_r(v108, v156);
							v158 = any(&v157);
							if v158 {
								v161 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(12544)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) };
								v162 = add64(a0, splat64(180u64 as u64));
								v163 = lda_u32(v162, v157);
								v164 = { let c0: R<2> = splat(2u32 as u32); i5157ee72f11176f6(cx, fp.wrapping_add(28160), v157[0], v157[1], a0[0], a0[1], a0[2], a0[3], v163[0], v163[1], v161[0], v161[1], c0[0], c0[1]) };
								v165 = bsl_w(v157, v164, v109);
								v166 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(12544)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) };
								v167 = lda_u32(v162, v157);
								v168 = { let c0: R<2> = splat(3u32 as u32); i5157ee72f11176f6(cx, fp.wrapping_add(28160), v157[0], v157[1], a0[0], a0[1], a0[2], a0[3], v167[0], v167[1], v166[0], v166[1], c0[0], c0[1]) };
								v169 = bsl_w(v157, v168, v110);
								v170 = bsl_r(v157, splat(if false { u32::MAX } else { 0 }), v111);
								v171 = lda_u32(v162, v157);
								v172 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(12544)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) };
								v173 = { let c0: R<2> = splat(4u32 as u32); i5157ee72f11176f6(cx, fp.wrapping_add(20480), v157[0], v157[1], a0[0], a0[1], a0[2], a0[3], v171[0], v171[1], v172[0], v172[1], c0[0], c0[1]) };
								v174 = ie5ca439ba5c105a0(cx, fp.wrapping_add(20480), v157[0], v157[1], a1[0], a1[1], a1[2], a1[3], v173[0], v173[1], v173[2], v173[3]);
								v176 = ceq_r(v174, R([vdupq_n_u32(0); 2]));
								v177 = and_r(v157, v176);
								v179 = bsl_r(v177, add_r(v112, splat(1u32 as u32)), v112);
								v180 = cgt_r(a3, splat(0u32 as u32));
								v183 = and_r(v180, ceq_r(v179, a3));
								v184 = and_r(v177, v183);
								v185 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(12544)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) };
								v186 = bsl_r(v184, v185, v113);
								v187 = bsl_r(v184, v114, v115);
								v189 = bsl_r(v157, add_r(v114, splat(1u32 as u32)), v114);
								v190 = bic_r(v157, v78);
								v191 = any(&v190);
								if v191 {
									v194 = i665104bccc086811(cx, fp.wrapping_add(20480), v190[0], v190[1], a0[0], a0[1], a0[2], a0[3], v88[0], v88[1], v88[2], v88[3], v90[0], v90[1], v90[2], v90[3], v170[0], v170[1], v165[0], v165[1], v165[2], v165[3], v169[0], v169[1], v169[2], v169[3]);
									{ let v = v194; { let o: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(12544)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let w: R<2> = bsl_r(v190, v, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(12544)).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } }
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
						v127 = { let c0: R<4> = splat64(v126 as u64); let c1: R<4> = splat64(v126 as u64); i1cc94d027e953db4(cx, fp.wrapping_add(20480), v79[0], v79[1], a0[0], a0[1], a0[2], a0[3], v88[0], v88[1], v88[2], v88[3], v90[0], v90[1], v90[2], v90[3], c0[0], c0[1], c0[2], c0[3], c1[0], c1[1], c1[2], c1[3]) };
						v130 = add64(a1, cat_w(add_r(a4, splat(0u32 as u32)), R([vdupq_n_u32(0); 2])));
						sta_u32_o(v130, v79, (lo::<2, 4>(v88)));
						v135 = add64(a1, cat_w(add_r(a4, splat(4u32 as u32)), R([vdupq_n_u32(0); 2])));
						sta_u32_o(v135, v79, (lo::<2, 4>(v90)));
						v140 = add64(a1, cat_w(add_r(a4, splat(8u32 as u32)), R([vdupq_n_u32(0); 2])));
						v141 = lo::<2, 4>(v92);
						sta_u32_o(v140, v79, v141);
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
								v200 = i1ebb8456e237faa6(cx, fp.wrapping_add(28672), v151[0], v151[1], a0[0], a0[1], a0[2], a0[3], v199, 0u32, v88[0], v88[1], v88[2], v88[3]);
								v202 = ceq_r(v200, splat(4294967295u32 as u32));
								v203 = bic_r(v151, v202);
								v204 = any(&v203);
								if v204 {
									v254 = lda_u32(v146, v203);
									v255 = { let c0: R<2> = splat(1u32 as u32); i5157ee72f11176f6(cx, fp.wrapping_add(28672), v203[0], v203[1], a0[0], a0[1], a0[2], a0[3], v254[0], v254[1], v200[0], v200[1], c0[0], c0[1]) };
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
						sta_u32_o(v145, v79, v207);
						sta_u32_o(add64(a1, cat_w(add_r(a4, splat(16u32 as u32)), R([vdupq_n_u32(0); 2]))), v79, v119);
						v215 = add64(a1, cat_w(add_r(a4, splat(20u32 as u32)), R([vdupq_n_u32(0); 2])));
						v216 = v93;
						v217 = bic_r(v79, v216);
						v218 = v125;
						v219 = bic_r(v217, v218);
						sta_u32_o(v215, v79, bsl_r(v217, bsl_r(v219, splat(1u32 as u32), splat(2u32 as u32)), splat(0u32 as u32)));
						v225 = add64(a1, cat_w(add_r(a4, splat(24u32 as u32)), R([vdupq_n_u32(0); 2])));
						v226 = bic_r(v79, v218);
						sta_u32_o(v225, v79, add_r(v120, bsl_r(v226, splat(0u32 as u32), splat(1u32 as u32))));
						v232 = add64(a1, cat_w(add_r(a4, splat(28u32 as u32)), R([vdupq_n_u32(0); 2])));
						sta_u32(v232, v79, splat(0u32 as u32));
						sta_u32_o(add64(a1, cat_w(add_r(a4, splat(32u32 as u32)), R([vdupq_n_u32(0); 2]))), v79, v127);
						sta_u32_o(add64(a1, cat_w(add_r(a4, splat(36u32 as u32)), R([vdupq_n_u32(0); 2]))), v79, a2);
						sta_u32_o(add64(a1, cat_w(add_r(a4, splat(40u32 as u32)), R([vdupq_n_u32(0); 2]))), v79, a3);
						sta_u32_o(add64(a1, cat_w(add_r(a4, splat(44u32 as u32)), R([vdupq_n_u32(0); 2]))), v79, splat(0u32 as u32));
						{ let v = splat(0u32 as u32); { let o: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(12544)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let w: R<2> = bsl_r(v79, v, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(12544)).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } }
						v251 = and_r(v79, v218);
						v252 = any(&v251);
						if v252 {
							sta_u32_o(add64(a1, cat_w(add_r(a4, splat(48u32 as u32)), R([vdupq_n_u32(0); 2]))), v251, splat(7u32 as u32));
							sta_u32_o(add64(a1, cat_w(add_r(a4, splat(52u32 as u32)), R([vdupq_n_u32(0); 2]))), v251, v141);
							sta_u32_o(add64(a1, cat_w(add_r(a4, splat(56u32 as u32)), R([vdupq_n_u32(0); 2]))), v251, v127);
							sta_u32_o(add64(a1, cat_w(add_r(a4, splat(60u32 as u32)), R([vdupq_n_u32(0); 2]))), v251, splat(511u32 as u32));
							sta_u32_o(add64(a1, cat_w(add_r(a4, splat(64u32 as u32)), R([vdupq_n_u32(0); 2]))), v251, splat(4294967295u32 as u32));
							sta_u32_o(add64(a1, cat_w(add_r(a4, splat(68u32 as u32)), R([vdupq_n_u32(0); 2]))), v251, splat(4294967295u32 as u32));
							sta_u32_o(add64(a1, cat_w(add_r(a4, splat(72u32 as u32)), R([vdupq_n_u32(0); 2]))), v251, splat(0u32 as u32));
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
												v320 = { let c0: R<4> = splat64(v126 as u64); let c1: R<4> = splat64(v126 as u64); let c2: R<4> = splat64(((v301 as i64)) as u64); i09e699a444b4ff23(cx, fp.wrapping_add(20480), v315[0], v315[1], a0[0], a0[1], a0[2], a0[3], v88[0], v88[1], v88[2], v88[3], v90[0], v90[1], v90[2], v90[3], c0[0], c0[1], c0[2], c0[3], c1[0], c1[1], c1[2], c1[3], c2[0], c2[1], c2[2], c2[3]) };
												v322 = ceq_r(v320, splat(4294967295u32 as u32));
												v323 = and_r(v315, v322);
												v324 = bsl_r(v323, splat(8u32 as u32), v302);
												v325 = orr_r(v303, v323);
												v326 = bic_r(v315, v325);
												v327 = any(&v326);
												if v327 {
													'b46: {
														v330 = cat_w(v320, R([vdupq_n_u32(0); 2]));
														v331 = fla((fp as u64).wrapping_add(14080), 4);
														v1590 = (fp as u64).wrapping_add(14080);
														v332 = i924b10431c15183a(cx, fp.wrapping_add(20480), v326[0], v326[1], a0[0], a0[1], a0[2], a0[3], v88[0], v88[1], v88[2], v88[3], v330[0], v330[1], v330[2], v330[3], v1590);
														v334 = 20u32.wrapping_add(4u32.wrapping_mul(v301));
														v338 = add64(a1, cat_w(add_r(a4, splat(4u32.wrapping_mul(v334) as u32)), R([vdupq_n_u32(0); 2])));
														sta_u32(v338, v326, splat(0u32 as u32));
														v341 = ceq_r(v332, splat(1u32 as u32));
														v342 = and_r(v326, v341);
														v343 = bic_r(v326, v341);
														v344 = any(&v342);
														if v344 {
															v353 = { let lo: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(14080)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let hi: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(14080)).wrapping_add(128) as *const u32).add(4 * r)); r += 1; } R(_o) }; { let mut _o = [Z; 4]; let mut r = 0usize; while r < 4 { _o[r] = if r < 2 { lo.0[r] } else { hi.0[r - 2] }; r += 1; } R(_o) } };
															v354 = { let c0: R<2> = splat(v334 as u32); ib0f11a9e51c19e3c(cx, fp.wrapping_add(20480), v342[0], v342[1], a1[0], a1[1], a1[2], a1[3], a4[0], a4[1], c0[0], c0[1], v353[0], v353[1], v353[2], v353[3]) };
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
														v411 = { let lo: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(14080)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let hi: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(14080)).wrapping_add(128) as *const u32).add(4 * r)); r += 1; } R(_o) }; { let mut _o = [Z; 4]; let mut r = 0usize; while r < 4 { _o[r] = if r < 2 { lo.0[r] } else { hi.0[r - 2] }; r += 1; } R(_o) } };
														sta_u32(v410, v383, (lo::<2, 4>(v411)));
														v418 = add64(a1, cat_w(add_r(a4, splat(4u32.wrapping_mul(v334.wrapping_add(3u32)) as u32)), R([vdupq_n_u32(0); 2])));
														v419 = { let lo: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(14080)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let hi: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(14080)).wrapping_add(128) as *const u32).add(4 * r)); r += 1; } R(_o) }; { let mut _o = [Z; 4]; let mut r = 0usize; while r < 4 { _o[r] = if r < 2 { lo.0[r] } else { hi.0[r - 2] }; r += 1; } R(_o) } };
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
									sta_u32_o(add64(a1, cat_w(add_r(a4, splat(76u32 as u32)), R([vdupq_n_u32(0); 2]))), v310, v308);
									v436 = bsl_r(v310, add_r(splat(12u32 as u32), add_r(splat(8u32 as u32), mul_r(splat(4u32 as u32), v127))), splat(12u32 as u32));
									{ let v = splat(1u32 as u32); { let o: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(12544)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let w: R<2> = bsl_r(v310, v, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(12544)).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } }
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
																			v550 = { let c0: R<2> = splat(v509 as u32); i7d571530133afbc9(cx, fp.wrapping_add(29184), v538[0], v538[1], a0[0], a0[1], a0[2], a0[3], v88[0], v88[1], v88[2], v88[3], v90[0], v90[1], v90[2], v90[3], c0[0], c0[1]) };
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
																				v567 = { let c0: R<2> = splat(if true { u32::MAX } else { 0 }); let c1: R<4> = splat64((0i64 as i64) as u64); let c2: R<4> = splat64((0i64 as i64) as u64); i665104bccc086811(cx, fp.wrapping_add(20480), v530[0], v530[1], a0[0], a0[1], a0[2], a0[3], v88[0], v88[1], v88[2], v88[3], v90[0], v90[1], v90[2], v90[3], c0[0], c0[1], c1[0], c1[1], c1[2], c1[3], c2[0], c2[1], c2[2], c2[3]) };
																				v576 = v567;
																				break 'b126;
																			} else {
																				v569 = add64(a0, splat64(180u64 as u64));
																				v570 = lda_u32(v569, v530);
																				v571 = { let c0: R<2> = splat(2u32 as u32); i5157ee72f11176f6(cx, fp.wrapping_add(28160), v530[0], v530[1], a0[0], a0[1], a0[2], a0[3], v570[0], v570[1], v511[0], v511[1], c0[0], c0[1]) };
																				v572 = lda_u32(v569, v530);
																				v573 = { let c0: R<2> = splat(3u32 as u32); i5157ee72f11176f6(cx, fp.wrapping_add(28160), v530[0], v530[1], a0[0], a0[1], a0[2], a0[3], v572[0], v572[1], v511[0], v511[1], c0[0], c0[1]) };
																				v574 = { let c0: R<2> = splat(if false { u32::MAX } else { 0 }); i665104bccc086811(cx, fp.wrapping_add(20480), v530[0], v530[1], a0[0], a0[1], a0[2], a0[3], v88[0], v88[1], v88[2], v88[3], v90[0], v90[1], v90[2], v90[3], c0[0], c0[1], v571[0], v571[1], v571[2], v571[3], v573[0], v573[1], v573[2], v573[3]) };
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
																		v579 = i7361c37fcd4dc2ef(cx, fp.wrapping_add(20480), v564[0], v564[1], a0[0], a0[1], a0[2], a0[3], a1[0], a1[1], a1[2], a1[3], a4[0], a4[1], v446[0], v446[1], v88[0], v88[1], v88[2], v88[3], v90[0], v90[1], v90[2], v90[3], a5[0], a5[1], a5[2], a5[3], a7[0], a7[1], v509, v558[0], v558[1], v93[0], v93[1], v125[0], v125[1], v92[0], v92[1], v92[2], v92[3]);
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
																v629 = cne_r(a7, splat(4294967295u32 as u32));
																v632 = and_r(v629, clt_r(v598, splat(64u32 as u32)));
																v633 = and_r(v604, v632);
																v634 = bic_r(v604, v632);
																v639 = lda_u32(add64(a5, cat_w(add_r(a7, mul_r(splat(4u32 as u32), v598)), R([vdupq_n_u32(0); 2]))), v633);
																v640 = any(&v634);
																if v640 {
																	v643 = i7d571530133afbc9(cx, fp.wrapping_add(29184), v634[0], v634[1], a0[0], a0[1], a0[2], a0[3], v88[0], v88[1], v88[2], v88[3], v90[0], v90[1], v90[2], v90[3], v598[0], v598[1]);
																	v644 = bsl_r(v634, v643, v639);
																	v647 = v644;
																	break 'b134;
																} else {
																	v647 = v639;
																	break 'b134;
																}
															}
															v648 = i35b2225b60248ef7(cx, fp.wrapping_add(20480), v604[0], v604[1], a0[0], a0[1], a0[2], a0[3], a5[0], a5[1], a5[2], a5[3], a7[0], a7[1], v598[0], v598[1], v647[0], v647[1]);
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
																				v681 = lda_u8(add64(a5, cat_w(add_r(a6, splat(v662 as u32)), R([vdupq_n_u32(0); 2]))), v675);
																				v682 = v681;
																				v683 = clt_r(v682, v120);
																				v684 = v683;
																				v685 = and_r(v675, v684);
																				v686 = bic_r(v675, v684);
																				v687 = any(&v685);
																				if v687 {
																					'b186: {
																						v692 = and_r(v629, clt_r(v682, splat(64u32 as u32)));
																						v693 = and_r(v685, v692);
																						v694 = bic_r(v685, v692);
																						v699 = lda_u32(add64(a5, cat_w(add_r(a7, mul_r(splat(4u32 as u32), v682)), R([vdupq_n_u32(0); 2]))), v693);
																						v700 = any(&v694);
																						if v700 {
																							v722 = i7d571530133afbc9(cx, fp.wrapping_add(29184), v694[0], v694[1], a0[0], a0[1], a0[2], a0[3], v88[0], v88[1], v88[2], v88[3], v90[0], v90[1], v90[2], v90[3], v682[0], v682[1]);
																							v723 = bsl_r(v694, v722, v699);
																							v726 = v723;
																							break 'b186;
																						} else {
																							v726 = v699;
																							break 'b186;
																						}
																					}
																					v727 = i35b2225b60248ef7(cx, fp.wrapping_add(20480), v685[0], v685[1], a0[0], a0[1], a0[2], a0[3], a5[0], a5[1], a5[2], a5[3], a7[0], a7[1], v682[0], v682[1], v726[0], v726[1]);
																					v703 = v727;
																					break 'b181;
																				} else {
																					v703 = splat64(v43 as u64);
																					break 'b181;
																				}
																			}
																			v704 = bsl_w(v686, v96, v703);
																			v709 = and_r(v683, eq64(and_r(shrv64(v445, and_r(lo::<2, 4>(cat_w(v681, R([vdupq_n_u32(0); 2]))), splat(63))), splat64(1u64 as u64)), splat64(0u64 as u64)));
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
											v487 = bsl_w(v462, orr_r(v445, shlv64(splat64(1u64 as u64), and_r(lo::<2, 4>(cat_w(v483, R([vdupq_n_u32(0); 2]))), splat(63)))), v445);
											v488 = cne_r(a7, splat(4294967295u32 as u32));
											v491 = and_r(v488, clt_r(v483, splat(64u32 as u32)));
											v492 = and_r(v462, v491);
											v493 = bic_r(v462, v491);
											v498 = lda_u32(add64(a5, cat_w(add_r(a7, mul_r(splat(4u32 as u32), v483)), R([vdupq_n_u32(0); 2]))), v492);
											v499 = any(&v493);
											if v499 {
												v732 = i7d571530133afbc9(cx, fp.wrapping_add(29184), v493[0], v493[1], a0[0], a0[1], a0[2], a0[3], v88[0], v88[1], v88[2], v88[3], v90[0], v90[1], v90[2], v90[3], v483[0], v483[1]);
												v733 = bsl_r(v493, v732, v498);
												v736 = v733;
												break 'b71;
											} else {
												v736 = v498;
												break 'b71;
											}
										}
										'b84: {
											v737 = fla((fp as u64).wrapping_add(14080), 4);
											v738 = add64(a0, splat64(180u64 as u64));
											v739 = lda_u32(v738, v462);
											v740 = { let c0: R<2> = splat(2u32 as u32); i5157ee72f11176f6(cx, fp.wrapping_add(28160), v462[0], v462[1], a0[0], a0[1], a0[2], a0[3], v739[0], v739[1], v736[0], v736[1], c0[0], c0[1]) };
											{ let v: R<4> = v740; let lo: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = v.0[r]; r += 1; } R(_o) }; let hi: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = v.0[r + 2]; r += 1; } R(_o) }; { let o: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(14080)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let w: R<2> = bsl_r(v462, lo, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(14080)).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } { let o: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(14080)).wrapping_add(128) as *const u32).add(4 * r)); r += 1; } R(_o) }; let w: R<2> = bsl_r(v462, hi, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(14080)).wrapping_add(128) as *mut u32).add(4 * r), w.0[r]); } } }
											v742 = lda_u32(v738, v462);
											v743 = { let c0: R<2> = splat(3u32 as u32); i5157ee72f11176f6(cx, fp.wrapping_add(28160), v462[0], v462[1], a0[0], a0[1], a0[2], a0[3], v742[0], v742[1], v736[0], v736[1], c0[0], c0[1]) };
											v744 = i35b2225b60248ef7(cx, fp.wrapping_add(20480), v462[0], v462[1], a0[0], a0[1], a0[2], a0[3], a5[0], a5[1], a5[2], a5[3], a7[0], a7[1], v483[0], v483[1], v736[0], v736[1]);
											v745 = i678639019a4d11b5(cx, fp.wrapping_add(20480), v462[0], v462[1], a0[0], a0[1], a0[2], a0[3], a5[0], a5[1], a5[2], a5[3], a7[0], a7[1], v483[0], v483[1], v736[0], v736[1]);
											v746 = i4bb68cdb645656b5(cx, fp.wrapping_add(20480), v462[0], v462[1], a0[0], a0[1], a0[2], a0[3], v88[0], v88[1], v88[2], v88[3], v90[0], v90[1], v90[2], v90[3], a5[0], a5[1], a5[2], a5[3], a7[0], a7[1], v483[0], v483[1], v736[0], v736[1]);
											v748 = eq64(v744, v102);
											v749 = and_r(v462, v748);
											v750 = any(&v749);
											if v750 {
												v752 = fla((fp as u64).wrapping_add(15360), 4);
												v1592 = (fp as u64).wrapping_add(15360);
												{ let v = v446; { let o: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(15360)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let w: R<2> = bsl_r(v749, v, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(15360)).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } }
												v754 = iae1eb8749465484f(cx, fp.wrapping_add(20480), v749[0], v749[1], a0[0], a0[1], a0[2], a0[3], a1[0], a1[1], a1[2], a1[3], a4[0], a4[1], v446[0], v446[1], v88[0], v88[1], v88[2], v88[3], v90[0], v90[1], v90[2], v90[3], a5[0], a5[1], a5[2], a5[3], a7[0], a7[1], v483[0], v483[1], v736[0], v736[1], v1591, v1592);
												v756 = cne_r(v754, splat(0u32 as u32));
												v757 = and_r(v749, v756);
												v758 = bsl_r(v757, v754, v448);
												v759 = orr_r(v447, v757);
												v760 = bic_r(v749, v759);
												v761 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(15360)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) };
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
																	v826 = fla((fp as u64).wrapping_add(16640), 4);
																	v1593 = (fp as u64).wrapping_add(16640);
																	v827 = { let c0: R<2> = splat(v804 as u32); i2381b0153df98804(cx, fp.wrapping_add(20480), v822[0], v822[1], a0[0], a0[1], a0[2], a0[3], a1[0], a1[1], a1[2], a1[3], v88[0], v88[1], v88[2], v88[3], v90[0], v90[1], v90[2], v90[3], a5[0], a5[1], a5[2], a5[3], a7[0], a7[1], v483[0], v483[1], v736[0], v736[1], c0[0], c0[1], v1593) };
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
																				v848 = { let lo: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(16640)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let hi: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(16640)).wrapping_add(128) as *const u32).add(4 * r)); r += 1; } R(_o) }; { let mut _o = [Z; 4]; let mut r = 0usize; while r < 4 { _o[r] = if r < 2 { lo.0[r] } else { hi.0[r - 2] }; r += 1; } R(_o) } };
																				v849 = ib0f11a9e51c19e3c(cx, fp.wrapping_add(20480), v841[0], v841[1], a1[0], a1[1], a1[2], a1[3], a4[0], a4[1], v767[0], v767[1], v848[0], v848[1], v848[2], v848[3]);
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
																v871 = i6e568d29ed083069(cx, fp.wrapping_add(20480), v867[0], v867[1], a1[0], a1[1], a1[2], a1[3], v745[0], v745[1], v745[2], v745[3], v746[0], v746[1]);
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
																				'b202: {
																					v926 = add64(a1, splat64(((320u32.wrapping_add(4u32.wrapping_mul(7u32.wrapping_add(v887))) as u64)) as u64));
																					v927 = lda_u32(v926, v919);
																					v929 = ne64(cat_w(v927, R([vdupq_n_u32(0); 2])), splat64((0i64 as i64) as u64));
																					v930 = v929;
																					v931 = and_r(v919, v930);
																					v932 = any(&v931);
																					if v932 {
																						v935 = lda_u32(v926, v931);
																						v938 = bsl_r(v931, eq64(cat_w(v935, R([vdupq_n_u32(0); 2])), v745), v929);
																						v941 = v938;
																						break 'b202;
																					} else {
																						v941 = v929;
																						break 'b202;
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
																'b183: {
																	v952 = eq64(v744, v99);
																	v953 = and_r(v867, v952);
																	v954 = bic_r(v867, v952);
																	v955 = any(&v953);
																	if v955 {
																		v969 = and_r(ceq_r(v788, R([vdupq_n_u32(0); 2])), v814);
																		v970 = and_r(v953, v969);
																		v971 = bsl_r(v970, splat(4u32 as u32), v881);
																		v972 = orr_r(v882, v970);
																		v973 = bic_r(v953, v765);
																		v974 = bic_r(v973, v972);
																		v975 = bic_r(v974, v794);
																		v977 = bsl_r(v974, bsl_r(v975, splat(4u32 as u32), splat(1u32 as u32)), v883);
																		v979 = ceq_r(v875, splat(4294967295u32 as u32));
																		v980 = bic_r(v974, v979);
																		v982 = bsl_r(v974, bsl_r(v980, v875, splat(255u32 as u32)), v884);
																		v983 = bsl_r(v974, splat(1u32 as u32), splat(0u32 as u32));
																		(v986, v987, v988, v989, v990) = (v977, v982, v972, v983, v971);
																		break 'b183;
																	} else {
																		(v986, v987, v988, v989, v990) = (v883, v884, v882, splat(0u32 as u32), v881);
																		break 'b183;
																	}
																}
																v991 = any(&v954);
																if v991 {
																	'b205: {
																		v993 = and_r(v815, v122);
																		v996 = orr_r(v814, and_r(v993, ceq_r(v125, R([vdupq_n_u32(0); 2]))));
																		v997 = v996;
																		v998 = bic_r(v954, v997);
																		v999 = any(&v998);
																		if v999 {
																			'b212: {
																				v1002 = v122;
																				v1003 = and_r(v998, v1002);
																				v1004 = any(&v1003);
																				if v1004 {
																					'b217: {
																						v1023 = eq64(v745, v92);
																						v1024 = v1023;
																						v1025 = bic_r(v1003, v1024);
																						v1026 = any(&v1025);
																						if v1026 {
																							v1032 = ied1b41162646bbb4(cx, fp.wrapping_add(20480), v1025[0], v1025[1], a0[0], a0[1], a0[2], a0[3], a5[0], a5[1], a5[2], a5[3], a7[0], a7[1], v483[0], v483[1], v745[0], v745[1], v745[2], v745[3]);
																							v1033 = bsl_r(v1025, v1032, v1023);
																							v1036 = v1033;
																							break 'b217;
																						} else {
																							v1036 = v1023;
																							break 'b217;
																						}
																					}
																					v1037 = bsl_r(v1003, v1036, v122);
																					v1029 = v1037;
																					break 'b212;
																				} else {
																					v1029 = v122;
																					break 'b212;
																				}
																			}
																			v1030 = bsl_r(v998, v1029, v996);
																			v1007 = v1030;
																			break 'b205;
																		} else {
																			v1007 = v996;
																			break 'b205;
																		}
																	}
																	v1010 = orr_r(v788, and_r(v1007, v451));
																	v1011 = bic_r(v954, v1010);
																	v1012 = v1007;
																	v1013 = bic_r(v1011, v1012);
																	v1016 = bsl_r(v954, bsl_r(v1011, bsl_r(v1013, splat(3u32 as u32), splat(2u32 as u32)), splat(1u32 as u32)), v986);
																	v1018 = ceq_r(v875, splat(4294967295u32 as u32));
																	v1019 = bic_r(v954, v1018);
																	v1021 = bsl_r(v954, bsl_r(v1019, v875, splat(255u32 as u32)), v987);
																	(v958, v959, v960, v961, v962) = (v988, v1016, v1021, v989, v990);
																	break 'b178;
																} else {
																	(v958, v959, v960, v961, v962) = (v988, v986, v987, v989, v990);
																	break 'b178;
																}
															} else {
																(v958, v959, v960, v961, v962) = (v882, v883, v884, splat(0u32 as u32), v881);
																break 'b178;
															}
														}
														v963 = bic_r(v817, v765);
														v964 = bic_r(v963, v958);
														v965 = any(&v964);
														if v965 {
															'b201: {
																v1039 = ceq_r(v959, splat(1u32 as u32));
																v1042 = orr_r(v1039, ceq_r(v959, splat(2u32 as u32)));
																v1043 = and_r(v964, v1042);
																v1044 = any(&v1043);
																if v1044 {
																	'b206: {
																		v1048 = ceq_r(v875, splat(4294967295u32 as u32));
																		v1049 = bic_r(v1043, v1048);
																		v1050 = any(&v1049);
																		if v1050 {
																			v1106 = ceq_r(v875, splat(2u32 as u32));
																			v1107 = bic_r(v1049, v1106);
																			v1109 = ceq_r(v875, splat(3u32 as u32));
																			v1110 = bic_r(v1107, v1109);
																			v1112 = ceq_r(v875, splat(6u32 as u32));
																			v1113 = bic_r(v1110, v1112);
																			v1117 = bsl_r(v1049, bsl_r(v1107, bsl_r(v1110, bsl_r(v1113, splat(1u32 as u32), splat(4294967295u32 as u32)), splat(2u32 as u32)), splat(3u32 as u32)), splat(4294967295u32 as u32));
																			v1120 = v1117;
																			break 'b206;
																		} else {
																			v1120 = splat(4294967295u32 as u32);
																			break 'b206;
																		}
																	}
																	'b220: {
																		v1122 = cne_r(v1120, splat(4294967295u32 as u32));
																		v1123 = and_r(v1043, v1122);
																		v1124 = any(&v1123);
																		if v1124 {
																			v1126 = fla((fp as u64).wrapping_add(18432), 4);
																			v1594 = (fp as u64).wrapping_add(18432);
																			v1127 = i2381b0153df98804(cx, fp.wrapping_add(20480), v1123[0], v1123[1], a0[0], a0[1], a0[2], a0[3], a1[0], a1[1], a1[2], a1[3], v88[0], v88[1], v88[2], v88[3], v90[0], v90[1], v90[2], v90[3], a5[0], a5[1], a5[2], a5[3], a7[0], a7[1], v483[0], v483[1], v736[0], v736[1], v1120[0], v1120[1], v1594);
																			v1129 = ceq_r(v1127, splat(1u32 as u32));
																			v1130 = and_r(v1123, v1129);
																			v1131 = any(&v1130);
																			if v1131 {
																				v1141 = { let lo: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(18432)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let hi: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(18432)).wrapping_add(128) as *const u32).add(4 * r)); r += 1; } R(_o) }; { let mut _o = [Z; 4]; let mut r = 0usize; while r < 4 { _o[r] = if r < 2 { lo.0[r] } else { hi.0[r - 2] }; r += 1; } R(_o) } };
																				v1142 = ib0f11a9e51c19e3c(cx, fp.wrapping_add(20480), v1130[0], v1130[1], a1[0], a1[1], a1[2], a1[3], a4[0], a4[1], v767[0], v767[1], v1141[0], v1141[1], v1141[2], v1141[3]);
																				v1144 = cne_r(v1142, splat(4294967295u32 as u32));
																				v1145 = and_r(v1130, v1144);
																				v1146 = any(&v1145);
																				if v1146 {
																					'b236: {
																						v1154 = lda_u32(add64(a1, cat_w(add_r(a4, mul_r(splat(4u32 as u32), add_r(v1142, splat(1u32 as u32)))), R([vdupq_n_u32(0); 2]))), v1145);
																						v1156 = and_r(({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(v1154.0[r], vdupq_n_s32(-(((8u32 as u32) % 32) as i32))); r += 1; } R(_o) }), splat(255u32 as u32));
																						v1157 = clt_r(v1156, splat(6u32 as u32));
																						v1158 = v1157;
																						v1159 = and_r(v1145, v1158);
																						v1160 = any(&v1159);
																						if v1160 {
																							v1164 = and_r(({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(v1154.0[r], vdupq_n_s32(-(((16u32 as u32) % 32) as i32))); r += 1; } R(_o) }), splat(255u32 as u32));
																							v1166 = ceq_r(v1156, splat(2u32 as u32));
																							v1167 = bic_r(v1159, v1166);
																							v1169 = ceq_r(v1156, splat(3u32 as u32));
																							v1170 = bic_r(v1167, v1169);
																							v1172 = ceq_r(v1156, splat(6u32 as u32));
																							v1173 = bic_r(v1170, v1172);
																							v1178 = bsl_r(v1159, ceq_r(v1164, bsl_r(v1167, bsl_r(v1170, bsl_r(v1173, splat(1u32 as u32), splat(4294967295u32 as u32)), splat(2u32 as u32)), splat(3u32 as u32))), v1157);
																							v1181 = v1178;
																							break 'b236;
																						} else {
																							v1181 = v1157;
																							break 'b236;
																						}
																					}
																					v1182 = v1181;
																					v1183 = and_r(v1145, v1182);
																					v1184 = bsl_r(v1183, v1154, splat(4294967295u32 as u32));
																					v1134 = v1184;
																					break 'b220;
																				} else {
																					v1134 = splat(4294967295u32 as u32);
																					break 'b220;
																				}
																			} else {
																				v1134 = splat(4294967295u32 as u32);
																				break 'b220;
																			}
																		} else {
																			v1134 = splat(4294967295u32 as u32);
																			break 'b220;
																		}
																	}
																	'b232: {
																		v1136 = cne_r(v1134, splat(4294967295u32 as u32));
																		v1137 = and_r(v1043, v1136);
																		v1138 = bic_r(v1043, v1136);
																		v1139 = any(&v1137);
																		if v1139 {
																			v1187 = bsl_r(v1137, and_r(v1134, splat(255u32 as u32)), splat(255u32 as u32));
																			v1190 = v1187;
																			break 'b232;
																		} else {
																			v1190 = splat(255u32 as u32);
																			break 'b232;
																		}
																	}
																	v1191 = any(&v1138);
																	if v1191 {
																		v1197 = orr_r(ceq_r(and_r(v93, ceq_r(v875, splat(6u32 as u32))), R([vdupq_n_u32(0); 2])), v788);
																		v1198 = and_r(v1138, v1197);
																		v1199 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(12544)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) };
																		v1200 = bsl_r(v1198, v1199, splat(4294967295u32 as u32));
																		v1201 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(12544)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) };
																		v1202 = bsl_r(v1198, v1201, v1190);
																		v1203 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(12544)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) };
																		{ let v = add_r(v1203, splat(1u32 as u32)); { let o: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(12544)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let w: R<2> = bsl_r(v1198, v, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(12544)).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } }
																		(v1053, v1054) = (v1200, v1202);
																		break 'b201;
																	} else {
																		(v1053, v1054) = (splat(4294967295u32 as u32), v1190);
																		break 'b201;
																	}
																} else {
																	(v1053, v1054) = (splat(4294967295u32 as u32), splat(255u32 as u32));
																	break 'b201;
																}
															}
															sta_u32(add64(a1, cat_w(add_r(a4, mul_r(splat(4u32 as u32), v767)), R([vdupq_n_u32(0); 2]))), v964, v959);
															v1064 = add64(a1, cat_w(add_r(a4, mul_r(splat(4u32 as u32), add_r(v767, splat(1u32 as u32)))), R([vdupq_n_u32(0); 2])));
															sta_u32(v1064, v964, (lo::<2, 4>(v745)));
															sta_u32(add64(a1, cat_w(add_r(a4, mul_r(splat(4u32 as u32), add_r(v767, splat(2u32 as u32)))), R([vdupq_n_u32(0); 2]))), v964, v746);
															v1077 = add64(a1, cat_w(add_r(a4, mul_r(splat(4u32 as u32), add_r(v767, splat(3u32 as u32)))), R([vdupq_n_u32(0); 2])));
															v1079 = orr_r(v960, ({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(v801.0[r], vdupq_n_s32((((8u32 as u32) % 32) as i32))); r += 1; } R(_o) }));
															sta_u32(v1077, v964, orr_r(v1079, ({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(v961.0[r], vdupq_n_s32((((16u32 as u32) % 32) as i32))); r += 1; } R(_o) })));
															v1087 = add64(a1, cat_w(add_r(a4, mul_r(splat(4u32 as u32), add_r(v767, splat(4u32 as u32)))), R([vdupq_n_u32(0); 2])));
															v1088 = { let lo: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(14080)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let hi: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(14080)).wrapping_add(128) as *const u32).add(4 * r)); r += 1; } R(_o) }; { let mut _o = [Z; 4]; let mut r = 0usize; while r < 4 { _o[r] = if r < 2 { lo.0[r] } else { hi.0[r - 2] }; r += 1; } R(_o) } };
															sta_u32(v1087, v964, (lo::<2, 4>(v1088)));
															v1095 = add64(a1, cat_w(add_r(a4, mul_r(splat(4u32 as u32), add_r(v767, splat(5u32 as u32)))), R([vdupq_n_u32(0); 2])));
															sta_u32(v1095, v964, (lo::<2, 4>(v743)));
															sta_u32(add64(a1, cat_w(add_r(a4, mul_r(splat(4u32 as u32), add_r(v767, splat(6u32 as u32)))), R([vdupq_n_u32(0); 2]))), v964, v1053);
															(v1208, v1209, v1210) = (v964, 0u32, splat(0u32 as u32));
															'l207: loop {
																'b223: {
																	v1211 = any(&v1208);
																	if v1211 {
																		v1230 = clt_r(splat(v1209 as u32), v746);
																		v1231 = and_r(v1208, v1230);
																		v1232 = any(&v1231);
																		if v1232 {
																			'b235: {
																				v1235 = fla((fp as u64).wrapping_add(18432), 4);
																				v1595 = (fp as u64).wrapping_add(18432);
																				v1236 = { let c0: R<2> = splat(v1209 as u32); i2381b0153df98804(cx, fp.wrapping_add(20480), v1231[0], v1231[1], a0[0], a0[1], a0[2], a0[3], a1[0], a1[1], a1[2], a1[3], v88[0], v88[1], v88[2], v88[3], v90[0], v90[1], v90[2], v90[3], a5[0], a5[1], a5[2], a5[3], a7[0], a7[1], v483[0], v483[1], v736[0], v736[1], c0[0], c0[1], v1595) };
																				v1237 = add_r(v767, splat(8u32 as u32));
																				v1239 = add_r(v1237, splat(4u32.wrapping_mul(v1209) as u32));
																				v1243 = add64(a1, cat_w(add_r(a4, mul_r(splat(4u32 as u32), v1239)), R([vdupq_n_u32(0); 2])));
																				sta_u32(v1243, v1231, splat(0u32 as u32));
																				v1246 = ceq_r(v1236, splat(1u32 as u32));
																				v1247 = and_r(v1231, v1246);
																				v1248 = any(&v1247);
																				if v1248 {
																					v1251 = { let lo: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(18432)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let hi: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(18432)).wrapping_add(128) as *const u32).add(4 * r)); r += 1; } R(_o) }; { let mut _o = [Z; 4]; let mut r = 0usize; while r < 4 { _o[r] = if r < 2 { lo.0[r] } else { hi.0[r - 2] }; r += 1; } R(_o) } };
																					v1252 = ib0f11a9e51c19e3c(cx, fp.wrapping_add(20480), v1247[0], v1247[1], a1[0], a1[1], a1[2], a1[3], a4[0], a4[1], v1239[0], v1239[1], v1251[0], v1251[1], v1251[2], v1251[3]);
																					v1253 = cne_r(v1252, splat(4294967295u32 as u32));
																					v1256 = and_r(v1253, cge_r(v1252, v767));
																					v1257 = and_r(v1247, v1256);
																					v1258 = bic_r(v1247, v1256);
																					v1259 = bsl_r(v1257, splat(3u32 as u32), v1236);
																					v1264 = add64(a1, cat_w(add_r(a4, mul_r(splat(4u32 as u32), add_r(v1252, splat(1u32 as u32)))), R([vdupq_n_u32(0); 2])));
																					v1265 = lda_u32(v1264, v1257);
																					v1266 = bsl_r(v1257, v1265, splat(0u32 as u32));
																					v1267 = any(&v1258);
																					if v1267 {
																						v1310 = v1253;
																						v1311 = and_r(v1258, v1310);
																						v1312 = bic_r(v1258, v1310);
																						v1313 = bsl_r(v1311, splat(2u32 as u32), v1259);
																						v1314 = lda_u32(v1264, v1311);
																						v1315 = bsl_r(v1311, v1314, v1266);
																						v1316 = any(&v1312);
																						if v1316 {
																							'b245: {
																								v1320 = and_r(v93, cne_r(v875, splat(4294967295u32 as u32)));
																								v1323 = and_r(v1320, splat(if ((v1209 == 0u32)) { u32::MAX } else { 0 }));
																								v1324 = and_r(v1312, v1323);
																								v1325 = bic_r(v1312, v1323);
																								v1326 = any(&v1324);
																								if v1326 {
																									v1329 = bsl_r(v1324, splat(65535u32 as u32), v1315);
																									v1332 = v1329;
																									break 'b245;
																								} else {
																									v1332 = v1315;
																									break 'b245;
																								}
																							}
																							v1333 = any(&v1325);
																							if v1333 {
																								v1336 = ceq_r(v875, splat(4294967295u32 as u32));
																								v1337 = bic_r(v1325, v1336);
																								v1340 = orr_r(v1054, ({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(bsl_r(v1337, v875, splat(254u32 as u32)).0[r], vdupq_n_s32((((8u32 as u32) % 32) as i32))); r += 1; } R(_o) }));
																								v1343 = bsl_r(v1325, orr_r(v1340, splat(v1209.wrapping_shl(16u32 as u32) as u32)), v1332);
																								(v1270, v1271) = (v1313, v1343);
																								break 'b235;
																							} else {
																								(v1270, v1271) = (v1313, v1332);
																								break 'b235;
																							}
																						} else {
																							(v1270, v1271) = (v1313, v1315);
																							break 'b235;
																						}
																					} else {
																						(v1270, v1271) = (v1259, v1266);
																						break 'b235;
																					}
																				} else {
																					(v1270, v1271) = (v1236, splat(0u32 as u32));
																					break 'b235;
																				}
																			}
																			v1272 = ceq_r(v1270, splat(2u32 as u32));
																			v1274 = orr_r(v1272, ceq_r(v1270, splat(4u32 as u32)));
																			v1277 = orr_r(v1274, ceq_r(v1270, splat(5u32 as u32)));
																			v1278 = and_r(v1231, v1277);
																			v1281 = bsl_r(v1278, orr_r(v1210, splat(1u32.wrapping_shl(v1209 as u32) as u32)), v1210);
																			sta_u32(v1243, v1231, v1270);
																			sta_u32(add64(a1, cat_w(add_r(a4, mul_r(splat(4u32 as u32), add_r(v1239, splat(1u32 as u32)))), R([vdupq_n_u32(0); 2]))), v1231, v1271);
																			v1293 = add64(a1, cat_w(add_r(a4, mul_r(splat(4u32 as u32), add_r(v1239, splat(2u32 as u32)))), R([vdupq_n_u32(0); 2])));
																			v1294 = { let lo: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(18432)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let hi: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(18432)).wrapping_add(128) as *const u32).add(4 * r)); r += 1; } R(_o) }; { let mut _o = [Z; 4]; let mut r = 0usize; while r < 4 { _o[r] = if r < 2 { lo.0[r] } else { hi.0[r - 2] }; r += 1; } R(_o) } };
																			sta_u32(v1293, v1231, (lo::<2, 4>(v1294)));
																			v1301 = add64(a1, cat_w(add_r(a4, mul_r(splat(4u32 as u32), add_r(v1239, splat(3u32 as u32)))), R([vdupq_n_u32(0); 2])));
																			v1302 = { let lo: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(18432)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let hi: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(18432)).wrapping_add(128) as *const u32).add(4 * r)); r += 1; } R(_o) }; { let mut _o = [Z; 4]; let mut r = 0usize; while r < 4 { _o[r] = if r < 2 { lo.0[r] } else { hi.0[r - 2] }; r += 1; } R(_o) } };
																			sta_u32(v1301, v1231, (lo::<2, 4>(shr64(v1302, (32u64 as u32) % 64))));
																			v1307 = bic_r(v1231, v958);
																			v1308 = any(&v1307);
																			if v1308 {
																				v1346 = v1209.wrapping_add(1u32);
																				(v1208, v1209, v1210) = (v1307, v1346, v1281);
																				continue 'l207;
																			} else {
																				v1213 = v1281;
																				break 'b223;
																			}
																		} else {
																			v1213 = v1210;
																			break 'b223;
																		}
																	} else {
																		v1213 = v1210;
																		break 'b223;
																	}
																}
																sta_u32(add64(a1, cat_w(add_r(a4, mul_r(splat(4u32 as u32), add_r(v767, splat(7u32 as u32)))), R([vdupq_n_u32(0); 2]))), v964, v1213);
																v1223 = bsl_r(v964, add_r(v767, add_r(splat(8u32 as u32), mul_r(splat(4u32 as u32), v746))), v767);
																v1225 = ne64(v744, v96);
																v1226 = and_r(v964, v1225);
																v1227 = bsl_r(v1226, splat(if false { u32::MAX } else { 0 }), v451);
																(v775, v776, v777, v778, v779, v780) = (v958, v1223, v962, v959, v960, v1227);
																break 'b104;
															}
														} else {
															(v775, v776, v777, v778, v779, v780) = (v958, v767, v962, v959, v960, v451);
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
											v1349 = v444.wrapping_add(1u32);
											(v443, v444, v445, v446, v447, v448, v449, v450, v451) = (v781, v1349, v487, v776, v775, v777, v778, v779, v780);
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
									v1352 = and_r(v457, v218);
									v1353 = any(&v1352);
									if v1353 {
										sta_u32_o(add64(a1, cat_w(add_r(a4, mul_r(splat(4u32 as u32), v455)), R([vdupq_n_u32(0); 2]))), v1352, splat(8u32 as u32));
										sta_u32_o(add64(a1, cat_w(add_r(a4, mul_r(splat(4u32 as u32), add_r(v455, splat(1u32 as u32)))), R([vdupq_n_u32(0); 2]))), v1352, v141);
										sta_u32_o(add64(a1, cat_w(add_r(a4, mul_r(splat(4u32 as u32), add_r(v455, splat(2u32 as u32)))), R([vdupq_n_u32(0); 2]))), v1352, splat(0u32 as u32));
										sta_u32_o(add64(a1, cat_w(add_r(a4, mul_r(splat(4u32 as u32), add_r(v455, splat(3u32 as u32)))), R([vdupq_n_u32(0); 2]))), v1352, splat(255u32 as u32));
										sta_u32_o(add64(a1, cat_w(add_r(a4, mul_r(splat(4u32 as u32), add_r(v455, splat(4u32 as u32)))), R([vdupq_n_u32(0); 2]))), v1352, splat(4294967295u32 as u32));
										sta_u32_o(add64(a1, cat_w(add_r(a4, mul_r(splat(4u32 as u32), add_r(v455, splat(5u32 as u32)))), R([vdupq_n_u32(0); 2]))), v1352, splat(4294967295u32 as u32));
										sta_u32_o(add64(a1, cat_w(add_r(a4, mul_r(splat(4u32 as u32), add_r(v455, splat(6u32 as u32)))), R([vdupq_n_u32(0); 2]))), v1352, splat(4294967295u32 as u32));
										sta_u32_o(add64(a1, cat_w(add_r(a4, mul_r(splat(4u32 as u32), add_r(v455, splat(7u32 as u32)))), R([vdupq_n_u32(0); 2]))), v1352, splat(0u32 as u32));
										v1403 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(12544)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) };
										sta_u32(v232, v1352, v1403);
										v1405 = bsl_r(v1352, splat(0u32 as u32), v456);
										v1406 = orr_r(v454, v1352);
										(v1409, v1410) = (v1406, v1405);
										break 'b60;
									} else {
										(v1409, v1410) = (v454, v456);
										break 'b60;
									}
								}
								v1411 = bic_r(v457, v1409);
								v1412 = any(&v1411);
								if v1412 {
									sta_u32_o(add64(a1, cat_w(add_r(a4, mul_r(splat(4u32 as u32), v455)), R([vdupq_n_u32(0); 2]))), v1411, splat(6u32 as u32));
									sta_u32_o(add64(a1, cat_w(add_r(a4, mul_r(splat(4u32 as u32), add_r(v455, splat(1u32 as u32)))), R([vdupq_n_u32(0); 2]))), v1411, v141);
									sta_u32_o(add64(a1, cat_w(add_r(a4, mul_r(splat(4u32 as u32), add_r(v455, splat(2u32 as u32)))), R([vdupq_n_u32(0); 2]))), v1411, v127);
									sta_u32_o(add64(a1, cat_w(add_r(a4, mul_r(splat(4u32 as u32), add_r(v455, splat(3u32 as u32)))), R([vdupq_n_u32(0); 2]))), v1411, splat(255u32 as u32));
									sta_u32_o(add64(a1, cat_w(add_r(a4, mul_r(splat(4u32 as u32), add_r(v455, splat(4u32 as u32)))), R([vdupq_n_u32(0); 2]))), v1411, splat(4294967295u32 as u32));
									sta_u32_o(add64(a1, cat_w(add_r(a4, mul_r(splat(4u32 as u32), add_r(v455, splat(5u32 as u32)))), R([vdupq_n_u32(0); 2]))), v1411, splat(4294967295u32 as u32));
									sta_u32_o(add64(a1, cat_w(add_r(a4, mul_r(splat(4u32 as u32), add_r(v455, splat(6u32 as u32)))), R([vdupq_n_u32(0); 2]))), v1411, splat(4294967295u32 as u32));
									(v1457, v1458, v1459, v1460, v1461) = (v1411, 0u32, v1410, v1409, splat(0u32 as u32));
									'l69: loop {
										'b80: {
											v1462 = any(&v1457);
											if v1462 {
												v1471 = clt_r(splat(v1458 as u32), v127);
												v1472 = and_r(v1457, v1471);
												v1473 = any(&v1472);
												if v1473 {
													'b96: {
														v1477 = { let c0: R<4> = splat64(v126 as u64); let c1: R<4> = splat64(v126 as u64); let c2: R<4> = splat64(((v1458 as i64)) as u64); i09e699a444b4ff23(cx, fp.wrapping_add(20480), v1472[0], v1472[1], a0[0], a0[1], a0[2], a0[3], v88[0], v88[1], v88[2], v88[3], v90[0], v90[1], v90[2], v90[3], c0[0], c0[1], c0[2], c0[3], c1[0], c1[1], c1[2], c1[3], c2[0], c2[1], c2[2], c2[3]) };
														v1479 = ceq_r(v1477, splat(4294967295u32 as u32));
														v1480 = and_r(v1472, v1479);
														v1481 = bsl_r(v1480, splat(8u32 as u32), v1459);
														v1482 = orr_r(v1460, v1480);
														v1483 = bic_r(v1472, v1482);
														v1484 = any(&v1483);
														if v1484 {
															'b105: {
																v1487 = cat_w(v1477, R([vdupq_n_u32(0); 2]));
																v1488 = fla((fp as u64).wrapping_add(14080), 4);
																v1596 = (fp as u64).wrapping_add(14080);
																v1489 = i924b10431c15183a(cx, fp.wrapping_add(20480), v1483[0], v1483[1], a0[0], a0[1], a0[2], a0[3], v88[0], v88[1], v88[2], v88[3], v1487[0], v1487[1], v1487[2], v1487[3], v1596);
																v1490 = add_r(v455, splat(8u32 as u32));
																v1492 = add_r(v1490, splat(4u32.wrapping_mul(v1458) as u32));
																v1494 = ceq_r(v1489, splat(1u32 as u32));
																v1495 = and_r(v1483, v1494);
																v1496 = bic_r(v1483, v1494);
																v1497 = any(&v1495);
																if v1497 {
																	v1506 = { let lo: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(14080)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let hi: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(14080)).wrapping_add(128) as *const u32).add(4 * r)); r += 1; } R(_o) }; { let mut _o = [Z; 4]; let mut r = 0usize; while r < 4 { _o[r] = if r < 2 { lo.0[r] } else { hi.0[r - 2] }; r += 1; } R(_o) } };
																	v1507 = ib0f11a9e51c19e3c(cx, fp.wrapping_add(20480), v1495[0], v1495[1], a1[0], a1[1], a1[2], a1[3], a4[0], a4[1], v455[0], v455[1], v1506[0], v1506[1], v1506[2], v1506[3]);
																	v1509 = ceq_r(v1507, splat(4294967295u32 as u32));
																	v1510 = and_r(v1495, v1509);
																	v1511 = bsl_r(v1510, splat(6u32 as u32), v1481);
																	v1512 = orr_r(v1482, v1510);
																	v1513 = bic_r(v1495, v1512);
																	v1514 = bsl_r(v1513, splat(2u32 as u32), v1489);
																	v1520 = lda_u32(add64(a1, cat_w(add_r(a4, mul_r(splat(4u32 as u32), add_r(v1507, splat(1u32 as u32)))), R([vdupq_n_u32(0); 2]))), v1513);
																	v1521 = bsl_r(v1513, v1520, splat(0u32 as u32));
																	(v1524, v1525, v1526, v1527) = (v1514, v1511, v1512, v1521);
																	break 'b105;
																} else {
																	(v1524, v1525, v1526, v1527) = (v1489, v1481, v1482, splat(0u32 as u32));
																	break 'b105;
																}
															}
															v1529 = ceq_r(v1524, splat(6u32 as u32));
															v1530 = and_r(v1496, v1529);
															v1531 = bic_r(v1496, v1529);
															v1532 = bsl_r(v1530, splat(6u32 as u32), v1525);
															v1533 = orr_r(v1526, v1530);
															v1535 = ceq_r(v1524, splat(0u32 as u32));
															v1536 = and_r(v1531, v1535);
															v1537 = bsl_r(v1536, splat(8u32 as u32), v1532);
															v1538 = orr_r(v1533, v1536);
															v1539 = bic_r(v1483, v1538);
															v1540 = any(&v1539);
															if v1540 {
																v1544 = bsl_r(v1539, orr_r(v1461, splat(1u32.wrapping_shl(v1458 as u32) as u32)), v1461);
																sta_u32(add64(a1, cat_w(add_r(a4, mul_r(splat(4u32 as u32), v1492)), R([vdupq_n_u32(0); 2]))), v1539, v1524);
																sta_u32(add64(a1, cat_w(add_r(a4, mul_r(splat(4u32 as u32), add_r(v1492, splat(1u32 as u32)))), R([vdupq_n_u32(0); 2]))), v1539, v1527);
																v1560 = add64(a1, cat_w(add_r(a4, mul_r(splat(4u32 as u32), add_r(v1492, splat(2u32 as u32)))), R([vdupq_n_u32(0); 2])));
																v1561 = { let lo: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(14080)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let hi: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(14080)).wrapping_add(128) as *const u32).add(4 * r)); r += 1; } R(_o) }; { let mut _o = [Z; 4]; let mut r = 0usize; while r < 4 { _o[r] = if r < 2 { lo.0[r] } else { hi.0[r - 2] }; r += 1; } R(_o) } };
																sta_u32(v1560, v1539, (lo::<2, 4>(v1561)));
																v1568 = add64(a1, cat_w(add_r(a4, mul_r(splat(4u32 as u32), add_r(v1492, splat(3u32 as u32)))), R([vdupq_n_u32(0); 2])));
																v1569 = { let lo: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(14080)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let hi: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(14080)).wrapping_add(128) as *const u32).add(4 * r)); r += 1; } R(_o) }; { let mut _o = [Z; 4]; let mut r = 0usize; while r < 4 { _o[r] = if r < 2 { lo.0[r] } else { hi.0[r - 2] }; r += 1; } R(_o) } };
																sta_u32(v1568, v1539, (lo::<2, 4>(shr64(v1569, (32u64 as u32) % 64))));
																(v1500, v1501, v1502) = (v1538, v1537, v1544);
																break 'b96;
															} else {
																(v1500, v1501, v1502) = (v1538, v1537, v1461);
																break 'b96;
															}
														} else {
															(v1500, v1501, v1502) = (v1482, v1481, v1461);
															break 'b96;
														}
													}
													v1503 = bic_r(v1472, v1500);
													v1504 = any(&v1503);
													if v1504 {
														v1576 = v1458.wrapping_add(1u32);
														(v1457, v1458, v1459, v1460, v1461) = (v1503, v1576, v1501, v1500, v1502);
														continue 'l69;
													} else {
														(v1464, v1465, v1466) = (v1500, v1502, v1501);
														break 'b80;
													}
												} else {
													(v1464, v1465, v1466) = (v1460, v1461, v1459);
													break 'b80;
												}
											} else {
												(v1464, v1465, v1466) = (v1460, v1461, v1459);
												break 'b80;
											}
										}
										v1467 = bic_r(v1411, v1464);
										v1468 = any(&v1467);
										if v1468 {
											sta_u32_o(add64(a1, cat_w(add_r(a4, mul_r(splat(4u32 as u32), add_r(v455, splat(7u32 as u32)))), R([vdupq_n_u32(0); 2]))), v1467, v1465);
											v1585 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(12544)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) };
											sta_u32(v232, v1467, v1585);
											v1587 = bsl_r(v1467, splat(0u32 as u32), v1466);
											v84 = v1587;
											break 'b5;
										} else {
											v84 = v1466;
											break 'b5;
										}
									}
								} else {
									v84 = v1410;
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
			v82 = i1084851353067553(cx, fp.wrapping_add(0), v24[0], v24[1], v59, v63, a2[0], a2[1], a3[0], a3[1], a4[0], a4[1], v68, a6[0], a6[1], a7[0], a7[1], a8);
			v84 = v82;
			break 'b5;
		}
	}
	return v84;
}

/// `text_byte`, called.
pub(super) unsafe extern "C" fn i31262fc0abbd0d09(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0_0: uint32x4_t, a0_1: uint32x4_t, a0_2: uint32x4_t, a0_3: uint32x4_t) -> R<2> {
	let k = R([k_0, k_1]);
	let a0 = R([a0_0, a0_1, a0_2, a0_3]);
	let mut v0: R<2>;
	let mut v4: R<2>;
	let mut v9: i32;
	let mut v15: R<4>;
	let mut v16: R<2>;
	let mut v17: R<4>;
	let mut v18: R<2>;
	let mut v20: R<2>;
	let mut v21: R<2>;
	let mut v22: bool;
	let mut v24: R<4>;
	let mut v26: R<2>;
	let mut v29: R<2>;
	let mut v31: R<2>;
	let mut v32: R<2>;
	let mut v33: R<2>;
	let mut v34: R<2>;
	let mut v36: R<2>;
	let mut v37: R<2>;
	let mut v38: R<2>;
	let mut v39: R<2>;
	let mut v42: R<2>;
	let mut v43: R<2>;
	let mut v44: R<2>;
	let mut v45: bool;
	let mut v48: R<2>;
	let mut v49: R<2>;
	let mut v56: R<2>;
	let mut v59: R<2>;
	'b3: {
		v0 = k;
		v4 = R([vdupq_n_u32(0); 2]);
		v9 = 0i32;
		v15 = add64(a0, splat64(36u64 as u64));
		v16 = lda_u32(v15, v0);
		v17 = add64(a0, splat64(32u64 as u64));
		v18 = lda_u32(v17, v0);
		v20 = ceq_r(v16, v18);
		v21 = and_r(v0, v20);
		v22 = any(&v21);
		if v22 {
			v24 = add64(a0, splat64(24u64 as u64));
			v26 = { let c0: R<4> = add64(a0, splat64(28u64 as u64)); i1894aefb19cf4cdc(cx, fp.wrapping_add(1024), v21[0], v21[1], a0[0], a0[1], a0[2], a0[3], v24[0], v24[1], v24[2], v24[3], c0[0], c0[1], c0[2], c0[3]) };
			sta_u32(v17, v21, v26);
			sta_u32(v15, v21, splat(0u32 as u32));
			v29 = lda_u32(v17, v21);
			v31 = ceq_r(v29, splat(0u32 as u32));
			v32 = and_r(v21, v31);
			v33 = bic_r(v21, v32);
			v34 = lda_u32(v17, v33);
			v36 = ceq_r(v34, splat(4294967295u32 as u32));
			v37 = and_r(v33, v36);
			v38 = bsl_r(v37, splat((-2i64 as i32) as u32), splat((-1i64 as i32) as u32));
			v39 = orr_r(v32, v37);
			(v42, v43) = (v39, v38);
			break 'b3;
		} else {
			(v42, v43) = (v4, splat(v9 as u32));
			break 'b3;
		}
	}
	'b6: {
		v44 = bic_r(v0, v42);
		v45 = any(&v44);
		if v45 {
			v48 = lda_u32(add64(a0, splat64(28u64 as u64)), v44);
			v49 = lda_u32(v15, v44);
			sta_u32(v15, v44, add_r(v49, splat(1u32 as u32)));
			v56 = bsl_r(v44, and_r(({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(v48.0[r], vnegq_s32(vreinterpretq_s32_u32(vandq_u32(mul_r(splat(8u32 as u32), v49).0[r], vdupq_n_u32(31))))); r += 1; } R(_o) }), splat(255u32 as u32)), v43);
			v59 = v56;
			break 'b6;
		} else {
			v59 = v43;
			break 'b6;
		}
	}
	return v59;
}

/// `ch_negates_own`, called.
pub(super) unsafe extern "C" fn i315162c4a3a47ddb(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0: u64, a1: u32) -> bool {
	let k = R([k_0, k_1]);
	let mut v3: R<2>;
	let mut v7: R<2>;
	let mut v17: bool;
	let mut v18: u64;
	let mut v20: u32;
	let mut v24: u64;
	let mut v25: u32;
	let mut v30: u32;
	let mut v34: u32;
	let mut v35: u32;
	let mut v40: u32;
	let mut v41: u32;
	let mut v45: u32;
	let mut v48: u32;
	let mut v49: R<2>;
	let mut v50: u32;
	let mut v51: bool;
	let mut v64: R<2>;
	let mut v65: bool;
	let mut v55: u32;
	let mut v59: u32;
	let mut v66: R<2>;
	let mut v88: u32;
	let mut v92: u32;
	let mut v94: R<2>;
	let mut v95: u32;
	let mut v96: bool;
	let mut v81: bool;
	let mut v97: R<2>;
	let mut v98: bool;
	let mut v71: R<2>;
	let mut v100: u32;
	'b4: {
		v3 = k;
		v7 = R([vdupq_n_u32(0); 2]);
		v17 = false;
		v18 = (((a0 as u64)) as *const u64).read_unaligned();
		v20 = (((a0.wrapping_add(20u64) as u64)) as *const u32).read_unaligned();
		v24 = v18.wrapping_add(((2784u32.wrapping_add(16u32.wrapping_mul(a1)) as u64)));
		v25 = (((v24 as u64)) as *const u32).read_unaligned();
		v30 = (((v18.wrapping_add(((v20.wrapping_add(4u32.wrapping_mul(v25)) as u64))) as u64)) as *const u32).read_unaligned();
		v34 = (((v18.wrapping_add(((v30.wrapping_add(8u32) as u64))) as u64)) as *const u32).read_unaligned();
		v35 = (((v24 as u64)) as *const u32).read_unaligned();
		v40 = (((v18.wrapping_add(((v20.wrapping_add(4u32.wrapping_mul(v35)) as u64))) as u64)) as *const u32).read_unaligned();
		v41 = v40.wrapping_add(48u32);
		v45 = (((v18.wrapping_add(((v40.wrapping_add(24u32) as u64))) as u64)) as *const u32).read_unaligned();
		if ((0u32 < v45)) {
			(v48, v49, v50, v51) = (v41, v7, 0u32, v17);
			'l3: loop {
				'b12: {
					'b9: {
						v55 = (((v18.wrapping_add(((v48.wrapping_add(4u32) as u64))) as u64)) as *const u32).read_unaligned();
						v59 = (((v18.wrapping_add(((v48.wrapping_add(12u32) as u64))) as u64)) as *const u32).read_unaligned();
						if ((((v59.wrapping_shr(16u32 as u32) & 1u32)) != 0u32)) {
							if ((((v59 & 255u32)) == 255u32)) {
								'b13: {
									if ((v55 == v34)) {
										break 'b13;
									} else {
										v81 = i388d279e1a2b232b(cx, fp.wrapping_add(3584), v3[0], v3[1], a0, v55, v34, true);
										if v81 {
											break 'b13;
										} else {
											break 'b9;
										}
									}
								}
								v71 = orr_r(v49, v3);
								(v94, v95, v96) = (v71, v48, true);
								break 'b12;
							} else {
								break 'b9;
							}
						} else {
							break 'b9;
						}
					}
					v88 = (((v18.wrapping_add(((v48.wrapping_add(8u32) as u64))) as u64)) as *const u32).read_unaligned();
					v92 = v48.wrapping_add(4u32.wrapping_mul(8u32.wrapping_add(4u32.wrapping_mul(v88))));
					(v94, v95, v96) = (v49, v92, v51);
					break 'b12;
				}
				v97 = bic_r(v3, v94);
				v98 = any(&v97);
				if v98 {
					v100 = v50.wrapping_add(1u32);
					if v98 {
						if ((v100 < v45)) {
							(v48, v49, v50, v51) = (v95, v94, v100, v96);
							continue 'l3;
						} else {
							(v64, v65) = (v94, v96);
							break 'b4;
						}
					} else {
						(v64, v65) = (v94, v96);
						break 'b4;
					}
				} else {
					(v64, v65) = (v94, v96);
					break 'b4;
				}
			}
		} else {
			(v64, v65) = (v7, v17);
			break 'b4;
		}
	}
	v66 = bic_r(v3, v64);
	return (if any(&v66) { false } else { v65 });
}

/// `xt_full`, called.
pub(super) unsafe extern "C" fn i316f1022f8ddad75(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5_0: uint32x4_t, a5_1: uint32x4_t, a6_0: uint32x4_t, a6_1: uint32x4_t, a7_0: uint32x4_t, a7_1: uint32x4_t, a8_0: uint32x4_t, a8_1: uint32x4_t, a9_0: uint32x4_t, a9_1: uint32x4_t, a10_0: uint32x4_t, a10_1: uint32x4_t, a11: u64) {
	let k = R([k_0, k_1]);
	let a5 = R([a5_0, a5_1]);
	let a6 = R([a6_0, a6_1]);
	let a7 = R([a7_0, a7_1]);
	let a8 = R([a8_0, a8_1]);
	let a9 = R([a9_0, a9_1]);
	let a10 = R([a10_0, a10_1]);
	let mut v0: R<2>;
	let mut v24: u64;
	let mut v26: u64;
	let mut v28: R<4>;
	let mut v29: R<4>;
	let mut v30: R<4>;
	v0 = k;
	v24 = (fp as u64).wrapping_add(9728);
	core::ptr::copy((a0 as u64) as *const u8, (v24 as u64) as *mut u8, 176);
	v26 = v24.wrapping_add(200u64);
	core::ptr::copy((a4 as u64) as *const u8, (v26 as u64) as *mut u8, 56);
	v28 = fla((fp as u64).wrapping_add(18944), 280);
	v29 = add64(splat64(a11 as u64), v28);
	v30 = add64(v29, splat64(0u64 as u64));
	cpy(at((fp as u64).wrapping_add(18944).wrapping_add((a11 as u64)).wrapping_add(0u64), iota(0), 280), [(v24.wrapping_add(0u64) as u64); 8], &v0, 176);
	cpy(at((fp as u64).wrapping_add(18944).wrapping_add((a11 as u64)).wrapping_add(200u64), iota(0), 280), [(v26 as u64); 8], &v0, 56);
	stj_u64(v0, splat64(a1 as u64), |j| (((fp as u64).wrapping_add(18944).wrapping_add((a11 as u64)).wrapping_add(176u64)).wrapping_add(j as u64 * 280)) as *mut u8);
	stj_u64(v0, splat64(a2 as u64), |j| (((fp as u64).wrapping_add(18944).wrapping_add((a11 as u64)).wrapping_add(184u64)).wrapping_add(j as u64 * 280)) as *mut u8);
	stj_u64(v0, splat64(a3 as u64), |j| (((fp as u64).wrapping_add(18944).wrapping_add((a11 as u64)).wrapping_add(192u64)).wrapping_add(j as u64 * 280)) as *mut u8);
	stj_u32(v0, a5, |j| (((fp as u64).wrapping_add(18944).wrapping_add((a11 as u64)).wrapping_add(256u64)).wrapping_add(j as u64 * 280)) as *mut u8);
	stj_u32(v0, a6, |j| (((fp as u64).wrapping_add(18944).wrapping_add((a11 as u64)).wrapping_add(260u64)).wrapping_add(j as u64 * 280)) as *mut u8);
	stj_u32(v0, a7, |j| (((fp as u64).wrapping_add(18944).wrapping_add((a11 as u64)).wrapping_add(264u64)).wrapping_add(j as u64 * 280)) as *mut u8);
	stj_u32(v0, a8, |j| (((fp as u64).wrapping_add(18944).wrapping_add((a11 as u64)).wrapping_add(268u64)).wrapping_add(j as u64 * 280)) as *mut u8);
	stj_u32(v0, a9, |j| (((fp as u64).wrapping_add(18944).wrapping_add((a11 as u64)).wrapping_add(272u64)).wrapping_add(j as u64 * 280)) as *mut u8);
	stj_u32(v0, a10, |j| (((fp as u64).wrapping_add(18944).wrapping_add((a11 as u64)).wrapping_add(276u64)).wrapping_add(j as u64 * 280)) as *mut u8);
	return ;
}

/// `phase_parts`, called.
pub(super) unsafe extern "C" fn i31974468ce43f3b9(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0_0: uint32x4_t, a0_1: uint32x4_t, a0_2: uint32x4_t, a0_3: uint32x4_t, a1_0: uint32x4_t, a1_1: uint32x4_t, a1_2: uint32x4_t, a1_3: uint32x4_t, a2_0: uint32x4_t, a2_1: uint32x4_t, a2_2: uint32x4_t, a2_3: uint32x4_t, a3_0: uint32x4_t, a3_1: uint32x4_t, a3_2: uint32x4_t, a3_3: uint32x4_t, a4_0: uint32x4_t, a4_1: uint32x4_t) {
	let k = R([k_0, k_1]);
	let a0 = R([a0_0, a0_1, a0_2, a0_3]);
	let a1 = R([a1_0, a1_1, a1_2, a1_3]);
	let a2 = R([a2_0, a2_1, a2_2, a2_3]);
	let a3 = R([a3_0, a3_1, a3_2, a3_3]);
	let a4 = R([a4_0, a4_1]);
	let mut v1: R<2>;
	let mut v17: R<4>;
	let mut v18: u64;
	let mut v19: u64;
	let mut v23: R<2>;
	let mut v25: R<2>;
	let mut v27: R<2>;
	let mut v29: R<2>;
	let mut v31: R<2>;
	let mut v33: R<2>;
	let mut v34: R<4>;
	let mut v36: R<4>;
	let mut v38: R<4>;
	let mut v39: R<4>;
	let mut v40: R<4>;
	let mut v44: R<4>;
	let mut v47: R<4>;
	let mut v50: R<4>;
	let mut v53: R<4>;
	let mut v57: u32;
	let mut v59: R<4>;
	let mut v60: R<2>;
	let mut v62: u64;
	let mut v79: u64;
	let mut v64: R<4>;
	let mut v65: R<2>;
	let mut v67: R<2>;
	let mut v68: bool;
	let mut v70: u32;
	v1 = k;
	v17 = fla((fp as u64).wrapping_add(13568), 24);
	v18 = (fp as u64).wrapping_add(13568);
	v19 = (fp as u64).wrapping_add(19968);
	i7b7dfa0700a99024(cx, fp.wrapping_add(16896), v1[0], v1[1], a1[0], a1[1], a1[2], a1[3], a4[0], a4[1], v18.wrapping_sub(v19));
	v23 = ld_u32(((fp as u64).wrapping_add(13568).wrapping_add(0u64)) as *const u8, iota(0), 24);
	v25 = ld_u32(((fp as u64).wrapping_add(13568).wrapping_add(4u64)) as *const u8, iota(0), 24);
	v27 = ld_u32(((fp as u64).wrapping_add(13568).wrapping_add(8u64)) as *const u8, iota(0), 24);
	v29 = ld_u32(((fp as u64).wrapping_add(13568).wrapping_add(12u64)) as *const u8, iota(0), 24);
	v31 = ld_u32(((fp as u64).wrapping_add(13568).wrapping_add(16u64)) as *const u8, iota(0), 24);
	v33 = ld_u32(((fp as u64).wrapping_add(13568).wrapping_add(20u64)) as *const u8, iota(0), 24);
	v34 = fla((fp as u64).wrapping_add(14336), 4);
	zrow((fp as u64).wrapping_add(14336), &v1, 48);
	v36 = i6a319b35ec85ac1a(cx, fp.wrapping_add(16896), v1[0], v1[1], a0[0], a0[1], a0[2], a0[3], a1[0], a1[1], a1[2], a1[3], v23[0], v23[1]);
	{ let v: R<4> = v36; let lo: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = v.0[r]; r += 1; } R(_o) }; let hi: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = v.0[r + 2]; r += 1; } R(_o) }; { let o: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(14336)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let w: R<2> = bsl_r(v1, lo, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(14336)).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } { let o: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(14336)).wrapping_add(128) as *const u32).add(4 * r)); r += 1; } R(_o) }; let w: R<2> = bsl_r(v1, hi, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(14336)).wrapping_add(128) as *mut u32).add(4 * r), w.0[r]); } } }
	v38 = fla((fp as u64).wrapping_add(14592), 4);
	v39 = ic4e7c332f69038d1(cx, fp.wrapping_add(16896), v1[0], v1[1], a1[0], a1[1], a1[2], a1[3], a2[0], a2[1], a2[2], a2[3], v25[0], v25[1]);
	v40 = ic4e7c332f69038d1(cx, fp.wrapping_add(16896), v1[0], v1[1], a1[0], a1[1], a1[2], a1[3], a2[0], a2[1], a2[2], a2[3], v23[0], v23[1]);
	{ let v: R<4> = sub64(v39, v40); let lo: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = v.0[r]; r += 1; } R(_o) }; let hi: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = v.0[r + 2]; r += 1; } R(_o) }; { let o: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(14592)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let w: R<2> = bsl_r(v1, lo, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(14592)).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } { let o: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(14592)).wrapping_add(128) as *const u32).add(4 * r)); r += 1; } R(_o) }; let w: R<2> = bsl_r(v1, hi, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(14592)).wrapping_add(128) as *mut u32).add(4 * r), w.0[r]); } } }
	v44 = fla((fp as u64).wrapping_add(14848), 4);
	{ let v: R<4> = cat_w(v29, R([vdupq_n_u32(0); 2])); let lo: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = v.0[r]; r += 1; } R(_o) }; let hi: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = v.0[r + 2]; r += 1; } R(_o) }; { let o: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(14848)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let w: R<2> = bsl_r(v1, lo, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(14848)).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } { let o: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(14848)).wrapping_add(128) as *const u32).add(4 * r)); r += 1; } R(_o) }; let w: R<2> = bsl_r(v1, hi, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(14848)).wrapping_add(128) as *mut u32).add(4 * r), w.0[r]); } } }
	v47 = fla((fp as u64).wrapping_add(15104), 4);
	{ let v: R<4> = cat_w(v31, R([vdupq_n_u32(0); 2])); let lo: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = v.0[r]; r += 1; } R(_o) }; let hi: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = v.0[r + 2]; r += 1; } R(_o) }; { let o: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(15104)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let w: R<2> = bsl_r(v1, lo, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(15104)).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } { let o: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(15104)).wrapping_add(128) as *const u32).add(4 * r)); r += 1; } R(_o) }; let w: R<2> = bsl_r(v1, hi, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(15104)).wrapping_add(128) as *mut u32).add(4 * r), w.0[r]); } } }
	v50 = fla((fp as u64).wrapping_add(15360), 4);
	{ let v: R<4> = cat_w(v27, R([vdupq_n_u32(0); 2])); let lo: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = v.0[r]; r += 1; } R(_o) }; let hi: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = v.0[r + 2]; r += 1; } R(_o) }; { let o: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(15360)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let w: R<2> = bsl_r(v1, lo, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(15360)).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } { let o: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(15360)).wrapping_add(128) as *const u32).add(4 * r)); r += 1; } R(_o) }; let w: R<2> = bsl_r(v1, hi, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(15360)).wrapping_add(128) as *mut u32).add(4 * r), w.0[r]); } } }
	v53 = fla((fp as u64).wrapping_add(15616), 4);
	{ let v: R<4> = cat_w(v33, R([vdupq_n_u32(0); 2])); let lo: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = v.0[r]; r += 1; } R(_o) }; let hi: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = v.0[r + 2]; r += 1; } R(_o) }; { let o: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(15616)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let w: R<2> = bsl_r(v1, lo, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(15616)).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } { let o: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(15616)).wrapping_add(128) as *const u32).add(4 * r)); r += 1; } R(_o) }; let w: R<2> = bsl_r(v1, hi, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(15616)).wrapping_add(128) as *mut u32).add(4 * r), w.0[r]); } } }
	v57 = 0u32;
	'l1: loop {
		v59 = lda_u64(add64(a3, splat64(344u64 as u64)), v1);
		v60 = lo::<2, 4>(v59);
		v62 = ((v57 as u64)).wrapping_mul(8u64);
		v79 = v62.wrapping_shl(5u64 as u32);
		v64 = { let lo: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(14336).wrapping_add((v79 as u64))).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let hi: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(14336).wrapping_add((v79 as u64))).wrapping_add(128) as *const u32).add(4 * r)); r += 1; } R(_o) }; { let mut _o = [Z; 4]; let mut r = 0usize; while r < 4 { _o[r] = if r < 2 { lo.0[r] } else { hi.0[r - 2] }; r += 1; } R(_o) } };
		v65 = add_r(v60, splat(40u32 as u32));
		v67 = idc420d2073e9f552(cx, fp.wrapping_add(18944), v1[0], v1[1], a3[0], a3[1], a3[2], a3[3], v65[0], v65[1], a4[0], a4[1], v57, v64[0], v64[1], v64[2], v64[3]);
		v68 = any(&v1);
		if v68 {
			v70 = v57.wrapping_add(1u32);
			if v68 {
				if ((v70 < 6u32)) {
					v57 = v70;
					continue 'l1;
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
}

