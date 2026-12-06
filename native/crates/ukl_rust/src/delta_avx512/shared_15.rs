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
pub(super) unsafe fn i252c53fdc6b138a8(cx: &Cx, fp: *mut u8, k: R<1>, a0: R<2>, a1: R<2>, a2: R<1>, a3: R<1>, a4: R<1>, a5: R<2>, a6: R<1>, a7: bool) -> R<1> {
	let mut v24: R<1>;
	let mut v33: R<1>;
	let mut v36: u32;
	let mut v42: i64;
	let mut v58: u64;
	let mut v60: R<1>;
	let mut v61: R<1>;
	let mut v62: u64;
	let mut v64: R<1>;
	let mut v65: R<1>;
	let mut v66: R<1>;
	let mut v67: u64;
	let mut v69: R<1>;
	let mut v70: R<1>;
	let mut v71: R<1>;
	let mut v72: bool;
	let mut v74: R<1>;
	let mut v76: R<1>;
	let mut v77: R<1>;
	let mut v78: R<1>;
	let mut v79: bool;
	let mut v81: R<1>;
	let mut v83: R<1>;
	let mut v85: R<2>;
	let mut v86: R<1>;
	let mut v87: R<2>;
	let mut v88: R<1>;
	let mut v89: R<2>;
	let mut v90: R<1>;
	let mut v91: R<2>;
	let mut v92: R<1>;
	let mut v94: R<1>;
	let mut v95: R<2>;
	let mut v97: R<1>;
	let mut v98: R<2>;
	let mut v100: R<1>;
	let mut v101: R<2>;
	let mut v102: R<2>;
	let mut v1521: u64;
	let mut v103: R<1>;
	let mut v107: R<1>;
	let mut v108: R<2>;
	let mut v109: R<2>;
	let mut v110: R<1>;
	let mut v111: R<1>;
	let mut v112: R<1>;
	let mut v113: R<1>;
	let mut v114: R<1>;
	let mut v115: bool;
	let mut v153: R<1>;
	let mut v155: R<1>;
	let mut v156: R<1>;
	let mut v157: bool;
	let mut v117: R<1>;
	let mut v118: R<1>;
	let mut v119: R<1>;
	let mut v120: R<1>;
	let mut v160: R<1>;
	let mut v161: R<2>;
	let mut v162: R<1>;
	let mut v163: R<2>;
	let mut v164: R<2>;
	let mut v165: R<1>;
	let mut v166: R<1>;
	let mut v167: R<2>;
	let mut v168: R<2>;
	let mut v169: R<1>;
	let mut v170: R<1>;
	let mut v171: R<1>;
	let mut v172: R<2>;
	let mut v173: R<1>;
	let mut v175: R<1>;
	let mut v176: R<1>;
	let mut v178: R<1>;
	let mut v179: R<1>;
	let mut v182: R<1>;
	let mut v183: R<1>;
	let mut v184: R<1>;
	let mut v185: R<1>;
	let mut v186: R<1>;
	let mut v188: R<1>;
	let mut v189: R<1>;
	let mut v190: bool;
	let mut v121: R<1>;
	let mut v124: R<1>;
	let mut v125: i64;
	let mut v126: R<1>;
	let mut v129: R<2>;
	let mut v134: R<2>;
	let mut v139: R<2>;
	let mut v140: R<1>;
	let mut v144: R<2>;
	let mut v145: R<2>;
	let mut v146: R<1>;
	let mut v148: R<1>;
	let mut v149: R<1>;
	let mut v150: R<1>;
	let mut v151: bool;
	let mut v193: R<1>;
	let mut v197: R<1>;
	let mut v198: u32;
	let mut v199: R<1>;
	let mut v201: R<1>;
	let mut v202: R<1>;
	let mut v203: bool;
	let mut v206: R<1>;
	let mut v253: R<1>;
	let mut v254: R<2>;
	let mut v256: R<1>;
	let mut v259: R<1>;
	let mut v214: R<2>;
	let mut v215: R<1>;
	let mut v216: R<1>;
	let mut v217: R<1>;
	let mut v218: R<1>;
	let mut v224: R<2>;
	let mut v225: R<1>;
	let mut v231: R<2>;
	let mut v250: R<1>;
	let mut v251: bool;
	let mut v260: R<1>;
	let mut v299: R<1>;
	let mut v300: u32;
	let mut v301: R<1>;
	let mut v302: R<1>;
	let mut v303: R<1>;
	let mut v292: R<1>;
	let mut v293: R<1>;
	let mut v294: R<1>;
	let mut v295: R<1>;
	let mut v304: bool;
	let mut v296: R<1>;
	let mut v297: bool;
	let mut v313: R<1>;
	let mut v314: R<1>;
	let mut v315: bool;
	let mut v306: R<1>;
	let mut v307: R<1>;
	let mut v308: R<1>;
	let mut v442: R<1>;
	let mut v443: u32;
	let mut v444: R<2>;
	let mut v445: R<1>;
	let mut v446: R<1>;
	let mut v447: R<1>;
	let mut v448: R<1>;
	let mut v449: R<1>;
	let mut v450: R<1>;
	let mut v319: R<1>;
	let mut v321: R<1>;
	let mut v322: R<1>;
	let mut v323: R<1>;
	let mut v324: R<1>;
	let mut v325: R<1>;
	let mut v326: bool;
	let mut v309: R<1>;
	let mut v310: bool;
	let mut v451: bool;
	let mut v329: R<2>;
	let mut v330: R<2>;
	let mut v331: R<1>;
	let mut v333: u32;
	let mut v337: R<2>;
	let mut v340: R<1>;
	let mut v341: R<1>;
	let mut v342: R<1>;
	let mut v343: bool;
	let mut v346: R<1>;
	let mut v347: R<1>;
	let mut v348: R<1>;
	let mut v435: R<1>;
	let mut v437: R<1>;
	let mut v460: R<1>;
	let mut v461: R<1>;
	let mut v462: bool;
	let mut v453: R<1>;
	let mut v454: R<1>;
	let mut v455: R<1>;
	let mut v352: R<2>;
	let mut v353: R<1>;
	let mut v355: R<1>;
	let mut v356: R<1>;
	let mut v357: R<1>;
	let mut v358: R<1>;
	let mut v364: R<1>;
	let mut v365: R<1>;
	let mut v366: bool;
	let mut v369: R<1>;
	let mut v370: R<1>;
	let mut v349: R<1>;
	let mut v350: bool;
	let mut v465: bool;
	let mut v456: R<1>;
	let mut v457: bool;
	let mut v387: R<1>;
	let mut v372: R<1>;
	let mut v373: R<1>;
	let mut v374: R<1>;
	let mut v375: R<1>;
	let mut v376: R<1>;
	let mut v378: R<1>;
	let mut v379: R<1>;
	let mut v380: R<1>;
	let mut v381: R<1>;
	let mut v382: R<1>;
	let mut v383: bool;
	let mut v425: u32;
	let mut v469: R<1>;
	let mut v472: R<1>;
	let mut v1283: R<1>;
	let mut v1284: bool;
	let mut v390: R<1>;
	let mut v393: R<1>;
	let mut v394: R<1>;
	let mut v397: R<1>;
	let mut v409: R<2>;
	let mut v410: R<2>;
	let mut v417: R<2>;
	let mut v418: R<2>;
	let mut v473: R<1>;
	let mut v474: R<1>;
	let mut v475: R<1>;
	let mut v476: R<1>;
	let mut v477: bool;
	let mut v1334: R<1>;
	let mut v1336: R<1>;
	let mut v1337: R<1>;
	let mut v1340: R<1>;
	let mut v1341: R<1>;
	let mut v479: bool;
	let mut v482: R<1>;
	let mut v1342: R<1>;
	let mut v1343: bool;
	let mut v510: R<1>;
	let mut v508: R<1>;
	let mut v486: R<2>;
	let mut v487: R<1>;
	let mut v488: R<2>;
	let mut v489: R<2>;
	let mut v490: R<1>;
	let mut v491: R<2>;
	let mut v493: R<1>;
	let mut v494: R<2>;
	let mut v495: R<1>;
	let mut v496: R<2>;
	let mut v497: R<1>;
	let mut v498: R<2>;
	let mut v499: R<2>;
	let mut v500: R<1>;
	let mut v502: R<1>;
	let mut v503: R<1>;
	let mut v504: bool;
	let mut v1388: R<1>;
	let mut v1389: u32;
	let mut v1390: R<1>;
	let mut v1391: R<1>;
	let mut v1392: R<1>;
	let mut v511: R<1>;
	let mut v513: R<1>;
	let mut v514: u32;
	let mut v515: R<1>;
	let mut v664: R<2>;
	let mut v1522: u64;
	let mut v666: R<1>;
	let mut v668: R<1>;
	let mut v669: R<1>;
	let mut v670: R<1>;
	let mut v671: R<1>;
	let mut v672: R<1>;
	let mut v673: R<1>;
	let mut v674: R<1>;
	let mut v677: R<1>;
	let mut v678: R<1>;
	let mut v679: R<1>;
	let mut v680: R<1>;
	let mut v1393: bool;
	let mut v516: bool;
	let mut v681: R<1>;
	let mut v682: R<1>;
	let mut v683: bool;
	let mut v1402: R<1>;
	let mut v1403: R<1>;
	let mut v1404: bool;
	let mut v1395: R<1>;
	let mut v1396: R<1>;
	let mut v1397: R<1>;
	let mut v522: R<1>;
	let mut v526: R<1>;
	let mut v527: R<1>;
	let mut v528: bool;
	let mut v518: R<1>;
	let mut v687: R<1>;
	let mut v688: R<1>;
	let mut v689: R<1>;
	let mut v690: R<1>;
	let mut v691: R<1>;
	let mut v692: R<1>;
	let mut v1408: R<1>;
	let mut v1410: R<1>;
	let mut v1411: R<1>;
	let mut v1412: R<1>;
	let mut v1413: R<1>;
	let mut v1414: R<1>;
	let mut v1415: bool;
	let mut v1398: R<1>;
	let mut v1399: bool;
	let mut v531: u64;
	let mut v534: R<1>;
	let mut v535: R<1>;
	let mut v536: R<1>;
	let mut v537: bool;
	let mut v519: R<1>;
	let mut v520: R<1>;
	let mut v555: R<1>;
	let mut v556: u32;
	let mut v557: R<1>;
	let mut v697: R<1>;
	let mut v700: R<1>;
	let mut v693: R<1>;
	let mut v694: bool;
	let mut v1418: R<2>;
	let mut v1419: R<2>;
	let mut v1420: R<1>;
	let mut v1421: R<1>;
	let mut v1423: R<1>;
	let mut v1425: R<1>;
	let mut v1426: R<1>;
	let mut v1427: R<1>;
	let mut v1428: bool;
	let mut v1431: R<1>;
	let mut v1432: R<1>;
	let mut v1433: R<1>;
	let mut v1516: R<1>;
	let mut v1518: R<1>;
	let mut v540: R<1>;
	let mut v541: R<1>;
	let mut v542: R<1>;
	let mut v545: R<1>;
	let mut v558: bool;
	let mut v701: R<1>;
	let mut v702: R<1>;
	let mut v704: R<1>;
	let mut v705: R<1>;
	let mut v706: R<1>;
	let mut v707: R<1>;
	let mut v709: R<1>;
	let mut v710: R<1>;
	let mut v713: R<1>;
	let mut v715: R<1>;
	let mut v716: u32;
	let mut v717: R<1>;
	let mut v718: R<1>;
	let mut v719: R<1>;
	let mut v720: R<1>;
	let mut v721: R<1>;
	let mut v1280: u32;
	let mut v1437: R<2>;
	let mut v1438: R<1>;
	let mut v1440: R<1>;
	let mut v1441: R<1>;
	let mut v1442: R<1>;
	let mut v1443: R<1>;
	let mut v1444: R<1>;
	let mut v1445: R<1>;
	let mut v1451: R<1>;
	let mut v1452: R<1>;
	let mut v1455: R<1>;
	let mut v1456: R<1>;
	let mut v1457: R<1>;
	let mut v1458: R<1>;
	let mut v1434: R<1>;
	let mut v1435: bool;
	let mut v546: R<1>;
	let mut v547: R<1>;
	let mut v548: R<1>;
	let mut v549: R<1>;
	let mut v550: bool;
	let mut v569: R<1>;
	let mut v572: R<1>;
	let mut v573: R<1>;
	let mut v574: bool;
	let mut v560: R<1>;
	let mut v722: bool;
	let mut v1460: R<1>;
	let mut v1461: R<1>;
	let mut v1462: R<1>;
	let mut v1463: R<1>;
	let mut v1464: R<1>;
	let mut v1466: R<1>;
	let mut v1467: R<1>;
	let mut v1468: R<1>;
	let mut v1469: R<1>;
	let mut v1470: R<1>;
	let mut v1471: bool;
	let mut v1507: u32;
	let mut v552: u32;
	let mut v577: u64;
	let mut v581: R<1>;
	let mut v582: R<1>;
	let mut v583: R<1>;
	let mut v584: R<1>;
	let mut v585: bool;
	let mut v562: R<1>;
	let mut v565: R<1>;
	let mut v566: R<1>;
	let mut v567: bool;
	let mut v733: R<1>;
	let mut v734: R<1>;
	let mut v735: bool;
	let mut v724: R<1>;
	let mut v725: R<1>;
	let mut v726: R<1>;
	let mut v727: R<1>;
	let mut v728: R<1>;
	let mut v1475: R<1>;
	let mut v1491: R<2>;
	let mut v1492: R<2>;
	let mut v1499: R<2>;
	let mut v1500: R<2>;
	let mut v588: u32;
	let mut v591: R<2>;
	let mut v592: R<1>;
	let mut v593: R<1>;
	let mut v594: R<2>;
	let mut v595: R<1>;
	let mut v597: R<1>;
	let mut v600: R<1>;
	let mut v601: R<1>;
	let mut v602: bool;
	let mut v738: R<2>;
	let mut v740: R<1>;
	let mut v742: R<1>;
	let mut v743: R<1>;
	let mut v744: R<1>;
	let mut v745: R<1>;
	let mut v746: R<1>;
	let mut v747: bool;
	let mut v729: R<1>;
	let mut v730: bool;
	let mut v605: R<1>;
	let mut v608: R<1>;
	let mut v609: u32;
	let mut v610: R<1>;
	let mut v750: R<2>;
	let mut v751: R<2>;
	let mut v752: R<1>;
	let mut v754: R<1>;
	let mut v755: R<1>;
	let mut v756: R<1>;
	let mut v757: R<1>;
	let mut v758: R<1>;
	let mut v759: bool;
	let mut v762: R<1>;
	let mut v763: R<1>;
	let mut v764: R<1>;
	let mut v765: R<1>;
	let mut v793: R<1>;
	let mut v794: R<1>;
	let mut v795: bool;
	let mut v611: bool;
	let mut v769: R<1>;
	let mut v770: R<1>;
	let mut v771: R<1>;
	let mut v772: bool;
	let mut v766: R<1>;
	let mut v767: bool;
	let mut v798: R<1>;
	let mut v799: R<1>;
	let mut v802: R<1>;
	let mut v613: bool;
	let mut v775: R<2>;
	let mut v776: R<1>;
	let mut v778: R<1>;
	let mut v781: R<1>;
	let mut v790: u32;
	let mut v803: R<1>;
	let mut v804: bool;
	let mut v617: R<1>;
	let mut v620: R<1>;
	let mut v782: R<1>;
	let mut v783: R<1>;
	let mut v784: R<1>;
	let mut v786: R<1>;
	let mut v787: R<1>;
	let mut v788: R<1>;
	let mut v813: R<1>;
	let mut v814: u32;
	let mut v815: R<1>;
	let mut v808: R<1>;
	let mut v809: R<1>;
	let mut v810: R<1>;
	let mut v811: R<1>;
	let mut v621: R<1>;
	let mut v622: R<1>;
	let mut v623: bool;
	let mut v816: bool;
	let mut v628: R<1>;
	let mut v629: R<1>;
	let mut v630: R<1>;
	let mut v631: R<1>;
	let mut v632: R<1>;
	let mut v633: R<1>;
	let mut v634: bool;
	let mut v837: bool;
	let mut v818: R<1>;
	let mut v879: R<1>;
	let mut v880: R<1>;
	let mut v881: R<1>;
	let mut v884: R<1>;
	let mut v885: R<1>;
	let mut v886: R<1>;
	let mut v887: R<1>;
	let mut v888: R<1>;
	let mut v889: R<1>;
	let mut v890: R<1>;
	let mut v892: R<1>;
	let mut v894: R<1>;
	let mut v895: R<1>;
	let mut v897: R<1>;
	let mut v898: R<1>;
	let mut v899: bool;
	let mut v902: R<1>;
	let mut v903: R<1>;
	let mut v904: R<1>;
	let mut v905: R<1>;
	let mut v906: R<1>;
	let mut v637: R<1>;
	let mut v638: R<1>;
	let mut v639: R<2>;
	let mut v642: R<2>;
	let mut v841: R<1>;
	let mut v844: R<1>;
	let mut v819: R<1>;
	let mut v821: R<1>;
	let mut v822: R<1>;
	let mut v823: R<1>;
	let mut v824: R<1>;
	let mut v825: R<1>;
	let mut v826: R<1>;
	let mut v828: R<1>;
	let mut v829: R<1>;
	let mut v830: R<1>;
	let mut v831: R<1>;
	let mut v832: R<1>;
	let mut v833: R<1>;
	let mut v834: R<1>;
	let mut v835: R<1>;
	let mut v911: R<1>;
	let mut v914: R<1>;
	let mut v915: R<1>;
	let mut v916: R<1>;
	let mut v917: bool;
	let mut v907: R<1>;
	let mut v908: R<1>;
	let mut v909: bool;
	let mut v643: R<2>;
	let mut v648: R<1>;
	let mut v650: R<1>;
	let mut v652: R<1>;
	let mut v655: R<1>;
	let mut v656: R<1>;
	let mut v657: R<1>;
	let mut v658: R<1>;
	let mut v659: bool;
	let mut v845: R<1>;
	let mut v846: R<1>;
	let mut v847: bool;
	let mut v920: R<1>;
	let mut v921: R<1>;
	let mut v922: bool;
	let mut v925: R<1>;
	let mut v955: R<1>;
	let mut v958: R<1>;
	let mut v959: R<1>;
	let mut v960: bool;
	let mut v661: u32;
	let mut v853: R<2>;
	let mut v854: R<1>;
	let mut v856: R<1>;
	let mut v857: R<1>;
	let mut v858: R<1>;
	let mut v859: bool;
	let mut v939: R<1>;
	let mut v940: R<1>;
	let mut v941: R<1>;
	let mut v942: bool;
	let mut v945: R<1>;
	let mut v928: R<1>;
	let mut v929: R<1>;
	let mut v930: R<1>;
	let mut v931: R<1>;
	let mut v934: R<1>;
	let mut v935: R<1>;
	let mut v937: R<1>;
	let mut v964: R<1>;
	let mut v965: R<1>;
	let mut v966: bool;
	let mut v969: R<1>;
	let mut v970: R<1>;
	let mut v862: R<1>;
	let mut v865: R<1>;
	let mut v868: R<1>;
	let mut v948: R<1>;
	let mut v949: R<1>;
	let mut v952: R<1>;
	let mut v946: R<1>;
	let mut v1022: R<1>;
	let mut v1023: R<1>;
	let mut v1025: R<1>;
	let mut v1026: R<1>;
	let mut v1028: R<1>;
	let mut v1029: R<1>;
	let mut v1033: R<1>;
	let mut v1036: R<1>;
	let mut v980: R<2>;
	let mut v993: R<2>;
	let mut v995: R<1>;
	let mut v1003: R<2>;
	let mut v1004: R<2>;
	let mut v1011: R<2>;
	let mut v1135: R<1>;
	let mut v1136: u32;
	let mut v1137: R<1>;
	let mut v869: R<1>;
	let mut v870: R<1>;
	let mut v871: R<1>;
	let mut v872: R<1>;
	let mut v873: bool;
	let mut v953: R<1>;
	let mut v1038: R<1>;
	let mut v1039: R<1>;
	let mut v1040: bool;
	let mut v1138: bool;
	let mut v875: u32;
	let mut v1042: R<2>;
	let mut v1044: R<1>;
	let mut v1045: R<1>;
	let mut v1046: R<1>;
	let mut v1047: R<1>;
	let mut v1048: bool;
	let mut v1051: R<1>;
	let mut v1157: R<1>;
	let mut v1158: R<1>;
	let mut v1159: bool;
	let mut v1140: R<1>;
	let mut v1058: R<2>;
	let mut v1059: R<2>;
	let mut v1060: R<1>;
	let mut v1062: R<1>;
	let mut v1065: R<1>;
	let mut v1053: R<1>;
	let mut v1054: R<1>;
	let mut v1055: R<1>;
	let mut v1056: bool;
	let mut v1162: R<2>;
	let mut v1164: R<1>;
	let mut v1165: R<2>;
	let mut v1166: R<2>;
	let mut v1167: R<1>;
	let mut v1168: R<1>;
	let mut v1170: R<1>;
	let mut v1174: R<2>;
	let mut v1177: R<1>;
	let mut v1178: R<1>;
	let mut v1179: bool;
	let mut v1150: R<1>;
	let mut v1152: R<1>;
	let mut v1153: R<1>;
	let mut v1154: R<1>;
	let mut v1066: R<1>;
	let mut v1067: R<1>;
	let mut v1068: bool;
	let mut v1117: R<1>;
	let mut v1120: R<1>;
	let mut v1182: R<2>;
	let mut v1183: R<1>;
	let mut v1184: R<1>;
	let mut v1187: R<1>;
	let mut v1188: R<1>;
	let mut v1189: R<1>;
	let mut v1190: R<1>;
	let mut v1195: R<2>;
	let mut v1196: R<1>;
	let mut v1197: R<1>;
	let mut v1198: bool;
	let mut v1201: R<1>;
	let mut v1202: R<1>;
	let mut v1070: R<2>;
	let mut v1071: R<2>;
	let mut v1072: R<1>;
	let mut v1074: R<1>;
	let mut v1075: R<1>;
	let mut v1076: bool;
	let mut v1125: R<1>;
	let mut v1126: R<1>;
	let mut v1127: R<1>;
	let mut v1128: R<1>;
	let mut v1129: R<1>;
	let mut v1130: R<1>;
	let mut v1131: R<1>;
	let mut v1241: R<1>;
	let mut v1242: R<1>;
	let mut v1243: R<1>;
	let mut v1244: R<1>;
	let mut v1245: R<1>;
	let mut v1246: R<1>;
	let mut v1247: bool;
	let mut v1203: R<1>;
	let mut v1205: R<1>;
	let mut v1208: R<1>;
	let mut v1209: R<1>;
	let mut v1212: R<1>;
	let mut v1224: R<2>;
	let mut v1225: R<2>;
	let mut v1232: R<2>;
	let mut v1233: R<2>;
	let mut v1238: R<1>;
	let mut v1239: bool;
	let mut v1084: R<1>;
	let mut v1086: R<1>;
	let mut v1087: R<1>;
	let mut v1088: R<1>;
	let mut v1089: R<1>;
	let mut v1090: bool;
	let mut v1251: R<1>;
	let mut v1254: R<1>;
	let mut v1255: R<1>;
	let mut v1256: R<1>;
	let mut v1257: bool;
	let mut v1277: u32;
	let mut v1094: R<1>;
	let mut v1096: R<1>;
	let mut v1097: R<1>;
	let mut v1099: R<1>;
	let mut v1100: R<1>;
	let mut v1102: R<1>;
	let mut v1103: R<1>;
	let mut v1108: R<1>;
	let mut v1111: R<1>;
	let mut v1260: R<1>;
	let mut v1263: R<1>;
	let mut v1112: R<1>;
	let mut v1113: R<1>;
	let mut v1114: R<1>;
	let mut v1264: bool;
	let mut v1267: R<1>;
	let mut v1268: R<1>;
	let mut v1271: R<1>;
	let mut v1274: R<1>;
	'b5: {
		v24 = k;
		v33 = R([vdupq_n_u32(0); 1]);
		v36 = 0u32;
		v42 = 0i64;
		v58 = (l64(a0)[first(&v24) & 15] as u64);
		v60 = eq64(a0, splat64(v58 as u64));
		v61 = bic_r(v24, v60);
		v62 = (l64(a1)[first(&v24) & 15] as u64);
		v64 = eq64(a1, splat64(v62 as u64));
		v65 = bic_r(v24, v64);
		v66 = orr_r(v61, v65);
		v67 = (l64(a5)[first(&v24) & 15] as u64);
		v69 = eq64(a5, splat64(v67 as u64));
		v70 = bic_r(v24, v69);
		v71 = orr_r(v66, v70);
		v72 = any(&v71);
		if v72 {
			v74 = id09845e3d59870c9(cx, fp.wrapping_add(20480), v24, a0, a2);
			v76 = ceq_r(v74, splat(4294967295u32 as u32));
			v77 = and_r(v24, v76);
			v78 = bic_r(v24, v77);
			v79 = any(&v78);
			if v79 {
				v85 = add64(a0, splat64(176u64 as u64));
				v86 = lda_u32(v85, v78);
				v87 = i9713e780f8a96329(cx, fp.wrapping_add(20480), v78, a0, v86, a2, splat(0u32 as u32));
				v88 = lda_u32(v85, v78);
				v89 = i9713e780f8a96329(cx, fp.wrapping_add(20480), v78, a0, v88, a2, splat(1u32 as u32));
				v90 = lda_u32(v85, v78);
				v91 = i9713e780f8a96329(cx, fp.wrapping_add(20480), v78, a0, v90, a2, splat(2u32 as u32));
				v92 = idf6586a4a51c0e5a(cx, fp.wrapping_add(20480), v78, a0, a1, v87, v89);
				v94 = lda_u32(add64(a1, splat64(436u64 as u64)), v78);
				v95 = cat_w(v94, R([vdupq_n_u32(0); 1]));
				v97 = lda_u32(add64(a1, splat64(432u64 as u64)), v78);
				v98 = cat_w(v97, R([vdupq_n_u32(0); 1]));
				v100 = lda_u32(add64(a1, splat64(440u64 as u64)), v78);
				v101 = cat_w(v100, R([vdupq_n_u32(0); 1]));
				v102 = fla((fp as u64).wrapping_add(12288), 4);
				v1521 = (fp as u64).wrapping_add(12288);
				v103 = ic8a1742e624090a3(cx, fp.wrapping_add(20480), v78, a0, v87, v89, splat(if true { u32::MAX } else { 0 }), splat64((0i64 as i64) as u64), splat64((0i64 as i64) as u64));
				{ let v = v103; { let o: R<1> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(12288)).wrapping_add(0) as *const u32).add(16 * r)))); let w: R<1> = bsl_r(v78, v, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(12288)).wrapping_add(0) as *mut u32).add(16 * r), w.0[r]); } } }
				(v107, v108, v109, v110, v111, v112, v113, v114) = (v78, splat64((0i64 as i64) as u64), splat64((0i64 as i64) as u64), splat(if true { u32::MAX } else { 0 }), splat(0u32 as u32), splat(4294967295u32 as u32), splat(0u32 as u32), splat(4294967295u32 as u32));
				'l6: loop {
					'b11: {
						v115 = any(&v107);
						if v115 {
							v153 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((fp as u64).wrapping_add(12288)).wrapping_add(0) as *const u32).add(16 * r))));
							v155 = cne_r(v153, splat(4294967295u32 as u32));
							v156 = and_r(v107, v155);
							v157 = any(&v156);
							if v157 {
								v160 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((fp as u64).wrapping_add(12288)).wrapping_add(0) as *const u32).add(16 * r))));
								v161 = add64(a0, splat64(180u64 as u64));
								v162 = lda_u32(v161, v156);
								v163 = i9713e780f8a96329(cx, fp.wrapping_add(28160), v156, a0, v162, v160, splat(2u32 as u32));
								v164 = bsl_w(v156, v163, v108);
								v165 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((fp as u64).wrapping_add(12288)).wrapping_add(0) as *const u32).add(16 * r))));
								v166 = lda_u32(v161, v156);
								v167 = i9713e780f8a96329(cx, fp.wrapping_add(28160), v156, a0, v166, v165, splat(3u32 as u32));
								v168 = bsl_w(v156, v167, v109);
								v169 = bsl_r(v156, splat(if false { u32::MAX } else { 0 }), v110);
								v170 = lda_u32(v161, v156);
								v171 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((fp as u64).wrapping_add(12288)).wrapping_add(0) as *const u32).add(16 * r))));
								v172 = i9713e780f8a96329(cx, fp.wrapping_add(20480), v156, a0, v170, v171, splat(4u32 as u32));
								v173 = i4a8d23049f5ffe3f(cx, fp.wrapping_add(20480), v156, a1, v172);
								v175 = ceq_r(v173, R([vdupq_n_u32(0); 1]));
								v176 = and_r(v156, v175);
								v178 = bsl_r(v176, add_r(v111, splat(1u32 as u32)), v111);
								v179 = cgt_r(a3, splat(0u32 as u32));
								v182 = and_r(v179, ceq_r(v178, a3));
								v183 = and_r(v176, v182);
								v184 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((fp as u64).wrapping_add(12288)).wrapping_add(0) as *const u32).add(16 * r))));
								v185 = bsl_r(v183, v184, v112);
								v186 = bsl_r(v183, v113, v114);
								v188 = bsl_r(v156, add_r(v113, splat(1u32 as u32)), v113);
								v189 = bic_r(v156, v77);
								v190 = any(&v189);
								if v190 {
									v193 = ic8a1742e624090a3(cx, fp.wrapping_add(20480), v189, a0, v87, v89, v169, v164, v168);
									{ let v = v193; { let o: R<1> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(12288)).wrapping_add(0) as *const u32).add(16 * r)))); let w: R<1> = bsl_r(v189, v, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(12288)).wrapping_add(0) as *mut u32).add(16 * r), w.0[r]); } } }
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
						v121 = ceq_r(v92, R([vdupq_n_u32(0); 1]));
						v124 = and_r(v121, ceq_r(a3, add_r(v117, splat(1u32 as u32))));
						v125 = ((-1i64 as i32) as i64);
						v126 = ic58e42d85396a18f(cx, fp.wrapping_add(20480), v78, a0, v87, v89, splat64(v125 as u64), splat64(v125 as u64));
						v129 = add64(a1, cat_w(add_r(a4, splat(0u32 as u32)), R([vdupq_n_u32(0); 1])));
						sta_u32_o(v129, v78, (lo::<1, 2>(v87)));
						v134 = add64(a1, cat_w(add_r(a4, splat(4u32 as u32)), R([vdupq_n_u32(0); 1])));
						sta_u32_o(v134, v78, (lo::<1, 2>(v89)));
						v139 = add64(a1, cat_w(add_r(a4, splat(8u32 as u32)), R([vdupq_n_u32(0); 1])));
						v140 = lo::<1, 2>(v91);
						sta_u32_o(v139, v78, v140);
						v144 = add64(a1, cat_w(add_r(a4, splat(12u32 as u32)), R([vdupq_n_u32(0); 1])));
						v145 = add64(a0, splat64(204u64 as u64));
						v146 = lda_u32(v145, v78);
						v148 = ceq_r(v146, splat(4294967295u32 as u32));
						v149 = and_r(v78, v148);
						v150 = bic_r(v78, v149);
						v151 = any(&v150);
						if v151 {
							'b19: {
								v197 = lda_u32(v145, v150);
								v198 = (words1(v197)[first(&v150) & 15] as u32);
								v199 = i6ce0bc1e6fa33a63(cx, fp.wrapping_add(28672), v150, a0, v198, 0u32, v87);
								v201 = ceq_r(v199, splat(4294967295u32 as u32));
								v202 = bic_r(v150, v201);
								v203 = any(&v202);
								if v203 {
									v253 = lda_u32(v145, v202);
									v254 = i9713e780f8a96329(cx, fp.wrapping_add(28672), v202, a0, v253, v199, splat(1u32 as u32));
									v256 = bsl_r(v202, (lo::<1, 2>(v254)), splat(4294967295u32 as u32));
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
						sta_u32_o(add64(a1, cat_w(add_r(a4, splat(16u32 as u32)), R([vdupq_n_u32(0); 1]))), v78, v118);
						v214 = add64(a1, cat_w(add_r(a4, splat(20u32 as u32)), R([vdupq_n_u32(0); 1])));
						v215 = v92;
						v216 = bic_r(v78, v215);
						v217 = v124;
						v218 = bic_r(v216, v217);
						sta_u32_o(v214, v78, bsl_r(v216, bsl_r(v218, splat(1u32 as u32), splat(2u32 as u32)), splat(0u32 as u32)));
						v224 = add64(a1, cat_w(add_r(a4, splat(24u32 as u32)), R([vdupq_n_u32(0); 1])));
						v225 = bic_r(v78, v217);
						sta_u32_o(v224, v78, add_r(v119, bsl_r(v225, splat(0u32 as u32), splat(1u32 as u32))));
						v231 = add64(a1, cat_w(add_r(a4, splat(28u32 as u32)), R([vdupq_n_u32(0); 1])));
						sta_u32(v231, v78, splat(0u32 as u32));
						sta_u32_o(add64(a1, cat_w(add_r(a4, splat(32u32 as u32)), R([vdupq_n_u32(0); 1]))), v78, v126);
						sta_u32_o(add64(a1, cat_w(add_r(a4, splat(36u32 as u32)), R([vdupq_n_u32(0); 1]))), v78, a2);
						sta_u32_o(add64(a1, cat_w(add_r(a4, splat(40u32 as u32)), R([vdupq_n_u32(0); 1]))), v78, a3);
						sta_u32_o(add64(a1, cat_w(add_r(a4, splat(44u32 as u32)), R([vdupq_n_u32(0); 1]))), v78, splat(0u32 as u32));
						{ let v = splat(0u32 as u32); { let o: R<1> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(12288)).wrapping_add(0) as *const u32).add(16 * r)))); let w: R<1> = bsl_r(v78, v, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(12288)).wrapping_add(0) as *mut u32).add(16 * r), w.0[r]); } } }
						v250 = and_r(v78, v217);
						v251 = any(&v250);
						if v251 {
							sta_u32_o(add64(a1, cat_w(add_r(a4, splat(48u32 as u32)), R([vdupq_n_u32(0); 1]))), v250, splat(7u32 as u32));
							sta_u32_o(add64(a1, cat_w(add_r(a4, splat(52u32 as u32)), R([vdupq_n_u32(0); 1]))), v250, v140);
							sta_u32_o(add64(a1, cat_w(add_r(a4, splat(56u32 as u32)), R([vdupq_n_u32(0); 1]))), v250, v126);
							sta_u32_o(add64(a1, cat_w(add_r(a4, splat(60u32 as u32)), R([vdupq_n_u32(0); 1]))), v250, splat(511u32 as u32));
							sta_u32_o(add64(a1, cat_w(add_r(a4, splat(64u32 as u32)), R([vdupq_n_u32(0); 1]))), v250, splat(4294967295u32 as u32));
							sta_u32_o(add64(a1, cat_w(add_r(a4, splat(68u32 as u32)), R([vdupq_n_u32(0); 1]))), v250, splat(4294967295u32 as u32));
							sta_u32_o(add64(a1, cat_w(add_r(a4, splat(72u32 as u32)), R([vdupq_n_u32(0); 1]))), v250, splat(0u32 as u32));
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
												v319 = i85c11eb59159820f(cx, fp.wrapping_add(20480), v314, a0, v87, v89, splat64(v125 as u64), splat64(v125 as u64), splat64(((v300 as i64)) as u64));
												v321 = ceq_r(v319, splat(4294967295u32 as u32));
												v322 = and_r(v314, v321);
												v323 = bsl_r(v322, splat(8u32 as u32), v301);
												v324 = orr_r(v302, v322);
												v325 = bic_r(v314, v324);
												v326 = any(&v325);
												if v326 {
													'b46: {
														v329 = cat_w(v319, R([vdupq_n_u32(0); 1]));
														v330 = fla((fp as u64).wrapping_add(13824), 8);
														v331 = if66cce7052d3098d(cx, fp.wrapping_add(20480), v325, a0, v87, v329, v330);
														v333 = 20u32.wrapping_add(4u32.wrapping_mul(v300));
														v337 = add64(a1, cat_w(add_r(a4, splat(4u32.wrapping_mul(v333) as u32)), R([vdupq_n_u32(0); 1])));
														sta_u32(v337, v325, splat(0u32 as u32));
														v340 = ceq_r(v331, splat(1u32 as u32));
														v341 = and_r(v325, v340);
														v342 = bic_r(v325, v340);
														v343 = any(&v341);
														if v343 {
															v352 = ld64n((fp as u64).wrapping_add(13824) as u64);
															v353 = i5dd39f49f1dc9e57(cx, fp.wrapping_add(20480), v341, a1, a4, splat(v333 as u32), v352);
															v355 = cne_r(v353, splat(4294967295u32 as u32));
															v356 = and_r(v341, v355);
															v357 = bic_r(v341, v355);
															v358 = bsl_r(v356, splat(3u32 as u32), v331);
															v364 = lda_u32(add64(a1, cat_w(add_r(a4, mul_r(splat(4u32 as u32), add_r(v353, splat(1u32 as u32)))), R([vdupq_n_u32(0); 1]))), v356);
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
														sta_u32(add64(a1, cat_w(add_r(a4, splat(4u32.wrapping_mul(v333.wrapping_add(1u32)) as u32)), R([vdupq_n_u32(0); 1]))), v382, v370);
														v409 = add64(a1, cat_w(add_r(a4, splat(4u32.wrapping_mul(v333.wrapping_add(2u32)) as u32)), R([vdupq_n_u32(0); 1])));
														v410 = ld64n((fp as u64).wrapping_add(13824) as u64);
														sta_u32(v409, v382, (lo::<1, 2>(v410)));
														v417 = add64(a1, cat_w(add_r(a4, splat(4u32.wrapping_mul(v333.wrapping_add(3u32)) as u32)), R([vdupq_n_u32(0); 1])));
														v418 = ld64n((fp as u64).wrapping_add(13824) as u64);
														sta_u32(v417, v382, (lo::<1, 2>(shr64(v418, (32u64 as u32) % 64))));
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
									sta_u32_o(add64(a1, cat_w(add_r(a4, splat(76u32 as u32)), R([vdupq_n_u32(0); 1]))), v309, v307);
									v435 = bsl_r(v309, add_r(splat(12u32 as u32), add_r(splat(8u32 as u32), mul_r(splat(4u32 as u32), v126))), splat(12u32 as u32));
									{ let v = splat(1u32 as u32); { let o: R<1> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(12288)).wrapping_add(0) as *const u32).add(16 * r)))); let w: R<1> = bsl_r(v309, v, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(12288)).wrapping_add(0) as *mut u32).add(16 * r), w.0[r]); } } }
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
																		v540 = i7fa13310cd2ab6c1(cx, fp.wrapping_add(20480), v536, a0, v87, v89, splat(v514 as u32));
																		v541 = ic79373d7a15be0d0(cx, fp.wrapping_add(20480), v536, a0, a1, a4, v445, v87, v89, v540, v92, v124, v91);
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
														v565 = and_r(v562, ceq_r(v520, R([vdupq_n_u32(0); 1])));
														v566 = and_r(v519, v565);
														v567 = any(&v566);
														if v567 {
															v591 = add64(a0, splat64(180u64 as u64));
															v592 = lda_u32(v591, v566);
															v593 = i7fa13310cd2ab6c1(cx, fp.wrapping_add(20480), v566, a0, v87, v89, v560);
															v594 = i9713e780f8a96329(cx, fp.wrapping_add(20480), v566, a0, v592, v593, splat(4u32 as u32));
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
																				v628 = lda_u8(add64(a5, cat_w(add_r(a6, splat(v609 as u32)), R([vdupq_n_u32(0); 1]))), v622);
																				v629 = v628;
																				v630 = clt_r(v629, v119);
																				v631 = v630;
																				v632 = and_r(v622, v631);
																				v633 = bic_r(v622, v631);
																				v634 = any(&v632);
																				if v634 {
																					v637 = lda_u32(v591, v632);
																					v638 = i7fa13310cd2ab6c1(cx, fp.wrapping_add(20480), v632, a0, v87, v89, v629);
																					v639 = i9713e780f8a96329(cx, fp.wrapping_add(20480), v632, a0, v637, v638, splat(4u32 as u32));
																					v642 = v639;
																					break 'b164;
																				} else {
																					v642 = splat64(v42 as u64);
																					break 'b164;
																				}
																			}
																			v643 = bsl_w(v633, v95, v642);
																			v648 = and_r(v630, eq64(and_r(shrv64(v444, and_r(lo::<1, 2>(cat_w(v628, R([vdupq_n_u32(0); 1]))), splat(63))), splat64(1u64 as u64)), splat64(0u64 as u64)));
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
											v486 = bsl_w(v461, orr_r(v444, shlv64(splat64(1u64 as u64), and_r(lo::<1, 2>(cat_w(v482, R([vdupq_n_u32(0); 1]))), splat(63)))), v444);
											v487 = i7fa13310cd2ab6c1(cx, fp.wrapping_add(20480), v461, a0, v87, v89, v482);
											v488 = fla((fp as u64).wrapping_add(13824), 8);
											v489 = add64(a0, splat64(180u64 as u64));
											v490 = lda_u32(v489, v461);
											v491 = i9713e780f8a96329(cx, fp.wrapping_add(28160), v461, a0, v490, v487, splat(2u32 as u32));
											stj_u64(v461, v491, |j| (((fp as u64).wrapping_add(13824)).wrapping_add(j as u64 * 8)) as *mut u8);
											v493 = lda_u32(v489, v461);
											v494 = i9713e780f8a96329(cx, fp.wrapping_add(28160), v461, a0, v493, v487, splat(3u32 as u32));
											v495 = lda_u32(v489, v461);
											v496 = i9713e780f8a96329(cx, fp.wrapping_add(20480), v461, a0, v495, v487, splat(4u32 as u32));
											v497 = lda_u32(v489, v461);
											v498 = i9713e780f8a96329(cx, fp.wrapping_add(20480), v461, a0, v497, v487, splat(5u32 as u32));
											v499 = ld64n((fp as u64).wrapping_add(13824) as u64);
											v500 = ic58e42d85396a18f(cx, fp.wrapping_add(20480), v461, a0, v87, v89, v499, v494);
											v502 = eq64(v496, v101);
											v503 = and_r(v461, v502);
											v504 = any(&v503);
											if v504 {
												v664 = fla((fp as u64).wrapping_add(15104), 4);
												v1522 = (fp as u64).wrapping_add(15104);
												{ let v = v445; { let o: R<1> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(15104)).wrapping_add(0) as *const u32).add(16 * r)))); let w: R<1> = bsl_r(v503, v, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(15104)).wrapping_add(0) as *mut u32).add(16 * r), w.0[r]); } } }
												v666 = i08dd8fae417ceaaa(cx, fp.wrapping_add(20480), v503, a0, a1, a4, v445, v87, v89, v487, v1521, v1522);
												v668 = cne_r(v666, splat(0u32 as u32));
												v669 = and_r(v503, v668);
												v670 = bsl_r(v669, v666, v447);
												v671 = orr_r(v446, v669);
												v672 = bic_r(v503, v671);
												v673 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((fp as u64).wrapping_add(15104)).wrapping_add(0) as *const u32).add(16 * r))));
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
																	v740 = i85c11eb59159820f(cx, fp.wrapping_add(20480), v734, a0, v87, v89, v738, v494, splat64(((v716 as i64)) as u64));
																	v742 = ceq_r(v740, splat(4294967295u32 as u32));
																	v743 = and_r(v734, v742);
																	v744 = bsl_r(v743, splat(8u32 as u32), v717);
																	v745 = orr_r(v718, v743);
																	v746 = bic_r(v734, v745);
																	v747 = any(&v746);
																	if v747 {
																		v750 = cat_w(v740, R([vdupq_n_u32(0); 1]));
																		v751 = fla((fp as u64).wrapping_add(16640), 8);
																		v752 = if66cce7052d3098d(cx, fp.wrapping_add(20480), v746, a0, v87, v750, v751);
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
																					v776 = i5dd39f49f1dc9e57(cx, fp.wrapping_add(20480), v771, a1, a4, v679, v775);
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
																v798 = ifeb2060a6f9b1ea1(cx, fp.wrapping_add(20480), v794, a1, v498, v500);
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
																					v856 = ne64(cat_w(v854, R([vdupq_n_u32(0); 1])), splat64((0i64 as i64) as u64));
																					v857 = v856;
																					v858 = and_r(v846, v857);
																					v859 = any(&v858);
																					if v859 {
																						v862 = lda_u32(v853, v858);
																						v865 = bsl_r(v858, eq64(cat_w(v862, R([vdupq_n_u32(0); 1])), v498), v856);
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
																v884 = and_r(ceq_r(v700, R([vdupq_n_u32(0); 1])), v726);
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
																		v914 = orr_r(v726, and_r(v911, ceq_r(v124, R([vdupq_n_u32(0); 1]))));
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
																							v948 = i392904ca5e28d4c6(cx, fp.wrapping_add(20480), v941, a0, v498);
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
																				v1044 = i85c11eb59159820f(cx, fp.wrapping_add(20480), v1039, a0, v87, v89, v1042, v494, cat_w(v1036, R([vdupq_n_u32(0); 1])));
																				v1045 = cne_r(v1044, splat(4294967295u32 as u32));
																				v1046 = v1045;
																				v1047 = and_r(v1039, v1046);
																				v1048 = any(&v1047);
																				if v1048 {
																					v1058 = cat_w(v1044, R([vdupq_n_u32(0); 1]));
																					v1059 = fla((fp as u64).wrapping_add(18432), 8);
																					v1060 = if66cce7052d3098d(cx, fp.wrapping_add(20480), v1047, a0, v87, v1058, v1059);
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
																				v1072 = i5dd39f49f1dc9e57(cx, fp.wrapping_add(20480), v1067, a1, a4, v679, v1071);
																				v1074 = cne_r(v1072, splat(4294967295u32 as u32));
																				v1075 = and_r(v1067, v1074);
																				v1076 = any(&v1075);
																				if v1076 {
																					'b224: {
																						v1084 = lda_u32(add64(a1, cat_w(add_r(a4, mul_r(splat(4u32 as u32), add_r(v1072, splat(1u32 as u32)))), R([vdupq_n_u32(0); 1]))), v1075);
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
																	v1125 = orr_r(ceq_r(and_r(v92, ceq_r(v802, splat(6u32 as u32))), R([vdupq_n_u32(0); 1])), v700);
																	v1126 = and_r(v1055, v1125);
																	v1127 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((fp as u64).wrapping_add(12288)).wrapping_add(0) as *const u32).add(16 * r))));
																	v1128 = bsl_r(v1126, v1127, splat(4294967295u32 as u32));
																	v1129 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((fp as u64).wrapping_add(12288)).wrapping_add(0) as *const u32).add(16 * r))));
																	v1130 = bsl_r(v1126, v1129, v1120);
																	v1131 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((fp as u64).wrapping_add(12288)).wrapping_add(0) as *const u32).add(16 * r))));
																	{ let v = add_r(v1131, splat(1u32 as u32)); { let o: R<1> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(12288)).wrapping_add(0) as *const u32).add(16 * r)))); let w: R<1> = bsl_r(v1126, v, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(12288)).wrapping_add(0) as *mut u32).add(16 * r), w.0[r]); } } }
																	(v969, v970) = (v1128, v1130);
																	break 'b186;
																} else {
																	(v969, v970) = (splat(4294967295u32 as u32), splat(255u32 as u32));
																	break 'b186;
																}
															}
															sta_u32(add64(a1, cat_w(add_r(a4, mul_r(splat(4u32 as u32), v679)), R([vdupq_n_u32(0); 1]))), v908, v903);
															v980 = add64(a1, cat_w(add_r(a4, mul_r(splat(4u32 as u32), add_r(v679, splat(1u32 as u32)))), R([vdupq_n_u32(0); 1])));
															sta_u32(v980, v908, (lo::<1, 2>(v498)));
															sta_u32(add64(a1, cat_w(add_r(a4, mul_r(splat(4u32 as u32), add_r(v679, splat(2u32 as u32)))), R([vdupq_n_u32(0); 1]))), v908, v500);
															v993 = add64(a1, cat_w(add_r(a4, mul_r(splat(4u32 as u32), add_r(v679, splat(3u32 as u32)))), R([vdupq_n_u32(0); 1])));
															v995 = orr_r(v904, R(core::array::from_fn(|r| vshlq_u32(v713.0[r], vdupq_n_s32((((8u32 as u32) % 32) as i32))))));
															sta_u32(v993, v908, orr_r(v995, R(core::array::from_fn(|r| vshlq_u32(v905.0[r], vdupq_n_s32((((16u32 as u32) % 32) as i32)))))));
															v1003 = add64(a1, cat_w(add_r(a4, mul_r(splat(4u32 as u32), add_r(v679, splat(4u32 as u32)))), R([vdupq_n_u32(0); 1])));
															v1004 = ld64n((fp as u64).wrapping_add(13824) as u64);
															sta_u32(v1003, v908, (lo::<1, 2>(v1004)));
															v1011 = add64(a1, cat_w(add_r(a4, mul_r(splat(4u32 as u32), add_r(v679, splat(5u32 as u32)))), R([vdupq_n_u32(0); 1])));
															sta_u32(v1011, v908, (lo::<1, 2>(v494)));
															sta_u32(add64(a1, cat_w(add_r(a4, mul_r(splat(4u32 as u32), add_r(v679, splat(6u32 as u32)))), R([vdupq_n_u32(0); 1]))), v908, v969);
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
																				v1164 = i85c11eb59159820f(cx, fp.wrapping_add(20480), v1158, a0, v87, v89, v1162, v494, splat64(((v1136 as i64)) as u64));
																				v1165 = cat_w(v1164, R([vdupq_n_u32(0); 1]));
																				v1166 = fla((fp as u64).wrapping_add(18432), 8);
																				v1167 = if66cce7052d3098d(cx, fp.wrapping_add(20480), v1158, a0, v87, v1165, v1166);
																				v1168 = add_r(v679, splat(8u32 as u32));
																				v1170 = add_r(v1168, splat(4u32.wrapping_mul(v1136) as u32));
																				v1174 = add64(a1, cat_w(add_r(a4, mul_r(splat(4u32 as u32), v1170)), R([vdupq_n_u32(0); 1])));
																				sta_u32(v1174, v1158, splat(0u32 as u32));
																				v1177 = ceq_r(v1167, splat(1u32 as u32));
																				v1178 = and_r(v1158, v1177);
																				v1179 = any(&v1178);
																				if v1179 {
																					v1182 = ld64n((fp as u64).wrapping_add(18432) as u64);
																					v1183 = i5dd39f49f1dc9e57(cx, fp.wrapping_add(20480), v1178, a1, a4, v1170, v1182);
																					v1184 = cne_r(v1183, splat(4294967295u32 as u32));
																					v1187 = and_r(v1184, cge_r(v1183, v679));
																					v1188 = and_r(v1178, v1187);
																					v1189 = bic_r(v1178, v1187);
																					v1190 = bsl_r(v1188, splat(3u32 as u32), v1167);
																					v1195 = add64(a1, cat_w(add_r(a4, mul_r(splat(4u32 as u32), add_r(v1183, splat(1u32 as u32)))), R([vdupq_n_u32(0); 1])));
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
																			sta_u32(add64(a1, cat_w(add_r(a4, mul_r(splat(4u32 as u32), add_r(v1170, splat(1u32 as u32)))), R([vdupq_n_u32(0); 1]))), v1158, v1202);
																			v1224 = add64(a1, cat_w(add_r(a4, mul_r(splat(4u32 as u32), add_r(v1170, splat(2u32 as u32)))), R([vdupq_n_u32(0); 1])));
																			v1225 = ld64n((fp as u64).wrapping_add(18432) as u64);
																			sta_u32(v1224, v1158, (lo::<1, 2>(v1225)));
																			v1232 = add64(a1, cat_w(add_r(a4, mul_r(splat(4u32 as u32), add_r(v1170, splat(3u32 as u32)))), R([vdupq_n_u32(0); 1])));
																			v1233 = ld64n((fp as u64).wrapping_add(18432) as u64);
																			sta_u32(v1232, v1158, (lo::<1, 2>(shr64(v1233, (32u64 as u32) % 64))));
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
																sta_u32(add64(a1, cat_w(add_r(a4, mul_r(splat(4u32 as u32), add_r(v679, splat(7u32 as u32)))), R([vdupq_n_u32(0); 1]))), v908, v1140);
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
										sta_u32_o(add64(a1, cat_w(add_r(a4, mul_r(splat(4u32 as u32), v454)), R([vdupq_n_u32(0); 1]))), v1283, splat(8u32 as u32));
										sta_u32_o(add64(a1, cat_w(add_r(a4, mul_r(splat(4u32 as u32), add_r(v454, splat(1u32 as u32)))), R([vdupq_n_u32(0); 1]))), v1283, v140);
										sta_u32_o(add64(a1, cat_w(add_r(a4, mul_r(splat(4u32 as u32), add_r(v454, splat(2u32 as u32)))), R([vdupq_n_u32(0); 1]))), v1283, splat(0u32 as u32));
										sta_u32_o(add64(a1, cat_w(add_r(a4, mul_r(splat(4u32 as u32), add_r(v454, splat(3u32 as u32)))), R([vdupq_n_u32(0); 1]))), v1283, splat(255u32 as u32));
										sta_u32_o(add64(a1, cat_w(add_r(a4, mul_r(splat(4u32 as u32), add_r(v454, splat(4u32 as u32)))), R([vdupq_n_u32(0); 1]))), v1283, splat(4294967295u32 as u32));
										sta_u32_o(add64(a1, cat_w(add_r(a4, mul_r(splat(4u32 as u32), add_r(v454, splat(5u32 as u32)))), R([vdupq_n_u32(0); 1]))), v1283, splat(4294967295u32 as u32));
										sta_u32_o(add64(a1, cat_w(add_r(a4, mul_r(splat(4u32 as u32), add_r(v454, splat(6u32 as u32)))), R([vdupq_n_u32(0); 1]))), v1283, splat(4294967295u32 as u32));
										sta_u32_o(add64(a1, cat_w(add_r(a4, mul_r(splat(4u32 as u32), add_r(v454, splat(7u32 as u32)))), R([vdupq_n_u32(0); 1]))), v1283, splat(0u32 as u32));
										v1334 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((fp as u64).wrapping_add(12288)).wrapping_add(0) as *const u32).add(16 * r))));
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
									sta_u32_o(add64(a1, cat_w(add_r(a4, mul_r(splat(4u32 as u32), v454)), R([vdupq_n_u32(0); 1]))), v1342, splat(6u32 as u32));
									sta_u32_o(add64(a1, cat_w(add_r(a4, mul_r(splat(4u32 as u32), add_r(v454, splat(1u32 as u32)))), R([vdupq_n_u32(0); 1]))), v1342, v140);
									sta_u32_o(add64(a1, cat_w(add_r(a4, mul_r(splat(4u32 as u32), add_r(v454, splat(2u32 as u32)))), R([vdupq_n_u32(0); 1]))), v1342, v126);
									sta_u32_o(add64(a1, cat_w(add_r(a4, mul_r(splat(4u32 as u32), add_r(v454, splat(3u32 as u32)))), R([vdupq_n_u32(0); 1]))), v1342, splat(255u32 as u32));
									sta_u32_o(add64(a1, cat_w(add_r(a4, mul_r(splat(4u32 as u32), add_r(v454, splat(4u32 as u32)))), R([vdupq_n_u32(0); 1]))), v1342, splat(4294967295u32 as u32));
									sta_u32_o(add64(a1, cat_w(add_r(a4, mul_r(splat(4u32 as u32), add_r(v454, splat(5u32 as u32)))), R([vdupq_n_u32(0); 1]))), v1342, splat(4294967295u32 as u32));
									sta_u32_o(add64(a1, cat_w(add_r(a4, mul_r(splat(4u32 as u32), add_r(v454, splat(6u32 as u32)))), R([vdupq_n_u32(0); 1]))), v1342, splat(4294967295u32 as u32));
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
														v1408 = i85c11eb59159820f(cx, fp.wrapping_add(20480), v1403, a0, v87, v89, splat64(v125 as u64), splat64(v125 as u64), splat64(((v1389 as i64)) as u64));
														v1410 = ceq_r(v1408, splat(4294967295u32 as u32));
														v1411 = and_r(v1403, v1410);
														v1412 = bsl_r(v1411, splat(8u32 as u32), v1390);
														v1413 = orr_r(v1391, v1411);
														v1414 = bic_r(v1403, v1413);
														v1415 = any(&v1414);
														if v1415 {
															'b104: {
																v1418 = cat_w(v1408, R([vdupq_n_u32(0); 1]));
																v1419 = fla((fp as u64).wrapping_add(13824), 8);
																v1420 = if66cce7052d3098d(cx, fp.wrapping_add(20480), v1414, a0, v87, v1418, v1419);
																v1421 = add_r(v454, splat(8u32 as u32));
																v1423 = add_r(v1421, splat(4u32.wrapping_mul(v1389) as u32));
																v1425 = ceq_r(v1420, splat(1u32 as u32));
																v1426 = and_r(v1414, v1425);
																v1427 = bic_r(v1414, v1425);
																v1428 = any(&v1426);
																if v1428 {
																	v1437 = ld64n((fp as u64).wrapping_add(13824) as u64);
																	v1438 = i5dd39f49f1dc9e57(cx, fp.wrapping_add(20480), v1426, a1, a4, v454, v1437);
																	v1440 = ceq_r(v1438, splat(4294967295u32 as u32));
																	v1441 = and_r(v1426, v1440);
																	v1442 = bsl_r(v1441, splat(6u32 as u32), v1412);
																	v1443 = orr_r(v1413, v1441);
																	v1444 = bic_r(v1426, v1443);
																	v1445 = bsl_r(v1444, splat(2u32 as u32), v1420);
																	v1451 = lda_u32(add64(a1, cat_w(add_r(a4, mul_r(splat(4u32 as u32), add_r(v1438, splat(1u32 as u32)))), R([vdupq_n_u32(0); 1]))), v1444);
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
																sta_u32(add64(a1, cat_w(add_r(a4, mul_r(splat(4u32 as u32), v1423)), R([vdupq_n_u32(0); 1]))), v1470, v1455);
																sta_u32(add64(a1, cat_w(add_r(a4, mul_r(splat(4u32 as u32), add_r(v1423, splat(1u32 as u32)))), R([vdupq_n_u32(0); 1]))), v1470, v1458);
																v1491 = add64(a1, cat_w(add_r(a4, mul_r(splat(4u32 as u32), add_r(v1423, splat(2u32 as u32)))), R([vdupq_n_u32(0); 1])));
																v1492 = ld64n((fp as u64).wrapping_add(13824) as u64);
																sta_u32(v1491, v1470, (lo::<1, 2>(v1492)));
																v1499 = add64(a1, cat_w(add_r(a4, mul_r(splat(4u32 as u32), add_r(v1423, splat(3u32 as u32)))), R([vdupq_n_u32(0); 1])));
																v1500 = ld64n((fp as u64).wrapping_add(13824) as u64);
																sta_u32(v1499, v1470, (lo::<1, 2>(shr64(v1500, (32u64 as u32) % 64))));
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
											sta_u32_o(add64(a1, cat_w(add_r(a4, mul_r(splat(4u32 as u32), add_r(v454, splat(7u32 as u32)))), R([vdupq_n_u32(0); 1]))), v1398, v1396);
											v1516 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((fp as u64).wrapping_add(12288)).wrapping_add(0) as *const u32).add(16 * r))));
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
			v81 = i6259823830fac51a(cx, fp.wrapping_add(0), v24, v58, v62, a2, a3, a4, v67, a6, a7);
			v83 = v81;
			break 'b5;
		}
	}
	return v83;
}

/// `layer_kept`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i25a278c2baac6ec2(cx: &Cx, fp: *mut u8, k: R<1>, a0: R<2>, a1: u32, a2: u64, a3: u64) -> R<1> {
	let mut v5: R<1>;
	let mut v82: R<2>;
	let mut v83: u64;
	let mut v84: u64;
	let mut v85: R<2>;
	let mut v86: R<2>;
	let mut v87: u64;
	let mut v88: u64;
	let mut v89: R<2>;
	let mut v17: R<1>;
	let mut v18: R<1>;
	let mut v19: R<1>;
	let mut v20: R<1>;
	let mut v21: bool;
	let mut v23: R<2>;
	let mut v25: R<1>;
	let mut v26: R<1>;
	let mut v31: R<1>;
	let mut v32: R<1>;
	let mut v33: R<1>;
	let mut v34: R<1>;
	let mut v35: bool;
	let mut v38: R<1>;
	let mut v40: R<2>;
	let mut v41: u32;
	let mut v43: i64;
	let mut v45: R<1>;
	let mut v49: R<1>;
	let mut v51: R<1>;
	let mut v52: R<2>;
	let mut v56: R<1>;
	let mut v58: R<1>;
	let mut v59: R<1>;
	let mut v60: R<1>;
	let mut v61: R<1>;
	let mut v62: bool;
	let mut v65: R<2>;
	let mut v67: R<2>;
	let mut v70: R<1>;
	let mut v76: R<1>;
	let mut v79: R<1>;
	'b5: {
		v5 = k;
		v82 = fla((fp as u64).wrapping_add(0), 4);
		v83 = (fp as u64).wrapping_add(0);
		v84 = a2.wrapping_sub(v83);
		v85 = add64(v82, splat64(v84 as u64));
		v86 = fla((fp as u64).wrapping_add(0), 4);
		v87 = (fp as u64).wrapping_add(0);
		v88 = a3.wrapping_sub(v87);
		v89 = add64(v86, splat64(v88 as u64));
		v17 = cne_r(lda_u8(add64(a0, splat64(64u64 as u64)), v5), R([vdupq_n_u32(0); 1]));
		v18 = v17;
		v19 = and_r(v5, v18);
		v20 = bic_r(v5, v19);
		v21 = any(&v20);
		if v21 {
			v23 = lda_u64(a0, v20);
			v25 = lda_u32_o(add64(v23, splat64(220u64 as u64)), v20);
			v26 = ceq_r(v25, splat(0u32 as u32));
			v31 = orr_r(v26, cgt_r(splat(8u32.wrapping_mul(a1.wrapping_add(1u32)) as u32), v25));
			v32 = and_r(v20, v31);
			v33 = orr_r(v19, v32);
			v34 = bic_r(v20, v33);
			v35 = any(&v34);
			if v35 {
				v40 = lda_u64(a0, v34);
				v41 = (!0u32);
				v43 = (((216u32 & v41)) as i64);
				v45 = lda_u32_o(add64(v40, splat64(216u64 as u64)), v34);
				v49 = lo::<1, 2>(add64(splat64(v43 as u64), mul64(sx64(v45), splat64((1i64 as i64) as u64))));
				v51 = add_r(v49, splat(8u32.wrapping_mul(a1) as u32));
				v52 = lda_u64(a0, v34);
				v56 = lda_u32_o(add64(v52, cat_w(add_r(v51, splat(4u32 as u32)), R([vdupq_n_u32(0); 1]))), v34);
				v58 = ceq_r(v56, splat(0u32 as u32));
				v59 = and_r(v34, v58);
				v60 = orr_r(v33, v59);
				v61 = bic_r(v34, v60);
				v62 = any(&v61);
				if v62 {
					v65 = lda_u64(a0, v61);
					v67 = cat_w(and_r(v51, splat(v41 as u32)), R([vdupq_n_u32(0); 1]));
					v70 = lda_u32_o(add64(v65, cat_w(v51, R([vdupq_n_u32(0); 1]))), v61);
					{ let v = (lo::<1, 2>(add64(v67, mul64(sx64(v70), splat64((1i64 as i64) as u64))))); { let o: R<1> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v84 as u64))).wrapping_add(0) as *const u32).add(16 * r)))); let w: R<1> = bsl_r(v61, v, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v84 as u64))).wrapping_add(0) as *mut u32).add(16 * r), w.0[r]); } } }
					v76 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v84 as u64))).wrapping_add(0) as *const u32).add(16 * r))));
					{ let v = add_r(v76, v56); { let o: R<1> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v88 as u64))).wrapping_add(0) as *const u32).add(16 * r)))); let w: R<1> = bsl_r(v61, v, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v88 as u64))).wrapping_add(0) as *mut u32).add(16 * r), w.0[r]); } } }
					v79 = bsl_r(v61, splat(if true { u32::MAX } else { 0 }), splat(if false { u32::MAX } else { 0 }));
					v38 = v79;
					break 'b5;
				} else {
					v38 = splat(if false { u32::MAX } else { 0 });
					break 'b5;
				}
			} else {
				v38 = splat(if false { u32::MAX } else { 0 });
				break 'b5;
			}
		} else {
			v38 = splat(if false { u32::MAX } else { 0 });
			break 'b5;
		}
	}
	return v38;
}

/// `delta_batch_in_inner`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i25b3de82745a3985(cx: &Cx, fp: *mut u8, k: R<1>, a3: R<1>) {
	let a0: u64 = (*cx.argv.add(0) as u64);
	let a1: u64 = (*cx.argv.add(1) as *const u64).read_unaligned();
	let a2: u64 = (*cx.argv.add(2) as *const u64).read_unaligned();
	let mut v6: R<1>;
	let mut v20: u32;
	let mut v21: u32;
	let mut v23: u32;
	let mut v25: u32;
	let mut v27: R<1>;
	let mut v28: R<1>;
	let mut v29: R<1>;
	let mut v30: bool;
	let mut v33: u32;
	let mut v34: bool;
	let mut v43: u64;
	let mut v44: u32;
	let mut v49: u32;
	let mut v56: u64;
	let mut v69: u32;
	let mut v76: u32;
	let mut v105: u32;
	let mut v88: u64;
	let mut v93: u32;
	let mut v97: u32;
	v6 = k;
	v20 = (((a0.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	v21 = (((a0 as u64)) as *const u32).read_unaligned();
	v23 = (((a0.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
	v25 = (((a0.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v27 = cne_r(a3, splat(0u32 as u32));
	v28 = and_r(v6, v27);
	v29 = bic_r(v6, v28);
	v30 = any(&v29);
	if v30 {
		'b5: {
			v33 = (((a2.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
			v34 = (v33 != 0u32);
			if v34 {
				(((a2.wrapping_add((((8u32.wrapping_add(v20) as u64)).wrapping_mul(4u64))) as u64)) as *mut u32).write_unaligned(1u32);
				break 'b5;
			} else {
				v43 = a2.wrapping_add(8u64);
				v44 = (((v43 as u64)) as *const u32).read_unaligned();
				(((v43 as u64)) as *mut u32).write_unaligned(v44.wrapping_add(1u32));
				break 'b5;
			}
		}
		if v30 {
			if ((0u32 < v21)) {
				v49 = 0u32;
				'l10: loop {
					'b13: {
						v56 = a1.wrapping_add((((v49.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64)));
						if v34 {
							(((v56.wrapping_add(364u64) as u64)) as *mut u32).write_unaligned(1u32);
							break 'b13;
						} else {
							break 'b13;
						}
					}
					'b18: {
						if v30 {
							if ((0u32 < v23)) {
								v69 = 0u32;
								'l19: loop {
									'b26: {
										v76 = (((a2.wrapping_add((((v25.wrapping_add(v49.wrapping_mul(v23)).wrapping_add(v69) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
										if ((v76 != 4294967295u32)) {
											v88 = v56.wrapping_add((((60u32.wrapping_add(v69) as u64)).wrapping_mul(4u64)));
											v93 = (((a2.wrapping_add((((72u32.wrapping_add(v76) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
											(((v88 as u64)) as *mut u32).write_unaligned(v93);
											break 'b26;
										} else {
											break 'b26;
										}
									}
									if v30 {
										v97 = v69.wrapping_add(1u32);
										if v30 {
											if ((v97 < v23)) {
												v69 = v97;
												continue 'l19;
											} else {
												break 'b18;
											}
										} else {
											break 'b18;
										}
									} else {
										break 'b18;
									}
								}
							} else {
								break 'b18;
							}
						} else {
							break 'b18;
						}
					}
					if v30 {
						v105 = v49.wrapping_add(1u32);
						if v30 {
							if ((v105 < v21)) {
								v49 = v105;
								continue 'l10;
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

/// `k0_pass_docs`'s chunk of every lane.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i26516a178cb6e8d9(cx: Cx) {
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
	let mut v34: u64;
	let mut v35: u64;
	let mut v38: u32;
	let mut v42: u32;
	let mut v47: u32;
	let mut v52: u32;
	let mut v66: u32;
	let mut v67: R<1>;
	let mut v68: u32;
	let mut v56: u32;
	let mut v61: u32;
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
		v34 = (cx.tg as u64).wrapping_add(0);
		v35 = (cx.tg as u64).wrapping_add(272);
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
	i6009c1d97c01aa9b(cx, fp.wrapping_add(8192), v1, v34, v35, v66, v67, v68);
	return;
}

/// `wv_px_chain`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i267213f868883183(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: u32) -> u32 {
	let mut v3: R<1>;
	let mut v8: u32;
	let mut v12: u32;
	let mut v17: u32;
	let mut v28: u32;
	let mut v19: u32;
	let mut v21: u32;
	let mut v26: u32;
	'b3: {
		v3 = k;
		v8 = (((a0.wrapping_add(520u64) as u64)) as *const u32).read_unaligned();
		if ((a1 < v8)) {
			v12 = (((a0.wrapping_add(524u64) as u64)) as *const u32).read_unaligned();
			v17 = (((a0.wrapping_add(((v12.wrapping_add(4u32.wrapping_mul(a1)) as u64))) as u64)) as *const u32).read_unaligned();
			v28 = v17;
			break 'b3;
		} else {
			v19 = a1.wrapping_sub(v8);
			v21 = (((a0.wrapping_add(532u64) as u64)) as *const u32).read_unaligned();
			v26 = (((a0.wrapping_add(((v21.wrapping_add(4u32.wrapping_mul(v19)) as u64))) as u64)) as *const u32).read_unaligned();
			v28 = v26;
			break 'b3;
		}
	}
	return v28;
}

/// `reach`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i26bf367cc1e72c2e(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: u32, a2: u64) -> bool {
	let mut v3: R<1>;
	let mut v15: u32;
	let mut v26: bool;
	let mut v23: u64;
	let mut v31: u32;
	let mut v29: u32;
	let mut v32: R<1>;
	'b3: {
		v3 = k;
		v15 = (((a0.wrapping_add((((a1 as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
		if ((a2 <= ((v15 as u64)))) {
			v26 = true;
			break 'b3;
		} else {
			'b6: {
				v23 = a0.wrapping_add((((30u32.wrapping_add(a1) as u64)).wrapping_mul(4u64)));
				if ((a2 > 4294967295u64)) {
					v31 = 4294967295u32;
					break 'b6;
				} else {
					v29 = (a2 as u32);
					v31 = v29;
					break 'b6;
				}
			}
			{ let b = bits(&v3); let xs = words1(splat(v31 as u32)); let mut t = 0u32; for j in 0..16 { if b >> j & 1 != 0 { let (r, x) = (t, xs[j]); t = r.max(x); } } let o = if b == 0 { 0 } else { AtomicU32::from_ptr((v23 as u64) as *mut u32).fetch_max(t, Relaxed) }; }
			(((a0.wrapping_add(364u64) as u64)) as *mut u32).write_unaligned(1u32);
			v26 = false;
			break 'b3;
		}
	}
	return v26;
}

/// `consolidate_sort_items`'s chunk of every lane.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i26cbd14741c22b78(cx: Cx) {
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
	i56abe55cce776de4(cx, fp.wrapping_add(8192), v1, v64);
	return;
}

/// `src_of`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i26cf2f84b2f47a66(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: u64, a2: u64, a3: bool) {
	let mut v5: R<1>;
	let mut v28: u64;
	let mut v31: u32;
	let mut v32: u64;
	let mut v33: u64;
	let mut v36: u32;
	let mut v37: u64;
	let mut v38: u64;
	let mut v39: u32;
	let mut v41: u32;
	let mut v43: u32;
	let mut v46: u64;
	let mut v48: u32;
	let mut v49: u64;
	let mut v50: u32;
	let mut v51: u64;
	let mut v52: u32;
	let mut v53: u32;
	let mut v54: u64;
	let mut v55: u32;
	let mut v56: u64;
	let mut v58: u32;
	let mut v63: u32;
	let mut v85: u32;
	let mut v64: u64;
	let mut v65: u64;
	let mut v66: u64;
	let mut v87: u64;
	let mut v88: u32;
	let mut v89: u32;
	let mut v92: u32;
	let mut v93: u32;
	let mut v94: u32;
	let mut v113: u32;
	let mut v95: u64;
	let mut v96: u64;
	let mut v98: u64;
	let mut v102: u32;
	let mut v104: u32;
	let mut v106: u32;
	let mut v107: u32;
	let mut v108: u32;
	let mut v110: u32;
	let mut v111: bool;
	let mut v114: u64;
	let mut v115: u64;
	let mut v116: u64;
	let mut v135: u32;
	let mut v138: u32;
	v5 = k;
	v28 = (fp as u64).wrapping_add(6400);
	core::ptr::copy((a0 as u64) as *const u8, (v28 as u64) as *mut u8, 176);
	v31 = (((a1.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
	v32 = icf4e1a1928d3c175(cx, fp.wrapping_add(27136), v5, a0, v31);
	v33 = v32.wrapping_add(432u64);
	if a3 {
		'b7: {
			v36 = (((a1.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
			v37 = icf4e1a1928d3c175(cx, fp.wrapping_add(27136), v5, a0, v36);
			v38 = v37.wrapping_add(344u64);
			v39 = (((a2 as u64)) as *const u32).read_unaligned();
			v41 = (((v37.wrapping_add(336u64) as u64)) as *const u32).read_unaligned();
			v43 = (((v37.wrapping_add(332u64) as u64)) as *const u32).read_unaligned();
			if ((v41 < v43)) {
				v63 = v41;
				break 'b7;
			} else {
				v63 = v43;
				break 'b7;
			}
		}
		v64 = (fp as u64).wrapping_add(19968);
		v65 = v64.wrapping_add(0u64);
		v66 = v28.wrapping_add(0u64);
		core::ptr::copy((v66 as u64) as *const u8, (v65 as u64) as *mut u8, 176);
		(((v64.wrapping_add(176u64) as u64)) as *mut u64).write_unaligned(v37);
		(((v64.wrapping_add(184u64) as u64)) as *mut u64).write_unaligned(v33);
		(((v64.wrapping_add(192u64) as u64)) as *mut u64).write_unaligned(v38);
		(((v64.wrapping_add(200u64) as u64)) as *mut u32).write_unaligned(4294967295u32);
		(((v64.wrapping_add(204u64) as u64)) as *mut u32).write_unaligned(0u32);
		(((v64.wrapping_add(208u64) as u64)) as *mut u32).write_unaligned(v39);
		(((v64.wrapping_add(212u64) as u64)) as *mut u32).write_unaligned(v63);
		return ;
	} else {
		'b8: {
			v46 = (fp as u64).wrapping_add(13312);
			core::ptr::copy((a2 as u64) as *const u8, (v46 as u64) as *mut u8, 20);
			v48 = (((v46 as u64)) as *const u32).read_unaligned();
			v49 = (fp as u64).wrapping_add(13316);
			v50 = (((v49 as u64)) as *const u32).read_unaligned();
			v51 = (fp as u64).wrapping_add(13320);
			v52 = (((v51 as u64)) as *const u32).read_unaligned();
			v53 = (((v46 as u64)) as *const u32).read_unaligned();
			v54 = icf4e1a1928d3c175(cx, fp.wrapping_add(27136), v5, a0, v53);
			v55 = (((v46 as u64)) as *const u32).read_unaligned();
			v56 = icf4e1a1928d3c175(cx, fp.wrapping_add(27136), v5, a0, v55);
			v58 = (((v56.wrapping_add(328u64) as u64)) as *const u32).read_unaligned();
			if ((v58 == 810440018u32)) {
				v85 = 344u32;
				break 'b8;
			} else {
				v85 = 432u32;
				break 'b8;
			}
		}
		'b12: {
			v87 = v54.wrapping_add(((v85 as u64)));
			v88 = (((v46 as u64)) as *const u32).read_unaligned();
			v89 = (((v49 as u64)) as *const u32).read_unaligned();
			if ((0u32 < v89)) {
				(v92, v93, v94) = (v88, 0u32, 0u32);
				'l11: loop {
					v95 = (fp as u64).wrapping_add(14592);
					v96 = (fp as u64).wrapping_add(17152);
					iee9670ae01b24017(cx, fp.wrapping_add(27136), v5, a0, v92);
					v98 = (fp as u64).wrapping_add(35840);
					core::ptr::copy((v98 as u64) as *const u8, (v96 as u64) as *mut u8, 80);
					core::ptr::copy((v98 as u64) as *const u8, (v95 as u64) as *mut u8, 80);
					v102 = (((v96.wrapping_add(44u64) as u64)) as *const u32).read_unaligned();
					v104 = (((v96.wrapping_add(48u64) as u64)) as *const u32).read_unaligned();
					v106 = (((v96.wrapping_add(52u64) as u64)) as *const u32).read_unaligned();
					v107 = v104.wrapping_sub(v102);
					v108 = ibdf787f1c8a321eb(cx, fp.wrapping_add(27136), v5, v95);
					v110 = v93.wrapping_add(v107.wrapping_add(v108));
					v111 = any(&v5);
					if v111 {
						v135 = v94.wrapping_add(1u32);
						if v111 {
							v138 = (((v49 as u64)) as *const u32).read_unaligned();
							if ((v135 < v138)) {
								(v92, v93, v94) = (v106, v110, v135);
								continue 'l11;
							} else {
								v113 = v110;
								break 'b12;
							}
						} else {
							v113 = v110;
							break 'b12;
						}
					} else {
						v113 = v110;
						break 'b12;
					}
				}
			} else {
				v113 = 0u32;
				break 'b12;
			}
		}
		v114 = (fp as u64).wrapping_add(19968);
		v115 = v114.wrapping_add(0u64);
		v116 = v28.wrapping_add(0u64);
		core::ptr::copy((v116 as u64) as *const u8, (v115 as u64) as *mut u8, 176);
		(((v114.wrapping_add(176u64) as u64)) as *mut u64).write_unaligned(0u64);
		(((v114.wrapping_add(184u64) as u64)) as *mut u64).write_unaligned(v33);
		(((v114.wrapping_add(192u64) as u64)) as *mut u64).write_unaligned(v87);
		(((v114.wrapping_add(200u64) as u64)) as *mut u32).write_unaligned(v48);
		(((v114.wrapping_add(204u64) as u64)) as *mut u32).write_unaligned(v50);
		(((v114.wrapping_add(208u64) as u64)) as *mut u32).write_unaligned(v52);
		(((v114.wrapping_add(212u64) as u64)) as *mut u32).write_unaligned(v113);
		return ;
	}
}

/// `po_entry`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i274e36bd7461e1ab(cx: &Cx, fp: *mut u8, k: R<1>, a0: R<2>, a1: R<2>, a2: R<1>, a3: u64, a4: u64) -> R<1> {
	let mut v1: R<1>;
	let mut v112: R<2>;
	let mut v113: u64;
	let mut v114: u64;
	let mut v115: R<2>;
	let mut v116: R<2>;
	let mut v117: u64;
	let mut v118: u64;
	let mut v119: R<2>;
	let mut v21: R<1>;
	let mut v23: R<2>;
	let mut v25: R<2>;
	let mut v26: R<1>;
	let mut v27: R<2>;
	let mut v30: R<2>;
	let mut v31: R<1>;
	let mut v32: R<1>;
	let mut v34: R<1>;
	let mut v35: R<1>;
	let mut v36: R<1>;
	let mut v37: bool;
	let mut v39: R<1>;
	let mut v40: R<2>;
	let mut v41: R<2>;
	let mut v43: R<1>;
	let mut v48: R<1>;
	let mut v49: u32;
	let mut v50: R<1>;
	let mut v46: R<1>;
	let mut v51: bool;
	let mut v61: R<1>;
	let mut v64: R<1>;
	let mut v65: R<1>;
	let mut v66: bool;
	let mut v53: R<1>;
	let mut v69: R<1>;
	let mut v70: R<1>;
	let mut v71: R<1>;
	let mut v72: R<2>;
	let mut v79: R<1>;
	let mut v82: R<1>;
	let mut v83: R<1>;
	let mut v84: R<1>;
	let mut v85: R<1>;
	let mut v86: bool;
	let mut v55: R<1>;
	let mut v56: R<1>;
	let mut v57: R<1>;
	let mut v58: R<1>;
	let mut v59: bool;
	let mut v89: u32;
	let mut v92: R<2>;
	let mut v93: R<1>;
	let mut v99: R<1>;
	let mut v101: R<2>;
	let mut v107: R<1>;
	let mut v109: R<1>;
	'b4: {
		v1 = k;
		v112 = fla((fp as u64).wrapping_add(0), 4);
		v113 = (fp as u64).wrapping_add(0);
		v114 = a3.wrapping_sub(v113);
		v115 = add64(v112, splat64(v114 as u64));
		v116 = fla((fp as u64).wrapping_add(0), 4);
		v117 = (fp as u64).wrapping_add(0);
		v118 = a4.wrapping_sub(v117);
		v119 = add64(v116, splat64(v118 as u64));
		v21 = lda_u32_o(add64(a0, splat64(180u64 as u64)), v1);
		v23 = lda_u64(add64(a1, splat64(24u64 as u64)), v1);
		v25 = lda_u64(add64(a1, splat64(32u64 as u64)), v1);
		v26 = i7fa13310cd2ab6c1(cx, fp.wrapping_add(21504), v1, a0, v23, v25, a2);
		v27 = i9713e780f8a96329(cx, fp.wrapping_add(21504), v1, a0, v21, v26, splat(5u32 as u32));
		{ let v = splat(4294967295u32 as u32); { let o: R<1> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v114 as u64))).wrapping_add(0) as *const u32).add(16 * r)))); let w: R<1> = bsl_r(v1, v, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v114 as u64))).wrapping_add(0) as *mut u32).add(16 * r), w.0[r]); } } }
		{ let v = splat(4294967295u32 as u32); { let o: R<1> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v118 as u64))).wrapping_add(0) as *const u32).add(16 * r)))); let w: R<1> = bsl_r(v1, v, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v118 as u64))).wrapping_add(0) as *mut u32).add(16 * r), w.0[r]); } } }
		v30 = lda_u64(a1, v1);
		v31 = i43a5db036209411f(cx, fp.wrapping_add(11776), v1, a0, a1, a2);
		v32 = ifeb2060a6f9b1ea1(cx, fp.wrapping_add(11776), v1, v30, v27, v31);
		v34 = cne_r(v32, splat(4294967295u32 as u32));
		v35 = and_r(v1, v34);
		v36 = bic_r(v1, v35);
		v37 = any(&v36);
		if v37 {
			v39 = lo::<1, 2>(v27);
			v40 = add64(a1, splat64(8u64 as u64));
			v41 = lda_u64(v40, v36);
			v43 = lda_u32_o(add64(v41, splat64(320u64 as u64)), v36);
			(v48, v49, v50) = (v36, 0u32, splat(4294967295u32 as u32));
			'l3: loop {
				'b9: {
					v51 = any(&v48);
					if v51 {
						v61 = clt_r(splat(v49 as u32), v43);
						v64 = and_r(v61, ceq_r(v50, splat(4294967295u32 as u32)));
						v65 = and_r(v48, v64);
						v66 = any(&v65);
						if v66 {
							v69 = cne_r(v39, splat(0u32 as u32));
							v70 = v69;
							v71 = and_r(v65, v70);
							v72 = lda_u64(v40, v71);
							v79 = lda_u32(add64(v72, splat64(((384u32.wrapping_add(4u32.wrapping_mul(8u32.wrapping_mul(v49).wrapping_add(0u32))) as u64)) as u64)), v71);
							v82 = and_r(v69, ceq_r(v79, v39));
							v83 = and_r(v65, v82);
							v84 = bsl_r(v83, splat(v49 as u32), v50);
							v85 = bic_r(v65, v35);
							v86 = any(&v85);
							if v86 {
								v89 = v49.wrapping_add(1u32);
								(v48, v49, v50) = (v85, v89, v84);
								continue 'l3;
							} else {
								v53 = v84;
								break 'b9;
							}
						} else {
							v53 = v50;
							break 'b9;
						}
					} else {
						v53 = v50;
						break 'b9;
					}
				}
				v55 = ceq_r(v53, splat(4294967295u32 as u32));
				v56 = and_r(v36, v55);
				v57 = orr_r(v35, v56);
				v58 = bic_r(v36, v57);
				v59 = any(&v58);
				if v59 {
					v92 = lda_u64(v40, v58);
					v93 = mul_r(splat(8u32 as u32), v53);
					v99 = lda_u32_o(add64(v92, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(v93, splat(3u32 as u32)))), R([vdupq_n_u32(0); 1]))), v58);
					{ let v = v99; { let o: R<1> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v118 as u64))).wrapping_add(0) as *const u32).add(16 * r)))); let w: R<1> = bsl_r(v58, v, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v118 as u64))).wrapping_add(0) as *mut u32).add(16 * r), w.0[r]); } } }
					v101 = lda_u64(v40, v58);
					v107 = lda_u32_o(add64(v101, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(v93, splat(2u32 as u32)))), R([vdupq_n_u32(0); 1]))), v58);
					{ let v = v107; { let o: R<1> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v114 as u64))).wrapping_add(0) as *const u32).add(16 * r)))); let w: R<1> = bsl_r(v58, v, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v114 as u64))).wrapping_add(0) as *mut u32).add(16 * r), w.0[r]); } } }
					v109 = bsl_r(v58, v53, splat(4294967295u32 as u32));
					v46 = v109;
					break 'b4;
				} else {
					v46 = splat(4294967295u32 as u32);
					break 'b4;
				}
			}
		} else {
			v46 = splat(4294967295u32 as u32);
			break 'b4;
		}
	}
	return v46;
}

/// `merge_rowsout_items_n`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i27a144d70ebe5238(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: u64, a2: u64, a4: u64, a5: u64) -> u32 {
	let a3: u64 = (*cx.argv.add(3) as u64);
	let mut v2: R<1>;
	let mut v16: u64;
	let mut v17: u64;
	let mut v19: u64;
	let mut v23: u64;
	let mut v25: u32;
	let mut v26: u64;
	let mut v27: u64;
	let mut v28: u32;
	let mut v29: u64;
	let mut v30: u64;
	let mut v32: u64;
	let mut v35: u32;
	let mut v36: u64;
	let mut v37: u64;
	let mut v39: u64;
	let mut v41: u32;
	let mut v67: u32;
	let mut v46: u64;
	let mut v48: u32;
	let mut v49: u64;
	let mut v51: u64;
	let mut v53: u32;
	let mut v54: u64;
	let mut v58: u32;
	let mut v59: u32;
	let mut v61: u64;
	let mut v63: u32;
	let mut v64: u32;
	let mut v71: u32;
	let mut v72: u32;
	let mut v74: u64;
	let mut v76: u32;
	let mut v79: u32;
	let mut v82: u32;
	let mut v86: u32;
	let mut v83: u32;
	let mut v84: bool;
	let mut v87: u32;
	'b3: {
		v2 = k;
		v16 = (fp as u64).wrapping_add(7424);
		v17 = (fp as u64).wrapping_add(14336);
		i26cf2f84b2f47a66(cx, fp.wrapping_add(39936), v2, a0, a1, a2, false);
		v19 = (fp as u64).wrapping_add(59904);
		core::ptr::copy((v19 as u64) as *const u8, (v17 as u64) as *mut u8, 216);
		core::ptr::copy((v19 as u64) as *const u8, (v16 as u64) as *mut u8, 216);
		v23 = (((v17.wrapping_add(184u64) as u64)) as *const u64).read_unaligned();
		v25 = (((v17.wrapping_add(212u64) as u64)) as *const u32).read_unaligned();
		v26 = (fp as u64).wrapping_add(21248);
		v27 = a1.wrapping_add(4u64);
		v28 = (((v27 as u64)) as *const u32).read_unaligned();
		v29 = icf4e1a1928d3c175(cx, fp.wrapping_add(39936), v2, a0, v28);
		v30 = (fp as u64).wrapping_add(23296);
		ib6f89b729b1e0310(cx, fp.wrapping_add(39936), v2, v29, v25);
		v32 = (fp as u64).wrapping_add(43008);
		core::ptr::copy((v32 as u64) as *const u8, (v26 as u64) as *mut u8, 64);
		v35 = (((v27 as u64)) as *const u32).read_unaligned();
		v36 = icf4e1a1928d3c175(cx, fp.wrapping_add(39936), v2, a0, v35);
		v37 = (fp as u64).wrapping_add(39936);
		core::ptr::copy((v26 as u64) as *const u8, (v37 as u64) as *mut u8, 64);
		v39 = (((v37 as u64)) as *const u64).read_unaligned();
		v41 = (((v39.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
		if ((v41 != 0u32)) {
			v67 = 0u32;
			break 'b3;
		} else {
			'b6: {
				core::ptr::copy((v26 as u64) as *const u8, (v37 as u64) as *mut u8, 64);
				v46 = (((v37 as u64)) as *const u64).read_unaligned();
				v48 = (((v46.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
				v49 = (fp as u64).wrapping_add(25600);
				ibb56d6f62e042d1f(cx, fp.wrapping_add(39936), v2, v16);
				v51 = (fp as u64).wrapping_add(55808);
				core::ptr::copy((v51 as u64) as *const u8, (v49 as u64) as *mut u8, 216);
				v53 = (((v49 as u64)) as *const u32).read_unaligned();
				v54 = (fp as u64).wrapping_add(32512);
				ibb56d6f62e042d1f(cx, fp.wrapping_add(39936), v2, v16);
				core::ptr::copy((v51 as u64) as *const u8, (v54 as u64) as *mut u8, 216);
				v58 = (((v54.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
				v59 = v53.wrapping_add(v58);
				core::ptr::copy((v26 as u64) as *const u8, (v37 as u64) as *mut u8, 64);
				v61 = (((v37 as u64)) as *const u64).read_unaligned();
				v63 = (((v61.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
				v64 = v59.wrapping_mul(v63);
				if ((v48 > v64)) {
					v71 = v48;
					break 'b6;
				} else {
					v71 = v64;
					break 'b6;
				}
			}
			'b10: {
				v72 = i224c20f21a38bc26(cx, fp.wrapping_add(39936), v2, v23);
				core::ptr::copy((v26 as u64) as *const u8, (v37 as u64) as *mut u8, 64);
				v74 = (((v37 as u64)) as *const u64).read_unaligned();
				v76 = (((v74.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
				v79 = v76.wrapping_mul(10u32).wrapping_add(63u32).checked_div(64u32).unwrap_or(0);
				if ((1u32 < v79)) {
					v82 = 1u32;
					'l9: loop {
						v83 = v82.wrapping_mul(2u32);
						v84 = any(&v2);
						if v84 {
							if ((v83 < v79)) {
								v82 = v83;
								continue 'l9;
							} else {
								v86 = v83;
								break 'b10;
							}
						} else {
							v86 = v83;
							break 'b10;
						}
					}
				} else {
					v86 = 1u32;
					break 'b10;
				}
			}
			v87 = v72.wrapping_mul(v86);
			if ((v71 > v87)) {
				v67 = v71;
				break 'b3;
			} else {
				v67 = v87;
				break 'b3;
			}
		}
	}
	return v67;
}

/// `runs_row_digest`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i27eeaca5c3c708df(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: u32) -> u64 {
	let mut v3: R<1>;
	let mut v10: u32;
	let mut v13: u64;
	let mut v14: u32;
	let mut v20: u64;
	let mut v15: i64;
	let mut v17: u64;
	let mut v18: bool;
	let mut v21: u64;
	let mut v25: u32;
	'b4: {
		v3 = k;
		v10 = (((a0.wrapping_add(344u64) as u64)) as *const u32).read_unaligned();
		if ((0u32 < v10)) {
			(v13, v14) = (2611923443488327891u64, 0u32);
			'l3: loop {
				v15 = ib5053ce2072de78e(cx, fp.wrapping_add(2048), v3, a0, a1, v14);
				v17 = if2ef533121e3cbef(cx, fp.wrapping_add(2048), v3, 0u64, 0u32, v13, ((v15 as u64)));
				v18 = any(&v3);
				if v18 {
					v25 = v14.wrapping_add(1u32);
					if v18 {
						if ((v25 < v10)) {
							(v13, v14) = (v17, v25);
							continue 'l3;
						} else {
							v20 = v17;
							break 'b4;
						}
					} else {
						v20 = v17;
						break 'b4;
					}
				} else {
					v20 = v17;
					break 'b4;
				}
			}
		} else {
			v20 = 2611923443488327891u64;
			break 'b4;
		}
	}
	v21 = if2ef533121e3cbef(cx, fp.wrapping_add(2048), v3, 0u64, 0u32, v20, 24301u64);
	return v21;
}

/// `consolidate_encwords`'s chunk of every lane.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i280919be00fa4915(cx: Cx) {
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
	ic78e6549538f2776(cx, fp.wrapping_add(8192), v1, splat64(v5 as u64), v64, v65);
	return;
}

