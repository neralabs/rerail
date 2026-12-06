//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, improper_ctypes_definitions, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use rerail_ukl_lanes::sve2::sve2::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::sve2::w8::*;
use super::shared::*;

/// `ch_lower`, called.
#[inline(never)]
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i82d6c2c5def11e01(cx: &Cx, fp: *mut u8, k: R<2>, a0: R<4>, a1: R<4>, a2: R<2>, a3: R<2>, a4: R<2>, a5: R<4>, a6: R<2>, a7: bool) -> R<2> {
	let mut v24: R<2>;
	let mut v33: R<2>;
	let mut v36: u32;
	let mut v42: i64;
	let mut v58: u64;
	let mut v60: R<2>;
	let mut v61: R<2>;
	let mut v62: u64;
	let mut v64: R<2>;
	let mut v65: R<2>;
	let mut v66: R<2>;
	let mut v67: u64;
	let mut v69: R<2>;
	let mut v70: R<2>;
	let mut v71: R<2>;
	let mut v72: bool;
	let mut v74: R<2>;
	let mut v76: R<2>;
	let mut v77: R<2>;
	let mut v78: R<2>;
	let mut v79: bool;
	let mut v81: R<2>;
	let mut v83: R<2>;
	let mut v85: R<4>;
	let mut v86: R<2>;
	let mut v87: R<4>;
	let mut v88: R<2>;
	let mut v89: R<4>;
	let mut v90: R<2>;
	let mut v91: R<4>;
	let mut v92: R<2>;
	let mut v94: R<2>;
	let mut v95: R<4>;
	let mut v97: R<2>;
	let mut v98: R<4>;
	let mut v100: R<2>;
	let mut v101: R<4>;
	let mut v102: R<4>;
	let mut v1521: u64;
	let mut v103: R<2>;
	let mut v107: R<2>;
	let mut v108: R<4>;
	let mut v109: R<4>;
	let mut v110: R<2>;
	let mut v111: R<2>;
	let mut v112: R<2>;
	let mut v113: R<2>;
	let mut v114: R<2>;
	let mut v115: bool;
	let mut v153: R<2>;
	let mut v155: R<2>;
	let mut v156: R<2>;
	let mut v157: bool;
	let mut v117: R<2>;
	let mut v118: R<2>;
	let mut v119: R<2>;
	let mut v120: R<2>;
	let mut v160: R<2>;
	let mut v161: R<4>;
	let mut v162: R<2>;
	let mut v163: R<4>;
	let mut v164: R<4>;
	let mut v165: R<2>;
	let mut v166: R<2>;
	let mut v167: R<4>;
	let mut v168: R<4>;
	let mut v169: R<2>;
	let mut v170: R<2>;
	let mut v171: R<2>;
	let mut v172: R<4>;
	let mut v173: R<2>;
	let mut v175: R<2>;
	let mut v176: R<2>;
	let mut v178: R<2>;
	let mut v179: R<2>;
	let mut v182: R<2>;
	let mut v183: R<2>;
	let mut v184: R<2>;
	let mut v185: R<2>;
	let mut v186: R<2>;
	let mut v188: R<2>;
	let mut v189: R<2>;
	let mut v190: bool;
	let mut v121: R<2>;
	let mut v124: R<2>;
	let mut v125: i64;
	let mut v126: R<2>;
	let mut v129: R<4>;
	let mut v134: R<4>;
	let mut v139: R<4>;
	let mut v140: R<2>;
	let mut v144: R<4>;
	let mut v145: R<4>;
	let mut v146: R<2>;
	let mut v148: R<2>;
	let mut v149: R<2>;
	let mut v150: R<2>;
	let mut v151: bool;
	let mut v193: R<2>;
	let mut v197: R<2>;
	let mut v198: u32;
	let mut v199: R<2>;
	let mut v201: R<2>;
	let mut v202: R<2>;
	let mut v203: bool;
	let mut v206: R<2>;
	let mut v253: R<2>;
	let mut v254: R<4>;
	let mut v256: R<2>;
	let mut v259: R<2>;
	let mut v214: R<4>;
	let mut v215: R<2>;
	let mut v216: R<2>;
	let mut v217: R<2>;
	let mut v218: R<2>;
	let mut v224: R<4>;
	let mut v225: R<2>;
	let mut v231: R<4>;
	let mut v250: R<2>;
	let mut v251: bool;
	let mut v260: R<2>;
	let mut v299: R<2>;
	let mut v300: u32;
	let mut v301: R<2>;
	let mut v302: R<2>;
	let mut v303: R<2>;
	let mut v292: R<2>;
	let mut v293: R<2>;
	let mut v294: R<2>;
	let mut v295: R<2>;
	let mut v304: bool;
	let mut v296: R<2>;
	let mut v297: bool;
	let mut v313: R<2>;
	let mut v314: R<2>;
	let mut v315: bool;
	let mut v306: R<2>;
	let mut v307: R<2>;
	let mut v308: R<2>;
	let mut v442: R<2>;
	let mut v443: u32;
	let mut v444: R<4>;
	let mut v445: R<2>;
	let mut v446: R<2>;
	let mut v447: R<2>;
	let mut v448: R<2>;
	let mut v449: R<2>;
	let mut v450: R<2>;
	let mut v319: R<2>;
	let mut v321: R<2>;
	let mut v322: R<2>;
	let mut v323: R<2>;
	let mut v324: R<2>;
	let mut v325: R<2>;
	let mut v326: bool;
	let mut v309: R<2>;
	let mut v310: bool;
	let mut v451: bool;
	let mut v329: R<4>;
	let mut v330: R<4>;
	let mut v331: R<2>;
	let mut v333: u32;
	let mut v337: R<4>;
	let mut v340: R<2>;
	let mut v341: R<2>;
	let mut v342: R<2>;
	let mut v343: bool;
	let mut v346: R<2>;
	let mut v347: R<2>;
	let mut v348: R<2>;
	let mut v435: R<2>;
	let mut v437: R<2>;
	let mut v460: R<2>;
	let mut v461: R<2>;
	let mut v462: bool;
	let mut v453: R<2>;
	let mut v454: R<2>;
	let mut v455: R<2>;
	let mut v352: R<4>;
	let mut v353: R<2>;
	let mut v355: R<2>;
	let mut v356: R<2>;
	let mut v357: R<2>;
	let mut v358: R<2>;
	let mut v364: R<2>;
	let mut v365: R<2>;
	let mut v366: bool;
	let mut v369: R<2>;
	let mut v370: R<2>;
	let mut v349: R<2>;
	let mut v350: bool;
	let mut v465: bool;
	let mut v456: R<2>;
	let mut v457: bool;
	let mut v387: R<2>;
	let mut v372: R<2>;
	let mut v373: R<2>;
	let mut v374: R<2>;
	let mut v375: R<2>;
	let mut v376: R<2>;
	let mut v378: R<2>;
	let mut v379: R<2>;
	let mut v380: R<2>;
	let mut v381: R<2>;
	let mut v382: R<2>;
	let mut v383: bool;
	let mut v425: u32;
	let mut v469: R<2>;
	let mut v472: R<2>;
	let mut v1283: R<2>;
	let mut v1284: bool;
	let mut v390: R<2>;
	let mut v393: R<2>;
	let mut v394: R<2>;
	let mut v397: R<2>;
	let mut v409: R<4>;
	let mut v410: R<4>;
	let mut v417: R<4>;
	let mut v418: R<4>;
	let mut v473: R<2>;
	let mut v474: R<2>;
	let mut v475: R<2>;
	let mut v476: R<2>;
	let mut v477: bool;
	let mut v1334: R<2>;
	let mut v1336: R<2>;
	let mut v1337: R<2>;
	let mut v1340: R<2>;
	let mut v1341: R<2>;
	let mut v479: bool;
	let mut v482: R<2>;
	let mut v1342: R<2>;
	let mut v1343: bool;
	let mut v510: R<2>;
	let mut v508: R<2>;
	let mut v486: R<4>;
	let mut v487: R<2>;
	let mut v488: R<4>;
	let mut v489: R<4>;
	let mut v490: R<2>;
	let mut v491: R<4>;
	let mut v493: R<2>;
	let mut v494: R<4>;
	let mut v495: R<2>;
	let mut v496: R<4>;
	let mut v497: R<2>;
	let mut v498: R<4>;
	let mut v499: R<4>;
	let mut v500: R<2>;
	let mut v502: R<2>;
	let mut v503: R<2>;
	let mut v504: bool;
	let mut v1388: R<2>;
	let mut v1389: u32;
	let mut v1390: R<2>;
	let mut v1391: R<2>;
	let mut v1392: R<2>;
	let mut v511: R<2>;
	let mut v513: R<2>;
	let mut v514: u32;
	let mut v515: R<2>;
	let mut v664: R<4>;
	let mut v1522: u64;
	let mut v666: R<2>;
	let mut v668: R<2>;
	let mut v669: R<2>;
	let mut v670: R<2>;
	let mut v671: R<2>;
	let mut v672: R<2>;
	let mut v673: R<2>;
	let mut v674: R<2>;
	let mut v677: R<2>;
	let mut v678: R<2>;
	let mut v679: R<2>;
	let mut v680: R<2>;
	let mut v1393: bool;
	let mut v516: bool;
	let mut v681: R<2>;
	let mut v682: R<2>;
	let mut v683: bool;
	let mut v1402: R<2>;
	let mut v1403: R<2>;
	let mut v1404: bool;
	let mut v1395: R<2>;
	let mut v1396: R<2>;
	let mut v1397: R<2>;
	let mut v522: R<2>;
	let mut v526: R<2>;
	let mut v527: R<2>;
	let mut v528: bool;
	let mut v518: R<2>;
	let mut v687: R<2>;
	let mut v688: R<2>;
	let mut v689: R<2>;
	let mut v690: R<2>;
	let mut v691: R<2>;
	let mut v692: R<2>;
	let mut v1408: R<2>;
	let mut v1410: R<2>;
	let mut v1411: R<2>;
	let mut v1412: R<2>;
	let mut v1413: R<2>;
	let mut v1414: R<2>;
	let mut v1415: bool;
	let mut v1398: R<2>;
	let mut v1399: bool;
	let mut v531: u64;
	let mut v534: R<2>;
	let mut v535: R<2>;
	let mut v536: R<2>;
	let mut v537: bool;
	let mut v519: R<2>;
	let mut v520: R<2>;
	let mut v555: R<2>;
	let mut v556: u32;
	let mut v557: R<2>;
	let mut v697: R<2>;
	let mut v700: R<2>;
	let mut v693: R<2>;
	let mut v694: bool;
	let mut v1418: R<4>;
	let mut v1419: R<4>;
	let mut v1420: R<2>;
	let mut v1421: R<2>;
	let mut v1423: R<2>;
	let mut v1425: R<2>;
	let mut v1426: R<2>;
	let mut v1427: R<2>;
	let mut v1428: bool;
	let mut v1431: R<2>;
	let mut v1432: R<2>;
	let mut v1433: R<2>;
	let mut v1516: R<2>;
	let mut v1518: R<2>;
	let mut v540: R<2>;
	let mut v541: R<2>;
	let mut v542: R<2>;
	let mut v545: R<2>;
	let mut v558: bool;
	let mut v701: R<2>;
	let mut v702: R<2>;
	let mut v704: R<2>;
	let mut v705: R<2>;
	let mut v706: R<2>;
	let mut v707: R<2>;
	let mut v709: R<2>;
	let mut v710: R<2>;
	let mut v713: R<2>;
	let mut v715: R<2>;
	let mut v716: u32;
	let mut v717: R<2>;
	let mut v718: R<2>;
	let mut v719: R<2>;
	let mut v720: R<2>;
	let mut v721: R<2>;
	let mut v1280: u32;
	let mut v1437: R<4>;
	let mut v1438: R<2>;
	let mut v1440: R<2>;
	let mut v1441: R<2>;
	let mut v1442: R<2>;
	let mut v1443: R<2>;
	let mut v1444: R<2>;
	let mut v1445: R<2>;
	let mut v1451: R<2>;
	let mut v1452: R<2>;
	let mut v1455: R<2>;
	let mut v1456: R<2>;
	let mut v1457: R<2>;
	let mut v1458: R<2>;
	let mut v1434: R<2>;
	let mut v1435: bool;
	let mut v546: R<2>;
	let mut v547: R<2>;
	let mut v548: R<2>;
	let mut v549: R<2>;
	let mut v550: bool;
	let mut v569: R<2>;
	let mut v572: R<2>;
	let mut v573: R<2>;
	let mut v574: bool;
	let mut v560: R<2>;
	let mut v722: bool;
	let mut v1460: R<2>;
	let mut v1461: R<2>;
	let mut v1462: R<2>;
	let mut v1463: R<2>;
	let mut v1464: R<2>;
	let mut v1466: R<2>;
	let mut v1467: R<2>;
	let mut v1468: R<2>;
	let mut v1469: R<2>;
	let mut v1470: R<2>;
	let mut v1471: bool;
	let mut v1507: u32;
	let mut v552: u32;
	let mut v577: u64;
	let mut v581: R<2>;
	let mut v582: R<2>;
	let mut v583: R<2>;
	let mut v584: R<2>;
	let mut v585: bool;
	let mut v562: R<2>;
	let mut v565: R<2>;
	let mut v566: R<2>;
	let mut v567: bool;
	let mut v733: R<2>;
	let mut v734: R<2>;
	let mut v735: bool;
	let mut v724: R<2>;
	let mut v725: R<2>;
	let mut v726: R<2>;
	let mut v727: R<2>;
	let mut v728: R<2>;
	let mut v1475: R<2>;
	let mut v1491: R<4>;
	let mut v1492: R<4>;
	let mut v1499: R<4>;
	let mut v1500: R<4>;
	let mut v588: u32;
	let mut v591: R<4>;
	let mut v592: R<2>;
	let mut v593: R<2>;
	let mut v594: R<4>;
	let mut v595: R<2>;
	let mut v597: R<2>;
	let mut v600: R<2>;
	let mut v601: R<2>;
	let mut v602: bool;
	let mut v738: R<4>;
	let mut v740: R<2>;
	let mut v742: R<2>;
	let mut v743: R<2>;
	let mut v744: R<2>;
	let mut v745: R<2>;
	let mut v746: R<2>;
	let mut v747: bool;
	let mut v729: R<2>;
	let mut v730: bool;
	let mut v605: R<2>;
	let mut v608: R<2>;
	let mut v609: u32;
	let mut v610: R<2>;
	let mut v750: R<4>;
	let mut v751: R<4>;
	let mut v752: R<2>;
	let mut v754: R<2>;
	let mut v755: R<2>;
	let mut v756: R<2>;
	let mut v757: R<2>;
	let mut v758: R<2>;
	let mut v759: bool;
	let mut v762: R<2>;
	let mut v763: R<2>;
	let mut v764: R<2>;
	let mut v765: R<2>;
	let mut v793: R<2>;
	let mut v794: R<2>;
	let mut v795: bool;
	let mut v611: bool;
	let mut v769: R<2>;
	let mut v770: R<2>;
	let mut v771: R<2>;
	let mut v772: bool;
	let mut v766: R<2>;
	let mut v767: bool;
	let mut v798: R<2>;
	let mut v799: R<2>;
	let mut v802: R<2>;
	let mut v613: bool;
	let mut v775: R<4>;
	let mut v776: R<2>;
	let mut v778: R<2>;
	let mut v781: R<2>;
	let mut v790: u32;
	let mut v803: R<2>;
	let mut v804: bool;
	let mut v617: R<2>;
	let mut v620: R<2>;
	let mut v782: R<2>;
	let mut v783: R<2>;
	let mut v784: R<2>;
	let mut v786: R<2>;
	let mut v787: R<2>;
	let mut v788: R<2>;
	let mut v813: R<2>;
	let mut v814: u32;
	let mut v815: R<2>;
	let mut v808: R<2>;
	let mut v809: R<2>;
	let mut v810: R<2>;
	let mut v811: R<2>;
	let mut v621: R<2>;
	let mut v622: R<2>;
	let mut v623: bool;
	let mut v816: bool;
	let mut v628: R<2>;
	let mut v629: R<2>;
	let mut v630: R<2>;
	let mut v631: R<2>;
	let mut v632: R<2>;
	let mut v633: R<2>;
	let mut v634: bool;
	let mut v837: bool;
	let mut v818: R<2>;
	let mut v879: R<2>;
	let mut v880: R<2>;
	let mut v881: R<2>;
	let mut v884: R<2>;
	let mut v885: R<2>;
	let mut v886: R<2>;
	let mut v887: R<2>;
	let mut v888: R<2>;
	let mut v889: R<2>;
	let mut v890: R<2>;
	let mut v892: R<2>;
	let mut v894: R<2>;
	let mut v895: R<2>;
	let mut v897: R<2>;
	let mut v898: R<2>;
	let mut v899: bool;
	let mut v902: R<2>;
	let mut v903: R<2>;
	let mut v904: R<2>;
	let mut v905: R<2>;
	let mut v906: R<2>;
	let mut v637: R<2>;
	let mut v638: R<2>;
	let mut v639: R<4>;
	let mut v642: R<4>;
	let mut v841: R<2>;
	let mut v844: R<2>;
	let mut v819: R<2>;
	let mut v821: R<2>;
	let mut v822: R<2>;
	let mut v823: R<2>;
	let mut v824: R<2>;
	let mut v825: R<2>;
	let mut v826: R<2>;
	let mut v828: R<2>;
	let mut v829: R<2>;
	let mut v830: R<2>;
	let mut v831: R<2>;
	let mut v832: R<2>;
	let mut v833: R<2>;
	let mut v834: R<2>;
	let mut v835: R<2>;
	let mut v911: R<2>;
	let mut v914: R<2>;
	let mut v915: R<2>;
	let mut v916: R<2>;
	let mut v917: bool;
	let mut v907: R<2>;
	let mut v908: R<2>;
	let mut v909: bool;
	let mut v643: R<4>;
	let mut v648: R<2>;
	let mut v650: R<2>;
	let mut v652: R<2>;
	let mut v655: R<2>;
	let mut v656: R<2>;
	let mut v657: R<2>;
	let mut v658: R<2>;
	let mut v659: bool;
	let mut v845: R<2>;
	let mut v846: R<2>;
	let mut v847: bool;
	let mut v920: R<2>;
	let mut v921: R<2>;
	let mut v922: bool;
	let mut v925: R<2>;
	let mut v955: R<2>;
	let mut v958: R<2>;
	let mut v959: R<2>;
	let mut v960: bool;
	let mut v661: u32;
	let mut v853: R<4>;
	let mut v854: R<2>;
	let mut v856: R<2>;
	let mut v857: R<2>;
	let mut v858: R<2>;
	let mut v859: bool;
	let mut v939: R<2>;
	let mut v940: R<2>;
	let mut v941: R<2>;
	let mut v942: bool;
	let mut v945: R<2>;
	let mut v928: R<2>;
	let mut v929: R<2>;
	let mut v930: R<2>;
	let mut v931: R<2>;
	let mut v934: R<2>;
	let mut v935: R<2>;
	let mut v937: R<2>;
	let mut v964: R<2>;
	let mut v965: R<2>;
	let mut v966: bool;
	let mut v969: R<2>;
	let mut v970: R<2>;
	let mut v862: R<2>;
	let mut v865: R<2>;
	let mut v868: R<2>;
	let mut v948: R<2>;
	let mut v949: R<2>;
	let mut v952: R<2>;
	let mut v946: R<2>;
	let mut v1022: R<2>;
	let mut v1023: R<2>;
	let mut v1025: R<2>;
	let mut v1026: R<2>;
	let mut v1028: R<2>;
	let mut v1029: R<2>;
	let mut v1033: R<2>;
	let mut v1036: R<2>;
	let mut v980: R<4>;
	let mut v993: R<4>;
	let mut v995: R<2>;
	let mut v1003: R<4>;
	let mut v1004: R<4>;
	let mut v1011: R<4>;
	let mut v1135: R<2>;
	let mut v1136: u32;
	let mut v1137: R<2>;
	let mut v869: R<2>;
	let mut v870: R<2>;
	let mut v871: R<2>;
	let mut v872: R<2>;
	let mut v873: bool;
	let mut v953: R<2>;
	let mut v1038: R<2>;
	let mut v1039: R<2>;
	let mut v1040: bool;
	let mut v1138: bool;
	let mut v875: u32;
	let mut v1042: R<4>;
	let mut v1044: R<2>;
	let mut v1045: R<2>;
	let mut v1046: R<2>;
	let mut v1047: R<2>;
	let mut v1048: bool;
	let mut v1051: R<2>;
	let mut v1157: R<2>;
	let mut v1158: R<2>;
	let mut v1159: bool;
	let mut v1140: R<2>;
	let mut v1058: R<4>;
	let mut v1059: R<4>;
	let mut v1060: R<2>;
	let mut v1062: R<2>;
	let mut v1065: R<2>;
	let mut v1053: R<2>;
	let mut v1054: R<2>;
	let mut v1055: R<2>;
	let mut v1056: bool;
	let mut v1162: R<4>;
	let mut v1164: R<2>;
	let mut v1165: R<4>;
	let mut v1166: R<4>;
	let mut v1167: R<2>;
	let mut v1168: R<2>;
	let mut v1170: R<2>;
	let mut v1174: R<4>;
	let mut v1177: R<2>;
	let mut v1178: R<2>;
	let mut v1179: bool;
	let mut v1150: R<2>;
	let mut v1152: R<2>;
	let mut v1153: R<2>;
	let mut v1154: R<2>;
	let mut v1066: R<2>;
	let mut v1067: R<2>;
	let mut v1068: bool;
	let mut v1117: R<2>;
	let mut v1120: R<2>;
	let mut v1182: R<4>;
	let mut v1183: R<2>;
	let mut v1184: R<2>;
	let mut v1187: R<2>;
	let mut v1188: R<2>;
	let mut v1189: R<2>;
	let mut v1190: R<2>;
	let mut v1195: R<4>;
	let mut v1196: R<2>;
	let mut v1197: R<2>;
	let mut v1198: bool;
	let mut v1201: R<2>;
	let mut v1202: R<2>;
	let mut v1070: R<4>;
	let mut v1071: R<4>;
	let mut v1072: R<2>;
	let mut v1074: R<2>;
	let mut v1075: R<2>;
	let mut v1076: bool;
	let mut v1125: R<2>;
	let mut v1126: R<2>;
	let mut v1127: R<2>;
	let mut v1128: R<2>;
	let mut v1129: R<2>;
	let mut v1130: R<2>;
	let mut v1131: R<2>;
	let mut v1241: R<2>;
	let mut v1242: R<2>;
	let mut v1243: R<2>;
	let mut v1244: R<2>;
	let mut v1245: R<2>;
	let mut v1246: R<2>;
	let mut v1247: bool;
	let mut v1203: R<2>;
	let mut v1205: R<2>;
	let mut v1208: R<2>;
	let mut v1209: R<2>;
	let mut v1212: R<2>;
	let mut v1224: R<4>;
	let mut v1225: R<4>;
	let mut v1232: R<4>;
	let mut v1233: R<4>;
	let mut v1238: R<2>;
	let mut v1239: bool;
	let mut v1084: R<2>;
	let mut v1086: R<2>;
	let mut v1087: R<2>;
	let mut v1088: R<2>;
	let mut v1089: R<2>;
	let mut v1090: bool;
	let mut v1251: R<2>;
	let mut v1254: R<2>;
	let mut v1255: R<2>;
	let mut v1256: R<2>;
	let mut v1257: bool;
	let mut v1277: u32;
	let mut v1094: R<2>;
	let mut v1096: R<2>;
	let mut v1097: R<2>;
	let mut v1099: R<2>;
	let mut v1100: R<2>;
	let mut v1102: R<2>;
	let mut v1103: R<2>;
	let mut v1108: R<2>;
	let mut v1111: R<2>;
	let mut v1260: R<2>;
	let mut v1263: R<2>;
	let mut v1112: R<2>;
	let mut v1113: R<2>;
	let mut v1114: R<2>;
	let mut v1264: bool;
	let mut v1267: R<2>;
	let mut v1268: R<2>;
	let mut v1271: R<2>;
	let mut v1274: R<2>;
	'b5: {
		v24 = k;
		v33 = R([vdupq_n_u32(0); 2]);
		v36 = 0u32;
		v42 = 0i64;
		v58 = (l64(a0)[first(&v24) & 7] as u64);
		v60 = eq64(a0, splat64(v58 as u64));
		v61 = bic_r(v24, v60);
		v62 = (l64(a1)[first(&v24) & 7] as u64);
		v64 = eq64(a1, splat64(v62 as u64));
		v65 = bic_r(v24, v64);
		v66 = orr_r(v61, v65);
		v67 = (l64(a5)[first(&v24) & 7] as u64);
		v69 = eq64(a5, splat64(v67 as u64));
		v70 = bic_r(v24, v69);
		v71 = orr_r(v66, v70);
		v72 = any(&v71);
		if v72 {
			v74 = i305547bcfd1ca920(cx, fp.wrapping_add(20480), v24, a0, a2);
			v76 = ceq_r(v74, splat(4294967295u32 as u32));
			v77 = and_r(v24, v76);
			v78 = bic_r(v24, v77);
			v79 = any(&v78);
			if v79 {
				v85 = add64(a0, splat64(176u64 as u64));
				v86 = lda_u32(v85, v78);
				v87 = if4d246773a9775bb(cx, fp.wrapping_add(20480), v78, a0, v86, a2, splat(0u32 as u32));
				v88 = lda_u32(v85, v78);
				v89 = if4d246773a9775bb(cx, fp.wrapping_add(20480), v78, a0, v88, a2, splat(1u32 as u32));
				v90 = lda_u32(v85, v78);
				v91 = if4d246773a9775bb(cx, fp.wrapping_add(20480), v78, a0, v90, a2, splat(2u32 as u32));
				v92 = i7f9c9e8c799b44fb(cx, fp.wrapping_add(20480), v78, a0, a1, v87, v89);
				v94 = lda_u32(add64(a1, splat64(436u64 as u64)), v78);
				v95 = cat_w(v94, R([vdupq_n_u32(0); 2]));
				v97 = lda_u32(add64(a1, splat64(432u64 as u64)), v78);
				v98 = cat_w(v97, R([vdupq_n_u32(0); 2]));
				v100 = lda_u32(add64(a1, splat64(440u64 as u64)), v78);
				v101 = cat_w(v100, R([vdupq_n_u32(0); 2]));
				v102 = fla((fp as u64).wrapping_add(12288), 4);
				v1521 = (fp as u64).wrapping_add(12288);
				v103 = i468f532b8667cdb1(cx, fp.wrapping_add(20480), v78, a0, v87, v89, splat(if true { u32::MAX } else { 0 }), splat64((0i64 as i64) as u64), splat64((0i64 as i64) as u64));
				{ let v = v103; { let o: R<2> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(12288)).wrapping_add(0) as *const u32).add(4 * r)))); let w: R<2> = bsl_r(v78, v, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(12288)).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } }
				(v107, v108, v109, v110, v111, v112, v113, v114) = (v78, splat64((0i64 as i64) as u64), splat64((0i64 as i64) as u64), splat(if true { u32::MAX } else { 0 }), splat(0u32 as u32), splat(4294967295u32 as u32), splat(0u32 as u32), splat(4294967295u32 as u32));
				'l6: loop {
					'b11: {
						v115 = any(&v107);
						if v115 {
							v153 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((fp as u64).wrapping_add(12288)).wrapping_add(0) as *const u32).add(4 * r))));
							v155 = cne_r(v153, splat(4294967295u32 as u32));
							v156 = and_r(v107, v155);
							v157 = any(&v156);
							if v157 {
								v160 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((fp as u64).wrapping_add(12288)).wrapping_add(0) as *const u32).add(4 * r))));
								v161 = add64(a0, splat64(180u64 as u64));
								v162 = lda_u32(v161, v156);
								v163 = if4d246773a9775bb(cx, fp.wrapping_add(28160), v156, a0, v162, v160, splat(2u32 as u32));
								v164 = bsl_w(v156, v163, v108);
								v165 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((fp as u64).wrapping_add(12288)).wrapping_add(0) as *const u32).add(4 * r))));
								v166 = lda_u32(v161, v156);
								v167 = if4d246773a9775bb(cx, fp.wrapping_add(28160), v156, a0, v166, v165, splat(3u32 as u32));
								v168 = bsl_w(v156, v167, v109);
								v169 = bsl_r(v156, splat(if false { u32::MAX } else { 0 }), v110);
								v170 = lda_u32(v161, v156);
								v171 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((fp as u64).wrapping_add(12288)).wrapping_add(0) as *const u32).add(4 * r))));
								v172 = if4d246773a9775bb(cx, fp.wrapping_add(20480), v156, a0, v170, v171, splat(4u32 as u32));
								v173 = id8ea2bf1a87b07e8(cx, fp.wrapping_add(20480), v156, a1, v172);
								v175 = ceq_r(v173, R([vdupq_n_u32(0); 2]));
								v176 = and_r(v156, v175);
								v178 = bsl_r(v176, add_r(v111, splat(1u32 as u32)), v111);
								v179 = cgt_r(a3, splat(0u32 as u32));
								v182 = and_r(v179, ceq_r(v178, a3));
								v183 = and_r(v176, v182);
								v184 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((fp as u64).wrapping_add(12288)).wrapping_add(0) as *const u32).add(4 * r))));
								v185 = bsl_r(v183, v184, v112);
								v186 = bsl_r(v183, v113, v114);
								v188 = bsl_r(v156, add_r(v113, splat(1u32 as u32)), v113);
								v189 = bic_r(v156, v77);
								v190 = any(&v189);
								if v190 {
									v193 = i468f532b8667cdb1(cx, fp.wrapping_add(20480), v189, a0, v87, v89, v169, v164, v168);
									{ let v = v193; { let o: R<2> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(12288)).wrapping_add(0) as *const u32).add(4 * r)))); let w: R<2> = bsl_r(v189, v, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(12288)).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } }
									(v107, v108, v109, v110, v111, v112, v113, v114) = (v189, v164, v168, v169, v178, v185, v188, v186);
									continue 'l6;
								} else {
									(v117, v118, v119, v120) = (v178, v186, v188, v185);
									break 'b11;
								}
							} else {
								(v117, v118, v119, v120) = (v111, v114, v113, v112);
								break 'b11;
							}
						} else {
							(v117, v118, v119, v120) = (v111, v114, v113, v112);
							break 'b11;
						}
					}
					'b18: {
						v121 = ceq_r(v92, R([vdupq_n_u32(0); 2]));
						v124 = and_r(v121, ceq_r(a3, add_r(v117, splat(1u32 as u32))));
						v125 = ((-1i64 as i32) as i64);
						v126 = if688c3b710947596(cx, fp.wrapping_add(20480), v78, a0, v87, v89, splat64(v125 as u64), splat64(v125 as u64));
						v129 = add64(a1, cat_w(add_r(a4, splat(0u32 as u32)), R([vdupq_n_u32(0); 2])));
						sta_u32_o(v129, v78, (lo::<2, 4>(v87)));
						v134 = add64(a1, cat_w(add_r(a4, splat(4u32 as u32)), R([vdupq_n_u32(0); 2])));
						sta_u32_o(v134, v78, (lo::<2, 4>(v89)));
						v139 = add64(a1, cat_w(add_r(a4, splat(8u32 as u32)), R([vdupq_n_u32(0); 2])));
						v140 = lo::<2, 4>(v91);
						sta_u32_o(v139, v78, v140);
						v144 = add64(a1, cat_w(add_r(a4, splat(12u32 as u32)), R([vdupq_n_u32(0); 2])));
						v145 = add64(a0, splat64(204u64 as u64));
						v146 = lda_u32(v145, v78);
						v148 = ceq_r(v146, splat(4294967295u32 as u32));
						v149 = and_r(v78, v148);
						v150 = bic_r(v78, v149);
						v151 = any(&v150);
						if v151 {
							'b19: {
								v197 = lda_u32(v145, v150);
								v198 = (words2(v197)[first(&v150) & 7] as u32);
								v199 = i307faa14147afc14(cx, fp.wrapping_add(28672), v150, a0, v198, 0u32, v87);
								v201 = ceq_r(v199, splat(4294967295u32 as u32));
								v202 = bic_r(v150, v201);
								v203 = any(&v202);
								if v203 {
									v253 = lda_u32(v145, v202);
									v254 = if4d246773a9775bb(cx, fp.wrapping_add(28672), v202, a0, v253, v199, splat(1u32 as u32));
									v256 = bsl_r(v202, (lo::<2, 4>(v254)), splat(4294967295u32 as u32));
									v259 = v256;
									break 'b19;
								} else {
									v259 = splat(4294967295u32 as u32);
									break 'b19;
								}
							}
							v260 = bsl_r(v150, v259, splat(4294967295u32 as u32));
							v206 = v260;
							break 'b18;
						} else {
							v206 = splat(4294967295u32 as u32);
							break 'b18;
						}
					}
					'b23: {
						sta_u32_o(v144, v78, v206);
						sta_u32_o(add64(a1, cat_w(add_r(a4, splat(16u32 as u32)), R([vdupq_n_u32(0); 2]))), v78, v118);
						v214 = add64(a1, cat_w(add_r(a4, splat(20u32 as u32)), R([vdupq_n_u32(0); 2])));
						v215 = v92;
						v216 = bic_r(v78, v215);
						v217 = v124;
						v218 = bic_r(v216, v217);
						sta_u32_o(v214, v78, bsl_r(v216, bsl_r(v218, splat(1u32 as u32), splat(2u32 as u32)), splat(0u32 as u32)));
						v224 = add64(a1, cat_w(add_r(a4, splat(24u32 as u32)), R([vdupq_n_u32(0); 2])));
						v225 = bic_r(v78, v217);
						sta_u32_o(v224, v78, add_r(v119, bsl_r(v225, splat(0u32 as u32), splat(1u32 as u32))));
						v231 = add64(a1, cat_w(add_r(a4, splat(28u32 as u32)), R([vdupq_n_u32(0); 2])));
						sta_u32(v231, v78, splat(0u32 as u32));
						sta_u32_o(add64(a1, cat_w(add_r(a4, splat(32u32 as u32)), R([vdupq_n_u32(0); 2]))), v78, v126);
						sta_u32_o(add64(a1, cat_w(add_r(a4, splat(36u32 as u32)), R([vdupq_n_u32(0); 2]))), v78, a2);
						sta_u32_o(add64(a1, cat_w(add_r(a4, splat(40u32 as u32)), R([vdupq_n_u32(0); 2]))), v78, a3);
						sta_u32_o(add64(a1, cat_w(add_r(a4, splat(44u32 as u32)), R([vdupq_n_u32(0); 2]))), v78, splat(0u32 as u32));
						{ let v = splat(0u32 as u32); { let o: R<2> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(12288)).wrapping_add(0) as *const u32).add(4 * r)))); let w: R<2> = bsl_r(v78, v, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(12288)).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } }
						v250 = and_r(v78, v217);
						v251 = any(&v250);
						if v251 {
							sta_u32_o(add64(a1, cat_w(add_r(a4, splat(48u32 as u32)), R([vdupq_n_u32(0); 2]))), v250, splat(7u32 as u32));
							sta_u32_o(add64(a1, cat_w(add_r(a4, splat(52u32 as u32)), R([vdupq_n_u32(0); 2]))), v250, v140);
							sta_u32_o(add64(a1, cat_w(add_r(a4, splat(56u32 as u32)), R([vdupq_n_u32(0); 2]))), v250, v126);
							sta_u32_o(add64(a1, cat_w(add_r(a4, splat(60u32 as u32)), R([vdupq_n_u32(0); 2]))), v250, splat(511u32 as u32));
							sta_u32_o(add64(a1, cat_w(add_r(a4, splat(64u32 as u32)), R([vdupq_n_u32(0); 2]))), v250, splat(4294967295u32 as u32));
							sta_u32_o(add64(a1, cat_w(add_r(a4, splat(68u32 as u32)), R([vdupq_n_u32(0); 2]))), v250, splat(4294967295u32 as u32));
							sta_u32_o(add64(a1, cat_w(add_r(a4, splat(72u32 as u32)), R([vdupq_n_u32(0); 2]))), v250, splat(0u32 as u32));
							(v299, v300, v301, v302, v303) = (v250, 0u32, splat(0u32 as u32), v77, splat(0u32 as u32));
							'l22: loop {
								'b30: {
									v304 = any(&v299);
									if v304 {
										v313 = clt_r(splat(v300 as u32), v126);
										v314 = and_r(v299, v313);
										v315 = any(&v314);
										if v315 {
											'b40: {
												v319 = i488b958826b7d415(cx, fp.wrapping_add(20480), v314, a0, v87, v89, splat64(v125 as u64), splat64(v125 as u64), splat64(((v300 as i64)) as u64));
												v321 = ceq_r(v319, splat(4294967295u32 as u32));
												v322 = and_r(v314, v321);
												v323 = bsl_r(v322, splat(8u32 as u32), v301);
												v324 = orr_r(v302, v322);
												v325 = bic_r(v314, v324);
												v326 = any(&v325);
												if v326 {
													'b46: {
														v329 = cat_w(v319, R([vdupq_n_u32(0); 2]));
														v330 = fla((fp as u64).wrapping_add(13824), 8);
														v331 = ib5ef9ab0b0151809(cx, fp.wrapping_add(20480), v325, a0, v87, v329, v330);
														v333 = 20u32.wrapping_add(4u32.wrapping_mul(v300));
														v337 = add64(a1, cat_w(add_r(a4, splat(4u32.wrapping_mul(v333) as u32)), R([vdupq_n_u32(0); 2])));
														sta_u32(v337, v325, splat(0u32 as u32));
														v340 = ceq_r(v331, splat(1u32 as u32));
														v341 = and_r(v325, v340);
														v342 = bic_r(v325, v340);
														v343 = any(&v341);
														if v343 {
															v352 = ld64n((fp as u64).wrapping_add(13824) as u64);
															v353 = i0978926a3f0b12c5(cx, fp.wrapping_add(20480), v341, a1, a4, splat(v333 as u32), v352);
															v355 = cne_r(v353, splat(4294967295u32 as u32));
															v356 = and_r(v341, v355);
															v357 = bic_r(v341, v355);
															v358 = bsl_r(v356, splat(3u32 as u32), v331);
															v364 = lda_u32(add64(a1, cat_w(add_r(a4, mul_r(splat(4u32 as u32), add_r(v353, splat(1u32 as u32)))), R([vdupq_n_u32(0); 2]))), v356);
															v365 = bsl_r(v356, v364, splat(0u32 as u32));
															v366 = any(&v357);
															if v366 {
																v387 = bsl_r(v357, splat(((65024u32 | v300.wrapping_shl(16u32 as u32))) as u32), v365);
																(v369, v370) = (v358, v387);
																break 'b46;
															} else {
																(v369, v370) = (v358, v365);
																break 'b46;
															}
														} else {
															(v369, v370) = (v331, splat(0u32 as u32));
															break 'b46;
														}
													}
													v372 = ceq_r(v369, splat(6u32 as u32));
													v373 = and_r(v342, v372);
													v374 = bic_r(v342, v372);
													v375 = bsl_r(v373, splat(6u32 as u32), v323);
													v376 = orr_r(v324, v373);
													v378 = ceq_r(v369, splat(0u32 as u32));
													v379 = and_r(v374, v378);
													v380 = bsl_r(v379, splat(8u32 as u32), v375);
													v381 = orr_r(v376, v379);
													v382 = bic_r(v325, v381);
													v383 = any(&v382);
													if v383 {
														v390 = ceq_r(v369, splat(4u32 as u32));
														v393 = orr_r(v390, ceq_r(v369, splat(5u32 as u32)));
														v394 = and_r(v382, v393);
														v397 = bsl_r(v394, orr_r(v303, splat(1u32.wrapping_shl(v300 as u32) as u32)), v303);
														sta_u32(v337, v382, v369);
														sta_u32(add64(a1, cat_w(add_r(a4, splat(4u32.wrapping_mul(v333.wrapping_add(1u32)) as u32)), R([vdupq_n_u32(0); 2]))), v382, v370);
														v409 = add64(a1, cat_w(add_r(a4, splat(4u32.wrapping_mul(v333.wrapping_add(2u32)) as u32)), R([vdupq_n_u32(0); 2])));
														v410 = ld64n((fp as u64).wrapping_add(13824) as u64);
														sta_u32(v409, v382, (lo::<2, 4>(v410)));
														v417 = add64(a1, cat_w(add_r(a4, splat(4u32.wrapping_mul(v333.wrapping_add(3u32)) as u32)), R([vdupq_n_u32(0); 2])));
														v418 = ld64n((fp as u64).wrapping_add(13824) as u64);
														sta_u32(v417, v382, (lo::<2, 4>(shr64(v418, (32u64 as u32) % 64))));
														(v346, v347, v348) = (v381, v380, v397);
														break 'b40;
													} else {
														(v346, v347, v348) = (v381, v380, v303);
														break 'b40;
													}
												} else {
													(v346, v347, v348) = (v324, v323, v303);
													break 'b40;
												}
											}
											v349 = bic_r(v314, v346);
											v350 = any(&v349);
											if v350 {
												v425 = v300.wrapping_add(1u32);
												(v299, v300, v301, v302, v303) = (v349, v425, v347, v346, v348);
												continue 'l22;
											} else {
												(v306, v307, v308) = (v346, v348, v347);
												break 'b30;
											}
										} else {
											(v306, v307, v308) = (v302, v303, v301);
											break 'b30;
										}
									} else {
										(v306, v307, v308) = (v302, v303, v301);
										break 'b30;
									}
								}
								v309 = bic_r(v250, v306);
								v310 = any(&v309);
								if v310 {
									sta_u32_o(add64(a1, cat_w(add_r(a4, splat(76u32 as u32)), R([vdupq_n_u32(0); 2]))), v309, v307);
									v435 = bsl_r(v309, add_r(splat(12u32 as u32), add_r(splat(8u32 as u32), mul_r(splat(4u32 as u32), v126))), splat(12u32 as u32));
									{ let v = splat(1u32 as u32); { let o: R<2> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(12288)).wrapping_add(0) as *const u32).add(4 * r)))); let w: R<2> = bsl_r(v309, v, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(12288)).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } }
									v437 = bsl_r(v309, splat(if false { u32::MAX } else { 0 }), splat(if true { u32::MAX } else { 0 }));
									(v292, v293, v294, v295) = (v306, v435, v308, v437);
									break 'b23;
								} else {
									(v292, v293, v294, v295) = (v306, splat(12u32 as u32), v308, splat(if true { u32::MAX } else { 0 }));
									break 'b23;
								}
							}
						} else {
							(v292, v293, v294, v295) = (v77, splat(12u32 as u32), splat(0u32 as u32), splat(if true { u32::MAX } else { 0 }));
							break 'b23;
						}
					}
					v296 = bic_r(v78, v292);
					v297 = any(&v296);
					if v297 {
						(v442, v443, v444, v445, v446, v447, v448, v449, v450) = (v296, 0u32, splat64(0u64 as u64), v293, v292, v294, splat(v36 as u32), splat(v36 as u32), v295);
						'l31: loop {
							'b43: {
								v451 = any(&v442);
								if v451 {
									v460 = clt_r(splat(v443 as u32), v119);
									v461 = and_r(v442, v460);
									v462 = any(&v461);
									if v462 {
										'b55: {
											v465 = (v443 == 0u32);
											if v465 {
												v469 = bsl_r(v461, cne_r(v120, splat(4294967295u32 as u32)), splat(if v465 { u32::MAX } else { 0 }));
												v472 = v469;
												break 'b55;
											} else {
												v472 = splat(if v465 { u32::MAX } else { 0 });
												break 'b55;
											}
										}
										'b63: {
											v473 = v472;
											v474 = and_r(v461, v473);
											v475 = bic_r(v461, v473);
											v476 = bsl_r(v474, v118, splat(4294967295u32 as u32));
											v477 = any(&v475);
											if v477 {
												'b66: {
													v479 = (v443 > 0u32);
													if v479 {
														v510 = splat(if v479 { u32::MAX } else { 0 });
														break 'b66;
													} else {
														v508 = bsl_r(v475, cne_r(v120, splat(4294967295u32 as u32)), splat(if v479 { u32::MAX } else { 0 }));
														v510 = v508;
														break 'b66;
													}
												}
												v511 = orr_r(v510, v124);
												(v513, v514, v515) = (v475, 0u32, v476);
												'l70: loop {
													'b83: {
														v516 = any(&v513);
														if v516 {
															v522 = clt_r(splat(v514 as u32), v119);
															v526 = and_r(and_r(v522, ceq_r(v515, splat(4294967295u32 as u32))), v511);
															v527 = and_r(v513, v526);
															v528 = any(&v527);
															if v528 {
																'b100: {
																	v531 = (v514 as u64);
																	v534 = eq64(and_r(shr64(v444, (v531 as u32) % 64), splat64(1u64 as u64)), splat64(0u64 as u64));
																	v535 = v534;
																	v536 = and_r(v527, v535);
																	v537 = any(&v536);
																	if v537 {
																		v540 = ia27d1b28e01b48fb(cx, fp.wrapping_add(20480), v536, a0, v87, v89, splat(v514 as u32));
																		v541 = i1ed7ed7a7c51ba73(cx, fp.wrapping_add(20480), v536, a0, a1, a4, v445, v87, v89, v540, v92, v124, v91);
																		v542 = bsl_r(v536, v541, v534);
																		v545 = v542;
																		break 'b100;
																	} else {
																		v545 = v534;
																		break 'b100;
																	}
																}
																v546 = v545;
																v547 = and_r(v527, v546);
																v548 = bsl_r(v547, splat(v514 as u32), v515);
																v549 = bic_r(v527, v446);
																v550 = any(&v549);
																if v550 {
																	v552 = v514.wrapping_add(1u32);
																	(v513, v514, v515) = (v549, v552, v548);
																	continue 'l70;
																} else {
																	v518 = v548;
																	break 'b83;
																}
															} else {
																v518 = v515;
																break 'b83;
															}
														} else {
															v518 = v515;
															break 'b83;
														}
													}
													v519 = bic_r(v475, v446);
													v520 = cne_r(v518, splat(4294967295u32 as u32));
													(v555, v556, v557) = (v519, 0u32, v518);
													'l93: loop {
														'b111: {
															v558 = any(&v555);
															if v558 {
																v569 = clt_r(splat(v556 as u32), v119);
																v572 = and_r(v569, ceq_r(v557, splat(4294967295u32 as u32)));
																v573 = and_r(v555, v572);
																v574 = any(&v573);
																if v574 {
																	v577 = (v556 as u64);
																	v581 = eq64(and_r(shr64(v444, (v577 as u32) % 64), splat64(1u64 as u64)), splat64(0u64 as u64));
																	v582 = and_r(v573, v581);
																	v583 = bsl_r(v582, splat(v556 as u32), v557);
																	v584 = bic_r(v573, v446);
																	v585 = any(&v584);
																	if v585 {
																		v588 = v556.wrapping_add(1u32);
																		(v555, v556, v557) = (v584, v588, v583);
																		continue 'l93;
																	} else {
																		v560 = v583;
																		break 'b111;
																	}
																} else {
																	v560 = v557;
																	break 'b111;
																}
															} else {
																v560 = v557;
																break 'b111;
															}
														}
														v562 = and_r(cne_r(v560, splat(4294967295u32 as u32)), splat(if a7 { u32::MAX } else { 0 }));
														v565 = and_r(v562, ceq_r(v520, R([vdupq_n_u32(0); 2])));
														v566 = and_r(v519, v565);
														v567 = any(&v566);
														if v567 {
															v591 = add64(a0, splat64(180u64 as u64));
															v592 = lda_u32(v591, v566);
															v593 = ia27d1b28e01b48fb(cx, fp.wrapping_add(20480), v566, a0, v87, v89, v560);
															v594 = if4d246773a9775bb(cx, fp.wrapping_add(20480), v566, a0, v592, v593, splat(4u32 as u32));
															v595 = ne64(v594, v95);
															v597 = and_r(v595, ne64(v594, v98));
															v600 = and_r(v597, ne64(v594, v101));
															v601 = and_r(v566, v600);
															v602 = any(&v601);
															if v602 {
																v605 = bsl_r(v601, splat(4294967295u32 as u32), v560);
																(v608, v609, v610) = (v601, 0u32, v605);
																'l129: loop {
																	v611 = any(&v608);
																	if v611 {
																		'b147: {
																			v613 = (v609 < 64u32);
																			if v613 {
																				v617 = bsl_r(v608, ceq_r(v610, splat(4294967295u32 as u32)), splat(if v613 { u32::MAX } else { 0 }));
																				v620 = v617;
																				break 'b147;
																			} else {
																				v620 = splat(if v613 { u32::MAX } else { 0 });
																				break 'b147;
																			}
																		}
																		v621 = v620;
																		v622 = and_r(v608, v621);
																		v623 = any(&v622);
																		if v623 {
																			'b164: {
																				v628 = lda_u8(add64(a5, cat_w(add_r(a6, splat(v609 as u32)), R([vdupq_n_u32(0); 2]))), v622);
																				v629 = v628;
																				v630 = clt_r(v629, v119);
																				v631 = v630;
																				v632 = and_r(v622, v631);
																				v633 = bic_r(v622, v631);
																				v634 = any(&v632);
																				if v634 {
																					v637 = lda_u32(v591, v632);
																					v638 = ia27d1b28e01b48fb(cx, fp.wrapping_add(20480), v632, a0, v87, v89, v629);
																					v639 = if4d246773a9775bb(cx, fp.wrapping_add(20480), v632, a0, v637, v638, splat(4u32 as u32));
																					v642 = v639;
																					break 'b164;
																				} else {
																					v642 = splat64(v42 as u64);
																					break 'b164;
																				}
																			}
																			v643 = bsl_w(v633, v95, v642);
																			v648 = and_r(v630, eq64(and_r(shrv64(v444, and_r(lo::<2, 4>(cat_w(v628, R([vdupq_n_u32(0); 2]))), splat(63))), splat64(1u64 as u64)), splat64(0u64 as u64)));
																			v650 = and_r(v648, ne64(v643, v95));
																			v652 = and_r(v650, ne64(v643, v98));
																			v655 = and_r(v652, ne64(v643, v101));
																			v656 = and_r(v622, v655);
																			v657 = bsl_r(v656, v629, v610);
																			v658 = bic_r(v622, v446);
																			v659 = any(&v658);
																			if v659 {
																				v661 = v609.wrapping_add(1u32);
																				(v608, v609, v610) = (v658, v661, v657);
																				continue 'l129;
																			} else {
																				v482 = v657;
																				break 'b63;
																			}
																		} else {
																			v482 = v610;
																			break 'b63;
																		}
																	} else {
																		v482 = v610;
																		break 'b63;
																	}
																}
															} else {
																v482 = v560;
																break 'b63;
															}
														} else {
															v482 = v560;
															break 'b63;
														}
													}
												}
											} else {
												v482 = v476;
												break 'b63;
											}
										}
										'b71: {
											v486 = bsl_w(v461, orr_r(v444, shlv64(splat64(1u64 as u64), and_r(lo::<2, 4>(cat_w(v482, R([vdupq_n_u32(0); 2]))), splat(63)))), v444);
											v487 = ia27d1b28e01b48fb(cx, fp.wrapping_add(20480), v461, a0, v87, v89, v482);
											v488 = fla((fp as u64).wrapping_add(13824), 8);
											v489 = add64(a0, splat64(180u64 as u64));
											v490 = lda_u32(v489, v461);
											v491 = if4d246773a9775bb(cx, fp.wrapping_add(28160), v461, a0, v490, v487, splat(2u32 as u32));
											stj_u64(v461, v491, |j| (((fp as u64).wrapping_add(13824)).wrapping_add(j as u64 * 8)) as *mut u8);
											v493 = lda_u32(v489, v461);
											v494 = if4d246773a9775bb(cx, fp.wrapping_add(28160), v461, a0, v493, v487, splat(3u32 as u32));
											v495 = lda_u32(v489, v461);
											v496 = if4d246773a9775bb(cx, fp.wrapping_add(20480), v461, a0, v495, v487, splat(4u32 as u32));
											v497 = lda_u32(v489, v461);
											v498 = if4d246773a9775bb(cx, fp.wrapping_add(20480), v461, a0, v497, v487, splat(5u32 as u32));
											v499 = ld64n((fp as u64).wrapping_add(13824) as u64);
											v500 = if688c3b710947596(cx, fp.wrapping_add(20480), v461, a0, v87, v89, v499, v494);
											v502 = eq64(v496, v101);
											v503 = and_r(v461, v502);
											v504 = any(&v503);
											if v504 {
												v664 = fla((fp as u64).wrapping_add(15104), 4);
												v1522 = (fp as u64).wrapping_add(15104);
												{ let v = v445; { let o: R<2> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(15104)).wrapping_add(0) as *const u32).add(4 * r)))); let w: R<2> = bsl_r(v503, v, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(15104)).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } }
												v666 = i058d902c6deb9581(cx, fp.wrapping_add(20480), v503, a0, a1, a4, v445, v87, v89, v487, v1521, v1522);
												v668 = cne_r(v666, splat(0u32 as u32));
												v669 = and_r(v503, v668);
												v670 = bsl_r(v669, v666, v447);
												v671 = orr_r(v446, v669);
												v672 = bic_r(v503, v671);
												v673 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((fp as u64).wrapping_add(15104)).wrapping_add(0) as *const u32).add(4 * r))));
												v674 = bsl_r(v672, v673, v445);
												(v677, v678, v679, v680) = (v672, v671, v674, v670);
												break 'b71;
											} else {
												(v677, v678, v679, v680) = (v33, v446, v445, v447);
												break 'b71;
											}
										}
										'b86: {
											v681 = bic_r(v461, v677);
											v682 = bic_r(v681, v678);
											v683 = any(&v682);
											if v683 {
												'b94: {
													if v465 {
														v697 = bsl_r(v682, cne_r(v120, splat(4294967295u32 as u32)), splat(if v465 { u32::MAX } else { 0 }));
														v700 = v697;
														break 'b94;
													} else {
														v700 = splat(if v465 { u32::MAX } else { 0 });
														break 'b94;
													}
												}
												v701 = ceq_r(v120, splat(4294967295u32 as u32));
												v702 = eq64(v496, v95);
												v704 = orr_r(v701, v702);
												v705 = bic_r(v682, v704);
												v706 = v700;
												v707 = bic_r(v705, v706);
												v709 = clt_r(v482, v118);
												v710 = bic_r(v707, v709);
												v713 = bsl_r(v705, bsl_r(v707, bsl_r(v710, splat(3u32 as u32), splat(4u32 as u32)), splat(2u32 as u32)), splat(0u32 as u32));
												(v715, v716, v717, v718, v719, v720, v721) = (v682, 0u32, v680, v678, splat(if false { u32::MAX } else { 0 }), splat(if false { u32::MAX } else { 0 }), v448);
												'l103: loop {
													'b122: {
														v722 = any(&v715);
														if v722 {
															v733 = clt_r(splat(v716 as u32), v500);
															v734 = and_r(v715, v733);
															v735 = any(&v734);
															if v735 {
																'b132: {
																	v738 = ld64n((fp as u64).wrapping_add(13824) as u64);
																	v740 = i488b958826b7d415(cx, fp.wrapping_add(20480), v734, a0, v87, v89, v738, v494, splat64(((v716 as i64)) as u64));
																	v742 = ceq_r(v740, splat(4294967295u32 as u32));
																	v743 = and_r(v734, v742);
																	v744 = bsl_r(v743, splat(8u32 as u32), v717);
																	v745 = orr_r(v718, v743);
																	v746 = bic_r(v734, v745);
																	v747 = any(&v746);
																	if v747 {
																		v750 = cat_w(v740, R([vdupq_n_u32(0); 2]));
																		v751 = fla((fp as u64).wrapping_add(16640), 8);
																		v752 = ib5ef9ab0b0151809(cx, fp.wrapping_add(20480), v746, a0, v87, v750, v751);
																		v754 = ceq_r(v752, splat(0u32 as u32));
																		v755 = and_r(v746, v754);
																		v756 = bsl_r(v755, splat(8u32 as u32), v744);
																		v757 = orr_r(v745, v755);
																		v758 = bic_r(v746, v757);
																		v759 = any(&v758);
																		if v759 {
																			'b144: {
																				v769 = ceq_r(v752, splat(1u32 as u32));
																				v770 = v769;
																				v771 = and_r(v758, v770);
																				v772 = any(&v771);
																				if v772 {
																					v775 = ld64n((fp as u64).wrapping_add(16640) as u64);
																					v776 = i0978926a3f0b12c5(cx, fp.wrapping_add(20480), v771, a1, a4, v679, v775);
																					v778 = bsl_r(v771, ceq_r(v776, splat(4294967295u32 as u32)), v769);
																					v781 = v778;
																					break 'b144;
																				} else {
																					v781 = v769;
																					break 'b144;
																				}
																			}
																			v782 = v781;
																			v783 = and_r(v758, v782);
																			v784 = bsl_r(v783, splat(if true { u32::MAX } else { 0 }), v719);
																			v786 = ceq_r(v752, splat(6u32 as u32));
																			v787 = and_r(v758, v786);
																			v788 = bsl_r(v787, splat(if true { u32::MAX } else { 0 }), v720);
																			(v762, v763, v764, v765) = (v757, v756, v784, v788);
																			break 'b132;
																		} else {
																			(v762, v763, v764, v765) = (v757, v756, v719, v720);
																			break 'b132;
																		}
																	} else {
																		(v762, v763, v764, v765) = (v745, v744, v719, v720);
																		break 'b132;
																	}
																}
																v766 = bic_r(v734, v762);
																v767 = any(&v766);
																if v767 {
																	v790 = v716.wrapping_add(1u32);
																	(v715, v716, v717, v718, v719, v720, v721) = (v766, v790, v763, v762, v764, v765, v740);
																	continue 'l103;
																} else {
																	(v724, v725, v726, v727, v728) = (v762, v763, v764, v765, v740);
																	break 'b122;
																}
															} else {
																(v724, v725, v726, v727, v728) = (v718, v717, v719, v720, v721);
																break 'b122;
															}
														} else {
															(v724, v725, v726, v727, v728) = (v718, v717, v719, v720, v721);
															break 'b122;
														}
													}
													v729 = bic_r(v682, v724);
													v730 = any(&v729);
													if v730 {
														'b141: {
															v793 = v702;
															v794 = bic_r(v729, v793);
															v795 = any(&v794);
															if v795 {
																v798 = i6608ffbe68efb8e6(cx, fp.wrapping_add(20480), v794, a1, v498, v500);
																v799 = bsl_r(v794, v798, splat(4294967295u32 as u32));
																v802 = v799;
																break 'b141;
															} else {
																v802 = splat(4294967295u32 as u32);
																break 'b141;
															}
														}
														'b149: {
															v803 = and_r(v729, v793);
															v804 = any(&v803);
															if v804 {
																(v813, v814, v815) = (v803, 0u32, splat(4294967295u32 as u32));
																'l148: loop {
																	'b160: {
																		v816 = any(&v813);
																		if v816 {
																			'b165: {
																				v837 = (v814 < 6u32);
																				if v837 {
																					v841 = bsl_r(v813, ceq_r(v815, splat(4294967295u32 as u32)), splat(if v837 { u32::MAX } else { 0 }));
																					v844 = v841;
																					break 'b165;
																				} else {
																					v844 = splat(if v837 { u32::MAX } else { 0 });
																					break 'b165;
																				}
																			}
																			v845 = v844;
																			v846 = and_r(v813, v845);
																			v847 = any(&v846);
																			if v847 {
																				'b187: {
																					v853 = add64(a1, splat64(((320u32.wrapping_add(4u32.wrapping_mul(7u32.wrapping_add(v814))) as u64)) as u64));
																					v854 = lda_u32(v853, v846);
																					v856 = ne64(cat_w(v854, R([vdupq_n_u32(0); 2])), splat64((0i64 as i64) as u64));
																					v857 = v856;
																					v858 = and_r(v846, v857);
																					v859 = any(&v858);
																					if v859 {
																						v862 = lda_u32(v853, v858);
																						v865 = bsl_r(v858, eq64(cat_w(v862, R([vdupq_n_u32(0); 2])), v498), v856);
																						v868 = v865;
																						break 'b187;
																					} else {
																						v868 = v856;
																						break 'b187;
																					}
																				}
																				v869 = v868;
																				v870 = and_r(v846, v869);
																				v871 = bsl_r(v870, splat(v814 as u32), v815);
																				v872 = bic_r(v846, v724);
																				v873 = any(&v872);
																				if v873 {
																					v875 = v814.wrapping_add(1u32);
																					(v813, v814, v815) = (v872, v875, v871);
																					continue 'l148;
																				} else {
																					v818 = v871;
																					break 'b160;
																				}
																			} else {
																				v818 = v815;
																				break 'b160;
																			}
																		} else {
																			v818 = v815;
																			break 'b160;
																		}
																	}
																	v819 = bic_r(v803, v724);
																	v821 = ceq_r(v818, splat(4294967295u32 as u32));
																	v822 = and_r(v819, v821);
																	v823 = bsl_r(v822, splat(7u32 as u32), v725);
																	v824 = orr_r(v724, v822);
																	v825 = bic_r(v819, v677);
																	v826 = bic_r(v825, v824);
																	v828 = orr_r(v726, v727);
																	v829 = and_r(v826, v828);
																	v830 = bsl_r(v829, splat(5u32 as u32), v823);
																	v831 = orr_r(v824, v829);
																	v832 = bic_r(v826, v677);
																	v833 = bic_r(v832, v831);
																	v834 = bsl_r(v833, splat(5u32 as u32), v728);
																	v835 = bsl_r(v833, v818, v449);
																	(v808, v809, v810, v811) = (v830, v831, v834, v835);
																	break 'b149;
																}
															} else {
																(v808, v809, v810, v811) = (v725, v724, v728, v449);
																break 'b149;
															}
														}
														'b163: {
															if v795 {
																v879 = eq64(v496, v98);
																v880 = and_r(v794, v879);
																v881 = bic_r(v794, v879);
																v884 = and_r(ceq_r(v700, R([vdupq_n_u32(0); 2])), v726);
																v885 = and_r(v880, v884);
																v886 = bsl_r(v885, splat(4u32 as u32), v808);
																v887 = orr_r(v809, v885);
																v888 = bic_r(v880, v677);
																v889 = bic_r(v888, v887);
																v890 = bic_r(v889, v706);
																v892 = bsl_r(v889, bsl_r(v890, splat(4u32 as u32), splat(1u32 as u32)), v810);
																v894 = ceq_r(v802, splat(4294967295u32 as u32));
																v895 = bic_r(v889, v894);
																v897 = bsl_r(v889, bsl_r(v895, v802, splat(255u32 as u32)), v811);
																v898 = bsl_r(v889, splat(1u32 as u32), splat(0u32 as u32));
																v899 = any(&v881);
																if v899 {
																	'b176: {
																		v911 = and_r(v727, v121);
																		v914 = orr_r(v726, and_r(v911, ceq_r(v124, R([vdupq_n_u32(0); 2]))));
																		v915 = v914;
																		v916 = bic_r(v881, v915);
																		v917 = any(&v916);
																		if v917 {
																			'b183: {
																				v920 = v121;
																				v921 = and_r(v916, v920);
																				v922 = any(&v921);
																				if v922 {
																					'b188: {
																						v939 = eq64(v498, v91);
																						v940 = v939;
																						v941 = bic_r(v921, v940);
																						v942 = any(&v941);
																						if v942 {
																							v948 = i10fe2fcff74bd70e(cx, fp.wrapping_add(20480), v941, a0, v498);
																							v949 = bsl_r(v941, v948, v939);
																							v952 = v949;
																							break 'b188;
																						} else {
																							v952 = v939;
																							break 'b188;
																						}
																					}
																					v953 = bsl_r(v921, v952, v121);
																					v945 = v953;
																					break 'b183;
																				} else {
																					v945 = v121;
																					break 'b183;
																				}
																			}
																			v946 = bsl_r(v916, v945, v914);
																			v925 = v946;
																			break 'b176;
																		} else {
																			v925 = v914;
																			break 'b176;
																		}
																	}
																	v928 = orr_r(v700, and_r(v925, v450));
																	v929 = bic_r(v881, v928);
																	v930 = v925;
																	v931 = bic_r(v929, v930);
																	v934 = bsl_r(v881, bsl_r(v929, bsl_r(v931, splat(3u32 as u32), splat(2u32 as u32)), splat(1u32 as u32)), v892);
																	v935 = bic_r(v881, v894);
																	v937 = bsl_r(v881, bsl_r(v935, v802, splat(255u32 as u32)), v897);
																	(v902, v903, v904, v905, v906) = (v887, v934, v937, v898, v886);
																	break 'b163;
																} else {
																	(v902, v903, v904, v905, v906) = (v887, v892, v897, v898, v886);
																	break 'b163;
																}
															} else {
																(v902, v903, v904, v905, v906) = (v809, v810, v811, splat(0u32 as u32), v808);
																break 'b163;
															}
														}
														v907 = bic_r(v729, v677);
														v908 = bic_r(v907, v902);
														v909 = any(&v908);
														if v909 {
															'b186: {
																v955 = ceq_r(v903, splat(1u32 as u32));
																v958 = orr_r(v955, ceq_r(v903, splat(2u32 as u32)));
																v959 = and_r(v908, v958);
																v960 = any(&v959);
																if v960 {
																	'b189: {
																		v964 = ceq_r(v802, splat(4294967295u32 as u32));
																		v965 = bic_r(v959, v964);
																		v966 = any(&v965);
																		if v966 {
																			v1022 = ceq_r(v802, splat(2u32 as u32));
																			v1023 = bic_r(v965, v1022);
																			v1025 = ceq_r(v802, splat(3u32 as u32));
																			v1026 = bic_r(v1023, v1025);
																			v1028 = ceq_r(v802, splat(6u32 as u32));
																			v1029 = bic_r(v1026, v1028);
																			v1033 = bsl_r(v965, bsl_r(v1023, bsl_r(v1026, bsl_r(v1029, splat(1u32 as u32), splat(4294967295u32 as u32)), splat(2u32 as u32)), splat(3u32 as u32)), splat(4294967295u32 as u32));
																			v1036 = v1033;
																			break 'b189;
																		} else {
																			v1036 = splat(4294967295u32 as u32);
																			break 'b189;
																		}
																	}
																	'b199: {
																		v1038 = cne_r(v1036, splat(4294967295u32 as u32));
																		v1039 = and_r(v959, v1038);
																		v1040 = any(&v1039);
																		if v1040 {
																			'b203: {
																				v1042 = ld64n((fp as u64).wrapping_add(13824) as u64);
																				v1044 = i488b958826b7d415(cx, fp.wrapping_add(20480), v1039, a0, v87, v89, v1042, v494, cat_w(v1036, R([vdupq_n_u32(0); 2])));
																				v1045 = cne_r(v1044, splat(4294967295u32 as u32));
																				v1046 = v1045;
																				v1047 = and_r(v1039, v1046);
																				v1048 = any(&v1047);
																				if v1048 {
																					v1058 = cat_w(v1044, R([vdupq_n_u32(0); 2]));
																					v1059 = fla((fp as u64).wrapping_add(18432), 8);
																					v1060 = ib5ef9ab0b0151809(cx, fp.wrapping_add(20480), v1047, a0, v87, v1058, v1059);
																					v1062 = bsl_r(v1047, ceq_r(v1060, splat(1u32 as u32)), v1045);
																					v1065 = v1062;
																					break 'b203;
																				} else {
																					v1065 = v1045;
																					break 'b203;
																				}
																			}
																			v1066 = v1065;
																			v1067 = and_r(v1039, v1066);
																			v1068 = any(&v1067);
																			if v1068 {
																				v1070 = fla((fp as u64).wrapping_add(18432), 8);
																				v1071 = ld64n((fp as u64).wrapping_add(18432) as u64);
																				v1072 = i0978926a3f0b12c5(cx, fp.wrapping_add(20480), v1067, a1, a4, v679, v1071);
																				v1074 = cne_r(v1072, splat(4294967295u32 as u32));
																				v1075 = and_r(v1067, v1074);
																				v1076 = any(&v1075);
																				if v1076 {
																					'b224: {
																						v1084 = lda_u32(add64(a1, cat_w(add_r(a4, mul_r(splat(4u32 as u32), add_r(v1072, splat(1u32 as u32)))), R([vdupq_n_u32(0); 2]))), v1075);
																						v1086 = and_r(R(core::array::from_fn(|r| vshlq_u32(v1084.0[r], vdupq_n_s32(-(((8u32 as u32) % 32) as i32))))), splat(255u32 as u32));
																						v1087 = clt_r(v1086, splat(6u32 as u32));
																						v1088 = v1087;
																						v1089 = and_r(v1075, v1088);
																						v1090 = any(&v1089);
																						if v1090 {
																							v1094 = and_r(R(core::array::from_fn(|r| vshlq_u32(v1084.0[r], vdupq_n_s32(-(((16u32 as u32) % 32) as i32))))), splat(255u32 as u32));
																							v1096 = ceq_r(v1086, splat(2u32 as u32));
																							v1097 = bic_r(v1089, v1096);
																							v1099 = ceq_r(v1086, splat(3u32 as u32));
																							v1100 = bic_r(v1097, v1099);
																							v1102 = ceq_r(v1086, splat(6u32 as u32));
																							v1103 = bic_r(v1100, v1102);
																							v1108 = bsl_r(v1089, ceq_r(v1094, bsl_r(v1097, bsl_r(v1100, bsl_r(v1103, splat(1u32 as u32), splat(4294967295u32 as u32)), splat(2u32 as u32)), splat(3u32 as u32))), v1087);
																							v1111 = v1108;
																							break 'b224;
																						} else {
																							v1111 = v1087;
																							break 'b224;
																						}
																					}
																					v1112 = v1111;
																					v1113 = and_r(v1075, v1112);
																					v1114 = bsl_r(v1113, v1084, splat(4294967295u32 as u32));
																					v1051 = v1114;
																					break 'b199;
																				} else {
																					v1051 = splat(4294967295u32 as u32);
																					break 'b199;
																				}
																			} else {
																				v1051 = splat(4294967295u32 as u32);
																				break 'b199;
																			}
																		} else {
																			v1051 = splat(4294967295u32 as u32);
																			break 'b199;
																		}
																	}
																	'b210: {
																		v1053 = cne_r(v1051, splat(4294967295u32 as u32));
																		v1054 = and_r(v959, v1053);
																		v1055 = bic_r(v959, v1053);
																		v1056 = any(&v1054);
																		if v1056 {
																			v1117 = bsl_r(v1054, and_r(v1051, splat(255u32 as u32)), splat(255u32 as u32));
																			v1120 = v1117;
																			break 'b210;
																		} else {
																			v1120 = splat(255u32 as u32);
																			break 'b210;
																		}
																	}
																	v1125 = orr_r(ceq_r(and_r(v92, ceq_r(v802, splat(6u32 as u32))), R([vdupq_n_u32(0); 2])), v700);
																	v1126 = and_r(v1055, v1125);
																	v1127 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((fp as u64).wrapping_add(12288)).wrapping_add(0) as *const u32).add(4 * r))));
																	v1128 = bsl_r(v1126, v1127, splat(4294967295u32 as u32));
																	v1129 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((fp as u64).wrapping_add(12288)).wrapping_add(0) as *const u32).add(4 * r))));
																	v1130 = bsl_r(v1126, v1129, v1120);
																	v1131 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((fp as u64).wrapping_add(12288)).wrapping_add(0) as *const u32).add(4 * r))));
																	{ let v = add_r(v1131, splat(1u32 as u32)); { let o: R<2> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(12288)).wrapping_add(0) as *const u32).add(4 * r)))); let w: R<2> = bsl_r(v1126, v, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(12288)).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } }
																	(v969, v970) = (v1128, v1130);
																	break 'b186;
																} else {
																	(v969, v970) = (splat(4294967295u32 as u32), splat(255u32 as u32));
																	break 'b186;
																}
															}
															sta_u32(add64(a1, cat_w(add_r(a4, mul_r(splat(4u32 as u32), v679)), R([vdupq_n_u32(0); 2]))), v908, v903);
															v980 = add64(a1, cat_w(add_r(a4, mul_r(splat(4u32 as u32), add_r(v679, splat(1u32 as u32)))), R([vdupq_n_u32(0); 2])));
															sta_u32(v980, v908, (lo::<2, 4>(v498)));
															sta_u32(add64(a1, cat_w(add_r(a4, mul_r(splat(4u32 as u32), add_r(v679, splat(2u32 as u32)))), R([vdupq_n_u32(0); 2]))), v908, v500);
															v993 = add64(a1, cat_w(add_r(a4, mul_r(splat(4u32 as u32), add_r(v679, splat(3u32 as u32)))), R([vdupq_n_u32(0); 2])));
															v995 = orr_r(v904, R(core::array::from_fn(|r| vshlq_u32(v713.0[r], vdupq_n_s32((((8u32 as u32) % 32) as i32))))));
															sta_u32(v993, v908, orr_r(v995, R(core::array::from_fn(|r| vshlq_u32(v905.0[r], vdupq_n_s32((((16u32 as u32) % 32) as i32)))))));
															v1003 = add64(a1, cat_w(add_r(a4, mul_r(splat(4u32 as u32), add_r(v679, splat(4u32 as u32)))), R([vdupq_n_u32(0); 2])));
															v1004 = ld64n((fp as u64).wrapping_add(13824) as u64);
															sta_u32(v1003, v908, (lo::<2, 4>(v1004)));
															v1011 = add64(a1, cat_w(add_r(a4, mul_r(splat(4u32 as u32), add_r(v679, splat(5u32 as u32)))), R([vdupq_n_u32(0); 2])));
															sta_u32(v1011, v908, (lo::<2, 4>(v494)));
															sta_u32(add64(a1, cat_w(add_r(a4, mul_r(splat(4u32 as u32), add_r(v679, splat(6u32 as u32)))), R([vdupq_n_u32(0); 2]))), v908, v969);
															(v1135, v1136, v1137) = (v908, 0u32, splat(0u32 as u32));
															'l190: loop {
																'b202: {
																	v1138 = any(&v1135);
																	if v1138 {
																		v1157 = clt_r(splat(v1136 as u32), v500);
																		v1158 = and_r(v1135, v1157);
																		v1159 = any(&v1158);
																		if v1159 {
																			'b213: {
																				v1162 = ld64n((fp as u64).wrapping_add(13824) as u64);
																				v1164 = i488b958826b7d415(cx, fp.wrapping_add(20480), v1158, a0, v87, v89, v1162, v494, splat64(((v1136 as i64)) as u64));
																				v1165 = cat_w(v1164, R([vdupq_n_u32(0); 2]));
																				v1166 = fla((fp as u64).wrapping_add(18432), 8);
																				v1167 = ib5ef9ab0b0151809(cx, fp.wrapping_add(20480), v1158, a0, v87, v1165, v1166);
																				v1168 = add_r(v679, splat(8u32 as u32));
																				v1170 = add_r(v1168, splat(4u32.wrapping_mul(v1136) as u32));
																				v1174 = add64(a1, cat_w(add_r(a4, mul_r(splat(4u32 as u32), v1170)), R([vdupq_n_u32(0); 2])));
																				sta_u32(v1174, v1158, splat(0u32 as u32));
																				v1177 = ceq_r(v1167, splat(1u32 as u32));
																				v1178 = and_r(v1158, v1177);
																				v1179 = any(&v1178);
																				if v1179 {
																					v1182 = ld64n((fp as u64).wrapping_add(18432) as u64);
																					v1183 = i0978926a3f0b12c5(cx, fp.wrapping_add(20480), v1178, a1, a4, v1170, v1182);
																					v1184 = cne_r(v1183, splat(4294967295u32 as u32));
																					v1187 = and_r(v1184, cge_r(v1183, v679));
																					v1188 = and_r(v1178, v1187);
																					v1189 = bic_r(v1178, v1187);
																					v1190 = bsl_r(v1188, splat(3u32 as u32), v1167);
																					v1195 = add64(a1, cat_w(add_r(a4, mul_r(splat(4u32 as u32), add_r(v1183, splat(1u32 as u32)))), R([vdupq_n_u32(0); 2])));
																					v1196 = lda_u32(v1195, v1188);
																					v1197 = bsl_r(v1188, v1196, splat(0u32 as u32));
																					v1198 = any(&v1189);
																					if v1198 {
																						v1241 = v1184;
																						v1242 = and_r(v1189, v1241);
																						v1243 = bic_r(v1189, v1241);
																						v1244 = bsl_r(v1242, splat(2u32 as u32), v1190);
																						v1245 = lda_u32(v1195, v1242);
																						v1246 = bsl_r(v1242, v1245, v1197);
																						v1247 = any(&v1243);
																						if v1247 {
																							'b225: {
																								v1251 = and_r(v92, cne_r(v802, splat(4294967295u32 as u32)));
																								v1254 = and_r(v1251, splat(if ((v1136 == 0u32)) { u32::MAX } else { 0 }));
																								v1255 = and_r(v1243, v1254);
																								v1256 = bic_r(v1243, v1254);
																								v1257 = any(&v1255);
																								if v1257 {
																									v1260 = bsl_r(v1255, splat(65535u32 as u32), v1246);
																									v1263 = v1260;
																									break 'b225;
																								} else {
																									v1263 = v1246;
																									break 'b225;
																								}
																							}
																							v1264 = any(&v1256);
																							if v1264 {
																								v1267 = ceq_r(v802, splat(4294967295u32 as u32));
																								v1268 = bic_r(v1256, v1267);
																								v1271 = orr_r(v970, R(core::array::from_fn(|r| vshlq_u32(bsl_r(v1268, v802, splat(254u32 as u32)).0[r], vdupq_n_s32((((8u32 as u32) % 32) as i32))))));
																								v1274 = bsl_r(v1256, orr_r(v1271, splat(v1136.wrapping_shl(16u32 as u32) as u32)), v1263);
																								(v1201, v1202) = (v1244, v1274);
																								break 'b213;
																							} else {
																								(v1201, v1202) = (v1244, v1263);
																								break 'b213;
																							}
																						} else {
																							(v1201, v1202) = (v1244, v1246);
																							break 'b213;
																						}
																					} else {
																						(v1201, v1202) = (v1190, v1197);
																						break 'b213;
																					}
																				} else {
																					(v1201, v1202) = (v1167, splat(0u32 as u32));
																					break 'b213;
																				}
																			}
																			v1203 = ceq_r(v1201, splat(2u32 as u32));
																			v1205 = orr_r(v1203, ceq_r(v1201, splat(4u32 as u32)));
																			v1208 = orr_r(v1205, ceq_r(v1201, splat(5u32 as u32)));
																			v1209 = and_r(v1158, v1208);
																			v1212 = bsl_r(v1209, orr_r(v1137, splat(1u32.wrapping_shl(v1136 as u32) as u32)), v1137);
																			sta_u32(v1174, v1158, v1201);
																			sta_u32(add64(a1, cat_w(add_r(a4, mul_r(splat(4u32 as u32), add_r(v1170, splat(1u32 as u32)))), R([vdupq_n_u32(0); 2]))), v1158, v1202);
																			v1224 = add64(a1, cat_w(add_r(a4, mul_r(splat(4u32 as u32), add_r(v1170, splat(2u32 as u32)))), R([vdupq_n_u32(0); 2])));
																			v1225 = ld64n((fp as u64).wrapping_add(18432) as u64);
																			sta_u32(v1224, v1158, (lo::<2, 4>(v1225)));
																			v1232 = add64(a1, cat_w(add_r(a4, mul_r(splat(4u32 as u32), add_r(v1170, splat(3u32 as u32)))), R([vdupq_n_u32(0); 2])));
																			v1233 = ld64n((fp as u64).wrapping_add(18432) as u64);
																			sta_u32(v1232, v1158, (lo::<2, 4>(shr64(v1233, (32u64 as u32) % 64))));
																			v1238 = bic_r(v1158, v902);
																			v1239 = any(&v1238);
																			if v1239 {
																				v1277 = v1136.wrapping_add(1u32);
																				(v1135, v1136, v1137) = (v1238, v1277, v1212);
																				continue 'l190;
																			} else {
																				v1140 = v1212;
																				break 'b202;
																			}
																		} else {
																			v1140 = v1137;
																			break 'b202;
																		}
																	} else {
																		v1140 = v1137;
																		break 'b202;
																	}
																}
																sta_u32(add64(a1, cat_w(add_r(a4, mul_r(splat(4u32 as u32), add_r(v679, splat(7u32 as u32)))), R([vdupq_n_u32(0); 2]))), v908, v1140);
																v1150 = bsl_r(v908, add_r(v679, add_r(splat(8u32 as u32), mul_r(splat(4u32 as u32), v500))), v679);
																v1152 = ne64(v496, v95);
																v1153 = and_r(v908, v1152);
																v1154 = bsl_r(v1153, splat(if false { u32::MAX } else { 0 }), v450);
																(v687, v688, v689, v690, v691, v692) = (v902, v1150, v906, v903, v904, v1154);
																break 'b86;
															}
														} else {
															(v687, v688, v689, v690, v691, v692) = (v902, v679, v906, v903, v904, v450);
															break 'b86;
														}
													} else {
														(v687, v688, v689, v690, v691, v692) = (v724, v679, v725, v728, v449, v450);
														break 'b86;
													}
												}
											} else {
												(v687, v688, v689, v690, v691, v692) = (v678, v679, v680, v448, v449, v450);
												break 'b86;
											}
										}
										v693 = bic_r(v461, v687);
										v694 = any(&v693);
										if v694 {
											v1280 = v443.wrapping_add(1u32);
											(v442, v443, v444, v445, v446, v447, v448, v449, v450) = (v693, v1280, v486, v688, v687, v689, v690, v691, v692);
											continue 'l31;
										} else {
											(v453, v454, v455) = (v687, v688, v689);
											break 'b43;
										}
									} else {
										(v453, v454, v455) = (v446, v445, v447);
										break 'b43;
									}
								} else {
									(v453, v454, v455) = (v446, v445, v447);
									break 'b43;
								}
							}
							v456 = bic_r(v296, v453);
							v457 = any(&v456);
							if v457 {
								'b60: {
									v1283 = and_r(v456, v217);
									v1284 = any(&v1283);
									if v1284 {
										sta_u32_o(add64(a1, cat_w(add_r(a4, mul_r(splat(4u32 as u32), v454)), R([vdupq_n_u32(0); 2]))), v1283, splat(8u32 as u32));
										sta_u32_o(add64(a1, cat_w(add_r(a4, mul_r(splat(4u32 as u32), add_r(v454, splat(1u32 as u32)))), R([vdupq_n_u32(0); 2]))), v1283, v140);
										sta_u32_o(add64(a1, cat_w(add_r(a4, mul_r(splat(4u32 as u32), add_r(v454, splat(2u32 as u32)))), R([vdupq_n_u32(0); 2]))), v1283, splat(0u32 as u32));
										sta_u32_o(add64(a1, cat_w(add_r(a4, mul_r(splat(4u32 as u32), add_r(v454, splat(3u32 as u32)))), R([vdupq_n_u32(0); 2]))), v1283, splat(255u32 as u32));
										sta_u32_o(add64(a1, cat_w(add_r(a4, mul_r(splat(4u32 as u32), add_r(v454, splat(4u32 as u32)))), R([vdupq_n_u32(0); 2]))), v1283, splat(4294967295u32 as u32));
										sta_u32_o(add64(a1, cat_w(add_r(a4, mul_r(splat(4u32 as u32), add_r(v454, splat(5u32 as u32)))), R([vdupq_n_u32(0); 2]))), v1283, splat(4294967295u32 as u32));
										sta_u32_o(add64(a1, cat_w(add_r(a4, mul_r(splat(4u32 as u32), add_r(v454, splat(6u32 as u32)))), R([vdupq_n_u32(0); 2]))), v1283, splat(4294967295u32 as u32));
										sta_u32_o(add64(a1, cat_w(add_r(a4, mul_r(splat(4u32 as u32), add_r(v454, splat(7u32 as u32)))), R([vdupq_n_u32(0); 2]))), v1283, splat(0u32 as u32));
										v1334 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((fp as u64).wrapping_add(12288)).wrapping_add(0) as *const u32).add(4 * r))));
										sta_u32(v231, v1283, v1334);
										v1336 = bsl_r(v1283, splat(0u32 as u32), v455);
										v1337 = orr_r(v453, v1283);
										(v1340, v1341) = (v1337, v1336);
										break 'b60;
									} else {
										(v1340, v1341) = (v453, v455);
										break 'b60;
									}
								}
								v1342 = bic_r(v456, v1340);
								v1343 = any(&v1342);
								if v1343 {
									sta_u32_o(add64(a1, cat_w(add_r(a4, mul_r(splat(4u32 as u32), v454)), R([vdupq_n_u32(0); 2]))), v1342, splat(6u32 as u32));
									sta_u32_o(add64(a1, cat_w(add_r(a4, mul_r(splat(4u32 as u32), add_r(v454, splat(1u32 as u32)))), R([vdupq_n_u32(0); 2]))), v1342, v140);
									sta_u32_o(add64(a1, cat_w(add_r(a4, mul_r(splat(4u32 as u32), add_r(v454, splat(2u32 as u32)))), R([vdupq_n_u32(0); 2]))), v1342, v126);
									sta_u32_o(add64(a1, cat_w(add_r(a4, mul_r(splat(4u32 as u32), add_r(v454, splat(3u32 as u32)))), R([vdupq_n_u32(0); 2]))), v1342, splat(255u32 as u32));
									sta_u32_o(add64(a1, cat_w(add_r(a4, mul_r(splat(4u32 as u32), add_r(v454, splat(4u32 as u32)))), R([vdupq_n_u32(0); 2]))), v1342, splat(4294967295u32 as u32));
									sta_u32_o(add64(a1, cat_w(add_r(a4, mul_r(splat(4u32 as u32), add_r(v454, splat(5u32 as u32)))), R([vdupq_n_u32(0); 2]))), v1342, splat(4294967295u32 as u32));
									sta_u32_o(add64(a1, cat_w(add_r(a4, mul_r(splat(4u32 as u32), add_r(v454, splat(6u32 as u32)))), R([vdupq_n_u32(0); 2]))), v1342, splat(4294967295u32 as u32));
									(v1388, v1389, v1390, v1391, v1392) = (v1342, 0u32, v1341, v1340, splat(0u32 as u32));
									'l69: loop {
										'b80: {
											v1393 = any(&v1388);
											if v1393 {
												v1402 = clt_r(splat(v1389 as u32), v126);
												v1403 = and_r(v1388, v1402);
												v1404 = any(&v1403);
												if v1404 {
													'b99: {
														v1408 = i488b958826b7d415(cx, fp.wrapping_add(20480), v1403, a0, v87, v89, splat64(v125 as u64), splat64(v125 as u64), splat64(((v1389 as i64)) as u64));
														v1410 = ceq_r(v1408, splat(4294967295u32 as u32));
														v1411 = and_r(v1403, v1410);
														v1412 = bsl_r(v1411, splat(8u32 as u32), v1390);
														v1413 = orr_r(v1391, v1411);
														v1414 = bic_r(v1403, v1413);
														v1415 = any(&v1414);
														if v1415 {
															'b104: {
																v1418 = cat_w(v1408, R([vdupq_n_u32(0); 2]));
																v1419 = fla((fp as u64).wrapping_add(13824), 8);
																v1420 = ib5ef9ab0b0151809(cx, fp.wrapping_add(20480), v1414, a0, v87, v1418, v1419);
																v1421 = add_r(v454, splat(8u32 as u32));
																v1423 = add_r(v1421, splat(4u32.wrapping_mul(v1389) as u32));
																v1425 = ceq_r(v1420, splat(1u32 as u32));
																v1426 = and_r(v1414, v1425);
																v1427 = bic_r(v1414, v1425);
																v1428 = any(&v1426);
																if v1428 {
																	v1437 = ld64n((fp as u64).wrapping_add(13824) as u64);
																	v1438 = i0978926a3f0b12c5(cx, fp.wrapping_add(20480), v1426, a1, a4, v454, v1437);
																	v1440 = ceq_r(v1438, splat(4294967295u32 as u32));
																	v1441 = and_r(v1426, v1440);
																	v1442 = bsl_r(v1441, splat(6u32 as u32), v1412);
																	v1443 = orr_r(v1413, v1441);
																	v1444 = bic_r(v1426, v1443);
																	v1445 = bsl_r(v1444, splat(2u32 as u32), v1420);
																	v1451 = lda_u32(add64(a1, cat_w(add_r(a4, mul_r(splat(4u32 as u32), add_r(v1438, splat(1u32 as u32)))), R([vdupq_n_u32(0); 2]))), v1444);
																	v1452 = bsl_r(v1444, v1451, splat(0u32 as u32));
																	(v1455, v1456, v1457, v1458) = (v1445, v1442, v1443, v1452);
																	break 'b104;
																} else {
																	(v1455, v1456, v1457, v1458) = (v1420, v1412, v1413, splat(0u32 as u32));
																	break 'b104;
																}
															}
															v1460 = ceq_r(v1455, splat(6u32 as u32));
															v1461 = and_r(v1427, v1460);
															v1462 = bic_r(v1427, v1460);
															v1463 = bsl_r(v1461, splat(6u32 as u32), v1456);
															v1464 = orr_r(v1457, v1461);
															v1466 = ceq_r(v1455, splat(0u32 as u32));
															v1467 = and_r(v1462, v1466);
															v1468 = bsl_r(v1467, splat(8u32 as u32), v1463);
															v1469 = orr_r(v1464, v1467);
															v1470 = bic_r(v1414, v1469);
															v1471 = any(&v1470);
															if v1471 {
																v1475 = bsl_r(v1470, orr_r(v1392, splat(1u32.wrapping_shl(v1389 as u32) as u32)), v1392);
																sta_u32(add64(a1, cat_w(add_r(a4, mul_r(splat(4u32 as u32), v1423)), R([vdupq_n_u32(0); 2]))), v1470, v1455);
																sta_u32(add64(a1, cat_w(add_r(a4, mul_r(splat(4u32 as u32), add_r(v1423, splat(1u32 as u32)))), R([vdupq_n_u32(0); 2]))), v1470, v1458);
																v1491 = add64(a1, cat_w(add_r(a4, mul_r(splat(4u32 as u32), add_r(v1423, splat(2u32 as u32)))), R([vdupq_n_u32(0); 2])));
																v1492 = ld64n((fp as u64).wrapping_add(13824) as u64);
																sta_u32(v1491, v1470, (lo::<2, 4>(v1492)));
																v1499 = add64(a1, cat_w(add_r(a4, mul_r(splat(4u32 as u32), add_r(v1423, splat(3u32 as u32)))), R([vdupq_n_u32(0); 2])));
																v1500 = ld64n((fp as u64).wrapping_add(13824) as u64);
																sta_u32(v1499, v1470, (lo::<2, 4>(shr64(v1500, (32u64 as u32) % 64))));
																(v1431, v1432, v1433) = (v1469, v1468, v1475);
																break 'b99;
															} else {
																(v1431, v1432, v1433) = (v1469, v1468, v1392);
																break 'b99;
															}
														} else {
															(v1431, v1432, v1433) = (v1413, v1412, v1392);
															break 'b99;
														}
													}
													v1434 = bic_r(v1403, v1431);
													v1435 = any(&v1434);
													if v1435 {
														v1507 = v1389.wrapping_add(1u32);
														(v1388, v1389, v1390, v1391, v1392) = (v1434, v1507, v1432, v1431, v1433);
														continue 'l69;
													} else {
														(v1395, v1396, v1397) = (v1431, v1433, v1432);
														break 'b80;
													}
												} else {
													(v1395, v1396, v1397) = (v1391, v1392, v1390);
													break 'b80;
												}
											} else {
												(v1395, v1396, v1397) = (v1391, v1392, v1390);
												break 'b80;
											}
										}
										v1398 = bic_r(v1342, v1395);
										v1399 = any(&v1398);
										if v1399 {
											sta_u32_o(add64(a1, cat_w(add_r(a4, mul_r(splat(4u32 as u32), add_r(v454, splat(7u32 as u32)))), R([vdupq_n_u32(0); 2]))), v1398, v1396);
											v1516 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((fp as u64).wrapping_add(12288)).wrapping_add(0) as *const u32).add(4 * r))));
											sta_u32(v231, v1398, v1516);
											v1518 = bsl_r(v1398, splat(0u32 as u32), v1397);
											v83 = v1518;
											break 'b5;
										} else {
											v83 = v1397;
											break 'b5;
										}
									}
								} else {
									v83 = v1341;
									break 'b5;
								}
							} else {
								v83 = v455;
								break 'b5;
							}
						}
					} else {
						v83 = v294;
						break 'b5;
					}
				}
			} else {
				v83 = splat(0u32 as u32);
				break 'b5;
			}
		} else {
			v81 = ic59299addefb04fc(cx, fp.wrapping_add(0), v24, v58, v62, a2, a3, a4, v67, a6, a7);
			v83 = v81;
			break 'b5;
		}
	}
	return v83;
}

/// `wave_source_write`'s chunk of every lane.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i82ee524e3bd1697e(cx: Cx) {
	let (fp, cx) = (cx.fp, &cx);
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
	if19108b970789d22(cx, fp.wrapping_add(8192), v1, v64, v65);
	return;
}

/// `layer_of`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i841100fc9a10d192(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: u32) {
	let mut v16: R<2>;
	let mut v37: u64;
	let mut v38: u64;
	let mut v40: u32;
	let mut v44: u32;
	let mut v45: bool;
	let mut v48: u64;
	let mut v50: u64;
	let mut v52: u64;
	let mut v54: u64;
	let mut v56: u64;
	let mut v58: u64;
	let mut v60: u32;
	let mut v62: u32;
	let mut v63: bool;
	let mut v66: u32;
	let mut v67: bool;
	let mut v70: bool;
	let mut v122: u64;
	let mut v123: bool;
	let mut v126: bool;
	let mut v73: u32;
	let mut v76: u32;
	let mut v129: u64;
	let mut v131: u64;
	let mut v134: u64;
	let mut v77: u32;
	let mut v79: u32;
	let mut v81: u32;
	let mut v135: u32;
	let mut v137: u32;
	let mut v86: u32;
	let mut v142: u32;
	let mut v145: u32;
	let mut v87: u32;
	let mut v88: u64;
	let mut v89: u32;
	let mut v91: u32;
	let mut v92: u64;
	let mut v93: u64;
	let mut v146: u64;
	let mut v147: u32;
	let mut v149: u32;
	let mut v150: u64;
	let mut v151: u64;
	v16 = k;
	v37 = if4d177b29973b08b(cx, fp.wrapping_add(11264), v16, a0, a1);
	v38 = ia238f23fa9a9e89a(cx, fp.wrapping_add(11264), v16, a0);
	v40 = (((v37.wrapping_add(328u64) as u64)) as *const u32).read_unaligned();
	if ((v40 == 810440018u32)) {
		'b7: {
			v44 = (((v37.wrapping_add(64u64) as u64)) as *const u32).read_unaligned();
			v45 = (v44 == 809911634u32);
			if v45 {
				v66 = (((v37.wrapping_add(68u64) as u64)) as *const u32).read_unaligned();
				v67 = (v66 > 0u32);
				v70 = v67;
				break 'b7;
			} else {
				v70 = v45;
				break 'b7;
			}
		}
		'b13: {
			if v70 {
				v73 = (((v37.wrapping_add(72u64) as u64)) as *const u32).read_unaligned();
				v76 = v73;
				break 'b13;
			} else {
				v76 = 4294967295u32;
				break 'b13;
			}
		}
		'b19: {
			v77 = ib1d32e6cdf313589(cx, fp.wrapping_add(11264), v16, a0, v76);
			v79 = (((v37.wrapping_add(336u64) as u64)) as *const u32).read_unaligned();
			v81 = (((v37.wrapping_add(332u64) as u64)) as *const u32).read_unaligned();
			if ((v79 < v81)) {
				v86 = v79;
				break 'b19;
			} else {
				v86 = v81;
				break 'b19;
			}
		}
		v87 = v77.wrapping_add(v86);
		v88 = v37.wrapping_add(344u64);
		v89 = (((v88 as u64)) as *const u32).read_unaligned();
		v91 = (((v37.wrapping_add(348u64) as u64)) as *const u32).read_unaligned();
		v92 = v88.wrapping_add(48u64);
		v93 = (fp as u64).wrapping_add(8704);
		(((v93.wrapping_add(0u64) as u64)) as *mut u64).write_unaligned(v37);
		(((v93.wrapping_add(8u64) as u64)) as *mut u64).write_unaligned(v37);
		(((v93.wrapping_add(16u64) as u64)) as *mut u64).write_unaligned(v37);
		(((v93.wrapping_add(24u64) as u64)) as *mut u64).write_unaligned(v92);
		(((v93.wrapping_add(32u64) as u64)) as *mut u64).write_unaligned(0u64);
		(((v93.wrapping_add(40u64) as u64)) as *mut u32).write_unaligned(0u32);
		(((v93.wrapping_add(44u64) as u64)) as *mut u32).write_unaligned(v77);
		(((v93.wrapping_add(48u64) as u64)) as *mut u32).write_unaligned(v87);
		(((v93.wrapping_add(52u64) as u64)) as *mut u32).write_unaligned(v76);
		(((v93.wrapping_add(56u64) as u64)) as *mut u32).write_unaligned(v89);
		(((v93.wrapping_add(60u64) as u64)) as *mut u32).write_unaligned(v91);
		(((v93.wrapping_add(64u64) as u64)) as *mut u8).write_unaligned((true as u8));
		(((v93.wrapping_add(72u64) as u64)) as *mut u64).write_unaligned(v38);
		return ;
	} else {
		'b8: {
			v48 = (((v37.wrapping_add(336u64) as u64)) as *const u64).read_unaligned();
			v50 = v37.wrapping_add(((v48 as u64)));
			v52 = (((v37.wrapping_add(344u64) as u64)) as *const u64).read_unaligned();
			v54 = v37.wrapping_add(((v52 as u64)));
			v56 = (((v37.wrapping_add(352u64) as u64)) as *const u64).read_unaligned();
			v58 = v37.wrapping_add(((v56 as u64)));
			v60 = (((v50.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
			v62 = (((v37.wrapping_add(444u64) as u64)) as *const u32).read_unaligned();
			v63 = (v62 != 0u32);
			if v63 {
				v122 = (((v37.wrapping_add(392u64) as u64)) as *const u64).read_unaligned();
				v123 = (v122 != 0u64);
				v126 = v123;
				break 'b8;
			} else {
				v126 = v63;
				break 'b8;
			}
		}
		'b14: {
			if v126 {
				v129 = (((v37.wrapping_add(392u64) as u64)) as *const u64).read_unaligned();
				v131 = v37.wrapping_add(((v129 as u64)));
				v134 = v131;
				break 'b14;
			} else {
				v134 = 0u64;
				break 'b14;
			}
		}
		'b20: {
			v135 = ie2f227ac5a57882d(cx, fp.wrapping_add(11264), v16, v37);
			v137 = (((v50.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
			if ((((v137 & 64u32)) != 0u32)) {
				v142 = (((v50.wrapping_add(208u64) as u64)) as *const u32).read_unaligned();
				v145 = v142;
				break 'b20;
			} else {
				v145 = 4294967295u32;
				break 'b20;
			}
		}
		v146 = v37.wrapping_add(432u64);
		v147 = (((v146 as u64)) as *const u32).read_unaligned();
		v149 = (((v37.wrapping_add(436u64) as u64)) as *const u32).read_unaligned();
		v150 = v146.wrapping_add(48u64);
		v151 = (fp as u64).wrapping_add(8704);
		(((v151.wrapping_add(0u64) as u64)) as *mut u64).write_unaligned(v50);
		(((v151.wrapping_add(8u64) as u64)) as *mut u64).write_unaligned(v54);
		(((v151.wrapping_add(16u64) as u64)) as *mut u64).write_unaligned(v58);
		(((v151.wrapping_add(24u64) as u64)) as *mut u64).write_unaligned(v150);
		(((v151.wrapping_add(32u64) as u64)) as *mut u64).write_unaligned(v134);
		(((v151.wrapping_add(40u64) as u64)) as *mut u32).write_unaligned(v62);
		(((v151.wrapping_add(44u64) as u64)) as *mut u32).write_unaligned(v60);
		(((v151.wrapping_add(48u64) as u64)) as *mut u32).write_unaligned(v135);
		(((v151.wrapping_add(52u64) as u64)) as *mut u32).write_unaligned(v145);
		(((v151.wrapping_add(56u64) as u64)) as *mut u32).write_unaligned(v147);
		(((v151.wrapping_add(60u64) as u64)) as *mut u32).write_unaligned(v149);
		(((v151.wrapping_add(64u64) as u64)) as *mut u8).write_unaligned((false as u8));
		(((v151.wrapping_add(72u64) as u64)) as *mut u64).write_unaligned(v38);
		return ;
	}
}

/// `chains_finish`'s chunk of every lane.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i8458d7fadfa6ce8a(cx: Cx) {
	let (fp, cx) = (cx.fp, &cx);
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
	idd582532a6baac49(cx, fp.wrapping_add(8192), v1, v64, v65);
	return;
}

/// `ch_first2`, called.
#[inline(never)]
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i849cf7fe4494bbed(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: u32, a2: R<4>, a3: R<4>) -> R<2> {
	let mut v1: R<2>;
	let mut v33: R<2>;
	let mut v11: R<4>;
	let mut v12: R<4>;
	let mut v13: u64;
	let mut v15: u64;
	let mut v18: R<4>;
	let mut v20: R<4>;
	let mut v22: R<4>;
	let mut v24: R<4>;
	let mut v26: R<4>;
	let mut v28: R<4>;
	let mut v31: R<2>;
	'b3: {
		v1 = k;
		if ((a1 == 4294967295u32)) {
			v33 = splat(4294967295u32 as u32);
			break 'b3;
		} else {
			v11 = fla((fp as u64).wrapping_add(6400), 368);
			v12 = fla((fp as u64).wrapping_add(37632), 368);
			v13 = (fp as u64).wrapping_add(49408);
			i1d50410f4f32d4e1(cx, fp.wrapping_add(73216), v1, a0, a1);
			v15 = (fp as u64).wrapping_add(91136);
			cpy(at((fp as u64).wrapping_add(37632), iota(0), 368), [(v15 as u64); 8], &v1, 368);
			v18 = fla((fp as u64).wrapping_add(37936), 368);
			stj_u32(v1, splat(2u32 as u32), |j| (((fp as u64).wrapping_add(37936)).wrapping_add(j as u64 * 368)) as *mut u8);
			v20 = fla((fp as u64).wrapping_add(37912), 368);
			stj_u64(v1, splat64(16u64 as u64), |j| (((fp as u64).wrapping_add(37912)).wrapping_add(j as u64 * 368)) as *mut u8);
			v22 = fla((fp as u64).wrapping_add(37896), 368);
			stj_u64(v1, a2, |j| (((fp as u64).wrapping_add(37896)).wrapping_add(j as u64 * 368)) as *mut u8);
			v24 = fla((fp as u64).wrapping_add(37904), 368);
			stj_u64(v1, a3, |j| (((fp as u64).wrapping_add(37904)).wrapping_add(j as u64 * 368)) as *mut u8);
			v26 = fla((fp as u64).wrapping_add(61440), 4);
			v28 = fla((fp as u64).wrapping_add(18176), 4);
			cpyb((fp as u64).wrapping_add(6400), (fp as u64).wrapping_add(37632), &v1, 368);
			v31 = i90fd02198b238dcc(cx, fp.wrapping_add(30720), v1, v11);
			v33 = v31;
			break 'b3;
		}
	}
	return v33;
}

/// `layer_kills_n`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i84abe53036b4510b(cx: &Cx, fp: *mut u8, k: R<2>, a0: R<4>) -> R<2> {
	let mut v1: R<2>;
	let mut v6: u64;
	let mut v8: R<2>;
	let mut v9: R<2>;
	let mut v10: bool;
	let mut v13: R<2>;
	let mut v14: R<2>;
	let mut v15: R<2>;
	let mut v16: bool;
	let mut v18: u32;
	let mut v20: R<2>;
	let mut v22: R<4>;
	let mut v23: R<4>;
	let mut v24: R<2>;
	let mut v25: R<4>;
	let mut v27: R<2>;
	let mut v29: R<2>;
	'b5: {
		v1 = k;
		v6 = (l64(a0)[first(&v1) & 7] as u64);
		v8 = eq64(a0, splat64(v6 as u64));
		v9 = bic_r(v1, v8);
		v10 = any(&v9);
		if v10 {
			v13 = cne_r(lda_u8(add64(a0, splat64(64u64 as u64)), v1), R([vdupq_n_u32(0); 2]));
			v14 = v13;
			v15 = bic_r(v1, v14);
			v16 = any(&v15);
			if v16 {
				v22 = add64(a0, splat64(16u64 as u64));
				v23 = lda_u64(v22, v15);
				v24 = i4081054453975a81(cx, fp.wrapping_add(3072), v15, v23);
				v25 = lda_u64(v22, v15);
				v27 = lda_u32_o(add64(v25, splat64(8u64 as u64)), v15);
				v29 = bsl_r(v15, sub_r(v24, v27), splat(0u32 as u32));
				v20 = v29;
				break 'b5;
			} else {
				v20 = splat(0u32 as u32);
				break 'b5;
			}
		} else {
			v18 = i5b2b9be2d0159a11(cx, fp.wrapping_add(0), v1, v6);
			v20 = splat(v18 as u32);
			break 'b5;
		}
	}
	return v20;
}

/// `clif_f16_side`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i84dd810b47fc7bcc(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u32, a4: u32) -> u64 {
	let mut v5: R<2>;
	let mut v23: u32;
	let mut v29: u32;
	let mut v35: u32;
	let mut v37: u32;
	let mut v38: u64;
	let mut v39: u32;
	let mut v41: u64;
	let mut v42: u32;
	let mut v47: u32;
	let mut v50: u32;
	let mut v55: u32;
	let mut v57: u32;
	let mut v66: u32;
	let mut v63: u32;
	let mut v68: u32;
	let mut v73: u32;
	let mut v79: u32;
	let mut v74: u64;
	let mut v75: u32;
	let mut v80: u64;
	let mut v81: u32;
	let mut v83: u32;
	let mut v86: u64;
	let mut v89: u32;
	let mut v90: u32;
	let mut v94: u32;
	let mut v91: u32;
	let mut v99: u32;
	let mut v103: u32;
	let mut v106: u32;
	let mut v113: u32;
	let mut v155: u32;
	let mut v114: u64;
	let mut v115: u64;
	let mut v118: u64;
	let mut v120: u64;
	let mut v122: u64;
	let mut v126: u64;
	let mut v127: u32;
	let mut v156: u64;
	let mut v158: u32;
	let mut v160: u32;
	let mut v137: u64;
	let mut v135: u64;
	let mut v165: u32;
	let mut v140: u64;
	let mut v142: u32;
	let mut v143: bool;
	let mut v166: u64;
	let mut v145: u32;
	let mut v169: u64;
	let mut v176: u64;
	let mut v174: u64;
	'b3: {
		v5 = k;
		v23 = 4u32.wrapping_mul(a3);
		v29 = (((a1.wrapping_add((((44u32.wrapping_add(v23).checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
		v35 = (((a1.wrapping_add((((60u32.wrapping_add(v23).checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
		v37 = a4.wrapping_shr(10u32 as u32).wrapping_mul(4u32);
		v38 = i9c5f41e028bc8e44(cx, fp.wrapping_add(9216), v5, a0, v35, v37, 4u32);
		v39 = (v38 as u32);
		v41 = i9c5f41e028bc8e44(cx, fp.wrapping_add(9216), v5, a0, v35, v37.wrapping_add(4u32), 4u32);
		v42 = (v41 as u32);
		v47 = (((a1.wrapping_add((((4u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
		v50 = v47.wrapping_add(255u32).wrapping_shr(8u32 as u32).wrapping_sub(v37);
		if ((4u32 < v50)) {
			v55 = 4u32;
			break 'b3;
		} else {
			v55 = v50;
			break 'b3;
		}
	}
	'b6: {
		v57 = (a4.wrapping_shr(8u32 as u32) & 3u32);
		if ((v57 == 0u32)) {
			v66 = 0u32;
			break 'b6;
		} else {
			'b11: {
				v63 = v39.wrapping_add(2u32.wrapping_mul(v57.wrapping_sub(1u32)));
				if ((v63 < v42)) {
					v73 = v63;
					break 'b11;
				} else {
					v73 = v42;
					break 'b11;
				}
			}
			v74 = i9c5f41e028bc8e44(cx, fp.wrapping_add(9216), v5, a0, v29, v73, 2u32);
			v75 = (v74 as u32);
			v66 = v75;
			break 'b6;
		}
	}
	'b12: {
		v68 = v39.wrapping_add(2u32.wrapping_mul(v57));
		if ((v68 < v42)) {
			v79 = v68;
			break 'b12;
		} else {
			v79 = v42;
			break 'b12;
		}
	}
	'b16: {
		v80 = i9c5f41e028bc8e44(cx, fp.wrapping_add(9216), v5, a0, v29, v79, 2u32);
		v81 = (v80 as u32);
		v83 = v39.wrapping_add(2u32.wrapping_mul(v55));
		v86 = ((((a4 & 255u32)) as u64)).wrapping_mul(72340172838076673u64);
		if ((v66 < v81)) {
			(v89, v90) = (v66, v66);
			'l15: loop {
				'b21: {
					v91 = v83.wrapping_add(v89);
					if ((v91 < v42)) {
						v113 = v91;
						break 'b21;
					} else {
						v113 = v42;
						break 'b21;
					}
				}
				'b27: {
					v114 = i9c5f41e028bc8e44(cx, fp.wrapping_add(9216), v5, a0, v29, v113, 8u32);
					v115 = (v114 | 9259542123273814144u64);
					v118 = v115.wrapping_sub(((v86 & ((!9259542123273814144u64)))));
					v120 = (((!v114)) & v86);
					v122 = (!((v114 ^ v86)));
					v126 = (9259542123273814144u64 & ((v120 | ((v122 & ((!v118)))))));
					v127 = v81.wrapping_sub(v89);
					if ((v127 >= 8u32)) {
						v137 = v126;
						break 'b27;
					} else {
						v135 = (v126 & 1u64.wrapping_shl(((8u32.wrapping_mul(v127) as u64)) as u32).wrapping_sub(1u64));
						v137 = v135;
						break 'b27;
					}
				}
				v140 = (((((v137 as u64)) as u64)).count_ones() as u64);
				v142 = v90.wrapping_add(((v140 as u32)));
				v143 = any(&v5);
				if v143 {
					v145 = v89.wrapping_add(8u32);
					if v143 {
						if ((v145 < v81)) {
							(v89, v90) = (v145, v142);
							continue 'l15;
						} else {
							v94 = v142;
							break 'b16;
						}
					} else {
						v94 = v142;
						break 'b16;
					}
				} else {
					v94 = v142;
					break 'b16;
				}
			}
		} else {
			v94 = v66;
			break 'b16;
		}
	}
	'b22: {
		v99 = (((a1.wrapping_add((((16u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
		v103 = (v99.wrapping_shr(((v23.wrapping_add(16u32) & 31u32)) as u32) & 15u32);
		v106 = v39.wrapping_add(2u32.wrapping_mul(v55.wrapping_sub(1u32)));
		if ((v106 < v42)) {
			v155 = v106;
			break 'b22;
		} else {
			v155 = v42;
			break 'b22;
		}
	}
	'b28: {
		v156 = i9c5f41e028bc8e44(cx, fp.wrapping_add(9216), v5, a0, v29, v155, 2u32);
		v158 = v83.wrapping_add(((v156 as u32)));
		v160 = v158.wrapping_add(v94.wrapping_mul(v103));
		if ((v160 < v42)) {
			v165 = v160;
			break 'b28;
		} else {
			v165 = v42;
			break 'b28;
		}
	}
	'b35: {
		v166 = i9c5f41e028bc8e44(cx, fp.wrapping_add(9216), v5, a0, v29, v165, 8u32);
		if ((v103 >= 8u32)) {
			v169 = (!0u64);
			v176 = v169;
			break 'b35;
		} else {
			v174 = 1u64.wrapping_shl(((v103.wrapping_mul(8u32) as u64)) as u32).wrapping_sub(1u64);
			v176 = v174;
			break 'b35;
		}
	}
	return ((v166 & v176));
}

/// `delta_tab`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i84ff4e8c3e9a77b1(cx: &Cx, fp: *mut u8, k: R<2>) {
	let a0: u64 = (*cx.argv.add(0) as *const u64).read_unaligned();
	let a1: u64 = (*cx.argv.add(6) as *const u64).read_unaligned();
	let a2: u64 = (*cx.argv.add(7) as *const u64).read_unaligned();
	let a3: u64 = (*cx.argv.add(8) as *const u64).read_unaligned();
	let a4: u64 = (*cx.argv.add(9) as *const u64).read_unaligned();
	let a5: u64 = (*cx.argv.add(10) as *const u64).read_unaligned();
	let a6: u64 = (*cx.argv.add(11) as *const u64).read_unaligned();
	let a7: u64 = (*cx.argv.add(12) as *const u64).read_unaligned();
	let a8: u64 = (*cx.argv.add(13) as *const u64).read_unaligned();
	let a9: u64 = (*cx.argv.add(14) as *const u64).read_unaligned();
	let a10: u64 = (*cx.argv.add(15) as *const u64).read_unaligned();
	let a11: u64 = (*cx.argv.add(16) as *const u64).read_unaligned();
	let a12: u64 = (*cx.argv.add(17) as *const u64).read_unaligned();
	let a13: u64 = (*cx.argv.add(18) as *const u64).read_unaligned();
	let a14: u64 = (*cx.argv.add(19) as *const u64).read_unaligned();
	let a15: u64 = (*cx.argv.add(20) as *const u64).read_unaligned();
	let a16: u64 = (*cx.argv.add(21) as *const u64).read_unaligned();
	let a17: u64 = (*cx.argv.add(22) as *const u64).read_unaligned();
	let a18: u64 = (*cx.argv.add(23) as *const u64).read_unaligned();
	let a19: u64 = (*cx.argv.add(24) as *const u64).read_unaligned();
	let a20: u64 = (*cx.argv.add(25) as *const u64).read_unaligned();
	let a21: u64 = (*cx.argv.add(26) as *const u64).read_unaligned();
	let mut v0: R<2>;
	let mut v25: u64;
	let mut v26: u64;
	let mut v27: u64;
	let mut v29: u64;
	let mut v32: u64;
	let mut v33: u64;
	v0 = k;
	v25 = (fp as u64).wrapping_add(5632);
	v26 = v25.wrapping_add(8u64);
	v27 = (fp as u64).wrapping_add(11264);
	iefbf7a8af0e5b56f(cx, fp.wrapping_add(22528), v0);
	v29 = (fp as u64).wrapping_add(33280);
	core::ptr::copy((v29 as u64) as *const u8, (v26 as u64) as *mut u8, 168);
	v32 = (fp as u64).wrapping_add(16896);
	v33 = v32.wrapping_add(8u64);
	core::ptr::copy((v29 as u64) as *const u8, (v33 as u64) as *mut u8, 168);
	(((v32.wrapping_add(0u64) as u64)) as *mut u64).write_unaligned(a0);
	return ;
}

/// `wave_retract_header`'s chunk of every lane.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i852720246d60984d(cx: Cx) {
	let (fp, cx) = (cx.fp, &cx);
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
	ibd547ff5ed7281e1(cx, fp.wrapping_add(8192), v1, v64, v65);
	return;
}

/// `clif_f16_start`, called.
#[inline]
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i858202e649d02e10(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: u64, a2: u64, a3: R<2>) -> R<2> {
	let mut v0: R<2>;
	let mut v8: R<2>;
	let mut v13: u32;
	let mut v15: R<2>;
	let mut v16: R<2>;
	v0 = k;
	v8 = i9cff6d94c3e1ce99(cx, fp.wrapping_add(1536), v0, a0, a1, a2, a3);
	v13 = (((a1.wrapping_add((((92u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
	v15 = clt_r(v8, splat(v13 as u32));
	v16 = bic_r(v0, v15);
	return bsl_r(v16, splat(v13 as u32), v8);
}

