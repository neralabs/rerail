//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, improper_ctypes_definitions, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use core::arch::aarch64::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::neon::w8::*;
use super::shared::*;

/// `ch_lower`, called.
pub(super) unsafe extern "C" fn i752b1301faf154d6(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0: u64, a1: u64, a2_0: uint32x4_t, a2_1: uint32x4_t, a3: u32, a4_0: uint32x4_t, a4_1: uint32x4_t, a5: u64, a6: u32, a7: bool) -> R<2> {
	let k = R([k_0, k_1]);
	let a2 = R([a2_0, a2_1]);
	let a4 = R([a4_0, a4_1]);
	let mut v24: R<2>;
	let mut v34: R<2>;
	let mut v36: u32;
	let mut v38: i64;
	let mut v58: u32;
	let mut v60: u32;
	let mut v61: R<2>;
	let mut v63: R<2>;
	let mut v64: R<2>;
	let mut v65: R<2>;
	let mut v66: bool;
	let mut v68: R<2>;
	let mut v69: R<4>;
	let mut v71: R<4>;
	let mut v73: R<4>;
	let mut v74: R<2>;
	let mut v77: R<4>;
	let mut v78: R<2>;
	let mut v81: R<4>;
	let mut v82: R<2>;
	let mut v84: u32;
	let mut v85: i64;
	let mut v87: u32;
	let mut v88: i64;
	let mut v90: u32;
	let mut v91: i64;
	let mut v92: R<4>;
	let mut v1521: u64;
	let mut v93: R<2>;
	let mut v99: R<2>;
	let mut v100: R<4>;
	let mut v101: R<4>;
	let mut v102: R<2>;
	let mut v103: R<2>;
	let mut v104: R<2>;
	let mut v105: R<2>;
	let mut v106: R<2>;
	let mut v97: R<2>;
	let mut v107: bool;
	let mut v184: R<2>;
	let mut v186: R<2>;
	let mut v187: R<2>;
	let mut v188: bool;
	let mut v109: R<2>;
	let mut v110: R<2>;
	let mut v111: R<2>;
	let mut v112: R<2>;
	let mut v191: R<2>;
	let mut v192: R<2>;
	let mut v193: R<4>;
	let mut v195: R<4>;
	let mut v197: R<4>;
	let mut v198: R<4>;
	let mut v199: R<2>;
	let mut v200: R<2>;
	let mut v203: R<4>;
	let mut v204: R<4>;
	let mut v205: R<2>;
	let mut v206: R<2>;
	let mut v207: R<2>;
	let mut v210: R<4>;
	let mut v211: R<2>;
	let mut v213: R<2>;
	let mut v214: R<2>;
	let mut v216: R<2>;
	let mut v217: bool;
	let mut v113: R<2>;
	let mut v116: R<2>;
	let mut v117: i64;
	let mut v118: R<2>;
	let mut v119: R<2>;
	let mut v121: R<4>;
	let mut v124: R<2>;
	let mut v126: R<4>;
	let mut v129: R<2>;
	let mut v131: R<4>;
	let mut v132: R<2>;
	let mut v134: R<2>;
	let mut v136: R<4>;
	let mut v137: R<2>;
	let mut v139: R<2>;
	let mut v143: R<2>;
	let mut v145: R<4>;
	let mut v146: R<2>;
	let mut v147: R<2>;
	let mut v148: R<2>;
	let mut v149: R<2>;
	let mut v153: R<2>;
	let mut v155: R<4>;
	let mut v156: R<2>;
	let mut v160: R<2>;
	let mut v162: R<4>;
	let mut v164: R<2>;
	let mut v168: R<2>;
	let mut v172: R<2>;
	let mut v176: R<2>;
	let mut v181: R<2>;
	let mut v182: bool;
	let mut v221: R<2>;
	let mut v224: R<2>;
	let mut v239: R<2>;
	let mut v243: R<2>;
	let mut v247: R<2>;
	let mut v251: R<2>;
	let mut v255: R<2>;
	let mut v259: R<2>;
	let mut v263: R<2>;
	let mut v276: R<2>;
	let mut v277: u32;
	let mut v278: R<2>;
	let mut v279: R<2>;
	let mut v280: R<2>;
	let mut v269: R<2>;
	let mut v270: R<2>;
	let mut v271: R<2>;
	let mut v272: R<2>;
	let mut v225: R<2>;
	let mut v226: R<2>;
	let mut v227: R<2>;
	let mut v228: R<2>;
	let mut v229: R<2>;
	let mut v231: R<2>;
	let mut v232: R<2>;
	let mut v233: bool;
	let mut v281: bool;
	let mut v273: R<2>;
	let mut v274: bool;
	let mut v235: R<2>;
	let mut v290: R<2>;
	let mut v291: R<2>;
	let mut v292: bool;
	let mut v283: R<2>;
	let mut v284: R<2>;
	let mut v285: R<2>;
	let mut v419: R<2>;
	let mut v420: u32;
	let mut v421: R<4>;
	let mut v422: R<2>;
	let mut v423: R<2>;
	let mut v424: R<2>;
	let mut v425: R<2>;
	let mut v426: R<2>;
	let mut v427: R<2>;
	let mut v296: R<2>;
	let mut v298: R<2>;
	let mut v299: R<2>;
	let mut v300: R<2>;
	let mut v301: R<2>;
	let mut v302: R<2>;
	let mut v303: bool;
	let mut v286: R<2>;
	let mut v287: bool;
	let mut v428: bool;
	let mut v306: R<4>;
	let mut v307: R<4>;
	let mut v308: R<2>;
	let mut v310: u32;
	let mut v311: u32;
	let mut v312: R<2>;
	let mut v314: R<4>;
	let mut v317: R<2>;
	let mut v318: R<2>;
	let mut v319: R<2>;
	let mut v320: bool;
	let mut v323: R<2>;
	let mut v324: R<2>;
	let mut v325: R<2>;
	let mut v405: R<2>;
	let mut v412: R<2>;
	let mut v414: R<2>;
	let mut v437: R<2>;
	let mut v438: R<2>;
	let mut v439: bool;
	let mut v430: R<2>;
	let mut v431: R<2>;
	let mut v432: R<2>;
	let mut v329: R<4>;
	let mut v330: R<2>;
	let mut v332: R<2>;
	let mut v333: R<2>;
	let mut v334: R<2>;
	let mut v335: R<2>;
	let mut v338: R<2>;
	let mut v341: R<2>;
	let mut v342: R<2>;
	let mut v343: bool;
	let mut v346: R<2>;
	let mut v347: R<2>;
	let mut v326: R<2>;
	let mut v327: bool;
	let mut v442: bool;
	let mut v433: R<2>;
	let mut v434: bool;
	let mut v364: R<2>;
	let mut v349: R<2>;
	let mut v350: R<2>;
	let mut v351: R<2>;
	let mut v352: R<2>;
	let mut v353: R<2>;
	let mut v355: R<2>;
	let mut v356: R<2>;
	let mut v357: R<2>;
	let mut v358: R<2>;
	let mut v359: R<2>;
	let mut v360: bool;
	let mut v402: u32;
	let mut v446: R<2>;
	let mut v449: R<2>;
	let mut v1283: R<2>;
	let mut v1284: bool;
	let mut v367: R<2>;
	let mut v370: R<2>;
	let mut v371: R<2>;
	let mut v374: R<2>;
	let mut v377: u32;
	let mut v378: R<2>;
	let mut v383: u32;
	let mut v384: R<2>;
	let mut v386: R<4>;
	let mut v387: R<4>;
	let mut v391: u32;
	let mut v392: R<2>;
	let mut v394: R<4>;
	let mut v395: R<4>;
	let mut v450: R<2>;
	let mut v451: R<2>;
	let mut v452: R<2>;
	let mut v453: R<2>;
	let mut v454: bool;
	let mut v1288: R<2>;
	let mut v1294: R<2>;
	let mut v1300: R<2>;
	let mut v1306: R<2>;
	let mut v1312: R<2>;
	let mut v1318: R<2>;
	let mut v1324: R<2>;
	let mut v1330: R<2>;
	let mut v1334: R<2>;
	let mut v1336: R<2>;
	let mut v1337: R<2>;
	let mut v1340: R<2>;
	let mut v1341: R<2>;
	let mut v456: bool;
	let mut v459: R<2>;
	let mut v1342: R<2>;
	let mut v1343: bool;
	let mut v496: R<2>;
	let mut v494: R<2>;
	let mut v463: R<4>;
	let mut v464: R<2>;
	let mut v465: R<4>;
	let mut v466: R<2>;
	let mut v467: R<4>;
	let mut v469: R<4>;
	let mut v471: R<4>;
	let mut v473: R<2>;
	let mut v476: R<4>;
	let mut v477: R<2>;
	let mut v480: R<4>;
	let mut v481: R<2>;
	let mut v484: R<4>;
	let mut v485: R<4>;
	let mut v486: R<2>;
	let mut v488: R<2>;
	let mut v489: R<2>;
	let mut v490: bool;
	let mut v1346: R<2>;
	let mut v1352: R<2>;
	let mut v1358: R<2>;
	let mut v1364: R<2>;
	let mut v1370: R<2>;
	let mut v1376: R<2>;
	let mut v1382: R<2>;
	let mut v1388: R<2>;
	let mut v1389: u32;
	let mut v1390: R<2>;
	let mut v1391: R<2>;
	let mut v1392: R<2>;
	let mut v497: R<2>;
	let mut v499: R<2>;
	let mut v500: u32;
	let mut v501: R<2>;
	let mut v653: R<4>;
	let mut v1522: u64;
	let mut v655: R<2>;
	let mut v657: R<2>;
	let mut v658: R<2>;
	let mut v659: R<2>;
	let mut v660: R<2>;
	let mut v661: R<2>;
	let mut v662: R<2>;
	let mut v663: R<2>;
	let mut v666: R<2>;
	let mut v667: R<2>;
	let mut v668: R<2>;
	let mut v669: R<2>;
	let mut v1393: bool;
	let mut v502: bool;
	let mut v670: R<2>;
	let mut v671: R<2>;
	let mut v672: bool;
	let mut v1402: R<2>;
	let mut v1403: R<2>;
	let mut v1404: bool;
	let mut v1395: R<2>;
	let mut v1396: R<2>;
	let mut v1397: R<2>;
	let mut v508: R<2>;
	let mut v512: R<2>;
	let mut v513: R<2>;
	let mut v514: bool;
	let mut v504: R<2>;
	let mut v676: R<2>;
	let mut v677: R<2>;
	let mut v678: R<2>;
	let mut v679: R<2>;
	let mut v680: R<2>;
	let mut v681: R<2>;
	let mut v1408: R<2>;
	let mut v1410: R<2>;
	let mut v1411: R<2>;
	let mut v1412: R<2>;
	let mut v1413: R<2>;
	let mut v1414: R<2>;
	let mut v1415: bool;
	let mut v1398: R<2>;
	let mut v1399: bool;
	let mut v517: u64;
	let mut v520: R<2>;
	let mut v521: R<2>;
	let mut v522: R<2>;
	let mut v523: bool;
	let mut v505: R<2>;
	let mut v506: R<2>;
	let mut v541: R<2>;
	let mut v542: u32;
	let mut v543: R<2>;
	let mut v686: R<2>;
	let mut v689: R<2>;
	let mut v682: R<2>;
	let mut v683: bool;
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
	let mut v1512: R<2>;
	let mut v1516: R<2>;
	let mut v1518: R<2>;
	let mut v526: R<2>;
	let mut v527: R<2>;
	let mut v528: R<2>;
	let mut v531: R<2>;
	let mut v544: bool;
	let mut v690: R<2>;
	let mut v691: R<2>;
	let mut v693: R<2>;
	let mut v694: R<2>;
	let mut v695: R<2>;
	let mut v696: R<2>;
	let mut v698: R<2>;
	let mut v699: R<2>;
	let mut v702: R<2>;
	let mut v704: R<2>;
	let mut v705: u32;
	let mut v706: R<2>;
	let mut v707: R<2>;
	let mut v708: R<2>;
	let mut v709: R<2>;
	let mut v710: R<2>;
	let mut v1280: u32;
	let mut v1437: R<4>;
	let mut v1438: R<2>;
	let mut v1440: R<2>;
	let mut v1441: R<2>;
	let mut v1442: R<2>;
	let mut v1443: R<2>;
	let mut v1444: R<2>;
	let mut v1445: R<2>;
	let mut v1448: R<2>;
	let mut v1451: R<2>;
	let mut v1452: R<2>;
	let mut v1455: R<2>;
	let mut v1456: R<2>;
	let mut v1457: R<2>;
	let mut v1458: R<2>;
	let mut v1434: R<2>;
	let mut v1435: bool;
	let mut v532: R<2>;
	let mut v533: R<2>;
	let mut v534: R<2>;
	let mut v535: R<2>;
	let mut v536: bool;
	let mut v555: R<2>;
	let mut v558: R<2>;
	let mut v559: R<2>;
	let mut v560: bool;
	let mut v546: R<2>;
	let mut v711: bool;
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
	let mut v538: u32;
	let mut v563: u64;
	let mut v567: R<2>;
	let mut v568: R<2>;
	let mut v569: R<2>;
	let mut v570: R<2>;
	let mut v571: bool;
	let mut v548: R<2>;
	let mut v551: R<2>;
	let mut v552: R<2>;
	let mut v553: bool;
	let mut v722: R<2>;
	let mut v723: R<2>;
	let mut v724: bool;
	let mut v713: R<2>;
	let mut v714: R<2>;
	let mut v715: R<2>;
	let mut v716: R<2>;
	let mut v717: R<2>;
	let mut v1475: R<2>;
	let mut v1477: R<2>;
	let mut v1483: R<2>;
	let mut v1489: R<2>;
	let mut v1491: R<4>;
	let mut v1492: R<4>;
	let mut v1497: R<2>;
	let mut v1499: R<4>;
	let mut v1500: R<4>;
	let mut v574: u32;
	let mut v577: R<2>;
	let mut v578: R<2>;
	let mut v581: R<4>;
	let mut v582: R<2>;
	let mut v584: R<2>;
	let mut v587: R<2>;
	let mut v588: R<2>;
	let mut v589: bool;
	let mut v727: R<4>;
	let mut v729: R<2>;
	let mut v731: R<2>;
	let mut v732: R<2>;
	let mut v733: R<2>;
	let mut v734: R<2>;
	let mut v735: R<2>;
	let mut v736: bool;
	let mut v718: R<2>;
	let mut v719: bool;
	let mut v592: R<2>;
	let mut v595: R<2>;
	let mut v596: u32;
	let mut v597: R<2>;
	let mut v739: R<4>;
	let mut v740: R<4>;
	let mut v741: R<2>;
	let mut v743: R<2>;
	let mut v744: R<2>;
	let mut v745: R<2>;
	let mut v746: R<2>;
	let mut v747: R<2>;
	let mut v748: bool;
	let mut v751: R<2>;
	let mut v752: R<2>;
	let mut v753: R<2>;
	let mut v754: R<2>;
	let mut v782: R<2>;
	let mut v783: R<2>;
	let mut v784: bool;
	let mut v598: bool;
	let mut v758: R<2>;
	let mut v759: R<2>;
	let mut v760: R<2>;
	let mut v761: bool;
	let mut v755: R<2>;
	let mut v756: bool;
	let mut v787: R<2>;
	let mut v788: R<2>;
	let mut v791: R<2>;
	let mut v600: bool;
	let mut v764: R<4>;
	let mut v765: R<2>;
	let mut v767: R<2>;
	let mut v770: R<2>;
	let mut v779: u32;
	let mut v792: R<2>;
	let mut v793: bool;
	let mut v604: R<2>;
	let mut v607: R<2>;
	let mut v771: R<2>;
	let mut v772: R<2>;
	let mut v773: R<2>;
	let mut v775: R<2>;
	let mut v776: R<2>;
	let mut v777: R<2>;
	let mut v802: R<2>;
	let mut v803: u32;
	let mut v804: R<2>;
	let mut v797: R<2>;
	let mut v798: R<2>;
	let mut v799: R<2>;
	let mut v800: R<2>;
	let mut v608: R<2>;
	let mut v609: R<2>;
	let mut v610: bool;
	let mut v805: bool;
	let mut v615: u8;
	let mut v616: u32;
	let mut v617: R<2>;
	let mut v618: R<2>;
	let mut v619: R<2>;
	let mut v620: R<2>;
	let mut v621: bool;
	let mut v826: bool;
	let mut v807: R<2>;
	let mut v865: R<2>;
	let mut v866: R<2>;
	let mut v867: R<2>;
	let mut v868: bool;
	let mut v871: R<2>;
	let mut v872: R<2>;
	let mut v873: R<2>;
	let mut v874: R<2>;
	let mut v875: R<2>;
	let mut v624: R<2>;
	let mut v625: R<2>;
	let mut v628: R<4>;
	let mut v631: R<4>;
	let mut v830: R<2>;
	let mut v833: R<2>;
	let mut v808: R<2>;
	let mut v810: R<2>;
	let mut v811: R<2>;
	let mut v812: R<2>;
	let mut v813: R<2>;
	let mut v814: R<2>;
	let mut v815: R<2>;
	let mut v817: R<2>;
	let mut v818: R<2>;
	let mut v819: R<2>;
	let mut v820: R<2>;
	let mut v821: R<2>;
	let mut v822: R<2>;
	let mut v823: R<2>;
	let mut v824: R<2>;
	let mut v882: R<2>;
	let mut v883: R<2>;
	let mut v884: R<2>;
	let mut v885: R<2>;
	let mut v886: R<2>;
	let mut v887: R<2>;
	let mut v888: R<2>;
	let mut v890: R<2>;
	let mut v892: R<2>;
	let mut v893: R<2>;
	let mut v895: R<2>;
	let mut v896: R<2>;
	let mut v899: R<2>;
	let mut v900: R<2>;
	let mut v901: R<2>;
	let mut v902: R<2>;
	let mut v903: R<2>;
	let mut v876: R<2>;
	let mut v877: R<2>;
	let mut v878: bool;
	let mut v632: R<4>;
	let mut v633: u64;
	let mut v637: R<2>;
	let mut v639: R<2>;
	let mut v641: R<2>;
	let mut v644: R<2>;
	let mut v645: R<2>;
	let mut v646: R<2>;
	let mut v647: R<2>;
	let mut v648: bool;
	let mut v834: R<2>;
	let mut v835: R<2>;
	let mut v836: bool;
	let mut v904: bool;
	let mut v952: R<2>;
	let mut v955: R<2>;
	let mut v956: R<2>;
	let mut v957: bool;
	let mut v650: u32;
	let mut v842: u64;
	let mut v843: u32;
	let mut v845: bool;
	let mut v906: R<2>;
	let mut v909: R<2>;
	let mut v910: R<2>;
	let mut v911: R<2>;
	let mut v912: bool;
	let mut v961: R<2>;
	let mut v962: R<2>;
	let mut v963: bool;
	let mut v966: R<2>;
	let mut v967: R<2>;
	let mut v848: u32;
	let mut v851: R<2>;
	let mut v854: R<2>;
	let mut v915: R<2>;
	let mut v916: R<2>;
	let mut v917: bool;
	let mut v920: R<2>;
	let mut v1019: R<2>;
	let mut v1020: R<2>;
	let mut v1022: R<2>;
	let mut v1023: R<2>;
	let mut v1025: R<2>;
	let mut v1026: R<2>;
	let mut v1030: R<2>;
	let mut v1033: R<2>;
	let mut v969: R<2>;
	let mut v975: R<2>;
	let mut v977: R<4>;
	let mut v982: R<2>;
	let mut v988: R<2>;
	let mut v990: R<4>;
	let mut v992: R<2>;
	let mut v998: R<2>;
	let mut v1000: R<4>;
	let mut v1001: R<4>;
	let mut v1006: R<2>;
	let mut v1008: R<4>;
	let mut v1013: R<2>;
	let mut v1135: R<2>;
	let mut v1136: u32;
	let mut v1137: R<2>;
	let mut v855: R<2>;
	let mut v856: R<2>;
	let mut v857: R<2>;
	let mut v858: R<2>;
	let mut v859: bool;
	let mut v936: R<2>;
	let mut v937: R<2>;
	let mut v938: R<2>;
	let mut v939: bool;
	let mut v942: R<2>;
	let mut v923: R<2>;
	let mut v924: R<2>;
	let mut v925: R<2>;
	let mut v926: R<2>;
	let mut v929: R<2>;
	let mut v931: R<2>;
	let mut v932: R<2>;
	let mut v934: R<2>;
	let mut v1035: R<2>;
	let mut v1036: R<2>;
	let mut v1037: bool;
	let mut v1138: bool;
	let mut v861: u32;
	let mut v945: R<2>;
	let mut v946: R<2>;
	let mut v949: R<2>;
	let mut v943: R<2>;
	let mut v1039: R<4>;
	let mut v1041: R<2>;
	let mut v1042: R<2>;
	let mut v1043: R<2>;
	let mut v1044: R<2>;
	let mut v1045: bool;
	let mut v1048: R<2>;
	let mut v1157: R<2>;
	let mut v1158: R<2>;
	let mut v1159: bool;
	let mut v1140: R<2>;
	let mut v950: R<2>;
	let mut v1055: R<4>;
	let mut v1056: R<4>;
	let mut v1057: R<2>;
	let mut v1059: R<2>;
	let mut v1062: R<2>;
	let mut v1050: R<2>;
	let mut v1051: R<2>;
	let mut v1052: R<2>;
	let mut v1053: bool;
	let mut v1162: R<4>;
	let mut v1164: R<2>;
	let mut v1165: R<4>;
	let mut v1166: R<4>;
	let mut v1167: R<2>;
	let mut v1168: R<2>;
	let mut v1170: R<2>;
	let mut v1172: R<2>;
	let mut v1174: R<4>;
	let mut v1177: R<2>;
	let mut v1178: R<2>;
	let mut v1179: bool;
	let mut v1143: R<2>;
	let mut v1150: R<2>;
	let mut v1152: R<2>;
	let mut v1153: R<2>;
	let mut v1154: R<2>;
	let mut v1063: R<2>;
	let mut v1064: R<2>;
	let mut v1065: bool;
	let mut v1114: R<2>;
	let mut v1117: R<2>;
	let mut v1182: R<4>;
	let mut v1183: R<2>;
	let mut v1184: R<2>;
	let mut v1187: R<2>;
	let mut v1188: R<2>;
	let mut v1189: R<2>;
	let mut v1190: R<2>;
	let mut v1193: R<2>;
	let mut v1195: R<4>;
	let mut v1196: R<2>;
	let mut v1197: R<2>;
	let mut v1198: bool;
	let mut v1201: R<2>;
	let mut v1202: R<2>;
	let mut v1067: R<4>;
	let mut v1068: R<4>;
	let mut v1069: R<2>;
	let mut v1071: R<2>;
	let mut v1072: R<2>;
	let mut v1073: bool;
	let mut v1118: bool;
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
	let mut v1216: R<2>;
	let mut v1222: R<2>;
	let mut v1224: R<4>;
	let mut v1225: R<4>;
	let mut v1230: R<2>;
	let mut v1232: R<4>;
	let mut v1233: R<4>;
	let mut v1238: R<2>;
	let mut v1239: bool;
	let mut v1078: R<2>;
	let mut v1081: R<2>;
	let mut v1083: R<2>;
	let mut v1084: R<2>;
	let mut v1085: R<2>;
	let mut v1086: R<2>;
	let mut v1087: bool;
	let mut v1124: R<2>;
	let mut v1125: R<2>;
	let mut v1126: R<2>;
	let mut v1127: R<2>;
	let mut v1128: R<2>;
	let mut v1129: R<2>;
	let mut v1130: R<2>;
	let mut v1251: R<2>;
	let mut v1254: R<2>;
	let mut v1255: R<2>;
	let mut v1256: R<2>;
	let mut v1257: bool;
	let mut v1277: u32;
	let mut v1091: R<2>;
	let mut v1093: R<2>;
	let mut v1094: R<2>;
	let mut v1096: R<2>;
	let mut v1097: R<2>;
	let mut v1099: R<2>;
	let mut v1100: R<2>;
	let mut v1105: R<2>;
	let mut v1108: R<2>;
	let mut v1260: R<2>;
	let mut v1263: R<2>;
	let mut v1109: R<2>;
	let mut v1110: R<2>;
	let mut v1111: R<2>;
	let mut v1264: bool;
	let mut v1267: R<2>;
	let mut v1268: R<2>;
	let mut v1271: R<2>;
	let mut v1274: R<2>;
	'b4: {
		v24 = k;
		v34 = R([vdupq_n_u32(0); 2]);
		v36 = 0u32;
		v38 = 0i64;
		v58 = (((a0.wrapping_add(176u64) as u64)) as *const u32).read_unaligned();
		v60 = (((a0.wrapping_add(180u64) as u64)) as *const u32).read_unaligned();
		v61 = icc9d24e4cfdea803(cx, fp.wrapping_add(20480), v24[0], v24[1], a0, a2[0], a2[1]);
		v63 = ceq_r(v61, splat(4294967295u32 as u32));
		v64 = and_r(v24, v63);
		v65 = bic_r(v24, v64);
		v66 = any(&v65);
		if v66 {
			v68 = { let c0: R<2> = splat(v58 as u32); i3208a6120f978add(cx, fp.wrapping_add(30208), v65[0], v65[1], a0, c0[0], c0[1], a2[0], a2[1]) };
			v69 = fla((fp as u64).wrapping_add(26880), 80);
			i071bde0aa29679b7(cx, fp.wrapping_add(30208), v65[0], v65[1], a0, v68[0], v68[1]);
			v71 = fla((fp as u64).wrapping_add(38912), 80);
			cpyb((fp as u64).wrapping_add(26880), (fp as u64).wrapping_add(38912), &v65, 80);
			v73 = { let c0: R<2> = splat(0u32 as u32); if127705edc45d57b(cx, fp.wrapping_add(30208), v65[0], v65[1], v69[0], v69[1], v69[2], v69[3], a2[0], a2[1], c0[0], c0[1]) };
			v74 = { let c0: R<2> = splat(v58 as u32); i3208a6120f978add(cx, fp.wrapping_add(30208), v65[0], v65[1], a0, c0[0], c0[1], a2[0], a2[1]) };
			i071bde0aa29679b7(cx, fp.wrapping_add(30208), v65[0], v65[1], a0, v74[0], v74[1]);
			cpyb((fp as u64).wrapping_add(26880), (fp as u64).wrapping_add(38912), &v65, 80);
			v77 = { let c0: R<2> = splat(1u32 as u32); if127705edc45d57b(cx, fp.wrapping_add(30208), v65[0], v65[1], v69[0], v69[1], v69[2], v69[3], a2[0], a2[1], c0[0], c0[1]) };
			v78 = { let c0: R<2> = splat(v58 as u32); i3208a6120f978add(cx, fp.wrapping_add(30208), v65[0], v65[1], a0, c0[0], c0[1], a2[0], a2[1]) };
			i071bde0aa29679b7(cx, fp.wrapping_add(30208), v65[0], v65[1], a0, v78[0], v78[1]);
			cpyb((fp as u64).wrapping_add(26880), (fp as u64).wrapping_add(38912), &v65, 80);
			v81 = { let c0: R<2> = splat(2u32 as u32); if127705edc45d57b(cx, fp.wrapping_add(30208), v65[0], v65[1], v69[0], v69[1], v69[2], v69[3], a2[0], a2[1], c0[0], c0[1]) };
			v82 = i42b704eda7280bf1(cx, fp.wrapping_add(20480), v65[0], v65[1], a0, a1, v73[0], v73[1], v73[2], v73[3], v77[0], v77[1], v77[2], v77[3]);
			v84 = (((a1.wrapping_add(436u64) as u64)) as *const u32).read_unaligned();
			v85 = (v84 as i64);
			v87 = (((a1.wrapping_add(432u64) as u64)) as *const u32).read_unaligned();
			v88 = (v87 as i64);
			v90 = (((a1.wrapping_add(440u64) as u64)) as *const u32).read_unaligned();
			v91 = (v90 as i64);
			v92 = fla((fp as u64).wrapping_add(12288), 4);
			v1521 = (fp as u64).wrapping_add(12288);
			v93 = i754220c2651cf918(cx, fp.wrapping_add(20480), v65[0], v65[1], a0, v73[0], v73[1], v73[2], v73[3], v77[0], v77[1], v77[2], v77[3], true, (0i64 as i64), (0i64 as i64));
			{ let v = v93; { let o: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(12288)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let w: R<2> = bsl_r(v65, v, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(12288)).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } }
			(v99, v100, v101, v102, v103, v104, v105, v106) = (v65, splat64((0i64 as i64) as u64), splat64((0i64 as i64) as u64), splat(if true { u32::MAX } else { 0 }), splat(0u32 as u32), splat(4294967295u32 as u32), splat(0u32 as u32), splat(4294967295u32 as u32));
			'l3: loop {
				'b9: {
					v107 = any(&v99);
					if v107 {
						v184 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(12288)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) };
						v186 = cne_r(v184, splat(4294967295u32 as u32));
						v187 = and_r(v99, v186);
						v188 = any(&v187);
						if v188 {
							'b14: {
								v191 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(12288)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) };
								v192 = { let c0: R<2> = splat(v60 as u32); i3208a6120f978add(cx, fp.wrapping_add(37888), v187[0], v187[1], a0, c0[0], c0[1], v191[0], v191[1]) };
								v193 = fla((fp as u64).wrapping_add(34560), 80);
								i071bde0aa29679b7(cx, fp.wrapping_add(37888), v187[0], v187[1], a0, v192[0], v192[1]);
								v195 = fla((fp as u64).wrapping_add(46592), 80);
								cpyb((fp as u64).wrapping_add(34560), (fp as u64).wrapping_add(46592), &v187, 80);
								v197 = { let c0: R<2> = splat(2u32 as u32); if127705edc45d57b(cx, fp.wrapping_add(37888), v187[0], v187[1], v193[0], v193[1], v193[2], v193[3], v191[0], v191[1], c0[0], c0[1]) };
								v198 = bsl_w(v187, v197, v100);
								v199 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(12288)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) };
								v200 = { let c0: R<2> = splat(v60 as u32); i3208a6120f978add(cx, fp.wrapping_add(37888), v187[0], v187[1], a0, c0[0], c0[1], v199[0], v199[1]) };
								i071bde0aa29679b7(cx, fp.wrapping_add(37888), v187[0], v187[1], a0, v200[0], v200[1]);
								cpyb((fp as u64).wrapping_add(34560), (fp as u64).wrapping_add(46592), &v187, 80);
								v203 = { let c0: R<2> = splat(3u32 as u32); if127705edc45d57b(cx, fp.wrapping_add(37888), v187[0], v187[1], v193[0], v193[1], v193[2], v193[3], v199[0], v199[1], c0[0], c0[1]) };
								v204 = bsl_w(v187, v203, v101);
								v205 = bsl_r(v187, splat(if false { u32::MAX } else { 0 }), v102);
								v206 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(12288)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) };
								v207 = { let c0: R<2> = splat(v60 as u32); i3208a6120f978add(cx, fp.wrapping_add(30208), v187[0], v187[1], a0, c0[0], c0[1], v206[0], v206[1]) };
								i071bde0aa29679b7(cx, fp.wrapping_add(30208), v187[0], v187[1], a0, v207[0], v207[1]);
								cpyb((fp as u64).wrapping_add(26880), (fp as u64).wrapping_add(38912), &v187, 80);
								v210 = { let c0: R<2> = splat(4u32 as u32); if127705edc45d57b(cx, fp.wrapping_add(30208), v187[0], v187[1], v69[0], v69[1], v69[2], v69[3], v206[0], v206[1], c0[0], c0[1]) };
								v211 = ic0a97857d6b3c425(cx, fp.wrapping_add(20480), v187[0], v187[1], a1, v210[0], v210[1], v210[2], v210[3]);
								v213 = ceq_r(v211, R([vdupq_n_u32(0); 2]));
								v214 = and_r(v187, v213);
								v216 = bsl_r(v214, add_r(v103, splat(1u32 as u32)), v103);
								v217 = (a3 > 0u32);
								if v217 {
									v221 = bsl_r(v214, ceq_r(v216, splat(a3 as u32)), splat(if v217 { u32::MAX } else { 0 }));
									v224 = v221;
									break 'b14;
								} else {
									v224 = splat(if v217 { u32::MAX } else { 0 });
									break 'b14;
								}
							}
							v225 = v224;
							v226 = and_r(v214, v225);
							v227 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(12288)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) };
							v228 = bsl_r(v226, v227, v104);
							v229 = bsl_r(v226, v105, v106);
							v231 = bsl_r(v187, add_r(v105, splat(1u32 as u32)), v105);
							v232 = bic_r(v187, v64);
							v233 = any(&v232);
							if v233 {
								v235 = i5efb9906e6581643(cx, fp.wrapping_add(20480), v232[0], v232[1], a0, v73[0], v73[1], v73[2], v73[3], v77[0], v77[1], v77[2], v77[3], v205[0], v205[1], v198[0], v198[1], v198[2], v198[3], v204[0], v204[1], v204[2], v204[3]);
								{ let v = v235; { let o: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(12288)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let w: R<2> = bsl_r(v232, v, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(12288)).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } }
								(v99, v100, v101, v102, v103, v104, v105, v106) = (v232, v198, v204, v205, v216, v228, v231, v229);
								continue 'l3;
							} else {
								(v109, v110, v111, v112) = (v216, v229, v231, v228);
								break 'b9;
							}
						} else {
							(v109, v110, v111, v112) = (v103, v106, v105, v104);
							break 'b9;
						}
					} else {
						(v109, v110, v111, v112) = (v103, v106, v105, v104);
						break 'b9;
					}
				}
				'b16: {
					v113 = ceq_r(v82, R([vdupq_n_u32(0); 2]));
					v116 = and_r(v113, ceq_r(splat(a3 as u32), add_r(v109, splat(1u32 as u32))));
					v117 = ((-1i64 as i32) as i64);
					v118 = iacb6456d0deb41ae(cx, fp.wrapping_add(20480), v65[0], v65[1], a0, v73[0], v73[1], v73[2], v73[3], v77[0], v77[1], v77[2], v77[3], v117, v117);
					v119 = add_r(a4, splat(0u32 as u32));
					v121 = add64(splat64(a1 as u64), cat_w(v119, R([vdupq_n_u32(0); 2])));
					stg_u32_o((0u64.wrapping_add((a1 as u64))) as *mut u8, v119, 1, v65, (lo::<2, 4>(v73)));
					v124 = add_r(a4, splat(4u32 as u32));
					v126 = add64(splat64(a1 as u64), cat_w(v124, R([vdupq_n_u32(0); 2])));
					stg_u32_o((0u64.wrapping_add((a1 as u64))) as *mut u8, v124, 1, v65, (lo::<2, 4>(v77)));
					v129 = add_r(a4, splat(8u32 as u32));
					v131 = add64(splat64(a1 as u64), cat_w(v129, R([vdupq_n_u32(0); 2])));
					v132 = lo::<2, 4>(v81);
					stg_u32_o((0u64.wrapping_add((a1 as u64))) as *mut u8, v129, 1, v65, v132);
					v134 = add_r(a4, splat(12u32 as u32));
					v136 = add64(splat64(a1 as u64), cat_w(v134, R([vdupq_n_u32(0); 2])));
					v137 = i4123d0900a7a9e86(cx, fp.wrapping_add(20480), v65[0], v65[1], a0, v73[0], v73[1], v73[2], v73[3]);
					stg_u32_o((0u64.wrapping_add((a1 as u64))) as *mut u8, v134, 1, v65, v137);
					v139 = add_r(a4, splat(16u32 as u32));
					stg_u32_o((0u64.wrapping_add((a1 as u64))) as *mut u8, v139, 1, v65, v110);
					v143 = add_r(a4, splat(20u32 as u32));
					v145 = add64(splat64(a1 as u64), cat_w(v143, R([vdupq_n_u32(0); 2])));
					v146 = v82;
					v147 = bic_r(v65, v146);
					v148 = v116;
					v149 = bic_r(v147, v148);
					stg_u32_o((0u64.wrapping_add((a1 as u64))) as *mut u8, v143, 1, v65, bsl_r(v147, bsl_r(v149, splat(1u32 as u32), splat(2u32 as u32)), splat(0u32 as u32)));
					v153 = add_r(a4, splat(24u32 as u32));
					v155 = add64(splat64(a1 as u64), cat_w(v153, R([vdupq_n_u32(0); 2])));
					v156 = bic_r(v65, v148);
					stg_u32_o((0u64.wrapping_add((a1 as u64))) as *mut u8, v153, 1, v65, add_r(v111, bsl_r(v156, splat(0u32 as u32), splat(1u32 as u32))));
					v160 = add_r(a4, splat(28u32 as u32));
					v162 = add64(splat64(a1 as u64), cat_w(v160, R([vdupq_n_u32(0); 2])));
					{ let i = words2(v160); stj_u32(v65, splat(0u32 as u32), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
					v164 = add_r(a4, splat(32u32 as u32));
					stg_u32_o((0u64.wrapping_add((a1 as u64))) as *mut u8, v164, 1, v65, v118);
					v168 = add_r(a4, splat(36u32 as u32));
					stg_u32_o((0u64.wrapping_add((a1 as u64))) as *mut u8, v168, 1, v65, a2);
					v172 = add_r(a4, splat(40u32 as u32));
					stg_u32_o((0u64.wrapping_add((a1 as u64))) as *mut u8, v172, 1, v65, splat(a3 as u32));
					v176 = add_r(a4, splat(44u32 as u32));
					stg_u32_o((0u64.wrapping_add((a1 as u64))) as *mut u8, v176, 1, v65, splat(0u32 as u32));
					{ let v = splat(0u32 as u32); { let o: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(12288)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let w: R<2> = bsl_r(v65, v, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(12288)).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } }
					v181 = and_r(v65, v148);
					v182 = any(&v181);
					if v182 {
						v239 = add_r(a4, splat(48u32 as u32));
						stg_u32_o((0u64.wrapping_add((a1 as u64))) as *mut u8, v239, 1, v181, splat(7u32 as u32));
						v243 = add_r(a4, splat(52u32 as u32));
						stg_u32_o((0u64.wrapping_add((a1 as u64))) as *mut u8, v243, 1, v181, v132);
						v247 = add_r(a4, splat(56u32 as u32));
						stg_u32_o((0u64.wrapping_add((a1 as u64))) as *mut u8, v247, 1, v181, v118);
						v251 = add_r(a4, splat(60u32 as u32));
						stg_u32_o((0u64.wrapping_add((a1 as u64))) as *mut u8, v251, 1, v181, splat(511u32 as u32));
						v255 = add_r(a4, splat(64u32 as u32));
						stg_u32_o((0u64.wrapping_add((a1 as u64))) as *mut u8, v255, 1, v181, splat(4294967295u32 as u32));
						v259 = add_r(a4, splat(68u32 as u32));
						stg_u32_o((0u64.wrapping_add((a1 as u64))) as *mut u8, v259, 1, v181, splat(4294967295u32 as u32));
						v263 = add_r(a4, splat(72u32 as u32));
						stg_u32_o((0u64.wrapping_add((a1 as u64))) as *mut u8, v263, 1, v181, splat(0u32 as u32));
						(v276, v277, v278, v279, v280) = (v181, 0u32, splat(0u32 as u32), v64, splat(0u32 as u32));
						'l15: loop {
							'b25: {
								v281 = any(&v276);
								if v281 {
									v290 = clt_r(splat(v277 as u32), v118);
									v291 = and_r(v276, v290);
									v292 = any(&v291);
									if v292 {
										'b35: {
											v296 = ie3ac69b79ae9a39a(cx, fp.wrapping_add(20480), v291[0], v291[1], a0, v73[0], v73[1], v73[2], v73[3], v77[0], v77[1], v77[2], v77[3], v117, v117, ((v277 as i64)));
											v298 = ceq_r(v296, splat(4294967295u32 as u32));
											v299 = and_r(v291, v298);
											v300 = bsl_r(v299, splat(8u32 as u32), v278);
											v301 = orr_r(v279, v299);
											v302 = bic_r(v291, v301);
											v303 = any(&v302);
											if v303 {
												'b41: {
													v306 = cat_w(v296, R([vdupq_n_u32(0); 2]));
													v307 = fla((fp as u64).wrapping_add(13824), 8);
													v308 = { let c0: R<4> = splat64(a0 as u64); i6085a79a1b35c68f(cx, fp.wrapping_add(20480), v302[0], v302[1], c0[0], c0[1], c0[2], c0[3], v73[0], v73[1], v73[2], v73[3], v306[0], v306[1], v306[2], v306[3], v307[0], v307[1], v307[2], v307[3]) };
													v310 = 20u32.wrapping_add(4u32.wrapping_mul(v277));
													v311 = 4u32.wrapping_mul(v310);
													v312 = add_r(a4, splat(v311 as u32));
													v314 = add64(splat64(a1 as u64), cat_w(v312, R([vdupq_n_u32(0); 2])));
													{ let i = words2(v312); stj_u32(v302, splat(0u32 as u32), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
													v317 = ceq_r(v308, splat(1u32 as u32));
													v318 = and_r(v302, v317);
													v319 = bic_r(v302, v317);
													v320 = any(&v318);
													if v320 {
														v329 = ld64n((fp as u64).wrapping_add(13824) as u64);
														v330 = { let c0: R<4> = splat64(a1 as u64); let c1: R<2> = splat(v310 as u32); ibbca0afe255ad777(cx, fp.wrapping_add(20480), v318[0], v318[1], c0[0], c0[1], c0[2], c0[3], a4[0], a4[1], c1[0], c1[1], v329[0], v329[1], v329[2], v329[3]) };
														v332 = cne_r(v330, splat(4294967295u32 as u32));
														v333 = and_r(v318, v332);
														v334 = bic_r(v318, v332);
														v335 = bsl_r(v333, splat(3u32 as u32), v308);
														v338 = add_r(a4, mul_r(splat(4u32 as u32), add_r(v330, splat(1u32 as u32))));
														v341 = ld_u32(base_on(&v333, 0u64.wrapping_add((a1 as u64))), ix_on(v333, v338), 1);
														v342 = bsl_r(v333, v341, splat(0u32 as u32));
														v343 = any(&v334);
														if v343 {
															v364 = bsl_r(v334, splat(((65024u32 | v277.wrapping_shl(16u32 as u32))) as u32), v342);
															(v346, v347) = (v335, v364);
															break 'b41;
														} else {
															(v346, v347) = (v335, v342);
															break 'b41;
														}
													} else {
														(v346, v347) = (v308, splat(0u32 as u32));
														break 'b41;
													}
												}
												v349 = ceq_r(v346, splat(6u32 as u32));
												v350 = and_r(v319, v349);
												v351 = bic_r(v319, v349);
												v352 = bsl_r(v350, splat(6u32 as u32), v300);
												v353 = orr_r(v301, v350);
												v355 = ceq_r(v346, splat(0u32 as u32));
												v356 = and_r(v351, v355);
												v357 = bsl_r(v356, splat(8u32 as u32), v352);
												v358 = orr_r(v353, v356);
												v359 = bic_r(v302, v358);
												v360 = any(&v359);
												if v360 {
													v367 = ceq_r(v346, splat(4u32 as u32));
													v370 = orr_r(v367, ceq_r(v346, splat(5u32 as u32)));
													v371 = and_r(v359, v370);
													v374 = bsl_r(v371, orr_r(v280, splat(1u32.wrapping_shl(v277 as u32) as u32)), v280);
													{ let i = words2(v312); stj_u32(v359, v346, |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
													v377 = 4u32.wrapping_mul(v310.wrapping_add(1u32));
													v378 = add_r(a4, splat(v377 as u32));
													{ let i = words2(v378); stj_u32(v359, v347, |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
													v383 = 4u32.wrapping_mul(v310.wrapping_add(2u32));
													v384 = add_r(a4, splat(v383 as u32));
													v386 = add64(splat64(a1 as u64), cat_w(v384, R([vdupq_n_u32(0); 2])));
													v387 = ld64n((fp as u64).wrapping_add(13824) as u64);
													{ let i = words2(v384); stj_u32(v359, (lo::<2, 4>(v387)), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
													v391 = 4u32.wrapping_mul(v310.wrapping_add(3u32));
													v392 = add_r(a4, splat(v391 as u32));
													v394 = add64(splat64(a1 as u64), cat_w(v392, R([vdupq_n_u32(0); 2])));
													v395 = ld64n((fp as u64).wrapping_add(13824) as u64);
													{ let i = words2(v392); stj_u32(v359, (lo::<2, 4>(shr64(v395, (32u64 as u32) % 64))), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
													(v323, v324, v325) = (v358, v357, v374);
													break 'b35;
												} else {
													(v323, v324, v325) = (v358, v357, v280);
													break 'b35;
												}
											} else {
												(v323, v324, v325) = (v301, v300, v280);
												break 'b35;
											}
										}
										v326 = bic_r(v291, v323);
										v327 = any(&v326);
										if v327 {
											v402 = v277.wrapping_add(1u32);
											(v276, v277, v278, v279, v280) = (v326, v402, v324, v323, v325);
											continue 'l15;
										} else {
											(v283, v284, v285) = (v323, v325, v324);
											break 'b25;
										}
									} else {
										(v283, v284, v285) = (v279, v280, v278);
										break 'b25;
									}
								} else {
									(v283, v284, v285) = (v279, v280, v278);
									break 'b25;
								}
							}
							v286 = bic_r(v181, v283);
							v287 = any(&v286);
							if v287 {
								v405 = add_r(a4, splat(76u32 as u32));
								stg_u32_o((0u64.wrapping_add((a1 as u64))) as *mut u8, v405, 1, v286, v284);
								v412 = bsl_r(v286, add_r(splat(12u32 as u32), add_r(splat(8u32 as u32), mul_r(splat(4u32 as u32), v118))), splat(12u32 as u32));
								{ let v = splat(1u32 as u32); { let o: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(12288)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let w: R<2> = bsl_r(v286, v, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(12288)).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } }
								v414 = bsl_r(v286, splat(if false { u32::MAX } else { 0 }), splat(if true { u32::MAX } else { 0 }));
								(v269, v270, v271, v272) = (v283, v412, v285, v414);
								break 'b16;
							} else {
								(v269, v270, v271, v272) = (v283, splat(12u32 as u32), v285, splat(if true { u32::MAX } else { 0 }));
								break 'b16;
							}
						}
					} else {
						(v269, v270, v271, v272) = (v64, splat(12u32 as u32), splat(0u32 as u32), splat(if true { u32::MAX } else { 0 }));
						break 'b16;
					}
				}
				v273 = bic_r(v65, v269);
				v274 = any(&v273);
				if v274 {
					(v419, v420, v421, v422, v423, v424, v425, v426, v427) = (v273, 0u32, splat64(0u64 as u64), v270, v269, v271, splat(v36 as u32), splat(v36 as u32), v272);
					'l26: loop {
						'b38: {
							v428 = any(&v419);
							if v428 {
								v437 = clt_r(splat(v420 as u32), v111);
								v438 = and_r(v419, v437);
								v439 = any(&v438);
								if v439 {
									'b50: {
										v442 = (v420 == 0u32);
										if v442 {
											v446 = bsl_r(v438, cne_r(v112, splat(4294967295u32 as u32)), splat(if v442 { u32::MAX } else { 0 }));
											v449 = v446;
											break 'b50;
										} else {
											v449 = splat(if v442 { u32::MAX } else { 0 });
											break 'b50;
										}
									}
									'b58: {
										v450 = v449;
										v451 = and_r(v438, v450);
										v452 = bic_r(v438, v450);
										v453 = bsl_r(v451, v110, splat(4294967295u32 as u32));
										v454 = any(&v452);
										if v454 {
											'b61: {
												v456 = (v420 > 0u32);
												if v456 {
													v496 = splat(if v456 { u32::MAX } else { 0 });
													break 'b61;
												} else {
													v494 = bsl_r(v452, cne_r(v112, splat(4294967295u32 as u32)), splat(if v456 { u32::MAX } else { 0 }));
													v496 = v494;
													break 'b61;
												}
											}
											v497 = orr_r(v496, v116);
											(v499, v500, v501) = (v452, 0u32, v453);
											'l65: loop {
												'b78: {
													v502 = any(&v499);
													if v502 {
														v508 = clt_r(splat(v500 as u32), v111);
														v512 = and_r(and_r(v508, ceq_r(v501, splat(4294967295u32 as u32))), v497);
														v513 = and_r(v499, v512);
														v514 = any(&v513);
														if v514 {
															'b95: {
																v517 = (v500 as u64);
																v520 = eq64(and_r(shr64(v421, (v517 as u32) % 64), splat64(1u64 as u64)), splat64(0u64 as u64));
																v521 = v520;
																v522 = and_r(v513, v521);
																v523 = any(&v522);
																if v523 {
																	v526 = ia394218afc37b2a8(cx, fp.wrapping_add(20480), v522[0], v522[1], a0, v73[0], v73[1], v73[2], v73[3], v77[0], v77[1], v77[2], v77[3], v500);
																	v527 = { let c0: R<4> = splat64(a0 as u64); let c1: R<4> = splat64(a1 as u64); i574da12effca3709(cx, fp.wrapping_add(20480), v522[0], v522[1], c0[0], c0[1], c0[2], c0[3], c1[0], c1[1], c1[2], c1[3], a4[0], a4[1], v422[0], v422[1], v73[0], v73[1], v73[2], v73[3], v77[0], v77[1], v77[2], v77[3], v526[0], v526[1], v82[0], v82[1], v116[0], v116[1], v81[0], v81[1], v81[2], v81[3]) };
																	v528 = bsl_r(v522, v527, v520);
																	v531 = v528;
																	break 'b95;
																} else {
																	v531 = v520;
																	break 'b95;
																}
															}
															v532 = v531;
															v533 = and_r(v513, v532);
															v534 = bsl_r(v533, splat(v500 as u32), v501);
															v535 = bic_r(v513, v423);
															v536 = any(&v535);
															if v536 {
																v538 = v500.wrapping_add(1u32);
																(v499, v500, v501) = (v535, v538, v534);
																continue 'l65;
															} else {
																v504 = v534;
																break 'b78;
															}
														} else {
															v504 = v501;
															break 'b78;
														}
													} else {
														v504 = v501;
														break 'b78;
													}
												}
												v505 = bic_r(v452, v423);
												v506 = cne_r(v504, splat(4294967295u32 as u32));
												(v541, v542, v543) = (v505, 0u32, v504);
												'l88: loop {
													'b106: {
														v544 = any(&v541);
														if v544 {
															v555 = clt_r(splat(v542 as u32), v111);
															v558 = and_r(v555, ceq_r(v543, splat(4294967295u32 as u32)));
															v559 = and_r(v541, v558);
															v560 = any(&v559);
															if v560 {
																v563 = (v542 as u64);
																v567 = eq64(and_r(shr64(v421, (v563 as u32) % 64), splat64(1u64 as u64)), splat64(0u64 as u64));
																v568 = and_r(v559, v567);
																v569 = bsl_r(v568, splat(v542 as u32), v543);
																v570 = bic_r(v559, v423);
																v571 = any(&v570);
																if v571 {
																	v574 = v542.wrapping_add(1u32);
																	(v541, v542, v543) = (v570, v574, v569);
																	continue 'l88;
																} else {
																	v546 = v569;
																	break 'b106;
																}
															} else {
																v546 = v543;
																break 'b106;
															}
														} else {
															v546 = v543;
															break 'b106;
														}
													}
													v548 = and_r(cne_r(v546, splat(4294967295u32 as u32)), splat(if a7 { u32::MAX } else { 0 }));
													v551 = and_r(v548, ceq_r(v506, R([vdupq_n_u32(0); 2])));
													v552 = and_r(v505, v551);
													v553 = any(&v552);
													if v553 {
														v577 = ieeb92833a50f8ec9(cx, fp.wrapping_add(20480), v552[0], v552[1], a0, v73[0], v73[1], v73[2], v73[3], v77[0], v77[1], v77[2], v77[3], v546[0], v546[1]);
														v578 = { let c0: R<2> = splat(v60 as u32); i3208a6120f978add(cx, fp.wrapping_add(30208), v552[0], v552[1], a0, c0[0], c0[1], v577[0], v577[1]) };
														i071bde0aa29679b7(cx, fp.wrapping_add(30208), v552[0], v552[1], a0, v578[0], v578[1]);
														cpyb((fp as u64).wrapping_add(26880), (fp as u64).wrapping_add(38912), &v552, 80);
														v581 = { let c0: R<2> = splat(4u32 as u32); if127705edc45d57b(cx, fp.wrapping_add(30208), v552[0], v552[1], v69[0], v69[1], v69[2], v69[3], v577[0], v577[1], c0[0], c0[1]) };
														v582 = ne64(v581, splat64(v85 as u64));
														v584 = and_r(v582, ne64(v581, splat64(v88 as u64)));
														v587 = and_r(v584, ne64(v581, splat64(v91 as u64)));
														v588 = and_r(v552, v587);
														v589 = any(&v588);
														if v589 {
															v592 = bsl_r(v588, splat(4294967295u32 as u32), v546);
															(v595, v596, v597) = (v588, 0u32, v592);
															'l124: loop {
																v598 = any(&v595);
																if v598 {
																	'b142: {
																		v600 = (v596 < 64u32);
																		if v600 {
																			v604 = bsl_r(v595, ceq_r(v597, splat(4294967295u32 as u32)), splat(if v600 { u32::MAX } else { 0 }));
																			v607 = v604;
																			break 'b142;
																		} else {
																			v607 = splat(if v600 { u32::MAX } else { 0 });
																			break 'b142;
																		}
																	}
																	v608 = v607;
																	v609 = and_r(v595, v608);
																	v610 = any(&v609);
																	if v610 {
																		'b159: {
																			v615 = (((a5.wrapping_add(((a6.wrapping_add(v596) as u64))) as u64)) as *const u8).read_unaligned();
																			v616 = (v615 as u32);
																			v617 = clt_r(splat(v616 as u32), v111);
																			v618 = v617;
																			v619 = and_r(v609, v618);
																			v620 = bic_r(v609, v618);
																			v621 = any(&v619);
																			if v621 {
																				v624 = ia394218afc37b2a8(cx, fp.wrapping_add(20480), v619[0], v619[1], a0, v73[0], v73[1], v73[2], v73[3], v77[0], v77[1], v77[2], v77[3], v616);
																				v625 = { let c0: R<2> = splat(v60 as u32); i3208a6120f978add(cx, fp.wrapping_add(30208), v619[0], v619[1], a0, c0[0], c0[1], v624[0], v624[1]) };
																				i071bde0aa29679b7(cx, fp.wrapping_add(30208), v619[0], v619[1], a0, v625[0], v625[1]);
																				cpyb((fp as u64).wrapping_add(26880), (fp as u64).wrapping_add(38912), &v619, 80);
																				v628 = { let c0: R<2> = splat(4u32 as u32); if127705edc45d57b(cx, fp.wrapping_add(30208), v619[0], v619[1], v69[0], v69[1], v69[2], v69[3], v624[0], v624[1], c0[0], c0[1]) };
																				v631 = v628;
																				break 'b159;
																			} else {
																				v631 = splat64(v38 as u64);
																				break 'b159;
																			}
																		}
																		v632 = bsl_w(v620, splat64(v85 as u64), v631);
																		v633 = (v615 as u64);
																		v637 = and_r(v617, eq64(and_r(shr64(v421, (v633 as u32) % 64), splat64(1u64 as u64)), splat64(0u64 as u64)));
																		v639 = and_r(v637, ne64(v632, splat64(v85 as u64)));
																		v641 = and_r(v639, ne64(v632, splat64(v88 as u64)));
																		v644 = and_r(v641, ne64(v632, splat64(v91 as u64)));
																		v645 = and_r(v609, v644);
																		v646 = bsl_r(v645, splat(v616 as u32), v597);
																		v647 = bic_r(v609, v423);
																		v648 = any(&v647);
																		if v648 {
																			v650 = v596.wrapping_add(1u32);
																			(v595, v596, v597) = (v647, v650, v646);
																			continue 'l124;
																		} else {
																			v459 = v646;
																			break 'b58;
																		}
																	} else {
																		v459 = v597;
																		break 'b58;
																	}
																} else {
																	v459 = v597;
																	break 'b58;
																}
															}
														} else {
															v459 = v546;
															break 'b58;
														}
													} else {
														v459 = v546;
														break 'b58;
													}
												}
											}
										} else {
											v459 = v453;
											break 'b58;
										}
									}
									'b66: {
										v463 = bsl_w(v438, orr_r(v421, shlv64(splat64(1u64 as u64), and_r(lo::<2, 4>(cat_w(v459, R([vdupq_n_u32(0); 2]))), splat(63)))), v421);
										v464 = ieeb92833a50f8ec9(cx, fp.wrapping_add(20480), v438[0], v438[1], a0, v73[0], v73[1], v73[2], v73[3], v77[0], v77[1], v77[2], v77[3], v459[0], v459[1]);
										v465 = fla((fp as u64).wrapping_add(13824), 8);
										v466 = { let c0: R<2> = splat(v60 as u32); i3208a6120f978add(cx, fp.wrapping_add(37888), v438[0], v438[1], a0, c0[0], c0[1], v464[0], v464[1]) };
										v467 = fla((fp as u64).wrapping_add(34560), 80);
										i071bde0aa29679b7(cx, fp.wrapping_add(37888), v438[0], v438[1], a0, v466[0], v466[1]);
										v469 = fla((fp as u64).wrapping_add(46592), 80);
										cpyb((fp as u64).wrapping_add(34560), (fp as u64).wrapping_add(46592), &v438, 80);
										v471 = { let c0: R<2> = splat(2u32 as u32); if127705edc45d57b(cx, fp.wrapping_add(37888), v438[0], v438[1], v467[0], v467[1], v467[2], v467[3], v464[0], v464[1], c0[0], c0[1]) };
										{ let o = ld64n((fp as u64).wrapping_add(13824) as u64); st64n((fp as u64).wrapping_add(13824) as u64, bsl_w(v438, v471, o)); }
										v473 = { let c0: R<2> = splat(v60 as u32); i3208a6120f978add(cx, fp.wrapping_add(37888), v438[0], v438[1], a0, c0[0], c0[1], v464[0], v464[1]) };
										i071bde0aa29679b7(cx, fp.wrapping_add(37888), v438[0], v438[1], a0, v473[0], v473[1]);
										cpyb((fp as u64).wrapping_add(34560), (fp as u64).wrapping_add(46592), &v438, 80);
										v476 = { let c0: R<2> = splat(3u32 as u32); if127705edc45d57b(cx, fp.wrapping_add(37888), v438[0], v438[1], v467[0], v467[1], v467[2], v467[3], v464[0], v464[1], c0[0], c0[1]) };
										v477 = { let c0: R<2> = splat(v60 as u32); i3208a6120f978add(cx, fp.wrapping_add(30208), v438[0], v438[1], a0, c0[0], c0[1], v464[0], v464[1]) };
										i071bde0aa29679b7(cx, fp.wrapping_add(30208), v438[0], v438[1], a0, v477[0], v477[1]);
										cpyb((fp as u64).wrapping_add(26880), (fp as u64).wrapping_add(38912), &v438, 80);
										v480 = { let c0: R<2> = splat(4u32 as u32); if127705edc45d57b(cx, fp.wrapping_add(30208), v438[0], v438[1], v69[0], v69[1], v69[2], v69[3], v464[0], v464[1], c0[0], c0[1]) };
										v481 = { let c0: R<2> = splat(v60 as u32); i3208a6120f978add(cx, fp.wrapping_add(30208), v438[0], v438[1], a0, c0[0], c0[1], v464[0], v464[1]) };
										i071bde0aa29679b7(cx, fp.wrapping_add(30208), v438[0], v438[1], a0, v481[0], v481[1]);
										cpyb((fp as u64).wrapping_add(26880), (fp as u64).wrapping_add(38912), &v438, 80);
										v484 = { let c0: R<2> = splat(5u32 as u32); if127705edc45d57b(cx, fp.wrapping_add(30208), v438[0], v438[1], v69[0], v69[1], v69[2], v69[3], v464[0], v464[1], c0[0], c0[1]) };
										v485 = ld64n((fp as u64).wrapping_add(13824) as u64);
										v486 = iee905a2fcc5b4894(cx, fp.wrapping_add(20480), v438[0], v438[1], a0, v73[0], v73[1], v73[2], v73[3], v77[0], v77[1], v77[2], v77[3], v485[0], v485[1], v485[2], v485[3], v476[0], v476[1], v476[2], v476[3]);
										v488 = eq64(v480, splat64(v91 as u64));
										v489 = and_r(v438, v488);
										v490 = any(&v489);
										if v490 {
											v653 = fla((fp as u64).wrapping_add(15104), 4);
											v1522 = (fp as u64).wrapping_add(15104);
											{ let v = v422; { let o: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(15104)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let w: R<2> = bsl_r(v489, v, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(15104)).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } }
											v655 = { let c0: R<4> = splat64(a0 as u64); let c1: R<4> = splat64(a1 as u64); i95a2dedf9658fa36(cx, fp.wrapping_add(20480), v489[0], v489[1], c0[0], c0[1], c0[2], c0[3], c1[0], c1[1], c1[2], c1[3], a4[0], a4[1], v422[0], v422[1], v73[0], v73[1], v73[2], v73[3], v77[0], v77[1], v77[2], v77[3], v464[0], v464[1], v1521, v1522) };
											v657 = cne_r(v655, splat(0u32 as u32));
											v658 = and_r(v489, v657);
											v659 = bsl_r(v658, v655, v424);
											v660 = orr_r(v423, v658);
											v661 = bic_r(v489, v660);
											v662 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(15104)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) };
											v663 = bsl_r(v661, v662, v422);
											(v666, v667, v668, v669) = (v661, v660, v663, v659);
											break 'b66;
										} else {
											(v666, v667, v668, v669) = (v34, v423, v422, v424);
											break 'b66;
										}
									}
									'b81: {
										v670 = bic_r(v438, v666);
										v671 = bic_r(v670, v667);
										v672 = any(&v671);
										if v672 {
											'b89: {
												if v442 {
													v686 = bsl_r(v671, cne_r(v112, splat(4294967295u32 as u32)), splat(if v442 { u32::MAX } else { 0 }));
													v689 = v686;
													break 'b89;
												} else {
													v689 = splat(if v442 { u32::MAX } else { 0 });
													break 'b89;
												}
											}
											v690 = ceq_r(v112, splat(4294967295u32 as u32));
											v691 = eq64(v480, splat64(v85 as u64));
											v693 = orr_r(v690, v691);
											v694 = bic_r(v671, v693);
											v695 = v689;
											v696 = bic_r(v694, v695);
											v698 = clt_r(v459, v110);
											v699 = bic_r(v696, v698);
											v702 = bsl_r(v694, bsl_r(v696, bsl_r(v699, splat(3u32 as u32), splat(4u32 as u32)), splat(2u32 as u32)), splat(0u32 as u32));
											(v704, v705, v706, v707, v708, v709, v710) = (v671, 0u32, v669, v667, splat(if false { u32::MAX } else { 0 }), splat(if false { u32::MAX } else { 0 }), v425);
											'l98: loop {
												'b117: {
													v711 = any(&v704);
													if v711 {
														v722 = clt_r(splat(v705 as u32), v486);
														v723 = and_r(v704, v722);
														v724 = any(&v723);
														if v724 {
															'b127: {
																v727 = ld64n((fp as u64).wrapping_add(13824) as u64);
																v729 = { let c0: R<4> = splat64(((v705 as i64)) as u64); i07b6eb518118d2f4(cx, fp.wrapping_add(20480), v723[0], v723[1], a0, v73[0], v73[1], v73[2], v73[3], v77[0], v77[1], v77[2], v77[3], v727[0], v727[1], v727[2], v727[3], v476[0], v476[1], v476[2], v476[3], c0[0], c0[1], c0[2], c0[3]) };
																v731 = ceq_r(v729, splat(4294967295u32 as u32));
																v732 = and_r(v723, v731);
																v733 = bsl_r(v732, splat(8u32 as u32), v706);
																v734 = orr_r(v707, v732);
																v735 = bic_r(v723, v734);
																v736 = any(&v735);
																if v736 {
																	v739 = cat_w(v729, R([vdupq_n_u32(0); 2]));
																	v740 = fla((fp as u64).wrapping_add(16640), 8);
																	v741 = { let c0: R<4> = splat64(a0 as u64); i6085a79a1b35c68f(cx, fp.wrapping_add(20480), v735[0], v735[1], c0[0], c0[1], c0[2], c0[3], v73[0], v73[1], v73[2], v73[3], v739[0], v739[1], v739[2], v739[3], v740[0], v740[1], v740[2], v740[3]) };
																	v743 = ceq_r(v741, splat(0u32 as u32));
																	v744 = and_r(v735, v743);
																	v745 = bsl_r(v744, splat(8u32 as u32), v733);
																	v746 = orr_r(v734, v744);
																	v747 = bic_r(v735, v746);
																	v748 = any(&v747);
																	if v748 {
																		'b139: {
																			v758 = ceq_r(v741, splat(1u32 as u32));
																			v759 = v758;
																			v760 = and_r(v747, v759);
																			v761 = any(&v760);
																			if v761 {
																				v764 = ld64n((fp as u64).wrapping_add(16640) as u64);
																				v765 = { let c0: R<4> = splat64(a1 as u64); ibbca0afe255ad777(cx, fp.wrapping_add(20480), v760[0], v760[1], c0[0], c0[1], c0[2], c0[3], a4[0], a4[1], v668[0], v668[1], v764[0], v764[1], v764[2], v764[3]) };
																				v767 = bsl_r(v760, ceq_r(v765, splat(4294967295u32 as u32)), v758);
																				v770 = v767;
																				break 'b139;
																			} else {
																				v770 = v758;
																				break 'b139;
																			}
																		}
																		v771 = v770;
																		v772 = and_r(v747, v771);
																		v773 = bsl_r(v772, splat(if true { u32::MAX } else { 0 }), v708);
																		v775 = ceq_r(v741, splat(6u32 as u32));
																		v776 = and_r(v747, v775);
																		v777 = bsl_r(v776, splat(if true { u32::MAX } else { 0 }), v709);
																		(v751, v752, v753, v754) = (v746, v745, v773, v777);
																		break 'b127;
																	} else {
																		(v751, v752, v753, v754) = (v746, v745, v708, v709);
																		break 'b127;
																	}
																} else {
																	(v751, v752, v753, v754) = (v734, v733, v708, v709);
																	break 'b127;
																}
															}
															v755 = bic_r(v723, v751);
															v756 = any(&v755);
															if v756 {
																v779 = v705.wrapping_add(1u32);
																(v704, v705, v706, v707, v708, v709, v710) = (v755, v779, v752, v751, v753, v754, v729);
																continue 'l98;
															} else {
																(v713, v714, v715, v716, v717) = (v751, v752, v753, v754, v729);
																break 'b117;
															}
														} else {
															(v713, v714, v715, v716, v717) = (v707, v706, v708, v709, v710);
															break 'b117;
														}
													} else {
														(v713, v714, v715, v716, v717) = (v707, v706, v708, v709, v710);
														break 'b117;
													}
												}
												v718 = bic_r(v671, v713);
												v719 = any(&v718);
												if v719 {
													'b136: {
														v782 = v691;
														v783 = bic_r(v718, v782);
														v784 = any(&v783);
														if v784 {
															v787 = i89c520f2b19b165a(cx, fp.wrapping_add(20480), v783[0], v783[1], a1, v484[0], v484[1], v484[2], v484[3], v486[0], v486[1]);
															v788 = bsl_r(v783, v787, splat(4294967295u32 as u32));
															v791 = v788;
															break 'b136;
														} else {
															v791 = splat(4294967295u32 as u32);
															break 'b136;
														}
													}
													'b144: {
														v792 = and_r(v718, v782);
														v793 = any(&v792);
														if v793 {
															(v802, v803, v804) = (v792, 0u32, splat(4294967295u32 as u32));
															'l143: loop {
																'b155: {
																	v805 = any(&v802);
																	if v805 {
																		'b160: {
																			v826 = (v803 < 6u32);
																			if v826 {
																				v830 = bsl_r(v802, ceq_r(v804, splat(4294967295u32 as u32)), splat(if v826 { u32::MAX } else { 0 }));
																				v833 = v830;
																				break 'b160;
																			} else {
																				v833 = splat(if v826 { u32::MAX } else { 0 });
																				break 'b160;
																			}
																		}
																		v834 = v833;
																		v835 = and_r(v802, v834);
																		v836 = any(&v835);
																		if v836 {
																			'b179: {
																				v842 = a1.wrapping_add(((320u32.wrapping_add(4u32.wrapping_mul(7u32.wrapping_add(v803))) as u64)));
																				v843 = (((v842 as u64)) as *const u32).read_unaligned();
																				v845 = (((v843 as i64)) != (0i64 as i64));
																				if v845 {
																					v848 = (((v842 as u64)) as *const u32).read_unaligned();
																					v851 = bsl_r(v835, eq64(splat64(((v848 as i64)) as u64), v484), splat(if v845 { u32::MAX } else { 0 }));
																					v854 = v851;
																					break 'b179;
																				} else {
																					v854 = splat(if v845 { u32::MAX } else { 0 });
																					break 'b179;
																				}
																			}
																			v855 = v854;
																			v856 = and_r(v835, v855);
																			v857 = bsl_r(v856, splat(v803 as u32), v804);
																			v858 = bic_r(v835, v713);
																			v859 = any(&v858);
																			if v859 {
																				v861 = v803.wrapping_add(1u32);
																				(v802, v803, v804) = (v858, v861, v857);
																				continue 'l143;
																			} else {
																				v807 = v857;
																				break 'b155;
																			}
																		} else {
																			v807 = v804;
																			break 'b155;
																		}
																	} else {
																		v807 = v804;
																		break 'b155;
																	}
																}
																v808 = bic_r(v792, v713);
																v810 = ceq_r(v807, splat(4294967295u32 as u32));
																v811 = and_r(v808, v810);
																v812 = bsl_r(v811, splat(7u32 as u32), v714);
																v813 = orr_r(v713, v811);
																v814 = bic_r(v808, v666);
																v815 = bic_r(v814, v813);
																v817 = orr_r(v715, v716);
																v818 = and_r(v815, v817);
																v819 = bsl_r(v818, splat(5u32 as u32), v812);
																v820 = orr_r(v813, v818);
																v821 = bic_r(v815, v666);
																v822 = bic_r(v821, v820);
																v823 = bsl_r(v822, splat(5u32 as u32), v717);
																v824 = bsl_r(v822, v807, v426);
																(v797, v798, v799, v800) = (v819, v820, v823, v824);
																break 'b144;
															}
														} else {
															(v797, v798, v799, v800) = (v714, v713, v717, v426);
															break 'b144;
														}
													}
													'b158: {
														if v784 {
															'b161: {
																v865 = eq64(v480, splat64(v88 as u64));
																v866 = and_r(v783, v865);
																v867 = bic_r(v783, v865);
																v868 = any(&v866);
																if v868 {
																	v882 = and_r(ceq_r(v689, R([vdupq_n_u32(0); 2])), v715);
																	v883 = and_r(v866, v882);
																	v884 = bsl_r(v883, splat(4u32 as u32), v797);
																	v885 = orr_r(v798, v883);
																	v886 = bic_r(v866, v666);
																	v887 = bic_r(v886, v885);
																	v888 = bic_r(v887, v695);
																	v890 = bsl_r(v887, bsl_r(v888, splat(4u32 as u32), splat(1u32 as u32)), v799);
																	v892 = ceq_r(v791, splat(4294967295u32 as u32));
																	v893 = bic_r(v887, v892);
																	v895 = bsl_r(v887, bsl_r(v893, v791, splat(255u32 as u32)), v800);
																	v896 = bsl_r(v887, splat(1u32 as u32), splat(0u32 as u32));
																	(v899, v900, v901, v902, v903) = (v890, v895, v885, v896, v884);
																	break 'b161;
																} else {
																	(v899, v900, v901, v902, v903) = (v799, v800, v798, splat(0u32 as u32), v797);
																	break 'b161;
																}
															}
															v904 = any(&v867);
															if v904 {
																'b182: {
																	v906 = and_r(v716, v113);
																	v909 = orr_r(v715, and_r(v906, ceq_r(v116, R([vdupq_n_u32(0); 2]))));
																	v910 = v909;
																	v911 = bic_r(v867, v910);
																	v912 = any(&v911);
																	if v912 {
																		'b189: {
																			v915 = v113;
																			v916 = and_r(v911, v915);
																			v917 = any(&v916);
																			if v917 {
																				'b194: {
																					v936 = eq64(v484, v81);
																					v937 = v936;
																					v938 = bic_r(v916, v937);
																					v939 = any(&v938);
																					if v939 {
																						v945 = { let c0: R<4> = splat64(a0 as u64); i8f12c05781eb4e1d(cx, fp.wrapping_add(20480), v938[0], v938[1], c0[0], c0[1], c0[2], c0[3], v484[0], v484[1], v484[2], v484[3]) };
																						v946 = bsl_r(v938, v945, v936);
																						v949 = v946;
																						break 'b194;
																					} else {
																						v949 = v936;
																						break 'b194;
																					}
																				}
																				v950 = bsl_r(v916, v949, v113);
																				v942 = v950;
																				break 'b189;
																			} else {
																				v942 = v113;
																				break 'b189;
																			}
																		}
																		v943 = bsl_r(v911, v942, v909);
																		v920 = v943;
																		break 'b182;
																	} else {
																		v920 = v909;
																		break 'b182;
																	}
																}
																v923 = orr_r(v689, and_r(v920, v427));
																v924 = bic_r(v867, v923);
																v925 = v920;
																v926 = bic_r(v924, v925);
																v929 = bsl_r(v867, bsl_r(v924, bsl_r(v926, splat(3u32 as u32), splat(2u32 as u32)), splat(1u32 as u32)), v899);
																v931 = ceq_r(v791, splat(4294967295u32 as u32));
																v932 = bic_r(v867, v931);
																v934 = bsl_r(v867, bsl_r(v932, v791, splat(255u32 as u32)), v900);
																(v871, v872, v873, v874, v875) = (v901, v929, v934, v902, v903);
																break 'b158;
															} else {
																(v871, v872, v873, v874, v875) = (v901, v899, v900, v902, v903);
																break 'b158;
															}
														} else {
															(v871, v872, v873, v874, v875) = (v798, v799, v800, splat(0u32 as u32), v797);
															break 'b158;
														}
													}
													v876 = bic_r(v718, v666);
													v877 = bic_r(v876, v871);
													v878 = any(&v877);
													if v878 {
														'b178: {
															v952 = ceq_r(v872, splat(1u32 as u32));
															v955 = orr_r(v952, ceq_r(v872, splat(2u32 as u32)));
															v956 = and_r(v877, v955);
															v957 = any(&v956);
															if v957 {
																'b183: {
																	v961 = ceq_r(v791, splat(4294967295u32 as u32));
																	v962 = bic_r(v956, v961);
																	v963 = any(&v962);
																	if v963 {
																		v1019 = ceq_r(v791, splat(2u32 as u32));
																		v1020 = bic_r(v962, v1019);
																		v1022 = ceq_r(v791, splat(3u32 as u32));
																		v1023 = bic_r(v1020, v1022);
																		v1025 = ceq_r(v791, splat(6u32 as u32));
																		v1026 = bic_r(v1023, v1025);
																		v1030 = bsl_r(v962, bsl_r(v1020, bsl_r(v1023, bsl_r(v1026, splat(1u32 as u32), splat(4294967295u32 as u32)), splat(2u32 as u32)), splat(3u32 as u32)), splat(4294967295u32 as u32));
																		v1033 = v1030;
																		break 'b183;
																	} else {
																		v1033 = splat(4294967295u32 as u32);
																		break 'b183;
																	}
																}
																'b197: {
																	v1035 = cne_r(v1033, splat(4294967295u32 as u32));
																	v1036 = and_r(v956, v1035);
																	v1037 = any(&v1036);
																	if v1037 {
																		'b201: {
																			v1039 = ld64n((fp as u64).wrapping_add(13824) as u64);
																			v1041 = { let c0: R<4> = cat_w(v1033, R([vdupq_n_u32(0); 2])); i07b6eb518118d2f4(cx, fp.wrapping_add(20480), v1036[0], v1036[1], a0, v73[0], v73[1], v73[2], v73[3], v77[0], v77[1], v77[2], v77[3], v1039[0], v1039[1], v1039[2], v1039[3], v476[0], v476[1], v476[2], v476[3], c0[0], c0[1], c0[2], c0[3]) };
																			v1042 = cne_r(v1041, splat(4294967295u32 as u32));
																			v1043 = v1042;
																			v1044 = and_r(v1036, v1043);
																			v1045 = any(&v1044);
																			if v1045 {
																				v1055 = cat_w(v1041, R([vdupq_n_u32(0); 2]));
																				v1056 = fla((fp as u64).wrapping_add(18432), 8);
																				v1057 = { let c0: R<4> = splat64(a0 as u64); i6085a79a1b35c68f(cx, fp.wrapping_add(20480), v1044[0], v1044[1], c0[0], c0[1], c0[2], c0[3], v73[0], v73[1], v73[2], v73[3], v1055[0], v1055[1], v1055[2], v1055[3], v1056[0], v1056[1], v1056[2], v1056[3]) };
																				v1059 = bsl_r(v1044, ceq_r(v1057, splat(1u32 as u32)), v1042);
																				v1062 = v1059;
																				break 'b201;
																			} else {
																				v1062 = v1042;
																				break 'b201;
																			}
																		}
																		v1063 = v1062;
																		v1064 = and_r(v1036, v1063);
																		v1065 = any(&v1064);
																		if v1065 {
																			v1067 = fla((fp as u64).wrapping_add(18432), 8);
																			v1068 = ld64n((fp as u64).wrapping_add(18432) as u64);
																			v1069 = { let c0: R<4> = splat64(a1 as u64); ibbca0afe255ad777(cx, fp.wrapping_add(20480), v1064[0], v1064[1], c0[0], c0[1], c0[2], c0[3], a4[0], a4[1], v668[0], v668[1], v1068[0], v1068[1], v1068[2], v1068[3]) };
																			v1071 = cne_r(v1069, splat(4294967295u32 as u32));
																			v1072 = and_r(v1064, v1071);
																			v1073 = any(&v1072);
																			if v1073 {
																				'b224: {
																					v1078 = add_r(a4, mul_r(splat(4u32 as u32), add_r(v1069, splat(1u32 as u32))));
																					v1081 = ld_u32((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v1072, v1078), 1);
																					v1083 = and_r(({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(v1081.0[r], vdupq_n_s32(-(((8u32 as u32) % 32) as i32))); r += 1; } R(_o) }), splat(255u32 as u32));
																					v1084 = clt_r(v1083, splat(6u32 as u32));
																					v1085 = v1084;
																					v1086 = and_r(v1072, v1085);
																					v1087 = any(&v1086);
																					if v1087 {
																						v1091 = and_r(({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(v1081.0[r], vdupq_n_s32(-(((16u32 as u32) % 32) as i32))); r += 1; } R(_o) }), splat(255u32 as u32));
																						v1093 = ceq_r(v1083, splat(2u32 as u32));
																						v1094 = bic_r(v1086, v1093);
																						v1096 = ceq_r(v1083, splat(3u32 as u32));
																						v1097 = bic_r(v1094, v1096);
																						v1099 = ceq_r(v1083, splat(6u32 as u32));
																						v1100 = bic_r(v1097, v1099);
																						v1105 = bsl_r(v1086, ceq_r(v1091, bsl_r(v1094, bsl_r(v1097, bsl_r(v1100, splat(1u32 as u32), splat(4294967295u32 as u32)), splat(2u32 as u32)), splat(3u32 as u32))), v1084);
																						v1108 = v1105;
																						break 'b224;
																					} else {
																						v1108 = v1084;
																						break 'b224;
																					}
																				}
																				v1109 = v1108;
																				v1110 = and_r(v1072, v1109);
																				v1111 = bsl_r(v1110, v1081, splat(4294967295u32 as u32));
																				v1048 = v1111;
																				break 'b197;
																			} else {
																				v1048 = splat(4294967295u32 as u32);
																				break 'b197;
																			}
																		} else {
																			v1048 = splat(4294967295u32 as u32);
																			break 'b197;
																		}
																	} else {
																		v1048 = splat(4294967295u32 as u32);
																		break 'b197;
																	}
																}
																'b208: {
																	v1050 = cne_r(v1048, splat(4294967295u32 as u32));
																	v1051 = and_r(v956, v1050);
																	v1052 = bic_r(v956, v1050);
																	v1053 = any(&v1051);
																	if v1053 {
																		v1114 = bsl_r(v1051, and_r(v1048, splat(255u32 as u32)), splat(255u32 as u32));
																		v1117 = v1114;
																		break 'b208;
																	} else {
																		v1117 = splat(255u32 as u32);
																		break 'b208;
																	}
																}
																v1118 = any(&v1052);
																if v1118 {
																	v1124 = orr_r(ceq_r(and_r(v82, ceq_r(v791, splat(6u32 as u32))), R([vdupq_n_u32(0); 2])), v689);
																	v1125 = and_r(v1052, v1124);
																	v1126 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(12288)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) };
																	v1127 = bsl_r(v1125, v1126, splat(4294967295u32 as u32));
																	v1128 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(12288)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) };
																	v1129 = bsl_r(v1125, v1128, v1117);
																	v1130 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(12288)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) };
																	{ let v = add_r(v1130, splat(1u32 as u32)); { let o: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(12288)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let w: R<2> = bsl_r(v1125, v, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(12288)).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } }
																	(v966, v967) = (v1127, v1129);
																	break 'b178;
																} else {
																	(v966, v967) = (splat(4294967295u32 as u32), v1117);
																	break 'b178;
																}
															} else {
																(v966, v967) = (splat(4294967295u32 as u32), splat(255u32 as u32));
																break 'b178;
															}
														}
														v969 = add_r(a4, mul_r(splat(4u32 as u32), v668));
														{ let i = words2(v969); stj_u32(v877, v872, |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
														v975 = add_r(a4, mul_r(splat(4u32 as u32), add_r(v668, splat(1u32 as u32))));
														v977 = add64(splat64(a1 as u64), cat_w(v975, R([vdupq_n_u32(0); 2])));
														{ let i = words2(v975); stj_u32(v877, (lo::<2, 4>(v484)), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
														v982 = add_r(a4, mul_r(splat(4u32 as u32), add_r(v668, splat(2u32 as u32))));
														{ let i = words2(v982); stj_u32(v877, v486, |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
														v988 = add_r(a4, mul_r(splat(4u32 as u32), add_r(v668, splat(3u32 as u32))));
														v990 = add64(splat64(a1 as u64), cat_w(v988, R([vdupq_n_u32(0); 2])));
														v992 = orr_r(v873, ({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(v702.0[r], vdupq_n_s32((((8u32 as u32) % 32) as i32))); r += 1; } R(_o) }));
														{ let i = words2(v988); stj_u32(v877, orr_r(v992, ({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(v874.0[r], vdupq_n_s32((((16u32 as u32) % 32) as i32))); r += 1; } R(_o) })), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
														v998 = add_r(a4, mul_r(splat(4u32 as u32), add_r(v668, splat(4u32 as u32))));
														v1000 = add64(splat64(a1 as u64), cat_w(v998, R([vdupq_n_u32(0); 2])));
														v1001 = ld64n((fp as u64).wrapping_add(13824) as u64);
														{ let i = words2(v998); stj_u32(v877, (lo::<2, 4>(v1001)), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
														v1006 = add_r(a4, mul_r(splat(4u32 as u32), add_r(v668, splat(5u32 as u32))));
														v1008 = add64(splat64(a1 as u64), cat_w(v1006, R([vdupq_n_u32(0); 2])));
														{ let i = words2(v1006); stj_u32(v877, (lo::<2, 4>(v476)), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
														v1013 = add_r(a4, mul_r(splat(4u32 as u32), add_r(v668, splat(6u32 as u32))));
														{ let i = words2(v1013); stj_u32(v877, v966, |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
														(v1135, v1136, v1137) = (v877, 0u32, splat(0u32 as u32));
														'l184: loop {
															'b200: {
																v1138 = any(&v1135);
																if v1138 {
																	v1157 = clt_r(splat(v1136 as u32), v486);
																	v1158 = and_r(v1135, v1157);
																	v1159 = any(&v1158);
																	if v1159 {
																		'b211: {
																			v1162 = ld64n((fp as u64).wrapping_add(13824) as u64);
																			v1164 = { let c0: R<4> = splat64(((v1136 as i64)) as u64); i07b6eb518118d2f4(cx, fp.wrapping_add(20480), v1158[0], v1158[1], a0, v73[0], v73[1], v73[2], v73[3], v77[0], v77[1], v77[2], v77[3], v1162[0], v1162[1], v1162[2], v1162[3], v476[0], v476[1], v476[2], v476[3], c0[0], c0[1], c0[2], c0[3]) };
																			v1165 = cat_w(v1164, R([vdupq_n_u32(0); 2]));
																			v1166 = fla((fp as u64).wrapping_add(18432), 8);
																			v1167 = { let c0: R<4> = splat64(a0 as u64); i6085a79a1b35c68f(cx, fp.wrapping_add(20480), v1158[0], v1158[1], c0[0], c0[1], c0[2], c0[3], v73[0], v73[1], v73[2], v73[3], v1165[0], v1165[1], v1165[2], v1165[3], v1166[0], v1166[1], v1166[2], v1166[3]) };
																			v1168 = add_r(v668, splat(8u32 as u32));
																			v1170 = add_r(v1168, splat(4u32.wrapping_mul(v1136) as u32));
																			v1172 = add_r(a4, mul_r(splat(4u32 as u32), v1170));
																			v1174 = add64(splat64(a1 as u64), cat_w(v1172, R([vdupq_n_u32(0); 2])));
																			{ let i = words2(v1172); stj_u32(v1158, splat(0u32 as u32), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																			v1177 = ceq_r(v1167, splat(1u32 as u32));
																			v1178 = and_r(v1158, v1177);
																			v1179 = any(&v1178);
																			if v1179 {
																				v1182 = ld64n((fp as u64).wrapping_add(18432) as u64);
																				v1183 = { let c0: R<4> = splat64(a1 as u64); ibbca0afe255ad777(cx, fp.wrapping_add(20480), v1178[0], v1178[1], c0[0], c0[1], c0[2], c0[3], a4[0], a4[1], v1170[0], v1170[1], v1182[0], v1182[1], v1182[2], v1182[3]) };
																				v1184 = cne_r(v1183, splat(4294967295u32 as u32));
																				v1187 = and_r(v1184, cge_r(v1183, v668));
																				v1188 = and_r(v1178, v1187);
																				v1189 = bic_r(v1178, v1187);
																				v1190 = bsl_r(v1188, splat(3u32 as u32), v1167);
																				v1193 = add_r(a4, mul_r(splat(4u32 as u32), add_r(v1183, splat(1u32 as u32))));
																				v1195 = add64(splat64(a1 as u64), cat_w(v1193, R([vdupq_n_u32(0); 2])));
																				v1196 = ld_u32(base_on(&v1188, 0u64.wrapping_add((a1 as u64))), ix_on(v1188, v1193), 1);
																				v1197 = bsl_r(v1188, v1196, splat(0u32 as u32));
																				v1198 = any(&v1189);
																				if v1198 {
																					v1241 = v1184;
																					v1242 = and_r(v1189, v1241);
																					v1243 = bic_r(v1189, v1241);
																					v1244 = bsl_r(v1242, splat(2u32 as u32), v1190);
																					v1245 = ld_u32(base_on(&v1242, 0u64.wrapping_add((a1 as u64))), ix_on(v1242, v1193), 1);
																					v1246 = bsl_r(v1242, v1245, v1197);
																					v1247 = any(&v1243);
																					if v1247 {
																						'b225: {
																							v1251 = and_r(v82, cne_r(v791, splat(4294967295u32 as u32)));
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
																							v1267 = ceq_r(v791, splat(4294967295u32 as u32));
																							v1268 = bic_r(v1256, v1267);
																							v1271 = orr_r(v967, ({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(bsl_r(v1268, v791, splat(254u32 as u32)).0[r], vdupq_n_s32((((8u32 as u32) % 32) as i32))); r += 1; } R(_o) }));
																							v1274 = bsl_r(v1256, orr_r(v1271, splat(v1136.wrapping_shl(16u32 as u32) as u32)), v1263);
																							(v1201, v1202) = (v1244, v1274);
																							break 'b211;
																						} else {
																							(v1201, v1202) = (v1244, v1263);
																							break 'b211;
																						}
																					} else {
																						(v1201, v1202) = (v1244, v1246);
																						break 'b211;
																					}
																				} else {
																					(v1201, v1202) = (v1190, v1197);
																					break 'b211;
																				}
																			} else {
																				(v1201, v1202) = (v1167, splat(0u32 as u32));
																				break 'b211;
																			}
																		}
																		v1203 = ceq_r(v1201, splat(2u32 as u32));
																		v1205 = orr_r(v1203, ceq_r(v1201, splat(4u32 as u32)));
																		v1208 = orr_r(v1205, ceq_r(v1201, splat(5u32 as u32)));
																		v1209 = and_r(v1158, v1208);
																		v1212 = bsl_r(v1209, orr_r(v1137, splat(1u32.wrapping_shl(v1136 as u32) as u32)), v1137);
																		{ let i = words2(v1172); stj_u32(v1158, v1201, |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																		v1216 = add_r(a4, mul_r(splat(4u32 as u32), add_r(v1170, splat(1u32 as u32))));
																		{ let i = words2(v1216); stj_u32(v1158, v1202, |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																		v1222 = add_r(a4, mul_r(splat(4u32 as u32), add_r(v1170, splat(2u32 as u32))));
																		v1224 = add64(splat64(a1 as u64), cat_w(v1222, R([vdupq_n_u32(0); 2])));
																		v1225 = ld64n((fp as u64).wrapping_add(18432) as u64);
																		{ let i = words2(v1222); stj_u32(v1158, (lo::<2, 4>(v1225)), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																		v1230 = add_r(a4, mul_r(splat(4u32 as u32), add_r(v1170, splat(3u32 as u32))));
																		v1232 = add64(splat64(a1 as u64), cat_w(v1230, R([vdupq_n_u32(0); 2])));
																		v1233 = ld64n((fp as u64).wrapping_add(18432) as u64);
																		{ let i = words2(v1230); stj_u32(v1158, (lo::<2, 4>(shr64(v1233, (32u64 as u32) % 64))), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																		v1238 = bic_r(v1158, v871);
																		v1239 = any(&v1238);
																		if v1239 {
																			v1277 = v1136.wrapping_add(1u32);
																			(v1135, v1136, v1137) = (v1238, v1277, v1212);
																			continue 'l184;
																		} else {
																			v1140 = v1212;
																			break 'b200;
																		}
																	} else {
																		v1140 = v1137;
																		break 'b200;
																	}
																} else {
																	v1140 = v1137;
																	break 'b200;
																}
															}
															v1143 = add_r(a4, mul_r(splat(4u32 as u32), add_r(v668, splat(7u32 as u32))));
															{ let i = words2(v1143); stj_u32(v877, v1140, |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
															v1150 = bsl_r(v877, add_r(v668, add_r(splat(8u32 as u32), mul_r(splat(4u32 as u32), v486))), v668);
															v1152 = ne64(v480, splat64(v85 as u64));
															v1153 = and_r(v877, v1152);
															v1154 = bsl_r(v1153, splat(if false { u32::MAX } else { 0 }), v427);
															(v676, v677, v678, v679, v680, v681) = (v871, v1150, v875, v872, v873, v1154);
															break 'b81;
														}
													} else {
														(v676, v677, v678, v679, v680, v681) = (v871, v668, v875, v872, v873, v427);
														break 'b81;
													}
												} else {
													(v676, v677, v678, v679, v680, v681) = (v713, v668, v714, v717, v426, v427);
													break 'b81;
												}
											}
										} else {
											(v676, v677, v678, v679, v680, v681) = (v667, v668, v669, v425, v426, v427);
											break 'b81;
										}
									}
									v682 = bic_r(v438, v676);
									v683 = any(&v682);
									if v683 {
										v1280 = v420.wrapping_add(1u32);
										(v419, v420, v421, v422, v423, v424, v425, v426, v427) = (v682, v1280, v463, v677, v676, v678, v679, v680, v681);
										continue 'l26;
									} else {
										(v430, v431, v432) = (v676, v677, v678);
										break 'b38;
									}
								} else {
									(v430, v431, v432) = (v423, v422, v424);
									break 'b38;
								}
							} else {
								(v430, v431, v432) = (v423, v422, v424);
								break 'b38;
							}
						}
						v433 = bic_r(v273, v430);
						v434 = any(&v433);
						if v434 {
							'b55: {
								v1283 = and_r(v433, v148);
								v1284 = any(&v1283);
								if v1284 {
									v1288 = add_r(a4, mul_r(splat(4u32 as u32), v431));
									stg_u32_o((0u64.wrapping_add((a1 as u64))) as *mut u8, v1288, 1, v1283, splat(8u32 as u32));
									v1294 = add_r(a4, mul_r(splat(4u32 as u32), add_r(v431, splat(1u32 as u32))));
									stg_u32_o((0u64.wrapping_add((a1 as u64))) as *mut u8, v1294, 1, v1283, v132);
									v1300 = add_r(a4, mul_r(splat(4u32 as u32), add_r(v431, splat(2u32 as u32))));
									stg_u32_o((0u64.wrapping_add((a1 as u64))) as *mut u8, v1300, 1, v1283, splat(0u32 as u32));
									v1306 = add_r(a4, mul_r(splat(4u32 as u32), add_r(v431, splat(3u32 as u32))));
									stg_u32_o((0u64.wrapping_add((a1 as u64))) as *mut u8, v1306, 1, v1283, splat(255u32 as u32));
									v1312 = add_r(a4, mul_r(splat(4u32 as u32), add_r(v431, splat(4u32 as u32))));
									stg_u32_o((0u64.wrapping_add((a1 as u64))) as *mut u8, v1312, 1, v1283, splat(4294967295u32 as u32));
									v1318 = add_r(a4, mul_r(splat(4u32 as u32), add_r(v431, splat(5u32 as u32))));
									stg_u32_o((0u64.wrapping_add((a1 as u64))) as *mut u8, v1318, 1, v1283, splat(4294967295u32 as u32));
									v1324 = add_r(a4, mul_r(splat(4u32 as u32), add_r(v431, splat(6u32 as u32))));
									stg_u32_o((0u64.wrapping_add((a1 as u64))) as *mut u8, v1324, 1, v1283, splat(4294967295u32 as u32));
									v1330 = add_r(a4, mul_r(splat(4u32 as u32), add_r(v431, splat(7u32 as u32))));
									stg_u32_o((0u64.wrapping_add((a1 as u64))) as *mut u8, v1330, 1, v1283, splat(0u32 as u32));
									v1334 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(12288)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) };
									{ let i = words2(v160); stj_u32(v1283, v1334, |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
									v1336 = bsl_r(v1283, splat(0u32 as u32), v432);
									v1337 = orr_r(v430, v1283);
									(v1340, v1341) = (v1337, v1336);
									break 'b55;
								} else {
									(v1340, v1341) = (v430, v432);
									break 'b55;
								}
							}
							v1342 = bic_r(v433, v1340);
							v1343 = any(&v1342);
							if v1343 {
								v1346 = add_r(a4, mul_r(splat(4u32 as u32), v431));
								stg_u32_o((0u64.wrapping_add((a1 as u64))) as *mut u8, v1346, 1, v1342, splat(6u32 as u32));
								v1352 = add_r(a4, mul_r(splat(4u32 as u32), add_r(v431, splat(1u32 as u32))));
								stg_u32_o((0u64.wrapping_add((a1 as u64))) as *mut u8, v1352, 1, v1342, v132);
								v1358 = add_r(a4, mul_r(splat(4u32 as u32), add_r(v431, splat(2u32 as u32))));
								stg_u32_o((0u64.wrapping_add((a1 as u64))) as *mut u8, v1358, 1, v1342, v118);
								v1364 = add_r(a4, mul_r(splat(4u32 as u32), add_r(v431, splat(3u32 as u32))));
								stg_u32_o((0u64.wrapping_add((a1 as u64))) as *mut u8, v1364, 1, v1342, splat(255u32 as u32));
								v1370 = add_r(a4, mul_r(splat(4u32 as u32), add_r(v431, splat(4u32 as u32))));
								stg_u32_o((0u64.wrapping_add((a1 as u64))) as *mut u8, v1370, 1, v1342, splat(4294967295u32 as u32));
								v1376 = add_r(a4, mul_r(splat(4u32 as u32), add_r(v431, splat(5u32 as u32))));
								stg_u32_o((0u64.wrapping_add((a1 as u64))) as *mut u8, v1376, 1, v1342, splat(4294967295u32 as u32));
								v1382 = add_r(a4, mul_r(splat(4u32 as u32), add_r(v431, splat(6u32 as u32))));
								stg_u32_o((0u64.wrapping_add((a1 as u64))) as *mut u8, v1382, 1, v1342, splat(4294967295u32 as u32));
								(v1388, v1389, v1390, v1391, v1392) = (v1342, 0u32, v1341, v1340, splat(0u32 as u32));
								'l64: loop {
									'b75: {
										v1393 = any(&v1388);
										if v1393 {
											v1402 = clt_r(splat(v1389 as u32), v118);
											v1403 = and_r(v1388, v1402);
											v1404 = any(&v1403);
											if v1404 {
												'b94: {
													v1408 = ie3ac69b79ae9a39a(cx, fp.wrapping_add(20480), v1403[0], v1403[1], a0, v73[0], v73[1], v73[2], v73[3], v77[0], v77[1], v77[2], v77[3], v117, v117, ((v1389 as i64)));
													v1410 = ceq_r(v1408, splat(4294967295u32 as u32));
													v1411 = and_r(v1403, v1410);
													v1412 = bsl_r(v1411, splat(8u32 as u32), v1390);
													v1413 = orr_r(v1391, v1411);
													v1414 = bic_r(v1403, v1413);
													v1415 = any(&v1414);
													if v1415 {
														'b99: {
															v1418 = cat_w(v1408, R([vdupq_n_u32(0); 2]));
															v1419 = fla((fp as u64).wrapping_add(13824), 8);
															v1420 = { let c0: R<4> = splat64(a0 as u64); i6085a79a1b35c68f(cx, fp.wrapping_add(20480), v1414[0], v1414[1], c0[0], c0[1], c0[2], c0[3], v73[0], v73[1], v73[2], v73[3], v1418[0], v1418[1], v1418[2], v1418[3], v1419[0], v1419[1], v1419[2], v1419[3]) };
															v1421 = add_r(v431, splat(8u32 as u32));
															v1423 = add_r(v1421, splat(4u32.wrapping_mul(v1389) as u32));
															v1425 = ceq_r(v1420, splat(1u32 as u32));
															v1426 = and_r(v1414, v1425);
															v1427 = bic_r(v1414, v1425);
															v1428 = any(&v1426);
															if v1428 {
																v1437 = ld64n((fp as u64).wrapping_add(13824) as u64);
																v1438 = { let c0: R<4> = splat64(a1 as u64); ibbca0afe255ad777(cx, fp.wrapping_add(20480), v1426[0], v1426[1], c0[0], c0[1], c0[2], c0[3], a4[0], a4[1], v431[0], v431[1], v1437[0], v1437[1], v1437[2], v1437[3]) };
																v1440 = ceq_r(v1438, splat(4294967295u32 as u32));
																v1441 = and_r(v1426, v1440);
																v1442 = bsl_r(v1441, splat(6u32 as u32), v1412);
																v1443 = orr_r(v1413, v1441);
																v1444 = bic_r(v1426, v1443);
																v1445 = bsl_r(v1444, splat(2u32 as u32), v1420);
																v1448 = add_r(a4, mul_r(splat(4u32 as u32), add_r(v1438, splat(1u32 as u32))));
																v1451 = ld_u32(base_on(&v1444, 0u64.wrapping_add((a1 as u64))), ix_on(v1444, v1448), 1);
																v1452 = bsl_r(v1444, v1451, splat(0u32 as u32));
																(v1455, v1456, v1457, v1458) = (v1445, v1442, v1443, v1452);
																break 'b99;
															} else {
																(v1455, v1456, v1457, v1458) = (v1420, v1412, v1413, splat(0u32 as u32));
																break 'b99;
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
															v1477 = add_r(a4, mul_r(splat(4u32 as u32), v1423));
															{ let i = words2(v1477); stj_u32(v1470, v1455, |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
															v1483 = add_r(a4, mul_r(splat(4u32 as u32), add_r(v1423, splat(1u32 as u32))));
															{ let i = words2(v1483); stj_u32(v1470, v1458, |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
															v1489 = add_r(a4, mul_r(splat(4u32 as u32), add_r(v1423, splat(2u32 as u32))));
															v1491 = add64(splat64(a1 as u64), cat_w(v1489, R([vdupq_n_u32(0); 2])));
															v1492 = ld64n((fp as u64).wrapping_add(13824) as u64);
															{ let i = words2(v1489); stj_u32(v1470, (lo::<2, 4>(v1492)), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
															v1497 = add_r(a4, mul_r(splat(4u32 as u32), add_r(v1423, splat(3u32 as u32))));
															v1499 = add64(splat64(a1 as u64), cat_w(v1497, R([vdupq_n_u32(0); 2])));
															v1500 = ld64n((fp as u64).wrapping_add(13824) as u64);
															{ let i = words2(v1497); stj_u32(v1470, (lo::<2, 4>(shr64(v1500, (32u64 as u32) % 64))), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
															(v1431, v1432, v1433) = (v1469, v1468, v1475);
															break 'b94;
														} else {
															(v1431, v1432, v1433) = (v1469, v1468, v1392);
															break 'b94;
														}
													} else {
														(v1431, v1432, v1433) = (v1413, v1412, v1392);
														break 'b94;
													}
												}
												v1434 = bic_r(v1403, v1431);
												v1435 = any(&v1434);
												if v1435 {
													v1507 = v1389.wrapping_add(1u32);
													(v1388, v1389, v1390, v1391, v1392) = (v1434, v1507, v1432, v1431, v1433);
													continue 'l64;
												} else {
													(v1395, v1396, v1397) = (v1431, v1433, v1432);
													break 'b75;
												}
											} else {
												(v1395, v1396, v1397) = (v1391, v1392, v1390);
												break 'b75;
											}
										} else {
											(v1395, v1396, v1397) = (v1391, v1392, v1390);
											break 'b75;
										}
									}
									v1398 = bic_r(v1342, v1395);
									v1399 = any(&v1398);
									if v1399 {
										v1512 = add_r(a4, mul_r(splat(4u32 as u32), add_r(v431, splat(7u32 as u32))));
										stg_u32_o((0u64.wrapping_add((a1 as u64))) as *mut u8, v1512, 1, v1398, v1396);
										v1516 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(12288)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) };
										{ let i = words2(v160); stj_u32(v1398, v1516, |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
										v1518 = bsl_r(v1398, splat(0u32 as u32), v1397);
										v97 = v1518;
										break 'b4;
									} else {
										v97 = v1397;
										break 'b4;
									}
								}
							} else {
								v97 = v1341;
								break 'b4;
							}
						} else {
							v97 = v432;
							break 'b4;
						}
					}
				} else {
					v97 = v271;
					break 'b4;
				}
			}
		} else {
			v97 = splat(0u32 as u32);
			break 'b4;
		}
	}
	return v97;
}

/// `ch_next_step`, called.
pub(super) unsafe extern "C" fn i754220c2651cf918(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0: u64, a1_0: uint32x4_t, a1_1: uint32x4_t, a1_2: uint32x4_t, a1_3: uint32x4_t, a2_0: uint32x4_t, a2_1: uint32x4_t, a2_2: uint32x4_t, a2_3: uint32x4_t, a3: bool, a4: i64, a5: i64) -> R<2> {
	let k = R([k_0, k_1]);
	let a1 = R([a1_0, a1_1, a1_2, a1_3]);
	let a2 = R([a2_0, a2_1, a2_2, a2_3]);
	let mut v2: R<2>;
	let mut v14: u32;
	let mut v40: R<2>;
	let mut v18: R<4>;
	let mut v19: R<4>;
	let mut v20: u64;
	let mut v22: u64;
	let mut v25: R<4>;
	let mut v27: R<4>;
	let mut v29: R<4>;
	let mut v31: R<4>;
	let mut v33: R<4>;
	let mut v35: R<4>;
	let mut v38: R<2>;
	let mut v42: R<2>;
	let mut v43: R<2>;
	let mut v44: R<2>;
	let mut v45: R<4>;
	let mut v46: R<4>;
	let mut v47: bool;
	let mut v50: R<2>;
	let mut v51: R<2>;
	let mut v52: bool;
	let mut v55: R<2>;
	let mut v56: R<4>;
	let mut v58: R<4>;
	let mut v60: R<4>;
	let mut v61: R<2>;
	let mut v64: R<4>;
	let mut v65: bool;
	let mut v68: R<2>;
	let mut v69: R<2>;
	let mut v74: R<2>;
	let mut v77: R<2>;
	let mut v78: R<2>;
	let mut v79: R<2>;
	let mut v80: R<2>;
	let mut v81: bool;
	let mut v83: R<2>;
	let mut v84: R<2>;
	let mut v85: R<2>;
	let mut v86: bool;
	let mut v89: R<2>;
	let mut v90: R<4>;
	let mut v91: R<4>;
	let mut v93: R<2>;
	let mut v94: R<2>;
	let mut v98: R<2>;
	let mut v101: R<2>;
	let mut v102: R<2>;
	let mut v103: R<2>;
	let mut v104: R<2>;
	let mut v105: R<4>;
	let mut v106: R<4>;
	let mut v108: R<2>;
	'b3: {
		v2 = k;
		v14 = (((a0.wrapping_add(180u64) as u64)) as *const u32).read_unaligned();
		if ((v14 == 4294967295u32)) {
			v40 = splat(4294967295u32 as u32);
			break 'b3;
		} else {
			v18 = fla((fp as u64).wrapping_add(8960), 368);
			v19 = fla((fp as u64).wrapping_add(40704), 368);
			v20 = (fp as u64).wrapping_add(52480);
			i297acb71bf87cbcb(cx, fp.wrapping_add(76288), v2[0], v2[1], a0, v14);
			v22 = (fp as u64).wrapping_add(94208);
			core::ptr::copy((v22 as u64) as *const u8, (v20 as u64) as *mut u8, 368);
			cpy(at((fp as u64).wrapping_add(40704), iota(0), 368), [(v20 as u64); 8], &v2, 368);
			v25 = fla((fp as u64).wrapping_add(41008), 368);
			stj_u32(v2, splat(2u32 as u32), |j| (((fp as u64).wrapping_add(41008)).wrapping_add(j as u64 * 368)) as *mut u8);
			v27 = fla((fp as u64).wrapping_add(40984), 368);
			stj_u64(v2, splat64(16u64 as u64), |j| (((fp as u64).wrapping_add(40984)).wrapping_add(j as u64 * 368)) as *mut u8);
			v29 = fla((fp as u64).wrapping_add(40968), 368);
			stj_u64(v2, a1, |j| (((fp as u64).wrapping_add(40968)).wrapping_add(j as u64 * 368)) as *mut u8);
			v31 = fla((fp as u64).wrapping_add(40976), 368);
			stj_u64(v2, a2, |j| (((fp as u64).wrapping_add(40976)).wrapping_add(j as u64 * 368)) as *mut u8);
			v33 = fla((fp as u64).wrapping_add(64512), 368);
			cpyb((fp as u64).wrapping_add(64512), (fp as u64).wrapping_add(40704), &v2, 368);
			v35 = fla((fp as u64).wrapping_add(20736), 368);
			cpyb((fp as u64).wrapping_add(20736), (fp as u64).wrapping_add(64512), &v2, 368);
			cpyb((fp as u64).wrapping_add(8960), (fp as u64).wrapping_add(20736), &v2, 368);
			v38 = i38a045319cac6beb(cx, fp.wrapping_add(33792), v2[0], v2[1], v18[0], v18[1], v18[2], v18[3]);
			(v42, v43, v44, v45, v46) = (v2, v38, splat(4294967295u32 as u32), splat64((0i64 as i64) as u64), splat64((0i64 as i64) as u64));
			'l4: loop {
				v47 = any(&v42);
				if v47 {
					v50 = cne_r(v43, splat(4294967295u32 as u32));
					v51 = and_r(v42, v50);
					v52 = any(&v51);
					if v52 {
						'b11: {
							v55 = { let c0: R<2> = splat(v14 as u32); i3208a6120f978add(cx, fp.wrapping_add(43520), v51[0], v51[1], a0, c0[0], c0[1], v43[0], v43[1]) };
							v56 = fla((fp as u64).wrapping_add(40192), 80);
							i071bde0aa29679b7(cx, fp.wrapping_add(43520), v51[0], v51[1], a0, v55[0], v55[1]);
							v58 = fla((fp as u64).wrapping_add(52224), 80);
							cpyb((fp as u64).wrapping_add(40192), (fp as u64).wrapping_add(52224), &v51, 80);
							v60 = { let c0: R<2> = splat(2u32 as u32); if127705edc45d57b(cx, fp.wrapping_add(43520), v51[0], v51[1], v56[0], v56[1], v56[2], v56[3], v43[0], v43[1], c0[0], c0[1]) };
							v61 = { let c0: R<2> = splat(v14 as u32); i3208a6120f978add(cx, fp.wrapping_add(43520), v51[0], v51[1], a0, c0[0], c0[1], v43[0], v43[1]) };
							i071bde0aa29679b7(cx, fp.wrapping_add(43520), v51[0], v51[1], a0, v61[0], v61[1]);
							cpyb((fp as u64).wrapping_add(40192), (fp as u64).wrapping_add(52224), &v51, 80);
							v64 = { let c0: R<2> = splat(3u32 as u32); if127705edc45d57b(cx, fp.wrapping_add(43520), v51[0], v51[1], v56[0], v56[1], v56[2], v56[3], v43[0], v43[1], c0[0], c0[1]) };
							v65 = (!a3);
							if v65 {
								v68 = lt64s(splat64(a4 as u64), v60);
								v69 = eq64(splat64(a4 as u64), v60);
								v74 = bsl_r(v51, ceq_r(orr_r(v68, and_r(v69, lt64s(splat64(a5 as u64), v64))), R([vdupq_n_u32(0); 2])), splat(if v65 { u32::MAX } else { 0 }));
								v77 = v74;
								break 'b11;
							} else {
								v77 = splat(if v65 { u32::MAX } else { 0 });
								break 'b11;
							}
						}
						'b16: {
							v78 = v77;
							v79 = and_r(v51, v78);
							v80 = bic_r(v51, v79);
							v81 = any(&v80);
							if v81 {
								'b17: {
									v83 = ceq_r(v44, splat(4294967295u32 as u32));
									v84 = v83;
									v85 = bic_r(v80, v84);
									v86 = any(&v85);
									if v86 {
										v93 = lt64s(v60, v45);
										v94 = eq64(v60, v45);
										v98 = bsl_r(v85, orr_r(v93, and_r(v94, lt64s(v64, v46))), v83);
										v101 = v98;
										break 'b17;
									} else {
										v101 = v83;
										break 'b17;
									}
								}
								v102 = v101;
								v103 = and_r(v80, v102);
								v104 = bsl_r(v103, v43, v44);
								v105 = bsl_w(v103, v60, v45);
								v106 = bsl_w(v103, v64, v46);
								(v89, v90, v91) = (v104, v105, v106);
								break 'b16;
							} else {
								(v89, v90, v91) = (v44, v45, v46);
								break 'b16;
							}
						}
						if v52 {
							v108 = i38a045319cac6beb(cx, fp.wrapping_add(33792), v51[0], v51[1], v18[0], v18[1], v18[2], v18[3]);
							(v42, v43, v44, v45, v46) = (v51, v108, v89, v90, v91);
							continue 'l4;
						} else {
							v40 = v89;
							break 'b3;
						}
					} else {
						v40 = v44;
						break 'b3;
					}
				} else {
					v40 = v44;
					break 'b3;
				}
			}
		}
	}
	return v40;
}

/// `killed_above`, called.
pub(super) unsafe extern "C" fn i7598da9db2c49ac6(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0: u64, a1_0: uint32x4_t, a1_1: uint32x4_t, a2_0: uint32x4_t, a2_1: uint32x4_t, a2_2: uint32x4_t, a2_3: uint32x4_t, a3_0: uint32x4_t, a3_1: uint32x4_t) -> R<2> {
	let k = R([k_0, k_1]);
	let a1 = R([a1_0, a1_1]);
	let a2 = R([a2_0, a2_1, a2_2, a2_3]);
	let a3 = R([a3_0, a3_1]);
	let mut v2: R<2>;
	let mut v13: R<4>;
	let mut v14: R<2>;
	let mut v16: R<2>;
	let mut v17: R<2>;
	let mut v18: R<2>;
	let mut v19: bool;
	let mut v25: R<2>;
	let mut v26: u32;
	let mut v27: R<2>;
	let mut v28: R<2>;
	let mut v23: R<2>;
	let mut v29: bool;
	let mut v37: R<2>;
	let mut v38: R<2>;
	let mut v39: bool;
	let mut v31: R<2>;
	let mut v32: R<2>;
	let mut v44: u64;
	let mut v45: u64;
	let mut v47: R<4>;
	let mut v49: u64;
	let mut v50: bool;
	let mut v33: R<2>;
	let mut v34: R<2>;
	let mut v53: R<2>;
	let mut v55: R<2>;
	let mut v60: R<2>;
	let mut v57: R<2>;
	let mut v58: R<2>;
	let mut v62: R<2>;
	let mut v63: R<2>;
	let mut v64: R<2>;
	let mut v65: R<2>;
	let mut v66: R<2>;
	let mut v67: bool;
	let mut v69: u32;
	'b4: {
		v2 = k;
		v13 = add64(splat64(a0 as u64), mul64(cat_w(a1, R([vdupq_n_u32(0); 2])), splat64(80u64 as u64)));
		v14 = ib9b5f83e6ab3fab8(cx, fp.wrapping_add(2048), v2[0], v2[1], v13[0], v13[1], v13[2], v13[3], a3[0], a3[1]);
		v16 = ceq_r(v14, R([vdupq_n_u32(0); 2]));
		v17 = and_r(v2, v16);
		v18 = bic_r(v2, v17);
		v19 = any(&v18);
		if v19 {
			(v25, v26, v27, v28) = (v18, 0u32, splat(if true { u32::MAX } else { 0 }), v17);
			'l3: loop {
				'b9: {
					v29 = any(&v25);
					if v29 {
						v37 = clt_r(splat(v26 as u32), a1);
						v38 = and_r(v25, v37);
						v39 = any(&v38);
						if v39 {
							'b12: {
								v44 = a0.wrapping_add((((v26 as u64)).wrapping_mul(80u64)));
								v45 = (fp as u64).wrapping_add(2048);
								core::ptr::copy((v44 as u64) as *const u8, (v45 as u64) as *mut u8, 80);
								v47 = fla((fp as u64).wrapping_add(4608), 80);
								cpy(at((fp as u64).wrapping_add(4608), iota(0), 80), at(0u64.wrapping_add((a0 as u64)), a1, 80), &v38, 80);
								v49 = (fp as u64).wrapping_add(2112);
								v50 = ((((v49 as u64)) as *const u8).read_unaligned() != 0);
								if v50 {
									v53 = { let c0: R<4> = splat64(v45 as u64); i0b4ee5e644c4b56b(cx, fp.wrapping_add(8192), v38[0], v38[1], c0[0], c0[1], c0[2], c0[3], v47[0], v47[1], v47[2], v47[3], a3[0], a3[1]) };
									v55 = and_r(({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vcltq_s32(vreinterpretq_s32_u32(v53.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r])); r += 1; } R(_o) }), splat(1));
									v60 = v55;
									break 'b12;
								} else {
									v57 = ib809a8412455753b(cx, fp.wrapping_add(8192), v38[0], v38[1], v45, a2[0], a2[1], a2[2], a2[3], a3[0], a3[1]);
									v58 = and_r(v57, splat(1));
									v60 = v58;
									break 'b12;
								}
							}
							v62 = cne_r(v60, R([vdupq_n_u32(0); 2]));
							v63 = and_r(v38, v62);
							v64 = bsl_r(v63, splat(if true { u32::MAX } else { 0 }), v27);
							v65 = orr_r(v28, v63);
							v66 = bic_r(v38, v65);
							v67 = any(&v66);
							if v67 {
								v69 = v26.wrapping_add(1u32);
								(v25, v26, v27, v28) = (v66, v69, v64, v65);
								continue 'l3;
							} else {
								(v31, v32) = (v65, v64);
								break 'b9;
							}
						} else {
							(v31, v32) = (v28, v27);
							break 'b9;
						}
					} else {
						(v31, v32) = (v28, v27);
						break 'b9;
					}
				}
				v33 = bic_r(v18, v31);
				v34 = bsl_r(v33, splat(if false { u32::MAX } else { 0 }), v32);
				v23 = v34;
				break 'b4;
			}
		} else {
			v23 = splat(if true { u32::MAX } else { 0 });
			break 'b4;
		}
	}
	return v23;
}

/// `wave_gate_lowest_items_inner`, called.
pub(super) unsafe extern "C" fn i75e23090d6795c90(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a27_0: uint32x4_t, a27_1: uint32x4_t) {
	let k = R([k_0, k_1]);
	let a27 = R([a27_0, a27_1]);
	let a0: u64 = (*cx.argv.add(0) as *const u64).read_unaligned();
	let a1: u64 = (*cx.argv.add(1) as *const u64).read_unaligned();
	let a2: u64 = (*cx.argv.add(2) as *const u64).read_unaligned();
	let a3: u64 = (*cx.argv.add(3) as u64);
	let a4: u64 = (*cx.argv.add(4) as *const u64).read_unaligned();
	let a5: u64 = (*cx.argv.add(5) as *const u64).read_unaligned();
	let a6: u64 = (*cx.argv.add(6) as *const u64).read_unaligned();
	let a7: u64 = (*cx.argv.add(7) as *const u64).read_unaligned();
	let a8: u64 = (*cx.argv.add(8) as *const u64).read_unaligned();
	let a9: u64 = (*cx.argv.add(9) as *const u64).read_unaligned();
	let a10: u64 = (*cx.argv.add(10) as *const u64).read_unaligned();
	let a11: u64 = (*cx.argv.add(11) as *const u64).read_unaligned();
	let a12: u64 = (*cx.argv.add(12) as *const u64).read_unaligned();
	let a13: u64 = (*cx.argv.add(13) as *const u64).read_unaligned();
	let a14: u64 = (*cx.argv.add(14) as *const u64).read_unaligned();
	let a15: u64 = (*cx.argv.add(15) as *const u64).read_unaligned();
	let a16: u64 = (*cx.argv.add(16) as *const u64).read_unaligned();
	let a17: u64 = (*cx.argv.add(17) as *const u64).read_unaligned();
	let a18: u64 = (*cx.argv.add(18) as *const u64).read_unaligned();
	let a19: u64 = (*cx.argv.add(19) as *const u64).read_unaligned();
	let a20: u64 = (*cx.argv.add(20) as *const u64).read_unaligned();
	let a21: u64 = (*cx.argv.add(21) as *const u64).read_unaligned();
	let a22: u64 = (*cx.argv.add(22) as *const u64).read_unaligned();
	let a23: u64 = (*cx.argv.add(23) as *const u64).read_unaligned();
	let a24: u64 = (*cx.argv.add(24) as *const u64).read_unaligned();
	let a25: u64 = (*cx.argv.add(25) as *const u64).read_unaligned();
	let a26: u64 = (*cx.argv.add(26) as *const u64).read_unaligned();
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
	v51 = (fp as u64).wrapping_add(7680);
	v52 = (fp as u64).wrapping_add(13312);
	id61a63ee2e419770(cx, fp.wrapping_add(20480), v6[0], v6[1]);
	v54 = (fp as u64).wrapping_add(37376);
	core::ptr::copy((v54 as u64) as *const u8, (v52 as u64) as *mut u8, 176);
	core::ptr::copy((v52 as u64) as *const u8, (v51 as u64) as *mut u8, 176);
	v58 = cne_r(a27, splat(0u32 as u32));
	v59 = and_r(v6, v58);
	v60 = bic_r(v6, v59);
	v61 = any(&v60);
	if v61 {
		'b7: {
			if ((v44 == 0u32)) {
				v66 = (fp as u64).wrapping_add(20480);
				core::ptr::copy((v51 as u64) as *const u8, (v66 as u64) as *mut u8, 176);
				v68 = i8dffbca689ed8e5f(cx, fp.wrapping_add(27136), v60[0], v60[1], v66);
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
								v142 = i34c938322152b903(cx, fp.wrapping_add(20480), v111[0], v111[1], v51, v138, a2.wrapping_add(((v81.wrapping_mul(v50) as u64))), v88, v89);
								v145 = v142;
								break 'b25;
							} else {
								v145 = v43;
								break 'b25;
							}
						}
						v147 = (words2(bsl_r(v133, splat(0u32 as u32), splat(v145 as u32)))[first(&v60) & 7] as u32);
						ib3e0811abc375680(cx, fp.wrapping_add(20480), v60[0], v60[1], v88, v147);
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
		i8c11cfb370a22b5b(cx, fp.wrapping_add(20480), v60[0], v60[1]);
		return ;
	} else {
		return ;
	}
}

