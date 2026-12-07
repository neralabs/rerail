//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, improper_ctypes_definitions, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use rerail_ukl_lanes::x86::avx2::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::x86::avx2_w8::*;
use super::shared::*;

/// `ch_lower`, called.
#[inline(never)]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i01fdc0807e613979(cx: &Cx, fp: *mut u8, k: R<1>, a0: R<2>, a1: R<2>, a2: R<1>, a3: R<1>, a4: R<1>, a5: R<2>, a6: R<1>, a7: R<1>, a8: bool) -> R<1> {
	let mut v25: R<1>;
	let mut v35: R<1>;
	let mut v37: u32;
	let mut v56: u64;
	let mut v58: R<1>;
	let mut v59: R<1>;
	let mut v60: u64;
	let mut v62: R<1>;
	let mut v63: R<1>;
	let mut v64: R<1>;
	let mut v65: u64;
	let mut v67: R<1>;
	let mut v68: R<1>;
	let mut v69: R<1>;
	let mut v70: bool;
	let mut v72: R<2>;
	let mut v73: R<1>;
	let mut v75: R<1>;
	let mut v76: R<1>;
	let mut v77: R<1>;
	let mut v78: bool;
	let mut v80: R<1>;
	let mut v82: R<1>;
	let mut v84: R<2>;
	let mut v85: R<2>;
	let mut v86: R<2>;
	let mut v87: R<2>;
	let mut v88: R<1>;
	let mut v89: R<1>;
	let mut v90: R<2>;
	let mut v91: R<1>;
	let mut v92: R<1>;
	let mut v94: R<1>;
	let mut v95: R<2>;
	let mut v97: R<1>;
	let mut v98: R<2>;
	let mut v100: R<1>;
	let mut v101: R<2>;
	let mut v104: R<1>;
	let mut v105: u32;
	let mut v106: R<1>;
	let mut v107: R<1>;
	let mut v108: bool;
	let mut v152: R<1>;
	let mut v153: R<1>;
	let mut v154: bool;
	let mut v110: R<1>;
	let mut v111: R<1>;
	let mut v157: R<2>;
	let mut v159: R<1>;
	let mut v162: R<1>;
	let mut v163: R<1>;
	let mut v164: R<1>;
	let mut v169: R<1>;
	let mut v170: bool;
	let mut v112: R<2>;
	let mut v113: R<1>;
	let mut v114: R<1>;
	let mut v115: R<1>;
	let mut v116: R<1>;
	let mut v117: R<1>;
	let mut v118: R<1>;
	let mut v119: R<2>;
	let mut v120: R<1>;
	let mut v123: R<1>;
	let mut v126: R<2>;
	let mut v131: R<2>;
	let mut v136: R<2>;
	let mut v137: R<1>;
	let mut v141: R<2>;
	let mut v142: R<2>;
	let mut v143: R<2>;
	let mut v144: R<1>;
	let mut v146: R<1>;
	let mut v147: R<1>;
	let mut v148: R<1>;
	let mut v149: bool;
	let mut v173: R<1>;
	let mut v174: R<1>;
	let mut v177: R<1>;
	let mut v208: R<1>;
	let mut v209: R<2>;
	let mut v210: u32;
	let mut v211: R<1>;
	let mut v213: R<1>;
	let mut v214: R<1>;
	let mut v215: bool;
	let mut v218: R<1>;
	let mut v178: R<2>;
	let mut v179: R<1>;
	let mut v181: R<1>;
	let mut v182: R<1>;
	let mut v183: bool;
	let mut v280: R<1>;
	let mut v281: R<2>;
	let mut v283: R<1>;
	let mut v286: R<1>;
	let mut v224: R<1>;
	let mut v225: R<1>;
	let mut v226: R<1>;
	let mut v227: R<1>;
	let mut v229: R<1>;
	let mut v230: R<1>;
	let mut v232: R<1>;
	let mut v233: R<1>;
	let mut v234: R<1>;
	let mut v236: R<1>;
	let mut v237: R<1>;
	let mut v239: R<1>;
	let mut v240: R<1>;
	let mut v241: R<1>;
	let mut v243: R<1>;
	let mut v250: R<2>;
	let mut v251: R<1>;
	let mut v257: R<2>;
	let mut v275: R<2>;
	let mut v1588: u64;
	let mut v277: R<1>;
	let mut v278: bool;
	let mut v186: R<1>;
	let mut v187: R<2>;
	let mut v188: R<1>;
	let mut v189: R<1>;
	let mut v190: R<1>;
	let mut v191: R<1>;
	let mut v192: R<1>;
	let mut v195: R<1>;
	let mut v196: R<1>;
	let mut v197: R<1>;
	let mut v200: R<1>;
	let mut v201: R<1>;
	let mut v287: R<1>;
	let mut v326: R<1>;
	let mut v327: u32;
	let mut v328: R<1>;
	let mut v329: R<1>;
	let mut v330: R<1>;
	let mut v319: R<1>;
	let mut v320: R<1>;
	let mut v321: R<1>;
	let mut v322: R<1>;
	let mut v202: R<1>;
	let mut v203: bool;
	let mut v331: bool;
	let mut v323: R<1>;
	let mut v324: bool;
	let mut v205: u32;
	let mut v340: R<1>;
	let mut v341: R<1>;
	let mut v342: bool;
	let mut v333: R<1>;
	let mut v334: R<1>;
	let mut v335: R<1>;
	let mut v453: R<1>;
	let mut v454: u32;
	let mut v455: R<2>;
	let mut v456: R<1>;
	let mut v457: R<1>;
	let mut v458: R<1>;
	let mut v459: R<1>;
	let mut v460: R<1>;
	let mut v461: R<1>;
	let mut v345: R<2>;
	let mut v346: R<1>;
	let mut v348: u32;
	let mut v352: R<2>;
	let mut v355: R<1>;
	let mut v356: R<1>;
	let mut v357: R<1>;
	let mut v358: bool;
	let mut v336: R<1>;
	let mut v337: bool;
	let mut v462: bool;
	let mut v361: R<2>;
	let mut v362: R<1>;
	let mut v364: R<1>;
	let mut v365: R<1>;
	let mut v366: R<1>;
	let mut v367: R<1>;
	let mut v373: R<1>;
	let mut v374: R<1>;
	let mut v375: bool;
	let mut v378: R<1>;
	let mut v379: R<1>;
	let mut v446: R<1>;
	let mut v448: R<1>;
	let mut v471: R<1>;
	let mut v472: R<1>;
	let mut v473: bool;
	let mut v464: R<1>;
	let mut v465: R<1>;
	let mut v466: R<1>;
	let mut v396: R<1>;
	let mut v381: R<1>;
	let mut v382: R<1>;
	let mut v383: R<1>;
	let mut v384: R<1>;
	let mut v385: R<1>;
	let mut v387: R<1>;
	let mut v388: R<1>;
	let mut v389: R<1>;
	let mut v390: R<1>;
	let mut v391: R<1>;
	let mut v392: bool;
	let mut v476: bool;
	let mut v467: R<1>;
	let mut v468: bool;
	let mut v399: R<1>;
	let mut v402: R<1>;
	let mut v403: R<1>;
	let mut v406: R<1>;
	let mut v418: R<2>;
	let mut v419: R<2>;
	let mut v426: R<2>;
	let mut v427: R<2>;
	let mut v434: R<1>;
	let mut v480: R<1>;
	let mut v483: R<1>;
	let mut v1363: R<1>;
	let mut v1364: bool;
	let mut v484: R<1>;
	let mut v485: R<1>;
	let mut v486: R<1>;
	let mut v487: R<1>;
	let mut v488: bool;
	let mut v1414: R<1>;
	let mut v1416: R<1>;
	let mut v1417: R<1>;
	let mut v1420: R<1>;
	let mut v1421: R<1>;
	let mut v436: u32;
	let mut v490: bool;
	let mut v493: R<1>;
	let mut v1422: R<1>;
	let mut v1423: bool;
	let mut v517: R<1>;
	let mut v515: R<1>;
	let mut v497: R<2>;
	let mut v498: R<2>;
	let mut v500: R<1>;
	let mut v503: R<1>;
	let mut v504: R<1>;
	let mut v505: R<1>;
	let mut v510: R<1>;
	let mut v511: bool;
	let mut v1446: R<2>;
	let mut v1469: R<1>;
	let mut v1470: u32;
	let mut v1471: R<1>;
	let mut v1472: R<1>;
	let mut v1473: R<1>;
	let mut v518: R<1>;
	let mut v520: R<1>;
	let mut v521: u32;
	let mut v522: R<1>;
	let mut v730: R<1>;
	let mut v731: R<1>;
	let mut v734: R<1>;
	let mut v1474: bool;
	let mut v523: bool;
	let mut v735: R<2>;
	let mut v1586: u64;
	let mut v736: R<2>;
	let mut v1587: u64;
	let mut v738: R<2>;
	let mut v739: R<2>;
	let mut v740: R<1>;
	let mut v742: R<1>;
	let mut v743: R<1>;
	let mut v744: bool;
	let mut v1483: R<1>;
	let mut v1484: R<1>;
	let mut v1485: bool;
	let mut v1476: R<1>;
	let mut v1477: R<1>;
	let mut v1478: R<1>;
	let mut v532: R<1>;
	let mut v536: R<1>;
	let mut v537: R<1>;
	let mut v538: bool;
	let mut v525: R<1>;
	let mut v746: R<2>;
	let mut v1589: u64;
	let mut v748: R<1>;
	let mut v750: R<1>;
	let mut v751: R<1>;
	let mut v752: R<1>;
	let mut v753: R<1>;
	let mut v754: R<1>;
	let mut v755: R<1>;
	let mut v756: R<1>;
	let mut v759: R<1>;
	let mut v760: R<1>;
	let mut v761: R<1>;
	let mut v762: R<1>;
	let mut v1488: R<2>;
	let mut v1489: R<1>;
	let mut v1490: R<1>;
	let mut v1492: R<1>;
	let mut v1494: R<1>;
	let mut v1495: R<1>;
	let mut v1496: R<1>;
	let mut v1497: bool;
	let mut v1479: R<1>;
	let mut v1480: bool;
	let mut v541: R<2>;
	let mut v543: R<1>;
	let mut v546: R<1>;
	let mut v547: R<1>;
	let mut v548: R<1>;
	let mut v553: R<1>;
	let mut v554: bool;
	let mut v526: R<1>;
	let mut v528: R<1>;
	let mut v529: R<1>;
	let mut v530: bool;
	let mut v763: R<1>;
	let mut v764: R<1>;
	let mut v765: bool;
	let mut v1500: R<2>;
	let mut v1501: R<1>;
	let mut v1503: R<1>;
	let mut v1504: R<1>;
	let mut v1505: R<1>;
	let mut v1506: R<1>;
	let mut v1507: R<1>;
	let mut v1508: R<1>;
	let mut v1514: R<1>;
	let mut v1515: R<1>;
	let mut v1518: R<1>;
	let mut v1519: R<1>;
	let mut v1520: R<1>;
	let mut v1521: R<1>;
	let mut v1581: R<1>;
	let mut v1583: R<1>;
	let mut v557: R<1>;
	let mut v558: R<1>;
	let mut v561: R<1>;
	let mut v586: R<1>;
	let mut v587: u32;
	let mut v588: R<1>;
	let mut v769: R<1>;
	let mut v770: R<1>;
	let mut v771: R<1>;
	let mut v772: R<1>;
	let mut v773: R<1>;
	let mut v774: R<1>;
	let mut v1523: R<1>;
	let mut v1524: R<1>;
	let mut v1525: R<1>;
	let mut v1526: R<1>;
	let mut v1527: R<1>;
	let mut v1529: R<1>;
	let mut v1530: R<1>;
	let mut v1531: R<1>;
	let mut v1532: R<1>;
	let mut v1533: R<1>;
	let mut v1534: bool;
	let mut v562: u64;
	let mut v565: R<1>;
	let mut v566: R<1>;
	let mut v567: R<1>;
	let mut v568: bool;
	let mut v589: bool;
	let mut v779: R<1>;
	let mut v782: R<1>;
	let mut v775: R<1>;
	let mut v776: bool;
	let mut v1538: R<1>;
	let mut v1554: R<2>;
	let mut v1555: R<2>;
	let mut v1562: R<2>;
	let mut v1563: R<2>;
	let mut v1570: R<1>;
	let mut v570: R<1>;
	let mut v571: R<1>;
	let mut v574: R<1>;
	let mut v594: R<1>;
	let mut v597: R<1>;
	let mut v598: R<1>;
	let mut v599: bool;
	let mut v591: R<1>;
	let mut v783: R<1>;
	let mut v784: R<1>;
	let mut v786: R<1>;
	let mut v787: R<1>;
	let mut v788: R<1>;
	let mut v789: R<1>;
	let mut v791: R<1>;
	let mut v792: R<1>;
	let mut v795: R<1>;
	let mut v797: R<1>;
	let mut v798: u32;
	let mut v799: R<1>;
	let mut v800: R<1>;
	let mut v801: R<1>;
	let mut v802: R<1>;
	let mut v803: R<1>;
	let mut v1360: u32;
	let mut v575: R<1>;
	let mut v576: R<1>;
	let mut v577: R<1>;
	let mut v578: R<1>;
	let mut v579: bool;
	let mut v602: u64;
	let mut v605: R<1>;
	let mut v606: R<1>;
	let mut v607: R<1>;
	let mut v608: bool;
	let mut v592: R<1>;
	let mut v626: R<1>;
	let mut v627: u32;
	let mut v628: R<1>;
	let mut v804: bool;
	let mut v1572: u32;
	let mut v581: u32;
	let mut v611: R<1>;
	let mut v613: R<1>;
	let mut v616: R<1>;
	let mut v629: bool;
	let mut v815: R<1>;
	let mut v816: R<1>;
	let mut v817: bool;
	let mut v806: R<1>;
	let mut v807: R<1>;
	let mut v808: R<1>;
	let mut v809: R<1>;
	let mut v810: R<1>;
	let mut v617: R<1>;
	let mut v618: R<1>;
	let mut v619: R<1>;
	let mut v620: R<1>;
	let mut v621: bool;
	let mut v633: R<1>;
	let mut v636: R<1>;
	let mut v637: R<1>;
	let mut v638: bool;
	let mut v631: R<1>;
	let mut v820: R<2>;
	let mut v821: R<1>;
	let mut v822: R<1>;
	let mut v825: R<1>;
	let mut v826: R<1>;
	let mut v827: R<1>;
	let mut v828: R<1>;
	let mut v829: R<1>;
	let mut v830: bool;
	let mut v811: R<1>;
	let mut v812: bool;
	let mut v623: u32;
	let mut v641: u64;
	let mut v645: R<1>;
	let mut v646: R<1>;
	let mut v647: R<1>;
	let mut v648: R<1>;
	let mut v649: bool;
	let mut v833: R<1>;
	let mut v834: R<1>;
	let mut v835: R<1>;
	let mut v836: bool;
	let mut v839: R<1>;
	let mut v840: R<1>;
	let mut v860: R<1>;
	let mut v861: R<1>;
	let mut v862: bool;
	let mut v652: u32;
	let mut v655: R<1>;
	let mut v656: R<1>;
	let mut v659: R<1>;
	let mut v842: R<2>;
	let mut v843: R<1>;
	let mut v845: R<1>;
	let mut v848: R<1>;
	let mut v865: R<1>;
	let mut v866: R<1>;
	let mut v869: R<1>;
	let mut v660: R<1>;
	let mut v661: R<1>;
	let mut v662: bool;
	let mut v849: R<1>;
	let mut v850: R<1>;
	let mut v851: R<1>;
	let mut v853: R<1>;
	let mut v854: R<1>;
	let mut v855: R<1>;
	let mut v857: u32;
	let mut v870: R<1>;
	let mut v871: bool;
	let mut v666: R<1>;
	let mut v667: u32;
	let mut v668: R<1>;
	let mut v880: R<1>;
	let mut v881: u32;
	let mut v882: R<1>;
	let mut v875: R<1>;
	let mut v876: R<1>;
	let mut v877: R<1>;
	let mut v878: R<1>;
	let mut v669: bool;
	let mut v883: bool;
	let mut v678: bool;
	let mut v671: R<1>;
	let mut v904: bool;
	let mut v885: R<1>;
	let mut v946: R<1>;
	let mut v947: R<1>;
	let mut v948: R<1>;
	let mut v951: R<1>;
	let mut v952: R<1>;
	let mut v953: R<1>;
	let mut v954: R<1>;
	let mut v955: R<1>;
	let mut v956: R<1>;
	let mut v957: R<1>;
	let mut v959: R<1>;
	let mut v961: R<1>;
	let mut v962: R<1>;
	let mut v964: R<1>;
	let mut v965: R<1>;
	let mut v966: bool;
	let mut v969: R<1>;
	let mut v970: R<1>;
	let mut v971: R<1>;
	let mut v972: R<1>;
	let mut v973: R<1>;
	let mut v682: R<1>;
	let mut v685: R<1>;
	let mut v672: R<1>;
	let mut v674: R<1>;
	let mut v675: R<1>;
	let mut v676: R<1>;
	let mut v908: R<1>;
	let mut v911: R<1>;
	let mut v886: R<1>;
	let mut v888: R<1>;
	let mut v889: R<1>;
	let mut v890: R<1>;
	let mut v891: R<1>;
	let mut v892: R<1>;
	let mut v893: R<1>;
	let mut v895: R<1>;
	let mut v896: R<1>;
	let mut v897: R<1>;
	let mut v898: R<1>;
	let mut v899: R<1>;
	let mut v900: R<1>;
	let mut v901: R<1>;
	let mut v902: R<1>;
	let mut v978: R<1>;
	let mut v981: R<1>;
	let mut v982: R<1>;
	let mut v983: R<1>;
	let mut v984: bool;
	let mut v974: R<1>;
	let mut v975: R<1>;
	let mut v976: bool;
	let mut v686: R<1>;
	let mut v687: R<1>;
	let mut v688: bool;
	let mut v912: R<1>;
	let mut v913: R<1>;
	let mut v914: bool;
	let mut v987: R<1>;
	let mut v988: R<1>;
	let mut v989: bool;
	let mut v992: R<1>;
	let mut v1022: R<1>;
	let mut v1025: R<1>;
	let mut v1026: R<1>;
	let mut v1027: bool;
	let mut v693: R<1>;
	let mut v694: R<1>;
	let mut v695: R<1>;
	let mut v700: R<1>;
	let mut v701: R<1>;
	let mut v702: R<1>;
	let mut v703: bool;
	let mut v920: R<2>;
	let mut v921: R<1>;
	let mut v923: R<1>;
	let mut v924: R<1>;
	let mut v925: R<1>;
	let mut v926: bool;
	let mut v1006: R<1>;
	let mut v1007: R<1>;
	let mut v1008: R<1>;
	let mut v1009: bool;
	let mut v1012: R<1>;
	let mut v995: R<1>;
	let mut v996: R<1>;
	let mut v997: R<1>;
	let mut v998: R<1>;
	let mut v1001: R<1>;
	let mut v1002: R<1>;
	let mut v1004: R<1>;
	let mut v1031: R<1>;
	let mut v1032: R<1>;
	let mut v1033: bool;
	let mut v1036: R<1>;
	let mut v1037: R<1>;
	let mut v706: R<1>;
	let mut v707: R<1>;
	let mut v710: R<1>;
	let mut v929: R<1>;
	let mut v932: R<1>;
	let mut v935: R<1>;
	let mut v1015: R<1>;
	let mut v1016: R<1>;
	let mut v1019: R<1>;
	let mut v1013: R<1>;
	let mut v1045: R<1>;
	let mut v1046: R<1>;
	let mut v1048: R<1>;
	let mut v1049: R<1>;
	let mut v1051: R<1>;
	let mut v1052: R<1>;
	let mut v1056: R<1>;
	let mut v1059: R<1>;
	let mut v1038: R<1>;
	let mut v1040: R<1>;
	let mut v1041: R<1>;
	let mut v1042: bool;
	let mut v711: R<1>;
	let mut v712: R<1>;
	let mut v713: bool;
	let mut v936: R<1>;
	let mut v937: R<1>;
	let mut v938: R<1>;
	let mut v939: R<1>;
	let mut v940: bool;
	let mut v1020: R<1>;
	let mut v1061: R<1>;
	let mut v1062: R<1>;
	let mut v1063: bool;
	let mut v1147: R<1>;
	let mut v1148: R<1>;
	let mut v1151: R<1>;
	let mut v715: R<1>;
	let mut v717: R<1>;
	let mut v720: R<1>;
	let mut v942: u32;
	let mut v1065: R<2>;
	let mut v1066: R<1>;
	let mut v1068: R<1>;
	let mut v1069: R<1>;
	let mut v1070: bool;
	let mut v1073: R<1>;
	let mut v1152: R<1>;
	let mut v1162: R<2>;
	let mut v1175: R<2>;
	let mut v1176: R<2>;
	let mut v1183: R<2>;
	let mut v1184: R<2>;
	let mut v1194: R<1>;
	let mut v1195: u32;
	let mut v1196: R<1>;
	let mut v721: R<1>;
	let mut v722: R<1>;
	let mut v723: R<1>;
	let mut v724: R<1>;
	let mut v725: bool;
	let mut v1080: R<2>;
	let mut v1081: R<1>;
	let mut v1083: R<1>;
	let mut v1084: R<1>;
	let mut v1085: bool;
	let mut v1075: R<1>;
	let mut v1076: R<1>;
	let mut v1077: R<1>;
	let mut v1078: bool;
	let mut v1197: bool;
	let mut v727: u32;
	let mut v1093: R<1>;
	let mut v1095: R<1>;
	let mut v1096: R<1>;
	let mut v1097: R<1>;
	let mut v1098: R<1>;
	let mut v1099: bool;
	let mut v1126: R<1>;
	let mut v1129: R<1>;
	let mut v1237: R<1>;
	let mut v1238: R<1>;
	let mut v1239: bool;
	let mut v1199: R<1>;
	let mut v1103: R<1>;
	let mut v1105: R<1>;
	let mut v1106: R<1>;
	let mut v1108: R<1>;
	let mut v1109: R<1>;
	let mut v1111: R<1>;
	let mut v1112: R<1>;
	let mut v1117: R<1>;
	let mut v1120: R<1>;
	let mut v1134: R<1>;
	let mut v1135: R<1>;
	let mut v1136: R<1>;
	let mut v1137: R<1>;
	let mut v1138: R<1>;
	let mut v1139: R<1>;
	let mut v1140: R<1>;
	let mut v1242: R<2>;
	let mut v1243: R<1>;
	let mut v1245: R<1>;
	let mut v1246: R<1>;
	let mut v1247: R<1>;
	let mut v1248: R<1>;
	let mut v1250: R<1>;
	let mut v1254: R<2>;
	let mut v1257: R<1>;
	let mut v1258: R<1>;
	let mut v1259: bool;
	let mut v1201: R<1>;
	let mut v1206: R<2>;
	let mut v1208: R<1>;
	let mut v1210: R<1>;
	let mut v1212: R<1>;
	let mut v1216: R<1>;
	let mut v1217: R<1>;
	let mut v1230: R<1>;
	let mut v1232: R<1>;
	let mut v1233: R<1>;
	let mut v1234: R<1>;
	let mut v1121: R<1>;
	let mut v1122: R<1>;
	let mut v1123: R<1>;
	let mut v1262: R<2>;
	let mut v1263: R<1>;
	let mut v1264: R<1>;
	let mut v1267: R<1>;
	let mut v1268: R<1>;
	let mut v1269: R<1>;
	let mut v1270: R<1>;
	let mut v1275: R<2>;
	let mut v1276: R<1>;
	let mut v1277: R<1>;
	let mut v1278: bool;
	let mut v1281: R<1>;
	let mut v1282: R<1>;
	let mut v1321: R<1>;
	let mut v1322: R<1>;
	let mut v1323: R<1>;
	let mut v1324: R<1>;
	let mut v1325: R<1>;
	let mut v1326: R<1>;
	let mut v1327: bool;
	let mut v1283: R<1>;
	let mut v1285: R<1>;
	let mut v1288: R<1>;
	let mut v1289: R<1>;
	let mut v1292: R<1>;
	let mut v1304: R<2>;
	let mut v1305: R<2>;
	let mut v1312: R<2>;
	let mut v1313: R<2>;
	let mut v1318: R<1>;
	let mut v1319: bool;
	let mut v1331: R<1>;
	let mut v1334: R<1>;
	let mut v1335: R<1>;
	let mut v1336: R<1>;
	let mut v1337: bool;
	let mut v1357: u32;
	let mut v1340: R<1>;
	let mut v1343: R<1>;
	let mut v1344: bool;
	let mut v1347: R<1>;
	let mut v1348: R<1>;
	let mut v1351: R<1>;
	let mut v1354: R<1>;
	'b5: {
		v25 = k;
		v35 = R([vdupq_n_u32(0); 1]);
		v37 = 0u32;
		v56 = (l64(a0)[first(&v25) & 7] as u64);
		v58 = eq64(a0, splat64(v56 as u64));
		v59 = bic_r(v25, v58);
		v60 = (l64(a1)[first(&v25) & 7] as u64);
		v62 = eq64(a1, splat64(v60 as u64));
		v63 = bic_r(v25, v62);
		v64 = orr_r(v59, v63);
		v65 = (l64(a5)[first(&v25) & 7] as u64);
		v67 = eq64(a5, splat64(v65 as u64));
		v68 = bic_r(v25, v67);
		v69 = orr_r(v64, v68);
		v70 = any(&v69);
		if v70 {
			v72 = fla((fp as u64).wrapping_add(8960), 56);
			v73 = i3b6e57ca838249fe(cx, fp.wrapping_add(23040), v25, a0, a1, a2, a3, v72);
			v75 = ceq_r(v73, R([vdupq_n_u32(0); 1]));
			v76 = and_r(v25, v75);
			v77 = bic_r(v25, v76);
			v78 = any(&v77);
			if v78 {
				v84 = ld_u64(((fp as u64).wrapping_add(8960)) as *const u8, iota(0), 56);
				v85 = fla((fp as u64).wrapping_add(8968), 56);
				v86 = ld_u64(((fp as u64).wrapping_add(8968)) as *const u8, iota(0), 56);
				v87 = fla((fp as u64).wrapping_add(9008), 56);
				v88 = ld_u32(((fp as u64).wrapping_add(9008)) as *const u8, iota(0), 56);
				v89 = id7e601d668251d18(cx, fp.wrapping_add(23040), v77, a0, a1, v84, v86);
				v90 = ia8f87361d9224c45(cx, fp.wrapping_add(23040), v77, a1, v72);
				v91 = i1377ad32dc4f1942(cx, fp.wrapping_add(23040), v77, a0, a1, v72);
				v92 = i10c063c0b82ffab1(cx, fp.wrapping_add(23040), v77, a1, v72);
				v94 = lda_u32(add64(a1, splat64(424u64 as u64)), v77);
				v95 = cat_w(v94, R([vdupq_n_u32(0); 1]));
				v97 = lda_u32(add64(a1, splat64(420u64 as u64)), v77);
				v98 = cat_w(v97, R([vdupq_n_u32(0); 1]));
				v100 = lda_u32(add64(a1, splat64(428u64 as u64)), v77);
				v101 = cat_w(v100, R([vdupq_n_u32(0); 1]));
				(v104, v105, v106, v107) = (v77, 0u32, splat(0u32 as u32), splat(4294967295u32 as u32));
				'l6: loop {
					'b11: {
						v108 = any(&v104);
						if v108 {
							v152 = clt_r(splat(v105 as u32), v88);
							v153 = and_r(v104, v152);
							v154 = any(&v153);
							if v154 {
								'b16: {
									v157 = fla((fp as u64).wrapping_add(30208), 56);
									cpyb((fp as u64).wrapping_add(30208), (fp as u64).wrapping_add(8960), &v153, 56);
									v159 = cne_r(a7, splat(4294967295u32 as u32));
									v162 = and_r(v159, splat(if ((v105 < 64u32)) { u32::MAX } else { 0 }));
									v163 = and_r(v153, v162);
									v164 = bic_r(v153, v162);
									v169 = lda_u32(add64(a5, cat_w(add_r(a7, splat(4u32.wrapping_mul(v105) as u32)), R([vdupq_n_u32(0); 1]))), v163);
									v170 = any(&v164);
									if v170 {
										v173 = ie39300a592942909(cx, fp.wrapping_add(33280), v164, a0, a1, v157, splat(v105 as u32));
										v174 = bsl_r(v164, v173, v169);
										v177 = v174;
										break 'b16;
									} else {
										v177 = v169;
										break 'b16;
									}
								}
								'b25: {
									v178 = ie4a036b19e2d09c1(cx, fp.wrapping_add(23040), v153, a0, a1, v72, a5, a7, splat(v105 as u32), v177);
									v179 = iacdae931604f8811(cx, fp.wrapping_add(23040), v153, a1, v178);
									v181 = ceq_r(v179, R([vdupq_n_u32(0); 1]));
									v182 = and_r(v153, v181);
									v183 = any(&v182);
									if v183 {
										v186 = bsl_r(v182, add_r(v106, splat(1u32 as u32)), v106);
										v187 = fla((fp as u64).wrapping_add(9004), 56);
										v188 = ld_u32(((fp as u64).wrapping_add(9004)) as *const u8, iota(0), 56);
										v189 = cgt_r(v188, splat(0u32 as u32));
										v190 = v189;
										v191 = and_r(v182, v190);
										v192 = ld_u32(((fp as u64).wrapping_add(9004)) as *const u8, iota(0), 56);
										v195 = and_r(v189, ceq_r(v186, v192));
										v196 = and_r(v182, v195);
										v197 = bsl_r(v196, splat(v105 as u32), v107);
										(v200, v201) = (v186, v197);
										break 'b25;
									} else {
										(v200, v201) = (v106, v107);
										break 'b25;
									}
								}
								v202 = bic_r(v153, v76);
								v203 = any(&v202);
								if v203 {
									v205 = v105.wrapping_add(1u32);
									(v104, v105, v106, v107) = (v202, v205, v200, v201);
									continue 'l6;
								} else {
									(v110, v111) = (v200, v201);
									break 'b11;
								}
							} else {
								(v110, v111) = (v106, v107);
								break 'b11;
							}
						} else {
							(v110, v111) = (v106, v107);
							break 'b11;
						}
					}
					'b19: {
						v112 = fla((fp as u64).wrapping_add(8988), 56);
						v113 = ld_u32(((fp as u64).wrapping_add(8988)) as *const u8, iota(0), 56);
						v114 = ceq_r(v113, splat(0u32 as u32));
						v115 = ceq_r(v89, R([vdupq_n_u32(0); 1]));
						v116 = and_r(v114, v115);
						v117 = v116;
						v118 = and_r(v77, v117);
						v119 = fla((fp as u64).wrapping_add(9004), 56);
						v120 = ld_u32(((fp as u64).wrapping_add(9004)) as *const u8, iota(0), 56);
						v123 = and_r(v116, ceq_r(v120, add_r(v110, splat(1u32 as u32))));
						v126 = add64(a1, cat_w(add_r(a4, splat(0u32 as u32)), R([vdupq_n_u32(0); 1])));
						sta_u32_o(v126, v77, (lo::<1, 2>(v84)));
						v131 = add64(a1, cat_w(add_r(a4, splat(4u32 as u32)), R([vdupq_n_u32(0); 1])));
						sta_u32_o(v131, v77, (lo::<1, 2>(v86)));
						v136 = add64(a1, cat_w(add_r(a4, splat(8u32 as u32)), R([vdupq_n_u32(0); 1])));
						v137 = lo::<1, 2>(v90);
						sta_u32_o(v136, v77, v137);
						v141 = add64(a1, cat_w(add_r(a4, splat(12u32 as u32)), R([vdupq_n_u32(0); 1])));
						v142 = v84;
						v143 = add64(a0, splat64(204u64 as u64));
						v144 = lda_u32(v143, v77);
						v146 = ceq_r(v144, splat(4294967295u32 as u32));
						v147 = and_r(v77, v146);
						v148 = bic_r(v77, v147);
						v149 = any(&v148);
						if v149 {
							'b22: {
								v208 = lda_u32(v143, v148);
								v209 = v142;
								v210 = (words1(v208)[first(&v148) & 7] as u32);
								v211 = ibe52c7a0d524724e(cx, fp.wrapping_add(31232), v148, a0, v210, 0u32, v209);
								v213 = ceq_r(v211, splat(4294967295u32 as u32));
								v214 = bic_r(v148, v213);
								v215 = any(&v214);
								if v215 {
									v280 = lda_u32(v143, v214);
									v281 = i59dd7146e4432b86(cx, fp.wrapping_add(31232), v214, a0, v280, v211, splat(1u32 as u32));
									v283 = bsl_r(v214, (lo::<1, 2>(v281)), splat(4294967295u32 as u32));
									v286 = v283;
									break 'b22;
								} else {
									v286 = splat(4294967295u32 as u32);
									break 'b22;
								}
							}
							v287 = bsl_r(v148, v286, splat(4294967295u32 as u32));
							v218 = v287;
							break 'b19;
						} else {
							v218 = splat(4294967295u32 as u32);
							break 'b19;
						}
					}
					'b27: {
						sta_u32_o(v141, v77, v218);
						sta_u32_o(add64(a1, cat_w(add_r(a4, splat(16u32 as u32)), R([vdupq_n_u32(0); 1]))), v77, v111);
						v224 = v89;
						v225 = bic_r(v77, v224);
						v226 = v123;
						v227 = bic_r(v225, v226);
						v229 = bsl_r(v225, bsl_r(v227, splat(1u32 as u32), splat(2u32 as u32)), splat(0u32 as u32));
						v230 = ld_u32(((fp as u64).wrapping_add(8988)) as *const u8, iota(0), 56);
						v232 = ceq_r(v230, splat(1u32 as u32));
						v233 = and_r(v77, v232);
						v234 = bic_r(v233, v224);
						v236 = bsl_r(v233, bsl_r(v234, splat(3u32 as u32), splat(5u32 as u32)), v229);
						v237 = ld_u32(((fp as u64).wrapping_add(8988)) as *const u8, iota(0), 56);
						v239 = ceq_r(v237, splat(2u32 as u32));
						v240 = and_r(v77, v239);
						v241 = bic_r(v240, v224);
						v243 = bsl_r(v240, bsl_r(v241, splat(4u32 as u32), splat(6u32 as u32)), v236);
						sta_u32_o(add64(a1, cat_w(add_r(a4, splat(20u32 as u32)), R([vdupq_n_u32(0); 1]))), v77, v243);
						v250 = add64(a1, cat_w(add_r(a4, splat(24u32 as u32)), R([vdupq_n_u32(0); 1])));
						v251 = bic_r(v77, v226);
						sta_u32_o(v250, v77, add_r(v88, bsl_r(v251, splat(0u32 as u32), splat(1u32 as u32))));
						v257 = add64(a1, cat_w(add_r(a4, splat(28u32 as u32)), R([vdupq_n_u32(0); 1])));
						sta_u32(v257, v77, splat(0u32 as u32));
						sta_u32_o(add64(a1, cat_w(add_r(a4, splat(32u32 as u32)), R([vdupq_n_u32(0); 1]))), v77, v91);
						sta_u32_o(add64(a1, cat_w(add_r(a4, splat(36u32 as u32)), R([vdupq_n_u32(0); 1]))), v77, a2);
						sta_u32_o(add64(a1, cat_w(add_r(a4, splat(40u32 as u32)), R([vdupq_n_u32(0); 1]))), v77, a3);
						sta_u32_o(add64(a1, cat_w(add_r(a4, splat(44u32 as u32)), R([vdupq_n_u32(0); 1]))), v77, splat(0u32 as u32));
						v275 = fla((fp as u64).wrapping_add(14592), 4);
						v1588 = (fp as u64).wrapping_add(14592);
						{ let v = splat(0u32 as u32); { let o: R<1> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(14592)).wrapping_add(0) as *const u32).add(8 * r)))); let w: R<1> = bsl_r(v77, v, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(14592)).wrapping_add(0) as *mut u32).add(8 * r), w.0[r]); } } }
						v277 = and_r(v77, v226);
						v278 = any(&v277);
						if v278 {
							sta_u32_o(add64(a1, cat_w(add_r(a4, splat(48u32 as u32)), R([vdupq_n_u32(0); 1]))), v277, splat(7u32 as u32));
							sta_u32_o(add64(a1, cat_w(add_r(a4, splat(52u32 as u32)), R([vdupq_n_u32(0); 1]))), v277, v137);
							sta_u32_o(add64(a1, cat_w(add_r(a4, splat(56u32 as u32)), R([vdupq_n_u32(0); 1]))), v277, v91);
							sta_u32_o(add64(a1, cat_w(add_r(a4, splat(60u32 as u32)), R([vdupq_n_u32(0); 1]))), v277, splat(511u32 as u32));
							sta_u32_o(add64(a1, cat_w(add_r(a4, splat(64u32 as u32)), R([vdupq_n_u32(0); 1]))), v277, splat(4294967295u32 as u32));
							sta_u32_o(add64(a1, cat_w(add_r(a4, splat(68u32 as u32)), R([vdupq_n_u32(0); 1]))), v277, splat(4294967295u32 as u32));
							sta_u32_o(add64(a1, cat_w(add_r(a4, splat(72u32 as u32)), R([vdupq_n_u32(0); 1]))), v277, splat(0u32 as u32));
							(v326, v327, v328, v329, v330) = (v277, 0u32, splat(0u32 as u32), v76, splat(0u32 as u32));
							'l26: loop {
								'b36: {
									v331 = any(&v326);
									if v331 {
										v340 = clt_r(splat(v327 as u32), v91);
										v341 = and_r(v326, v340);
										v342 = any(&v341);
										if v342 {
											'b46: {
												v345 = fla((fp as u64).wrapping_add(15872), 8);
												v346 = ie7f6fa4779a69400(cx, fp.wrapping_add(23040), v341, a0, a1, v72, v327, v345);
												v348 = 20u32.wrapping_add(4u32.wrapping_mul(v327));
												v352 = add64(a1, cat_w(add_r(a4, splat(4u32.wrapping_mul(v348) as u32)), R([vdupq_n_u32(0); 1])));
												sta_u32(v352, v341, splat(0u32 as u32));
												v355 = ceq_r(v346, splat(1u32 as u32));
												v356 = and_r(v341, v355);
												v357 = bic_r(v341, v355);
												v358 = any(&v356);
												if v358 {
													v361 = ld64n((fp as u64).wrapping_add(15872) as u64);
													v362 = ie20f9b2bb1b6729c(cx, fp.wrapping_add(23040), v356, a1, a4, splat(v348 as u32), v361);
													v364 = cne_r(v362, splat(4294967295u32 as u32));
													v365 = and_r(v356, v364);
													v366 = bic_r(v356, v364);
													v367 = bsl_r(v365, splat(3u32 as u32), v346);
													v373 = lda_u32(add64(a1, cat_w(add_r(a4, mul_r(splat(4u32 as u32), add_r(v362, splat(1u32 as u32)))), R([vdupq_n_u32(0); 1]))), v365);
													v374 = bsl_r(v365, v373, splat(0u32 as u32));
													v375 = any(&v366);
													if v375 {
														v396 = bsl_r(v366, splat(((65024u32 | v327.wrapping_shl(16u32 as u32))) as u32), v374);
														(v378, v379) = (v367, v396);
														break 'b46;
													} else {
														(v378, v379) = (v367, v374);
														break 'b46;
													}
												} else {
													(v378, v379) = (v346, splat(0u32 as u32));
													break 'b46;
												}
											}
											'b56: {
												v381 = ceq_r(v378, splat(6u32 as u32));
												v382 = and_r(v357, v381);
												v383 = bic_r(v357, v381);
												v384 = bsl_r(v382, splat(6u32 as u32), v328);
												v385 = orr_r(v329, v382);
												v387 = ceq_r(v378, splat(0u32 as u32));
												v388 = and_r(v383, v387);
												v389 = bsl_r(v388, splat(8u32 as u32), v384);
												v390 = orr_r(v385, v388);
												v391 = bic_r(v341, v390);
												v392 = any(&v391);
												if v392 {
													v399 = ceq_r(v378, splat(4u32 as u32));
													v402 = orr_r(v399, ceq_r(v378, splat(5u32 as u32)));
													v403 = and_r(v391, v402);
													v406 = bsl_r(v403, orr_r(v330, splat(1u32.wrapping_shl(v327 as u32) as u32)), v330);
													sta_u32(v352, v391, v378);
													sta_u32(add64(a1, cat_w(add_r(a4, splat(4u32.wrapping_mul(v348.wrapping_add(1u32)) as u32)), R([vdupq_n_u32(0); 1]))), v391, v379);
													v418 = add64(a1, cat_w(add_r(a4, splat(4u32.wrapping_mul(v348.wrapping_add(2u32)) as u32)), R([vdupq_n_u32(0); 1])));
													v419 = ld64n((fp as u64).wrapping_add(15872) as u64);
													sta_u32(v418, v391, (lo::<1, 2>(v419)));
													v426 = add64(a1, cat_w(add_r(a4, splat(4u32.wrapping_mul(v348.wrapping_add(3u32)) as u32)), R([vdupq_n_u32(0); 1])));
													v427 = ld64n((fp as u64).wrapping_add(15872) as u64);
													sta_u32(v426, v391, (lo::<1, 2>(shr64(v427, (32u64 as u32) % 64))));
													v434 = v406;
													break 'b56;
												} else {
													v434 = v330;
													break 'b56;
												}
											}
											if v392 {
												v436 = v327.wrapping_add(1u32);
												(v326, v327, v328, v329, v330) = (v391, v436, v389, v390, v434);
												continue 'l26;
											} else {
												(v333, v334, v335) = (v390, v434, v389);
												break 'b36;
											}
										} else {
											(v333, v334, v335) = (v329, v330, v328);
											break 'b36;
										}
									} else {
										(v333, v334, v335) = (v329, v330, v328);
										break 'b36;
									}
								}
								v336 = bic_r(v277, v333);
								v337 = any(&v336);
								if v337 {
									sta_u32_o(add64(a1, cat_w(add_r(a4, splat(76u32 as u32)), R([vdupq_n_u32(0); 1]))), v336, v334);
									v446 = bsl_r(v336, add_r(splat(12u32 as u32), add_r(splat(8u32 as u32), mul_r(splat(4u32 as u32), v91))), splat(12u32 as u32));
									{ let v = splat(1u32 as u32); { let o: R<1> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(14592)).wrapping_add(0) as *const u32).add(8 * r)))); let w: R<1> = bsl_r(v336, v, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(14592)).wrapping_add(0) as *mut u32).add(8 * r), w.0[r]); } } }
									v448 = bsl_r(v336, splat(if false { u32::MAX } else { 0 }), splat(if true { u32::MAX } else { 0 }));
									(v319, v320, v321, v322) = (v333, v446, v335, v448);
									break 'b27;
								} else {
									(v319, v320, v321, v322) = (v333, splat(12u32 as u32), v335, splat(if true { u32::MAX } else { 0 }));
									break 'b27;
								}
							}
						} else {
							(v319, v320, v321, v322) = (v76, splat(12u32 as u32), splat(0u32 as u32), splat(if true { u32::MAX } else { 0 }));
							break 'b27;
						}
					}
					v323 = bic_r(v77, v319);
					v324 = any(&v323);
					if v324 {
						(v453, v454, v455, v456, v457, v458, v459, v460, v461) = (v323, 0u32, splat64(0u64 as u64), v320, v319, v321, splat(v37 as u32), splat(v37 as u32), v322);
						'l37: loop {
							'b49: {
								v462 = any(&v453);
								if v462 {
									v471 = clt_r(splat(v454 as u32), v88);
									v472 = and_r(v453, v471);
									v473 = any(&v472);
									if v473 {
										'b57: {
											v476 = (v454 == 0u32);
											if v476 {
												v480 = bsl_r(v472, cne_r(v111, splat(4294967295u32 as u32)), splat(if v476 { u32::MAX } else { 0 }));
												v483 = v480;
												break 'b57;
											} else {
												v483 = splat(if v476 { u32::MAX } else { 0 });
												break 'b57;
											}
										}
										'b67: {
											v484 = v483;
											v485 = and_r(v472, v484);
											v486 = bic_r(v472, v484);
											v487 = bsl_r(v485, v111, splat(4294967295u32 as u32));
											v488 = any(&v486);
											if v488 {
												'b70: {
													v490 = (v454 > 0u32);
													if v490 {
														v517 = splat(if v490 { u32::MAX } else { 0 });
														break 'b70;
													} else {
														v515 = bsl_r(v486, cne_r(v111, splat(4294967295u32 as u32)), splat(if v490 { u32::MAX } else { 0 }));
														v517 = v515;
														break 'b70;
													}
												}
												v518 = orr_r(v517, v123);
												(v520, v521, v522) = (v486, 0u32, v487);
												'l74: loop {
													'b87: {
														v523 = any(&v520);
														if v523 {
															v532 = clt_r(splat(v521 as u32), v88);
															v536 = and_r(and_r(v532, ceq_r(v522, splat(4294967295u32 as u32))), v518);
															v537 = and_r(v520, v536);
															v538 = any(&v537);
															if v538 {
																'b100: {
																	v541 = fla((fp as u64).wrapping_add(30208), 56);
																	cpyb((fp as u64).wrapping_add(30208), (fp as u64).wrapping_add(8960), &v537, 56);
																	v543 = cne_r(a7, splat(4294967295u32 as u32));
																	v546 = and_r(v543, splat(if ((v521 < 64u32)) { u32::MAX } else { 0 }));
																	v547 = and_r(v537, v546);
																	v548 = bic_r(v537, v546);
																	v553 = lda_u32(add64(a5, cat_w(add_r(a7, splat(4u32.wrapping_mul(v521) as u32)), R([vdupq_n_u32(0); 1]))), v547);
																	v554 = any(&v548);
																	if v554 {
																		v557 = ie39300a592942909(cx, fp.wrapping_add(33280), v548, a0, a1, v541, splat(v521 as u32));
																		v558 = bsl_r(v548, v557, v553);
																		v561 = v558;
																		break 'b100;
																	} else {
																		v561 = v553;
																		break 'b100;
																	}
																}
																'b115: {
																	v562 = (v521 as u64);
																	v565 = eq64(and_r(shr64(v455, (v562 as u32) % 64), splat64(1u64 as u64)), splat64(0u64 as u64));
																	v566 = v565;
																	v567 = and_r(v537, v566);
																	v568 = any(&v567);
																	if v568 {
																		v570 = ie76c26309ac223da(cx, fp.wrapping_add(23040), v567, a0, a1, v72, a4, v456, a5, a7, v521, v561, v89, v123, v90);
																		v571 = bsl_r(v567, v570, v565);
																		v574 = v571;
																		break 'b115;
																	} else {
																		v574 = v565;
																		break 'b115;
																	}
																}
																v575 = v574;
																v576 = and_r(v537, v575);
																v577 = bsl_r(v576, splat(v521 as u32), v522);
																v578 = bic_r(v537, v457);
																v579 = any(&v578);
																if v579 {
																	v581 = v521.wrapping_add(1u32);
																	(v520, v521, v522) = (v578, v581, v577);
																	continue 'l74;
																} else {
																	v525 = v577;
																	break 'b87;
																}
															} else {
																v525 = v522;
																break 'b87;
															}
														} else {
															v525 = v522;
															break 'b87;
														}
													}
													v526 = bic_r(v486, v457);
													v528 = ceq_r(v525, splat(4294967295u32 as u32));
													v529 = and_r(v526, v528);
													v530 = any(&v529);
													if v530 {
														(v586, v587, v588) = (v529, 0u32, v525);
														'l101: loop {
															'b118: {
																v589 = any(&v586);
																if v589 {
																	v594 = clt_r(splat(v587 as u32), v88);
																	v597 = and_r(v594, ceq_r(v588, splat(4294967295u32 as u32)));
																	v598 = and_r(v586, v597);
																	v599 = any(&v598);
																	if v599 {
																		'b129: {
																			v602 = (v587 as u64);
																			v605 = eq64(and_r(shr64(v455, (v602 as u32) % 64), splat64(1u64 as u64)), splat64(0u64 as u64));
																			v606 = v605;
																			v607 = and_r(v598, v606);
																			v608 = any(&v607);
																			if v608 {
																				v611 = ifbe0f2fdeb4eadd7(cx, fp.wrapping_add(23040), v607, a0, a1, v72, a5, a7, splat(v587 as u32), v455, a4, v456);
																				v613 = bsl_r(v607, ceq_r(v611, R([vdupq_n_u32(0); 1])), v605);
																				v616 = v613;
																				break 'b129;
																			} else {
																				v616 = v605;
																				break 'b129;
																			}
																		}
																		v617 = v616;
																		v618 = and_r(v598, v617);
																		v619 = bsl_r(v618, splat(v587 as u32), v588);
																		v620 = bic_r(v598, v457);
																		v621 = any(&v620);
																		if v621 {
																			v623 = v587.wrapping_add(1u32);
																			(v586, v587, v588) = (v620, v623, v619);
																			continue 'l101;
																		} else {
																			v591 = v619;
																			break 'b118;
																		}
																	} else {
																		v591 = v588;
																		break 'b118;
																	}
																} else {
																	v591 = v588;
																	break 'b118;
																}
															}
															v592 = bic_r(v529, v457);
															(v626, v627, v628) = (v592, 0u32, v591);
															'l126: loop {
																'b139: {
																	v629 = any(&v626);
																	if v629 {
																		v633 = clt_r(splat(v627 as u32), v88);
																		v636 = and_r(v633, ceq_r(v628, splat(4294967295u32 as u32)));
																		v637 = and_r(v626, v636);
																		v638 = any(&v637);
																		if v638 {
																			v641 = (v627 as u64);
																			v645 = eq64(and_r(shr64(v455, (v641 as u32) % 64), splat64(1u64 as u64)), splat64(0u64 as u64));
																			v646 = and_r(v637, v645);
																			v647 = bsl_r(v646, splat(v627 as u32), v628);
																			v648 = bic_r(v637, v457);
																			v649 = any(&v648);
																			if v649 {
																				v652 = v627.wrapping_add(1u32);
																				(v626, v627, v628) = (v648, v652, v647);
																				continue 'l126;
																			} else {
																				v631 = v647;
																				break 'b139;
																			}
																		} else {
																			v631 = v628;
																			break 'b139;
																		}
																	} else {
																		v631 = v628;
																		break 'b139;
																	}
																}
																'b153: {
																	if a8 {
																		v655 = i7499df45165795d1(cx, fp.wrapping_add(23040), v592, a0, a1, v72, a5, a7, v631);
																		v656 = bsl_r(v592, v655, splat(if a8 { u32::MAX } else { 0 }));
																		v659 = v656;
																		break 'b153;
																	} else {
																		v659 = splat(if a8 { u32::MAX } else { 0 });
																		break 'b153;
																	}
																}
																v660 = v659;
																v661 = and_r(v592, v660);
																v662 = any(&v661);
																if v662 {
																	(v666, v667, v668) = (v661, 0u32, splat(4294967295u32 as u32));
																	'l162: loop {
																		'b173: {
																			v669 = any(&v666);
																			if v669 {
																				'b180: {
																					v678 = (v667 < 64u32);
																					if v678 {
																						v682 = bsl_r(v666, ceq_r(v668, splat(4294967295u32 as u32)), splat(if v678 { u32::MAX } else { 0 }));
																						v685 = v682;
																						break 'b180;
																					} else {
																						v685 = splat(if v678 { u32::MAX } else { 0 });
																						break 'b180;
																					}
																				}
																				v686 = v685;
																				v687 = and_r(v666, v686);
																				v688 = any(&v687);
																				if v688 {
																					'b205: {
																						v693 = lda_u8(add64(a5, cat_w(add_r(a6, splat(v667 as u32)), R([vdupq_n_u32(0); 1]))), v687);
																						v694 = v693;
																						v695 = clt_r(v694, v88);
																						v700 = and_r(v695, eq64(and_r(shrv64(v455, and_r(lo::<1, 2>(cat_w(v693, R([vdupq_n_u32(0); 1]))), splat(63))), splat64(1u64 as u64)), splat64(0u64 as u64)));
																						v701 = v700;
																						v702 = and_r(v687, v701);
																						v703 = any(&v702);
																						if v703 {
																							v706 = i7499df45165795d1(cx, fp.wrapping_add(23040), v702, a0, a1, v72, a5, a7, v694);
																							v707 = bsl_r(v702, v706, v700);
																							v710 = v707;
																							break 'b205;
																						} else {
																							v710 = v700;
																							break 'b205;
																						}
																					}
																					'b218: {
																						v711 = v710;
																						v712 = and_r(v687, v711);
																						v713 = any(&v712);
																						if v713 {
																							v715 = ifbe0f2fdeb4eadd7(cx, fp.wrapping_add(23040), v712, a0, a1, v72, a5, a7, v694, v455, a4, v456);
																							v717 = bsl_r(v712, ceq_r(v715, R([vdupq_n_u32(0); 1])), v710);
																							v720 = v717;
																							break 'b218;
																						} else {
																							v720 = v710;
																							break 'b218;
																						}
																					}
																					v721 = v720;
																					v722 = and_r(v687, v721);
																					v723 = bsl_r(v722, v694, v668);
																					v724 = bic_r(v687, v457);
																					v725 = any(&v724);
																					if v725 {
																						v727 = v667.wrapping_add(1u32);
																						(v666, v667, v668) = (v724, v727, v723);
																						continue 'l162;
																					} else {
																						v671 = v723;
																						break 'b173;
																					}
																				} else {
																					v671 = v668;
																					break 'b173;
																				}
																			} else {
																				v671 = v668;
																				break 'b173;
																			}
																		}
																		v672 = bic_r(v661, v457);
																		v674 = cne_r(v671, splat(4294967295u32 as u32));
																		v675 = and_r(v672, v674);
																		v676 = bsl_r(v675, v671, v631);
																		v493 = v676;
																		break 'b67;
																	}
																} else {
																	v493 = v631;
																	break 'b67;
																}
															}
														}
													} else {
														v493 = v525;
														break 'b67;
													}
												}
											} else {
												v493 = v487;
												break 'b67;
											}
										}
										'b75: {
											v497 = bsl_w(v472, orr_r(v455, shlv64(splat64(1u64 as u64), and_r(lo::<1, 2>(cat_w(v493, R([vdupq_n_u32(0); 1]))), splat(63)))), v455);
											v498 = fla((fp as u64).wrapping_add(30208), 56);
											cpyb((fp as u64).wrapping_add(30208), (fp as u64).wrapping_add(8960), &v472, 56);
											v500 = cne_r(a7, splat(4294967295u32 as u32));
											v503 = and_r(v500, clt_r(v493, splat(64u32 as u32)));
											v504 = and_r(v472, v503);
											v505 = bic_r(v472, v503);
											v510 = lda_u32(add64(a5, cat_w(add_r(a7, mul_r(splat(4u32 as u32), v493)), R([vdupq_n_u32(0); 1]))), v504);
											v511 = any(&v505);
											if v511 {
												v730 = ie39300a592942909(cx, fp.wrapping_add(33280), v505, a0, a1, v498, v493);
												v731 = bsl_r(v505, v730, v510);
												v734 = v731;
												break 'b75;
											} else {
												v734 = v510;
												break 'b75;
											}
										}
										'b88: {
											v735 = fla((fp as u64).wrapping_add(16128), 4);
											v1586 = (fp as u64).wrapping_add(16128);
											v736 = fla((fp as u64).wrapping_add(16384), 4);
											v1587 = (fp as u64).wrapping_add(16384);
											ie01549d7e7647f67(cx, fp.wrapping_add(23040), v472, a0, a1, v72, v734, v1586, v1587);
											v738 = ie4a036b19e2d09c1(cx, fp.wrapping_add(23040), v472, a0, a1, v72, a5, a7, v493, v734);
											v739 = ie91537f9c653aca5(cx, fp.wrapping_add(23040), v472, a0, a1, v72, a5, a7, v493, v734);
											v740 = ic9822c7b81ca3ad4(cx, fp.wrapping_add(23040), v472, a0, a1, v72, a5, a7, v493, v734);
											v742 = eq64(v738, v101);
											v743 = and_r(v472, v742);
											v744 = any(&v743);
											if v744 {
												v746 = fla((fp as u64).wrapping_add(17408), 4);
												v1589 = (fp as u64).wrapping_add(17408);
												{ let v = v456; { let o: R<1> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(17408)).wrapping_add(0) as *const u32).add(8 * r)))); let w: R<1> = bsl_r(v743, v, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(17408)).wrapping_add(0) as *mut u32).add(8 * r), w.0[r]); } } }
												v748 = i364c8ee2040a5e51(cx, fp.wrapping_add(23040), v743, a0, a1, v72, a4, v456, a5, a7, v493, v734, v1588, v1589);
												v750 = cne_r(v748, splat(0u32 as u32));
												v751 = and_r(v743, v750);
												v752 = bsl_r(v751, v748, v458);
												v753 = orr_r(v457, v751);
												v754 = bic_r(v743, v753);
												v755 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((fp as u64).wrapping_add(17408)).wrapping_add(0) as *const u32).add(8 * r))));
												v756 = bsl_r(v754, v755, v456);
												(v759, v760, v761, v762) = (v754, v753, v756, v752);
												break 'b88;
											} else {
												(v759, v760, v761, v762) = (v35, v457, v456, v458);
												break 'b88;
											}
										}
										'b104: {
											v763 = bic_r(v472, v759);
											v764 = bic_r(v763, v760);
											v765 = any(&v764);
											if v765 {
												'b111: {
													if v476 {
														v779 = bsl_r(v764, cne_r(v111, splat(4294967295u32 as u32)), splat(if v476 { u32::MAX } else { 0 }));
														v782 = v779;
														break 'b111;
													} else {
														v782 = splat(if v476 { u32::MAX } else { 0 });
														break 'b111;
													}
												}
												v783 = ceq_r(v111, splat(4294967295u32 as u32));
												v784 = eq64(v738, v95);
												v786 = orr_r(v783, v784);
												v787 = bic_r(v764, v786);
												v788 = v782;
												v789 = bic_r(v787, v788);
												v791 = clt_r(v493, v111);
												v792 = bic_r(v789, v791);
												v795 = bsl_r(v787, bsl_r(v789, bsl_r(v792, splat(3u32 as u32), splat(4u32 as u32)), splat(2u32 as u32)), splat(0u32 as u32));
												(v797, v798, v799, v800, v801, v802, v803) = (v764, 0u32, v762, v760, splat(if false { u32::MAX } else { 0 }), splat(if false { u32::MAX } else { 0 }), v460);
												'l119: loop {
													'b134: {
														v804 = any(&v797);
														if v804 {
															v815 = clt_r(splat(v798 as u32), v740);
															v816 = and_r(v797, v815);
															v817 = any(&v816);
															if v817 {
																'b150: {
																	v820 = fla((fp as u64).wrapping_add(18688), 8);
																	v821 = ic2a298f3ce5d9fa0(cx, fp.wrapping_add(23040), v816, a0, a1, v72, a5, a7, v493, v734, splat(v798 as u32), v820);
																	v822 = ceq_r(v821, splat(0u32 as u32));
																	v825 = orr_r(v822, ceq_r(v821, splat(254u32 as u32)));
																	v826 = and_r(v816, v825);
																	v827 = bsl_r(v826, splat(8u32 as u32), v799);
																	v828 = orr_r(v800, v826);
																	v829 = bic_r(v816, v828);
																	v830 = any(&v829);
																	if v830 {
																		'b154: {
																			v833 = ceq_r(v821, splat(1u32 as u32));
																			v834 = v833;
																			v835 = and_r(v829, v834);
																			v836 = any(&v835);
																			if v836 {
																				v842 = ld64n((fp as u64).wrapping_add(18688) as u64);
																				v843 = ie20f9b2bb1b6729c(cx, fp.wrapping_add(23040), v835, a1, a4, v761, v842);
																				v845 = bsl_r(v835, ceq_r(v843, splat(4294967295u32 as u32)), v833);
																				v848 = v845;
																				break 'b154;
																			} else {
																				v848 = v833;
																				break 'b154;
																			}
																		}
																		v849 = v848;
																		v850 = and_r(v829, v849);
																		v851 = bsl_r(v850, splat(if true { u32::MAX } else { 0 }), v801);
																		v853 = ceq_r(v821, splat(6u32 as u32));
																		v854 = and_r(v829, v853);
																		v855 = bsl_r(v854, splat(if true { u32::MAX } else { 0 }), v802);
																		(v839, v840) = (v851, v855);
																		break 'b150;
																	} else {
																		(v839, v840) = (v801, v802);
																		break 'b150;
																	}
																}
																if v830 {
																	v857 = v798.wrapping_add(1u32);
																	(v797, v798, v799, v800, v801, v802, v803) = (v829, v857, v827, v828, v839, v840, v821);
																	continue 'l119;
																} else {
																	(v806, v807, v808, v809, v810) = (v828, v827, v839, v840, v821);
																	break 'b134;
																}
															} else {
																(v806, v807, v808, v809, v810) = (v800, v799, v801, v802, v803);
																break 'b134;
															}
														} else {
															(v806, v807, v808, v809, v810) = (v800, v799, v801, v802, v803);
															break 'b134;
														}
													}
													v811 = bic_r(v764, v806);
													v812 = any(&v811);
													if v812 {
														'b157: {
															v860 = v784;
															v861 = bic_r(v811, v860);
															v862 = any(&v861);
															if v862 {
																v865 = i367b1137230b68c8(cx, fp.wrapping_add(23040), v861, a1, v739, v740);
																v866 = bsl_r(v861, v865, splat(4294967295u32 as u32));
																v869 = v866;
																break 'b157;
															} else {
																v869 = splat(4294967295u32 as u32);
																break 'b157;
															}
														}
														'b164: {
															v870 = and_r(v811, v860);
															v871 = any(&v870);
															if v871 {
																(v880, v881, v882) = (v870, 0u32, splat(4294967295u32 as u32));
																'l163: loop {
																	'b176: {
																		v883 = any(&v880);
																		if v883 {
																			'b181: {
																				v904 = (v881 < 6u32);
																				if v904 {
																					v908 = bsl_r(v880, ceq_r(v882, splat(4294967295u32 as u32)), splat(if v904 { u32::MAX } else { 0 }));
																					v911 = v908;
																					break 'b181;
																				} else {
																					v911 = splat(if v904 { u32::MAX } else { 0 });
																					break 'b181;
																				}
																			}
																			v912 = v911;
																			v913 = and_r(v880, v912);
																			v914 = any(&v913);
																			if v914 {
																				'b206: {
																					v920 = add64(a1, splat64(((320u32.wrapping_add(4u32.wrapping_mul(7u32.wrapping_add(v881))) as u64)) as u64));
																					v921 = lda_u32(v920, v913);
																					v923 = ne64(cat_w(v921, R([vdupq_n_u32(0); 1])), splat64((0i64 as i64) as u64));
																					v924 = v923;
																					v925 = and_r(v913, v924);
																					v926 = any(&v925);
																					if v926 {
																						v929 = lda_u32(v920, v925);
																						v932 = bsl_r(v925, eq64(cat_w(v929, R([vdupq_n_u32(0); 1])), v739), v923);
																						v935 = v932;
																						break 'b206;
																					} else {
																						v935 = v923;
																						break 'b206;
																					}
																				}
																				v936 = v935;
																				v937 = and_r(v913, v936);
																				v938 = bsl_r(v937, splat(v881 as u32), v882);
																				v939 = bic_r(v913, v806);
																				v940 = any(&v939);
																				if v940 {
																					v942 = v881.wrapping_add(1u32);
																					(v880, v881, v882) = (v939, v942, v938);
																					continue 'l163;
																				} else {
																					v885 = v938;
																					break 'b176;
																				}
																			} else {
																				v885 = v882;
																				break 'b176;
																			}
																		} else {
																			v885 = v882;
																			break 'b176;
																		}
																	}
																	v886 = bic_r(v870, v806);
																	v888 = ceq_r(v885, splat(4294967295u32 as u32));
																	v889 = and_r(v886, v888);
																	v890 = bsl_r(v889, splat(7u32 as u32), v807);
																	v891 = orr_r(v806, v889);
																	v892 = bic_r(v886, v759);
																	v893 = bic_r(v892, v891);
																	v895 = orr_r(v808, v809);
																	v896 = and_r(v893, v895);
																	v897 = bsl_r(v896, splat(5u32 as u32), v890);
																	v898 = orr_r(v891, v896);
																	v899 = bic_r(v893, v759);
																	v900 = bic_r(v899, v898);
																	v901 = bsl_r(v900, splat(5u32 as u32), v459);
																	v902 = bsl_r(v900, v885, v810);
																	(v875, v876, v877, v878) = (v897, v898, v901, v902);
																	break 'b164;
																}
															} else {
																(v875, v876, v877, v878) = (v807, v806, v459, v810);
																break 'b164;
															}
														}
														'b179: {
															if v862 {
																v946 = eq64(v738, v98);
																v947 = and_r(v861, v946);
																v948 = bic_r(v861, v946);
																v951 = and_r(ceq_r(v782, R([vdupq_n_u32(0); 1])), v808);
																v952 = and_r(v947, v951);
																v953 = bsl_r(v952, splat(4u32 as u32), v875);
																v954 = orr_r(v876, v952);
																v955 = bic_r(v947, v759);
																v956 = bic_r(v955, v954);
																v957 = bic_r(v956, v788);
																v959 = bsl_r(v956, bsl_r(v957, splat(4u32 as u32), splat(1u32 as u32)), v877);
																v961 = ceq_r(v869, splat(4294967295u32 as u32));
																v962 = bic_r(v956, v961);
																v964 = bsl_r(v956, bsl_r(v962, v869, splat(255u32 as u32)), v878);
																v965 = bsl_r(v956, splat(1u32 as u32), splat(0u32 as u32));
																v966 = any(&v948);
																if v966 {
																	'b192: {
																		v978 = and_r(v809, v115);
																		v981 = orr_r(v808, and_r(v978, ceq_r(v123, R([vdupq_n_u32(0); 1]))));
																		v982 = v981;
																		v983 = bic_r(v948, v982);
																		v984 = any(&v983);
																		if v984 {
																			'b201: {
																				v987 = v115;
																				v988 = and_r(v983, v987);
																				v989 = any(&v988);
																				if v989 {
																					'b207: {
																						v1006 = eq64(v739, v90);
																						v1007 = v1006;
																						v1008 = bic_r(v988, v1007);
																						v1009 = any(&v1008);
																						if v1009 {
																							v1015 = i63e8e8fc5e4646eb(cx, fp.wrapping_add(23040), v1008, a0, a5, a7, v493, v739);
																							v1016 = bsl_r(v1008, v1015, v1006);
																							v1019 = v1016;
																							break 'b207;
																						} else {
																							v1019 = v1006;
																							break 'b207;
																						}
																					}
																					v1020 = bsl_r(v988, v1019, v115);
																					v1012 = v1020;
																					break 'b201;
																				} else {
																					v1012 = v115;
																					break 'b201;
																				}
																			}
																			v1013 = bsl_r(v983, v1012, v981);
																			v992 = v1013;
																			break 'b192;
																		} else {
																			v992 = v981;
																			break 'b192;
																		}
																	}
																	v995 = orr_r(v782, and_r(v992, v461));
																	v996 = bic_r(v948, v995);
																	v997 = v992;
																	v998 = bic_r(v996, v997);
																	v1001 = bsl_r(v948, bsl_r(v996, bsl_r(v998, splat(3u32 as u32), splat(2u32 as u32)), splat(1u32 as u32)), v959);
																	v1002 = bic_r(v948, v961);
																	v1004 = bsl_r(v948, bsl_r(v1002, v869, splat(255u32 as u32)), v964);
																	(v969, v970, v971, v972, v973) = (v954, v1001, v1004, v965, v953);
																	break 'b179;
																} else {
																	(v969, v970, v971, v972, v973) = (v954, v959, v964, v965, v953);
																	break 'b179;
																}
															} else {
																(v969, v970, v971, v972, v973) = (v876, v877, v878, splat(0u32 as u32), v875);
																break 'b179;
															}
														}
														v974 = bic_r(v811, v759);
														v975 = bic_r(v974, v969);
														v976 = any(&v975);
														if v976 {
															'b204: {
																v1022 = ceq_r(v970, splat(1u32 as u32));
																v1025 = orr_r(v1022, ceq_r(v970, splat(2u32 as u32)));
																v1026 = and_r(v975, v1025);
																v1027 = any(&v1026);
																if v1027 {
																	'b208: {
																		v1031 = ceq_r(v869, splat(4294967295u32 as u32));
																		v1032 = bic_r(v1026, v1031);
																		v1033 = any(&v1032);
																		if v1033 {
																			v1045 = ceq_r(v869, splat(2u32 as u32));
																			v1046 = bic_r(v1032, v1045);
																			v1048 = ceq_r(v869, splat(3u32 as u32));
																			v1049 = bic_r(v1046, v1048);
																			v1051 = ceq_r(v869, splat(6u32 as u32));
																			v1052 = bic_r(v1049, v1051);
																			v1056 = bsl_r(v1032, bsl_r(v1046, bsl_r(v1049, bsl_r(v1052, splat(1u32 as u32), splat(4294967295u32 as u32)), splat(2u32 as u32)), splat(3u32 as u32)), splat(4294967295u32 as u32));
																			v1059 = v1056;
																			break 'b208;
																		} else {
																			v1059 = splat(4294967295u32 as u32);
																			break 'b208;
																		}
																	}
																	'b221: {
																		v1061 = cne_r(v1059, splat(4294967295u32 as u32));
																		v1062 = and_r(v1026, v1061);
																		v1063 = any(&v1062);
																		if v1063 {
																			v1065 = fla((fp as u64).wrapping_add(20480), 8);
																			v1066 = ic2a298f3ce5d9fa0(cx, fp.wrapping_add(23040), v1062, a0, a1, v72, a5, a7, v493, v734, v1059, v1065);
																			v1068 = ceq_r(v1066, splat(1u32 as u32));
																			v1069 = and_r(v1062, v1068);
																			v1070 = any(&v1069);
																			if v1070 {
																				v1080 = ld64n((fp as u64).wrapping_add(20480) as u64);
																				v1081 = ie20f9b2bb1b6729c(cx, fp.wrapping_add(23040), v1069, a1, a4, v761, v1080);
																				v1083 = cne_r(v1081, splat(4294967295u32 as u32));
																				v1084 = and_r(v1069, v1083);
																				v1085 = any(&v1084);
																				if v1085 {
																					'b237: {
																						v1093 = lda_u32(add64(a1, cat_w(add_r(a4, mul_r(splat(4u32 as u32), add_r(v1081, splat(1u32 as u32)))), R([vdupq_n_u32(0); 1]))), v1084);
																						v1095 = and_r(R(core::array::from_fn(|r| vshlq_u32(v1093.0[r], vdupq_n_s32(-(((8u32 as u32) % 32) as i32))))), splat(255u32 as u32));
																						v1096 = clt_r(v1095, splat(6u32 as u32));
																						v1097 = v1096;
																						v1098 = and_r(v1084, v1097);
																						v1099 = any(&v1098);
																						if v1099 {
																							v1103 = and_r(R(core::array::from_fn(|r| vshlq_u32(v1093.0[r], vdupq_n_s32(-(((16u32 as u32) % 32) as i32))))), splat(255u32 as u32));
																							v1105 = ceq_r(v1095, splat(2u32 as u32));
																							v1106 = bic_r(v1098, v1105);
																							v1108 = ceq_r(v1095, splat(3u32 as u32));
																							v1109 = bic_r(v1106, v1108);
																							v1111 = ceq_r(v1095, splat(6u32 as u32));
																							v1112 = bic_r(v1109, v1111);
																							v1117 = bsl_r(v1098, ceq_r(v1103, bsl_r(v1106, bsl_r(v1109, bsl_r(v1112, splat(1u32 as u32), splat(4294967295u32 as u32)), splat(2u32 as u32)), splat(3u32 as u32))), v1096);
																							v1120 = v1117;
																							break 'b237;
																						} else {
																							v1120 = v1096;
																							break 'b237;
																						}
																					}
																					v1121 = v1120;
																					v1122 = and_r(v1084, v1121);
																					v1123 = bsl_r(v1122, v1093, splat(4294967295u32 as u32));
																					v1073 = v1123;
																					break 'b221;
																				} else {
																					v1073 = splat(4294967295u32 as u32);
																					break 'b221;
																				}
																			} else {
																				v1073 = splat(4294967295u32 as u32);
																				break 'b221;
																			}
																		} else {
																			v1073 = splat(4294967295u32 as u32);
																			break 'b221;
																		}
																	}
																	'b233: {
																		v1075 = cne_r(v1073, splat(4294967295u32 as u32));
																		v1076 = and_r(v1026, v1075);
																		v1077 = bic_r(v1026, v1075);
																		v1078 = any(&v1076);
																		if v1078 {
																			v1126 = bsl_r(v1076, and_r(v1073, splat(255u32 as u32)), splat(255u32 as u32));
																			v1129 = v1126;
																			break 'b233;
																		} else {
																			v1129 = splat(255u32 as u32);
																			break 'b233;
																		}
																	}
																	v1134 = orr_r(ceq_r(and_r(v89, ceq_r(v869, splat(6u32 as u32))), R([vdupq_n_u32(0); 1])), v782);
																	v1135 = and_r(v1077, v1134);
																	v1136 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((fp as u64).wrapping_add(14592)).wrapping_add(0) as *const u32).add(8 * r))));
																	v1137 = bsl_r(v1135, v1136, splat(4294967295u32 as u32));
																	v1138 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((fp as u64).wrapping_add(14592)).wrapping_add(0) as *const u32).add(8 * r))));
																	v1139 = bsl_r(v1135, v1138, v1129);
																	v1140 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((fp as u64).wrapping_add(14592)).wrapping_add(0) as *const u32).add(8 * r))));
																	{ let v = add_r(v1140, splat(1u32 as u32)); { let o: R<1> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(14592)).wrapping_add(0) as *const u32).add(8 * r)))); let w: R<1> = bsl_r(v1135, v, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(14592)).wrapping_add(0) as *mut u32).add(8 * r), w.0[r]); } } }
																	(v1036, v1037) = (v1137, v1139);
																	break 'b204;
																} else {
																	(v1036, v1037) = (splat(4294967295u32 as u32), splat(255u32 as u32));
																	break 'b204;
																}
															}
															'b217: {
																v1038 = i1058d29fce7847d1(cx, fp.wrapping_add(23040), v975, a0, a1, v72, v734);
																v1040 = ceq_r(v1038, splat(4294967295u32 as u32));
																v1041 = bic_r(v975, v1040);
																v1042 = any(&v1041);
																if v1042 {
																	v1147 = lda_u32(add64(a1, cat_w(add_r(v1038, splat(12u32 as u32)), R([vdupq_n_u32(0); 1]))), v1041);
																	v1148 = bsl_r(v1041, v1147, splat(0u32 as u32));
																	v1151 = v1148;
																	break 'b217;
																} else {
																	v1151 = splat(0u32 as u32);
																	break 'b217;
																}
															}
															v1152 = ibf3ffbd54bc103d4(cx, fp.wrapping_add(23040), v975, a0, a1, v72, v734);
															sta_u32(add64(a1, cat_w(add_r(a4, mul_r(splat(4u32 as u32), v761)), R([vdupq_n_u32(0); 1]))), v975, v970);
															v1162 = add64(a1, cat_w(add_r(a4, mul_r(splat(4u32 as u32), add_r(v761, splat(1u32 as u32)))), R([vdupq_n_u32(0); 1])));
															sta_u32(v1162, v975, (lo::<1, 2>(v739)));
															sta_u32(add64(a1, cat_w(add_r(a4, mul_r(splat(4u32 as u32), add_r(v761, splat(2u32 as u32)))), R([vdupq_n_u32(0); 1]))), v975, v740);
															v1175 = add64(a1, cat_w(add_r(a4, mul_r(splat(4u32 as u32), add_r(v761, splat(4u32 as u32)))), R([vdupq_n_u32(0); 1])));
															v1176 = { let lo: R<1> = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((fp as u64).wrapping_add(16128)).wrapping_add(0) as *const u32).add(8 * r)))); let hi: R<1> = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((fp as u64).wrapping_add(16128)).wrapping_add(128) as *const u32).add(8 * r)))); R::<2>(core::array::from_fn(|r| if r < 1 { lo.0[r] } else { hi.0[r - 1] })) };
															sta_u32(v1175, v975, (lo::<1, 2>(v1176)));
															v1183 = add64(a1, cat_w(add_r(a4, mul_r(splat(4u32 as u32), add_r(v761, splat(5u32 as u32)))), R([vdupq_n_u32(0); 1])));
															v1184 = { let lo: R<1> = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((fp as u64).wrapping_add(16384)).wrapping_add(0) as *const u32).add(8 * r)))); let hi: R<1> = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((fp as u64).wrapping_add(16384)).wrapping_add(128) as *const u32).add(8 * r)))); R::<2>(core::array::from_fn(|r| if r < 1 { lo.0[r] } else { hi.0[r - 1] })) };
															sta_u32(v1183, v975, (lo::<1, 2>(v1184)));
															sta_u32(add64(a1, cat_w(add_r(a4, mul_r(splat(4u32 as u32), add_r(v761, splat(6u32 as u32)))), R([vdupq_n_u32(0); 1]))), v975, v1036);
															(v1194, v1195, v1196) = (v975, 0u32, splat(0u32 as u32));
															'l222: loop {
																'b236: {
																	v1197 = any(&v1194);
																	if v1197 {
																		v1237 = clt_r(splat(v1195 as u32), v740);
																		v1238 = and_r(v1194, v1237);
																		v1239 = any(&v1238);
																		if v1239 {
																			'b242: {
																				v1242 = fla((fp as u64).wrapping_add(21248), 8);
																				v1243 = ic2a298f3ce5d9fa0(cx, fp.wrapping_add(23040), v1238, a0, a1, v72, a5, a7, v493, v734, splat(v1195 as u32), v1242);
																				v1245 = ceq_r(v1243, splat(254u32 as u32));
																				v1246 = and_r(v1238, v1245);
																				v1247 = bsl_r(v1246, splat(0u32 as u32), v1243);
																				v1248 = add_r(v761, splat(8u32 as u32));
																				v1250 = add_r(v1248, splat(4u32.wrapping_mul(v1195) as u32));
																				v1254 = add64(a1, cat_w(add_r(a4, mul_r(splat(4u32 as u32), v1250)), R([vdupq_n_u32(0); 1])));
																				sta_u32(v1254, v1238, splat(0u32 as u32));
																				v1257 = ceq_r(v1247, splat(1u32 as u32));
																				v1258 = and_r(v1238, v1257);
																				v1259 = any(&v1258);
																				if v1259 {
																					v1262 = ld64n((fp as u64).wrapping_add(21248) as u64);
																					v1263 = ie20f9b2bb1b6729c(cx, fp.wrapping_add(23040), v1258, a1, a4, v1250, v1262);
																					v1264 = cne_r(v1263, splat(4294967295u32 as u32));
																					v1267 = and_r(v1264, cge_r(v1263, v761));
																					v1268 = and_r(v1258, v1267);
																					v1269 = bic_r(v1258, v1267);
																					v1270 = bsl_r(v1268, splat(3u32 as u32), v1247);
																					v1275 = add64(a1, cat_w(add_r(a4, mul_r(splat(4u32 as u32), add_r(v1263, splat(1u32 as u32)))), R([vdupq_n_u32(0); 1])));
																					v1276 = lda_u32(v1275, v1268);
																					v1277 = bsl_r(v1268, v1276, splat(0u32 as u32));
																					v1278 = any(&v1269);
																					if v1278 {
																						v1321 = v1264;
																						v1322 = and_r(v1269, v1321);
																						v1323 = bic_r(v1269, v1321);
																						v1324 = bsl_r(v1322, splat(2u32 as u32), v1270);
																						v1325 = lda_u32(v1275, v1322);
																						v1326 = bsl_r(v1322, v1325, v1277);
																						v1327 = any(&v1323);
																						if v1327 {
																							'b249: {
																								v1331 = and_r(v89, cne_r(v869, splat(4294967295u32 as u32)));
																								v1334 = and_r(v1331, splat(if ((v1195 == 0u32)) { u32::MAX } else { 0 }));
																								v1335 = and_r(v1323, v1334);
																								v1336 = bic_r(v1323, v1334);
																								v1337 = any(&v1335);
																								if v1337 {
																									v1340 = bsl_r(v1335, splat(65535u32 as u32), v1326);
																									v1343 = v1340;
																									break 'b249;
																								} else {
																									v1343 = v1326;
																									break 'b249;
																								}
																							}
																							v1344 = any(&v1336);
																							if v1344 {
																								v1347 = ceq_r(v869, splat(4294967295u32 as u32));
																								v1348 = bic_r(v1336, v1347);
																								v1351 = orr_r(v1037, R(core::array::from_fn(|r| vshlq_u32(bsl_r(v1348, v869, splat(254u32 as u32)).0[r], vdupq_n_s32((((8u32 as u32) % 32) as i32))))));
																								v1354 = bsl_r(v1336, orr_r(v1351, splat(v1195.wrapping_shl(16u32 as u32) as u32)), v1343);
																								(v1281, v1282) = (v1324, v1354);
																								break 'b242;
																							} else {
																								(v1281, v1282) = (v1324, v1343);
																								break 'b242;
																							}
																						} else {
																							(v1281, v1282) = (v1324, v1326);
																							break 'b242;
																						}
																					} else {
																						(v1281, v1282) = (v1270, v1277);
																						break 'b242;
																					}
																				} else {
																					(v1281, v1282) = (v1247, splat(0u32 as u32));
																					break 'b242;
																				}
																			}
																			v1283 = ceq_r(v1281, splat(2u32 as u32));
																			v1285 = orr_r(v1283, ceq_r(v1281, splat(4u32 as u32)));
																			v1288 = orr_r(v1285, ceq_r(v1281, splat(5u32 as u32)));
																			v1289 = and_r(v1238, v1288);
																			v1292 = bsl_r(v1289, orr_r(v1196, splat(1u32.wrapping_shl(v1195 as u32) as u32)), v1196);
																			sta_u32(v1254, v1238, v1281);
																			sta_u32(add64(a1, cat_w(add_r(a4, mul_r(splat(4u32 as u32), add_r(v1250, splat(1u32 as u32)))), R([vdupq_n_u32(0); 1]))), v1238, v1282);
																			v1304 = add64(a1, cat_w(add_r(a4, mul_r(splat(4u32 as u32), add_r(v1250, splat(2u32 as u32)))), R([vdupq_n_u32(0); 1])));
																			v1305 = ld64n((fp as u64).wrapping_add(21248) as u64);
																			sta_u32(v1304, v1238, (lo::<1, 2>(v1305)));
																			v1312 = add64(a1, cat_w(add_r(a4, mul_r(splat(4u32 as u32), add_r(v1250, splat(3u32 as u32)))), R([vdupq_n_u32(0); 1])));
																			v1313 = ld64n((fp as u64).wrapping_add(21248) as u64);
																			sta_u32(v1312, v1238, (lo::<1, 2>(shr64(v1313, (32u64 as u32) % 64))));
																			v1318 = bic_r(v1238, v969);
																			v1319 = any(&v1318);
																			if v1319 {
																				v1357 = v1195.wrapping_add(1u32);
																				(v1194, v1195, v1196) = (v1318, v1357, v1292);
																				continue 'l222;
																			} else {
																				v1199 = v1292;
																				break 'b236;
																			}
																		} else {
																			v1199 = v1196;
																			break 'b236;
																		}
																	} else {
																		v1199 = v1196;
																		break 'b236;
																	}
																}
																v1201 = sub_r(R(core::array::from_fn(|r| vshlq_u32(splat(1u32 as u32).0[r], vreinterpretq_s32_u32(vandq_u32(v1151.0[r], vdupq_n_u32(31)))))), splat(1u32 as u32));
																v1206 = add64(a1, cat_w(add_r(a4, mul_r(splat(4u32 as u32), add_r(v761, splat(3u32 as u32)))), R([vdupq_n_u32(0); 1])));
																v1208 = orr_r(v971, R(core::array::from_fn(|r| vshlq_u32(v795.0[r], vdupq_n_s32((((8u32 as u32) % 32) as i32))))));
																v1210 = orr_r(v1208, R(core::array::from_fn(|r| vshlq_u32(v972.0[r], vdupq_n_s32((((16u32 as u32) % 32) as i32))))));
																v1212 = ceq_r(and_r(v1199, v1201), v1201);
																v1216 = and_r(v1152, orr_r(v1212, ceq_r(v795, splat(2u32 as u32))));
																v1217 = bic_r(v975, v1216);
																sta_u32(v1206, v975, orr_r(v1210, bsl_r(v1217, splat(0u32 as u32), splat(536870912u32 as u32))));
																sta_u32(add64(a1, cat_w(add_r(a4, mul_r(splat(4u32 as u32), add_r(v761, splat(7u32 as u32)))), R([vdupq_n_u32(0); 1]))), v975, v1199);
																v1230 = bsl_r(v975, add_r(v761, add_r(splat(8u32 as u32), mul_r(splat(4u32 as u32), v740))), v761);
																v1232 = ne64(v738, v95);
																v1233 = and_r(v975, v1232);
																v1234 = bsl_r(v1233, splat(if false { u32::MAX } else { 0 }), v461);
																(v769, v770, v771, v772, v773, v774) = (v969, v1230, v973, v970, v971, v1234);
																break 'b104;
															}
														} else {
															(v769, v770, v771, v772, v773, v774) = (v969, v761, v973, v970, v971, v461);
															break 'b104;
														}
													} else {
														(v769, v770, v771, v772, v773, v774) = (v806, v761, v807, v459, v810, v461);
														break 'b104;
													}
												}
											} else {
												(v769, v770, v771, v772, v773, v774) = (v760, v761, v762, v459, v460, v461);
												break 'b104;
											}
										}
										v775 = bic_r(v472, v769);
										v776 = any(&v775);
										if v776 {
											v1360 = v454.wrapping_add(1u32);
											(v453, v454, v455, v456, v457, v458, v459, v460, v461) = (v775, v1360, v497, v770, v769, v771, v772, v773, v774);
											continue 'l37;
										} else {
											(v464, v465, v466) = (v769, v770, v771);
											break 'b49;
										}
									} else {
										(v464, v465, v466) = (v457, v456, v458);
										break 'b49;
									}
								} else {
									(v464, v465, v466) = (v457, v456, v458);
									break 'b49;
								}
							}
							v467 = bic_r(v323, v464);
							v468 = any(&v467);
							if v468 {
								'b64: {
									v1363 = and_r(v467, v226);
									v1364 = any(&v1363);
									if v1364 {
										sta_u32_o(add64(a1, cat_w(add_r(a4, mul_r(splat(4u32 as u32), v465)), R([vdupq_n_u32(0); 1]))), v1363, splat(8u32 as u32));
										sta_u32_o(add64(a1, cat_w(add_r(a4, mul_r(splat(4u32 as u32), add_r(v465, splat(1u32 as u32)))), R([vdupq_n_u32(0); 1]))), v1363, v137);
										sta_u32_o(add64(a1, cat_w(add_r(a4, mul_r(splat(4u32 as u32), add_r(v465, splat(2u32 as u32)))), R([vdupq_n_u32(0); 1]))), v1363, splat(0u32 as u32));
										sta_u32_o(add64(a1, cat_w(add_r(a4, mul_r(splat(4u32 as u32), add_r(v465, splat(3u32 as u32)))), R([vdupq_n_u32(0); 1]))), v1363, splat(255u32 as u32));
										sta_u32_o(add64(a1, cat_w(add_r(a4, mul_r(splat(4u32 as u32), add_r(v465, splat(4u32 as u32)))), R([vdupq_n_u32(0); 1]))), v1363, splat(4294967295u32 as u32));
										sta_u32_o(add64(a1, cat_w(add_r(a4, mul_r(splat(4u32 as u32), add_r(v465, splat(5u32 as u32)))), R([vdupq_n_u32(0); 1]))), v1363, splat(4294967295u32 as u32));
										sta_u32_o(add64(a1, cat_w(add_r(a4, mul_r(splat(4u32 as u32), add_r(v465, splat(6u32 as u32)))), R([vdupq_n_u32(0); 1]))), v1363, splat(4294967295u32 as u32));
										sta_u32_o(add64(a1, cat_w(add_r(a4, mul_r(splat(4u32 as u32), add_r(v465, splat(7u32 as u32)))), R([vdupq_n_u32(0); 1]))), v1363, splat(0u32 as u32));
										v1414 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((fp as u64).wrapping_add(14592)).wrapping_add(0) as *const u32).add(8 * r))));
										sta_u32(v257, v1363, v1414);
										v1416 = bsl_r(v1363, splat(0u32 as u32), v466);
										v1417 = orr_r(v464, v1363);
										(v1420, v1421) = (v1417, v1416);
										break 'b64;
									} else {
										(v1420, v1421) = (v464, v466);
										break 'b64;
									}
								}
								v1422 = bic_r(v467, v1420);
								v1423 = any(&v1422);
								if v1423 {
									sta_u32_o(add64(a1, cat_w(add_r(a4, mul_r(splat(4u32 as u32), v465)), R([vdupq_n_u32(0); 1]))), v1422, splat(6u32 as u32));
									sta_u32_o(add64(a1, cat_w(add_r(a4, mul_r(splat(4u32 as u32), add_r(v465, splat(1u32 as u32)))), R([vdupq_n_u32(0); 1]))), v1422, v137);
									sta_u32_o(add64(a1, cat_w(add_r(a4, mul_r(splat(4u32 as u32), add_r(v465, splat(2u32 as u32)))), R([vdupq_n_u32(0); 1]))), v1422, v91);
									v1446 = add64(a1, cat_w(add_r(a4, mul_r(splat(4u32 as u32), add_r(v465, splat(3u32 as u32)))), R([vdupq_n_u32(0); 1])));
									sta_u32_o(v1446, v1422, orr_r(splat(255u32 as u32), v92));
									sta_u32_o(add64(a1, cat_w(add_r(a4, mul_r(splat(4u32 as u32), add_r(v465, splat(4u32 as u32)))), R([vdupq_n_u32(0); 1]))), v1422, splat(4294967295u32 as u32));
									sta_u32_o(add64(a1, cat_w(add_r(a4, mul_r(splat(4u32 as u32), add_r(v465, splat(5u32 as u32)))), R([vdupq_n_u32(0); 1]))), v1422, splat(4294967295u32 as u32));
									sta_u32_o(add64(a1, cat_w(add_r(a4, mul_r(splat(4u32 as u32), add_r(v465, splat(6u32 as u32)))), R([vdupq_n_u32(0); 1]))), v1422, splat(4294967295u32 as u32));
									(v1469, v1470, v1471, v1472, v1473) = (v1422, 0u32, v1421, v1420, splat(0u32 as u32));
									'l73: loop {
										'b84: {
											v1474 = any(&v1469);
											if v1474 {
												v1483 = clt_r(splat(v1470 as u32), v91);
												v1484 = and_r(v1469, v1483);
												v1485 = any(&v1484);
												if v1485 {
													'b99: {
														v1488 = fla((fp as u64).wrapping_add(15872), 8);
														v1489 = ie7f6fa4779a69400(cx, fp.wrapping_add(23040), v1484, a0, a1, v72, v1470, v1488);
														v1490 = add_r(v465, splat(8u32 as u32));
														v1492 = add_r(v1490, splat(4u32.wrapping_mul(v1470) as u32));
														v1494 = ceq_r(v1489, splat(1u32 as u32));
														v1495 = and_r(v1484, v1494);
														v1496 = bic_r(v1484, v1494);
														v1497 = any(&v1495);
														if v1497 {
															v1500 = ld64n((fp as u64).wrapping_add(15872) as u64);
															v1501 = ie20f9b2bb1b6729c(cx, fp.wrapping_add(23040), v1495, a1, a4, v465, v1500);
															v1503 = ceq_r(v1501, splat(4294967295u32 as u32));
															v1504 = and_r(v1495, v1503);
															v1505 = bsl_r(v1504, splat(6u32 as u32), v1471);
															v1506 = orr_r(v1472, v1504);
															v1507 = bic_r(v1495, v1506);
															v1508 = bsl_r(v1507, splat(2u32 as u32), v1489);
															v1514 = lda_u32(add64(a1, cat_w(add_r(a4, mul_r(splat(4u32 as u32), add_r(v1501, splat(1u32 as u32)))), R([vdupq_n_u32(0); 1]))), v1507);
															v1515 = bsl_r(v1507, v1514, splat(0u32 as u32));
															(v1518, v1519, v1520, v1521) = (v1508, v1505, v1506, v1515);
															break 'b99;
														} else {
															(v1518, v1519, v1520, v1521) = (v1489, v1471, v1472, splat(0u32 as u32));
															break 'b99;
														}
													}
													'b114: {
														v1523 = ceq_r(v1518, splat(6u32 as u32));
														v1524 = and_r(v1496, v1523);
														v1525 = bic_r(v1496, v1523);
														v1526 = bsl_r(v1524, splat(6u32 as u32), v1519);
														v1527 = orr_r(v1520, v1524);
														v1529 = ceq_r(v1518, splat(0u32 as u32));
														v1530 = and_r(v1525, v1529);
														v1531 = bsl_r(v1530, splat(8u32 as u32), v1526);
														v1532 = orr_r(v1527, v1530);
														v1533 = bic_r(v1484, v1532);
														v1534 = any(&v1533);
														if v1534 {
															v1538 = bsl_r(v1533, orr_r(v1473, splat(1u32.wrapping_shl(v1470 as u32) as u32)), v1473);
															sta_u32(add64(a1, cat_w(add_r(a4, mul_r(splat(4u32 as u32), v1492)), R([vdupq_n_u32(0); 1]))), v1533, v1518);
															sta_u32(add64(a1, cat_w(add_r(a4, mul_r(splat(4u32 as u32), add_r(v1492, splat(1u32 as u32)))), R([vdupq_n_u32(0); 1]))), v1533, v1521);
															v1554 = add64(a1, cat_w(add_r(a4, mul_r(splat(4u32 as u32), add_r(v1492, splat(2u32 as u32)))), R([vdupq_n_u32(0); 1])));
															v1555 = ld64n((fp as u64).wrapping_add(15872) as u64);
															sta_u32(v1554, v1533, (lo::<1, 2>(v1555)));
															v1562 = add64(a1, cat_w(add_r(a4, mul_r(splat(4u32 as u32), add_r(v1492, splat(3u32 as u32)))), R([vdupq_n_u32(0); 1])));
															v1563 = ld64n((fp as u64).wrapping_add(15872) as u64);
															sta_u32(v1562, v1533, (lo::<1, 2>(shr64(v1563, (32u64 as u32) % 64))));
															v1570 = v1538;
															break 'b114;
														} else {
															v1570 = v1473;
															break 'b114;
														}
													}
													if v1534 {
														v1572 = v1470.wrapping_add(1u32);
														(v1469, v1470, v1471, v1472, v1473) = (v1533, v1572, v1531, v1532, v1570);
														continue 'l73;
													} else {
														(v1476, v1477, v1478) = (v1532, v1570, v1531);
														break 'b84;
													}
												} else {
													(v1476, v1477, v1478) = (v1472, v1473, v1471);
													break 'b84;
												}
											} else {
												(v1476, v1477, v1478) = (v1472, v1473, v1471);
												break 'b84;
											}
										}
										v1479 = bic_r(v1422, v1476);
										v1480 = any(&v1479);
										if v1480 {
											sta_u32_o(add64(a1, cat_w(add_r(a4, mul_r(splat(4u32 as u32), add_r(v465, splat(7u32 as u32)))), R([vdupq_n_u32(0); 1]))), v1479, v1477);
											v1581 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((fp as u64).wrapping_add(14592)).wrapping_add(0) as *const u32).add(8 * r))));
											sta_u32(v257, v1479, v1581);
											v1583 = bsl_r(v1479, splat(0u32 as u32), v1478);
											v82 = v1583;
											break 'b5;
										} else {
											v82 = v1478;
											break 'b5;
										}
									}
								} else {
									v82 = v1421;
									break 'b5;
								}
							} else {
								v82 = v466;
								break 'b5;
							}
						}
					} else {
						v82 = v321;
						break 'b5;
					}
				}
			} else {
				v82 = splat(0u32 as u32);
				break 'b5;
			}
		} else {
			v80 = ib05a787f9bbb6704(cx, fp.wrapping_add(0), v25, v56, v60, a2, a3, a4, v65, a6, a7, a8);
			v82 = v80;
			break 'b5;
		}
	}
	return v82;
}

/// `delta_runs_cap`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i02022e96ee656df0(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: u64) -> u32 {
	let mut v5: R<1>;
	let mut v9: u32;
	let mut v12: u64;
	let mut v13: u64;
	let mut v23: u64;
	let mut v17: u64;
	let mut v18: u64;
	let mut v31: u64;
	let mut v32: u64;
	let mut v29: u64;
	let mut v33: bool;
	'b4: {
		v5 = k;
		v9 = (((a0.wrapping_add(344u64) as u64)) as *const u32).read_unaligned();
		if ((0u64 < a1)) {
			(v12, v13) = (0u64, a1);
			'l3: loop {
				'b7: {
					v17 = v12.wrapping_add(v13.wrapping_sub(v12).wrapping_add(1u64).checked_div(2u64).unwrap_or(0));
					v18 = iea2c393bacd332ba(cx, fp.wrapping_add(2048), v5, a0, v9, v17);
					if ((320u64.wrapping_add(v18.wrapping_sub(320u64)) <= a1)) {
						(v31, v32) = (v17, v13);
						break 'b7;
					} else {
						v29 = v17.wrapping_sub(1u64);
						(v31, v32) = (v12, v29);
						break 'b7;
					}
				}
				v33 = any(&v5);
				if v33 {
					if ((v31 < v32)) {
						(v12, v13) = (v31, v32);
						continue 'l3;
					} else {
						v23 = v31;
						break 'b4;
					}
				} else {
					v23 = v31;
					break 'b4;
				}
			}
		} else {
			v23 = 0u64;
			break 'b4;
		}
	}
	return ((v23 as u32));
}

/// `sw_of`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i0205f81ee3628ea9(cx: &Cx, fp: *mut u8, k: R<1>, a0: R<2>, a1: R<2>, a2: R<1>) {
	let mut v7: R<1>;
	let mut v51: R<2>;
	let mut v52: u64;
	let mut v54: R<1>;
	let mut v55: R<1>;
	let mut v56: bool;
	let mut v59: R<2>;
	let mut v63: u64;
	let mut v67: R<1>;
	let mut v69: R<1>;
	let mut v71: R<1>;
	let mut v73: R<1>;
	let mut v75: R<1>;
	let mut v76: u32;
	let mut v78: u32;
	let mut v81: R<1>;
	let mut v85: R<1>;
	let mut v90: R<1>;
	let mut v97: R<1>;
	let mut v101: R<1>;
	let mut v102: R<1>;
	let mut v105: R<1>;
	let mut v108: R<1>;
	let mut v109: R<2>;
	let mut v110: R<2>;
	let mut v112: R<1>;
	let mut v113: R<2>;
	let mut v115: R<1>;
	let mut v116: R<1>;
	let mut v118: R<1>;
	let mut v119: R<1>;
	let mut v121: R<1>;
	let mut v122: R<1>;
	let mut v126: R<1>;
	let mut v128: R<1>;
	let mut v129: R<1>;
	let mut v132: R<1>;
	let mut v134: R<1>;
	let mut v135: R<1>;
	let mut v138: R<1>;
	let mut v143: R<1>;
	let mut v148: R<1>;
	let mut v153: R<1>;
	let mut v157: R<1>;
	let mut v158: R<1>;
	let mut v163: R<1>;
	let mut v168: R<1>;
	let mut v169: R<1>;
	let mut v173: R<1>;
	let mut v174: R<2>;
	'b3: {
		v7 = k;
		v51 = fla((fp as u64).wrapping_add(11520), 20);
		v52 = (l64(a1)[first(&v7) & 7] as u64);
		v54 = eq64(a1, splat64(v52 as u64));
		v55 = bic_r(v7, v54);
		v56 = any(&v55);
		if v56 {
			i9f91e2edc4c5d6b8(cx, fp.wrapping_add(17408), v7, a1);
			v59 = fla((fp as u64).wrapping_add(27136), 20);
			cpyb((fp as u64).wrapping_add(11520), (fp as u64).wrapping_add(27136), &v7, 20);
			break 'b3;
		} else {
			ib8c89704dc27da0b(cx, fp.wrapping_add(17408), v7, v52);
			v63 = (fp as u64).wrapping_add(27136);
			cpy(at((fp as u64).wrapping_add(11520), iota(0), 20), [(v63 as u64); 8], &v7, 20);
			break 'b3;
		}
	}
	v67 = ld_u32(((fp as u64).wrapping_add(11520).wrapping_add(0u64)) as *const u8, iota(0), 20);
	v69 = ld_u32(((fp as u64).wrapping_add(11520).wrapping_add(8u64)) as *const u8, iota(0), 20);
	v71 = ld_u32(((fp as u64).wrapping_add(11520).wrapping_add(12u64)) as *const u8, iota(0), 20);
	v73 = lda_u32(add64(a1, splat64(212u64 as u64)), v7);
	v75 = mul_r(add_r(v67, v69), a2);
	v76 = (!63u32);
	v78 = ((383u32 & v76)).wrapping_add(4194304u32);
	v81 = R(core::array::from_fn(|r| vshlq_u32(sub_r(add_r(v73, splat(64u32 as u32)), splat(1u32 as u32)).0[r], vdupq_n_s32(-6))));
	v85 = and_r(add_r(add_r(splat(v78 as u32), mul_r(splat(8u32 as u32), v73)), splat(63u32 as u32)), splat(v76 as u32));
	v90 = and_r(add_r(add_r(v85, mul_r(splat(8u32 as u32), add_r(v81, splat(1u32 as u32)))), splat(63u32 as u32)), splat(v76 as u32));
	v97 = and_r(add_r(add_r(v90, mul_r(splat(16u32 as u32), mul_r(splat(24u32 as u32), add_r(R(core::array::from_fn(|r| vshlq_u32(v73.0[r], vdupq_n_s32(-10)))), splat(1u32 as u32))))), splat(63u32 as u32)), splat(v76 as u32));
	v101 = and_r(add_r(add_r(v97, mul_r(splat(8u32 as u32), v75)), splat(63u32 as u32)), splat(v76 as u32));
	v102 = mul_r(splat(4u32 as u32), v75);
	v105 = and_r(add_r(add_r(v101, v102), splat(63u32 as u32)), splat(v76 as u32));
	v108 = and_r(add_r(add_r(v105, v102), splat(63u32 as u32)), splat(v76 as u32));
	v109 = add64(a1, splat64(184u64 as u64));
	v110 = lda_u64(v109, v7);
	v112 = lda_u32_o(add64(v110, splat64(0u64 as u64)), v7);
	v113 = lda_u64(v109, v7);
	v115 = lda_u32_o(add64(v113, splat64(12u64 as u64)), v7);
	v116 = add_r(a2, splat(128u32 as u32));
	v118 = R(core::array::from_fn(|r| vshlq_u32(sub_r(v116, splat(1u32 as u32)).0[r], vdupq_n_s32(-7))));
	v119 = R(core::array::from_fn(|r| vshlq_u32(v116.0[r], vdupq_n_s32(-7))));
	v121 = ceq_r(v115, splat(2u32 as u32));
	v122 = bic_r(v7, v121);
	v126 = bsl_r(v122, splat(1u32 as u32), R(core::array::from_fn(|r| vshlq_u32(sub_r(add_r(a2, splat(4096u32 as u32)), splat(1u32 as u32)).0[r], vdupq_n_s32(-(((12u32 as u32) % 32) as i32))))));
	v128 = ceq_r(v115, splat(0u32 as u32));
	v129 = bic_r(v7, v128);
	v132 = bsl_r(v129, add_r(v112, mul_r(splat(2u32 as u32), v69)), splat(0u32 as u32));
	v134 = mul_r(mul_r(splat(2u32 as u32), v112), v126);
	v135 = mul_r(splat(4u32 as u32), v112);
	v138 = bsl_r(v122, add_r(v135, mul_r(splat(6u32 as u32), v71)), v134);
	v143 = and_r(add_r(add_r(v108, mul_r(mul_r(splat(384u32 as u32), v132), v118)), splat(63u32 as u32)), splat(v76 as u32));
	v148 = and_r(add_r(add_r(v143, mul_r(mul_r(splat(768u32 as u32), v132), v126)), splat(63u32 as u32)), splat(v76 as u32));
	v153 = and_r(add_r(add_r(v148, mul_r(mul_r(splat(128u32 as u32), v71), v119)), splat(63u32 as u32)), splat(v76 as u32));
	v157 = and_r(add_r(add_r(v153, mul_r(splat(256u32 as u32), v71)), splat(63u32 as u32)), splat(v76 as u32));
	v158 = mul_r(splat(4u32 as u32), v69);
	v163 = and_r(add_r(add_r(v157, mul_r(v158, add_r(a2, splat(1u32 as u32)))), splat(63u32 as u32)), splat(v76 as u32));
	v168 = and_r(add_r(add_r(v163, mul_r(mul_r(splat(8u32 as u32), v69), a2)), splat(63u32 as u32)), splat(v76 as u32));
	v169 = add_r(v168, splat(64u32 as u32));
	v173 = and_r(add_r(add_r(v169, mul_r(splat(32u32 as u32), v138)), splat(63u32 as u32)), splat(v76 as u32));
	v174 = fla((fp as u64).wrapping_add(13824), 104);
	stj_u64(v7, a0, |j| (((fp as u64).wrapping_add(13824).wrapping_add(0u64)).wrapping_add(j as u64 * 104)) as *mut u8);
	stj_u32(v7, splat(v78 as u32), |j| (((fp as u64).wrapping_add(13824).wrapping_add(8u64)).wrapping_add(j as u64 * 104)) as *mut u8);
	stj_u32(v7, v85, |j| (((fp as u64).wrapping_add(13824).wrapping_add(12u64)).wrapping_add(j as u64 * 104)) as *mut u8);
	stj_u32(v7, v90, |j| (((fp as u64).wrapping_add(13824).wrapping_add(16u64)).wrapping_add(j as u64 * 104)) as *mut u8);
	stj_u32(v7, v97, |j| (((fp as u64).wrapping_add(13824).wrapping_add(20u64)).wrapping_add(j as u64 * 104)) as *mut u8);
	stj_u32(v7, v101, |j| (((fp as u64).wrapping_add(13824).wrapping_add(24u64)).wrapping_add(j as u64 * 104)) as *mut u8);
	stj_u32(v7, v105, |j| (((fp as u64).wrapping_add(13824).wrapping_add(28u64)).wrapping_add(j as u64 * 104)) as *mut u8);
	stj_u32(v7, v173, |j| (((fp as u64).wrapping_add(13824).wrapping_add(32u64)).wrapping_add(j as u64 * 104)) as *mut u8);
	stj_u32(v7, v108, |j| (((fp as u64).wrapping_add(13824).wrapping_add(36u64)).wrapping_add(j as u64 * 104)) as *mut u8);
	stj_u32(v7, v143, |j| (((fp as u64).wrapping_add(13824).wrapping_add(40u64)).wrapping_add(j as u64 * 104)) as *mut u8);
	stj_u32(v7, v148, |j| (((fp as u64).wrapping_add(13824).wrapping_add(44u64)).wrapping_add(j as u64 * 104)) as *mut u8);
	stj_u32(v7, v153, |j| (((fp as u64).wrapping_add(13824).wrapping_add(48u64)).wrapping_add(j as u64 * 104)) as *mut u8);
	stj_u32(v7, v157, |j| (((fp as u64).wrapping_add(13824).wrapping_add(52u64)).wrapping_add(j as u64 * 104)) as *mut u8);
	stj_u32(v7, v163, |j| (((fp as u64).wrapping_add(13824).wrapping_add(56u64)).wrapping_add(j as u64 * 104)) as *mut u8);
	stj_u32(v7, v168, |j| (((fp as u64).wrapping_add(13824).wrapping_add(60u64)).wrapping_add(j as u64 * 104)) as *mut u8);
	stj_u32(v7, a2, |j| (((fp as u64).wrapping_add(13824).wrapping_add(64u64)).wrapping_add(j as u64 * 104)) as *mut u8);
	stj_u32(v7, v112, |j| (((fp as u64).wrapping_add(13824).wrapping_add(68u64)).wrapping_add(j as u64 * 104)) as *mut u8);
	stj_u32(v7, v115, |j| (((fp as u64).wrapping_add(13824).wrapping_add(72u64)).wrapping_add(j as u64 * 104)) as *mut u8);
	stj_u32(v7, v71, |j| (((fp as u64).wrapping_add(13824).wrapping_add(76u64)).wrapping_add(j as u64 * 104)) as *mut u8);
	stj_u32(v7, v69, |j| (((fp as u64).wrapping_add(13824).wrapping_add(80u64)).wrapping_add(j as u64 * 104)) as *mut u8);
	stj_u32(v7, v67, |j| (((fp as u64).wrapping_add(13824).wrapping_add(84u64)).wrapping_add(j as u64 * 104)) as *mut u8);
	stj_u32(v7, v118, |j| (((fp as u64).wrapping_add(13824).wrapping_add(88u64)).wrapping_add(j as u64 * 104)) as *mut u8);
	stj_u32(v7, v119, |j| (((fp as u64).wrapping_add(13824).wrapping_add(92u64)).wrapping_add(j as u64 * 104)) as *mut u8);
	stj_u32(v7, v126, |j| (((fp as u64).wrapping_add(13824).wrapping_add(96u64)).wrapping_add(j as u64 * 104)) as *mut u8);
	stj_u32(v7, v132, |j| (((fp as u64).wrapping_add(13824).wrapping_add(100u64)).wrapping_add(j as u64 * 104)) as *mut u8);
	return ;
}

/// `packed_col`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i028ee403d80374fc(cx: &Cx, fp: *mut u8, k: R<1>, a0: R<2>, a1: R<1>) -> R<2> {
	let mut v3: R<1>;
	let mut v8: u64;
	let mut v10: R<1>;
	let mut v11: R<1>;
	let mut v12: bool;
	let mut v16: i64;
	let mut v18: R<1>;
	let mut v24: R<2>;
	let mut v27: R<2>;
	let mut v31: R<2>;
	let mut v29: R<2>;
	'b3: {
		v3 = k;
		v8 = (l64(a0)[first(&v3) & 7] as u64);
		v10 = eq64(a0, splat64(v8 as u64));
		v11 = bic_r(v3, v10);
		v12 = any(&v11);
		if v12 {
			v16 = (((32u32 & ((!7u32)))) as i64);
			v18 = lda_u32_o(add64(a0, splat64(32u64 as u64)), v3);
			v24 = add64(a0, cat_w((lo::<1, 2>(add64(splat64(v16 as u64), mul64(sx64(v18), splat64((8i64 as i64) as u64))))), R([vdupq_n_u32(0); 1])));
			v27 = add64(v24, cat_w(mul_r(a1, splat(136u32 as u32)), R([vdupq_n_u32(0); 1])));
			v31 = v27;
			break 'b3;
		} else {
			v29 = i937c3b6e478ed294(cx, fp.wrapping_add(0), v3, v8, a1);
			v31 = v29;
			break 'b3;
		}
	}
	return v31;
}

/// `clif_col_sealed`, called.
#[inline(never)]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i02b6579441fe76fb(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: u32, a2: u32) -> u64 {
	let mut v8: R<1>;
	let mut v32: u64;
	let mut v35: u32;
	let mut v39: u32;
	let mut v40: u64;
	let mut v44: u64;
	let mut v48: u64;
	let mut v55: u64;
	let mut v75: u64;
	let mut v61: u32;
	let mut v64: u32;
	let mut v66: u32;
	let mut v67: u32;
	let mut v68: u32;
	let mut v70: u32;
	let mut v77: u64;
	let mut v79: u32;
	let mut v81: u32;
	let mut v83: u32;
	let mut v86: u64;
	let mut v90: u64;
	let mut v93: u64;
	let mut v94: u64;
	let mut v101: u64;
	let mut v110: u64;
	let mut v114: u64;
	let mut v117: u64;
	let mut v118: u64;
	let mut v119: u64;
	let mut v122: u64;
	let mut v124: i32;
	let mut v125: u64;
	let mut v157: u64;
	let mut v134: u32;
	let mut v136: u32;
	let mut v138: u32;
	let mut v141: u64;
	let mut v145: u64;
	let mut v148: u64;
	let mut v149: u64;
	let mut v155: u64;
	let mut v165: u32;
	let mut v166: u64;
	let mut v170: u64;
	let mut v160: u64;
	let mut v181: u64;
	let mut v279: u32;
	let mut v280: u64;
	let mut v284: u64;
	let mut v292: u32;
	let mut v293: u64;
	let mut v297: u64;
	let mut v185: u32;
	let mut v186: u64;
	let mut v187: u32;
	let mut v190: u32;
	let mut v192: u32;
	let mut v193: u32;
	let mut v195: u32;
	let mut v197: u64;
	let mut v198: u64;
	let mut v304: u64;
	let mut v366: u64;
	let mut v199: u64;
	let mut v305: u64;
	let mut v307: u32;
	let mut v309: u32;
	let mut v311: u32;
	let mut v314: u64;
	let mut v318: u64;
	let mut v321: u64;
	let mut v322: u64;
	let mut v328: u64;
	let mut v329: u32;
	let mut v332: u32;
	let mut v334: u32;
	let mut v335: u32;
	let mut v337: u32;
	let mut v338: u64;
	let mut v340: u32;
	let mut v342: u32;
	let mut v344: u32;
	let mut v347: u64;
	let mut v351: u64;
	let mut v354: u64;
	let mut v355: u64;
	let mut v362: u64;
	let mut v370: u32;
	let mut v371: u64;
	let mut v372: u32;
	let mut v375: u32;
	let mut v377: u32;
	let mut v378: u32;
	let mut v380: u32;
	let mut v385: u64;
	let mut v386: u64;
	let mut v387: u64;
	let mut v389: u32;
	let mut v391: u32;
	let mut v393: u32;
	let mut v396: u64;
	let mut v400: u64;
	let mut v403: u64;
	let mut v404: u64;
	let mut v410: u64;
	let mut v412: u64;
	let mut v414: u32;
	let mut v416: u32;
	let mut v418: u32;
	let mut v421: u64;
	let mut v425: u64;
	let mut v428: u64;
	let mut v429: u64;
	let mut v435: u64;
	let mut v436: u64;
	let mut v437: u64;
	let mut v440: u64;
	let mut v445: u64;
	let mut v208: u64;
	let mut v209: u64;
	let mut v211: u32;
	let mut v213: u32;
	let mut v215: u32;
	let mut v218: u64;
	let mut v222: u64;
	let mut v225: u64;
	let mut v226: u64;
	let mut v235: bool;
	let mut v204: u64;
	let mut v452: u64;
	let mut v240: u64;
	let mut v205: bool;
	let mut v454: u32;
	let mut v456: u32;
	let mut v458: u32;
	let mut v461: u64;
	let mut v465: u64;
	let mut v468: u64;
	let mut v469: u64;
	let mut v475: u64;
	let mut v477: u64;
	let mut v249: u64;
	let mut v251: u32;
	let mut v253: u32;
	let mut v255: u32;
	let mut v258: u64;
	let mut v262: u64;
	let mut v265: u64;
	let mut v266: u64;
	let mut v273: u64;
	let mut v244: u64;
	let mut v245: bool;
	'b3: {
		v8 = k;
		v32 = (a2 as u64);
		v35 = (((a0.wrapping_add(((a1 as u64))) as u64)) as *const u32).read_unaligned();
		v39 = (((a0.wrapping_add(((a1.wrapping_add(4u32) as u64))) as u64)) as *const u32).read_unaligned();
		v40 = (v39 as u64);
		v44 = (((a0.wrapping_add(((a1.wrapping_add(24u32) as u64))) as u64)) as *const u64).read_unaligned();
		v48 = 1u64.wrapping_shl(((((v39 & 63u32)) as u64)) as u32).wrapping_add(18446744073709551615u64);
		if ((((((v40 >= 64u64)) as i32)) != (0i64 as i32))) {
			v55 = 18446744073709551615u64;
			break 'b3;
		} else {
			v55 = v48;
			break 'b3;
		}
	}
	'b6: {
		if ((((((v35 == 0u32)) as i32)) != (0i64 as i32))) {
			v75 = v44;
			break 'b6;
		} else {
			v61 = a1.wrapping_add(48u32);
			v64 = (((a0.wrapping_add(((v61 as u64))) as u64)) as *const u32).read_unaligned();
			v66 = (((v64 as i32)) as u32);
			v67 = (18446744073709551608u64 as u32);
			v68 = (v61 & v67);
			v70 = v68.wrapping_add(v66.wrapping_mul(8u32));
			if ((((((v35 == 1u32)) as i32)) != (0i64 as i32))) {
				v77 = v32.wrapping_mul(v40);
				v79 = (v77.wrapping_shr(6u64 as u32) as u32);
				v81 = (((v77 as u32)) & 63u32);
				v83 = v70.wrapping_add(v79.wrapping_shl(3u32 as u32));
				v86 = (((a0.wrapping_add(((v83 as u64))) as u64)) as *const u64).read_unaligned();
				v90 = (((a0.wrapping_add(((v83.wrapping_add(8u32) as u64))) as u64)) as *const u64).read_unaligned();
				v93 = v86.wrapping_shr(((((v81 & 63u32)) as u64)) as u32);
				v94 = v90.wrapping_shl(1u64 as u32);
				v101 = v44.wrapping_add(((((v93 | v94.wrapping_shl(((((63u32.wrapping_sub(v81) & 63u32)) as u64)) as u32))) & v55)));
				v75 = v101;
				break 'b6;
			} else {
				if ((((((v35 == 3u32)) as i32)) != (0i64 as i32))) {
					'b15: {
						v110 = (((a0.wrapping_add(((a1.wrapping_add(32u32) as u64))) as u64)) as *const u64).read_unaligned();
						v114 = (((a0.wrapping_add(((a1.wrapping_add(40u32) as u64))) as u64)) as *const u64).read_unaligned();
						v117 = ((((v110 as i64)).wrapping_shr((16i64 as i64) as u32)) as u64);
						v118 = (v110 & 65535u64);
						v119 = v32.wrapping_mul(v117);
						v122 = v119.wrapping_add(v32.wrapping_mul(v118).wrapping_shr(16u64 as u32));
						v124 = (((v40 == 0u64)) as i32);
						v125 = v32.wrapping_mul(v40);
						if ((v124 != (0i64 as i32))) {
							v157 = 0u64;
							break 'b15;
						} else {
							v134 = (v125.wrapping_shr(6u64 as u32) as u32);
							v136 = (((v125 as u32)) & 63u32);
							v138 = v70.wrapping_add(v134.wrapping_shl(3u32 as u32));
							v141 = (((a0.wrapping_add(((v138 as u64))) as u64)) as *const u64).read_unaligned();
							v145 = (((a0.wrapping_add(((v138.wrapping_add(8u32) as u64))) as u64)) as *const u64).read_unaligned();
							v148 = v141.wrapping_shr(((((v136 & 63u32)) as u64)) as u32);
							v149 = v145.wrapping_shl(1u64 as u32);
							v155 = (((v148 | v149.wrapping_shl(((((63u32.wrapping_sub(v136) & 63u32)) as u64)) as u32))) & v55);
							v157 = v155;
							break 'b15;
						}
					}
					v160 = v44.wrapping_add(v122).wrapping_add(v114).wrapping_add(v157);
					v75 = v160;
					break 'b6;
				} else {
					if ((((((v35 == 2u32)) as i32)) != (0i64 as i32))) {
						'b20: {
							v165 = (((a0.wrapping_add(((a1.wrapping_add(12u32) as u64))) as u64)) as *const u32).read_unaligned();
							v166 = (v165 as u64);
							v170 = 1u64.wrapping_shl(((((v165 & 63u32)) as u64)) as u32).wrapping_add(18446744073709551615u64);
							if ((((((v166 >= 64u64)) as i32)) != (0i64 as i32))) {
								v181 = 18446744073709551615u64;
								break 'b20;
							} else {
								v181 = v170;
								break 'b20;
							}
						}
						v185 = (((a0.wrapping_add(((a1.wrapping_add(16u32) as u64))) as u64)) as *const u32).read_unaligned();
						v186 = (v185 as u64);
						v187 = a1.wrapping_add(56u32);
						v190 = (((a0.wrapping_add(((v187 as u64))) as u64)) as *const u32).read_unaligned();
						v192 = (((v190 as i32)) as u32);
						v193 = (v187 & v67);
						v195 = v193.wrapping_add(v192.wrapping_mul(8u32));
						(v197, v198) = (v186, 0u64);
						'l25: loop {
							'b34: {
								v199 = v197.wrapping_sub(v198);
								if ((((((v199 > 1u64)) as i32)) != (0i64 as i32))) {
									'b36: {
										v208 = v198.wrapping_add(v199.wrapping_shr(1u64 as u32));
										v209 = v208.wrapping_mul(v166);
										v211 = (v209.wrapping_shr(6u64 as u32) as u32);
										v213 = (((v209 as u32)) & 63u32);
										v215 = v195.wrapping_add(v211.wrapping_shl(3u32 as u32));
										v218 = (((a0.wrapping_add(((v215 as u64))) as u64)) as *const u64).read_unaligned();
										v222 = (((a0.wrapping_add(((v215.wrapping_add(8u32) as u64))) as u64)) as *const u64).read_unaligned();
										v225 = v218.wrapping_shr(((((v213 & 63u32)) as u64)) as u32);
										v226 = v222.wrapping_shl(1u64 as u32);
										v235 = (((((((((v225 | v226.wrapping_shl(((((63u32.wrapping_sub(v213) & 63u32)) as u64)) as u32))) & v181)) <= v32)) as i32)) != (0i64 as i32));
										if v235 {
											v240 = v208;
											break 'b36;
										} else {
											v240 = v198;
											break 'b36;
										}
									}
									'b41: {
										if v235 {
											v244 = v197;
											break 'b41;
										} else {
											v244 = v208;
											break 'b41;
										}
									}
									v245 = any(&v8);
									if v245 {
										(v197, v198) = (v244, v240);
										continue 'l25;
									} else {
										v204 = 0u64;
										break 'b34;
									}
								} else {
									v204 = v198;
									break 'b34;
								}
							}
							v205 = any(&v8);
							if v205 {
								v249 = v204.wrapping_mul(v40);
								v251 = (v249.wrapping_shr(6u64 as u32) as u32);
								v253 = (((v249 as u32)) & 63u32);
								v255 = v70.wrapping_add(v251.wrapping_shl(3u32 as u32));
								v258 = (((a0.wrapping_add(((v255 as u64))) as u64)) as *const u64).read_unaligned();
								v262 = (((a0.wrapping_add(((v255.wrapping_add(8u32) as u64))) as u64)) as *const u64).read_unaligned();
								v265 = v258.wrapping_shr(((((v253 & 63u32)) as u64)) as u32);
								v266 = v262.wrapping_shl(1u64 as u32);
								v273 = v44.wrapping_add(((((v265 | v266.wrapping_shl(((((63u32.wrapping_sub(v253) & 63u32)) as u64)) as u32))) & v55)));
								v75 = v273;
								break 'b6;
							} else {
								v75 = 0u64;
								break 'b6;
							}
						}
					} else {
						if ((((((v35 == 5u32)) as i32)) != (0i64 as i32))) {
							'b26: {
								v279 = (((a0.wrapping_add(((a1.wrapping_add(12u32) as u64))) as u64)) as *const u32).read_unaligned();
								v280 = (v279 as u64);
								v284 = 1u64.wrapping_shl(((((v279 & 63u32)) as u64)) as u32).wrapping_add(18446744073709551615u64);
								if ((((((v280 >= 64u64)) as i32)) != (0i64 as i32))) {
									v304 = 18446744073709551615u64;
									break 'b26;
								} else {
									v304 = v284;
									break 'b26;
								}
							}
							v305 = v32.wrapping_mul(v280);
							v307 = (v305.wrapping_shr(6u64 as u32) as u32);
							v309 = (((v305 as u32)) & 63u32);
							v311 = v70.wrapping_add(v307.wrapping_shl(3u32 as u32));
							v314 = (((a0.wrapping_add(((v311 as u64))) as u64)) as *const u64).read_unaligned();
							v318 = (((a0.wrapping_add(((v311.wrapping_add(8u32) as u64))) as u64)) as *const u64).read_unaligned();
							v321 = v314.wrapping_shr(((((v309 & 63u32)) as u64)) as u32);
							v322 = v318.wrapping_shl(1u64 as u32);
							v328 = (((v321 | v322.wrapping_shl(((((63u32.wrapping_sub(v309) & 63u32)) as u64)) as u32))) & v304);
							v329 = a1.wrapping_add(56u32);
							v332 = (((a0.wrapping_add(((v329 as u64))) as u64)) as *const u32).read_unaligned();
							v334 = (((v332 as i32)) as u32);
							v335 = (v329 & v67);
							v337 = v335.wrapping_add(v334.wrapping_mul(8u32));
							v338 = v328.wrapping_mul(v40);
							v340 = (v338.wrapping_shr(6u64 as u32) as u32);
							v342 = (((v338 as u32)) & 63u32);
							v344 = v337.wrapping_add(v340.wrapping_shl(3u32 as u32));
							v347 = (((a0.wrapping_add(((v344 as u64))) as u64)) as *const u64).read_unaligned();
							v351 = (((a0.wrapping_add(((v344.wrapping_add(8u32) as u64))) as u64)) as *const u64).read_unaligned();
							v354 = v347.wrapping_shr(((((v342 & 63u32)) as u64)) as u32);
							v355 = v351.wrapping_shl(1u64 as u32);
							v362 = v44.wrapping_add(((((v354 | v355.wrapping_shl(((((63u32.wrapping_sub(v342) & 63u32)) as u64)) as u32))) & v55)));
							v75 = v362;
							break 'b6;
						} else {
							'b27: {
								v292 = (((a0.wrapping_add(((a1.wrapping_add(12u32) as u64))) as u64)) as *const u32).read_unaligned();
								v293 = (v292 as u64);
								v297 = 1u64.wrapping_shl(((((v292 & 63u32)) as u64)) as u32).wrapping_add(18446744073709551615u64);
								if ((((((v293 >= 64u64)) as i32)) != (0i64 as i32))) {
									v366 = 18446744073709551615u64;
									break 'b27;
								} else {
									v366 = v297;
									break 'b27;
								}
							}
							'b35: {
								v370 = (((a0.wrapping_add(((a1.wrapping_add(16u32) as u64))) as u64)) as *const u32).read_unaligned();
								v371 = (v370 as u64);
								v372 = a1.wrapping_add(56u32);
								v375 = (((a0.wrapping_add(((v372 as u64))) as u64)) as *const u32).read_unaligned();
								v377 = (((v375 as i32)) as u32);
								v378 = (v372 & v67);
								v380 = v378.wrapping_add(v377.wrapping_mul(8u32));
								v385 = v371.wrapping_mul(v40).wrapping_add(63u64).wrapping_shr(6u64 as u32).wrapping_add(1u64).wrapping_shl(6u64 as u32);
								v386 = v32.wrapping_shr(7u64 as u32);
								v387 = v386.wrapping_mul(v40);
								v389 = (v387.wrapping_shr(6u64 as u32) as u32);
								v391 = (((v387 as u32)) & 63u32);
								v393 = v380.wrapping_add(v389.wrapping_shl(3u32 as u32));
								v396 = (((a0.wrapping_add(((v393 as u64))) as u64)) as *const u64).read_unaligned();
								v400 = (((a0.wrapping_add(((v393.wrapping_add(8u32) as u64))) as u64)) as *const u64).read_unaligned();
								v403 = v396.wrapping_shr(((((v391 & 63u32)) as u64)) as u32);
								v404 = v400.wrapping_shl(1u64 as u32);
								v410 = (((v403 | v404.wrapping_shl(((((63u32.wrapping_sub(v391) & 63u32)) as u64)) as u32))) & v55);
								v412 = v385.wrapping_add(v386.wrapping_mul(v293));
								v414 = (v412.wrapping_shr(6u64 as u32) as u32);
								v416 = (((v412 as u32)) & 63u32);
								v418 = v380.wrapping_add(v414.wrapping_shl(3u32 as u32));
								v421 = (((a0.wrapping_add(((v418 as u64))) as u64)) as *const u64).read_unaligned();
								v425 = (((a0.wrapping_add(((v418.wrapping_add(8u32) as u64))) as u64)) as *const u64).read_unaligned();
								v428 = v421.wrapping_shr(((((v416 & 63u32)) as u64)) as u32);
								v429 = v425.wrapping_shl(1u64 as u32);
								v435 = (((v428 | v429.wrapping_shl(((((63u32.wrapping_sub(v416) & 63u32)) as u64)) as u32))) & v366);
								v436 = (v435 & 127u64);
								v437 = v435.wrapping_shr(7u64 as u32);
								v440 = v437.wrapping_add((((v32 & 127u64)).wrapping_mul(v436)));
								v445 = 1u64.wrapping_shl(((((((v436 as u32)) & 63u32)) as u64)) as u32).wrapping_add(18446744073709551615u64);
								if ((((((v436 >= 64u64)) as i32)) != (0i64 as i32))) {
									v452 = 18446744073709551615u64;
									break 'b35;
								} else {
									v452 = v445;
									break 'b35;
								}
							}
							v454 = (v440.wrapping_shr(6u64 as u32) as u32);
							v456 = (((v440 as u32)) & 63u32);
							v458 = v70.wrapping_add(v454.wrapping_shl(3u32 as u32));
							v461 = (((a0.wrapping_add(((v458 as u64))) as u64)) as *const u64).read_unaligned();
							v465 = (((a0.wrapping_add(((v458.wrapping_add(8u32) as u64))) as u64)) as *const u64).read_unaligned();
							v468 = v461.wrapping_shr(((((v456 & 63u32)) as u64)) as u32);
							v469 = v465.wrapping_shl(1u64 as u32);
							v475 = (((v468 | v469.wrapping_shl(((((63u32.wrapping_sub(v456) & 63u32)) as u64)) as u32))) & v452);
							v477 = v44.wrapping_add(v410).wrapping_add(v475);
							v75 = v477;
							break 'b6;
						}
					}
				}
			}
		}
	}
	return v75;
}

/// `k0_pass_stmts_items`'s chunk of every lane.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i02be4126c308b8b1(cx: Cx) {
	let (fp, cx) = (cx.fp, &cx);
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
	i827756c4476a3f4d(cx, fp.wrapping_add(8192), v1, v64);
	return;
}

/// `clif_f16_number`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i02d86fa48db2ddff(cx: &Cx, fp: *mut u8, k: R<1>, a0: R<2>, a1: R<2>, a2: R<2>, a3: R<1>) -> R<1> {
	let mut v2: R<1>;
	let mut v13: u64;
	let mut v15: R<1>;
	let mut v16: R<1>;
	let mut v17: u64;
	let mut v19: R<1>;
	let mut v20: R<1>;
	let mut v21: R<1>;
	let mut v22: u64;
	let mut v24: R<1>;
	let mut v25: R<1>;
	let mut v26: R<1>;
	let mut v27: bool;
	let mut v30: R<1>;
	let mut v32: R<2>;
	let mut v33: R<1>;
	let mut v38: R<1>;
	let mut v40: R<1>;
	let mut v41: R<1>;
	let mut v42: R<1>;
	let mut v43: bool;
	let mut v45: R<1>;
	let mut v47: R<1>;
	let mut v49: R<2>;
	let mut v50: R<1>;
	let mut v51: R<1>;
	let mut v56: R<1>;
	let mut v60: R<1>;
	'b5: {
		v2 = k;
		v13 = (l64(a0)[first(&v2) & 7] as u64);
		v15 = eq64(a0, splat64(v13 as u64));
		v16 = bic_r(v2, v15);
		v17 = (l64(a1)[first(&v2) & 7] as u64);
		v19 = eq64(a1, splat64(v17 as u64));
		v20 = bic_r(v2, v19);
		v21 = orr_r(v16, v20);
		v22 = (l64(a2)[first(&v2) & 7] as u64);
		v24 = eq64(a2, splat64(v22 as u64));
		v25 = bic_r(v2, v24);
		v26 = orr_r(v21, v25);
		v27 = any(&v26);
		if v27 {
			v30 = i14540bada6bee394(cx, fp.wrapping_add(2560), v2, a0, a1, a2, 0u32, R(core::array::from_fn(|r| vshlq_u32(a3.0[r], vdupq_n_s32(-(((10u32 as u32) % 32) as i32))))));
			v32 = if32e2fa59b1bf1d8(cx, fp.wrapping_add(4608), v2, a0, v30, and_r(a3, splat(1023u32 as u32)), 1u32);
			v33 = lo::<1, 2>(v32);
			v38 = lda_u32(add64(a1, splat64((((76u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64)) as u64)), v2);
			v40 = clt_r(v33, v38);
			v41 = and_r(v2, v40);
			v42 = bic_r(v2, v41);
			v43 = any(&v42);
			if v43 {
				v49 = i3f37af9776f83323(cx, fp.wrapping_add(2560), v42, a0, a1, a2, 0u32, a3);
				v50 = lo::<1, 2>(v49);
				v51 = sub_r(v33, v38);
				v56 = lda_u32(add64(a1, splat64((((80u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64)) as u64)), v42);
				v60 = bsl_r(v42, add_r(add_r(v38, mul_r(v51, v56)), v50), v33);
				v47 = v60;
				break 'b5;
			} else {
				v47 = v33;
				break 'b5;
			}
		} else {
			v45 = i096e2131172f4eda(cx, fp.wrapping_add(0), v2, v13, v17, v22, a3);
			v47 = v45;
			break 'b5;
		}
	}
	return v47;
}

