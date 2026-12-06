//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, improper_ctypes_definitions, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use rerail_ukl_lanes::x86::avx512::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::x86::avx512_w16::*;
use super::shared::*;

/// `ch_lower`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i59b7dc2e695e1dc6(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: u64, a2: R<1>, a3: u32, a4: R<1>, a5: u64, a6: u32, a7: bool) -> R<1> {
	let mut v24: R<1>;
	let mut v34: R<1>;
	let mut v36: u32;
	let mut v38: i64;
	let mut v58: u32;
	let mut v60: u32;
	let mut v61: R<1>;
	let mut v63: R<1>;
	let mut v64: R<1>;
	let mut v65: R<1>;
	let mut v66: bool;
	let mut v68: R<1>;
	let mut v69: R<2>;
	let mut v71: R<2>;
	let mut v73: R<2>;
	let mut v74: R<1>;
	let mut v77: R<2>;
	let mut v78: R<1>;
	let mut v81: R<2>;
	let mut v82: R<1>;
	let mut v84: u32;
	let mut v85: i64;
	let mut v87: u32;
	let mut v88: i64;
	let mut v90: u32;
	let mut v91: i64;
	let mut v92: R<2>;
	let mut v1507: u64;
	let mut v93: R<1>;
	let mut v99: R<1>;
	let mut v100: R<2>;
	let mut v101: R<2>;
	let mut v102: R<1>;
	let mut v103: R<1>;
	let mut v104: R<1>;
	let mut v105: R<1>;
	let mut v106: R<1>;
	let mut v97: R<1>;
	let mut v107: bool;
	let mut v184: R<1>;
	let mut v186: R<1>;
	let mut v187: R<1>;
	let mut v188: bool;
	let mut v109: R<1>;
	let mut v110: R<1>;
	let mut v111: R<1>;
	let mut v112: R<1>;
	let mut v191: R<1>;
	let mut v192: R<1>;
	let mut v193: R<2>;
	let mut v195: R<2>;
	let mut v197: R<2>;
	let mut v198: R<2>;
	let mut v199: R<1>;
	let mut v200: R<1>;
	let mut v203: R<2>;
	let mut v204: R<2>;
	let mut v205: R<1>;
	let mut v206: R<1>;
	let mut v207: R<1>;
	let mut v210: R<2>;
	let mut v211: R<1>;
	let mut v213: R<1>;
	let mut v214: R<1>;
	let mut v216: R<1>;
	let mut v217: bool;
	let mut v113: R<1>;
	let mut v116: R<1>;
	let mut v117: i64;
	let mut v118: R<1>;
	let mut v119: R<1>;
	let mut v121: R<2>;
	let mut v124: R<1>;
	let mut v126: R<2>;
	let mut v129: R<1>;
	let mut v131: R<2>;
	let mut v132: R<1>;
	let mut v134: R<1>;
	let mut v136: R<2>;
	let mut v137: R<1>;
	let mut v139: R<1>;
	let mut v143: R<1>;
	let mut v145: R<2>;
	let mut v146: R<1>;
	let mut v147: R<1>;
	let mut v148: R<1>;
	let mut v149: R<1>;
	let mut v153: R<1>;
	let mut v155: R<2>;
	let mut v156: R<1>;
	let mut v160: R<1>;
	let mut v162: R<2>;
	let mut v164: R<1>;
	let mut v168: R<1>;
	let mut v172: R<1>;
	let mut v176: R<1>;
	let mut v181: R<1>;
	let mut v182: bool;
	let mut v221: R<1>;
	let mut v224: R<1>;
	let mut v239: R<1>;
	let mut v243: R<1>;
	let mut v247: R<1>;
	let mut v251: R<1>;
	let mut v255: R<1>;
	let mut v259: R<1>;
	let mut v263: R<1>;
	let mut v276: R<1>;
	let mut v277: u32;
	let mut v278: R<1>;
	let mut v279: R<1>;
	let mut v280: R<1>;
	let mut v269: R<1>;
	let mut v270: R<1>;
	let mut v271: R<1>;
	let mut v272: R<1>;
	let mut v225: R<1>;
	let mut v226: R<1>;
	let mut v227: R<1>;
	let mut v228: R<1>;
	let mut v229: R<1>;
	let mut v231: R<1>;
	let mut v232: R<1>;
	let mut v233: bool;
	let mut v281: bool;
	let mut v273: R<1>;
	let mut v274: bool;
	let mut v235: R<1>;
	let mut v290: R<1>;
	let mut v291: R<1>;
	let mut v292: bool;
	let mut v283: R<1>;
	let mut v284: R<1>;
	let mut v285: R<1>;
	let mut v419: R<1>;
	let mut v420: u32;
	let mut v421: R<2>;
	let mut v422: R<1>;
	let mut v423: R<1>;
	let mut v424: R<1>;
	let mut v425: R<1>;
	let mut v426: R<1>;
	let mut v427: R<1>;
	let mut v296: R<1>;
	let mut v298: R<1>;
	let mut v299: R<1>;
	let mut v300: R<1>;
	let mut v301: R<1>;
	let mut v302: R<1>;
	let mut v303: bool;
	let mut v286: R<1>;
	let mut v287: bool;
	let mut v428: bool;
	let mut v306: R<2>;
	let mut v307: R<2>;
	let mut v308: R<1>;
	let mut v310: u32;
	let mut v311: u32;
	let mut v312: R<1>;
	let mut v314: R<2>;
	let mut v317: R<1>;
	let mut v318: R<1>;
	let mut v319: R<1>;
	let mut v320: bool;
	let mut v323: R<1>;
	let mut v324: R<1>;
	let mut v325: R<1>;
	let mut v405: R<1>;
	let mut v412: R<1>;
	let mut v414: R<1>;
	let mut v437: R<1>;
	let mut v438: R<1>;
	let mut v439: bool;
	let mut v430: R<1>;
	let mut v431: R<1>;
	let mut v432: R<1>;
	let mut v329: R<2>;
	let mut v330: R<1>;
	let mut v332: R<1>;
	let mut v333: R<1>;
	let mut v334: R<1>;
	let mut v335: R<1>;
	let mut v338: R<1>;
	let mut v341: R<1>;
	let mut v342: R<1>;
	let mut v343: bool;
	let mut v346: R<1>;
	let mut v347: R<1>;
	let mut v326: R<1>;
	let mut v327: bool;
	let mut v442: bool;
	let mut v433: R<1>;
	let mut v434: bool;
	let mut v364: R<1>;
	let mut v349: R<1>;
	let mut v350: R<1>;
	let mut v351: R<1>;
	let mut v352: R<1>;
	let mut v353: R<1>;
	let mut v355: R<1>;
	let mut v356: R<1>;
	let mut v357: R<1>;
	let mut v358: R<1>;
	let mut v359: R<1>;
	let mut v360: bool;
	let mut v402: u32;
	let mut v446: R<1>;
	let mut v449: R<1>;
	let mut v1269: R<1>;
	let mut v1270: bool;
	let mut v367: R<1>;
	let mut v370: R<1>;
	let mut v371: R<1>;
	let mut v374: R<1>;
	let mut v377: u32;
	let mut v378: R<1>;
	let mut v383: u32;
	let mut v384: R<1>;
	let mut v386: R<2>;
	let mut v387: R<2>;
	let mut v391: u32;
	let mut v392: R<1>;
	let mut v394: R<2>;
	let mut v395: R<2>;
	let mut v450: R<1>;
	let mut v451: R<1>;
	let mut v452: R<1>;
	let mut v453: R<1>;
	let mut v454: bool;
	let mut v1274: R<1>;
	let mut v1280: R<1>;
	let mut v1286: R<1>;
	let mut v1292: R<1>;
	let mut v1298: R<1>;
	let mut v1304: R<1>;
	let mut v1310: R<1>;
	let mut v1316: R<1>;
	let mut v1320: R<1>;
	let mut v1322: R<1>;
	let mut v1323: R<1>;
	let mut v1326: R<1>;
	let mut v1327: R<1>;
	let mut v456: bool;
	let mut v459: R<1>;
	let mut v1328: R<1>;
	let mut v1329: bool;
	let mut v496: R<1>;
	let mut v494: R<1>;
	let mut v463: R<2>;
	let mut v464: R<1>;
	let mut v465: R<2>;
	let mut v466: R<1>;
	let mut v467: R<2>;
	let mut v469: R<2>;
	let mut v471: R<2>;
	let mut v473: R<1>;
	let mut v476: R<2>;
	let mut v477: R<1>;
	let mut v480: R<2>;
	let mut v481: R<1>;
	let mut v484: R<2>;
	let mut v485: R<2>;
	let mut v486: R<1>;
	let mut v488: R<1>;
	let mut v489: R<1>;
	let mut v490: bool;
	let mut v1332: R<1>;
	let mut v1338: R<1>;
	let mut v1344: R<1>;
	let mut v1350: R<1>;
	let mut v1356: R<1>;
	let mut v1362: R<1>;
	let mut v1368: R<1>;
	let mut v1374: R<1>;
	let mut v1375: u32;
	let mut v1376: R<1>;
	let mut v1377: R<1>;
	let mut v1378: R<1>;
	let mut v497: R<1>;
	let mut v499: R<1>;
	let mut v500: u32;
	let mut v501: R<1>;
	let mut v653: R<2>;
	let mut v1508: u64;
	let mut v655: R<1>;
	let mut v657: R<1>;
	let mut v658: R<1>;
	let mut v659: R<1>;
	let mut v660: R<1>;
	let mut v661: R<1>;
	let mut v662: R<1>;
	let mut v663: R<1>;
	let mut v666: R<1>;
	let mut v667: R<1>;
	let mut v668: R<1>;
	let mut v669: R<1>;
	let mut v1379: bool;
	let mut v502: bool;
	let mut v670: R<1>;
	let mut v671: R<1>;
	let mut v672: bool;
	let mut v1388: R<1>;
	let mut v1389: R<1>;
	let mut v1390: bool;
	let mut v1381: R<1>;
	let mut v1382: R<1>;
	let mut v1383: R<1>;
	let mut v508: R<1>;
	let mut v512: R<1>;
	let mut v513: R<1>;
	let mut v514: bool;
	let mut v504: R<1>;
	let mut v676: R<1>;
	let mut v677: R<1>;
	let mut v678: R<1>;
	let mut v679: R<1>;
	let mut v680: R<1>;
	let mut v681: R<1>;
	let mut v1394: R<1>;
	let mut v1396: R<1>;
	let mut v1397: R<1>;
	let mut v1398: R<1>;
	let mut v1399: R<1>;
	let mut v1400: R<1>;
	let mut v1401: bool;
	let mut v1384: R<1>;
	let mut v1385: bool;
	let mut v517: u64;
	let mut v520: R<1>;
	let mut v521: R<1>;
	let mut v522: R<1>;
	let mut v523: bool;
	let mut v505: R<1>;
	let mut v506: R<1>;
	let mut v541: R<1>;
	let mut v542: u32;
	let mut v543: R<1>;
	let mut v686: R<1>;
	let mut v689: R<1>;
	let mut v682: R<1>;
	let mut v683: bool;
	let mut v1404: R<2>;
	let mut v1405: R<2>;
	let mut v1406: R<1>;
	let mut v1407: R<1>;
	let mut v1409: R<1>;
	let mut v1411: R<1>;
	let mut v1412: R<1>;
	let mut v1413: R<1>;
	let mut v1414: bool;
	let mut v1417: R<1>;
	let mut v1418: R<1>;
	let mut v1419: R<1>;
	let mut v1498: R<1>;
	let mut v1502: R<1>;
	let mut v1504: R<1>;
	let mut v526: R<1>;
	let mut v527: R<1>;
	let mut v528: R<1>;
	let mut v531: R<1>;
	let mut v544: bool;
	let mut v690: R<1>;
	let mut v691: R<1>;
	let mut v693: R<1>;
	let mut v694: R<1>;
	let mut v695: R<1>;
	let mut v696: R<1>;
	let mut v698: R<1>;
	let mut v699: R<1>;
	let mut v702: R<1>;
	let mut v704: R<1>;
	let mut v705: u32;
	let mut v706: R<1>;
	let mut v707: R<1>;
	let mut v708: R<1>;
	let mut v709: R<1>;
	let mut v710: R<1>;
	let mut v1266: u32;
	let mut v1423: R<2>;
	let mut v1424: R<1>;
	let mut v1426: R<1>;
	let mut v1427: R<1>;
	let mut v1428: R<1>;
	let mut v1429: R<1>;
	let mut v1430: R<1>;
	let mut v1431: R<1>;
	let mut v1434: R<1>;
	let mut v1437: R<1>;
	let mut v1438: R<1>;
	let mut v1441: R<1>;
	let mut v1442: R<1>;
	let mut v1443: R<1>;
	let mut v1444: R<1>;
	let mut v1420: R<1>;
	let mut v1421: bool;
	let mut v532: R<1>;
	let mut v533: R<1>;
	let mut v534: R<1>;
	let mut v535: R<1>;
	let mut v536: bool;
	let mut v555: R<1>;
	let mut v558: R<1>;
	let mut v559: R<1>;
	let mut v560: bool;
	let mut v546: R<1>;
	let mut v711: bool;
	let mut v1446: R<1>;
	let mut v1447: R<1>;
	let mut v1448: R<1>;
	let mut v1449: R<1>;
	let mut v1450: R<1>;
	let mut v1452: R<1>;
	let mut v1453: R<1>;
	let mut v1454: R<1>;
	let mut v1455: R<1>;
	let mut v1456: R<1>;
	let mut v1457: bool;
	let mut v1493: u32;
	let mut v538: u32;
	let mut v563: u64;
	let mut v567: R<1>;
	let mut v568: R<1>;
	let mut v569: R<1>;
	let mut v570: R<1>;
	let mut v571: bool;
	let mut v548: R<1>;
	let mut v551: R<1>;
	let mut v552: R<1>;
	let mut v553: bool;
	let mut v722: R<1>;
	let mut v723: R<1>;
	let mut v724: bool;
	let mut v713: R<1>;
	let mut v714: R<1>;
	let mut v715: R<1>;
	let mut v716: R<1>;
	let mut v717: R<1>;
	let mut v1461: R<1>;
	let mut v1463: R<1>;
	let mut v1469: R<1>;
	let mut v1475: R<1>;
	let mut v1477: R<2>;
	let mut v1478: R<2>;
	let mut v1483: R<1>;
	let mut v1485: R<2>;
	let mut v1486: R<2>;
	let mut v574: u32;
	let mut v577: R<1>;
	let mut v578: R<1>;
	let mut v581: R<2>;
	let mut v582: R<1>;
	let mut v584: R<1>;
	let mut v587: R<1>;
	let mut v588: R<1>;
	let mut v589: bool;
	let mut v727: R<2>;
	let mut v729: R<1>;
	let mut v731: R<1>;
	let mut v732: R<1>;
	let mut v733: R<1>;
	let mut v734: R<1>;
	let mut v735: R<1>;
	let mut v736: bool;
	let mut v718: R<1>;
	let mut v719: bool;
	let mut v592: R<1>;
	let mut v595: R<1>;
	let mut v596: u32;
	let mut v597: R<1>;
	let mut v739: R<2>;
	let mut v740: R<2>;
	let mut v741: R<1>;
	let mut v743: R<1>;
	let mut v744: R<1>;
	let mut v745: R<1>;
	let mut v746: R<1>;
	let mut v747: R<1>;
	let mut v748: bool;
	let mut v751: R<1>;
	let mut v752: R<1>;
	let mut v753: R<1>;
	let mut v754: R<1>;
	let mut v782: R<1>;
	let mut v783: R<1>;
	let mut v784: bool;
	let mut v598: bool;
	let mut v758: R<1>;
	let mut v759: R<1>;
	let mut v760: R<1>;
	let mut v761: bool;
	let mut v755: R<1>;
	let mut v756: bool;
	let mut v787: R<1>;
	let mut v788: R<1>;
	let mut v791: R<1>;
	let mut v600: bool;
	let mut v764: R<2>;
	let mut v765: R<1>;
	let mut v767: R<1>;
	let mut v770: R<1>;
	let mut v779: u32;
	let mut v792: R<1>;
	let mut v793: bool;
	let mut v604: R<1>;
	let mut v607: R<1>;
	let mut v771: R<1>;
	let mut v772: R<1>;
	let mut v773: R<1>;
	let mut v775: R<1>;
	let mut v776: R<1>;
	let mut v777: R<1>;
	let mut v802: R<1>;
	let mut v803: u32;
	let mut v804: R<1>;
	let mut v797: R<1>;
	let mut v798: R<1>;
	let mut v799: R<1>;
	let mut v800: R<1>;
	let mut v608: R<1>;
	let mut v609: R<1>;
	let mut v610: bool;
	let mut v805: bool;
	let mut v615: u8;
	let mut v616: u32;
	let mut v617: R<1>;
	let mut v618: R<1>;
	let mut v619: R<1>;
	let mut v620: R<1>;
	let mut v621: bool;
	let mut v826: bool;
	let mut v807: R<1>;
	let mut v865: R<1>;
	let mut v866: R<1>;
	let mut v867: R<1>;
	let mut v870: R<1>;
	let mut v871: R<1>;
	let mut v872: R<1>;
	let mut v873: R<1>;
	let mut v874: R<1>;
	let mut v875: R<1>;
	let mut v876: R<1>;
	let mut v878: R<1>;
	let mut v880: R<1>;
	let mut v881: R<1>;
	let mut v883: R<1>;
	let mut v884: R<1>;
	let mut v885: bool;
	let mut v888: R<1>;
	let mut v889: R<1>;
	let mut v890: R<1>;
	let mut v891: R<1>;
	let mut v892: R<1>;
	let mut v624: R<1>;
	let mut v625: R<1>;
	let mut v628: R<2>;
	let mut v631: R<2>;
	let mut v830: R<1>;
	let mut v833: R<1>;
	let mut v808: R<1>;
	let mut v810: R<1>;
	let mut v811: R<1>;
	let mut v812: R<1>;
	let mut v813: R<1>;
	let mut v814: R<1>;
	let mut v815: R<1>;
	let mut v817: R<1>;
	let mut v818: R<1>;
	let mut v819: R<1>;
	let mut v820: R<1>;
	let mut v821: R<1>;
	let mut v822: R<1>;
	let mut v823: R<1>;
	let mut v824: R<1>;
	let mut v897: R<1>;
	let mut v900: R<1>;
	let mut v901: R<1>;
	let mut v902: R<1>;
	let mut v903: bool;
	let mut v893: R<1>;
	let mut v894: R<1>;
	let mut v895: bool;
	let mut v632: R<2>;
	let mut v633: u64;
	let mut v637: R<1>;
	let mut v639: R<1>;
	let mut v641: R<1>;
	let mut v644: R<1>;
	let mut v645: R<1>;
	let mut v646: R<1>;
	let mut v647: R<1>;
	let mut v648: bool;
	let mut v834: R<1>;
	let mut v835: R<1>;
	let mut v836: bool;
	let mut v906: R<1>;
	let mut v907: R<1>;
	let mut v908: bool;
	let mut v911: R<1>;
	let mut v941: R<1>;
	let mut v944: R<1>;
	let mut v945: R<1>;
	let mut v946: bool;
	let mut v650: u32;
	let mut v842: u64;
	let mut v843: u32;
	let mut v845: bool;
	let mut v925: R<1>;
	let mut v926: R<1>;
	let mut v927: R<1>;
	let mut v928: bool;
	let mut v931: R<1>;
	let mut v914: R<1>;
	let mut v915: R<1>;
	let mut v916: R<1>;
	let mut v917: R<1>;
	let mut v920: R<1>;
	let mut v921: R<1>;
	let mut v923: R<1>;
	let mut v950: R<1>;
	let mut v951: R<1>;
	let mut v952: bool;
	let mut v955: R<1>;
	let mut v956: R<1>;
	let mut v848: u32;
	let mut v851: R<1>;
	let mut v854: R<1>;
	let mut v934: R<1>;
	let mut v935: R<1>;
	let mut v938: R<1>;
	let mut v932: R<1>;
	let mut v1008: R<1>;
	let mut v1009: R<1>;
	let mut v1011: R<1>;
	let mut v1012: R<1>;
	let mut v1014: R<1>;
	let mut v1015: R<1>;
	let mut v1019: R<1>;
	let mut v1022: R<1>;
	let mut v958: R<1>;
	let mut v964: R<1>;
	let mut v966: R<2>;
	let mut v971: R<1>;
	let mut v977: R<1>;
	let mut v979: R<2>;
	let mut v981: R<1>;
	let mut v987: R<1>;
	let mut v989: R<2>;
	let mut v990: R<2>;
	let mut v995: R<1>;
	let mut v997: R<2>;
	let mut v1002: R<1>;
	let mut v1121: R<1>;
	let mut v1122: u32;
	let mut v1123: R<1>;
	let mut v855: R<1>;
	let mut v856: R<1>;
	let mut v857: R<1>;
	let mut v858: R<1>;
	let mut v859: bool;
	let mut v939: R<1>;
	let mut v1024: R<1>;
	let mut v1025: R<1>;
	let mut v1026: bool;
	let mut v1124: bool;
	let mut v861: u32;
	let mut v1028: R<2>;
	let mut v1030: R<1>;
	let mut v1031: R<1>;
	let mut v1032: R<1>;
	let mut v1033: R<1>;
	let mut v1034: bool;
	let mut v1037: R<1>;
	let mut v1143: R<1>;
	let mut v1144: R<1>;
	let mut v1145: bool;
	let mut v1126: R<1>;
	let mut v1044: R<2>;
	let mut v1045: R<2>;
	let mut v1046: R<1>;
	let mut v1048: R<1>;
	let mut v1051: R<1>;
	let mut v1039: R<1>;
	let mut v1040: R<1>;
	let mut v1041: R<1>;
	let mut v1042: bool;
	let mut v1148: R<2>;
	let mut v1150: R<1>;
	let mut v1151: R<2>;
	let mut v1152: R<2>;
	let mut v1153: R<1>;
	let mut v1154: R<1>;
	let mut v1156: R<1>;
	let mut v1158: R<1>;
	let mut v1160: R<2>;
	let mut v1163: R<1>;
	let mut v1164: R<1>;
	let mut v1165: bool;
	let mut v1129: R<1>;
	let mut v1136: R<1>;
	let mut v1138: R<1>;
	let mut v1139: R<1>;
	let mut v1140: R<1>;
	let mut v1052: R<1>;
	let mut v1053: R<1>;
	let mut v1054: bool;
	let mut v1103: R<1>;
	let mut v1106: R<1>;
	let mut v1168: R<2>;
	let mut v1169: R<1>;
	let mut v1170: R<1>;
	let mut v1173: R<1>;
	let mut v1174: R<1>;
	let mut v1175: R<1>;
	let mut v1176: R<1>;
	let mut v1179: R<1>;
	let mut v1181: R<2>;
	let mut v1182: R<1>;
	let mut v1183: R<1>;
	let mut v1184: bool;
	let mut v1187: R<1>;
	let mut v1188: R<1>;
	let mut v1056: R<2>;
	let mut v1057: R<2>;
	let mut v1058: R<1>;
	let mut v1060: R<1>;
	let mut v1061: R<1>;
	let mut v1062: bool;
	let mut v1111: R<1>;
	let mut v1112: R<1>;
	let mut v1113: R<1>;
	let mut v1114: R<1>;
	let mut v1115: R<1>;
	let mut v1116: R<1>;
	let mut v1117: R<1>;
	let mut v1227: R<1>;
	let mut v1228: R<1>;
	let mut v1229: R<1>;
	let mut v1230: R<1>;
	let mut v1231: R<1>;
	let mut v1232: R<1>;
	let mut v1233: bool;
	let mut v1189: R<1>;
	let mut v1191: R<1>;
	let mut v1194: R<1>;
	let mut v1195: R<1>;
	let mut v1198: R<1>;
	let mut v1202: R<1>;
	let mut v1208: R<1>;
	let mut v1210: R<2>;
	let mut v1211: R<2>;
	let mut v1216: R<1>;
	let mut v1218: R<2>;
	let mut v1219: R<2>;
	let mut v1224: R<1>;
	let mut v1225: bool;
	let mut v1067: R<1>;
	let mut v1070: R<1>;
	let mut v1072: R<1>;
	let mut v1073: R<1>;
	let mut v1074: R<1>;
	let mut v1075: R<1>;
	let mut v1076: bool;
	let mut v1237: R<1>;
	let mut v1240: R<1>;
	let mut v1241: R<1>;
	let mut v1242: R<1>;
	let mut v1243: bool;
	let mut v1263: u32;
	let mut v1080: R<1>;
	let mut v1082: R<1>;
	let mut v1083: R<1>;
	let mut v1085: R<1>;
	let mut v1086: R<1>;
	let mut v1088: R<1>;
	let mut v1089: R<1>;
	let mut v1094: R<1>;
	let mut v1097: R<1>;
	let mut v1246: R<1>;
	let mut v1249: R<1>;
	let mut v1098: R<1>;
	let mut v1099: R<1>;
	let mut v1100: R<1>;
	let mut v1250: bool;
	let mut v1253: R<1>;
	let mut v1254: R<1>;
	let mut v1257: R<1>;
	let mut v1260: R<1>;
	'b4: {
		v24 = k;
		v34 = R([vdupq_n_u32(0); 1]);
		v36 = 0u32;
		v38 = 0i64;
		v58 = (((a0.wrapping_add(176u64) as u64)) as *const u32).read_unaligned();
		v60 = (((a0.wrapping_add(180u64) as u64)) as *const u32).read_unaligned();
		v61 = ief6a0ed9793a26c0(cx, fp.wrapping_add(20480), v24, splat64(a0 as u64), a2);
		v63 = ceq_r(v61, splat(4294967295u32 as u32));
		v64 = and_r(v24, v63);
		v65 = bic_r(v24, v64);
		v66 = any(&v65);
		if v66 {
			v68 = icea7c09be5b448da(cx, fp.wrapping_add(30208), v65, a0, splat(v58 as u32), a2);
			v69 = fla((fp as u64).wrapping_add(26880), 80);
			ib040caa8e18e59c3(cx, fp.wrapping_add(30208), v65, a0, v68);
			v71 = fla((fp as u64).wrapping_add(38912), 80);
			cpyb((fp as u64).wrapping_add(26880), (fp as u64).wrapping_add(38912), &v65, 80);
			v73 = idd4436d06fd0f857(cx, fp.wrapping_add(30208), v65, v69, a2, splat(0u32 as u32));
			v74 = icea7c09be5b448da(cx, fp.wrapping_add(30208), v65, a0, splat(v58 as u32), a2);
			ib040caa8e18e59c3(cx, fp.wrapping_add(30208), v65, a0, v74);
			cpyb((fp as u64).wrapping_add(26880), (fp as u64).wrapping_add(38912), &v65, 80);
			v77 = idd4436d06fd0f857(cx, fp.wrapping_add(30208), v65, v69, a2, splat(1u32 as u32));
			v78 = icea7c09be5b448da(cx, fp.wrapping_add(30208), v65, a0, splat(v58 as u32), a2);
			ib040caa8e18e59c3(cx, fp.wrapping_add(30208), v65, a0, v78);
			cpyb((fp as u64).wrapping_add(26880), (fp as u64).wrapping_add(38912), &v65, 80);
			v81 = idd4436d06fd0f857(cx, fp.wrapping_add(30208), v65, v69, a2, splat(2u32 as u32));
			v82 = id038a1c77a737f16(cx, fp.wrapping_add(20480), v65, a0, a1, v73, v77);
			v84 = (((a1.wrapping_add(436u64) as u64)) as *const u32).read_unaligned();
			v85 = (v84 as i64);
			v87 = (((a1.wrapping_add(432u64) as u64)) as *const u32).read_unaligned();
			v88 = (v87 as i64);
			v90 = (((a1.wrapping_add(440u64) as u64)) as *const u32).read_unaligned();
			v91 = (v90 as i64);
			v92 = fla((fp as u64).wrapping_add(12288), 4);
			v1507 = (fp as u64).wrapping_add(12288);
			v93 = i74ee789c029da8ef(cx, fp.wrapping_add(20480), v65, a0, v73, v77, true, (0i64 as i64), (0i64 as i64));
			{ let v = v93; { let o: R<1> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(12288)).wrapping_add(0) as *const u32).add(16 * r)))); let w: R<1> = bsl_r(v65, v, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(12288)).wrapping_add(0) as *mut u32).add(16 * r), w.0[r]); } } }
			(v99, v100, v101, v102, v103, v104, v105, v106) = (v65, splat64((0i64 as i64) as u64), splat64((0i64 as i64) as u64), splat(if true { u32::MAX } else { 0 }), splat(0u32 as u32), splat(4294967295u32 as u32), splat(0u32 as u32), splat(4294967295u32 as u32));
			'l3: loop {
				'b9: {
					v107 = any(&v99);
					if v107 {
						v184 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((fp as u64).wrapping_add(12288)).wrapping_add(0) as *const u32).add(16 * r))));
						v186 = cne_r(v184, splat(4294967295u32 as u32));
						v187 = and_r(v99, v186);
						v188 = any(&v187);
						if v188 {
							'b14: {
								v191 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((fp as u64).wrapping_add(12288)).wrapping_add(0) as *const u32).add(16 * r))));
								v192 = icea7c09be5b448da(cx, fp.wrapping_add(37888), v187, a0, splat(v60 as u32), v191);
								v193 = fla((fp as u64).wrapping_add(34560), 80);
								ib040caa8e18e59c3(cx, fp.wrapping_add(37888), v187, a0, v192);
								v195 = fla((fp as u64).wrapping_add(46592), 80);
								cpyb((fp as u64).wrapping_add(34560), (fp as u64).wrapping_add(46592), &v187, 80);
								v197 = idd4436d06fd0f857(cx, fp.wrapping_add(37888), v187, v193, v191, splat(2u32 as u32));
								v198 = bsl_w(v187, v197, v100);
								v199 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((fp as u64).wrapping_add(12288)).wrapping_add(0) as *const u32).add(16 * r))));
								v200 = icea7c09be5b448da(cx, fp.wrapping_add(37888), v187, a0, splat(v60 as u32), v199);
								ib040caa8e18e59c3(cx, fp.wrapping_add(37888), v187, a0, v200);
								cpyb((fp as u64).wrapping_add(34560), (fp as u64).wrapping_add(46592), &v187, 80);
								v203 = idd4436d06fd0f857(cx, fp.wrapping_add(37888), v187, v193, v199, splat(3u32 as u32));
								v204 = bsl_w(v187, v203, v101);
								v205 = bsl_r(v187, splat(if false { u32::MAX } else { 0 }), v102);
								v206 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((fp as u64).wrapping_add(12288)).wrapping_add(0) as *const u32).add(16 * r))));
								v207 = icea7c09be5b448da(cx, fp.wrapping_add(30208), v187, a0, splat(v60 as u32), v206);
								ib040caa8e18e59c3(cx, fp.wrapping_add(30208), v187, a0, v207);
								cpyb((fp as u64).wrapping_add(26880), (fp as u64).wrapping_add(38912), &v187, 80);
								v210 = idd4436d06fd0f857(cx, fp.wrapping_add(30208), v187, v69, v206, splat(4u32 as u32));
								v211 = id22391e8c74a7e81(cx, fp.wrapping_add(20480), v187, a1, v210);
								v213 = ceq_r(v211, R([vdupq_n_u32(0); 1]));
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
							v227 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((fp as u64).wrapping_add(12288)).wrapping_add(0) as *const u32).add(16 * r))));
							v228 = bsl_r(v226, v227, v104);
							v229 = bsl_r(v226, v105, v106);
							v231 = bsl_r(v187, add_r(v105, splat(1u32 as u32)), v105);
							v232 = bic_r(v187, v64);
							v233 = any(&v232);
							if v233 {
								v235 = ifcc6f8fa3ef80c4c(cx, fp.wrapping_add(20480), v232, a0, v73, v77, v205, v198, v204);
								{ let v = v235; { let o: R<1> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(12288)).wrapping_add(0) as *const u32).add(16 * r)))); let w: R<1> = bsl_r(v232, v, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(12288)).wrapping_add(0) as *mut u32).add(16 * r), w.0[r]); } } }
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
					v113 = ceq_r(v82, R([vdupq_n_u32(0); 1]));
					v116 = and_r(v113, ceq_r(splat(a3 as u32), add_r(v109, splat(1u32 as u32))));
					v117 = ((-1i64 as i32) as i64);
					v118 = i36e8b36d9dc0c89d(cx, fp.wrapping_add(20480), v65, a0, v73, v77, v117, v117);
					v119 = add_r(a4, splat(0u32 as u32));
					v121 = add64(splat64(a1 as u64), cat_w(v119, R([vdupq_n_u32(0); 1])));
					stg_u32_o((0u64.wrapping_add((a1 as u64))) as *mut u8, v119, 1, v65, (lo::<1, 2>(v73)));
					v124 = add_r(a4, splat(4u32 as u32));
					v126 = add64(splat64(a1 as u64), cat_w(v124, R([vdupq_n_u32(0); 1])));
					stg_u32_o((0u64.wrapping_add((a1 as u64))) as *mut u8, v124, 1, v65, (lo::<1, 2>(v77)));
					v129 = add_r(a4, splat(8u32 as u32));
					v131 = add64(splat64(a1 as u64), cat_w(v129, R([vdupq_n_u32(0); 1])));
					v132 = lo::<1, 2>(v81);
					stg_u32_o((0u64.wrapping_add((a1 as u64))) as *mut u8, v129, 1, v65, v132);
					v134 = add_r(a4, splat(12u32 as u32));
					v136 = add64(splat64(a1 as u64), cat_w(v134, R([vdupq_n_u32(0); 1])));
					v137 = i9fa77d7b48e5c75f(cx, fp.wrapping_add(20480), v65, a0, v73);
					stg_u32_o((0u64.wrapping_add((a1 as u64))) as *mut u8, v134, 1, v65, v137);
					v139 = add_r(a4, splat(16u32 as u32));
					stg_u32_o((0u64.wrapping_add((a1 as u64))) as *mut u8, v139, 1, v65, v110);
					v143 = add_r(a4, splat(20u32 as u32));
					v145 = add64(splat64(a1 as u64), cat_w(v143, R([vdupq_n_u32(0); 1])));
					v146 = v82;
					v147 = bic_r(v65, v146);
					v148 = v116;
					v149 = bic_r(v147, v148);
					stg_u32_o((0u64.wrapping_add((a1 as u64))) as *mut u8, v143, 1, v65, bsl_r(v147, bsl_r(v149, splat(1u32 as u32), splat(2u32 as u32)), splat(0u32 as u32)));
					v153 = add_r(a4, splat(24u32 as u32));
					v155 = add64(splat64(a1 as u64), cat_w(v153, R([vdupq_n_u32(0); 1])));
					v156 = bic_r(v65, v148);
					stg_u32_o((0u64.wrapping_add((a1 as u64))) as *mut u8, v153, 1, v65, add_r(v111, bsl_r(v156, splat(0u32 as u32), splat(1u32 as u32))));
					v160 = add_r(a4, splat(28u32 as u32));
					v162 = add64(splat64(a1 as u64), cat_w(v160, R([vdupq_n_u32(0); 1])));
					{ let i = words1(v160); stj_u32(v65, splat(0u32 as u32), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
					v164 = add_r(a4, splat(32u32 as u32));
					stg_u32_o((0u64.wrapping_add((a1 as u64))) as *mut u8, v164, 1, v65, v118);
					v168 = add_r(a4, splat(36u32 as u32));
					stg_u32_o((0u64.wrapping_add((a1 as u64))) as *mut u8, v168, 1, v65, a2);
					v172 = add_r(a4, splat(40u32 as u32));
					stg_u32_o((0u64.wrapping_add((a1 as u64))) as *mut u8, v172, 1, v65, splat(a3 as u32));
					v176 = add_r(a4, splat(44u32 as u32));
					stg_u32_o((0u64.wrapping_add((a1 as u64))) as *mut u8, v176, 1, v65, splat(0u32 as u32));
					{ let v = splat(0u32 as u32); { let o: R<1> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(12288)).wrapping_add(0) as *const u32).add(16 * r)))); let w: R<1> = bsl_r(v65, v, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(12288)).wrapping_add(0) as *mut u32).add(16 * r), w.0[r]); } } }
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
											v296 = ia936eb3820763949(cx, fp.wrapping_add(20480), v291, a0, v73, v77, v117, v117, ((v277 as i64)));
											v298 = ceq_r(v296, splat(4294967295u32 as u32));
											v299 = and_r(v291, v298);
											v300 = bsl_r(v299, splat(8u32 as u32), v278);
											v301 = orr_r(v279, v299);
											v302 = bic_r(v291, v301);
											v303 = any(&v302);
											if v303 {
												'b41: {
													v306 = cat_w(v296, R([vdupq_n_u32(0); 1]));
													v307 = fla((fp as u64).wrapping_add(13824), 8);
													v308 = i0ee8421c4e8b5900(cx, fp.wrapping_add(20480), v302, splat64(a0 as u64), v73, v306, v307);
													v310 = 20u32.wrapping_add(4u32.wrapping_mul(v277));
													v311 = 4u32.wrapping_mul(v310);
													v312 = add_r(a4, splat(v311 as u32));
													v314 = add64(splat64(a1 as u64), cat_w(v312, R([vdupq_n_u32(0); 1])));
													{ let i = words1(v312); stj_u32(v302, splat(0u32 as u32), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
													v317 = ceq_r(v308, splat(1u32 as u32));
													v318 = and_r(v302, v317);
													v319 = bic_r(v302, v317);
													v320 = any(&v318);
													if v320 {
														v329 = ld64n((fp as u64).wrapping_add(13824) as u64);
														v330 = i5dd39f49f1dc9e57(cx, fp.wrapping_add(20480), v318, splat64(a1 as u64), a4, splat(v310 as u32), v329);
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
													{ let i = words1(v312); stj_u32(v359, v346, |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
													v377 = 4u32.wrapping_mul(v310.wrapping_add(1u32));
													v378 = add_r(a4, splat(v377 as u32));
													{ let i = words1(v378); stj_u32(v359, v347, |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
													v383 = 4u32.wrapping_mul(v310.wrapping_add(2u32));
													v384 = add_r(a4, splat(v383 as u32));
													v386 = add64(splat64(a1 as u64), cat_w(v384, R([vdupq_n_u32(0); 1])));
													v387 = ld64n((fp as u64).wrapping_add(13824) as u64);
													{ let i = words1(v384); stj_u32(v359, (lo::<1, 2>(v387)), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
													v391 = 4u32.wrapping_mul(v310.wrapping_add(3u32));
													v392 = add_r(a4, splat(v391 as u32));
													v394 = add64(splat64(a1 as u64), cat_w(v392, R([vdupq_n_u32(0); 1])));
													v395 = ld64n((fp as u64).wrapping_add(13824) as u64);
													{ let i = words1(v392); stj_u32(v359, (lo::<1, 2>(shr64(v395, (32u64 as u32) % 64))), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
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
								{ let v = splat(1u32 as u32); { let o: R<1> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(12288)).wrapping_add(0) as *const u32).add(16 * r)))); let w: R<1> = bsl_r(v286, v, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(12288)).wrapping_add(0) as *mut u32).add(16 * r), w.0[r]); } } }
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
																	v526 = i98e01500525f0db2(cx, fp.wrapping_add(20480), v522, a0, v73, v77, v500);
																	v527 = iaf228c6c166a43eb(cx, fp.wrapping_add(20480), v522, a0, a1, a4, v422, v73, v77, v526, v82, v116, v81);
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
													v551 = and_r(v548, ceq_r(v506, R([vdupq_n_u32(0); 1])));
													v552 = and_r(v505, v551);
													v553 = any(&v552);
													if v553 {
														v577 = ifdfcd1488cbe79f8(cx, fp.wrapping_add(20480), v552, a0, v73, v77, v546);
														v578 = icea7c09be5b448da(cx, fp.wrapping_add(30208), v552, a0, splat(v60 as u32), v577);
														ib040caa8e18e59c3(cx, fp.wrapping_add(30208), v552, a0, v578);
														cpyb((fp as u64).wrapping_add(26880), (fp as u64).wrapping_add(38912), &v552, 80);
														v581 = idd4436d06fd0f857(cx, fp.wrapping_add(30208), v552, v69, v577, splat(4u32 as u32));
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
																				v624 = i98e01500525f0db2(cx, fp.wrapping_add(20480), v619, a0, v73, v77, v616);
																				v625 = icea7c09be5b448da(cx, fp.wrapping_add(30208), v619, a0, splat(v60 as u32), v624);
																				ib040caa8e18e59c3(cx, fp.wrapping_add(30208), v619, a0, v625);
																				cpyb((fp as u64).wrapping_add(26880), (fp as u64).wrapping_add(38912), &v619, 80);
																				v628 = idd4436d06fd0f857(cx, fp.wrapping_add(30208), v619, v69, v624, splat(4u32 as u32));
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
										v463 = bsl_w(v438, orr_r(v421, shlv64(splat64(1u64 as u64), and_r(lo::<1, 2>(cat_w(v459, R([vdupq_n_u32(0); 1]))), splat(63)))), v421);
										v464 = ifdfcd1488cbe79f8(cx, fp.wrapping_add(20480), v438, a0, v73, v77, v459);
										v465 = fla((fp as u64).wrapping_add(13824), 8);
										v466 = icea7c09be5b448da(cx, fp.wrapping_add(37888), v438, a0, splat(v60 as u32), v464);
										v467 = fla((fp as u64).wrapping_add(34560), 80);
										ib040caa8e18e59c3(cx, fp.wrapping_add(37888), v438, a0, v466);
										v469 = fla((fp as u64).wrapping_add(46592), 80);
										cpyb((fp as u64).wrapping_add(34560), (fp as u64).wrapping_add(46592), &v438, 80);
										v471 = idd4436d06fd0f857(cx, fp.wrapping_add(37888), v438, v467, v464, splat(2u32 as u32));
										{ let o = ld64n((fp as u64).wrapping_add(13824) as u64); st64n((fp as u64).wrapping_add(13824) as u64, bsl_w(v438, v471, o)); }
										v473 = icea7c09be5b448da(cx, fp.wrapping_add(37888), v438, a0, splat(v60 as u32), v464);
										ib040caa8e18e59c3(cx, fp.wrapping_add(37888), v438, a0, v473);
										cpyb((fp as u64).wrapping_add(34560), (fp as u64).wrapping_add(46592), &v438, 80);
										v476 = idd4436d06fd0f857(cx, fp.wrapping_add(37888), v438, v467, v464, splat(3u32 as u32));
										v477 = icea7c09be5b448da(cx, fp.wrapping_add(30208), v438, a0, splat(v60 as u32), v464);
										ib040caa8e18e59c3(cx, fp.wrapping_add(30208), v438, a0, v477);
										cpyb((fp as u64).wrapping_add(26880), (fp as u64).wrapping_add(38912), &v438, 80);
										v480 = idd4436d06fd0f857(cx, fp.wrapping_add(30208), v438, v69, v464, splat(4u32 as u32));
										v481 = icea7c09be5b448da(cx, fp.wrapping_add(30208), v438, a0, splat(v60 as u32), v464);
										ib040caa8e18e59c3(cx, fp.wrapping_add(30208), v438, a0, v481);
										cpyb((fp as u64).wrapping_add(26880), (fp as u64).wrapping_add(38912), &v438, 80);
										v484 = idd4436d06fd0f857(cx, fp.wrapping_add(30208), v438, v69, v464, splat(5u32 as u32));
										v485 = ld64n((fp as u64).wrapping_add(13824) as u64);
										v486 = idae604fd97c3d875(cx, fp.wrapping_add(20480), v438, a0, v73, v77, v485, v476);
										v488 = eq64(v480, splat64(v91 as u64));
										v489 = and_r(v438, v488);
										v490 = any(&v489);
										if v490 {
											v653 = fla((fp as u64).wrapping_add(15104), 4);
											v1508 = (fp as u64).wrapping_add(15104);
											{ let v = v422; { let o: R<1> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(15104)).wrapping_add(0) as *const u32).add(16 * r)))); let w: R<1> = bsl_r(v489, v, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(15104)).wrapping_add(0) as *mut u32).add(16 * r), w.0[r]); } } }
											v655 = i1cdbd924311f49b9(cx, fp.wrapping_add(20480), v489, splat64(a0 as u64), splat64(a1 as u64), a4, v422, v73, v77, v464, v1507, v1508);
											v657 = cne_r(v655, splat(0u32 as u32));
											v658 = and_r(v489, v657);
											v659 = bsl_r(v658, v655, v424);
											v660 = orr_r(v423, v658);
											v661 = bic_r(v489, v660);
											v662 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((fp as u64).wrapping_add(15104)).wrapping_add(0) as *const u32).add(16 * r))));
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
																v729 = i5b2e460810f4cb5c(cx, fp.wrapping_add(20480), v723, a0, v73, v77, v727, v476, splat64(((v705 as i64)) as u64));
																v731 = ceq_r(v729, splat(4294967295u32 as u32));
																v732 = and_r(v723, v731);
																v733 = bsl_r(v732, splat(8u32 as u32), v706);
																v734 = orr_r(v707, v732);
																v735 = bic_r(v723, v734);
																v736 = any(&v735);
																if v736 {
																	v739 = cat_w(v729, R([vdupq_n_u32(0); 1]));
																	v740 = fla((fp as u64).wrapping_add(16640), 8);
																	v741 = i0ee8421c4e8b5900(cx, fp.wrapping_add(20480), v735, splat64(a0 as u64), v73, v739, v740);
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
																				v765 = i5dd39f49f1dc9e57(cx, fp.wrapping_add(20480), v760, splat64(a1 as u64), a4, v668, v764);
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
															v787 = i739bcc51bf7f2e50(cx, fp.wrapping_add(20480), v783, a1, v484, v486);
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
																			'b182: {
																				v842 = a1.wrapping_add(((320u32.wrapping_add(4u32.wrapping_mul(7u32.wrapping_add(v803))) as u64)));
																				v843 = (((v842 as u64)) as *const u32).read_unaligned();
																				v845 = (((v843 as i64)) != (0i64 as i64));
																				if v845 {
																					v848 = (((v842 as u64)) as *const u32).read_unaligned();
																					v851 = bsl_r(v835, eq64(splat64(((v848 as i64)) as u64), v484), splat(if v845 { u32::MAX } else { 0 }));
																					v854 = v851;
																					break 'b182;
																				} else {
																					v854 = splat(if v845 { u32::MAX } else { 0 });
																					break 'b182;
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
															v865 = eq64(v480, splat64(v88 as u64));
															v866 = and_r(v783, v865);
															v867 = bic_r(v783, v865);
															v870 = and_r(ceq_r(v689, R([vdupq_n_u32(0); 1])), v715);
															v871 = and_r(v866, v870);
															v872 = bsl_r(v871, splat(4u32 as u32), v797);
															v873 = orr_r(v798, v871);
															v874 = bic_r(v866, v666);
															v875 = bic_r(v874, v873);
															v876 = bic_r(v875, v695);
															v878 = bsl_r(v875, bsl_r(v876, splat(4u32 as u32), splat(1u32 as u32)), v799);
															v880 = ceq_r(v791, splat(4294967295u32 as u32));
															v881 = bic_r(v875, v880);
															v883 = bsl_r(v875, bsl_r(v881, v791, splat(255u32 as u32)), v800);
															v884 = bsl_r(v875, splat(1u32 as u32), splat(0u32 as u32));
															v885 = any(&v867);
															if v885 {
																'b171: {
																	v897 = and_r(v716, v113);
																	v900 = orr_r(v715, and_r(v897, ceq_r(v116, R([vdupq_n_u32(0); 1]))));
																	v901 = v900;
																	v902 = bic_r(v867, v901);
																	v903 = any(&v902);
																	if v903 {
																		'b178: {
																			v906 = v113;
																			v907 = and_r(v902, v906);
																			v908 = any(&v907);
																			if v908 {
																				'b183: {
																					v925 = eq64(v484, v81);
																					v926 = v925;
																					v927 = bic_r(v907, v926);
																					v928 = any(&v927);
																					if v928 {
																						v934 = i73e1f9233536fe7f(cx, fp.wrapping_add(20480), v927, splat64(a0 as u64), v484);
																						v935 = bsl_r(v927, v934, v925);
																						v938 = v935;
																						break 'b183;
																					} else {
																						v938 = v925;
																						break 'b183;
																					}
																				}
																				v939 = bsl_r(v907, v938, v113);
																				v931 = v939;
																				break 'b178;
																			} else {
																				v931 = v113;
																				break 'b178;
																			}
																		}
																		v932 = bsl_r(v902, v931, v900);
																		v911 = v932;
																		break 'b171;
																	} else {
																		v911 = v900;
																		break 'b171;
																	}
																}
																v914 = orr_r(v689, and_r(v911, v427));
																v915 = bic_r(v867, v914);
																v916 = v911;
																v917 = bic_r(v915, v916);
																v920 = bsl_r(v867, bsl_r(v915, bsl_r(v917, splat(3u32 as u32), splat(2u32 as u32)), splat(1u32 as u32)), v878);
																v921 = bic_r(v867, v880);
																v923 = bsl_r(v867, bsl_r(v921, v791, splat(255u32 as u32)), v883);
																(v888, v889, v890, v891, v892) = (v873, v920, v923, v884, v872);
																break 'b158;
															} else {
																(v888, v889, v890, v891, v892) = (v873, v878, v883, v884, v872);
																break 'b158;
															}
														} else {
															(v888, v889, v890, v891, v892) = (v798, v799, v800, splat(0u32 as u32), v797);
															break 'b158;
														}
													}
													v893 = bic_r(v718, v666);
													v894 = bic_r(v893, v888);
													v895 = any(&v894);
													if v895 {
														'b181: {
															v941 = ceq_r(v889, splat(1u32 as u32));
															v944 = orr_r(v941, ceq_r(v889, splat(2u32 as u32)));
															v945 = and_r(v894, v944);
															v946 = any(&v945);
															if v946 {
																'b184: {
																	v950 = ceq_r(v791, splat(4294967295u32 as u32));
																	v951 = bic_r(v945, v950);
																	v952 = any(&v951);
																	if v952 {
																		v1008 = ceq_r(v791, splat(2u32 as u32));
																		v1009 = bic_r(v951, v1008);
																		v1011 = ceq_r(v791, splat(3u32 as u32));
																		v1012 = bic_r(v1009, v1011);
																		v1014 = ceq_r(v791, splat(6u32 as u32));
																		v1015 = bic_r(v1012, v1014);
																		v1019 = bsl_r(v951, bsl_r(v1009, bsl_r(v1012, bsl_r(v1015, splat(1u32 as u32), splat(4294967295u32 as u32)), splat(2u32 as u32)), splat(3u32 as u32)), splat(4294967295u32 as u32));
																		v1022 = v1019;
																		break 'b184;
																	} else {
																		v1022 = splat(4294967295u32 as u32);
																		break 'b184;
																	}
																}
																'b194: {
																	v1024 = cne_r(v1022, splat(4294967295u32 as u32));
																	v1025 = and_r(v945, v1024);
																	v1026 = any(&v1025);
																	if v1026 {
																		'b198: {
																			v1028 = ld64n((fp as u64).wrapping_add(13824) as u64);
																			v1030 = i5b2e460810f4cb5c(cx, fp.wrapping_add(20480), v1025, a0, v73, v77, v1028, v476, cat_w(v1022, R([vdupq_n_u32(0); 1])));
																			v1031 = cne_r(v1030, splat(4294967295u32 as u32));
																			v1032 = v1031;
																			v1033 = and_r(v1025, v1032);
																			v1034 = any(&v1033);
																			if v1034 {
																				v1044 = cat_w(v1030, R([vdupq_n_u32(0); 1]));
																				v1045 = fla((fp as u64).wrapping_add(18432), 8);
																				v1046 = i0ee8421c4e8b5900(cx, fp.wrapping_add(20480), v1033, splat64(a0 as u64), v73, v1044, v1045);
																				v1048 = bsl_r(v1033, ceq_r(v1046, splat(1u32 as u32)), v1031);
																				v1051 = v1048;
																				break 'b198;
																			} else {
																				v1051 = v1031;
																				break 'b198;
																			}
																		}
																		v1052 = v1051;
																		v1053 = and_r(v1025, v1052);
																		v1054 = any(&v1053);
																		if v1054 {
																			v1056 = fla((fp as u64).wrapping_add(18432), 8);
																			v1057 = ld64n((fp as u64).wrapping_add(18432) as u64);
																			v1058 = i5dd39f49f1dc9e57(cx, fp.wrapping_add(20480), v1053, splat64(a1 as u64), a4, v668, v1057);
																			v1060 = cne_r(v1058, splat(4294967295u32 as u32));
																			v1061 = and_r(v1053, v1060);
																			v1062 = any(&v1061);
																			if v1062 {
																				'b219: {
																					v1067 = add_r(a4, mul_r(splat(4u32 as u32), add_r(v1058, splat(1u32 as u32))));
																					v1070 = ld_u32((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v1061, v1067), 1);
																					v1072 = and_r(R(core::array::from_fn::<_, 1, _>(|r| vshlq_u32(v1070.0[r], vdupq_n_s32(-(((8u32 as u32) % 32) as i32))))), splat(255u32 as u32));
																					v1073 = clt_r(v1072, splat(6u32 as u32));
																					v1074 = v1073;
																					v1075 = and_r(v1061, v1074);
																					v1076 = any(&v1075);
																					if v1076 {
																						v1080 = and_r(R(core::array::from_fn::<_, 1, _>(|r| vshlq_u32(v1070.0[r], vdupq_n_s32(-(((16u32 as u32) % 32) as i32))))), splat(255u32 as u32));
																						v1082 = ceq_r(v1072, splat(2u32 as u32));
																						v1083 = bic_r(v1075, v1082);
																						v1085 = ceq_r(v1072, splat(3u32 as u32));
																						v1086 = bic_r(v1083, v1085);
																						v1088 = ceq_r(v1072, splat(6u32 as u32));
																						v1089 = bic_r(v1086, v1088);
																						v1094 = bsl_r(v1075, ceq_r(v1080, bsl_r(v1083, bsl_r(v1086, bsl_r(v1089, splat(1u32 as u32), splat(4294967295u32 as u32)), splat(2u32 as u32)), splat(3u32 as u32))), v1073);
																						v1097 = v1094;
																						break 'b219;
																					} else {
																						v1097 = v1073;
																						break 'b219;
																					}
																				}
																				v1098 = v1097;
																				v1099 = and_r(v1061, v1098);
																				v1100 = bsl_r(v1099, v1070, splat(4294967295u32 as u32));
																				v1037 = v1100;
																				break 'b194;
																			} else {
																				v1037 = splat(4294967295u32 as u32);
																				break 'b194;
																			}
																		} else {
																			v1037 = splat(4294967295u32 as u32);
																			break 'b194;
																		}
																	} else {
																		v1037 = splat(4294967295u32 as u32);
																		break 'b194;
																	}
																}
																'b205: {
																	v1039 = cne_r(v1037, splat(4294967295u32 as u32));
																	v1040 = and_r(v945, v1039);
																	v1041 = bic_r(v945, v1039);
																	v1042 = any(&v1040);
																	if v1042 {
																		v1103 = bsl_r(v1040, and_r(v1037, splat(255u32 as u32)), splat(255u32 as u32));
																		v1106 = v1103;
																		break 'b205;
																	} else {
																		v1106 = splat(255u32 as u32);
																		break 'b205;
																	}
																}
																v1111 = orr_r(ceq_r(and_r(v82, ceq_r(v791, splat(6u32 as u32))), R([vdupq_n_u32(0); 1])), v689);
																v1112 = and_r(v1041, v1111);
																v1113 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((fp as u64).wrapping_add(12288)).wrapping_add(0) as *const u32).add(16 * r))));
																v1114 = bsl_r(v1112, v1113, splat(4294967295u32 as u32));
																v1115 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((fp as u64).wrapping_add(12288)).wrapping_add(0) as *const u32).add(16 * r))));
																v1116 = bsl_r(v1112, v1115, v1106);
																v1117 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((fp as u64).wrapping_add(12288)).wrapping_add(0) as *const u32).add(16 * r))));
																{ let v = add_r(v1117, splat(1u32 as u32)); { let o: R<1> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(12288)).wrapping_add(0) as *const u32).add(16 * r)))); let w: R<1> = bsl_r(v1112, v, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(12288)).wrapping_add(0) as *mut u32).add(16 * r), w.0[r]); } } }
																(v955, v956) = (v1114, v1116);
																break 'b181;
															} else {
																(v955, v956) = (splat(4294967295u32 as u32), splat(255u32 as u32));
																break 'b181;
															}
														}
														v958 = add_r(a4, mul_r(splat(4u32 as u32), v668));
														{ let i = words1(v958); stj_u32(v894, v889, |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
														v964 = add_r(a4, mul_r(splat(4u32 as u32), add_r(v668, splat(1u32 as u32))));
														v966 = add64(splat64(a1 as u64), cat_w(v964, R([vdupq_n_u32(0); 1])));
														{ let i = words1(v964); stj_u32(v894, (lo::<1, 2>(v484)), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
														v971 = add_r(a4, mul_r(splat(4u32 as u32), add_r(v668, splat(2u32 as u32))));
														{ let i = words1(v971); stj_u32(v894, v486, |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
														v977 = add_r(a4, mul_r(splat(4u32 as u32), add_r(v668, splat(3u32 as u32))));
														v979 = add64(splat64(a1 as u64), cat_w(v977, R([vdupq_n_u32(0); 1])));
														v981 = orr_r(v890, R(core::array::from_fn::<_, 1, _>(|r| vshlq_u32(v702.0[r], vdupq_n_s32((((8u32 as u32) % 32) as i32))))));
														{ let i = words1(v977); stj_u32(v894, orr_r(v981, R(core::array::from_fn::<_, 1, _>(|r| vshlq_u32(v891.0[r], vdupq_n_s32((((16u32 as u32) % 32) as i32)))))), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
														v987 = add_r(a4, mul_r(splat(4u32 as u32), add_r(v668, splat(4u32 as u32))));
														v989 = add64(splat64(a1 as u64), cat_w(v987, R([vdupq_n_u32(0); 1])));
														v990 = ld64n((fp as u64).wrapping_add(13824) as u64);
														{ let i = words1(v987); stj_u32(v894, (lo::<1, 2>(v990)), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
														v995 = add_r(a4, mul_r(splat(4u32 as u32), add_r(v668, splat(5u32 as u32))));
														v997 = add64(splat64(a1 as u64), cat_w(v995, R([vdupq_n_u32(0); 1])));
														{ let i = words1(v995); stj_u32(v894, (lo::<1, 2>(v476)), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
														v1002 = add_r(a4, mul_r(splat(4u32 as u32), add_r(v668, splat(6u32 as u32))));
														{ let i = words1(v1002); stj_u32(v894, v955, |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
														(v1121, v1122, v1123) = (v894, 0u32, splat(0u32 as u32));
														'l185: loop {
															'b197: {
																v1124 = any(&v1121);
																if v1124 {
																	v1143 = clt_r(splat(v1122 as u32), v486);
																	v1144 = and_r(v1121, v1143);
																	v1145 = any(&v1144);
																	if v1145 {
																		'b208: {
																			v1148 = ld64n((fp as u64).wrapping_add(13824) as u64);
																			v1150 = i5b2e460810f4cb5c(cx, fp.wrapping_add(20480), v1144, a0, v73, v77, v1148, v476, splat64(((v1122 as i64)) as u64));
																			v1151 = cat_w(v1150, R([vdupq_n_u32(0); 1]));
																			v1152 = fla((fp as u64).wrapping_add(18432), 8);
																			v1153 = i0ee8421c4e8b5900(cx, fp.wrapping_add(20480), v1144, splat64(a0 as u64), v73, v1151, v1152);
																			v1154 = add_r(v668, splat(8u32 as u32));
																			v1156 = add_r(v1154, splat(4u32.wrapping_mul(v1122) as u32));
																			v1158 = add_r(a4, mul_r(splat(4u32 as u32), v1156));
																			v1160 = add64(splat64(a1 as u64), cat_w(v1158, R([vdupq_n_u32(0); 1])));
																			{ let i = words1(v1158); stj_u32(v1144, splat(0u32 as u32), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																			v1163 = ceq_r(v1153, splat(1u32 as u32));
																			v1164 = and_r(v1144, v1163);
																			v1165 = any(&v1164);
																			if v1165 {
																				v1168 = ld64n((fp as u64).wrapping_add(18432) as u64);
																				v1169 = i5dd39f49f1dc9e57(cx, fp.wrapping_add(20480), v1164, splat64(a1 as u64), a4, v1156, v1168);
																				v1170 = cne_r(v1169, splat(4294967295u32 as u32));
																				v1173 = and_r(v1170, cge_r(v1169, v668));
																				v1174 = and_r(v1164, v1173);
																				v1175 = bic_r(v1164, v1173);
																				v1176 = bsl_r(v1174, splat(3u32 as u32), v1153);
																				v1179 = add_r(a4, mul_r(splat(4u32 as u32), add_r(v1169, splat(1u32 as u32))));
																				v1181 = add64(splat64(a1 as u64), cat_w(v1179, R([vdupq_n_u32(0); 1])));
																				v1182 = ld_u32(base_on(&v1174, 0u64.wrapping_add((a1 as u64))), ix_on(v1174, v1179), 1);
																				v1183 = bsl_r(v1174, v1182, splat(0u32 as u32));
																				v1184 = any(&v1175);
																				if v1184 {
																					v1227 = v1170;
																					v1228 = and_r(v1175, v1227);
																					v1229 = bic_r(v1175, v1227);
																					v1230 = bsl_r(v1228, splat(2u32 as u32), v1176);
																					v1231 = ld_u32(base_on(&v1228, 0u64.wrapping_add((a1 as u64))), ix_on(v1228, v1179), 1);
																					v1232 = bsl_r(v1228, v1231, v1183);
																					v1233 = any(&v1229);
																					if v1233 {
																						'b220: {
																							v1237 = and_r(v82, cne_r(v791, splat(4294967295u32 as u32)));
																							v1240 = and_r(v1237, splat(if ((v1122 == 0u32)) { u32::MAX } else { 0 }));
																							v1241 = and_r(v1229, v1240);
																							v1242 = bic_r(v1229, v1240);
																							v1243 = any(&v1241);
																							if v1243 {
																								v1246 = bsl_r(v1241, splat(65535u32 as u32), v1232);
																								v1249 = v1246;
																								break 'b220;
																							} else {
																								v1249 = v1232;
																								break 'b220;
																							}
																						}
																						v1250 = any(&v1242);
																						if v1250 {
																							v1253 = ceq_r(v791, splat(4294967295u32 as u32));
																							v1254 = bic_r(v1242, v1253);
																							v1257 = orr_r(v956, R(core::array::from_fn::<_, 1, _>(|r| vshlq_u32(bsl_r(v1254, v791, splat(254u32 as u32)).0[r], vdupq_n_s32((((8u32 as u32) % 32) as i32))))));
																							v1260 = bsl_r(v1242, orr_r(v1257, splat(v1122.wrapping_shl(16u32 as u32) as u32)), v1249);
																							(v1187, v1188) = (v1230, v1260);
																							break 'b208;
																						} else {
																							(v1187, v1188) = (v1230, v1249);
																							break 'b208;
																						}
																					} else {
																						(v1187, v1188) = (v1230, v1232);
																						break 'b208;
																					}
																				} else {
																					(v1187, v1188) = (v1176, v1183);
																					break 'b208;
																				}
																			} else {
																				(v1187, v1188) = (v1153, splat(0u32 as u32));
																				break 'b208;
																			}
																		}
																		v1189 = ceq_r(v1187, splat(2u32 as u32));
																		v1191 = orr_r(v1189, ceq_r(v1187, splat(4u32 as u32)));
																		v1194 = orr_r(v1191, ceq_r(v1187, splat(5u32 as u32)));
																		v1195 = and_r(v1144, v1194);
																		v1198 = bsl_r(v1195, orr_r(v1123, splat(1u32.wrapping_shl(v1122 as u32) as u32)), v1123);
																		{ let i = words1(v1158); stj_u32(v1144, v1187, |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																		v1202 = add_r(a4, mul_r(splat(4u32 as u32), add_r(v1156, splat(1u32 as u32))));
																		{ let i = words1(v1202); stj_u32(v1144, v1188, |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																		v1208 = add_r(a4, mul_r(splat(4u32 as u32), add_r(v1156, splat(2u32 as u32))));
																		v1210 = add64(splat64(a1 as u64), cat_w(v1208, R([vdupq_n_u32(0); 1])));
																		v1211 = ld64n((fp as u64).wrapping_add(18432) as u64);
																		{ let i = words1(v1208); stj_u32(v1144, (lo::<1, 2>(v1211)), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																		v1216 = add_r(a4, mul_r(splat(4u32 as u32), add_r(v1156, splat(3u32 as u32))));
																		v1218 = add64(splat64(a1 as u64), cat_w(v1216, R([vdupq_n_u32(0); 1])));
																		v1219 = ld64n((fp as u64).wrapping_add(18432) as u64);
																		{ let i = words1(v1216); stj_u32(v1144, (lo::<1, 2>(shr64(v1219, (32u64 as u32) % 64))), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																		v1224 = bic_r(v1144, v888);
																		v1225 = any(&v1224);
																		if v1225 {
																			v1263 = v1122.wrapping_add(1u32);
																			(v1121, v1122, v1123) = (v1224, v1263, v1198);
																			continue 'l185;
																		} else {
																			v1126 = v1198;
																			break 'b197;
																		}
																	} else {
																		v1126 = v1123;
																		break 'b197;
																	}
																} else {
																	v1126 = v1123;
																	break 'b197;
																}
															}
															v1129 = add_r(a4, mul_r(splat(4u32 as u32), add_r(v668, splat(7u32 as u32))));
															{ let i = words1(v1129); stj_u32(v894, v1126, |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
															v1136 = bsl_r(v894, add_r(v668, add_r(splat(8u32 as u32), mul_r(splat(4u32 as u32), v486))), v668);
															v1138 = ne64(v480, splat64(v85 as u64));
															v1139 = and_r(v894, v1138);
															v1140 = bsl_r(v1139, splat(if false { u32::MAX } else { 0 }), v427);
															(v676, v677, v678, v679, v680, v681) = (v888, v1136, v892, v889, v890, v1140);
															break 'b81;
														}
													} else {
														(v676, v677, v678, v679, v680, v681) = (v888, v668, v892, v889, v890, v427);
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
										v1266 = v420.wrapping_add(1u32);
										(v419, v420, v421, v422, v423, v424, v425, v426, v427) = (v682, v1266, v463, v677, v676, v678, v679, v680, v681);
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
								v1269 = and_r(v433, v148);
								v1270 = any(&v1269);
								if v1270 {
									v1274 = add_r(a4, mul_r(splat(4u32 as u32), v431));
									stg_u32_o((0u64.wrapping_add((a1 as u64))) as *mut u8, v1274, 1, v1269, splat(8u32 as u32));
									v1280 = add_r(a4, mul_r(splat(4u32 as u32), add_r(v431, splat(1u32 as u32))));
									stg_u32_o((0u64.wrapping_add((a1 as u64))) as *mut u8, v1280, 1, v1269, v132);
									v1286 = add_r(a4, mul_r(splat(4u32 as u32), add_r(v431, splat(2u32 as u32))));
									stg_u32_o((0u64.wrapping_add((a1 as u64))) as *mut u8, v1286, 1, v1269, splat(0u32 as u32));
									v1292 = add_r(a4, mul_r(splat(4u32 as u32), add_r(v431, splat(3u32 as u32))));
									stg_u32_o((0u64.wrapping_add((a1 as u64))) as *mut u8, v1292, 1, v1269, splat(255u32 as u32));
									v1298 = add_r(a4, mul_r(splat(4u32 as u32), add_r(v431, splat(4u32 as u32))));
									stg_u32_o((0u64.wrapping_add((a1 as u64))) as *mut u8, v1298, 1, v1269, splat(4294967295u32 as u32));
									v1304 = add_r(a4, mul_r(splat(4u32 as u32), add_r(v431, splat(5u32 as u32))));
									stg_u32_o((0u64.wrapping_add((a1 as u64))) as *mut u8, v1304, 1, v1269, splat(4294967295u32 as u32));
									v1310 = add_r(a4, mul_r(splat(4u32 as u32), add_r(v431, splat(6u32 as u32))));
									stg_u32_o((0u64.wrapping_add((a1 as u64))) as *mut u8, v1310, 1, v1269, splat(4294967295u32 as u32));
									v1316 = add_r(a4, mul_r(splat(4u32 as u32), add_r(v431, splat(7u32 as u32))));
									stg_u32_o((0u64.wrapping_add((a1 as u64))) as *mut u8, v1316, 1, v1269, splat(0u32 as u32));
									v1320 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((fp as u64).wrapping_add(12288)).wrapping_add(0) as *const u32).add(16 * r))));
									{ let i = words1(v160); stj_u32(v1269, v1320, |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
									v1322 = bsl_r(v1269, splat(0u32 as u32), v432);
									v1323 = orr_r(v430, v1269);
									(v1326, v1327) = (v1323, v1322);
									break 'b55;
								} else {
									(v1326, v1327) = (v430, v432);
									break 'b55;
								}
							}
							v1328 = bic_r(v433, v1326);
							v1329 = any(&v1328);
							if v1329 {
								v1332 = add_r(a4, mul_r(splat(4u32 as u32), v431));
								stg_u32_o((0u64.wrapping_add((a1 as u64))) as *mut u8, v1332, 1, v1328, splat(6u32 as u32));
								v1338 = add_r(a4, mul_r(splat(4u32 as u32), add_r(v431, splat(1u32 as u32))));
								stg_u32_o((0u64.wrapping_add((a1 as u64))) as *mut u8, v1338, 1, v1328, v132);
								v1344 = add_r(a4, mul_r(splat(4u32 as u32), add_r(v431, splat(2u32 as u32))));
								stg_u32_o((0u64.wrapping_add((a1 as u64))) as *mut u8, v1344, 1, v1328, v118);
								v1350 = add_r(a4, mul_r(splat(4u32 as u32), add_r(v431, splat(3u32 as u32))));
								stg_u32_o((0u64.wrapping_add((a1 as u64))) as *mut u8, v1350, 1, v1328, splat(255u32 as u32));
								v1356 = add_r(a4, mul_r(splat(4u32 as u32), add_r(v431, splat(4u32 as u32))));
								stg_u32_o((0u64.wrapping_add((a1 as u64))) as *mut u8, v1356, 1, v1328, splat(4294967295u32 as u32));
								v1362 = add_r(a4, mul_r(splat(4u32 as u32), add_r(v431, splat(5u32 as u32))));
								stg_u32_o((0u64.wrapping_add((a1 as u64))) as *mut u8, v1362, 1, v1328, splat(4294967295u32 as u32));
								v1368 = add_r(a4, mul_r(splat(4u32 as u32), add_r(v431, splat(6u32 as u32))));
								stg_u32_o((0u64.wrapping_add((a1 as u64))) as *mut u8, v1368, 1, v1328, splat(4294967295u32 as u32));
								(v1374, v1375, v1376, v1377, v1378) = (v1328, 0u32, v1327, v1326, splat(0u32 as u32));
								'l64: loop {
									'b75: {
										v1379 = any(&v1374);
										if v1379 {
											v1388 = clt_r(splat(v1375 as u32), v118);
											v1389 = and_r(v1374, v1388);
											v1390 = any(&v1389);
											if v1390 {
												'b94: {
													v1394 = ia936eb3820763949(cx, fp.wrapping_add(20480), v1389, a0, v73, v77, v117, v117, ((v1375 as i64)));
													v1396 = ceq_r(v1394, splat(4294967295u32 as u32));
													v1397 = and_r(v1389, v1396);
													v1398 = bsl_r(v1397, splat(8u32 as u32), v1376);
													v1399 = orr_r(v1377, v1397);
													v1400 = bic_r(v1389, v1399);
													v1401 = any(&v1400);
													if v1401 {
														'b99: {
															v1404 = cat_w(v1394, R([vdupq_n_u32(0); 1]));
															v1405 = fla((fp as u64).wrapping_add(13824), 8);
															v1406 = i0ee8421c4e8b5900(cx, fp.wrapping_add(20480), v1400, splat64(a0 as u64), v73, v1404, v1405);
															v1407 = add_r(v431, splat(8u32 as u32));
															v1409 = add_r(v1407, splat(4u32.wrapping_mul(v1375) as u32));
															v1411 = ceq_r(v1406, splat(1u32 as u32));
															v1412 = and_r(v1400, v1411);
															v1413 = bic_r(v1400, v1411);
															v1414 = any(&v1412);
															if v1414 {
																v1423 = ld64n((fp as u64).wrapping_add(13824) as u64);
																v1424 = i5dd39f49f1dc9e57(cx, fp.wrapping_add(20480), v1412, splat64(a1 as u64), a4, v431, v1423);
																v1426 = ceq_r(v1424, splat(4294967295u32 as u32));
																v1427 = and_r(v1412, v1426);
																v1428 = bsl_r(v1427, splat(6u32 as u32), v1398);
																v1429 = orr_r(v1399, v1427);
																v1430 = bic_r(v1412, v1429);
																v1431 = bsl_r(v1430, splat(2u32 as u32), v1406);
																v1434 = add_r(a4, mul_r(splat(4u32 as u32), add_r(v1424, splat(1u32 as u32))));
																v1437 = ld_u32(base_on(&v1430, 0u64.wrapping_add((a1 as u64))), ix_on(v1430, v1434), 1);
																v1438 = bsl_r(v1430, v1437, splat(0u32 as u32));
																(v1441, v1442, v1443, v1444) = (v1431, v1428, v1429, v1438);
																break 'b99;
															} else {
																(v1441, v1442, v1443, v1444) = (v1406, v1398, v1399, splat(0u32 as u32));
																break 'b99;
															}
														}
														v1446 = ceq_r(v1441, splat(6u32 as u32));
														v1447 = and_r(v1413, v1446);
														v1448 = bic_r(v1413, v1446);
														v1449 = bsl_r(v1447, splat(6u32 as u32), v1442);
														v1450 = orr_r(v1443, v1447);
														v1452 = ceq_r(v1441, splat(0u32 as u32));
														v1453 = and_r(v1448, v1452);
														v1454 = bsl_r(v1453, splat(8u32 as u32), v1449);
														v1455 = orr_r(v1450, v1453);
														v1456 = bic_r(v1400, v1455);
														v1457 = any(&v1456);
														if v1457 {
															v1461 = bsl_r(v1456, orr_r(v1378, splat(1u32.wrapping_shl(v1375 as u32) as u32)), v1378);
															v1463 = add_r(a4, mul_r(splat(4u32 as u32), v1409));
															{ let i = words1(v1463); stj_u32(v1456, v1441, |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
															v1469 = add_r(a4, mul_r(splat(4u32 as u32), add_r(v1409, splat(1u32 as u32))));
															{ let i = words1(v1469); stj_u32(v1456, v1444, |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
															v1475 = add_r(a4, mul_r(splat(4u32 as u32), add_r(v1409, splat(2u32 as u32))));
															v1477 = add64(splat64(a1 as u64), cat_w(v1475, R([vdupq_n_u32(0); 1])));
															v1478 = ld64n((fp as u64).wrapping_add(13824) as u64);
															{ let i = words1(v1475); stj_u32(v1456, (lo::<1, 2>(v1478)), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
															v1483 = add_r(a4, mul_r(splat(4u32 as u32), add_r(v1409, splat(3u32 as u32))));
															v1485 = add64(splat64(a1 as u64), cat_w(v1483, R([vdupq_n_u32(0); 1])));
															v1486 = ld64n((fp as u64).wrapping_add(13824) as u64);
															{ let i = words1(v1483); stj_u32(v1456, (lo::<1, 2>(shr64(v1486, (32u64 as u32) % 64))), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
															(v1417, v1418, v1419) = (v1455, v1454, v1461);
															break 'b94;
														} else {
															(v1417, v1418, v1419) = (v1455, v1454, v1378);
															break 'b94;
														}
													} else {
														(v1417, v1418, v1419) = (v1399, v1398, v1378);
														break 'b94;
													}
												}
												v1420 = bic_r(v1389, v1417);
												v1421 = any(&v1420);
												if v1421 {
													v1493 = v1375.wrapping_add(1u32);
													(v1374, v1375, v1376, v1377, v1378) = (v1420, v1493, v1418, v1417, v1419);
													continue 'l64;
												} else {
													(v1381, v1382, v1383) = (v1417, v1419, v1418);
													break 'b75;
												}
											} else {
												(v1381, v1382, v1383) = (v1377, v1378, v1376);
												break 'b75;
											}
										} else {
											(v1381, v1382, v1383) = (v1377, v1378, v1376);
											break 'b75;
										}
									}
									v1384 = bic_r(v1328, v1381);
									v1385 = any(&v1384);
									if v1385 {
										v1498 = add_r(a4, mul_r(splat(4u32 as u32), add_r(v431, splat(7u32 as u32))));
										stg_u32_o((0u64.wrapping_add((a1 as u64))) as *mut u8, v1498, 1, v1384, v1382);
										v1502 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((fp as u64).wrapping_add(12288)).wrapping_add(0) as *const u32).add(16 * r))));
										{ let i = words1(v160); stj_u32(v1384, v1502, |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
										v1504 = bsl_r(v1384, splat(0u32 as u32), v1383);
										v97 = v1504;
										break 'b4;
									} else {
										v97 = v1383;
										break 'b4;
									}
								}
							} else {
								v97 = v1327;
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

/// `wv_xval`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i59efb752c06e8d4c(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: u32) -> i64 {
	let mut v1: R<1>;
	let mut v10: u64;
	let mut v13: u32;
	let mut v19: u32;
	let mut v20: i64;
	let mut v36: i64;
	let mut v25: u32;
	let mut v26: u64;
	let mut v30: u32;
	let mut v34: i64;
	'b3: {
		v1 = k;
		v10 = (((a0.wrapping_add(176u64) as u64)) as *const u64).read_unaligned();
		v13 = (((v10.wrapping_add(((a1 as u64))) as u64)) as *const u32).read_unaligned();
		if ((v13 == 2u32)) {
			v19 = (((v10.wrapping_add(((a1.wrapping_add(4u32) as u64))) as u64)) as *const u32).read_unaligned();
			v20 = ied0998a495c700cb(cx, fp.wrapping_add(10240), v1, a0, v19);
			v36 = v20;
			break 'b3;
		} else {
			v25 = (((v10.wrapping_add(((a1.wrapping_add(8u32) as u64))) as u64)) as *const u32).read_unaligned();
			v26 = (v25 as u64);
			v30 = (((v10.wrapping_add(((a1.wrapping_add(12u32) as u64))) as u64)) as *const u32).read_unaligned();
			v34 = (((v26 | (((v30 as u64)).wrapping_shl(32u64 as u32)))) as i64);
			v36 = v34;
			break 'b3;
		}
	}
	return v36;
}

/// `probe_order`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i5a003aa91cfe087e(cx: &Cx, fp: *mut u8, k: R<1>, a0: R<2>, a1: R<2>) {
	let mut v6: R<1>;
	let mut v12: R<1>;
	let mut v28: R<2>;
	let mut v29: R<2>;
	let mut v30: R<2>;
	let mut v32: R<2>;
	let mut v34: R<1>;
	let mut v35: R<1>;
	let mut v39: R<1>;
	let mut v40: R<1>;
	let mut v44: R<1>;
	let mut v45: R<2>;
	let mut v48: R<2>;
	let mut v51: R<1>;
	let mut v58: R<1>;
	let mut v59: R<1>;
	let mut v60: bool;
	let mut v64: R<2>;
	let mut v67: R<1>;
	let mut v71: R<1>;
	let mut v94: R<1>;
	let mut v95: R<1>;
	let mut v74: R<1>;
	let mut v75: R<1>;
	let mut v96: bool;
	let mut v77: R<1>;
	let mut v78: R<1>;
	let mut v82: R<1>;
	let mut v83: R<1>;
	let mut v84: R<1>;
	let mut v85: R<1>;
	let mut v86: R<2>;
	let mut v87: R<1>;
	let mut v90: R<1>;
	let mut v91: R<1>;
	let mut v92: bool;
	let mut v98: R<1>;
	let mut v99: R<1>;
	let mut v100: R<1>;
	let mut v101: bool;
	let mut v123: R<1>;
	let mut v124: R<1>;
	let mut v172: R<1>;
	let mut v173: u32;
	let mut v174: R<2>;
	let mut v168: R<1>;
	let mut v108: R<2>;
	let mut v109: R<2>;
	let mut v111: R<1>;
	let mut v114: R<1>;
	let mut v125: bool;
	let mut v175: bool;
	let mut v169: R<1>;
	let mut v170: bool;
	let mut v115: R<1>;
	let mut v116: R<1>;
	let mut v117: bool;
	let mut v141: R<1>;
	let mut v142: R<1>;
	let mut v143: R<1>;
	let mut v144: bool;
	let mut v192: R<1>;
	let mut v193: R<1>;
	let mut v194: bool;
	let mut v177: R<2>;
	let mut v328: R<1>;
	let mut v329: R<1>;
	let mut v330: R<1>;
	let mut v120: R<1>;
	let mut v151: R<2>;
	let mut v152: R<2>;
	let mut v154: R<1>;
	let mut v157: R<1>;
	let mut v128: R<1>;
	let mut v129: R<1>;
	let mut v133: R<1>;
	let mut v134: R<1>;
	let mut v136: R<1>;
	let mut v137: R<1>;
	let mut v139: R<1>;
	let mut v197: R<2>;
	let mut v201: R<2>;
	let mut v180: R<2>;
	let mut v183: R<1>;
	let mut v187: R<1>;
	let mut v189: R<1>;
	let mut v207: R<1>;
	let mut v208: R<1>;
	let mut v209: R<1>;
	let mut v210: R<1>;
	let mut v331: bool;
	let mut v158: R<1>;
	let mut v159: R<1>;
	let mut v160: bool;
	let mut v204: u32;
	let mut v211: bool;
	let mut v334: R<1>;
	let mut v335: R<1>;
	let mut v336: bool;
	let mut v360: R<1>;
	let mut v361: R<1>;
	let mut v163: R<1>;
	let mut v216: R<1>;
	let mut v217: R<1>;
	let mut v218: bool;
	let mut v213: R<1>;
	let mut v340: R<1>;
	let mut v341: R<1>;
	let mut v342: R<2>;
	let mut v343: R<1>;
	let mut v348: R<1>;
	let mut v349: R<1>;
	let mut v351: R<1>;
	let mut v352: R<1>;
	let mut v353: R<1>;
	let mut v355: R<1>;
	let mut v356: R<1>;
	let mut v357: R<1>;
	let mut v362: bool;
	let mut v224: R<1>;
	let mut v226: R<1>;
	let mut v227: R<1>;
	let mut v228: R<1>;
	let mut v229: bool;
	let mut v369: R<1>;
	let mut v370: R<1>;
	let mut v371: R<1>;
	let mut v372: bool;
	let mut v232: R<2>;
	let mut v233: R<1>;
	let mut v238: R<1>;
	let mut v239: R<1>;
	let mut v241: R<1>;
	let mut v244: R<1>;
	let mut v256: R<1>;
	let mut v257: R<1>;
	let mut v258: bool;
	let mut v375: R<1>;
	let mut v376: R<2>;
	let mut v377: R<1>;
	let mut v382: R<1>;
	let mut v383: R<1>;
	let mut v385: R<1>;
	let mut v388: R<1>;
	let mut v245: R<1>;
	let mut v246: R<1>;
	let mut v247: R<1>;
	let mut v248: R<1>;
	let mut v249: R<1>;
	let mut v250: bool;
	let mut v261: R<1>;
	let mut v262: R<1>;
	let mut v271: R<1>;
	let mut v272: R<1>;
	let mut v265: R<1>;
	let mut v389: R<1>;
	let mut v390: R<1>;
	let mut v391: bool;
	let mut v252: R<1>;
	let mut v273: bool;
	let mut v394: R<1>;
	let mut v395: R<1>;
	let mut v275: R<1>;
	let mut v276: R<1>;
	let mut v277: R<1>;
	let mut v281: R<1>;
	let mut v285: R<1>;
	let mut v286: R<1>;
	let mut v287: bool;
	let mut v294: R<1>;
	let mut v295: R<1>;
	let mut v291: R<1>;
	let mut v296: bool;
	let mut v298: R<1>;
	let mut v299: R<1>;
	let mut v300: R<1>;
	let mut v301: bool;
	let mut v304: R<1>;
	let mut v305: R<2>;
	let mut v306: R<1>;
	let mut v311: R<1>;
	let mut v312: R<1>;
	let mut v314: R<1>;
	let mut v317: R<1>;
	let mut v318: R<1>;
	let mut v319: R<1>;
	let mut v320: bool;
	let mut v323: R<1>;
	'b4: {
		v6 = k;
		v12 = R([vdupq_n_u32(0); 1]);
		v28 = add64(a0, splat64(184u64 as u64));
		v29 = lda_u64(v28, v6);
		v30 = a1;
		v32 = sub64(v30, v29);
		v34 = lo::<1, 2>(({ let w0 = l64(v32); let w1 = l64(splat64((1i64 as i64) as u64)); r64(core::array::from_fn(|j| ((((w0[j] as i64)) / ((w1[j] as i64))) as u64))) }));
		v35 = add_r(v34, splat(40u32 as u32));
		v39 = lda_u32_o(add64(v29, cat_w(add_r(v35, splat(4u32 as u32)), R([vdupq_n_u32(0); 1]))), v6);
		v40 = add_r(v34, splat(56u32 as u32));
		v44 = lda_u32_o(add64(v29, cat_w(add_r(v40, splat(4u32 as u32)), R([vdupq_n_u32(0); 1]))), v6);
		v45 = add64(a0, splat64(340u64 as u64));
		v48 = cat_w(and_r(v35, splat(((!3u32)) as u32)), R([vdupq_n_u32(0); 1]));
		v51 = lda_u32_o(add64(v29, cat_w(v35, R([vdupq_n_u32(0); 1]))), v6);
		sta_u32(v45, v6, (lo::<1, 2>(add64(v48, mul64(sx64(v51), splat64((4i64 as i64) as u64))))));
		v58 = cne_r(v44, splat(0u32 as u32));
		v59 = and_r(v6, v58);
		v60 = any(&v59);
		if v60 {
			v64 = cat_w(and_r(v40, splat(((!7u32)) as u32)), R([vdupq_n_u32(0); 1]));
			v67 = lda_u32_o(add64(v29, cat_w(v40, R([vdupq_n_u32(0); 1]))), v59);
			v71 = lo::<1, 2>(add64(v64, mul64(sx64(v67), splat64((8i64 as i64) as u64))));
			(v94, v95) = (v59, splat(0u32 as u32));
			'l3: loop {
				'b11: {
					v96 = any(&v94);
					if v96 {
						'b14: {
							v98 = clt_r(v95, v44);
							v99 = v98;
							v100 = and_r(v94, v99);
							v101 = any(&v100);
							if v101 {
								v108 = lda_u64(add64(v29, cat_w(add_r(v71, mul_r(splat(8u32 as u32), v95)), R([vdupq_n_u32(0); 1]))), v100);
								v109 = i6fe75966d662e33c(cx, fp.wrapping_add(4608), v100, a0, 0u32);
								v111 = bsl_r(v100, lt64s(v108, v109), v98);
								v114 = v111;
								break 'b14;
							} else {
								v114 = v98;
								break 'b14;
							}
						}
						v115 = v114;
						v116 = and_r(v94, v115);
						v117 = any(&v116);
						if v117 {
							v120 = bsl_r(v116, add_r(v95, splat(1u32 as u32)), v95);
							(v94, v95) = (v116, v120);
							continue 'l3;
						} else {
							(v123, v124) = (v59, v95);
							break 'b11;
						}
					} else {
						(v123, v124) = (v59, v95);
						break 'b11;
					}
				}
				'l11: loop {
					'b25: {
						v125 = any(&v123);
						if v125 {
							'b30: {
								v141 = clt_r(v124, v44);
								v142 = v141;
								v143 = and_r(v123, v142);
								v144 = any(&v143);
								if v144 {
									v151 = lda_u64(add64(v29, cat_w(add_r(v71, mul_r(splat(8u32 as u32), v124)), R([vdupq_n_u32(0); 1]))), v143);
									v152 = i6fe75966d662e33c(cx, fp.wrapping_add(4608), v143, a0, 0u32);
									v154 = bsl_r(v143, eq64(v151, v152), v141);
									v157 = v154;
									break 'b30;
								} else {
									v157 = v141;
									break 'b30;
								}
							}
							v158 = v157;
							v159 = and_r(v123, v158);
							v160 = any(&v159);
							if v160 {
								v163 = bsl_r(v159, add_r(v124, splat(1u32 as u32)), v124);
								(v123, v124) = (v159, v163);
								continue 'l11;
							} else {
								break 'b25;
							}
						} else {
							break 'b25;
						}
					}
					v128 = cgt_r(v95, splat(0u32 as u32));
					v129 = bic_r(v59, v128);
					v133 = bsl_r(v59, mul_r(bsl_r(v129, splat(0u32 as u32), sub_r(v95, splat(1u32 as u32))), splat(64u32 as u32)), splat(0u32 as u32));
					v134 = mul_r(v124, splat(64u32 as u32));
					v136 = clt_r(v134, v39);
					v137 = bic_r(v59, v136);
					v139 = bsl_r(v59, bsl_r(v137, v39, v134), v39);
					(v74, v75) = (v139, v133);
					break 'b4;
				}
			}
		} else {
			(v74, v75) = (v39, splat(0u32 as u32));
			break 'b4;
		}
	}
	'b13: {
		v77 = lda_u32_o(add64(a1, splat64(0u64 as u64)), v6);
		v78 = add_r(v34, splat(72u32 as u32));
		v82 = lda_u32_o(add64(v29, cat_w(add_r(v78, splat(4u32 as u32)), R([vdupq_n_u32(0); 1]))), v6);
		v83 = cne_r(v82, splat(0u32 as u32));
		v84 = v83;
		v85 = and_r(v6, v84);
		v86 = add64(a0, splat64(304u64 as u64));
		v87 = lda_u32(v86, v85);
		v90 = and_r(v83, cge_r(v87, v77));
		v91 = and_r(v6, v90);
		v92 = any(&v91);
		if v92 {
			(v172, v173, v174) = (v91, 0u32, splat64(2685821657736338717u64 as u64));
			'l12: loop {
				'b28: {
					v175 = any(&v172);
					if v175 {
						v192 = clt_r(splat(v173 as u32), v77);
						v193 = and_r(v172, v192);
						v194 = any(&v193);
						if v194 {
							v197 = i6fe75966d662e33c(cx, fp.wrapping_add(4608), v193, a0, v173);
							v201 = bsl_w(v193, mul64(eor_r(v174, v197), splat64(15485907386658061715u64 as u64)), v174);
							if v194 {
								v204 = v173.wrapping_add(1u32);
								(v172, v173, v174) = (v193, v204, v201);
								continue 'l12;
							} else {
								v177 = v201;
								break 'b28;
							}
						} else {
							v177 = v174;
							break 'b28;
						}
					} else {
						v177 = v174;
						break 'b28;
					}
				}
				v180 = cat_w(and_r(v78, splat(((!0u32)) as u32)), R([vdupq_n_u32(0); 1]));
				v183 = lda_u32_o(add64(v29, cat_w(v78, R([vdupq_n_u32(0); 1]))), v91);
				v187 = lo::<1, 2>(add64(v180, mul64(sx64(v183), splat64((1i64 as i64) as u64))));
				v189 = lo::<1, 2>(shr64(v177, (56u64 as u32) % 64));
				(v207, v208, v209, v210) = (v91, v75, v74, v12);
				'l33: loop {
					'b45: {
						v211 = any(&v207);
						if v211 {
							v216 = clt_r(v208, v74);
							v217 = and_r(v207, v216);
							v218 = any(&v217);
							if v218 {
								'b55: {
									v224 = lda_u8(add64(v29, cat_w(add_r(v187, v208), R([vdupq_n_u32(0); 1]))), v217);
									v226 = ceq_r(v224, v189);
									v227 = v226;
									v228 = and_r(v217, v227);
									v229 = any(&v228);
									if v229 {
										v232 = lda_u64(v28, v228);
										v233 = lda_u32(v45, v228);
										v238 = lda_u32(add64(v232, cat_w(add_r(v233, mul_r(splat(4u32 as u32), v208)), R([vdupq_n_u32(0); 1]))), v228);
										v239 = i369694e8aa937423(cx, fp.wrapping_add(6144), v228, a0, v28, v238, v77);
										v241 = bsl_r(v228, ceq_r(v239, splat((0i64 as i32) as u32)), v226);
										v244 = v241;
										break 'b55;
									} else {
										v244 = v226;
										break 'b55;
									}
								}
								v245 = v244;
								v246 = and_r(v217, v245);
								v247 = bsl_r(v246, v208, v209);
								v248 = orr_r(v210, v246);
								v249 = bic_r(v217, v248);
								v250 = any(&v249);
								if v250 {
									v252 = add_r(v208, splat(1u32 as u32));
									(v207, v208, v209, v210) = (v249, v252, v247, v248);
									continue 'l33;
								} else {
									v213 = v247;
									break 'b45;
								}
							} else {
								v213 = v209;
								break 'b45;
							}
						} else {
							v213 = v209;
							break 'b45;
						}
					}
					if v92 {
						'b62: {
							v256 = clt_r(v213, v74);
							v257 = and_r(v91, v256);
							v258 = any(&v257);
							if v258 {
								v261 = add_r(v213, splat(1u32 as u32));
								v262 = bsl_r(v257, v261, v213);
								(v271, v272) = (v257, v262);
								'l61: loop {
									'b69: {
										v273 = any(&v271);
										if v273 {
											v275 = clt_r(v272, v74);
											v276 = v275;
											v277 = and_r(v271, v276);
											v281 = lda_u8(add64(v29, cat_w(add_r(v187, v272), R([vdupq_n_u32(0); 1]))), v277);
											v285 = and_r(v275, ceq_r(v281, v189));
											v286 = and_r(v271, v285);
											v287 = any(&v286);
											if v287 {
												v291 = bsl_r(v286, add_r(v272, splat(1u32 as u32)), v272);
												(v271, v272) = (v286, v291);
												continue 'l61;
											} else {
												(v294, v295) = (v257, v272);
												break 'b69;
											}
										} else {
											(v294, v295) = (v257, v272);
											break 'b69;
										}
									}
									'l69: loop {
										v296 = any(&v294);
										if v296 {
											'b74: {
												v298 = cgt_r(v295, v261);
												v299 = v298;
												v300 = and_r(v294, v299);
												v301 = any(&v300);
												if v301 {
													v304 = sub_r(v295, splat(1u32 as u32));
													v305 = lda_u64(v28, v300);
													v306 = lda_u32(v45, v300);
													v311 = lda_u32(add64(v305, cat_w(add_r(v306, mul_r(splat(4u32 as u32), v304)), R([vdupq_n_u32(0); 1]))), v300);
													v312 = i369694e8aa937423(cx, fp.wrapping_add(6144), v300, a0, v28, v311, v77);
													v314 = bsl_r(v300, cne_r(v312, splat((0i64 as i32) as u32)), v298);
													v317 = v314;
													break 'b74;
												} else {
													v317 = v298;
													break 'b74;
												}
											}
											v318 = v317;
											v319 = and_r(v294, v318);
											v320 = any(&v319);
											if v320 {
												v323 = bsl_r(v319, sub_r(v295, splat(1u32 as u32)), v295);
												(v294, v295) = (v319, v323);
												continue 'l69;
											} else {
												v265 = v295;
												break 'b62;
											}
										} else {
											v265 = v295;
											break 'b62;
										}
									}
								}
							} else {
								v265 = v213;
								break 'b62;
							}
						}
						sta_u32(add64(a0, splat64(328u64 as u64)), v91, v213);
						sta_u32(add64(a0, splat64(332u64 as u64)), v91, v265);
						v168 = v91;
						break 'b13;
					} else {
						v168 = v12;
						break 'b13;
					}
				}
			}
		} else {
			v168 = v12;
			break 'b13;
		}
	}
	v169 = bic_r(v6, v168);
	v170 = any(&v169);
	if v170 {
		(v328, v329, v330) = (v169, v75, v74);
		'l29: loop {
			'b42: {
				v331 = any(&v328);
				if v331 {
					v334 = clt_r(v329, v330);
					v335 = and_r(v328, v334);
					v336 = any(&v335);
					if v336 {
						v340 = R(core::array::from_fn::<_, 1, _>(|r| vshlq_u32(add_r(v329, v330).0[r], vdupq_n_s32(-1))));
						v341 = lda_u32(v86, v335);
						v342 = lda_u64(v28, v335);
						v343 = lda_u32(v45, v335);
						v348 = lda_u32(add64(v342, cat_w(add_r(v343, mul_r(splat(4u32 as u32), v340)), R([vdupq_n_u32(0); 1]))), v335);
						v349 = i369694e8aa937423(cx, fp.wrapping_add(6144), v335, a0, v28, v348, v341);
						v351 = R(core::array::from_fn::<_, 1, _>(|r| vcltq_s32(vreinterpretq_s32_u32(v349.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r]))));
						v352 = and_r(v335, v351);
						v353 = bic_r(v335, v351);
						v355 = bsl_r(v352, add_r(v340, splat(1u32 as u32)), v329);
						v356 = bsl_r(v353, v340, v330);
						v357 = bic_r(v335, v168);
						(v328, v329, v330) = (v357, v355, v356);
						continue 'l29;
					} else {
						(v360, v361) = (v169, v329);
						break 'b42;
					}
				} else {
					(v360, v361) = (v169, v329);
					break 'b42;
				}
			}
			'l42: loop {
				'b54: {
					v362 = any(&v360);
					if v362 {
						'b58: {
							v369 = clt_r(v361, v39);
							v370 = v369;
							v371 = and_r(v360, v370);
							v372 = any(&v371);
							if v372 {
								v375 = lda_u32(v86, v371);
								v376 = lda_u64(v28, v371);
								v377 = lda_u32(v45, v371);
								v382 = lda_u32(add64(v376, cat_w(add_r(v377, mul_r(splat(4u32 as u32), v361)), R([vdupq_n_u32(0); 1]))), v371);
								v383 = i369694e8aa937423(cx, fp.wrapping_add(6144), v371, a0, v28, v382, v375);
								v385 = bsl_r(v371, ceq_r(v383, splat((0i64 as i32) as u32)), v369);
								v388 = v385;
								break 'b58;
							} else {
								v388 = v369;
								break 'b58;
							}
						}
						v389 = v388;
						v390 = and_r(v360, v389);
						v391 = any(&v390);
						if v391 {
							v394 = bsl_r(v390, add_r(v361, splat(1u32 as u32)), v361);
							v395 = bic_r(v390, v168);
							(v360, v361) = (v395, v394);
							continue 'l42;
						} else {
							break 'b54;
						}
					} else {
						break 'b54;
					}
				}
				sta_u32(add64(a0, splat64(328u64 as u64)), v169, v329);
				sta_u32(add64(a0, splat64(332u64 as u64)), v169, v361);
				return ;
			}
		}
	} else {
		return ;
	}
}

/// `runs_first`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i5a356d9d718bd6ab(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: R<1>) -> R<1> {
	let mut v2: R<1>;
	let mut v9: u64;
	let mut v11: u64;
	let mut v13: u64;
	let mut v14: R<1>;
	let mut v19: R<1>;
	let mut v23: R<1>;
	v2 = k;
	v9 = (((a0.wrapping_add(616u64) as u64)) as *const u64).read_unaligned();
	v11 = a0.wrapping_add(((v9 as u64)));
	v13 = (((a0.wrapping_add(608u64) as u64)) as *const u64).read_unaligned();
	v14 = mul_r(splat(4u32 as u32), a1);
	v19 = ldg_u32_o((0u64.wrapping_add((v13 as u64)).wrapping_add((a0 as u64))) as *const u8, ix_on(v2, v14), 1);
	v23 = { let a = at(0u64.wrapping_add((v11 as u64)), v19, 4); let xs = [0; 16]; let ys = [0; 16]; let b = bits(&v2); let mut o = [0; 16]; for j in 0..16 { if b >> j & 1 != 0 { o[j] = AtomicU32::from_ptr(a[j] as *mut u32).load(Relaxed) as _; } } regs1(o) };
	return ceq_r(v23, add_r(a1, splat(1u32 as u32)));
}

/// `clif_t_ld`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i5a3e46525b6350b0(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: R<1>, a2: u32, a3: u32) -> R<2> {
	let mut v2: R<1>;
	let mut v9: R<2>;
	let mut v12: R<2>;
	let mut v19: R<2>;
	let mut v16: u32;
	let mut v21: u64;
	let mut v27: u64;
	let mut v25: u64;
	let mut v28: R<2>;
	'b3: {
		v2 = k;
		v9 = cat_w(a1, R([vdupq_n_u32(0); 1]));
		v12 = i922f5364bad5fde4(cx, fp.wrapping_add(2048), v2, a0, add64(v9, splat64(((a2 as u64)) as u64)), a3);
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

/// `wv_run_walk`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i5a5953bfa953bca2(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: R<1>, a2: R<1>, a3: bool, a4: u64, a5: R<1>, a6: u32) -> R<1> {
	let mut v3: R<1>;
	let mut v24: u64;
	let mut v26: u32;
	let mut v27: u64;
	let mut v28: u64;
	let mut v30: u64;
	let mut v31: u32;
	let mut v32: bool;
	let mut v34: u64;
	let mut v35: u32;
	let mut v36: bool;
	let mut v39: bool;
	let mut v41: u64;
	let mut v42: u32;
	let mut v43: bool;
	let mut v46: bool;
	let mut v58: R<1>;
	let mut v49: R<2>;
	let mut v190: u64;
	let mut v51: R<1>;
	let mut v53: R<1>;
	let mut v54: R<1>;
	let mut v55: R<1>;
	let mut v56: bool;
	let mut v60: u64;
	let mut v62: u64;
	let mut v63: u64;
	let mut v64: u32;
	let mut v65: R<1>;
	let mut v69: R<1>;
	let mut v70: R<2>;
	let mut v72: R<1>;
	let mut v73: R<1>;
	let mut v74: u64;
	let mut v77: R<1>;
	let mut v80: R<1>;
	let mut v81: R<1>;
	let mut v82: R<1>;
	let mut v83: R<1>;
	let mut v84: R<1>;
	let mut v85: bool;
	let mut v94: R<1>;
	let mut v95: R<1>;
	let mut v96: bool;
	let mut v87: R<1>;
	let mut v88: R<1>;
	let mut v89: R<1>;
	let mut v99: R<1>;
	let mut v100: R<1>;
	let mut v101: R<1>;
	let mut v102: R<1>;
	let mut v103: bool;
	let mut v90: R<1>;
	let mut v91: R<1>;
	let mut v125: R<1>;
	let mut v110: R<2>;
	let mut v111: R<1>;
	let mut v116: R<1>;
	let mut v118: R<1>;
	let mut v119: R<1>;
	let mut v120: R<1>;
	let mut v121: R<1>;
	let mut v122: bool;
	let mut v129: u32;
	let mut v130: bool;
	let mut v133: R<1>;
	let mut v134: R<1>;
	let mut v135: R<1>;
	let mut v139: u64;
	let mut v140: u32;
	let mut v142: R<1>;
	let mut v145: R<1>;
	let mut v136: R<1>;
	let mut v137: bool;
	let mut v146: R<1>;
	let mut v147: R<1>;
	let mut v148: bool;
	let mut v183: R<1>;
	let mut v184: R<1>;
	let mut v187: R<1>;
	let mut v150: R<2>;
	let mut v153: R<1>;
	let mut v156: R<1>;
	let mut v157: R<1>;
	let mut v158: R<1>;
	let mut v159: R<1>;
	let mut v160: R<1>;
	let mut v161: R<1>;
	let mut v162: bool;
	let mut v164: R<1>;
	let mut v166: R<1>;
	let mut v167: R<1>;
	let mut v168: R<1>;
	let mut v169: R<1>;
	let mut v170: R<1>;
	let mut v171: bool;
	let mut v175: R<1>;
	let mut v176: R<1>;
	let mut v179: R<1>;
	let mut v180: R<1>;
	'b3: {
		v3 = k;
		v24 = (((a0.wrapping_add(224u64) as u64)) as *const u64).read_unaligned();
		v26 = (((a0.wrapping_add(256u64) as u64)) as *const u32).read_unaligned();
		v27 = a0.wrapping_add(208u64);
		v28 = (fp as u64).wrapping_add(13824);
		core::ptr::copy((v27 as u64) as *const u8, (v28 as u64) as *mut u8, 56);
		v30 = (fp as u64).wrapping_add(13876);
		v31 = (((v30 as u64)) as *const u32).read_unaligned();
		v32 = (v31 == 2u32);
		if v32 {
			v34 = (fp as u64).wrapping_add(13868);
			v35 = (((v34 as u64)) as *const u32).read_unaligned();
			v36 = (v35 == 1u32);
			v39 = v36;
			break 'b3;
		} else {
			v39 = v32;
			break 'b3;
		}
	}
	'b6: {
		if v39 {
			v41 = (fp as u64).wrapping_add(13864);
			v42 = (((v41 as u64)) as *const u32).read_unaligned();
			v43 = (v42 != 0u32);
			v46 = v43;
			break 'b6;
		} else {
			v46 = v39;
			break 'b6;
		}
	}
	'b9: {
		if v46 {
			v58 = splat(a6 as u32);
			break 'b9;
		} else {
			v49 = fla((fp as u64).wrapping_add(10752), 4);
			v190 = (fp as u64).wrapping_add(10752);
			{ let v = splat(0u32 as u32); { let o: R<1> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(10752)).wrapping_add(0) as *const u32).add(16 * r)))); let w: R<1> = bsl_r(v3, v, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(10752)).wrapping_add(0) as *mut u32).add(16 * r), w.0[r]); } } }
			v51 = ie12feee1ed433a53(cx, fp.wrapping_add(13824), v3, splat64(a0 as u64), a1, a2, v190);
			v53 = ceq_r(v51, splat(4294967295u32 as u32));
			v54 = and_r(v3, v53);
			v55 = bic_r(v3, v54);
			v56 = any(&v55);
			if v56 {
				v60 = (fp as u64).wrapping_add(19456);
				core::ptr::copy((v27 as u64) as *const u8, (v60 as u64) as *mut u8, 56);
				v62 = (((v60 as u64)) as *const u64).read_unaligned();
				v63 = (fp as u64).wrapping_add(19488);
				v64 = (((v63 as u64)) as *const u32).read_unaligned();
				v65 = add_r(splat(v64 as u32), a2);
				v69 = R(core::array::from_fn::<_, 1, _>(|r| gather_u32((0u64.wrapping_add((v62 as u64))) as *const u32, v65.0[r], v55.0[r])));
				v70 = i0e7f2b95da9d3bd5(cx, fp.wrapping_add(22016), v55, a0, v69);
				v72 = lda_u32(add64(v70, splat64(344u64 as u64)), v55);
				v73 = sub_r(v72, splat(1u32 as u32));
				v74 = i328004bd387bf448(cx, fp.wrapping_add(13824), v55, a0);
				v77 = ldg_u32_o((0u64.wrapping_add((v24 as u64))) as *const u8, ix_on(v55, v51), 1);
				(v80, v81, v82, v83, v84) = (v55, v77, v54, splat(a6 as u32), splat(a6 as u32));
				'l12: loop {
					'b17: {
						v85 = any(&v80);
						if v85 {
							v94 = cne_r(v81, splat(0u32 as u32));
							v95 = and_r(v80, v94);
							v96 = any(&v95);
							if v96 {
								'b22: {
									v99 = sub_r(v81, splat(1u32 as u32));
									v100 = iabffb07e5dedc96e(cx, fp.wrapping_add(13824), v95, splat64(a0 as u64), a1, v70, v99);
									v101 = v100;
									v102 = and_r(v95, v101);
									v103 = any(&v102);
									if v103 {
										if ((v74 != 0u64)) {
											{ let b = bits(&v102); let x = (1u32 as u32); let o = if b == 0 { 0 } else { AtomicU32::from_ptr((v74.wrapping_add(4u64) as u64) as *mut u32).fetch_add(x.wrapping_mul(b.count_ones()), Relaxed) }; regs1(core::array::from_fn(|j| o.wrapping_add(x.wrapping_mul((b & ((1u32 << j) - 1)).count_ones())))) };
											break 'b22;
										} else {
											break 'b22;
										}
									} else {
										break 'b22;
									}
								}
								'b27: {
									v110 = lda_u64(add64(v70, splat64(600u64 as u64)), v95);
									v111 = mul_r(splat(4u32 as u32), v99);
									v116 = lda_u32(add64(v70, add64(v110, cat_w(v111, R([vdupq_n_u32(0); 1])))), v95);
									v118 = R(core::array::from_fn::<_, 1, _>(|r| vcleq_s32(vreinterpretq_s32_u32(v116.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r]))));
									v119 = and_r(v95, v118);
									v120 = bic_r(v95, v119);
									v121 = bic_r(v120, v82);
									v122 = any(&v121);
									if v122 {
										'b28: {
											core::ptr::copy((v27 as u64) as *const u8, (v28 as u64) as *mut u8, 56);
											v129 = (((v30 as u64)) as *const u32).read_unaligned();
											v130 = (v129 == 4u32);
											if v130 {
												v139 = (fp as u64).wrapping_add(13868);
												v140 = (((v139 as u64)) as *const u32).read_unaligned();
												v142 = bsl_r(v121, splat(if ((v140 == 1u32)) { u32::MAX } else { 0 }), splat(if v130 { u32::MAX } else { 0 }));
												v145 = v142;
												break 'b28;
											} else {
												v145 = splat(if v130 { u32::MAX } else { 0 });
												break 'b28;
											}
										}
										'b33: {
											v146 = v145;
											v147 = and_r(v121, v146);
											v148 = any(&v147);
											if v148 {
												v150 = ibf86343aaae0c354(cx, fp.wrapping_add(13824), v147, v70, v99, v73);
												v153 = bsl_r(v147, lt64s(splat64(((v26 as i64)) as u64), v150), v145);
												v156 = v153;
												break 'b33;
											} else {
												v156 = v145;
												break 'b33;
											}
										}
										v157 = v156;
										v158 = and_r(v121, v157);
										v159 = orr_r(v119, v158);
										v160 = bic_r(v121, v159);
										v161 = bic_r(v160, v82);
										v162 = any(&v161);
										if v162 {
											v164 = if2ea972a673051d9(cx, fp.wrapping_add(13824), v161, splat64(a0 as u64), a1, v70, v99);
											v166 = ceq_r(v164, R([vdupq_n_u32(0); 1]));
											v167 = and_r(v161, v166);
											v168 = orr_r(v159, v167);
											v169 = bic_r(v161, v168);
											v170 = bic_r(v169, v82);
											v171 = any(&v170);
											if v171 {
												v175 = icfe50f89e5c1c05f(cx, fp.wrapping_add(13824), v170, splat64(a0 as u64), a1, orr_r(v99, splat(2147483648u32 as u32)), splat((1i64 as i32) as u32), a4, a5, v83);
												v176 = bsl_r(v170, v175, v83);
												if a3 {
													v179 = bsl_r(v170, v175, v84);
													v180 = orr_r(v82, v170);
													(v133, v134, v135) = (v180, v176, v179);
													break 'b27;
												} else {
													(v133, v134, v135) = (v82, v176, v84);
													break 'b27;
												}
											} else {
												(v133, v134, v135) = (v82, v83, v84);
												break 'b27;
											}
										} else {
											(v133, v134, v135) = (v82, v83, v84);
											break 'b27;
										}
									} else {
										(v133, v134, v135) = (v82, v83, v84);
										break 'b27;
									}
								}
								v136 = bic_r(v95, v133);
								v137 = any(&v136);
								if v137 {
									v183 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((fp as u64).wrapping_add(10752)).wrapping_add(0) as *const u32).add(16 * r))));
									v184 = add_r(v183, v111);
									v187 = ld_u32((0u64.wrapping_add((v24 as u64))) as *const u8, ix_on(v136, v184), 1);
									(v80, v81, v82, v83, v84) = (v136, v187, v133, v134, v135);
									continue 'l12;
								} else {
									(v87, v88, v89) = (v133, v134, v135);
									break 'b17;
								}
							} else {
								(v87, v88, v89) = (v82, v83, v84);
								break 'b17;
							}
						} else {
							(v87, v88, v89) = (v82, v83, v84);
							break 'b17;
						}
					}
					v90 = bic_r(v55, v87);
					v91 = bsl_r(v90, v88, v89);
					v58 = v91;
					break 'b9;
				}
			} else {
				v58 = splat(a6 as u32);
				break 'b9;
			}
		}
	}
	return v58;
}

/// `own_bloom_hash`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i5a5f2d7dc01a7931(cx: &Cx, fp: *mut u8, k: R<1>, a0: R<2>, a1: R<2>, a2: R<1>, a3: R<1>) -> R<2> {
	let mut v2: R<1>;
	let mut v15: R<1>;
	let mut v19: R<1>;
	let mut v20: R<1>;
	let mut v24: R<1>;
	let mut v26: R<2>;
	let mut v28: R<1>;
	let mut v29: R<1>;
	let mut v30: bool;
	let mut v38: R<1>;
	let mut v39: u32;
	let mut v40: R<2>;
	let mut v34: R<2>;
	let mut v41: bool;
	let mut v36: R<2>;
	let mut v49: R<1>;
	let mut v50: R<1>;
	let mut v51: bool;
	let mut v43: R<2>;
	let mut v57: R<1>;
	let mut v59: R<2>;
	let mut v61: R<2>;
	let mut v62: R<2>;
	let mut v44: R<2>;
	let mut v46: R<2>;
	let mut v65: u32;
	'b4: {
		v2 = k;
		v15 = add_r(splat(64u32 as u32), mul_r(a2, splat(16u32 as u32)));
		v19 = lda_u32_o(add64(a1, cat_w(add_r(v15, splat(4u32 as u32)), R([vdupq_n_u32(0); 1]))), v2);
		v20 = add_r(v15, splat(8u32 as u32));
		v24 = lda_u8_o(add64(a1, cat_w(add_r(v20, splat(0u32 as u32)), R([vdupq_n_u32(0); 1]))), v2);
		v26 = i42fb7abbdbcf6dc2(cx, fp.wrapping_add(10240), v2, a0, a3, v24);
		v28 = cgt_r(v19, splat(1u32 as u32));
		v29 = and_r(v2, v28);
		v30 = any(&v29);
		if v30 {
			(v38, v39, v40) = (v29, 0u32, splat64(2611923443488327891u64 as u64));
			'l3: loop {
				'b9: {
					v41 = any(&v38);
					if v41 {
						v49 = clt_r(splat(v39 as u32), v19);
						v50 = and_r(v38, v49);
						v51 = any(&v50);
						if v51 {
							v57 = lda_u8(add64(a1, cat_w(add_r(v20, splat(v39 as u32)), R([vdupq_n_u32(0); 1]))), v50);
							v59 = i42fb7abbdbcf6dc2(cx, fp.wrapping_add(10240), v50, a0, a3, v57);
							v61 = i2648179c3e0138e8(cx, fp.wrapping_add(10240), v50, 0u64, 0u32, v40, v59);
							v62 = bsl_w(v50, v61, v40);
							if v51 {
								v65 = v39.wrapping_add(1u32);
								(v38, v39, v40) = (v50, v65, v62);
								continue 'l3;
							} else {
								v43 = v62;
								break 'b9;
							}
						} else {
							v43 = v40;
							break 'b9;
						}
					} else {
						v43 = v40;
						break 'b9;
					}
				}
				v44 = if6a395c99586fde7(cx, fp.wrapping_add(10240), v29, 0u64, 0u32, v43, 24301u64);
				v46 = bsl_w(v29, v44, v26);
				v34 = v46;
				break 'b4;
			}
		} else {
			v34 = v26;
			break 'b4;
		}
	}
	v36 = ie2749d765c2f2cc3(cx, fp.wrapping_add(10240), v2, 0u64, 0u32, v34);
	return v36;
}

