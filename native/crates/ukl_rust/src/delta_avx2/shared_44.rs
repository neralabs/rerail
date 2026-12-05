//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use rerail_ukl_lanes::x86::avx2::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::x86::avx2_w8::*;
use super::shared::*;

/// `ch_lower`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i9164c68e6d1afbff(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: R<1>, a3: R<1>, a4: R<1>, a5: u64, a6: u32, a7: bool) -> R<1> {
	let mut v25: R<1>;
	let mut v34: R<1>;
	let mut v37: u32;
	let mut v39: i64;
	let mut v58: u32;
	let mut v60: u32;
	let mut v61: bool;
	let mut v67: R<1>;
	let mut v64: R<1>;
	let mut v65: R<1>;
	let mut v68: R<1>;
	let mut v69: R<1>;
	let mut v70: bool;
	let mut v72: R<1>;
	let mut v74: R<1>;
	let mut v77: R<1>;
	let mut v78: R<1>;
	let mut v79: R<1>;
	let mut v80: R<1>;
	let mut v83: R<1>;
	let mut v84: R<1>;
	let mut v85: R<1>;
	let mut v86: bool;
	let mut v88: R<1>;
	let mut v89: R<2>;
	let mut v91: R<2>;
	let mut v93: R<2>;
	let mut v94: R<1>;
	let mut v97: R<2>;
	let mut v98: R<1>;
	let mut v101: R<2>;
	let mut v102: R<1>;
	let mut v104: u32;
	let mut v105: i64;
	let mut v107: u32;
	let mut v108: i64;
	let mut v110: u32;
	let mut v111: i64;
	let mut v112: R<2>;
	let mut v113: R<1>;
	let mut v119: R<1>;
	let mut v120: R<2>;
	let mut v121: R<2>;
	let mut v122: R<1>;
	let mut v123: R<1>;
	let mut v124: R<1>;
	let mut v125: R<1>;
	let mut v126: R<1>;
	let mut v117: R<1>;
	let mut v127: bool;
	let mut v204: R<1>;
	let mut v206: R<1>;
	let mut v207: R<1>;
	let mut v208: bool;
	let mut v129: R<1>;
	let mut v130: R<1>;
	let mut v131: R<1>;
	let mut v132: R<1>;
	let mut v211: R<1>;
	let mut v212: R<2>;
	let mut v213: R<2>;
	let mut v214: R<1>;
	let mut v215: R<2>;
	let mut v216: R<2>;
	let mut v217: R<1>;
	let mut v218: R<1>;
	let mut v219: R<1>;
	let mut v222: R<2>;
	let mut v223: R<1>;
	let mut v225: R<1>;
	let mut v226: R<1>;
	let mut v228: R<1>;
	let mut v229: R<1>;
	let mut v232: R<1>;
	let mut v233: R<1>;
	let mut v234: R<1>;
	let mut v235: R<1>;
	let mut v236: R<1>;
	let mut v238: R<1>;
	let mut v239: R<1>;
	let mut v240: bool;
	let mut v133: R<1>;
	let mut v136: R<1>;
	let mut v137: i64;
	let mut v138: R<1>;
	let mut v139: R<1>;
	let mut v141: R<2>;
	let mut v144: R<1>;
	let mut v146: R<2>;
	let mut v149: R<1>;
	let mut v151: R<2>;
	let mut v152: R<1>;
	let mut v154: R<1>;
	let mut v156: R<2>;
	let mut v157: R<1>;
	let mut v159: R<1>;
	let mut v163: R<1>;
	let mut v165: R<2>;
	let mut v166: R<1>;
	let mut v167: R<1>;
	let mut v168: R<1>;
	let mut v169: R<1>;
	let mut v173: R<1>;
	let mut v175: R<2>;
	let mut v176: R<1>;
	let mut v180: R<1>;
	let mut v182: R<2>;
	let mut v184: R<1>;
	let mut v188: R<1>;
	let mut v192: R<1>;
	let mut v196: R<1>;
	let mut v201: R<1>;
	let mut v202: bool;
	let mut v243: R<1>;
	let mut v247: R<1>;
	let mut v251: R<1>;
	let mut v255: R<1>;
	let mut v259: R<1>;
	let mut v263: R<1>;
	let mut v267: R<1>;
	let mut v271: R<1>;
	let mut v284: R<1>;
	let mut v285: R<1>;
	let mut v286: R<1>;
	let mut v287: R<1>;
	let mut v288: R<1>;
	let mut v277: R<1>;
	let mut v278: R<1>;
	let mut v279: R<1>;
	let mut v280: R<1>;
	let mut v289: bool;
	let mut v281: R<1>;
	let mut v282: bool;
	let mut v298: R<1>;
	let mut v299: R<1>;
	let mut v300: bool;
	let mut v291: R<1>;
	let mut v292: R<1>;
	let mut v293: R<1>;
	let mut v428: R<1>;
	let mut v429: R<1>;
	let mut v430: R<2>;
	let mut v431: R<1>;
	let mut v432: R<1>;
	let mut v433: R<1>;
	let mut v434: R<1>;
	let mut v435: R<1>;
	let mut v436: R<1>;
	let mut v304: R<1>;
	let mut v306: R<1>;
	let mut v307: R<1>;
	let mut v308: R<1>;
	let mut v309: R<1>;
	let mut v310: R<1>;
	let mut v311: bool;
	let mut v294: R<1>;
	let mut v295: bool;
	let mut v437: bool;
	let mut v314: R<2>;
	let mut v315: R<2>;
	let mut v316: R<1>;
	let mut v318: R<1>;
	let mut v320: R<1>;
	let mut v322: R<2>;
	let mut v325: R<1>;
	let mut v326: R<1>;
	let mut v327: R<1>;
	let mut v328: bool;
	let mut v331: R<1>;
	let mut v332: R<1>;
	let mut v333: R<1>;
	let mut v414: R<1>;
	let mut v421: R<1>;
	let mut v423: R<1>;
	let mut v446: R<1>;
	let mut v447: R<1>;
	let mut v448: bool;
	let mut v439: R<1>;
	let mut v440: R<1>;
	let mut v441: R<1>;
	let mut v337: R<2>;
	let mut v338: R<1>;
	let mut v340: R<1>;
	let mut v341: R<1>;
	let mut v342: R<1>;
	let mut v343: R<1>;
	let mut v346: R<1>;
	let mut v349: R<1>;
	let mut v350: R<1>;
	let mut v351: bool;
	let mut v354: R<1>;
	let mut v355: R<1>;
	let mut v334: R<1>;
	let mut v335: bool;
	let mut v451: R<1>;
	let mut v452: R<1>;
	let mut v453: R<1>;
	let mut v454: R<1>;
	let mut v455: R<1>;
	let mut v456: R<1>;
	let mut v457: R<1>;
	let mut v458: bool;
	let mut v442: R<1>;
	let mut v443: bool;
	let mut v372: R<1>;
	let mut v357: R<1>;
	let mut v358: R<1>;
	let mut v359: R<1>;
	let mut v360: R<1>;
	let mut v361: R<1>;
	let mut v363: R<1>;
	let mut v364: R<1>;
	let mut v365: R<1>;
	let mut v366: R<1>;
	let mut v367: R<1>;
	let mut v368: bool;
	let mut v411: R<1>;
	let mut v463: R<1>;
	let mut v491: R<1>;
	let mut v492: R<1>;
	let mut v493: R<1>;
	let mut v466: R<1>;
	let mut v1256: R<1>;
	let mut v1257: bool;
	let mut v375: R<1>;
	let mut v378: R<1>;
	let mut v379: R<1>;
	let mut v382: R<1>;
	let mut v386: R<1>;
	let mut v392: R<1>;
	let mut v394: R<2>;
	let mut v395: R<2>;
	let mut v400: R<1>;
	let mut v402: R<2>;
	let mut v403: R<2>;
	let mut v494: bool;
	let mut v470: R<2>;
	let mut v471: R<1>;
	let mut v472: R<2>;
	let mut v473: R<2>;
	let mut v475: R<2>;
	let mut v476: R<1>;
	let mut v479: R<2>;
	let mut v480: R<1>;
	let mut v483: R<2>;
	let mut v484: R<2>;
	let mut v485: R<1>;
	let mut v487: R<1>;
	let mut v488: R<1>;
	let mut v489: bool;
	let mut v1261: R<1>;
	let mut v1267: R<1>;
	let mut v1273: R<1>;
	let mut v1279: R<1>;
	let mut v1285: R<1>;
	let mut v1291: R<1>;
	let mut v1297: R<1>;
	let mut v1303: R<1>;
	let mut v1307: R<1>;
	let mut v1309: R<1>;
	let mut v1310: R<1>;
	let mut v1313: R<1>;
	let mut v1314: R<1>;
	let mut v500: R<1>;
	let mut v504: R<1>;
	let mut v505: R<1>;
	let mut v506: bool;
	let mut v496: R<1>;
	let mut v644: R<2>;
	let mut v646: R<1>;
	let mut v648: R<1>;
	let mut v649: R<1>;
	let mut v650: R<1>;
	let mut v651: R<1>;
	let mut v652: R<1>;
	let mut v653: R<1>;
	let mut v654: R<1>;
	let mut v657: R<1>;
	let mut v658: R<1>;
	let mut v659: R<1>;
	let mut v660: R<1>;
	let mut v1315: R<1>;
	let mut v1316: bool;
	let mut v512: R<1>;
	let mut v513: R<1>;
	let mut v514: R<1>;
	let mut v515: bool;
	let mut v497: R<1>;
	let mut v498: R<1>;
	let mut v534: R<1>;
	let mut v535: R<1>;
	let mut v536: R<1>;
	let mut v661: R<1>;
	let mut v662: R<1>;
	let mut v663: bool;
	let mut v1319: R<1>;
	let mut v1325: R<1>;
	let mut v1331: R<1>;
	let mut v1337: R<1>;
	let mut v1343: R<1>;
	let mut v1349: R<1>;
	let mut v1355: R<1>;
	let mut v1361: R<1>;
	let mut v1362: R<1>;
	let mut v1363: R<1>;
	let mut v1364: R<1>;
	let mut v1365: R<1>;
	let mut v518: R<1>;
	let mut v519: R<1>;
	let mut v520: R<1>;
	let mut v523: R<1>;
	let mut v537: bool;
	let mut v665: R<1>;
	let mut v666: R<1>;
	let mut v668: R<1>;
	let mut v669: R<1>;
	let mut v670: R<1>;
	let mut v672: R<1>;
	let mut v673: R<1>;
	let mut v676: R<1>;
	let mut v688: R<1>;
	let mut v689: R<1>;
	let mut v690: R<1>;
	let mut v691: R<1>;
	let mut v692: R<1>;
	let mut v693: R<1>;
	let mut v694: R<1>;
	let mut v679: R<1>;
	let mut v680: R<1>;
	let mut v681: R<1>;
	let mut v682: R<1>;
	let mut v683: R<1>;
	let mut v684: R<1>;
	let mut v1366: bool;
	let mut v524: R<1>;
	let mut v525: R<1>;
	let mut v526: R<1>;
	let mut v527: R<1>;
	let mut v528: bool;
	let mut v548: R<1>;
	let mut v551: R<1>;
	let mut v552: R<1>;
	let mut v553: bool;
	let mut v539: R<1>;
	let mut v695: bool;
	let mut v685: R<1>;
	let mut v686: bool;
	let mut v1375: R<1>;
	let mut v1376: R<1>;
	let mut v1377: bool;
	let mut v1368: R<1>;
	let mut v1369: R<1>;
	let mut v1370: R<1>;
	let mut v531: R<1>;
	let mut v560: R<1>;
	let mut v561: R<1>;
	let mut v562: R<1>;
	let mut v563: R<1>;
	let mut v564: bool;
	let mut v541: R<1>;
	let mut v544: R<1>;
	let mut v545: R<1>;
	let mut v546: bool;
	let mut v706: R<1>;
	let mut v707: R<1>;
	let mut v708: bool;
	let mut v697: R<1>;
	let mut v698: R<1>;
	let mut v699: R<1>;
	let mut v700: R<1>;
	let mut v701: R<1>;
	let mut v1253: R<1>;
	let mut v1381: R<1>;
	let mut v1383: R<1>;
	let mut v1384: R<1>;
	let mut v1385: R<1>;
	let mut v1386: R<1>;
	let mut v1387: R<1>;
	let mut v1388: bool;
	let mut v1371: R<1>;
	let mut v1372: bool;
	let mut v568: R<1>;
	let mut v571: R<1>;
	let mut v572: R<1>;
	let mut v575: R<2>;
	let mut v576: R<1>;
	let mut v578: R<1>;
	let mut v581: R<1>;
	let mut v582: R<1>;
	let mut v583: bool;
	let mut v711: R<2>;
	let mut v713: R<1>;
	let mut v715: R<1>;
	let mut v716: R<1>;
	let mut v717: R<1>;
	let mut v718: R<1>;
	let mut v719: R<1>;
	let mut v720: bool;
	let mut v702: R<1>;
	let mut v703: bool;
	let mut v1391: R<2>;
	let mut v1392: R<2>;
	let mut v1393: R<1>;
	let mut v1394: R<1>;
	let mut v1396: R<1>;
	let mut v1398: R<1>;
	let mut v1399: R<1>;
	let mut v1400: R<1>;
	let mut v1401: bool;
	let mut v1404: R<1>;
	let mut v1405: R<1>;
	let mut v1406: R<1>;
	let mut v1486: R<1>;
	let mut v1490: R<1>;
	let mut v1492: R<1>;
	let mut v586: R<1>;
	let mut v589: R<1>;
	let mut v590: R<1>;
	let mut v591: R<1>;
	let mut v723: R<2>;
	let mut v724: R<2>;
	let mut v725: R<1>;
	let mut v727: R<1>;
	let mut v728: R<1>;
	let mut v729: R<1>;
	let mut v730: R<1>;
	let mut v731: R<1>;
	let mut v732: bool;
	let mut v735: R<1>;
	let mut v736: R<1>;
	let mut v737: R<1>;
	let mut v738: R<1>;
	let mut v767: R<1>;
	let mut v768: R<1>;
	let mut v769: bool;
	let mut v1410: R<2>;
	let mut v1411: R<1>;
	let mut v1413: R<1>;
	let mut v1414: R<1>;
	let mut v1415: R<1>;
	let mut v1416: R<1>;
	let mut v1417: R<1>;
	let mut v1418: R<1>;
	let mut v1421: R<1>;
	let mut v1424: R<1>;
	let mut v1425: R<1>;
	let mut v1428: R<1>;
	let mut v1429: R<1>;
	let mut v1430: R<1>;
	let mut v1431: R<1>;
	let mut v1407: R<1>;
	let mut v1408: bool;
	let mut v592: bool;
	let mut v742: R<1>;
	let mut v743: R<1>;
	let mut v744: R<1>;
	let mut v745: bool;
	let mut v739: R<1>;
	let mut v740: bool;
	let mut v772: R<1>;
	let mut v773: R<1>;
	let mut v776: R<1>;
	let mut v1433: R<1>;
	let mut v1434: R<1>;
	let mut v1435: R<1>;
	let mut v1436: R<1>;
	let mut v1437: R<1>;
	let mut v1439: R<1>;
	let mut v1440: R<1>;
	let mut v1441: R<1>;
	let mut v1442: R<1>;
	let mut v1443: R<1>;
	let mut v1444: bool;
	let mut v1481: R<1>;
	let mut v594: R<1>;
	let mut v597: R<1>;
	let mut v598: R<1>;
	let mut v599: bool;
	let mut v748: R<2>;
	let mut v749: R<1>;
	let mut v751: R<1>;
	let mut v754: R<1>;
	let mut v764: R<1>;
	let mut v777: R<1>;
	let mut v778: bool;
	let mut v1448: R<1>;
	let mut v1450: R<1>;
	let mut v1456: R<1>;
	let mut v1462: R<1>;
	let mut v1464: R<2>;
	let mut v1465: R<2>;
	let mut v1470: R<1>;
	let mut v1472: R<2>;
	let mut v1473: R<2>;
	let mut v602: R<1>;
	let mut v605: R<1>;
	let mut v606: R<1>;
	let mut v607: R<1>;
	let mut v608: R<1>;
	let mut v609: R<1>;
	let mut v610: R<1>;
	let mut v611: bool;
	let mut v755: R<1>;
	let mut v756: R<1>;
	let mut v757: R<1>;
	let mut v759: R<1>;
	let mut v760: R<1>;
	let mut v761: R<1>;
	let mut v787: R<1>;
	let mut v788: R<1>;
	let mut v789: R<1>;
	let mut v782: R<1>;
	let mut v783: R<1>;
	let mut v784: R<1>;
	let mut v785: R<1>;
	let mut v614: R<1>;
	let mut v615: R<1>;
	let mut v618: R<2>;
	let mut v621: R<2>;
	let mut v790: bool;
	let mut v622: R<2>;
	let mut v627: R<1>;
	let mut v629: R<1>;
	let mut v631: R<1>;
	let mut v634: R<1>;
	let mut v635: R<1>;
	let mut v636: R<1>;
	let mut v637: R<1>;
	let mut v638: bool;
	let mut v811: R<1>;
	let mut v814: R<1>;
	let mut v815: R<1>;
	let mut v816: bool;
	let mut v792: R<1>;
	let mut v850: R<1>;
	let mut v851: R<1>;
	let mut v852: R<1>;
	let mut v855: R<1>;
	let mut v856: R<1>;
	let mut v857: R<1>;
	let mut v858: R<1>;
	let mut v859: R<1>;
	let mut v860: R<1>;
	let mut v861: R<1>;
	let mut v863: R<1>;
	let mut v865: R<1>;
	let mut v866: R<1>;
	let mut v868: R<1>;
	let mut v869: R<1>;
	let mut v870: bool;
	let mut v873: R<1>;
	let mut v874: R<1>;
	let mut v875: R<1>;
	let mut v876: R<1>;
	let mut v877: R<1>;
	let mut v641: R<1>;
	let mut v821: R<1>;
	let mut v823: R<2>;
	let mut v824: R<1>;
	let mut v826: R<1>;
	let mut v827: R<1>;
	let mut v828: R<1>;
	let mut v829: bool;
	let mut v793: R<1>;
	let mut v795: R<1>;
	let mut v796: R<1>;
	let mut v797: R<1>;
	let mut v798: R<1>;
	let mut v799: R<1>;
	let mut v800: R<1>;
	let mut v802: R<1>;
	let mut v803: R<1>;
	let mut v804: R<1>;
	let mut v805: R<1>;
	let mut v806: R<1>;
	let mut v807: R<1>;
	let mut v808: R<1>;
	let mut v809: R<1>;
	let mut v882: R<1>;
	let mut v885: R<1>;
	let mut v886: R<1>;
	let mut v887: R<1>;
	let mut v888: bool;
	let mut v878: R<1>;
	let mut v879: R<1>;
	let mut v880: bool;
	let mut v832: R<1>;
	let mut v835: R<1>;
	let mut v838: R<1>;
	let mut v891: R<1>;
	let mut v892: R<1>;
	let mut v893: bool;
	let mut v896: R<1>;
	let mut v926: R<1>;
	let mut v929: R<1>;
	let mut v930: R<1>;
	let mut v931: bool;
	let mut v839: R<1>;
	let mut v840: R<1>;
	let mut v841: R<1>;
	let mut v842: R<1>;
	let mut v843: bool;
	let mut v910: R<1>;
	let mut v911: R<1>;
	let mut v912: R<1>;
	let mut v913: bool;
	let mut v916: R<1>;
	let mut v899: R<1>;
	let mut v900: R<1>;
	let mut v901: R<1>;
	let mut v902: R<1>;
	let mut v905: R<1>;
	let mut v906: R<1>;
	let mut v908: R<1>;
	let mut v935: R<1>;
	let mut v936: R<1>;
	let mut v937: bool;
	let mut v940: R<1>;
	let mut v941: R<1>;
	let mut v846: R<1>;
	let mut v919: R<1>;
	let mut v920: R<1>;
	let mut v923: R<1>;
	let mut v917: R<1>;
	let mut v993: R<1>;
	let mut v994: R<1>;
	let mut v996: R<1>;
	let mut v997: R<1>;
	let mut v999: R<1>;
	let mut v1000: R<1>;
	let mut v1004: R<1>;
	let mut v1007: R<1>;
	let mut v943: R<1>;
	let mut v949: R<1>;
	let mut v951: R<2>;
	let mut v956: R<1>;
	let mut v962: R<1>;
	let mut v964: R<2>;
	let mut v966: R<1>;
	let mut v972: R<1>;
	let mut v974: R<2>;
	let mut v975: R<2>;
	let mut v980: R<1>;
	let mut v982: R<2>;
	let mut v987: R<1>;
	let mut v1106: R<1>;
	let mut v1107: R<1>;
	let mut v1108: R<1>;
	let mut v924: R<1>;
	let mut v1009: R<1>;
	let mut v1010: R<1>;
	let mut v1011: bool;
	let mut v1109: bool;
	let mut v1013: R<2>;
	let mut v1015: R<1>;
	let mut v1016: R<1>;
	let mut v1017: R<1>;
	let mut v1018: R<1>;
	let mut v1019: bool;
	let mut v1022: R<1>;
	let mut v1128: R<1>;
	let mut v1129: R<1>;
	let mut v1130: bool;
	let mut v1111: R<1>;
	let mut v1029: R<2>;
	let mut v1030: R<2>;
	let mut v1031: R<1>;
	let mut v1033: R<1>;
	let mut v1036: R<1>;
	let mut v1024: R<1>;
	let mut v1025: R<1>;
	let mut v1026: R<1>;
	let mut v1027: bool;
	let mut v1133: R<2>;
	let mut v1135: R<1>;
	let mut v1136: R<2>;
	let mut v1137: R<2>;
	let mut v1138: R<1>;
	let mut v1139: R<1>;
	let mut v1141: R<1>;
	let mut v1143: R<1>;
	let mut v1145: R<2>;
	let mut v1148: R<1>;
	let mut v1149: R<1>;
	let mut v1150: bool;
	let mut v1114: R<1>;
	let mut v1121: R<1>;
	let mut v1123: R<1>;
	let mut v1124: R<1>;
	let mut v1125: R<1>;
	let mut v1037: R<1>;
	let mut v1038: R<1>;
	let mut v1039: bool;
	let mut v1088: R<1>;
	let mut v1091: R<1>;
	let mut v1153: R<2>;
	let mut v1154: R<1>;
	let mut v1155: R<1>;
	let mut v1158: R<1>;
	let mut v1159: R<1>;
	let mut v1160: R<1>;
	let mut v1161: R<1>;
	let mut v1164: R<1>;
	let mut v1166: R<2>;
	let mut v1167: R<1>;
	let mut v1168: R<1>;
	let mut v1169: bool;
	let mut v1172: R<1>;
	let mut v1173: R<1>;
	let mut v1041: R<2>;
	let mut v1042: R<2>;
	let mut v1043: R<1>;
	let mut v1045: R<1>;
	let mut v1046: R<1>;
	let mut v1047: bool;
	let mut v1096: R<1>;
	let mut v1097: R<1>;
	let mut v1098: R<1>;
	let mut v1099: R<1>;
	let mut v1100: R<1>;
	let mut v1101: R<1>;
	let mut v1102: R<1>;
	let mut v1212: R<1>;
	let mut v1213: R<1>;
	let mut v1214: R<1>;
	let mut v1215: R<1>;
	let mut v1216: R<1>;
	let mut v1217: R<1>;
	let mut v1218: bool;
	let mut v1174: R<1>;
	let mut v1176: R<1>;
	let mut v1179: R<1>;
	let mut v1180: R<1>;
	let mut v1183: R<1>;
	let mut v1187: R<1>;
	let mut v1193: R<1>;
	let mut v1195: R<2>;
	let mut v1196: R<2>;
	let mut v1201: R<1>;
	let mut v1203: R<2>;
	let mut v1204: R<2>;
	let mut v1209: R<1>;
	let mut v1210: bool;
	let mut v1052: R<1>;
	let mut v1055: R<1>;
	let mut v1057: R<1>;
	let mut v1058: R<1>;
	let mut v1059: R<1>;
	let mut v1060: R<1>;
	let mut v1061: bool;
	let mut v1222: R<1>;
	let mut v1225: R<1>;
	let mut v1226: R<1>;
	let mut v1227: R<1>;
	let mut v1228: bool;
	let mut v1249: R<1>;
	let mut v1065: R<1>;
	let mut v1067: R<1>;
	let mut v1068: R<1>;
	let mut v1070: R<1>;
	let mut v1071: R<1>;
	let mut v1073: R<1>;
	let mut v1074: R<1>;
	let mut v1079: R<1>;
	let mut v1082: R<1>;
	let mut v1231: R<1>;
	let mut v1234: R<1>;
	let mut v1083: R<1>;
	let mut v1084: R<1>;
	let mut v1085: R<1>;
	let mut v1235: bool;
	let mut v1238: R<1>;
	let mut v1239: R<1>;
	let mut v1242: R<1>;
	let mut v1245: R<1>;
	'b3: {
		v25 = k;
		v34 = R([vdupq_n_u32(0); 1]);
		v37 = 0u32;
		v39 = 0i64;
		v58 = (((a0.wrapping_add(176u64) as u64)) as *const u32).read_unaligned();
		v60 = (((a0.wrapping_add(180u64) as u64)) as *const u32).read_unaligned();
		v61 = (v58 == 4294967295u32);
		if v61 {
			v67 = splat(if v61 { u32::MAX } else { 0 });
			break 'b3;
		} else {
			v64 = ifc0c15a0162a79e8(Cx { fp: cx.fp.wrapping_add(28160), ..cx }, v25, a0, splat(v58 as u32));
			v65 = cge_r(a2, v64);
			v67 = v65;
			break 'b3;
		}
	}
	'b6: {
		v68 = v67;
		v69 = bic_r(v25, v68);
		v70 = any(&v69);
		if v70 {
			v72 = i05b415f2a6b9e5bc(Cx { fp: cx.fp.wrapping_add(28160), ..cx }, v69, a0, splat(v58 as u32), a2);
			v74 = bsl_r(v69, ceq_r(v72, R([vdupq_n_u32(0); 1])), v67);
			v77 = v74;
			break 'b6;
		} else {
			v77 = v67;
			break 'b6;
		}
	}
	'b10: {
		v78 = v77;
		v79 = and_r(v25, v78);
		v80 = bic_r(v25, v79);
		v83 = ceq_r(bsl_r(v80, a2, splat(4294967295u32 as u32)), splat(4294967295u32 as u32));
		v84 = and_r(v25, v83);
		v85 = bic_r(v25, v84);
		v86 = any(&v85);
		if v86 {
			v88 = i1875e4bf43c75ef1(Cx { fp: cx.fp.wrapping_add(30208), ..cx }, v85, a0, splat(v58 as u32), a2);
			v89 = fla((cx.fp as u64).wrapping_add(26880), 80);
			ib0b75e66f1d9b0b6(Cx { fp: cx.fp.wrapping_add(30208), ..cx }, v85, a0, v88);
			v91 = fla((cx.fp as u64).wrapping_add(38912), 80);
			cpyb((cx.fp as u64).wrapping_add(26880), (cx.fp as u64).wrapping_add(38912), &v85, 80);
			v93 = ief128bacd117ba22(Cx { fp: cx.fp.wrapping_add(30208), ..cx }, v85, v89, a2, splat(0u32 as u32));
			v94 = i1875e4bf43c75ef1(Cx { fp: cx.fp.wrapping_add(30208), ..cx }, v85, a0, splat(v58 as u32), a2);
			ib0b75e66f1d9b0b6(Cx { fp: cx.fp.wrapping_add(30208), ..cx }, v85, a0, v94);
			cpyb((cx.fp as u64).wrapping_add(26880), (cx.fp as u64).wrapping_add(38912), &v85, 80);
			v97 = ief128bacd117ba22(Cx { fp: cx.fp.wrapping_add(30208), ..cx }, v85, v89, a2, splat(1u32 as u32));
			v98 = i1875e4bf43c75ef1(Cx { fp: cx.fp.wrapping_add(30208), ..cx }, v85, a0, splat(v58 as u32), a2);
			ib0b75e66f1d9b0b6(Cx { fp: cx.fp.wrapping_add(30208), ..cx }, v85, a0, v98);
			cpyb((cx.fp as u64).wrapping_add(26880), (cx.fp as u64).wrapping_add(38912), &v85, 80);
			v101 = ief128bacd117ba22(Cx { fp: cx.fp.wrapping_add(30208), ..cx }, v85, v89, a2, splat(2u32 as u32));
			v102 = i23d7852c57114c54(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v85, a0, a1, v93, v97);
			v104 = (((a1.wrapping_add(424u64) as u64)) as *const u32).read_unaligned();
			v105 = (v104 as i64);
			v107 = (((a1.wrapping_add(420u64) as u64)) as *const u32).read_unaligned();
			v108 = (v107 as i64);
			v110 = (((a1.wrapping_add(428u64) as u64)) as *const u32).read_unaligned();
			v111 = (v110 as i64);
			v112 = fla((cx.fp as u64).wrapping_add(12288), 4);
			v113 = id7246fc102bb9b28(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v85, a0, v93, v97, splat(if true { u32::MAX } else { 0 }), splat64((0i64 as i64) as u64), splat64((0i64 as i64) as u64));
			{ let i = words1(iota(0)); stj_u32(v85, v113, |j| (((cx.fp as u64).wrapping_add(12288)).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
			(v119, v120, v121, v122, v123, v124, v125, v126) = (v85, splat64((0i64 as i64) as u64), splat64((0i64 as i64) as u64), splat(if true { u32::MAX } else { 0 }), splat(0u32 as u32), splat(4294967295u32 as u32), splat(0u32 as u32), splat(4294967295u32 as u32));
			'l9: loop {
				'b15: {
					v127 = any(&v119);
					if v127 {
						v204 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64).wrapping_add(12288)) as *const u32).add(8 * r))));
						v206 = cne_r(v204, splat(4294967295u32 as u32));
						v207 = and_r(v119, v206);
						v208 = any(&v207);
						if v208 {
							v211 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64).wrapping_add(12288)) as *const u32).add(8 * r))));
							v212 = ibd57bf154af6778e(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v207, a0, v211);
							v213 = bsl_w(v207, v212, v120);
							v214 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64).wrapping_add(12288)) as *const u32).add(8 * r))));
							v215 = i5c15224620eab1ec(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v207, a0, v214);
							v216 = bsl_w(v207, v215, v121);
							v217 = bsl_r(v207, splat(if false { u32::MAX } else { 0 }), v122);
							v218 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64).wrapping_add(12288)) as *const u32).add(8 * r))));
							v219 = i1875e4bf43c75ef1(Cx { fp: cx.fp.wrapping_add(30208), ..cx }, v207, a0, splat(v60 as u32), v218);
							ib0b75e66f1d9b0b6(Cx { fp: cx.fp.wrapping_add(30208), ..cx }, v207, a0, v219);
							cpyb((cx.fp as u64).wrapping_add(26880), (cx.fp as u64).wrapping_add(38912), &v207, 80);
							v222 = ief128bacd117ba22(Cx { fp: cx.fp.wrapping_add(30208), ..cx }, v207, v89, v218, splat(4u32 as u32));
							v223 = i7b58b001ecb4fea9(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v207, a1, v222);
							v225 = ceq_r(v223, R([vdupq_n_u32(0); 1]));
							v226 = and_r(v207, v225);
							v228 = bsl_r(v226, add_r(v123, splat(1u32 as u32)), v123);
							v229 = cgt_r(a3, splat(0u32 as u32));
							v232 = and_r(v229, ceq_r(v228, a3));
							v233 = and_r(v226, v232);
							v234 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64).wrapping_add(12288)) as *const u32).add(8 * r))));
							v235 = bsl_r(v233, v234, v124);
							v236 = bsl_r(v233, v125, v126);
							v238 = bsl_r(v207, add_r(v125, splat(1u32 as u32)), v125);
							v239 = bic_r(v207, v84);
							v240 = any(&v239);
							if v240 {
								v243 = id7246fc102bb9b28(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v239, a0, v93, v97, v217, v213, v216);
								{ let i = words1(iota(0)); stj_u32(v239, v243, |j| (((cx.fp as u64).wrapping_add(12288)).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
								(v119, v120, v121, v122, v123, v124, v125, v126) = (v239, v213, v216, v217, v228, v235, v238, v236);
								continue 'l9;
							} else {
								(v129, v130, v131, v132) = (v228, v236, v238, v235);
								break 'b15;
							}
						} else {
							(v129, v130, v131, v132) = (v123, v126, v125, v124);
							break 'b15;
						}
					} else {
						(v129, v130, v131, v132) = (v123, v126, v125, v124);
						break 'b15;
					}
				}
				'b21: {
					v133 = ceq_r(v102, R([vdupq_n_u32(0); 1]));
					v136 = and_r(v133, ceq_r(a3, add_r(v129, splat(1u32 as u32))));
					v137 = ((-1i64 as i32) as i64);
					v138 = i417a91364125da99(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v85, a0, v93, v97, splat64(v137 as u64), splat64(v137 as u64));
					v139 = add_r(a4, splat(0u32 as u32));
					v141 = add64(splat64(a1 as u64), cat_w(v139, R([vdupq_n_u32(0); 1])));
					{ let i = words1(v139); stj_u32(v85, (lo::<1, 2>(v93)), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
					v144 = add_r(a4, splat(4u32 as u32));
					v146 = add64(splat64(a1 as u64), cat_w(v144, R([vdupq_n_u32(0); 1])));
					{ let i = words1(v144); stj_u32(v85, (lo::<1, 2>(v97)), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
					v149 = add_r(a4, splat(8u32 as u32));
					v151 = add64(splat64(a1 as u64), cat_w(v149, R([vdupq_n_u32(0); 1])));
					v152 = lo::<1, 2>(v101);
					{ let i = words1(v149); stj_u32(v85, v152, |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
					v154 = add_r(a4, splat(12u32 as u32));
					v156 = add64(splat64(a1 as u64), cat_w(v154, R([vdupq_n_u32(0); 1])));
					v157 = i0eb27b96d962a0d8(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v85, a0, v93);
					{ let i = words1(v154); stj_u32(v85, v157, |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
					v159 = add_r(a4, splat(16u32 as u32));
					{ let i = words1(v159); stj_u32(v85, v130, |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
					v163 = add_r(a4, splat(20u32 as u32));
					v165 = add64(splat64(a1 as u64), cat_w(v163, R([vdupq_n_u32(0); 1])));
					v166 = v102;
					v167 = bic_r(v85, v166);
					v168 = v136;
					v169 = bic_r(v167, v168);
					{ let i = words1(v163); stj_u32(v85, bsl_r(v167, bsl_r(v169, splat(1u32 as u32), splat(2u32 as u32)), splat(0u32 as u32)), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
					v173 = add_r(a4, splat(24u32 as u32));
					v175 = add64(splat64(a1 as u64), cat_w(v173, R([vdupq_n_u32(0); 1])));
					v176 = bic_r(v85, v168);
					{ let i = words1(v173); stj_u32(v85, add_r(v131, bsl_r(v176, splat(0u32 as u32), splat(1u32 as u32))), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
					v180 = add_r(a4, splat(28u32 as u32));
					v182 = add64(splat64(a1 as u64), cat_w(v180, R([vdupq_n_u32(0); 1])));
					{ let i = words1(v180); stj_u32(v85, splat(0u32 as u32), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
					v184 = add_r(a4, splat(32u32 as u32));
					{ let i = words1(v184); stj_u32(v85, v138, |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
					v188 = add_r(a4, splat(36u32 as u32));
					{ let i = words1(v188); stj_u32(v85, a2, |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
					v192 = add_r(a4, splat(40u32 as u32));
					{ let i = words1(v192); stj_u32(v85, a3, |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
					v196 = add_r(a4, splat(44u32 as u32));
					{ let i = words1(v196); stj_u32(v85, splat(0u32 as u32), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
					{ let i = words1(iota(0)); stj_u32(v85, splat(0u32 as u32), |j| (((cx.fp as u64).wrapping_add(12288)).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
					v201 = and_r(v85, v168);
					v202 = any(&v201);
					if v202 {
						v247 = add_r(a4, splat(48u32 as u32));
						{ let i = words1(v247); stj_u32(v201, splat(7u32 as u32), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
						v251 = add_r(a4, splat(52u32 as u32));
						{ let i = words1(v251); stj_u32(v201, v152, |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
						v255 = add_r(a4, splat(56u32 as u32));
						{ let i = words1(v255); stj_u32(v201, v138, |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
						v259 = add_r(a4, splat(60u32 as u32));
						{ let i = words1(v259); stj_u32(v201, splat(511u32 as u32), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
						v263 = add_r(a4, splat(64u32 as u32));
						{ let i = words1(v263); stj_u32(v201, splat(4294967295u32 as u32), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
						v267 = add_r(a4, splat(68u32 as u32));
						{ let i = words1(v267); stj_u32(v201, splat(4294967295u32 as u32), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
						v271 = add_r(a4, splat(72u32 as u32));
						{ let i = words1(v271); stj_u32(v201, splat(0u32 as u32), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
						(v284, v285, v286, v287, v288) = (v201, splat(0u32 as u32), splat(0u32 as u32), v84, splat(0u32 as u32));
						'l20: loop {
							'b28: {
								v289 = any(&v284);
								if v289 {
									v298 = clt_r(v285, v138);
									v299 = and_r(v284, v298);
									v300 = any(&v299);
									if v300 {
										'b38: {
											v304 = i208bf8519d20a0a5(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v299, a0, v93, v97, splat64(v137 as u64), splat64(v137 as u64), cat_w(v285, R([vdupq_n_u32(0); 1])));
											v306 = ceq_r(v304, splat(4294967295u32 as u32));
											v307 = and_r(v299, v306);
											v308 = bsl_r(v307, splat(8u32 as u32), v286);
											v309 = orr_r(v287, v307);
											v310 = bic_r(v299, v309);
											v311 = any(&v310);
											if v311 {
												'b44: {
													v314 = cat_w(v304, R([vdupq_n_u32(0); 1]));
													v315 = fla((cx.fp as u64).wrapping_add(13824), 8);
													v316 = i68cf4ba30936a211(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v310, splat64(a0 as u64), v93, v314, v315);
													v318 = add_r(splat(20u32 as u32), mul_r(splat(4u32 as u32), v285));
													v320 = add_r(a4, mul_r(splat(4u32 as u32), v318));
													v322 = add64(splat64(a1 as u64), cat_w(v320, R([vdupq_n_u32(0); 1])));
													{ let i = words1(v320); stj_u32(v310, splat(0u32 as u32), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
													v325 = ceq_r(v316, splat(1u32 as u32));
													v326 = and_r(v310, v325);
													v327 = bic_r(v310, v325);
													v328 = any(&v326);
													if v328 {
														v337 = ld64n((cx.fp as u64).wrapping_add(13824) as u64);
														v338 = id053be7395c81d06(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v326, a1, a4, v318, v337);
														v340 = cne_r(v338, splat(4294967295u32 as u32));
														v341 = and_r(v326, v340);
														v342 = bic_r(v326, v340);
														v343 = bsl_r(v341, splat(3u32 as u32), v316);
														v346 = add_r(a4, mul_r(splat(4u32 as u32), add_r(v338, splat(1u32 as u32))));
														v349 = ld_u32(base_on(&v341, 0u64.wrapping_add((a1 as u64))), ix_on(v341, v346), 1);
														v350 = bsl_r(v341, v349, splat(0u32 as u32));
														v351 = any(&v342);
														if v351 {
															v372 = bsl_r(v342, orr_r(splat(65024u32 as u32), R(core::array::from_fn(|r| vshlq_u32(v285.0[r], vdupq_n_s32((((16u32 as u32) % 32) as i32)))))), v350);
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
													v382 = bsl_r(v379, orr_r(v288, R(core::array::from_fn(|r| vshlq_u32(splat(1u32 as u32).0[r], vreinterpretq_s32_u32(vandq_u32(v285.0[r], vdupq_n_u32(31))))))), v288);
													{ let i = words1(v320); stj_u32(v367, v354, |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
													v386 = add_r(a4, mul_r(splat(4u32 as u32), add_r(v318, splat(1u32 as u32))));
													{ let i = words1(v386); stj_u32(v367, v355, |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
													v392 = add_r(a4, mul_r(splat(4u32 as u32), add_r(v318, splat(2u32 as u32))));
													v394 = add64(splat64(a1 as u64), cat_w(v392, R([vdupq_n_u32(0); 1])));
													v395 = ld64n((cx.fp as u64).wrapping_add(13824) as u64);
													{ let i = words1(v392); stj_u32(v367, (lo::<1, 2>(v395)), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
													v400 = add_r(a4, mul_r(splat(4u32 as u32), add_r(v318, splat(3u32 as u32))));
													v402 = add64(splat64(a1 as u64), cat_w(v400, R([vdupq_n_u32(0); 1])));
													v403 = ld64n((cx.fp as u64).wrapping_add(13824) as u64);
													{ let i = words1(v400); stj_u32(v367, (lo::<1, 2>(shr64(v403, (32u64 as u32) % 64))), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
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
											v411 = bsl_r(v334, add_r(v285, splat(1u32 as u32)), v285);
											(v284, v285, v286, v287, v288) = (v334, v411, v332, v331, v333);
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
							v294 = bic_r(v201, v291);
							v295 = any(&v294);
							if v295 {
								v414 = add_r(a4, splat(76u32 as u32));
								{ let i = words1(v414); stj_u32(v294, v292, |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
								v421 = bsl_r(v294, add_r(splat(12u32 as u32), add_r(splat(8u32 as u32), mul_r(splat(4u32 as u32), v138))), splat(12u32 as u32));
								{ let i = words1(iota(0)); stj_u32(v294, splat(1u32 as u32), |j| (((cx.fp as u64).wrapping_add(12288)).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
								v423 = bsl_r(v294, splat(if false { u32::MAX } else { 0 }), splat(if true { u32::MAX } else { 0 }));
								(v277, v278, v279, v280) = (v291, v421, v293, v423);
								break 'b21;
							} else {
								(v277, v278, v279, v280) = (v291, splat(12u32 as u32), v293, splat(if true { u32::MAX } else { 0 }));
								break 'b21;
							}
						}
					} else {
						(v277, v278, v279, v280) = (v84, splat(12u32 as u32), splat(0u32 as u32), splat(if true { u32::MAX } else { 0 }));
						break 'b21;
					}
				}
				v281 = bic_r(v85, v277);
				v282 = any(&v281);
				if v282 {
					(v428, v429, v430, v431, v432, v433, v434, v435, v436) = (v281, splat(0u32 as u32), splat64(0u64 as u64), v278, v277, v279, splat(v37 as u32), splat(v37 as u32), v280);
					'l29: loop {
						'b41: {
							v437 = any(&v428);
							if v437 {
								v446 = clt_r(v429, v131);
								v447 = and_r(v428, v446);
								v448 = any(&v447);
								if v448 {
									'b54: {
										v451 = ceq_r(v429, splat(0u32 as u32));
										v452 = cne_r(v132, splat(4294967295u32 as u32));
										v453 = and_r(v451, v452);
										v454 = v453;
										v455 = and_r(v447, v454);
										v456 = bic_r(v447, v454);
										v457 = bsl_r(v455, v130, splat(4294967295u32 as u32));
										v458 = any(&v456);
										if v458 {
											v463 = orr_r(orr_r(cgt_r(v429, splat(0u32 as u32)), v452), v136);
											(v491, v492, v493) = (v456, splat(0u32 as u32), v457);
											'l53: loop {
												'b64: {
													v494 = any(&v491);
													if v494 {
														v500 = clt_r(v492, v131);
														v504 = and_r(and_r(v500, ceq_r(v493, splat(4294967295u32 as u32))), v463);
														v505 = and_r(v491, v504);
														v506 = any(&v505);
														if v506 {
															'b74: {
																v512 = eq64(and_r(shrv64(v430, and_r(lo::<1, 2>(cat_w(v492, R([vdupq_n_u32(0); 1]))), splat(63))), splat64(1u64 as u64)), splat64(0u64 as u64));
																v513 = v512;
																v514 = and_r(v505, v513);
																v515 = any(&v514);
																if v515 {
																	v518 = ic9da46f07de99ffc(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v514, a0, v93, v97, v492);
																	v519 = ib7287f62f9f7c559(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v514, a0, a1, a4, v431, v93, v97, v518, v102, v136, v101);
																	v520 = bsl_r(v514, v519, v512);
																	v523 = v520;
																	break 'b74;
																} else {
																	v523 = v512;
																	break 'b74;
																}
															}
															v524 = v523;
															v525 = and_r(v505, v524);
															v526 = bsl_r(v525, v492, v493);
															v527 = bic_r(v505, v432);
															v528 = any(&v527);
															if v528 {
																v531 = bsl_r(v527, add_r(v492, splat(1u32 as u32)), v492);
																(v491, v492, v493) = (v527, v531, v526);
																continue 'l53;
															} else {
																v496 = v526;
																break 'b64;
															}
														} else {
															v496 = v493;
															break 'b64;
														}
													} else {
														v496 = v493;
														break 'b64;
													}
												}
												v497 = bic_r(v456, v432);
												v498 = cne_r(v496, splat(4294967295u32 as u32));
												(v534, v535, v536) = (v497, splat(0u32 as u32), v496);
												'l70: loop {
													'b85: {
														v537 = any(&v534);
														if v537 {
															v548 = clt_r(v535, v131);
															v551 = and_r(v548, ceq_r(v536, splat(4294967295u32 as u32)));
															v552 = and_r(v534, v551);
															v553 = any(&v552);
															if v553 {
																v560 = eq64(and_r(shrv64(v430, and_r(lo::<1, 2>(cat_w(v535, R([vdupq_n_u32(0); 1]))), splat(63))), splat64(1u64 as u64)), splat64(0u64 as u64));
																v561 = and_r(v552, v560);
																v562 = bsl_r(v561, v535, v536);
																v563 = bic_r(v552, v432);
																v564 = any(&v563);
																if v564 {
																	v568 = bsl_r(v563, add_r(v535, splat(1u32 as u32)), v535);
																	(v534, v535, v536) = (v563, v568, v562);
																	continue 'l70;
																} else {
																	v539 = v562;
																	break 'b85;
																}
															} else {
																v539 = v536;
																break 'b85;
															}
														} else {
															v539 = v536;
															break 'b85;
														}
													}
													v541 = and_r(cne_r(v539, splat(4294967295u32 as u32)), splat(if a7 { u32::MAX } else { 0 }));
													v544 = and_r(v541, ceq_r(v498, R([vdupq_n_u32(0); 1])));
													v545 = and_r(v497, v544);
													v546 = any(&v545);
													if v546 {
														v571 = ic9da46f07de99ffc(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v545, a0, v93, v97, v539);
														v572 = i1875e4bf43c75ef1(Cx { fp: cx.fp.wrapping_add(30208), ..cx }, v545, a0, splat(v60 as u32), v571);
														ib0b75e66f1d9b0b6(Cx { fp: cx.fp.wrapping_add(30208), ..cx }, v545, a0, v572);
														cpyb((cx.fp as u64).wrapping_add(26880), (cx.fp as u64).wrapping_add(38912), &v545, 80);
														v575 = ief128bacd117ba22(Cx { fp: cx.fp.wrapping_add(30208), ..cx }, v545, v89, v571, splat(4u32 as u32));
														v576 = ne64(v575, splat64(v105 as u64));
														v578 = and_r(v576, ne64(v575, splat64(v108 as u64)));
														v581 = and_r(v578, ne64(v575, splat64(v111 as u64)));
														v582 = and_r(v545, v581);
														v583 = any(&v582);
														if v583 {
															v586 = bsl_r(v582, splat(4294967295u32 as u32), v539);
															(v589, v590, v591) = (v582, splat(0u32 as u32), v586);
															'l113: loop {
																v592 = any(&v589);
																if v592 {
																	v594 = clt_r(v590, splat(64u32 as u32));
																	v597 = and_r(v594, ceq_r(v591, splat(4294967295u32 as u32)));
																	v598 = and_r(v589, v597);
																	v599 = any(&v598);
																	if v599 {
																		'b140: {
																			v602 = add_r(splat(a6 as u32), v590);
																			v605 = ld_u8((0u64.wrapping_add((a5 as u64))) as *const u8, ix_on(v598, v602), 1);
																			v606 = v605;
																			v607 = clt_r(v606, v131);
																			v608 = v607;
																			v609 = and_r(v598, v608);
																			v610 = bic_r(v598, v608);
																			v611 = any(&v609);
																			if v611 {
																				v614 = ic9da46f07de99ffc(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v609, a0, v93, v97, v606);
																				v615 = i1875e4bf43c75ef1(Cx { fp: cx.fp.wrapping_add(30208), ..cx }, v609, a0, splat(v60 as u32), v614);
																				ib0b75e66f1d9b0b6(Cx { fp: cx.fp.wrapping_add(30208), ..cx }, v609, a0, v615);
																				cpyb((cx.fp as u64).wrapping_add(26880), (cx.fp as u64).wrapping_add(38912), &v609, 80);
																				v618 = ief128bacd117ba22(Cx { fp: cx.fp.wrapping_add(30208), ..cx }, v609, v89, v614, splat(4u32 as u32));
																				v621 = v618;
																				break 'b140;
																			} else {
																				v621 = splat64(v39 as u64);
																				break 'b140;
																			}
																		}
																		v622 = bsl_w(v610, splat64(v105 as u64), v621);
																		v627 = and_r(v607, eq64(and_r(shrv64(v430, and_r(lo::<1, 2>(cat_w(v605, R([vdupq_n_u32(0); 1]))), splat(63))), splat64(1u64 as u64)), splat64(0u64 as u64)));
																		v629 = and_r(v627, ne64(v622, splat64(v105 as u64)));
																		v631 = and_r(v629, ne64(v622, splat64(v108 as u64)));
																		v634 = and_r(v631, ne64(v622, splat64(v111 as u64)));
																		v635 = and_r(v598, v634);
																		v636 = bsl_r(v635, v606, v591);
																		v637 = bic_r(v598, v432);
																		v638 = any(&v637);
																		if v638 {
																			v641 = bsl_r(v637, add_r(v590, splat(1u32 as u32)), v590);
																			(v589, v590, v591) = (v637, v641, v636);
																			continue 'l113;
																		} else {
																			v466 = v636;
																			break 'b54;
																		}
																	} else {
																		v466 = v591;
																		break 'b54;
																	}
																} else {
																	v466 = v591;
																	break 'b54;
																}
															}
														} else {
															v466 = v539;
															break 'b54;
														}
													} else {
														v466 = v539;
														break 'b54;
													}
												}
											}
										} else {
											v466 = v457;
											break 'b54;
										}
									}
									'b65: {
										v470 = bsl_w(v447, orr_r(v430, shlv64(splat64(1u64 as u64), and_r(lo::<1, 2>(cat_w(v466, R([vdupq_n_u32(0); 1]))), splat(63)))), v430);
										v471 = ic9da46f07de99ffc(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v447, a0, v93, v97, v466);
										v472 = fla((cx.fp as u64).wrapping_add(13824), 8);
										v473 = ibd57bf154af6778e(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v447, a0, v471);
										{ let i = words1(iota(0)); stj_u64(v447, v473, |j| (((cx.fp as u64).wrapping_add(13824)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
										v475 = i5c15224620eab1ec(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v447, a0, v471);
										v476 = i1875e4bf43c75ef1(Cx { fp: cx.fp.wrapping_add(30208), ..cx }, v447, a0, splat(v60 as u32), v471);
										ib0b75e66f1d9b0b6(Cx { fp: cx.fp.wrapping_add(30208), ..cx }, v447, a0, v476);
										cpyb((cx.fp as u64).wrapping_add(26880), (cx.fp as u64).wrapping_add(38912), &v447, 80);
										v479 = ief128bacd117ba22(Cx { fp: cx.fp.wrapping_add(30208), ..cx }, v447, v89, v471, splat(4u32 as u32));
										v480 = i1875e4bf43c75ef1(Cx { fp: cx.fp.wrapping_add(30208), ..cx }, v447, a0, splat(v60 as u32), v471);
										ib0b75e66f1d9b0b6(Cx { fp: cx.fp.wrapping_add(30208), ..cx }, v447, a0, v480);
										cpyb((cx.fp as u64).wrapping_add(26880), (cx.fp as u64).wrapping_add(38912), &v447, 80);
										v483 = ief128bacd117ba22(Cx { fp: cx.fp.wrapping_add(30208), ..cx }, v447, v89, v471, splat(5u32 as u32));
										v484 = ld64n((cx.fp as u64).wrapping_add(13824) as u64);
										v485 = i417a91364125da99(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v447, a0, v93, v97, v484, v475);
										v487 = eq64(v479, splat64(v111 as u64));
										v488 = and_r(v447, v487);
										v489 = any(&v488);
										if v489 {
											v644 = fla((cx.fp as u64).wrapping_add(15104), 4);
											{ let i = words1(iota(0)); stj_u32(v488, v431, |j| (((cx.fp as u64).wrapping_add(15104)).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
											v646 = i01d91687fcfee677(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v488, splat64(a0 as u64), splat64(a1 as u64), a4, v431, v93, v97, v471, v112, v644);
											v648 = cne_r(v646, splat(0u32 as u32));
											v649 = and_r(v488, v648);
											v650 = bsl_r(v649, v646, v433);
											v651 = orr_r(v432, v649);
											v652 = bic_r(v488, v651);
											v653 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64).wrapping_add(15104)) as *const u32).add(8 * r))));
											v654 = bsl_r(v652, v653, v431);
											(v657, v658, v659, v660) = (v652, v651, v654, v650);
											break 'b65;
										} else {
											(v657, v658, v659, v660) = (v34, v432, v431, v433);
											break 'b65;
										}
									}
									'b78: {
										v661 = bic_r(v447, v657);
										v662 = bic_r(v661, v658);
										v663 = any(&v662);
										if v663 {
											v665 = ceq_r(v132, splat(4294967295u32 as u32));
											v666 = eq64(v479, splat64(v105 as u64));
											v668 = orr_r(v665, v666);
											v669 = bic_r(v662, v668);
											v670 = bic_r(v669, v454);
											v672 = clt_r(v466, v130);
											v673 = bic_r(v670, v672);
											v676 = bsl_r(v669, bsl_r(v670, bsl_r(v673, splat(3u32 as u32), splat(4u32 as u32)), splat(2u32 as u32)), splat(0u32 as u32));
											(v688, v689, v690, v691, v692, v693, v694) = (v662, splat(0u32 as u32), v660, v658, splat(if false { u32::MAX } else { 0 }), splat(if false { u32::MAX } else { 0 }), v434);
											'l77: loop {
												'b99: {
													v695 = any(&v688);
													if v695 {
														v706 = clt_r(v689, v485);
														v707 = and_r(v688, v706);
														v708 = any(&v707);
														if v708 {
															'b116: {
																v711 = ld64n((cx.fp as u64).wrapping_add(13824) as u64);
																v713 = i208bf8519d20a0a5(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v707, a0, v93, v97, v711, v475, cat_w(v689, R([vdupq_n_u32(0); 1])));
																v715 = ceq_r(v713, splat(4294967295u32 as u32));
																v716 = and_r(v707, v715);
																v717 = bsl_r(v716, splat(8u32 as u32), v690);
																v718 = orr_r(v691, v716);
																v719 = bic_r(v707, v718);
																v720 = any(&v719);
																if v720 {
																	v723 = cat_w(v713, R([vdupq_n_u32(0); 1]));
																	v724 = fla((cx.fp as u64).wrapping_add(16640), 8);
																	v725 = i68cf4ba30936a211(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v719, splat64(a0 as u64), v93, v723, v724);
																	v727 = ceq_r(v725, splat(0u32 as u32));
																	v728 = and_r(v719, v727);
																	v729 = bsl_r(v728, splat(8u32 as u32), v717);
																	v730 = orr_r(v718, v728);
																	v731 = bic_r(v719, v730);
																	v732 = any(&v731);
																	if v732 {
																		'b133: {
																			v742 = ceq_r(v725, splat(1u32 as u32));
																			v743 = v742;
																			v744 = and_r(v731, v743);
																			v745 = any(&v744);
																			if v745 {
																				v748 = ld64n((cx.fp as u64).wrapping_add(16640) as u64);
																				v749 = id053be7395c81d06(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v744, a1, a4, v659, v748);
																				v751 = bsl_r(v744, ceq_r(v749, splat(4294967295u32 as u32)), v742);
																				v754 = v751;
																				break 'b133;
																			} else {
																				v754 = v742;
																				break 'b133;
																			}
																		}
																		v755 = v754;
																		v756 = and_r(v731, v755);
																		v757 = bsl_r(v756, splat(if true { u32::MAX } else { 0 }), v692);
																		v759 = ceq_r(v725, splat(6u32 as u32));
																		v760 = and_r(v731, v759);
																		v761 = bsl_r(v760, splat(if true { u32::MAX } else { 0 }), v693);
																		(v735, v736, v737, v738) = (v730, v729, v757, v761);
																		break 'b116;
																	} else {
																		(v735, v736, v737, v738) = (v730, v729, v692, v693);
																		break 'b116;
																	}
																} else {
																	(v735, v736, v737, v738) = (v718, v717, v692, v693);
																	break 'b116;
																}
															}
															v739 = bic_r(v707, v735);
															v740 = any(&v739);
															if v740 {
																v764 = bsl_r(v739, add_r(v689, splat(1u32 as u32)), v689);
																(v688, v689, v690, v691, v692, v693, v694) = (v739, v764, v736, v735, v737, v738, v713);
																continue 'l77;
															} else {
																(v697, v698, v699, v700, v701) = (v735, v736, v737, v738, v713);
																break 'b99;
															}
														} else {
															(v697, v698, v699, v700, v701) = (v691, v690, v692, v693, v694);
															break 'b99;
														}
													} else {
														(v697, v698, v699, v700, v701) = (v691, v690, v692, v693, v694);
														break 'b99;
													}
												}
												v702 = bic_r(v662, v697);
												v703 = any(&v702);
												if v703 {
													'b128: {
														v767 = v666;
														v768 = bic_r(v702, v767);
														v769 = any(&v768);
														if v769 {
															v772 = idd26548d97743222(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v768, a1, v483, v485);
															v773 = bsl_r(v768, v772, splat(4294967295u32 as u32));
															v776 = v773;
															break 'b128;
														} else {
															v776 = splat(4294967295u32 as u32);
															break 'b128;
														}
													}
													'b139: {
														v777 = and_r(v702, v767);
														v778 = any(&v777);
														if v778 {
															(v787, v788, v789) = (v777, splat(0u32 as u32), splat(4294967295u32 as u32));
															'l138: loop {
																'b149: {
																	v790 = any(&v787);
																	if v790 {
																		v811 = clt_r(v788, splat(6u32 as u32));
																		v814 = and_r(v811, ceq_r(v789, splat(4294967295u32 as u32)));
																		v815 = and_r(v787, v814);
																		v816 = any(&v815);
																		if v816 {
																			'b159: {
																				v821 = add_r(splat(320u32 as u32), mul_r(splat(4u32 as u32), add_r(splat(7u32 as u32), v788)));
																				v823 = add64(splat64(a1 as u64), cat_w(v821, R([vdupq_n_u32(0); 1])));
																				v824 = ld_u32((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v815, v821), 1);
																				v826 = ne64(cat_w(v824, R([vdupq_n_u32(0); 1])), splat64((0i64 as i64) as u64));
																				v827 = v826;
																				v828 = and_r(v815, v827);
																				v829 = any(&v828);
																				if v829 {
																					v832 = ld_u32((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v828, v821), 1);
																					v835 = bsl_r(v828, eq64(cat_w(v832, R([vdupq_n_u32(0); 1])), v483), v826);
																					v838 = v835;
																					break 'b159;
																				} else {
																					v838 = v826;
																					break 'b159;
																				}
																			}
																			v839 = v838;
																			v840 = and_r(v815, v839);
																			v841 = bsl_r(v840, v788, v789);
																			v842 = bic_r(v815, v697);
																			v843 = any(&v842);
																			if v843 {
																				v846 = bsl_r(v842, add_r(v788, splat(1u32 as u32)), v788);
																				(v787, v788, v789) = (v842, v846, v841);
																				continue 'l138;
																			} else {
																				v792 = v841;
																				break 'b149;
																			}
																		} else {
																			v792 = v789;
																			break 'b149;
																		}
																	} else {
																		v792 = v789;
																		break 'b149;
																	}
																}
																v793 = bic_r(v777, v697);
																v795 = ceq_r(v792, splat(4294967295u32 as u32));
																v796 = and_r(v793, v795);
																v797 = bsl_r(v796, splat(7u32 as u32), v698);
																v798 = orr_r(v697, v796);
																v799 = bic_r(v793, v657);
																v800 = bic_r(v799, v798);
																v802 = orr_r(v699, v700);
																v803 = and_r(v800, v802);
																v804 = bsl_r(v803, splat(5u32 as u32), v797);
																v805 = orr_r(v798, v803);
																v806 = bic_r(v800, v657);
																v807 = bic_r(v806, v805);
																v808 = bsl_r(v807, splat(5u32 as u32), v701);
																v809 = bsl_r(v807, v792, v435);
																(v782, v783, v784, v785) = (v804, v805, v808, v809);
																break 'b139;
															}
														} else {
															(v782, v783, v784, v785) = (v698, v697, v701, v435);
															break 'b139;
														}
													}
													'b152: {
														if v769 {
															v850 = eq64(v479, splat64(v108 as u64));
															v851 = and_r(v768, v850);
															v852 = bic_r(v768, v850);
															v855 = and_r(ceq_r(v453, R([vdupq_n_u32(0); 1])), v699);
															v856 = and_r(v851, v855);
															v857 = bsl_r(v856, splat(4u32 as u32), v782);
															v858 = orr_r(v783, v856);
															v859 = bic_r(v851, v657);
															v860 = bic_r(v859, v858);
															v861 = bic_r(v860, v454);
															v863 = bsl_r(v860, bsl_r(v861, splat(4u32 as u32), splat(1u32 as u32)), v784);
															v865 = ceq_r(v776, splat(4294967295u32 as u32));
															v866 = bic_r(v860, v865);
															v868 = bsl_r(v860, bsl_r(v866, v776, splat(255u32 as u32)), v785);
															v869 = bsl_r(v860, splat(1u32 as u32), splat(0u32 as u32));
															v870 = any(&v852);
															if v870 {
																'b162: {
																	v882 = and_r(v700, v133);
																	v885 = orr_r(v699, and_r(v882, ceq_r(v136, R([vdupq_n_u32(0); 1]))));
																	v886 = v885;
																	v887 = bic_r(v852, v886);
																	v888 = any(&v887);
																	if v888 {
																		'b169: {
																			v891 = v133;
																			v892 = and_r(v887, v891);
																			v893 = any(&v892);
																			if v893 {
																				'b173: {
																					v910 = eq64(v483, v101);
																					v911 = v910;
																					v912 = bic_r(v892, v911);
																					v913 = any(&v912);
																					if v913 {
																						v919 = i7406abfa00f47cf1(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v912, a0, v483);
																						v920 = bsl_r(v912, v919, v910);
																						v923 = v920;
																						break 'b173;
																					} else {
																						v923 = v910;
																						break 'b173;
																					}
																				}
																				v924 = bsl_r(v892, v923, v133);
																				v916 = v924;
																				break 'b169;
																			} else {
																				v916 = v133;
																				break 'b169;
																			}
																		}
																		v917 = bsl_r(v887, v916, v885);
																		v896 = v917;
																		break 'b162;
																	} else {
																		v896 = v885;
																		break 'b162;
																	}
																}
																v899 = orr_r(v453, and_r(v896, v436));
																v900 = bic_r(v852, v899);
																v901 = v896;
																v902 = bic_r(v900, v901);
																v905 = bsl_r(v852, bsl_r(v900, bsl_r(v902, splat(3u32 as u32), splat(2u32 as u32)), splat(1u32 as u32)), v863);
																v906 = bic_r(v852, v865);
																v908 = bsl_r(v852, bsl_r(v906, v776, splat(255u32 as u32)), v868);
																(v873, v874, v875, v876, v877) = (v858, v905, v908, v869, v857);
																break 'b152;
															} else {
																(v873, v874, v875, v876, v877) = (v858, v863, v868, v869, v857);
																break 'b152;
															}
														} else {
															(v873, v874, v875, v876, v877) = (v783, v784, v785, splat(0u32 as u32), v782);
															break 'b152;
														}
													}
													v878 = bic_r(v702, v657);
													v879 = bic_r(v878, v873);
													v880 = any(&v879);
													if v880 {
														'b172: {
															v926 = ceq_r(v874, splat(1u32 as u32));
															v929 = orr_r(v926, ceq_r(v874, splat(2u32 as u32)));
															v930 = and_r(v879, v929);
															v931 = any(&v930);
															if v931 {
																'b174: {
																	v935 = ceq_r(v776, splat(4294967295u32 as u32));
																	v936 = bic_r(v930, v935);
																	v937 = any(&v936);
																	if v937 {
																		v993 = ceq_r(v776, splat(2u32 as u32));
																		v994 = bic_r(v936, v993);
																		v996 = ceq_r(v776, splat(3u32 as u32));
																		v997 = bic_r(v994, v996);
																		v999 = ceq_r(v776, splat(6u32 as u32));
																		v1000 = bic_r(v997, v999);
																		v1004 = bsl_r(v936, bsl_r(v994, bsl_r(v997, bsl_r(v1000, splat(1u32 as u32), splat(4294967295u32 as u32)), splat(2u32 as u32)), splat(3u32 as u32)), splat(4294967295u32 as u32));
																		v1007 = v1004;
																		break 'b174;
																	} else {
																		v1007 = splat(4294967295u32 as u32);
																		break 'b174;
																	}
																}
																'b182: {
																	v1009 = cne_r(v1007, splat(4294967295u32 as u32));
																	v1010 = and_r(v930, v1009);
																	v1011 = any(&v1010);
																	if v1011 {
																		'b186: {
																			v1013 = ld64n((cx.fp as u64).wrapping_add(13824) as u64);
																			v1015 = i208bf8519d20a0a5(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v1010, a0, v93, v97, v1013, v475, cat_w(v1007, R([vdupq_n_u32(0); 1])));
																			v1016 = cne_r(v1015, splat(4294967295u32 as u32));
																			v1017 = v1016;
																			v1018 = and_r(v1010, v1017);
																			v1019 = any(&v1018);
																			if v1019 {
																				v1029 = cat_w(v1015, R([vdupq_n_u32(0); 1]));
																				v1030 = fla((cx.fp as u64).wrapping_add(18432), 8);
																				v1031 = i68cf4ba30936a211(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v1018, splat64(a0 as u64), v93, v1029, v1030);
																				v1033 = bsl_r(v1018, ceq_r(v1031, splat(1u32 as u32)), v1016);
																				v1036 = v1033;
																				break 'b186;
																			} else {
																				v1036 = v1016;
																				break 'b186;
																			}
																		}
																		v1037 = v1036;
																		v1038 = and_r(v1010, v1037);
																		v1039 = any(&v1038);
																		if v1039 {
																			v1041 = fla((cx.fp as u64).wrapping_add(18432), 8);
																			v1042 = ld64n((cx.fp as u64).wrapping_add(18432) as u64);
																			v1043 = id053be7395c81d06(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v1038, a1, a4, v659, v1042);
																			v1045 = cne_r(v1043, splat(4294967295u32 as u32));
																			v1046 = and_r(v1038, v1045);
																			v1047 = any(&v1046);
																			if v1047 {
																				'b207: {
																					v1052 = add_r(a4, mul_r(splat(4u32 as u32), add_r(v1043, splat(1u32 as u32))));
																					v1055 = ld_u32((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v1046, v1052), 1);
																					v1057 = and_r(R(core::array::from_fn(|r| vshlq_u32(v1055.0[r], vdupq_n_s32(-(((8u32 as u32) % 32) as i32))))), splat(255u32 as u32));
																					v1058 = clt_r(v1057, splat(6u32 as u32));
																					v1059 = v1058;
																					v1060 = and_r(v1046, v1059);
																					v1061 = any(&v1060);
																					if v1061 {
																						v1065 = and_r(R(core::array::from_fn(|r| vshlq_u32(v1055.0[r], vdupq_n_s32(-(((16u32 as u32) % 32) as i32))))), splat(255u32 as u32));
																						v1067 = ceq_r(v1057, splat(2u32 as u32));
																						v1068 = bic_r(v1060, v1067);
																						v1070 = ceq_r(v1057, splat(3u32 as u32));
																						v1071 = bic_r(v1068, v1070);
																						v1073 = ceq_r(v1057, splat(6u32 as u32));
																						v1074 = bic_r(v1071, v1073);
																						v1079 = bsl_r(v1060, ceq_r(v1065, bsl_r(v1068, bsl_r(v1071, bsl_r(v1074, splat(1u32 as u32), splat(4294967295u32 as u32)), splat(2u32 as u32)), splat(3u32 as u32))), v1058);
																						v1082 = v1079;
																						break 'b207;
																					} else {
																						v1082 = v1058;
																						break 'b207;
																					}
																				}
																				v1083 = v1082;
																				v1084 = and_r(v1046, v1083);
																				v1085 = bsl_r(v1084, v1055, splat(4294967295u32 as u32));
																				v1022 = v1085;
																				break 'b182;
																			} else {
																				v1022 = splat(4294967295u32 as u32);
																				break 'b182;
																			}
																		} else {
																			v1022 = splat(4294967295u32 as u32);
																			break 'b182;
																		}
																	} else {
																		v1022 = splat(4294967295u32 as u32);
																		break 'b182;
																	}
																}
																'b193: {
																	v1024 = cne_r(v1022, splat(4294967295u32 as u32));
																	v1025 = and_r(v930, v1024);
																	v1026 = bic_r(v930, v1024);
																	v1027 = any(&v1025);
																	if v1027 {
																		v1088 = bsl_r(v1025, and_r(v1022, splat(255u32 as u32)), splat(255u32 as u32));
																		v1091 = v1088;
																		break 'b193;
																	} else {
																		v1091 = splat(255u32 as u32);
																		break 'b193;
																	}
																}
																v1096 = orr_r(ceq_r(and_r(v102, ceq_r(v776, splat(6u32 as u32))), R([vdupq_n_u32(0); 1])), v453);
																v1097 = and_r(v1026, v1096);
																v1098 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64).wrapping_add(12288)) as *const u32).add(8 * r))));
																v1099 = bsl_r(v1097, v1098, splat(4294967295u32 as u32));
																v1100 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64).wrapping_add(12288)) as *const u32).add(8 * r))));
																v1101 = bsl_r(v1097, v1100, v1091);
																v1102 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64).wrapping_add(12288)) as *const u32).add(8 * r))));
																{ let i = words1(iota(0)); stj_u32(v1097, add_r(v1102, splat(1u32 as u32)), |j| (((cx.fp as u64).wrapping_add(12288)).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
																(v940, v941) = (v1099, v1101);
																break 'b172;
															} else {
																(v940, v941) = (splat(4294967295u32 as u32), splat(255u32 as u32));
																break 'b172;
															}
														}
														v943 = add_r(a4, mul_r(splat(4u32 as u32), v659));
														{ let i = words1(v943); stj_u32(v879, v874, |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
														v949 = add_r(a4, mul_r(splat(4u32 as u32), add_r(v659, splat(1u32 as u32))));
														v951 = add64(splat64(a1 as u64), cat_w(v949, R([vdupq_n_u32(0); 1])));
														{ let i = words1(v949); stj_u32(v879, (lo::<1, 2>(v483)), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
														v956 = add_r(a4, mul_r(splat(4u32 as u32), add_r(v659, splat(2u32 as u32))));
														{ let i = words1(v956); stj_u32(v879, v485, |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
														v962 = add_r(a4, mul_r(splat(4u32 as u32), add_r(v659, splat(3u32 as u32))));
														v964 = add64(splat64(a1 as u64), cat_w(v962, R([vdupq_n_u32(0); 1])));
														v966 = orr_r(v875, R(core::array::from_fn(|r| vshlq_u32(v676.0[r], vdupq_n_s32((((8u32 as u32) % 32) as i32))))));
														{ let i = words1(v962); stj_u32(v879, orr_r(v966, R(core::array::from_fn(|r| vshlq_u32(v876.0[r], vdupq_n_s32((((16u32 as u32) % 32) as i32)))))), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
														v972 = add_r(a4, mul_r(splat(4u32 as u32), add_r(v659, splat(4u32 as u32))));
														v974 = add64(splat64(a1 as u64), cat_w(v972, R([vdupq_n_u32(0); 1])));
														v975 = ld64n((cx.fp as u64).wrapping_add(13824) as u64);
														{ let i = words1(v972); stj_u32(v879, (lo::<1, 2>(v975)), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
														v980 = add_r(a4, mul_r(splat(4u32 as u32), add_r(v659, splat(5u32 as u32))));
														v982 = add64(splat64(a1 as u64), cat_w(v980, R([vdupq_n_u32(0); 1])));
														{ let i = words1(v980); stj_u32(v879, (lo::<1, 2>(v475)), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
														v987 = add_r(a4, mul_r(splat(4u32 as u32), add_r(v659, splat(6u32 as u32))));
														{ let i = words1(v987); stj_u32(v879, v940, |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
														(v1106, v1107, v1108) = (v879, splat(0u32 as u32), splat(0u32 as u32));
														'l175: loop {
															'b185: {
																v1109 = any(&v1106);
																if v1109 {
																	v1128 = clt_r(v1107, v485);
																	v1129 = and_r(v1106, v1128);
																	v1130 = any(&v1129);
																	if v1130 {
																		'b196: {
																			v1133 = ld64n((cx.fp as u64).wrapping_add(13824) as u64);
																			v1135 = i208bf8519d20a0a5(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v1129, a0, v93, v97, v1133, v475, cat_w(v1107, R([vdupq_n_u32(0); 1])));
																			v1136 = cat_w(v1135, R([vdupq_n_u32(0); 1]));
																			v1137 = fla((cx.fp as u64).wrapping_add(18432), 8);
																			v1138 = i68cf4ba30936a211(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v1129, splat64(a0 as u64), v93, v1136, v1137);
																			v1139 = add_r(v659, splat(8u32 as u32));
																			v1141 = add_r(v1139, mul_r(splat(4u32 as u32), v1107));
																			v1143 = add_r(a4, mul_r(splat(4u32 as u32), v1141));
																			v1145 = add64(splat64(a1 as u64), cat_w(v1143, R([vdupq_n_u32(0); 1])));
																			{ let i = words1(v1143); stj_u32(v1129, splat(0u32 as u32), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																			v1148 = ceq_r(v1138, splat(1u32 as u32));
																			v1149 = and_r(v1129, v1148);
																			v1150 = any(&v1149);
																			if v1150 {
																				v1153 = ld64n((cx.fp as u64).wrapping_add(18432) as u64);
																				v1154 = id053be7395c81d06(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v1149, a1, a4, v1141, v1153);
																				v1155 = cne_r(v1154, splat(4294967295u32 as u32));
																				v1158 = and_r(v1155, cge_r(v1154, v659));
																				v1159 = and_r(v1149, v1158);
																				v1160 = bic_r(v1149, v1158);
																				v1161 = bsl_r(v1159, splat(3u32 as u32), v1138);
																				v1164 = add_r(a4, mul_r(splat(4u32 as u32), add_r(v1154, splat(1u32 as u32))));
																				v1166 = add64(splat64(a1 as u64), cat_w(v1164, R([vdupq_n_u32(0); 1])));
																				v1167 = ld_u32(base_on(&v1159, 0u64.wrapping_add((a1 as u64))), ix_on(v1159, v1164), 1);
																				v1168 = bsl_r(v1159, v1167, splat(0u32 as u32));
																				v1169 = any(&v1160);
																				if v1169 {
																					v1212 = v1155;
																					v1213 = and_r(v1160, v1212);
																					v1214 = bic_r(v1160, v1212);
																					v1215 = bsl_r(v1213, splat(2u32 as u32), v1161);
																					v1216 = ld_u32(base_on(&v1213, 0u64.wrapping_add((a1 as u64))), ix_on(v1213, v1164), 1);
																					v1217 = bsl_r(v1213, v1216, v1168);
																					v1218 = any(&v1214);
																					if v1218 {
																						'b208: {
																							v1222 = and_r(v102, cne_r(v776, splat(4294967295u32 as u32)));
																							v1225 = and_r(v1222, ceq_r(v1107, splat(0u32 as u32)));
																							v1226 = and_r(v1214, v1225);
																							v1227 = bic_r(v1214, v1225);
																							v1228 = any(&v1226);
																							if v1228 {
																								v1231 = bsl_r(v1226, splat(65535u32 as u32), v1217);
																								v1234 = v1231;
																								break 'b208;
																							} else {
																								v1234 = v1217;
																								break 'b208;
																							}
																						}
																						v1235 = any(&v1227);
																						if v1235 {
																							v1238 = ceq_r(v776, splat(4294967295u32 as u32));
																							v1239 = bic_r(v1227, v1238);
																							v1242 = orr_r(v941, R(core::array::from_fn(|r| vshlq_u32(bsl_r(v1239, v776, splat(254u32 as u32)).0[r], vdupq_n_s32((((8u32 as u32) % 32) as i32))))));
																							v1245 = bsl_r(v1227, orr_r(v1242, R(core::array::from_fn(|r| vshlq_u32(v1107.0[r], vdupq_n_s32((((16u32 as u32) % 32) as i32)))))), v1234);
																							(v1172, v1173) = (v1215, v1245);
																							break 'b196;
																						} else {
																							(v1172, v1173) = (v1215, v1234);
																							break 'b196;
																						}
																					} else {
																						(v1172, v1173) = (v1215, v1217);
																						break 'b196;
																					}
																				} else {
																					(v1172, v1173) = (v1161, v1168);
																					break 'b196;
																				}
																			} else {
																				(v1172, v1173) = (v1138, splat(0u32 as u32));
																				break 'b196;
																			}
																		}
																		v1174 = ceq_r(v1172, splat(2u32 as u32));
																		v1176 = orr_r(v1174, ceq_r(v1172, splat(4u32 as u32)));
																		v1179 = orr_r(v1176, ceq_r(v1172, splat(5u32 as u32)));
																		v1180 = and_r(v1129, v1179);
																		v1183 = bsl_r(v1180, orr_r(v1108, R(core::array::from_fn(|r| vshlq_u32(splat(1u32 as u32).0[r], vreinterpretq_s32_u32(vandq_u32(v1107.0[r], vdupq_n_u32(31))))))), v1108);
																		{ let i = words1(v1143); stj_u32(v1129, v1172, |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																		v1187 = add_r(a4, mul_r(splat(4u32 as u32), add_r(v1141, splat(1u32 as u32))));
																		{ let i = words1(v1187); stj_u32(v1129, v1173, |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																		v1193 = add_r(a4, mul_r(splat(4u32 as u32), add_r(v1141, splat(2u32 as u32))));
																		v1195 = add64(splat64(a1 as u64), cat_w(v1193, R([vdupq_n_u32(0); 1])));
																		v1196 = ld64n((cx.fp as u64).wrapping_add(18432) as u64);
																		{ let i = words1(v1193); stj_u32(v1129, (lo::<1, 2>(v1196)), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																		v1201 = add_r(a4, mul_r(splat(4u32 as u32), add_r(v1141, splat(3u32 as u32))));
																		v1203 = add64(splat64(a1 as u64), cat_w(v1201, R([vdupq_n_u32(0); 1])));
																		v1204 = ld64n((cx.fp as u64).wrapping_add(18432) as u64);
																		{ let i = words1(v1201); stj_u32(v1129, (lo::<1, 2>(shr64(v1204, (32u64 as u32) % 64))), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																		v1209 = bic_r(v1129, v873);
																		v1210 = any(&v1209);
																		if v1210 {
																			v1249 = bsl_r(v1209, add_r(v1107, splat(1u32 as u32)), v1107);
																			(v1106, v1107, v1108) = (v1209, v1249, v1183);
																			continue 'l175;
																		} else {
																			v1111 = v1183;
																			break 'b185;
																		}
																	} else {
																		v1111 = v1108;
																		break 'b185;
																	}
																} else {
																	v1111 = v1108;
																	break 'b185;
																}
															}
															v1114 = add_r(a4, mul_r(splat(4u32 as u32), add_r(v659, splat(7u32 as u32))));
															{ let i = words1(v1114); stj_u32(v879, v1111, |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
															v1121 = bsl_r(v879, add_r(v659, add_r(splat(8u32 as u32), mul_r(splat(4u32 as u32), v485))), v659);
															v1123 = ne64(v479, splat64(v105 as u64));
															v1124 = and_r(v879, v1123);
															v1125 = bsl_r(v1124, splat(if false { u32::MAX } else { 0 }), v436);
															(v679, v680, v681, v682, v683, v684) = (v873, v1121, v877, v874, v875, v1125);
															break 'b78;
														}
													} else {
														(v679, v680, v681, v682, v683, v684) = (v873, v659, v877, v874, v875, v436);
														break 'b78;
													}
												} else {
													(v679, v680, v681, v682, v683, v684) = (v697, v659, v698, v701, v435, v436);
													break 'b78;
												}
											}
										} else {
											(v679, v680, v681, v682, v683, v684) = (v658, v659, v660, v434, v435, v436);
											break 'b78;
										}
									}
									v685 = bic_r(v447, v679);
									v686 = any(&v685);
									if v686 {
										v1253 = bsl_r(v685, add_r(v429, splat(1u32 as u32)), v429);
										(v428, v429, v430, v431, v432, v433, v434, v435, v436) = (v685, v1253, v470, v680, v679, v681, v682, v683, v684);
										continue 'l29;
									} else {
										(v439, v440, v441) = (v679, v680, v681);
										break 'b41;
									}
								} else {
									(v439, v440, v441) = (v432, v431, v433);
									break 'b41;
								}
							} else {
								(v439, v440, v441) = (v432, v431, v433);
								break 'b41;
							}
						}
						v442 = bic_r(v281, v439);
						v443 = any(&v442);
						if v443 {
							'b61: {
								v1256 = and_r(v442, v168);
								v1257 = any(&v1256);
								if v1257 {
									v1261 = add_r(a4, mul_r(splat(4u32 as u32), v440));
									{ let i = words1(v1261); stj_u32(v1256, splat(8u32 as u32), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
									v1267 = add_r(a4, mul_r(splat(4u32 as u32), add_r(v440, splat(1u32 as u32))));
									{ let i = words1(v1267); stj_u32(v1256, v152, |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
									v1273 = add_r(a4, mul_r(splat(4u32 as u32), add_r(v440, splat(2u32 as u32))));
									{ let i = words1(v1273); stj_u32(v1256, splat(0u32 as u32), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
									v1279 = add_r(a4, mul_r(splat(4u32 as u32), add_r(v440, splat(3u32 as u32))));
									{ let i = words1(v1279); stj_u32(v1256, splat(255u32 as u32), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
									v1285 = add_r(a4, mul_r(splat(4u32 as u32), add_r(v440, splat(4u32 as u32))));
									{ let i = words1(v1285); stj_u32(v1256, splat(4294967295u32 as u32), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
									v1291 = add_r(a4, mul_r(splat(4u32 as u32), add_r(v440, splat(5u32 as u32))));
									{ let i = words1(v1291); stj_u32(v1256, splat(4294967295u32 as u32), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
									v1297 = add_r(a4, mul_r(splat(4u32 as u32), add_r(v440, splat(6u32 as u32))));
									{ let i = words1(v1297); stj_u32(v1256, splat(4294967295u32 as u32), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
									v1303 = add_r(a4, mul_r(splat(4u32 as u32), add_r(v440, splat(7u32 as u32))));
									{ let i = words1(v1303); stj_u32(v1256, splat(0u32 as u32), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
									v1307 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64).wrapping_add(12288)) as *const u32).add(8 * r))));
									{ let i = words1(v180); stj_u32(v1256, v1307, |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
									v1309 = bsl_r(v1256, splat(0u32 as u32), v441);
									v1310 = orr_r(v439, v1256);
									(v1313, v1314) = (v1310, v1309);
									break 'b61;
								} else {
									(v1313, v1314) = (v439, v441);
									break 'b61;
								}
							}
							v1315 = bic_r(v442, v1313);
							v1316 = any(&v1315);
							if v1316 {
								v1319 = add_r(a4, mul_r(splat(4u32 as u32), v440));
								{ let i = words1(v1319); stj_u32(v1315, splat(6u32 as u32), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
								v1325 = add_r(a4, mul_r(splat(4u32 as u32), add_r(v440, splat(1u32 as u32))));
								{ let i = words1(v1325); stj_u32(v1315, v152, |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
								v1331 = add_r(a4, mul_r(splat(4u32 as u32), add_r(v440, splat(2u32 as u32))));
								{ let i = words1(v1331); stj_u32(v1315, v138, |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
								v1337 = add_r(a4, mul_r(splat(4u32 as u32), add_r(v440, splat(3u32 as u32))));
								{ let i = words1(v1337); stj_u32(v1315, splat(255u32 as u32), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
								v1343 = add_r(a4, mul_r(splat(4u32 as u32), add_r(v440, splat(4u32 as u32))));
								{ let i = words1(v1343); stj_u32(v1315, splat(4294967295u32 as u32), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
								v1349 = add_r(a4, mul_r(splat(4u32 as u32), add_r(v440, splat(5u32 as u32))));
								{ let i = words1(v1349); stj_u32(v1315, splat(4294967295u32 as u32), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
								v1355 = add_r(a4, mul_r(splat(4u32 as u32), add_r(v440, splat(6u32 as u32))));
								{ let i = words1(v1355); stj_u32(v1315, splat(4294967295u32 as u32), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
								(v1361, v1362, v1363, v1364, v1365) = (v1315, splat(0u32 as u32), v1314, v1313, splat(0u32 as u32));
								'l73: loop {
									'b92: {
										v1366 = any(&v1361);
										if v1366 {
											v1375 = clt_r(v1362, v138);
											v1376 = and_r(v1361, v1375);
											v1377 = any(&v1376);
											if v1377 {
												'b112: {
													v1381 = i208bf8519d20a0a5(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v1376, a0, v93, v97, splat64(v137 as u64), splat64(v137 as u64), cat_w(v1362, R([vdupq_n_u32(0); 1])));
													v1383 = ceq_r(v1381, splat(4294967295u32 as u32));
													v1384 = and_r(v1376, v1383);
													v1385 = bsl_r(v1384, splat(8u32 as u32), v1363);
													v1386 = orr_r(v1364, v1384);
													v1387 = bic_r(v1376, v1386);
													v1388 = any(&v1387);
													if v1388 {
														'b119: {
															v1391 = cat_w(v1381, R([vdupq_n_u32(0); 1]));
															v1392 = fla((cx.fp as u64).wrapping_add(13824), 8);
															v1393 = i68cf4ba30936a211(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v1387, splat64(a0 as u64), v93, v1391, v1392);
															v1394 = add_r(v440, splat(8u32 as u32));
															v1396 = add_r(v1394, mul_r(splat(4u32 as u32), v1362));
															v1398 = ceq_r(v1393, splat(1u32 as u32));
															v1399 = and_r(v1387, v1398);
															v1400 = bic_r(v1387, v1398);
															v1401 = any(&v1399);
															if v1401 {
																v1410 = ld64n((cx.fp as u64).wrapping_add(13824) as u64);
																v1411 = id053be7395c81d06(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v1399, a1, a4, v440, v1410);
																v1413 = ceq_r(v1411, splat(4294967295u32 as u32));
																v1414 = and_r(v1399, v1413);
																v1415 = bsl_r(v1414, splat(6u32 as u32), v1385);
																v1416 = orr_r(v1386, v1414);
																v1417 = bic_r(v1399, v1416);
																v1418 = bsl_r(v1417, splat(2u32 as u32), v1393);
																v1421 = add_r(a4, mul_r(splat(4u32 as u32), add_r(v1411, splat(1u32 as u32))));
																v1424 = ld_u32(base_on(&v1417, 0u64.wrapping_add((a1 as u64))), ix_on(v1417, v1421), 1);
																v1425 = bsl_r(v1417, v1424, splat(0u32 as u32));
																(v1428, v1429, v1430, v1431) = (v1418, v1415, v1416, v1425);
																break 'b119;
															} else {
																(v1428, v1429, v1430, v1431) = (v1393, v1385, v1386, splat(0u32 as u32));
																break 'b119;
															}
														}
														v1433 = ceq_r(v1428, splat(6u32 as u32));
														v1434 = and_r(v1400, v1433);
														v1435 = bic_r(v1400, v1433);
														v1436 = bsl_r(v1434, splat(6u32 as u32), v1429);
														v1437 = orr_r(v1430, v1434);
														v1439 = ceq_r(v1428, splat(0u32 as u32));
														v1440 = and_r(v1435, v1439);
														v1441 = bsl_r(v1440, splat(8u32 as u32), v1436);
														v1442 = orr_r(v1437, v1440);
														v1443 = bic_r(v1387, v1442);
														v1444 = any(&v1443);
														if v1444 {
															v1448 = bsl_r(v1443, orr_r(v1365, R(core::array::from_fn(|r| vshlq_u32(splat(1u32 as u32).0[r], vreinterpretq_s32_u32(vandq_u32(v1362.0[r], vdupq_n_u32(31))))))), v1365);
															v1450 = add_r(a4, mul_r(splat(4u32 as u32), v1396));
															{ let i = words1(v1450); stj_u32(v1443, v1428, |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
															v1456 = add_r(a4, mul_r(splat(4u32 as u32), add_r(v1396, splat(1u32 as u32))));
															{ let i = words1(v1456); stj_u32(v1443, v1431, |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
															v1462 = add_r(a4, mul_r(splat(4u32 as u32), add_r(v1396, splat(2u32 as u32))));
															v1464 = add64(splat64(a1 as u64), cat_w(v1462, R([vdupq_n_u32(0); 1])));
															v1465 = ld64n((cx.fp as u64).wrapping_add(13824) as u64);
															{ let i = words1(v1462); stj_u32(v1443, (lo::<1, 2>(v1465)), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
															v1470 = add_r(a4, mul_r(splat(4u32 as u32), add_r(v1396, splat(3u32 as u32))));
															v1472 = add64(splat64(a1 as u64), cat_w(v1470, R([vdupq_n_u32(0); 1])));
															v1473 = ld64n((cx.fp as u64).wrapping_add(13824) as u64);
															{ let i = words1(v1470); stj_u32(v1443, (lo::<1, 2>(shr64(v1473, (32u64 as u32) % 64))), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
															(v1404, v1405, v1406) = (v1442, v1441, v1448);
															break 'b112;
														} else {
															(v1404, v1405, v1406) = (v1442, v1441, v1365);
															break 'b112;
														}
													} else {
														(v1404, v1405, v1406) = (v1386, v1385, v1365);
														break 'b112;
													}
												}
												v1407 = bic_r(v1376, v1404);
												v1408 = any(&v1407);
												if v1408 {
													v1481 = bsl_r(v1407, add_r(v1362, splat(1u32 as u32)), v1362);
													(v1361, v1362, v1363, v1364, v1365) = (v1407, v1481, v1405, v1404, v1406);
													continue 'l73;
												} else {
													(v1368, v1369, v1370) = (v1404, v1406, v1405);
													break 'b92;
												}
											} else {
												(v1368, v1369, v1370) = (v1364, v1365, v1363);
												break 'b92;
											}
										} else {
											(v1368, v1369, v1370) = (v1364, v1365, v1363);
											break 'b92;
										}
									}
									v1371 = bic_r(v1315, v1368);
									v1372 = any(&v1371);
									if v1372 {
										v1486 = add_r(a4, mul_r(splat(4u32 as u32), add_r(v440, splat(7u32 as u32))));
										{ let i = words1(v1486); stj_u32(v1371, v1369, |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
										v1490 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64).wrapping_add(12288)) as *const u32).add(8 * r))));
										{ let i = words1(v180); stj_u32(v1371, v1490, |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
										v1492 = bsl_r(v1371, splat(0u32 as u32), v1370);
										v117 = v1492;
										break 'b10;
									} else {
										v117 = v1370;
										break 'b10;
									}
								}
							} else {
								v117 = v1314;
								break 'b10;
							}
						} else {
							v117 = v441;
							break 'b10;
						}
					}
				} else {
					v117 = v279;
					break 'b10;
				}
			}
		} else {
			v117 = splat(0u32 as u32);
			break 'b10;
		}
	}
	return v117;
}

/// `rr_counted`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i91662018f09bf643(cx: Cx, k: R<1>, a0: R<2>, a1: R<1>) -> R<1> {
	let mut v0: R<1>;
	let mut v7: u64;
	let mut v9: R<1>;
	let mut v10: R<1>;
	let mut v11: bool;
	let mut v13: R<1>;
	let mut v16: R<1>;
	let mut v17: R<1>;
	let mut v18: R<1>;
	let mut v19: bool;
	let mut v21: R<1>;
	let mut v23: R<1>;
	let mut v25: R<1>;
	let mut v28: R<1>;
	'b5: {
		v0 = k;
		v7 = (l64(a0)[first(&v0) & 7] as u64);
		v9 = eq64(a0, splat64(v7 as u64));
		v10 = bic_r(v0, v9);
		v11 = any(&v10);
		if v11 {
			v13 = i0ddf5173f80c0e2f(Cx { fp: cx.fp.wrapping_add(2048), ..cx }, v0, a0, a1);
			v16 = ceq_r(cne_r(and_r(v13, splat(2147483648u32 as u32)), splat(0u32 as u32)), R([vdupq_n_u32(0); 1]));
			v17 = v16;
			v18 = and_r(v0, v17);
			v19 = any(&v18);
			if v19 {
				v25 = i0ddf5173f80c0e2f(Cx { fp: cx.fp.wrapping_add(2048), ..cx }, v18, a0, a1);
				v28 = bsl_r(v18, clt_r(and_r(v25, splat(65535u32 as u32)), splat(51u32 as u32)), v16);
				v23 = v28;
				break 'b5;
			} else {
				v23 = v16;
				break 'b5;
			}
		} else {
			v21 = ic756881228b446f3(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v0, v7, a1);
			v23 = v21;
			break 'b5;
		}
	}
	return v23;
}

/// `wv_pcol`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i919876b21e2a69f7(cx: Cx, k: R<1>, a0: u64, a1: u32) -> u32 {
	let mut v0: R<1>;
	let mut v5: R<1>;
	let mut v10: u32;
	let mut v17: u32;
	let mut v19: u64;
	let mut v21: u32;
	let mut v31: u32;
	let mut v27: u64;
	let mut v28: u32;
	let mut v33: R<1>;
	let mut v34: u32;
	let mut v35: u32;
	let mut v36: R<1>;
	let mut v50: R<1>;
	let mut v51: u32;
	let mut v40: u32;
	let mut v44: u32;
	let mut v47: u32;
	let mut v52: R<1>;
	let mut v53: u32;
	let mut v70: R<1>;
	let mut v71: u32;
	let mut v72: R<1>;
	let mut v73: bool;
	let mut v66: u32;
	let mut v67: R<1>;
	let mut v76: u32;
	let mut v79: u32;
	'b3: {
		v0 = k;
		v5 = R([vdupq_n_u32(0); 1]);
		v10 = 0u32;
		v17 = (((a0.wrapping_add(268u64) as u64)) as *const u32).read_unaligned();
		v19 = (((a0.wrapping_add(176u64) as u64)) as *const u64).read_unaligned();
		v21 = (((a0.wrapping_add(284u64) as u64)) as *const u32).read_unaligned();
		if ((v17 == 4294967295u32)) {
			v31 = 4294967295u32;
			break 'b3;
		} else {
			'b7: {
				v27 = v19.wrapping_add(((v17.wrapping_add(8u32) as u64)));
				v28 = (((v27 as u64)) as *const u32).read_unaligned();
				if ((0u32 < v28)) {
					(v33, v34, v35, v36) = (v0, 0u32, v10, v5);
					'l6: loop {
						'b12: {
							v40 = v17.wrapping_add(4u32.wrapping_mul(8u32.wrapping_add(4u32.wrapping_mul(v34))));
							v44 = (((base_on(&v33, (v19.wrapping_add(((v40.wrapping_add(4u32) as u64))) as u64)) as u64)) as *const u32).read_unaligned();
							v47 = (((base_on(&v33, (v19.wrapping_add(((v40 as u64))) as u64)) as u64)) as *const u32).read_unaligned();
							if ((v47 == 2u32)) {
								if ((((v44 & 255u32)) == v21)) {
									if ((((v44.wrapping_shr(16u32 as u32) & 255u32)) == a1)) {
										v66 = if any(&v33) { v34 } else { v35 };
										v67 = orr_r(v36, v33);
										(v70, v71) = (v67, v66);
										break 'b12;
									} else {
										(v70, v71) = (v36, v35);
										break 'b12;
									}
								} else {
									(v70, v71) = (v36, v35);
									break 'b12;
								}
							} else {
								(v70, v71) = (v36, v35);
								break 'b12;
							}
						}
						v72 = bic_r(v33, v70);
						v73 = any(&v72);
						if v73 {
							v76 = if any(&v72) { v34.wrapping_add(1u32) } else { v34 };
							if v73 {
								v79 = (((v27 as u64)) as *const u32).read_unaligned();
								if ((v76 < v79)) {
									(v33, v34, v35, v36) = (v72, v76, v71, v70);
									continue 'l6;
								} else {
									(v50, v51) = (v70, v71);
									break 'b7;
								}
							} else {
								(v50, v51) = (v70, v71);
								break 'b7;
							}
						} else {
							(v50, v51) = (v70, v71);
							break 'b7;
						}
					}
				} else {
					(v50, v51) = (v5, v10);
					break 'b7;
				}
			}
			v52 = bic_r(v0, v50);
			v53 = if any(&v52) { 4294967295u32 } else { v51 };
			v31 = v53;
			break 'b3;
		}
	}
	return v31;
}

/// `names_of`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i91c67bbadb714e02(cx: Cx, k: R<1>, a0: u64, a1: R<1>) {
	let mut v0: R<1>;
	let mut v8: R<1>;
	let mut v9: R<1>;
	let mut v10: R<2>;
	let mut v11: R<2>;
	let mut v13: R<2>;
	let mut v16: R<2>;
	let mut v17: R<1>;
	let mut v21: R<2>;
	let mut v22: R<1>;
	let mut v23: R<1>;
	let mut v24: R<1>;
	let mut v25: bool;
	let mut v27: R<1>;
	let mut v28: R<1>;
	let mut v29: R<1>;
	let mut v30: bool;
	let mut v33: R<1>;
	let mut v42: R<1>;
	let mut v43: R<1>;
	let mut v46: R<1>;
	let mut v35: R<2>;
	let mut v37: R<1>;
	let mut v39: R<2>;
	let mut v47: R<1>;
	'b5: {
		v0 = k;
		v8 = i739ca91fcaa49d09(Cx { fp: cx.fp.wrapping_add(6656), ..cx }, v0, a0, a1);
		v9 = and_r(v8, splat(65535u32 as u32));
		v10 = fla((cx.fp as u64).wrapping_add(768), 56);
		v11 = fla((cx.fp as u64).wrapping_add(2560), 24);
		ie26dd7d1eb53d9ea(Cx { fp: cx.fp.wrapping_add(5632), ..cx }, v0, a0, a1);
		v13 = fla((cx.fp as u64).wrapping_add(7168), 24);
		cpyb((cx.fp as u64).wrapping_add(2560), (cx.fp as u64).wrapping_add(7168), &v0, 24);
		cpy(at((cx.fp as u64).wrapping_add(768), iota(0), 56), at((cx.fp as u64).wrapping_add(2560), iota(0), 24), &v0, 24);
		v16 = fla((cx.fp as u64).wrapping_add(817), 56);
		v17 = ceq_r(v9, splat(41u32 as u32));
		{ let i = words1(iota(0)); stj_u8(v0, and_r(orr_r(v17, ceq_r(v9, splat(42u32 as u32))), splat(1)), |j| (((cx.fp as u64).wrapping_add(817)).wrapping_add(i[j] as u64 * 56)) as *mut u8); }
		v21 = fla((cx.fp as u64).wrapping_add(816), 56);
		v22 = cne_r(ld_u8(((cx.fp as u64).wrapping_add(817)) as *const u8, iota(0), 56), R([vdupq_n_u32(0); 1]));
		v23 = v22;
		v24 = bic_r(v0, v23);
		v25 = any(&v24);
		if v25 {
			'b6: {
				v27 = cge_r(v9, splat(51u32 as u32));
				v28 = v27;
				v29 = and_r(v24, v28);
				v30 = any(&v29);
				if v30 {
					v42 = i0ce548eabe6418f2(Cx { fp: cx.fp.wrapping_add(5632), ..cx }, v29, a0, a1);
					v43 = bsl_r(v29, v42, v27);
					v46 = v43;
					break 'b6;
				} else {
					v46 = v27;
					break 'b6;
				}
			}
			v47 = bsl_r(v24, v46, v22);
			v33 = v47;
			break 'b5;
		} else {
			v33 = v22;
			break 'b5;
		}
	}
	{ let i = words1(iota(0)); stj_u8(v0, and_r(v33, splat(1)), |j| (((cx.fp as u64).wrapping_add(816)).wrapping_add(i[j] as u64 * 56)) as *mut u8); }
	v35 = fla((cx.fp as u64).wrapping_add(818), 56);
	v37 = i4383879b381daa25(Cx { fp: cx.fp.wrapping_add(5632), ..cx }, v0, splat64(a0 as u64), a1, add64(v10, splat64(24u64 as u64)));
	{ let i = words1(iota(0)); stj_u8(v0, and_r(v37, splat(1)), |j| (((cx.fp as u64).wrapping_add(818)).wrapping_add(i[j] as u64 * 56)) as *mut u8); }
	v39 = fla((cx.fp as u64).wrapping_add(3584), 56);
	cpyb((cx.fp as u64).wrapping_add(3584), (cx.fp as u64).wrapping_add(768), &v0, 56);
	return ;
}

/// `wv_known_mask`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i91d3d634c8e5dfaf(cx: Cx, k: R<1>, a0: u64, a1: R<1>) -> R<1> {
	let mut v0: R<1>;
	let mut v10: R<1>;
	let mut v11: R<1>;
	let mut v12: R<1>;
	let mut v13: bool;
	let mut v17: R<1>;
	let mut v20: R<1>;
	let mut v22: R<1>;
	let mut v23: R<1>;
	let mut v24: bool;
	let mut v15: R<1>;
	let mut v30: R<1>;
	let mut v33: R<1>;
	let mut v34: R<1>;
	let mut v36: R<1>;
	let mut v39: R<1>;
	let mut v40: R<1>;
	let mut v43: R<1>;
	let mut v47: R<1>;
	v0 = k;
	(v10, v11, v12) = (v0, splat(0u32 as u32), splat(0u32 as u32));
	'l1: loop {
		'b6: {
			v13 = any(&v10);
			if v13 {
				v17 = add_r(a1, splat(8u32 as u32));
				v20 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v10, v17), 1);
				v22 = clt_r(v11, v20);
				v23 = and_r(v10, v22);
				v24 = any(&v23);
				if v24 {
					v30 = add_r(a1, mul_r(splat(4u32 as u32), add_r(splat(8u32 as u32), mul_r(splat(4u32 as u32), v11))));
					v33 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v23, v30), 1);
					v34 = ceq_r(v33, splat(2u32 as u32));
					v36 = orr_r(v34, ceq_r(v33, splat(4u32 as u32)));
					v39 = orr_r(v36, ceq_r(v33, splat(5u32 as u32)));
					v40 = and_r(v23, v39);
					v43 = bsl_r(v40, orr_r(v12, R(core::array::from_fn(|r| vshlq_u32(splat(1u32 as u32).0[r], vreinterpretq_s32_u32(vandq_u32(v11.0[r], vdupq_n_u32(31))))))), v12);
					if v24 {
						v47 = bsl_r(v23, add_r(v11, splat(1u32 as u32)), v11);
						(v10, v11, v12) = (v23, v47, v43);
						continue 'l1;
					} else {
						v15 = v43;
						break 'b6;
					}
				} else {
					v15 = v12;
					break 'b6;
				}
			} else {
				v15 = v12;
				break 'b6;
			}
		}
		return v15;
	}
}

/// `consolidate_stats_items_inner`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i91e6123d27ad9322(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<1>) {
	let mut v6: R<1>;
	let mut v43: u32;
	let mut v44: u32;
	let mut v46: u32;
	let mut v48: u32;
	let mut v50: u32;
	let mut v51: u64;
	let mut v52: u64;
	let mut v54: u64;
	let mut v58: R<1>;
	let mut v59: R<1>;
	let mut v60: R<1>;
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
	let mut v109: R<1>;
	let mut v120: R<1>;
	let mut v116: u32;
	let mut v118: R<1>;
	let mut v110: R<1>;
	let mut v111: R<1>;
	let mut v112: bool;
	let mut v122: R<1>;
	let mut v127: u64;
	let mut v128: u32;
	let mut v133: R<1>;
	let mut v138: u64;
	let mut v142: R<1>;
	let mut v145: R<1>;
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
	i34ae136cbd948596(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v6, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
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
				v68 = i7bab11eab762fdb7(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v60, v66);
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
								v122 = bsl_r(v60, ceq_r(v120, R([vdupq_n_u32(0); 1])), splat(if v95 { u32::MAX } else { 0 }));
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
								v142 = ib89291c0dff487b9(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v111, v51, v138, a2.wrapping_add(((v81.wrapping_mul(v50) as u64))), a3, v88, v89);
								v145 = v142;
								break 'b25;
							} else {
								v145 = splat(v43 as u32);
								break 'b25;
							}
						}
						v147 = (words1(bsl_r(v133, splat(0u32 as u32), v145))[first(&v60) & 7] as u32);
						iff045e865c06f23c(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v60, v88, a3, v147);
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
		i50b85ae37046307f(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v60, a5, a3);
		return ;
	} else {
		return ;
	}
}

/// `k0_pass_keep_items_inner`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i920bf0cbde42ba4f(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<1>) {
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
	let mut v60: R<2>;
	let mut v62: R<1>;
	let mut v63: R<1>;
	let mut v64: bool;
	let mut v76: u32;
	let mut v82: u64;
	let mut v83: u64;
	let mut v84: u64;
	let mut v89: u32;
	let mut v90: bool;
	let mut v100: u32;
	let mut v101: bool;
	let mut v104: R<1>;
	let mut v115: R<1>;
	let mut v111: u32;
	let mut v113: R<1>;
	let mut v105: R<1>;
	let mut v106: R<1>;
	let mut v107: bool;
	let mut v117: R<1>;
	let mut v122: u64;
	let mut v123: u32;
	let mut v128: R<1>;
	let mut v130: R<2>;
	let mut v134: u32;
	let mut v136: u32;
	let mut v139: u32;
	v6 = k;
	v39 = 0u32;
	v40 = (((a3 as u64)) as *const u32).read_unaligned();
	v42 = (((a3.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	v43 = (cx.fp as u64).wrapping_add(7680);
	v44 = (cx.fp as u64).wrapping_add(13312);
	i34ae136cbd948596(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v6, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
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
				v60 = i56f75e17f462e4e4(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v52, v58);
				v62 = ne64(v60, splat64(0u64 as u64));
				v63 = and_r(v52, v62);
				v64 = any(&v63);
				if v64 {
					sta_u32(add64(v60, splat64(0u64 as u64)), v63, splat(0u32 as u32));
					sta_u32(add64(v60, splat64(4u64 as u64)), v63, splat(0u32 as u32));
					sta_u32(add64(v60, splat64(8u64 as u64)), v63, splat(0u32 as u32));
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
					v76 = 0u32;
					'l13: loop {
						'b18: {
							v82 = ((v76.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
							v83 = a4.wrapping_add(v82);
							v84 = a5.wrapping_add(v82);
							v89 = (((v83.wrapping_add((((32u32.wrapping_add(v40) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
							v90 = (v89 != 0u32);
							if v90 {
								'b19: {
									v100 = (((v84.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
									v101 = (v100 != 0u32);
									if v101 {
										v115 = splat(if v101 { u32::MAX } else { 0 });
										break 'b19;
									} else {
										v111 = (((v84.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
										v113 = bsl_r(v52, splat(if ((v111 != 0u32)) { u32::MAX } else { 0 }), splat(if v101 { u32::MAX } else { 0 }));
										v115 = v113;
										break 'b19;
									}
								}
								v117 = bsl_r(v52, ceq_r(v115, R([vdupq_n_u32(0); 1])), splat(if v90 { u32::MAX } else { 0 }));
								v104 = v117;
								break 'b18;
							} else {
								v104 = splat(if v90 { u32::MAX } else { 0 });
								break 'b18;
							}
						}
						'b22: {
							v105 = v104;
							v106 = and_r(v52, v105);
							v107 = any(&v106);
							if v107 {
								v122 = v83.wrapping_add((((160u32.wrapping_add(v40) as u64)).wrapping_mul(4u64)));
								v123 = (((v122 as u64)) as *const u32).read_unaligned();
								(((v122 as u64)) as *mut u32).write_unaligned(v123.wrapping_add(1u32));
								break 'b22;
							} else {
								break 'b22;
							}
						}
						'b25: {
							v128 = bic_r(v52, v105);
							if v107 {
								v130 = fla((cx.fp as u64).wrapping_add(20480), 176);
								cpy(at((cx.fp as u64).wrapping_add(20480), iota(0), 176), [(v43 as u64); 8], &v106, 176);
								v134 = 1u32;
								break 'b25;
							} else {
								v134 = v39;
								break 'b25;
							}
						}
						v136 = (words1(bsl_r(v128, splat(0u32 as u32), splat(v134 as u32)))[first(&v52) & 7] as u32);
						iff045e865c06f23c(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v52, v83, a3, v136);
						if v53 {
							v139 = v76.wrapping_add(1u32);
							if v53 {
								if ((v139 < v42)) {
									v76 = v139;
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

/// `merge_encruns_items_n`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i92351c4769d80798(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64) -> R<1> {
	let mut v2: R<1>;
	let mut v9: R<2>;
	let mut v10: R<2>;
	let mut v12: R<2>;
	let mut v15: R<2>;
	let mut v16: u64;
	let mut v17: u32;
	let mut v18: u64;
	let mut v19: R<2>;
	let mut v20: R<1>;
	let mut v21: R<2>;
	let mut v23: R<2>;
	let mut v26: u32;
	let mut v27: u64;
	let mut v28: R<2>;
	let mut v30: u32;
	let mut v31: u64;
	let mut v32: R<2>;
	let mut v34: R<2>;
	let mut v36: R<1>;
	let mut v37: R<2>;
	let mut v39: R<2>;
	let mut v43: R<2>;
	let mut v45: R<1>;
	let mut v47: R<1>;
	let mut v48: R<1>;
	let mut v49: bool;
	let mut v51: R<2>;
	let mut v52: R<1>;
	let mut v53: R<2>;
	let mut v54: R<1>;
	let mut v56: R<1>;
	let mut v57: R<1>;
	let mut v58: R<1>;
	let mut v59: R<1>;
	let mut v62: R<1>;
	let mut v65: R<1>;
	'b3: {
		v2 = k;
		v9 = fla((cx.fp as u64).wrapping_add(7424), 216);
		v10 = fla((cx.fp as u64).wrapping_add(14336), 216);
		i082306e4d07c06b5(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v2, a0, a1, a2, false);
		v12 = fla((cx.fp as u64).wrapping_add(52736), 216);
		cpyb((cx.fp as u64).wrapping_add(14336), (cx.fp as u64).wrapping_add(52736), &v2, 216);
		cpyb((cx.fp as u64).wrapping_add(7424), (cx.fp as u64).wrapping_add(14336), &v2, 216);
		v15 = fla((cx.fp as u64).wrapping_add(21248), 64);
		v16 = a1.wrapping_add(4u64);
		v17 = (((v16 as u64)) as *const u32).read_unaligned();
		v18 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v2, a0, v17);
		v19 = fla((cx.fp as u64).wrapping_add(7636), 216);
		v20 = ld_u32(((cx.fp as u64).wrapping_add(7636)) as *const u8, iota(0), 216);
		v21 = fla((cx.fp as u64).wrapping_add(23296), 64);
		i509a421c3f9c10dd(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v2, v18, v20);
		v23 = fla((cx.fp as u64).wrapping_add(35840), 64);
		cpyb((cx.fp as u64).wrapping_add(23296), (cx.fp as u64).wrapping_add(35840), &v2, 64);
		cpyb((cx.fp as u64).wrapping_add(21248), (cx.fp as u64).wrapping_add(23296), &v2, 64);
		v26 = (((v16 as u64)) as *const u32).read_unaligned();
		v27 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v2, a0, v26);
		v28 = fla((cx.fp as u64).wrapping_add(25600), 104);
		v30 = (((a1.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
		v31 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v2, a0, v30);
		v32 = fla((cx.fp as u64).wrapping_add(32768), 64);
		cpyb((cx.fp as u64).wrapping_add(32768), (cx.fp as u64).wrapping_add(21248), &v2, 64);
		v34 = ld_u64(((cx.fp as u64).wrapping_add(32768)) as *const u8, iota(0), 64);
		v36 = lda_u32(add64(v34, splat64(4u64 as u64)), v2);
		v37 = fla((cx.fp as u64).wrapping_add(28928), 104);
		i898f5127b822d8c5(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v2, splat64(v31 as u64), v9, v36);
		v39 = fla((cx.fp as u64).wrapping_add(58880), 104);
		cpyb((cx.fp as u64).wrapping_add(28928), (cx.fp as u64).wrapping_add(58880), &v2, 104);
		cpyb((cx.fp as u64).wrapping_add(25600), (cx.fp as u64).wrapping_add(28928), &v2, 104);
		cpyb((cx.fp as u64).wrapping_add(32768), (cx.fp as u64).wrapping_add(21248), &v2, 64);
		v43 = ld_u64(((cx.fp as u64).wrapping_add(32768)) as *const u8, iota(0), 64);
		v45 = lda_u32(add64(v43, splat64(8u64 as u64)), v2);
		v47 = cne_r(v45, splat(0u32 as u32));
		v48 = bic_r(v2, v47);
		v49 = any(&v48);
		if v49 {
			v51 = fla((cx.fp as u64).wrapping_add(25680), 104);
			v52 = ld_u32(((cx.fp as u64).wrapping_add(25680)) as *const u8, iota(0), 104);
			v53 = fla((cx.fp as u64).wrapping_add(25688), 104);
			v54 = ld_u32(((cx.fp as u64).wrapping_add(25688)) as *const u8, iota(0), 104);
			v56 = cgt_r(v54, splat(1u32 as u32));
			v57 = and_r(v48, v56);
			v58 = bic_r(v48, v56);
			v59 = ld_u32(((cx.fp as u64).wrapping_add(25688)) as *const u8, iota(0), 104);
			v62 = bsl_r(v48, mul_r(v52, bsl_r(v58, splat(1u32 as u32), v59)), splat(0u32 as u32));
			v65 = v62;
			break 'b3;
		} else {
			v65 = splat(0u32 as u32);
			break 'b3;
		}
	}
	return v65;
}

/// `ord_rank`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i923db6f744f0592b(cx: Cx, k: R<1>, a0: u64, a1: u32, a2: R<1>) -> R<1> {
	let mut v1: R<1>;
	let mut v10: u32;
	let mut v12: R<1>;
	let mut v13: R<1>;
	let mut v15: R<1>;
	let mut v16: R<1>;
	let mut v17: R<1>;
	let mut v19: R<1>;
	let mut v20: R<1>;
	let mut v21: R<1>;
	let mut v22: bool;
	let mut v27: R<1>;
	let mut v28: R<1>;
	let mut v29: bool;
	let mut v24: R<1>;
	let mut v32: R<1>;
	let mut v33: R<1>;
	let mut v34: R<1>;
	let mut v35: bool;
	let mut v38: R<1>;
	let mut v40: R<1>;
	let mut v41: R<1>;
	let mut v44: R<1>;
	let mut v45: R<1>;
	let mut v46: R<1>;
	let mut v49: R<1>;
	let mut v52: R<1>;
	v1 = k;
	v10 = (((a0.wrapping_add(44u64) as u64)) as *const u32).read_unaligned();
	v12 = and_r(a2, splat(((!63u32)) as u32));
	v13 = add_r(v12, splat(64u32 as u32));
	v15 = clt_r(v13, splat(a1 as u32));
	v16 = bic_r(v1, v15);
	v17 = bsl_r(v16, splat(a1 as u32), v13);
	(v19, v20, v21) = (v1, v12, v12);
	'l1: loop {
		'b6: {
			v22 = any(&v19);
			if v22 {
				v27 = clt_r(v20, v17);
				v28 = and_r(v19, v27);
				v29 = any(&v28);
				if v29 {
					'b9: {
						v32 = cne_r(v20, a2);
						v33 = v32;
						v34 = and_r(v28, v33);
						v35 = any(&v34);
						if v35 {
							v38 = add_r(splat(v10 as u32), v20);
							v40 = if582bb21a4f42be6(Cx { fp: cx.fp.wrapping_add(10240), ..cx }, v34, a0, v38, add_r(splat(v10 as u32), a2));
							v41 = bsl_r(v34, v40, v32);
							v44 = v41;
							break 'b9;
						} else {
							v44 = v32;
							break 'b9;
						}
					}
					v45 = v44;
					v46 = bic_r(v28, v45);
					v49 = bsl_r(v28, add_r(v21, bsl_r(v46, splat(0u32 as u32), splat(1u32 as u32))), v21);
					if v29 {
						v52 = bsl_r(v28, add_r(v20, splat(1u32 as u32)), v20);
						(v19, v20, v21) = (v28, v52, v49);
						continue 'l1;
					} else {
						v24 = v49;
						break 'b6;
					}
				} else {
					v24 = v21;
					break 'b6;
				}
			} else {
				v24 = v21;
				break 'b6;
			}
		}
		return v24;
	}
}

/// `drop_parts_clear_inner`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i923ec11645560da0(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u32, a28: R<1>) {
	let mut v8: R<1>;
	let mut v49: u32;
	let mut v51: u32;
	let mut v52: u32;
	let mut v53: u64;
	let mut v54: u64;
	let mut v56: u64;
	let mut v59: u32;
	let mut v63: u32;
	let mut v67: u64;
	let mut v70: u64;
	let mut v76: u64;
	let mut v77: u64;
	let mut v78: u64;
	let mut v81: R<1>;
	let mut v86: u32;
	let mut v87: R<1>;
	let mut v88: R<1>;
	let mut v89: R<1>;
	let mut v90: bool;
	let mut v93: u32;
	let mut v94: bool;
	let mut v97: R<1>;
	let mut v109: R<1>;
	let mut v105: u32;
	let mut v107: R<1>;
	let mut v98: R<1>;
	let mut v99: R<1>;
	let mut v100: R<1>;
	let mut v101: bool;
	let mut v110: R<1>;
	let mut v113: u32;
	let mut v120: u32;
	let mut v121: u64;
	let mut v123: u32;
	let mut v124: u32;
	let mut v126: u32;
	let mut v128: u32;
	let mut v131: u32;
	let mut v133: R<1>;
	let mut v134: R<1>;
	let mut v135: bool;
	let mut v137: u64;
	let mut v138: u32;
	let mut v139: u64;
	let mut v140: u32;
	let mut v141: u64;
	let mut v143: u32;
	let mut v145: R<1>;
	v8 = k;
	v49 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v51 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v52 = (((a3 as u64)) as *const u32).read_unaligned();
	v53 = (cx.fp as u64).wrapping_add(7936);
	v54 = (cx.fp as u64).wrapping_add(13568);
	i34ae136cbd948596(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v8, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v56 = (cx.fp as u64).wrapping_add(37376);
	core::ptr::copy((v56 as u64) as *const u8, (v54 as u64) as *mut u8, 176);
	core::ptr::copy((v54 as u64) as *const u8, (v53 as u64) as *mut u8, 176);
	v59 = ie354262465c08638(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v8, a5, a3, a27);
	if ((v59 == 4294967295u32)) {
		return ;
	} else {
		'b7: {
			v63 = i8d3b75f757adcf0e(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v8, a5, a3, v59);
			v67 = a1.wrapping_add((((v59.wrapping_mul(v49) as u64)).wrapping_mul(4u64)));
			v70 = a2.wrapping_add(((v59.wrapping_mul(v51) as u64)));
			v76 = ((v59.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v77 = a4.wrapping_add(v76);
			v78 = a5.wrapping_add(v76);
			v81 = add_r(splat(a27.wrapping_sub(v63).wrapping_mul(8u32) as u32), a28);
			v86 = (((v77.wrapping_add((((0u32.wrapping_add(v52) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v87 = cge_r(v81, splat(v86 as u32));
			v88 = v87;
			v89 = bic_r(v8, v88);
			v90 = any(&v89);
			if v90 {
				'b8: {
					v93 = (((v78.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
					v94 = (v93 != 0u32);
					if v94 {
						v109 = splat(if v94 { u32::MAX } else { 0 });
						break 'b8;
					} else {
						v105 = (((v78.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
						v107 = bsl_r(v89, splat(if ((v105 != 0u32)) { u32::MAX } else { 0 }), splat(if v94 { u32::MAX } else { 0 }));
						v109 = v107;
						break 'b8;
					}
				}
				v110 = bsl_r(v89, v109, v87);
				v97 = v110;
				break 'b7;
			} else {
				v97 = v87;
				break 'b7;
			}
		}
		v98 = v97;
		v99 = and_r(v8, v98);
		v100 = bic_r(v8, v99);
		v101 = any(&v100);
		if v101 {
			'b13: {
				v113 = (((v70.wrapping_add(20u64) as u64)) as *const u32).read_unaligned();
				if ((((v113.wrapping_shr(0u32 as u32) & 1u32)) != 0u32)) {
					v120 = (((v67.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
					v121 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v100, v53, v120);
					v123 = (((v121.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
					v124 = 320u32.wrapping_add(v123);
					v126 = (((v121.wrapping_add(616u64) as u64)) as *const u32).read_unaligned();
					v128 = v124.wrapping_sub(v126).checked_div(4u32).unwrap_or(0);
					v131 = v128;
					break 'b13;
				} else {
					v131 = 0u32;
					break 'b13;
				}
			}
			v133 = clt_r(v81, splat(v131 as u32));
			v134 = and_r(v100, v133);
			v135 = any(&v134);
			if v135 {
				v137 = v67.wrapping_add(8u64);
				v138 = (((v137 as u64)) as *const u32).read_unaligned();
				v139 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v134, v53, v138);
				v140 = (((v137 as u64)) as *const u32).read_unaligned();
				v141 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v134, v53, v140);
				v143 = (((v141.wrapping_add(616u64) as u64)) as *const u32).read_unaligned();
				v145 = add_r(splat(v143 as u32), mul_r(splat(4u32 as u32), v81));
				{ let i = words1(v145); stj_u32(v134, splat(0u32 as u32), |j| ((0u64.wrapping_add((v139 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
				return ;
			} else {
				return ;
			}
		} else {
			return ;
		}
	}
}

