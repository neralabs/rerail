//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, improper_ctypes_definitions, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use core::arch::aarch64::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::neon::w8::*;
use super::shared::*;

/// `ch_lower`, called.
#[inline(never)]
pub(super) unsafe extern "C" fn i92e104d6b706f4f2(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0: u64, a1: u64, a2_0: uint32x4_t, a2_1: uint32x4_t, a3: u32, a4_0: uint32x4_t, a4_1: uint32x4_t, a5: u64, a6: u32, a7: bool) -> R<2> {
	let k = R([k_0, k_1]);
	let a2 = R([a2_0, a2_1]);
	let a4 = R([a4_0, a4_1]);
	let mut v24: R<2>;
	let mut v34: R<2>;
	let mut v36: u32;
	let mut v42: i64;
	let mut v59: u32;
	let mut v61: u32;
	let mut v63: u32;
	let mut v64: R<2>;
	let mut v66: R<2>;
	let mut v67: R<2>;
	let mut v68: R<2>;
	let mut v69: bool;
	let mut v71: R<4>;
	let mut v72: R<4>;
	let mut v73: R<4>;
	let mut v74: R<2>;
	let mut v76: u32;
	let mut v77: i64;
	let mut v79: u32;
	let mut v80: i64;
	let mut v82: u32;
	let mut v83: i64;
	let mut v84: R<4>;
	let mut v1484: u64;
	let mut v85: R<2>;
	let mut v91: R<2>;
	let mut v92: R<4>;
	let mut v93: R<4>;
	let mut v94: R<2>;
	let mut v95: R<2>;
	let mut v96: R<2>;
	let mut v97: R<2>;
	let mut v98: R<2>;
	let mut v89: R<2>;
	let mut v99: bool;
	let mut v131: R<2>;
	let mut v133: R<2>;
	let mut v134: R<2>;
	let mut v135: bool;
	let mut v101: R<2>;
	let mut v102: R<2>;
	let mut v103: R<2>;
	let mut v104: R<2>;
	let mut v138: R<2>;
	let mut v139: R<4>;
	let mut v140: R<4>;
	let mut v141: R<2>;
	let mut v142: R<4>;
	let mut v143: R<4>;
	let mut v144: R<2>;
	let mut v145: R<2>;
	let mut v146: R<4>;
	let mut v147: R<2>;
	let mut v149: R<2>;
	let mut v150: R<2>;
	let mut v152: R<2>;
	let mut v153: bool;
	let mut v105: R<2>;
	let mut v108: R<2>;
	let mut v109: i64;
	let mut v110: R<2>;
	let mut v111: R<2>;
	let mut v113: R<4>;
	let mut v116: R<2>;
	let mut v118: R<4>;
	let mut v121: R<2>;
	let mut v123: R<4>;
	let mut v124: R<2>;
	let mut v126: R<2>;
	let mut v128: R<4>;
	let mut v157: R<2>;
	let mut v160: R<2>;
	let mut v177: R<2>;
	let mut v161: R<2>;
	let mut v162: R<2>;
	let mut v163: R<2>;
	let mut v164: R<2>;
	let mut v165: R<2>;
	let mut v167: R<2>;
	let mut v168: R<2>;
	let mut v169: bool;
	let mut v179: R<2>;
	let mut v183: R<2>;
	let mut v185: R<4>;
	let mut v186: R<2>;
	let mut v187: R<2>;
	let mut v188: R<2>;
	let mut v189: R<2>;
	let mut v193: R<2>;
	let mut v195: R<4>;
	let mut v196: R<2>;
	let mut v200: R<2>;
	let mut v202: R<4>;
	let mut v204: R<2>;
	let mut v208: R<2>;
	let mut v212: R<2>;
	let mut v216: R<2>;
	let mut v221: R<2>;
	let mut v222: bool;
	let mut v224: R<2>;
	let mut v226: R<2>;
	let mut v227: R<2>;
	let mut v228: bool;
	let mut v171: R<2>;
	let mut v236: R<2>;
	let mut v240: R<2>;
	let mut v244: R<2>;
	let mut v248: R<2>;
	let mut v252: R<2>;
	let mut v256: R<2>;
	let mut v260: R<2>;
	let mut v273: R<2>;
	let mut v274: u32;
	let mut v275: R<2>;
	let mut v276: R<2>;
	let mut v277: R<2>;
	let mut v266: R<2>;
	let mut v267: R<2>;
	let mut v268: R<2>;
	let mut v269: R<2>;
	let mut v231: R<4>;
	let mut v233: R<2>;
	let mut v278: bool;
	let mut v270: R<2>;
	let mut v271: bool;
	let mut v287: R<2>;
	let mut v288: R<2>;
	let mut v289: bool;
	let mut v280: R<2>;
	let mut v281: R<2>;
	let mut v282: R<2>;
	let mut v416: R<2>;
	let mut v417: u32;
	let mut v418: R<4>;
	let mut v419: R<2>;
	let mut v420: R<2>;
	let mut v421: R<2>;
	let mut v422: R<2>;
	let mut v423: R<2>;
	let mut v424: R<2>;
	let mut v293: R<2>;
	let mut v295: R<2>;
	let mut v296: R<2>;
	let mut v297: R<2>;
	let mut v298: R<2>;
	let mut v299: R<2>;
	let mut v300: bool;
	let mut v283: R<2>;
	let mut v284: bool;
	let mut v425: bool;
	let mut v303: R<4>;
	let mut v304: R<4>;
	let mut v305: R<2>;
	let mut v307: u32;
	let mut v308: u32;
	let mut v309: R<2>;
	let mut v311: R<4>;
	let mut v314: R<2>;
	let mut v315: R<2>;
	let mut v316: R<2>;
	let mut v317: bool;
	let mut v320: R<2>;
	let mut v321: R<2>;
	let mut v322: R<2>;
	let mut v402: R<2>;
	let mut v409: R<2>;
	let mut v411: R<2>;
	let mut v434: R<2>;
	let mut v435: R<2>;
	let mut v436: bool;
	let mut v427: R<2>;
	let mut v428: R<2>;
	let mut v429: R<2>;
	let mut v326: R<4>;
	let mut v327: R<2>;
	let mut v329: R<2>;
	let mut v330: R<2>;
	let mut v331: R<2>;
	let mut v332: R<2>;
	let mut v335: R<2>;
	let mut v338: R<2>;
	let mut v339: R<2>;
	let mut v340: bool;
	let mut v343: R<2>;
	let mut v344: R<2>;
	let mut v323: R<2>;
	let mut v324: bool;
	let mut v439: bool;
	let mut v430: R<2>;
	let mut v431: bool;
	let mut v361: R<2>;
	let mut v346: R<2>;
	let mut v347: R<2>;
	let mut v348: R<2>;
	let mut v349: R<2>;
	let mut v350: R<2>;
	let mut v352: R<2>;
	let mut v353: R<2>;
	let mut v354: R<2>;
	let mut v355: R<2>;
	let mut v356: R<2>;
	let mut v357: bool;
	let mut v399: u32;
	let mut v443: R<2>;
	let mut v446: R<2>;
	let mut v1246: R<2>;
	let mut v1247: bool;
	let mut v364: R<2>;
	let mut v367: R<2>;
	let mut v368: R<2>;
	let mut v371: R<2>;
	let mut v374: u32;
	let mut v375: R<2>;
	let mut v380: u32;
	let mut v381: R<2>;
	let mut v383: R<4>;
	let mut v384: R<4>;
	let mut v388: u32;
	let mut v389: R<2>;
	let mut v391: R<4>;
	let mut v392: R<4>;
	let mut v447: R<2>;
	let mut v448: R<2>;
	let mut v449: R<2>;
	let mut v450: R<2>;
	let mut v451: bool;
	let mut v1251: R<2>;
	let mut v1257: R<2>;
	let mut v1263: R<2>;
	let mut v1269: R<2>;
	let mut v1275: R<2>;
	let mut v1281: R<2>;
	let mut v1287: R<2>;
	let mut v1293: R<2>;
	let mut v1297: R<2>;
	let mut v1299: R<2>;
	let mut v1300: R<2>;
	let mut v1303: R<2>;
	let mut v1304: R<2>;
	let mut v453: bool;
	let mut v456: R<2>;
	let mut v1305: R<2>;
	let mut v1306: bool;
	let mut v479: R<2>;
	let mut v477: R<2>;
	let mut v460: R<4>;
	let mut v461: R<2>;
	let mut v462: R<4>;
	let mut v463: R<4>;
	let mut v465: R<4>;
	let mut v466: R<4>;
	let mut v467: R<4>;
	let mut v468: R<4>;
	let mut v469: R<2>;
	let mut v471: R<2>;
	let mut v472: R<2>;
	let mut v473: bool;
	let mut v1309: R<2>;
	let mut v1315: R<2>;
	let mut v1321: R<2>;
	let mut v1327: R<2>;
	let mut v1333: R<2>;
	let mut v1339: R<2>;
	let mut v1345: R<2>;
	let mut v1351: R<2>;
	let mut v1352: u32;
	let mut v1353: R<2>;
	let mut v1354: R<2>;
	let mut v1355: R<2>;
	let mut v480: R<2>;
	let mut v482: R<2>;
	let mut v483: u32;
	let mut v484: R<2>;
	let mut v630: R<4>;
	let mut v1485: u64;
	let mut v632: R<2>;
	let mut v634: R<2>;
	let mut v635: R<2>;
	let mut v636: R<2>;
	let mut v637: R<2>;
	let mut v638: R<2>;
	let mut v639: R<2>;
	let mut v640: R<2>;
	let mut v643: R<2>;
	let mut v644: R<2>;
	let mut v645: R<2>;
	let mut v646: R<2>;
	let mut v1356: bool;
	let mut v485: bool;
	let mut v647: R<2>;
	let mut v648: R<2>;
	let mut v649: bool;
	let mut v1365: R<2>;
	let mut v1366: R<2>;
	let mut v1367: bool;
	let mut v1358: R<2>;
	let mut v1359: R<2>;
	let mut v1360: R<2>;
	let mut v491: R<2>;
	let mut v495: R<2>;
	let mut v496: R<2>;
	let mut v497: bool;
	let mut v487: R<2>;
	let mut v653: R<2>;
	let mut v654: R<2>;
	let mut v655: R<2>;
	let mut v656: R<2>;
	let mut v657: R<2>;
	let mut v658: R<2>;
	let mut v1371: R<2>;
	let mut v1373: R<2>;
	let mut v1374: R<2>;
	let mut v1375: R<2>;
	let mut v1376: R<2>;
	let mut v1377: R<2>;
	let mut v1378: bool;
	let mut v1361: R<2>;
	let mut v1362: bool;
	let mut v500: u64;
	let mut v503: R<2>;
	let mut v504: R<2>;
	let mut v505: R<2>;
	let mut v506: bool;
	let mut v488: R<2>;
	let mut v489: R<2>;
	let mut v524: R<2>;
	let mut v525: u32;
	let mut v526: R<2>;
	let mut v663: R<2>;
	let mut v666: R<2>;
	let mut v659: R<2>;
	let mut v660: bool;
	let mut v1381: R<4>;
	let mut v1382: R<4>;
	let mut v1383: R<2>;
	let mut v1384: R<2>;
	let mut v1386: R<2>;
	let mut v1388: R<2>;
	let mut v1389: R<2>;
	let mut v1390: R<2>;
	let mut v1391: bool;
	let mut v1394: R<2>;
	let mut v1395: R<2>;
	let mut v1396: R<2>;
	let mut v1475: R<2>;
	let mut v1479: R<2>;
	let mut v1481: R<2>;
	let mut v509: R<2>;
	let mut v510: R<2>;
	let mut v511: R<2>;
	let mut v514: R<2>;
	let mut v527: bool;
	let mut v667: R<2>;
	let mut v668: R<2>;
	let mut v670: R<2>;
	let mut v671: R<2>;
	let mut v672: R<2>;
	let mut v673: R<2>;
	let mut v675: R<2>;
	let mut v676: R<2>;
	let mut v679: R<2>;
	let mut v681: R<2>;
	let mut v682: u32;
	let mut v683: R<2>;
	let mut v684: R<2>;
	let mut v685: R<2>;
	let mut v686: R<2>;
	let mut v687: R<2>;
	let mut v1243: u32;
	let mut v1400: R<4>;
	let mut v1401: R<2>;
	let mut v1403: R<2>;
	let mut v1404: R<2>;
	let mut v1405: R<2>;
	let mut v1406: R<2>;
	let mut v1407: R<2>;
	let mut v1408: R<2>;
	let mut v1411: R<2>;
	let mut v1414: R<2>;
	let mut v1415: R<2>;
	let mut v1418: R<2>;
	let mut v1419: R<2>;
	let mut v1420: R<2>;
	let mut v1421: R<2>;
	let mut v1397: R<2>;
	let mut v1398: bool;
	let mut v515: R<2>;
	let mut v516: R<2>;
	let mut v517: R<2>;
	let mut v518: R<2>;
	let mut v519: bool;
	let mut v538: R<2>;
	let mut v541: R<2>;
	let mut v542: R<2>;
	let mut v543: bool;
	let mut v529: R<2>;
	let mut v688: bool;
	let mut v1423: R<2>;
	let mut v1424: R<2>;
	let mut v1425: R<2>;
	let mut v1426: R<2>;
	let mut v1427: R<2>;
	let mut v1429: R<2>;
	let mut v1430: R<2>;
	let mut v1431: R<2>;
	let mut v1432: R<2>;
	let mut v1433: R<2>;
	let mut v1434: bool;
	let mut v1470: u32;
	let mut v521: u32;
	let mut v546: u64;
	let mut v550: R<2>;
	let mut v551: R<2>;
	let mut v552: R<2>;
	let mut v553: R<2>;
	let mut v554: bool;
	let mut v531: R<2>;
	let mut v534: R<2>;
	let mut v535: R<2>;
	let mut v536: bool;
	let mut v699: R<2>;
	let mut v700: R<2>;
	let mut v701: bool;
	let mut v690: R<2>;
	let mut v691: R<2>;
	let mut v692: R<2>;
	let mut v693: R<2>;
	let mut v694: R<2>;
	let mut v1438: R<2>;
	let mut v1440: R<2>;
	let mut v1446: R<2>;
	let mut v1452: R<2>;
	let mut v1454: R<4>;
	let mut v1455: R<4>;
	let mut v1460: R<2>;
	let mut v1462: R<4>;
	let mut v1463: R<4>;
	let mut v557: u32;
	let mut v560: R<2>;
	let mut v561: R<4>;
	let mut v562: R<2>;
	let mut v564: R<2>;
	let mut v567: R<2>;
	let mut v568: R<2>;
	let mut v569: bool;
	let mut v704: R<4>;
	let mut v706: R<2>;
	let mut v708: R<2>;
	let mut v709: R<2>;
	let mut v710: R<2>;
	let mut v711: R<2>;
	let mut v712: R<2>;
	let mut v713: bool;
	let mut v695: R<2>;
	let mut v696: bool;
	let mut v572: R<2>;
	let mut v575: R<2>;
	let mut v576: u32;
	let mut v577: R<2>;
	let mut v716: R<4>;
	let mut v717: R<4>;
	let mut v718: R<2>;
	let mut v720: R<2>;
	let mut v721: R<2>;
	let mut v722: R<2>;
	let mut v723: R<2>;
	let mut v724: R<2>;
	let mut v725: bool;
	let mut v728: R<2>;
	let mut v729: R<2>;
	let mut v730: R<2>;
	let mut v731: R<2>;
	let mut v759: R<2>;
	let mut v760: R<2>;
	let mut v761: bool;
	let mut v578: bool;
	let mut v735: R<2>;
	let mut v736: R<2>;
	let mut v737: R<2>;
	let mut v738: bool;
	let mut v732: R<2>;
	let mut v733: bool;
	let mut v764: R<2>;
	let mut v765: R<2>;
	let mut v768: R<2>;
	let mut v580: bool;
	let mut v741: R<4>;
	let mut v742: R<2>;
	let mut v744: R<2>;
	let mut v747: R<2>;
	let mut v756: u32;
	let mut v769: R<2>;
	let mut v770: bool;
	let mut v584: R<2>;
	let mut v587: R<2>;
	let mut v748: R<2>;
	let mut v749: R<2>;
	let mut v750: R<2>;
	let mut v752: R<2>;
	let mut v753: R<2>;
	let mut v754: R<2>;
	let mut v779: R<2>;
	let mut v780: u32;
	let mut v781: R<2>;
	let mut v774: R<2>;
	let mut v775: R<2>;
	let mut v776: R<2>;
	let mut v777: R<2>;
	let mut v588: R<2>;
	let mut v589: R<2>;
	let mut v590: bool;
	let mut v782: bool;
	let mut v595: u8;
	let mut v596: u32;
	let mut v597: R<2>;
	let mut v598: R<2>;
	let mut v599: R<2>;
	let mut v600: R<2>;
	let mut v601: bool;
	let mut v803: bool;
	let mut v784: R<2>;
	let mut v842: R<2>;
	let mut v843: R<2>;
	let mut v844: R<2>;
	let mut v847: R<2>;
	let mut v848: R<2>;
	let mut v849: R<2>;
	let mut v850: R<2>;
	let mut v851: R<2>;
	let mut v852: R<2>;
	let mut v853: R<2>;
	let mut v855: R<2>;
	let mut v857: R<2>;
	let mut v858: R<2>;
	let mut v860: R<2>;
	let mut v861: R<2>;
	let mut v862: bool;
	let mut v865: R<2>;
	let mut v866: R<2>;
	let mut v867: R<2>;
	let mut v868: R<2>;
	let mut v869: R<2>;
	let mut v604: R<2>;
	let mut v605: R<4>;
	let mut v608: R<4>;
	let mut v807: R<2>;
	let mut v810: R<2>;
	let mut v785: R<2>;
	let mut v787: R<2>;
	let mut v788: R<2>;
	let mut v789: R<2>;
	let mut v790: R<2>;
	let mut v791: R<2>;
	let mut v792: R<2>;
	let mut v794: R<2>;
	let mut v795: R<2>;
	let mut v796: R<2>;
	let mut v797: R<2>;
	let mut v798: R<2>;
	let mut v799: R<2>;
	let mut v800: R<2>;
	let mut v801: R<2>;
	let mut v874: R<2>;
	let mut v877: R<2>;
	let mut v878: R<2>;
	let mut v879: R<2>;
	let mut v880: bool;
	let mut v870: R<2>;
	let mut v871: R<2>;
	let mut v872: bool;
	let mut v609: R<4>;
	let mut v610: u64;
	let mut v614: R<2>;
	let mut v616: R<2>;
	let mut v618: R<2>;
	let mut v621: R<2>;
	let mut v622: R<2>;
	let mut v623: R<2>;
	let mut v624: R<2>;
	let mut v625: bool;
	let mut v811: R<2>;
	let mut v812: R<2>;
	let mut v813: bool;
	let mut v883: R<2>;
	let mut v884: R<2>;
	let mut v885: bool;
	let mut v888: R<2>;
	let mut v918: R<2>;
	let mut v921: R<2>;
	let mut v922: R<2>;
	let mut v923: bool;
	let mut v627: u32;
	let mut v819: u64;
	let mut v820: u32;
	let mut v822: bool;
	let mut v902: R<2>;
	let mut v903: R<2>;
	let mut v904: R<2>;
	let mut v905: bool;
	let mut v908: R<2>;
	let mut v891: R<2>;
	let mut v892: R<2>;
	let mut v893: R<2>;
	let mut v894: R<2>;
	let mut v897: R<2>;
	let mut v898: R<2>;
	let mut v900: R<2>;
	let mut v927: R<2>;
	let mut v928: R<2>;
	let mut v929: bool;
	let mut v932: R<2>;
	let mut v933: R<2>;
	let mut v825: u32;
	let mut v828: R<2>;
	let mut v831: R<2>;
	let mut v911: R<2>;
	let mut v912: R<2>;
	let mut v915: R<2>;
	let mut v909: R<2>;
	let mut v985: R<2>;
	let mut v986: R<2>;
	let mut v988: R<2>;
	let mut v989: R<2>;
	let mut v991: R<2>;
	let mut v992: R<2>;
	let mut v996: R<2>;
	let mut v999: R<2>;
	let mut v935: R<2>;
	let mut v941: R<2>;
	let mut v943: R<4>;
	let mut v948: R<2>;
	let mut v954: R<2>;
	let mut v956: R<4>;
	let mut v958: R<2>;
	let mut v964: R<2>;
	let mut v966: R<4>;
	let mut v967: R<4>;
	let mut v972: R<2>;
	let mut v974: R<4>;
	let mut v979: R<2>;
	let mut v1098: R<2>;
	let mut v1099: u32;
	let mut v1100: R<2>;
	let mut v832: R<2>;
	let mut v833: R<2>;
	let mut v834: R<2>;
	let mut v835: R<2>;
	let mut v836: bool;
	let mut v916: R<2>;
	let mut v1001: R<2>;
	let mut v1002: R<2>;
	let mut v1003: bool;
	let mut v1101: bool;
	let mut v838: u32;
	let mut v1005: R<4>;
	let mut v1007: R<2>;
	let mut v1008: R<2>;
	let mut v1009: R<2>;
	let mut v1010: R<2>;
	let mut v1011: bool;
	let mut v1014: R<2>;
	let mut v1120: R<2>;
	let mut v1121: R<2>;
	let mut v1122: bool;
	let mut v1103: R<2>;
	let mut v1021: R<4>;
	let mut v1022: R<4>;
	let mut v1023: R<2>;
	let mut v1025: R<2>;
	let mut v1028: R<2>;
	let mut v1016: R<2>;
	let mut v1017: R<2>;
	let mut v1018: R<2>;
	let mut v1019: bool;
	let mut v1125: R<4>;
	let mut v1127: R<2>;
	let mut v1128: R<4>;
	let mut v1129: R<4>;
	let mut v1130: R<2>;
	let mut v1131: R<2>;
	let mut v1133: R<2>;
	let mut v1135: R<2>;
	let mut v1137: R<4>;
	let mut v1140: R<2>;
	let mut v1141: R<2>;
	let mut v1142: bool;
	let mut v1106: R<2>;
	let mut v1113: R<2>;
	let mut v1115: R<2>;
	let mut v1116: R<2>;
	let mut v1117: R<2>;
	let mut v1029: R<2>;
	let mut v1030: R<2>;
	let mut v1031: bool;
	let mut v1080: R<2>;
	let mut v1083: R<2>;
	let mut v1145: R<4>;
	let mut v1146: R<2>;
	let mut v1147: R<2>;
	let mut v1150: R<2>;
	let mut v1151: R<2>;
	let mut v1152: R<2>;
	let mut v1153: R<2>;
	let mut v1156: R<2>;
	let mut v1158: R<4>;
	let mut v1159: R<2>;
	let mut v1160: R<2>;
	let mut v1161: bool;
	let mut v1164: R<2>;
	let mut v1165: R<2>;
	let mut v1033: R<4>;
	let mut v1034: R<4>;
	let mut v1035: R<2>;
	let mut v1037: R<2>;
	let mut v1038: R<2>;
	let mut v1039: bool;
	let mut v1088: R<2>;
	let mut v1089: R<2>;
	let mut v1090: R<2>;
	let mut v1091: R<2>;
	let mut v1092: R<2>;
	let mut v1093: R<2>;
	let mut v1094: R<2>;
	let mut v1204: R<2>;
	let mut v1205: R<2>;
	let mut v1206: R<2>;
	let mut v1207: R<2>;
	let mut v1208: R<2>;
	let mut v1209: R<2>;
	let mut v1210: bool;
	let mut v1166: R<2>;
	let mut v1168: R<2>;
	let mut v1171: R<2>;
	let mut v1172: R<2>;
	let mut v1175: R<2>;
	let mut v1179: R<2>;
	let mut v1185: R<2>;
	let mut v1187: R<4>;
	let mut v1188: R<4>;
	let mut v1193: R<2>;
	let mut v1195: R<4>;
	let mut v1196: R<4>;
	let mut v1201: R<2>;
	let mut v1202: bool;
	let mut v1044: R<2>;
	let mut v1047: R<2>;
	let mut v1049: R<2>;
	let mut v1050: R<2>;
	let mut v1051: R<2>;
	let mut v1052: R<2>;
	let mut v1053: bool;
	let mut v1214: R<2>;
	let mut v1217: R<2>;
	let mut v1218: R<2>;
	let mut v1219: R<2>;
	let mut v1220: bool;
	let mut v1240: u32;
	let mut v1057: R<2>;
	let mut v1059: R<2>;
	let mut v1060: R<2>;
	let mut v1062: R<2>;
	let mut v1063: R<2>;
	let mut v1065: R<2>;
	let mut v1066: R<2>;
	let mut v1071: R<2>;
	let mut v1074: R<2>;
	let mut v1223: R<2>;
	let mut v1226: R<2>;
	let mut v1075: R<2>;
	let mut v1076: R<2>;
	let mut v1077: R<2>;
	let mut v1227: bool;
	let mut v1230: R<2>;
	let mut v1231: R<2>;
	let mut v1234: R<2>;
	let mut v1237: R<2>;
	'b4: {
		v24 = k;
		v34 = R([vdupq_n_u32(0); 2]);
		v36 = 0u32;
		v42 = 0i64;
		v59 = (((a0.wrapping_add(176u64) as u64)) as *const u32).read_unaligned();
		v61 = (((a0.wrapping_add(180u64) as u64)) as *const u32).read_unaligned();
		v63 = (((a0.wrapping_add(204u64) as u64)) as *const u32).read_unaligned();
		v64 = i5839ac5f01fbf431(cx, fp.wrapping_add(20480), v24[0], v24[1], a0, a2[0], a2[1]);
		v66 = ceq_r(v64, splat(4294967295u32 as u32));
		v67 = and_r(v24, v66);
		v68 = bic_r(v24, v67);
		v69 = any(&v68);
		if v69 {
			v71 = i56aa21fd85eda3c0(cx, fp.wrapping_add(20480), v68[0], v68[1], a0, v59, a2[0], a2[1], 0u32);
			v72 = i56aa21fd85eda3c0(cx, fp.wrapping_add(20480), v68[0], v68[1], a0, v59, a2[0], a2[1], 1u32);
			v73 = i56aa21fd85eda3c0(cx, fp.wrapping_add(20480), v68[0], v68[1], a0, v59, a2[0], a2[1], 2u32);
			v74 = ib56cb131274c758a(cx, fp.wrapping_add(20480), v68[0], v68[1], a0, a1, v71[0], v71[1], v71[2], v71[3], v72[0], v72[1], v72[2], v72[3]);
			v76 = (((a1.wrapping_add(436u64) as u64)) as *const u32).read_unaligned();
			v77 = (v76 as i64);
			v79 = (((a1.wrapping_add(432u64) as u64)) as *const u32).read_unaligned();
			v80 = (v79 as i64);
			v82 = (((a1.wrapping_add(440u64) as u64)) as *const u32).read_unaligned();
			v83 = (v82 as i64);
			v84 = fla((fp as u64).wrapping_add(12288), 4);
			v1484 = (fp as u64).wrapping_add(12288);
			v85 = i661dffcffc77f384(cx, fp.wrapping_add(20480), v68[0], v68[1], a0, v71[0], v71[1], v71[2], v71[3], v72[0], v72[1], v72[2], v72[3], true, (0i64 as i64), (0i64 as i64));
			{ let v = v85; { let o: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(12288)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let w: R<2> = bsl_r(v68, v, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(12288)).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } }
			(v91, v92, v93, v94, v95, v96, v97, v98) = (v68, splat64((0i64 as i64) as u64), splat64((0i64 as i64) as u64), splat(if true { u32::MAX } else { 0 }), splat(0u32 as u32), splat(4294967295u32 as u32), splat(0u32 as u32), splat(4294967295u32 as u32));
			'l3: loop {
				'b9: {
					v99 = any(&v91);
					if v99 {
						v131 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(12288)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) };
						v133 = cne_r(v131, splat(4294967295u32 as u32));
						v134 = and_r(v91, v133);
						v135 = any(&v134);
						if v135 {
							'b14: {
								v138 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(12288)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) };
								v139 = { let c0: R<2> = splat(v61 as u32); let c1: R<2> = splat(2u32 as u32); if2696be006aa24a7(cx, fp.wrapping_add(28160), v134[0], v134[1], a0, c0[0], c0[1], v138[0], v138[1], c1[0], c1[1]) };
								v140 = bsl_w(v134, v139, v92);
								v141 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(12288)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) };
								v142 = { let c0: R<2> = splat(v61 as u32); let c1: R<2> = splat(3u32 as u32); if2696be006aa24a7(cx, fp.wrapping_add(28160), v134[0], v134[1], a0, c0[0], c0[1], v141[0], v141[1], c1[0], c1[1]) };
								v143 = bsl_w(v134, v142, v93);
								v144 = bsl_r(v134, splat(if false { u32::MAX } else { 0 }), v94);
								v145 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(12288)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) };
								v146 = { let c0: R<2> = splat(v61 as u32); let c1: R<2> = splat(4u32 as u32); if2696be006aa24a7(cx, fp.wrapping_add(20480), v134[0], v134[1], a0, c0[0], c0[1], v145[0], v145[1], c1[0], c1[1]) };
								v147 = ic0a97857d6b3c425(cx, fp.wrapping_add(20480), v134[0], v134[1], a1, v146[0], v146[1], v146[2], v146[3]);
								v149 = ceq_r(v147, R([vdupq_n_u32(0); 2]));
								v150 = and_r(v134, v149);
								v152 = bsl_r(v150, add_r(v95, splat(1u32 as u32)), v95);
								v153 = (a3 > 0u32);
								if v153 {
									v157 = bsl_r(v150, ceq_r(v152, splat(a3 as u32)), splat(if v153 { u32::MAX } else { 0 }));
									v160 = v157;
									break 'b14;
								} else {
									v160 = splat(if v153 { u32::MAX } else { 0 });
									break 'b14;
								}
							}
							v161 = v160;
							v162 = and_r(v150, v161);
							v163 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(12288)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) };
							v164 = bsl_r(v162, v163, v96);
							v165 = bsl_r(v162, v97, v98);
							v167 = bsl_r(v134, add_r(v97, splat(1u32 as u32)), v97);
							v168 = bic_r(v134, v67);
							v169 = any(&v168);
							if v169 {
								v171 = i352a785d5b7bb86e(cx, fp.wrapping_add(20480), v168[0], v168[1], a0, v71[0], v71[1], v71[2], v71[3], v72[0], v72[1], v72[2], v72[3], v144[0], v144[1], v140[0], v140[1], v140[2], v140[3], v143[0], v143[1], v143[2], v143[3]);
								{ let v = v171; { let o: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(12288)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let w: R<2> = bsl_r(v168, v, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(12288)).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } }
								(v91, v92, v93, v94, v95, v96, v97, v98) = (v168, v140, v143, v144, v152, v164, v167, v165);
								continue 'l3;
							} else {
								(v101, v102, v103, v104) = (v152, v165, v167, v164);
								break 'b9;
							}
						} else {
							(v101, v102, v103, v104) = (v95, v98, v97, v96);
							break 'b9;
						}
					} else {
						(v101, v102, v103, v104) = (v95, v98, v97, v96);
						break 'b9;
					}
				}
				'b15: {
					v105 = ceq_r(v74, R([vdupq_n_u32(0); 2]));
					v108 = and_r(v105, ceq_r(splat(a3 as u32), add_r(v101, splat(1u32 as u32))));
					v109 = ((-1i64 as i32) as i64);
					v110 = i13392e18a1adabbc(cx, fp.wrapping_add(20480), v68[0], v68[1], a0, v71[0], v71[1], v71[2], v71[3], v72[0], v72[1], v72[2], v72[3], v109, v109);
					v111 = add_r(a4, splat(0u32 as u32));
					v113 = add64(splat64(a1 as u64), cat_w(v111, R([vdupq_n_u32(0); 2])));
					stg_u32_o((0u64.wrapping_add((a1 as u64))) as *mut u8, v111, 1, v68, (lo::<2, 4>(v71)));
					v116 = add_r(a4, splat(4u32 as u32));
					v118 = add64(splat64(a1 as u64), cat_w(v116, R([vdupq_n_u32(0); 2])));
					stg_u32_o((0u64.wrapping_add((a1 as u64))) as *mut u8, v116, 1, v68, (lo::<2, 4>(v72)));
					v121 = add_r(a4, splat(8u32 as u32));
					v123 = add64(splat64(a1 as u64), cat_w(v121, R([vdupq_n_u32(0); 2])));
					v124 = lo::<2, 4>(v73);
					stg_u32_o((0u64.wrapping_add((a1 as u64))) as *mut u8, v121, 1, v68, v124);
					v126 = add_r(a4, splat(12u32 as u32));
					v128 = add64(splat64(a1 as u64), cat_w(v126, R([vdupq_n_u32(0); 2])));
					if ((v63 == 4294967295u32)) {
						v177 = splat(4294967295u32 as u32);
						break 'b15;
					} else {
						if v69 {
							v224 = i8039036465546968(cx, fp.wrapping_add(28672), v68[0], v68[1], a0, v63, 0u32, v71[0], v71[1], v71[2], v71[3]);
							v226 = ceq_r(v224, splat(4294967295u32 as u32));
							v227 = bic_r(v68, v226);
							v228 = any(&v227);
							if v228 {
								v231 = i56aa21fd85eda3c0(cx, fp.wrapping_add(28672), v227[0], v227[1], a0, v63, v224[0], v224[1], 1u32);
								v233 = bsl_r(v227, (lo::<2, 4>(v231)), splat(4294967295u32 as u32));
								v177 = v233;
								break 'b15;
							} else {
								v177 = splat(4294967295u32 as u32);
								break 'b15;
							}
						} else {
							v177 = splat(v36 as u32);
							break 'b15;
						}
					}
				}
				'b25: {
					stg_u32_o((0u64.wrapping_add((a1 as u64))) as *mut u8, v126, 1, v68, v177);
					v179 = add_r(a4, splat(16u32 as u32));
					stg_u32_o((0u64.wrapping_add((a1 as u64))) as *mut u8, v179, 1, v68, v102);
					v183 = add_r(a4, splat(20u32 as u32));
					v185 = add64(splat64(a1 as u64), cat_w(v183, R([vdupq_n_u32(0); 2])));
					v186 = v74;
					v187 = bic_r(v68, v186);
					v188 = v108;
					v189 = bic_r(v187, v188);
					stg_u32_o((0u64.wrapping_add((a1 as u64))) as *mut u8, v183, 1, v68, bsl_r(v187, bsl_r(v189, splat(1u32 as u32), splat(2u32 as u32)), splat(0u32 as u32)));
					v193 = add_r(a4, splat(24u32 as u32));
					v195 = add64(splat64(a1 as u64), cat_w(v193, R([vdupq_n_u32(0); 2])));
					v196 = bic_r(v68, v188);
					stg_u32_o((0u64.wrapping_add((a1 as u64))) as *mut u8, v193, 1, v68, add_r(v103, bsl_r(v196, splat(0u32 as u32), splat(1u32 as u32))));
					v200 = add_r(a4, splat(28u32 as u32));
					v202 = add64(splat64(a1 as u64), cat_w(v200, R([vdupq_n_u32(0); 2])));
					{ let i = words2(v200); stj_u32(v68, splat(0u32 as u32), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
					v204 = add_r(a4, splat(32u32 as u32));
					stg_u32_o((0u64.wrapping_add((a1 as u64))) as *mut u8, v204, 1, v68, v110);
					v208 = add_r(a4, splat(36u32 as u32));
					stg_u32_o((0u64.wrapping_add((a1 as u64))) as *mut u8, v208, 1, v68, a2);
					v212 = add_r(a4, splat(40u32 as u32));
					stg_u32_o((0u64.wrapping_add((a1 as u64))) as *mut u8, v212, 1, v68, splat(a3 as u32));
					v216 = add_r(a4, splat(44u32 as u32));
					stg_u32_o((0u64.wrapping_add((a1 as u64))) as *mut u8, v216, 1, v68, splat(0u32 as u32));
					{ let v = splat(0u32 as u32); { let o: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(12288)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let w: R<2> = bsl_r(v68, v, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(12288)).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } }
					v221 = and_r(v68, v188);
					v222 = any(&v221);
					if v222 {
						v236 = add_r(a4, splat(48u32 as u32));
						stg_u32_o((0u64.wrapping_add((a1 as u64))) as *mut u8, v236, 1, v221, splat(7u32 as u32));
						v240 = add_r(a4, splat(52u32 as u32));
						stg_u32_o((0u64.wrapping_add((a1 as u64))) as *mut u8, v240, 1, v221, v124);
						v244 = add_r(a4, splat(56u32 as u32));
						stg_u32_o((0u64.wrapping_add((a1 as u64))) as *mut u8, v244, 1, v221, v110);
						v248 = add_r(a4, splat(60u32 as u32));
						stg_u32_o((0u64.wrapping_add((a1 as u64))) as *mut u8, v248, 1, v221, splat(511u32 as u32));
						v252 = add_r(a4, splat(64u32 as u32));
						stg_u32_o((0u64.wrapping_add((a1 as u64))) as *mut u8, v252, 1, v221, splat(4294967295u32 as u32));
						v256 = add_r(a4, splat(68u32 as u32));
						stg_u32_o((0u64.wrapping_add((a1 as u64))) as *mut u8, v256, 1, v221, splat(4294967295u32 as u32));
						v260 = add_r(a4, splat(72u32 as u32));
						stg_u32_o((0u64.wrapping_add((a1 as u64))) as *mut u8, v260, 1, v221, splat(0u32 as u32));
						(v273, v274, v275, v276, v277) = (v221, 0u32, splat(0u32 as u32), v67, splat(0u32 as u32));
						'l24: loop {
							'b32: {
								v278 = any(&v273);
								if v278 {
									v287 = clt_r(splat(v274 as u32), v110);
									v288 = and_r(v273, v287);
									v289 = any(&v288);
									if v289 {
										'b42: {
											v293 = if9ec72729de04961(cx, fp.wrapping_add(20480), v288[0], v288[1], a0, v71[0], v71[1], v71[2], v71[3], v72[0], v72[1], v72[2], v72[3], v109, v109, ((v274 as i64)));
											v295 = ceq_r(v293, splat(4294967295u32 as u32));
											v296 = and_r(v288, v295);
											v297 = bsl_r(v296, splat(8u32 as u32), v275);
											v298 = orr_r(v276, v296);
											v299 = bic_r(v288, v298);
											v300 = any(&v299);
											if v300 {
												'b48: {
													v303 = cat_w(v293, R([vdupq_n_u32(0); 2]));
													v304 = fla((fp as u64).wrapping_add(13824), 8);
													v305 = { let c0: R<4> = splat64(a0 as u64); i1376f5d4891293df(cx, fp.wrapping_add(20480), v299[0], v299[1], c0[0], c0[1], c0[2], c0[3], v71[0], v71[1], v71[2], v71[3], v303[0], v303[1], v303[2], v303[3], v304[0], v304[1], v304[2], v304[3]) };
													v307 = 20u32.wrapping_add(4u32.wrapping_mul(v274));
													v308 = 4u32.wrapping_mul(v307);
													v309 = add_r(a4, splat(v308 as u32));
													v311 = add64(splat64(a1 as u64), cat_w(v309, R([vdupq_n_u32(0); 2])));
													{ let i = words2(v309); stj_u32(v299, splat(0u32 as u32), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
													v314 = ceq_r(v305, splat(1u32 as u32));
													v315 = and_r(v299, v314);
													v316 = bic_r(v299, v314);
													v317 = any(&v315);
													if v317 {
														v326 = ld64n((fp as u64).wrapping_add(13824) as u64);
														v327 = { let c0: R<4> = splat64(a1 as u64); let c1: R<2> = splat(v307 as u32); ibbca0afe255ad777(cx, fp.wrapping_add(20480), v315[0], v315[1], c0[0], c0[1], c0[2], c0[3], a4[0], a4[1], c1[0], c1[1], v326[0], v326[1], v326[2], v326[3]) };
														v329 = cne_r(v327, splat(4294967295u32 as u32));
														v330 = and_r(v315, v329);
														v331 = bic_r(v315, v329);
														v332 = bsl_r(v330, splat(3u32 as u32), v305);
														v335 = add_r(a4, mul_r(splat(4u32 as u32), add_r(v327, splat(1u32 as u32))));
														v338 = ld_u32(base_on(&v330, 0u64.wrapping_add((a1 as u64))), ix_on(v330, v335), 1);
														v339 = bsl_r(v330, v338, splat(0u32 as u32));
														v340 = any(&v331);
														if v340 {
															v361 = bsl_r(v331, splat(((65024u32 | v274.wrapping_shl(16u32 as u32))) as u32), v339);
															(v343, v344) = (v332, v361);
															break 'b48;
														} else {
															(v343, v344) = (v332, v339);
															break 'b48;
														}
													} else {
														(v343, v344) = (v305, splat(0u32 as u32));
														break 'b48;
													}
												}
												v346 = ceq_r(v343, splat(6u32 as u32));
												v347 = and_r(v316, v346);
												v348 = bic_r(v316, v346);
												v349 = bsl_r(v347, splat(6u32 as u32), v297);
												v350 = orr_r(v298, v347);
												v352 = ceq_r(v343, splat(0u32 as u32));
												v353 = and_r(v348, v352);
												v354 = bsl_r(v353, splat(8u32 as u32), v349);
												v355 = orr_r(v350, v353);
												v356 = bic_r(v299, v355);
												v357 = any(&v356);
												if v357 {
													v364 = ceq_r(v343, splat(4u32 as u32));
													v367 = orr_r(v364, ceq_r(v343, splat(5u32 as u32)));
													v368 = and_r(v356, v367);
													v371 = bsl_r(v368, orr_r(v277, splat(1u32.wrapping_shl(v274 as u32) as u32)), v277);
													{ let i = words2(v309); stj_u32(v356, v343, |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
													v374 = 4u32.wrapping_mul(v307.wrapping_add(1u32));
													v375 = add_r(a4, splat(v374 as u32));
													{ let i = words2(v375); stj_u32(v356, v344, |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
													v380 = 4u32.wrapping_mul(v307.wrapping_add(2u32));
													v381 = add_r(a4, splat(v380 as u32));
													v383 = add64(splat64(a1 as u64), cat_w(v381, R([vdupq_n_u32(0); 2])));
													v384 = ld64n((fp as u64).wrapping_add(13824) as u64);
													{ let i = words2(v381); stj_u32(v356, (lo::<2, 4>(v384)), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
													v388 = 4u32.wrapping_mul(v307.wrapping_add(3u32));
													v389 = add_r(a4, splat(v388 as u32));
													v391 = add64(splat64(a1 as u64), cat_w(v389, R([vdupq_n_u32(0); 2])));
													v392 = ld64n((fp as u64).wrapping_add(13824) as u64);
													{ let i = words2(v389); stj_u32(v356, (lo::<2, 4>(shr64(v392, (32u64 as u32) % 64))), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
													(v320, v321, v322) = (v355, v354, v371);
													break 'b42;
												} else {
													(v320, v321, v322) = (v355, v354, v277);
													break 'b42;
												}
											} else {
												(v320, v321, v322) = (v298, v297, v277);
												break 'b42;
											}
										}
										v323 = bic_r(v288, v320);
										v324 = any(&v323);
										if v324 {
											v399 = v274.wrapping_add(1u32);
											(v273, v274, v275, v276, v277) = (v323, v399, v321, v320, v322);
											continue 'l24;
										} else {
											(v280, v281, v282) = (v320, v322, v321);
											break 'b32;
										}
									} else {
										(v280, v281, v282) = (v276, v277, v275);
										break 'b32;
									}
								} else {
									(v280, v281, v282) = (v276, v277, v275);
									break 'b32;
								}
							}
							v283 = bic_r(v221, v280);
							v284 = any(&v283);
							if v284 {
								v402 = add_r(a4, splat(76u32 as u32));
								stg_u32_o((0u64.wrapping_add((a1 as u64))) as *mut u8, v402, 1, v283, v281);
								v409 = bsl_r(v283, add_r(splat(12u32 as u32), add_r(splat(8u32 as u32), mul_r(splat(4u32 as u32), v110))), splat(12u32 as u32));
								{ let v = splat(1u32 as u32); { let o: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(12288)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let w: R<2> = bsl_r(v283, v, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(12288)).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } }
								v411 = bsl_r(v283, splat(if false { u32::MAX } else { 0 }), splat(if true { u32::MAX } else { 0 }));
								(v266, v267, v268, v269) = (v280, v409, v282, v411);
								break 'b25;
							} else {
								(v266, v267, v268, v269) = (v280, splat(12u32 as u32), v282, splat(if true { u32::MAX } else { 0 }));
								break 'b25;
							}
						}
					} else {
						(v266, v267, v268, v269) = (v67, splat(12u32 as u32), splat(0u32 as u32), splat(if true { u32::MAX } else { 0 }));
						break 'b25;
					}
				}
				v270 = bic_r(v68, v266);
				v271 = any(&v270);
				if v271 {
					(v416, v417, v418, v419, v420, v421, v422, v423, v424) = (v270, 0u32, splat64(0u64 as u64), v267, v266, v268, splat(v36 as u32), splat(v36 as u32), v269);
					'l33: loop {
						'b45: {
							v425 = any(&v416);
							if v425 {
								v434 = clt_r(splat(v417 as u32), v103);
								v435 = and_r(v416, v434);
								v436 = any(&v435);
								if v436 {
									'b57: {
										v439 = (v417 == 0u32);
										if v439 {
											v443 = bsl_r(v435, cne_r(v104, splat(4294967295u32 as u32)), splat(if v439 { u32::MAX } else { 0 }));
											v446 = v443;
											break 'b57;
										} else {
											v446 = splat(if v439 { u32::MAX } else { 0 });
											break 'b57;
										}
									}
									'b65: {
										v447 = v446;
										v448 = and_r(v435, v447);
										v449 = bic_r(v435, v447);
										v450 = bsl_r(v448, v102, splat(4294967295u32 as u32));
										v451 = any(&v449);
										if v451 {
											'b68: {
												v453 = (v417 > 0u32);
												if v453 {
													v479 = splat(if v453 { u32::MAX } else { 0 });
													break 'b68;
												} else {
													v477 = bsl_r(v449, cne_r(v104, splat(4294967295u32 as u32)), splat(if v453 { u32::MAX } else { 0 }));
													v479 = v477;
													break 'b68;
												}
											}
											v480 = orr_r(v479, v108);
											(v482, v483, v484) = (v449, 0u32, v450);
											'l72: loop {
												'b85: {
													v485 = any(&v482);
													if v485 {
														v491 = clt_r(splat(v483 as u32), v103);
														v495 = and_r(and_r(v491, ceq_r(v484, splat(4294967295u32 as u32))), v480);
														v496 = and_r(v482, v495);
														v497 = any(&v496);
														if v497 {
															'b102: {
																v500 = (v483 as u64);
																v503 = eq64(and_r(shr64(v418, (v500 as u32) % 64), splat64(1u64 as u64)), splat64(0u64 as u64));
																v504 = v503;
																v505 = and_r(v496, v504);
																v506 = any(&v505);
																if v506 {
																	v509 = id1850cd6870b62a4(cx, fp.wrapping_add(20480), v505[0], v505[1], a0, v71[0], v71[1], v71[2], v71[3], v72[0], v72[1], v72[2], v72[3], v483);
																	v510 = { let c0: R<4> = splat64(a0 as u64); let c1: R<4> = splat64(a1 as u64); i225199d232217198(cx, fp.wrapping_add(20480), v505[0], v505[1], c0[0], c0[1], c0[2], c0[3], c1[0], c1[1], c1[2], c1[3], a4[0], a4[1], v419[0], v419[1], v71[0], v71[1], v71[2], v71[3], v72[0], v72[1], v72[2], v72[3], v509[0], v509[1], v74[0], v74[1], v108[0], v108[1], v73[0], v73[1], v73[2], v73[3]) };
																	v511 = bsl_r(v505, v510, v503);
																	v514 = v511;
																	break 'b102;
																} else {
																	v514 = v503;
																	break 'b102;
																}
															}
															v515 = v514;
															v516 = and_r(v496, v515);
															v517 = bsl_r(v516, splat(v483 as u32), v484);
															v518 = bic_r(v496, v420);
															v519 = any(&v518);
															if v519 {
																v521 = v483.wrapping_add(1u32);
																(v482, v483, v484) = (v518, v521, v517);
																continue 'l72;
															} else {
																v487 = v517;
																break 'b85;
															}
														} else {
															v487 = v484;
															break 'b85;
														}
													} else {
														v487 = v484;
														break 'b85;
													}
												}
												v488 = bic_r(v449, v420);
												v489 = cne_r(v487, splat(4294967295u32 as u32));
												(v524, v525, v526) = (v488, 0u32, v487);
												'l95: loop {
													'b113: {
														v527 = any(&v524);
														if v527 {
															v538 = clt_r(splat(v525 as u32), v103);
															v541 = and_r(v538, ceq_r(v526, splat(4294967295u32 as u32)));
															v542 = and_r(v524, v541);
															v543 = any(&v542);
															if v543 {
																v546 = (v525 as u64);
																v550 = eq64(and_r(shr64(v418, (v546 as u32) % 64), splat64(1u64 as u64)), splat64(0u64 as u64));
																v551 = and_r(v542, v550);
																v552 = bsl_r(v551, splat(v525 as u32), v526);
																v553 = bic_r(v542, v420);
																v554 = any(&v553);
																if v554 {
																	v557 = v525.wrapping_add(1u32);
																	(v524, v525, v526) = (v553, v557, v552);
																	continue 'l95;
																} else {
																	v529 = v552;
																	break 'b113;
																}
															} else {
																v529 = v526;
																break 'b113;
															}
														} else {
															v529 = v526;
															break 'b113;
														}
													}
													v531 = and_r(cne_r(v529, splat(4294967295u32 as u32)), splat(if a7 { u32::MAX } else { 0 }));
													v534 = and_r(v531, ceq_r(v489, R([vdupq_n_u32(0); 2])));
													v535 = and_r(v488, v534);
													v536 = any(&v535);
													if v536 {
														v560 = ied2cac5746fbf52b(cx, fp.wrapping_add(20480), v535[0], v535[1], a0, v71[0], v71[1], v71[2], v71[3], v72[0], v72[1], v72[2], v72[3], v529[0], v529[1]);
														v561 = i56aa21fd85eda3c0(cx, fp.wrapping_add(20480), v535[0], v535[1], a0, v61, v560[0], v560[1], 4u32);
														v562 = ne64(v561, splat64(v77 as u64));
														v564 = and_r(v562, ne64(v561, splat64(v80 as u64)));
														v567 = and_r(v564, ne64(v561, splat64(v83 as u64)));
														v568 = and_r(v535, v567);
														v569 = any(&v568);
														if v569 {
															v572 = bsl_r(v568, splat(4294967295u32 as u32), v529);
															(v575, v576, v577) = (v568, 0u32, v572);
															'l131: loop {
																v578 = any(&v575);
																if v578 {
																	'b149: {
																		v580 = (v576 < 64u32);
																		if v580 {
																			v584 = bsl_r(v575, ceq_r(v577, splat(4294967295u32 as u32)), splat(if v580 { u32::MAX } else { 0 }));
																			v587 = v584;
																			break 'b149;
																		} else {
																			v587 = splat(if v580 { u32::MAX } else { 0 });
																			break 'b149;
																		}
																	}
																	v588 = v587;
																	v589 = and_r(v575, v588);
																	v590 = any(&v589);
																	if v590 {
																		'b166: {
																			v595 = (((a5.wrapping_add(((a6.wrapping_add(v576) as u64))) as u64)) as *const u8).read_unaligned();
																			v596 = (v595 as u32);
																			v597 = clt_r(splat(v596 as u32), v103);
																			v598 = v597;
																			v599 = and_r(v589, v598);
																			v600 = bic_r(v589, v598);
																			v601 = any(&v599);
																			if v601 {
																				v604 = id1850cd6870b62a4(cx, fp.wrapping_add(20480), v599[0], v599[1], a0, v71[0], v71[1], v71[2], v71[3], v72[0], v72[1], v72[2], v72[3], v596);
																				v605 = i56aa21fd85eda3c0(cx, fp.wrapping_add(20480), v599[0], v599[1], a0, v61, v604[0], v604[1], 4u32);
																				v608 = v605;
																				break 'b166;
																			} else {
																				v608 = splat64(v42 as u64);
																				break 'b166;
																			}
																		}
																		v609 = bsl_w(v600, splat64(v77 as u64), v608);
																		v610 = (v595 as u64);
																		v614 = and_r(v597, eq64(and_r(shr64(v418, (v610 as u32) % 64), splat64(1u64 as u64)), splat64(0u64 as u64)));
																		v616 = and_r(v614, ne64(v609, splat64(v77 as u64)));
																		v618 = and_r(v616, ne64(v609, splat64(v80 as u64)));
																		v621 = and_r(v618, ne64(v609, splat64(v83 as u64)));
																		v622 = and_r(v589, v621);
																		v623 = bsl_r(v622, splat(v596 as u32), v577);
																		v624 = bic_r(v589, v420);
																		v625 = any(&v624);
																		if v625 {
																			v627 = v576.wrapping_add(1u32);
																			(v575, v576, v577) = (v624, v627, v623);
																			continue 'l131;
																		} else {
																			v456 = v623;
																			break 'b65;
																		}
																	} else {
																		v456 = v577;
																		break 'b65;
																	}
																} else {
																	v456 = v577;
																	break 'b65;
																}
															}
														} else {
															v456 = v529;
															break 'b65;
														}
													} else {
														v456 = v529;
														break 'b65;
													}
												}
											}
										} else {
											v456 = v450;
											break 'b65;
										}
									}
									'b73: {
										v460 = bsl_w(v435, orr_r(v418, shlv64(splat64(1u64 as u64), and_r(lo::<2, 4>(cat_w(v456, R([vdupq_n_u32(0); 2]))), splat(63)))), v418);
										v461 = ied2cac5746fbf52b(cx, fp.wrapping_add(20480), v435[0], v435[1], a0, v71[0], v71[1], v71[2], v71[3], v72[0], v72[1], v72[2], v72[3], v456[0], v456[1]);
										v462 = fla((fp as u64).wrapping_add(13824), 8);
										v463 = { let c0: R<2> = splat(v61 as u32); let c1: R<2> = splat(2u32 as u32); if2696be006aa24a7(cx, fp.wrapping_add(28160), v435[0], v435[1], a0, c0[0], c0[1], v461[0], v461[1], c1[0], c1[1]) };
										{ let o = ld64n((fp as u64).wrapping_add(13824) as u64); st64n((fp as u64).wrapping_add(13824) as u64, bsl_w(v435, v463, o)); }
										v465 = { let c0: R<2> = splat(v61 as u32); let c1: R<2> = splat(3u32 as u32); if2696be006aa24a7(cx, fp.wrapping_add(28160), v435[0], v435[1], a0, c0[0], c0[1], v461[0], v461[1], c1[0], c1[1]) };
										v466 = i56aa21fd85eda3c0(cx, fp.wrapping_add(20480), v435[0], v435[1], a0, v61, v461[0], v461[1], 4u32);
										v467 = i56aa21fd85eda3c0(cx, fp.wrapping_add(20480), v435[0], v435[1], a0, v61, v461[0], v461[1], 5u32);
										v468 = ld64n((fp as u64).wrapping_add(13824) as u64);
										v469 = i9f8ea8c8ee576d66(cx, fp.wrapping_add(20480), v435[0], v435[1], a0, v71[0], v71[1], v71[2], v71[3], v72[0], v72[1], v72[2], v72[3], v468[0], v468[1], v468[2], v468[3], v465[0], v465[1], v465[2], v465[3]);
										v471 = eq64(v466, splat64(v83 as u64));
										v472 = and_r(v435, v471);
										v473 = any(&v472);
										if v473 {
											v630 = fla((fp as u64).wrapping_add(15104), 4);
											v1485 = (fp as u64).wrapping_add(15104);
											{ let v = v419; { let o: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(15104)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let w: R<2> = bsl_r(v472, v, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(15104)).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } }
											v632 = { let c0: R<4> = splat64(a0 as u64); let c1: R<4> = splat64(a1 as u64); i806f4134b98b5760(cx, fp.wrapping_add(20480), v472[0], v472[1], c0[0], c0[1], c0[2], c0[3], c1[0], c1[1], c1[2], c1[3], a4[0], a4[1], v419[0], v419[1], v71[0], v71[1], v71[2], v71[3], v72[0], v72[1], v72[2], v72[3], v461[0], v461[1], v1484, v1485) };
											v634 = cne_r(v632, splat(0u32 as u32));
											v635 = and_r(v472, v634);
											v636 = bsl_r(v635, v632, v421);
											v637 = orr_r(v420, v635);
											v638 = bic_r(v472, v637);
											v639 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(15104)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) };
											v640 = bsl_r(v638, v639, v419);
											(v643, v644, v645, v646) = (v638, v637, v640, v636);
											break 'b73;
										} else {
											(v643, v644, v645, v646) = (v34, v420, v419, v421);
											break 'b73;
										}
									}
									'b88: {
										v647 = bic_r(v435, v643);
										v648 = bic_r(v647, v644);
										v649 = any(&v648);
										if v649 {
											'b96: {
												if v439 {
													v663 = bsl_r(v648, cne_r(v104, splat(4294967295u32 as u32)), splat(if v439 { u32::MAX } else { 0 }));
													v666 = v663;
													break 'b96;
												} else {
													v666 = splat(if v439 { u32::MAX } else { 0 });
													break 'b96;
												}
											}
											v667 = ceq_r(v104, splat(4294967295u32 as u32));
											v668 = eq64(v466, splat64(v77 as u64));
											v670 = orr_r(v667, v668);
											v671 = bic_r(v648, v670);
											v672 = v666;
											v673 = bic_r(v671, v672);
											v675 = clt_r(v456, v102);
											v676 = bic_r(v673, v675);
											v679 = bsl_r(v671, bsl_r(v673, bsl_r(v676, splat(3u32 as u32), splat(4u32 as u32)), splat(2u32 as u32)), splat(0u32 as u32));
											(v681, v682, v683, v684, v685, v686, v687) = (v648, 0u32, v646, v644, splat(if false { u32::MAX } else { 0 }), splat(if false { u32::MAX } else { 0 }), v422);
											'l105: loop {
												'b124: {
													v688 = any(&v681);
													if v688 {
														v699 = clt_r(splat(v682 as u32), v469);
														v700 = and_r(v681, v699);
														v701 = any(&v700);
														if v701 {
															'b134: {
																v704 = ld64n((fp as u64).wrapping_add(13824) as u64);
																v706 = { let c0: R<4> = splat64(((v682 as i64)) as u64); i589ba6386a44d88f(cx, fp.wrapping_add(20480), v700[0], v700[1], a0, v71[0], v71[1], v71[2], v71[3], v72[0], v72[1], v72[2], v72[3], v704[0], v704[1], v704[2], v704[3], v465[0], v465[1], v465[2], v465[3], c0[0], c0[1], c0[2], c0[3]) };
																v708 = ceq_r(v706, splat(4294967295u32 as u32));
																v709 = and_r(v700, v708);
																v710 = bsl_r(v709, splat(8u32 as u32), v683);
																v711 = orr_r(v684, v709);
																v712 = bic_r(v700, v711);
																v713 = any(&v712);
																if v713 {
																	v716 = cat_w(v706, R([vdupq_n_u32(0); 2]));
																	v717 = fla((fp as u64).wrapping_add(16640), 8);
																	v718 = { let c0: R<4> = splat64(a0 as u64); i1376f5d4891293df(cx, fp.wrapping_add(20480), v712[0], v712[1], c0[0], c0[1], c0[2], c0[3], v71[0], v71[1], v71[2], v71[3], v716[0], v716[1], v716[2], v716[3], v717[0], v717[1], v717[2], v717[3]) };
																	v720 = ceq_r(v718, splat(0u32 as u32));
																	v721 = and_r(v712, v720);
																	v722 = bsl_r(v721, splat(8u32 as u32), v710);
																	v723 = orr_r(v711, v721);
																	v724 = bic_r(v712, v723);
																	v725 = any(&v724);
																	if v725 {
																		'b146: {
																			v735 = ceq_r(v718, splat(1u32 as u32));
																			v736 = v735;
																			v737 = and_r(v724, v736);
																			v738 = any(&v737);
																			if v738 {
																				v741 = ld64n((fp as u64).wrapping_add(16640) as u64);
																				v742 = { let c0: R<4> = splat64(a1 as u64); ibbca0afe255ad777(cx, fp.wrapping_add(20480), v737[0], v737[1], c0[0], c0[1], c0[2], c0[3], a4[0], a4[1], v645[0], v645[1], v741[0], v741[1], v741[2], v741[3]) };
																				v744 = bsl_r(v737, ceq_r(v742, splat(4294967295u32 as u32)), v735);
																				v747 = v744;
																				break 'b146;
																			} else {
																				v747 = v735;
																				break 'b146;
																			}
																		}
																		v748 = v747;
																		v749 = and_r(v724, v748);
																		v750 = bsl_r(v749, splat(if true { u32::MAX } else { 0 }), v685);
																		v752 = ceq_r(v718, splat(6u32 as u32));
																		v753 = and_r(v724, v752);
																		v754 = bsl_r(v753, splat(if true { u32::MAX } else { 0 }), v686);
																		(v728, v729, v730, v731) = (v723, v722, v750, v754);
																		break 'b134;
																	} else {
																		(v728, v729, v730, v731) = (v723, v722, v685, v686);
																		break 'b134;
																	}
																} else {
																	(v728, v729, v730, v731) = (v711, v710, v685, v686);
																	break 'b134;
																}
															}
															v732 = bic_r(v700, v728);
															v733 = any(&v732);
															if v733 {
																v756 = v682.wrapping_add(1u32);
																(v681, v682, v683, v684, v685, v686, v687) = (v732, v756, v729, v728, v730, v731, v706);
																continue 'l105;
															} else {
																(v690, v691, v692, v693, v694) = (v728, v729, v730, v731, v706);
																break 'b124;
															}
														} else {
															(v690, v691, v692, v693, v694) = (v684, v683, v685, v686, v687);
															break 'b124;
														}
													} else {
														(v690, v691, v692, v693, v694) = (v684, v683, v685, v686, v687);
														break 'b124;
													}
												}
												v695 = bic_r(v648, v690);
												v696 = any(&v695);
												if v696 {
													'b143: {
														v759 = v668;
														v760 = bic_r(v695, v759);
														v761 = any(&v760);
														if v761 {
															v764 = i89c520f2b19b165a(cx, fp.wrapping_add(20480), v760[0], v760[1], a1, v467[0], v467[1], v467[2], v467[3], v469[0], v469[1]);
															v765 = bsl_r(v760, v764, splat(4294967295u32 as u32));
															v768 = v765;
															break 'b143;
														} else {
															v768 = splat(4294967295u32 as u32);
															break 'b143;
														}
													}
													'b151: {
														v769 = and_r(v695, v759);
														v770 = any(&v769);
														if v770 {
															(v779, v780, v781) = (v769, 0u32, splat(4294967295u32 as u32));
															'l150: loop {
																'b162: {
																	v782 = any(&v779);
																	if v782 {
																		'b167: {
																			v803 = (v780 < 6u32);
																			if v803 {
																				v807 = bsl_r(v779, ceq_r(v781, splat(4294967295u32 as u32)), splat(if v803 { u32::MAX } else { 0 }));
																				v810 = v807;
																				break 'b167;
																			} else {
																				v810 = splat(if v803 { u32::MAX } else { 0 });
																				break 'b167;
																			}
																		}
																		v811 = v810;
																		v812 = and_r(v779, v811);
																		v813 = any(&v812);
																		if v813 {
																			'b189: {
																				v819 = a1.wrapping_add(((320u32.wrapping_add(4u32.wrapping_mul(7u32.wrapping_add(v780))) as u64)));
																				v820 = (((v819 as u64)) as *const u32).read_unaligned();
																				v822 = (((v820 as i64)) != (0i64 as i64));
																				if v822 {
																					v825 = (((v819 as u64)) as *const u32).read_unaligned();
																					v828 = bsl_r(v812, eq64(splat64(((v825 as i64)) as u64), v467), splat(if v822 { u32::MAX } else { 0 }));
																					v831 = v828;
																					break 'b189;
																				} else {
																					v831 = splat(if v822 { u32::MAX } else { 0 });
																					break 'b189;
																				}
																			}
																			v832 = v831;
																			v833 = and_r(v812, v832);
																			v834 = bsl_r(v833, splat(v780 as u32), v781);
																			v835 = bic_r(v812, v690);
																			v836 = any(&v835);
																			if v836 {
																				v838 = v780.wrapping_add(1u32);
																				(v779, v780, v781) = (v835, v838, v834);
																				continue 'l150;
																			} else {
																				v784 = v834;
																				break 'b162;
																			}
																		} else {
																			v784 = v781;
																			break 'b162;
																		}
																	} else {
																		v784 = v781;
																		break 'b162;
																	}
																}
																v785 = bic_r(v769, v690);
																v787 = ceq_r(v784, splat(4294967295u32 as u32));
																v788 = and_r(v785, v787);
																v789 = bsl_r(v788, splat(7u32 as u32), v691);
																v790 = orr_r(v690, v788);
																v791 = bic_r(v785, v643);
																v792 = bic_r(v791, v790);
																v794 = orr_r(v692, v693);
																v795 = and_r(v792, v794);
																v796 = bsl_r(v795, splat(5u32 as u32), v789);
																v797 = orr_r(v790, v795);
																v798 = bic_r(v792, v643);
																v799 = bic_r(v798, v797);
																v800 = bsl_r(v799, splat(5u32 as u32), v694);
																v801 = bsl_r(v799, v784, v423);
																(v774, v775, v776, v777) = (v796, v797, v800, v801);
																break 'b151;
															}
														} else {
															(v774, v775, v776, v777) = (v691, v690, v694, v423);
															break 'b151;
														}
													}
													'b165: {
														if v761 {
															v842 = eq64(v466, splat64(v80 as u64));
															v843 = and_r(v760, v842);
															v844 = bic_r(v760, v842);
															v847 = and_r(ceq_r(v666, R([vdupq_n_u32(0); 2])), v692);
															v848 = and_r(v843, v847);
															v849 = bsl_r(v848, splat(4u32 as u32), v774);
															v850 = orr_r(v775, v848);
															v851 = bic_r(v843, v643);
															v852 = bic_r(v851, v850);
															v853 = bic_r(v852, v672);
															v855 = bsl_r(v852, bsl_r(v853, splat(4u32 as u32), splat(1u32 as u32)), v776);
															v857 = ceq_r(v768, splat(4294967295u32 as u32));
															v858 = bic_r(v852, v857);
															v860 = bsl_r(v852, bsl_r(v858, v768, splat(255u32 as u32)), v777);
															v861 = bsl_r(v852, splat(1u32 as u32), splat(0u32 as u32));
															v862 = any(&v844);
															if v862 {
																'b178: {
																	v874 = and_r(v693, v105);
																	v877 = orr_r(v692, and_r(v874, ceq_r(v108, R([vdupq_n_u32(0); 2]))));
																	v878 = v877;
																	v879 = bic_r(v844, v878);
																	v880 = any(&v879);
																	if v880 {
																		'b185: {
																			v883 = v105;
																			v884 = and_r(v879, v883);
																			v885 = any(&v884);
																			if v885 {
																				'b190: {
																					v902 = eq64(v467, v73);
																					v903 = v902;
																					v904 = bic_r(v884, v903);
																					v905 = any(&v904);
																					if v905 {
																						v911 = { let c0: R<4> = splat64(a0 as u64); i2392603bcca046d9(cx, fp.wrapping_add(20480), v904[0], v904[1], c0[0], c0[1], c0[2], c0[3], v467[0], v467[1], v467[2], v467[3]) };
																						v912 = bsl_r(v904, v911, v902);
																						v915 = v912;
																						break 'b190;
																					} else {
																						v915 = v902;
																						break 'b190;
																					}
																				}
																				v916 = bsl_r(v884, v915, v105);
																				v908 = v916;
																				break 'b185;
																			} else {
																				v908 = v105;
																				break 'b185;
																			}
																		}
																		v909 = bsl_r(v879, v908, v877);
																		v888 = v909;
																		break 'b178;
																	} else {
																		v888 = v877;
																		break 'b178;
																	}
																}
																v891 = orr_r(v666, and_r(v888, v424));
																v892 = bic_r(v844, v891);
																v893 = v888;
																v894 = bic_r(v892, v893);
																v897 = bsl_r(v844, bsl_r(v892, bsl_r(v894, splat(3u32 as u32), splat(2u32 as u32)), splat(1u32 as u32)), v855);
																v898 = bic_r(v844, v857);
																v900 = bsl_r(v844, bsl_r(v898, v768, splat(255u32 as u32)), v860);
																(v865, v866, v867, v868, v869) = (v850, v897, v900, v861, v849);
																break 'b165;
															} else {
																(v865, v866, v867, v868, v869) = (v850, v855, v860, v861, v849);
																break 'b165;
															}
														} else {
															(v865, v866, v867, v868, v869) = (v775, v776, v777, splat(0u32 as u32), v774);
															break 'b165;
														}
													}
													v870 = bic_r(v695, v643);
													v871 = bic_r(v870, v865);
													v872 = any(&v871);
													if v872 {
														'b188: {
															v918 = ceq_r(v866, splat(1u32 as u32));
															v921 = orr_r(v918, ceq_r(v866, splat(2u32 as u32)));
															v922 = and_r(v871, v921);
															v923 = any(&v922);
															if v923 {
																'b191: {
																	v927 = ceq_r(v768, splat(4294967295u32 as u32));
																	v928 = bic_r(v922, v927);
																	v929 = any(&v928);
																	if v929 {
																		v985 = ceq_r(v768, splat(2u32 as u32));
																		v986 = bic_r(v928, v985);
																		v988 = ceq_r(v768, splat(3u32 as u32));
																		v989 = bic_r(v986, v988);
																		v991 = ceq_r(v768, splat(6u32 as u32));
																		v992 = bic_r(v989, v991);
																		v996 = bsl_r(v928, bsl_r(v986, bsl_r(v989, bsl_r(v992, splat(1u32 as u32), splat(4294967295u32 as u32)), splat(2u32 as u32)), splat(3u32 as u32)), splat(4294967295u32 as u32));
																		v999 = v996;
																		break 'b191;
																	} else {
																		v999 = splat(4294967295u32 as u32);
																		break 'b191;
																	}
																}
																'b201: {
																	v1001 = cne_r(v999, splat(4294967295u32 as u32));
																	v1002 = and_r(v922, v1001);
																	v1003 = any(&v1002);
																	if v1003 {
																		'b205: {
																			v1005 = ld64n((fp as u64).wrapping_add(13824) as u64);
																			v1007 = { let c0: R<4> = cat_w(v999, R([vdupq_n_u32(0); 2])); i589ba6386a44d88f(cx, fp.wrapping_add(20480), v1002[0], v1002[1], a0, v71[0], v71[1], v71[2], v71[3], v72[0], v72[1], v72[2], v72[3], v1005[0], v1005[1], v1005[2], v1005[3], v465[0], v465[1], v465[2], v465[3], c0[0], c0[1], c0[2], c0[3]) };
																			v1008 = cne_r(v1007, splat(4294967295u32 as u32));
																			v1009 = v1008;
																			v1010 = and_r(v1002, v1009);
																			v1011 = any(&v1010);
																			if v1011 {
																				v1021 = cat_w(v1007, R([vdupq_n_u32(0); 2]));
																				v1022 = fla((fp as u64).wrapping_add(18432), 8);
																				v1023 = { let c0: R<4> = splat64(a0 as u64); i1376f5d4891293df(cx, fp.wrapping_add(20480), v1010[0], v1010[1], c0[0], c0[1], c0[2], c0[3], v71[0], v71[1], v71[2], v71[3], v1021[0], v1021[1], v1021[2], v1021[3], v1022[0], v1022[1], v1022[2], v1022[3]) };
																				v1025 = bsl_r(v1010, ceq_r(v1023, splat(1u32 as u32)), v1008);
																				v1028 = v1025;
																				break 'b205;
																			} else {
																				v1028 = v1008;
																				break 'b205;
																			}
																		}
																		v1029 = v1028;
																		v1030 = and_r(v1002, v1029);
																		v1031 = any(&v1030);
																		if v1031 {
																			v1033 = fla((fp as u64).wrapping_add(18432), 8);
																			v1034 = ld64n((fp as u64).wrapping_add(18432) as u64);
																			v1035 = { let c0: R<4> = splat64(a1 as u64); ibbca0afe255ad777(cx, fp.wrapping_add(20480), v1030[0], v1030[1], c0[0], c0[1], c0[2], c0[3], a4[0], a4[1], v645[0], v645[1], v1034[0], v1034[1], v1034[2], v1034[3]) };
																			v1037 = cne_r(v1035, splat(4294967295u32 as u32));
																			v1038 = and_r(v1030, v1037);
																			v1039 = any(&v1038);
																			if v1039 {
																				'b226: {
																					v1044 = add_r(a4, mul_r(splat(4u32 as u32), add_r(v1035, splat(1u32 as u32))));
																					v1047 = ld_u32((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v1038, v1044), 1);
																					v1049 = and_r(({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(v1047.0[r], vdupq_n_s32(-(((8u32 as u32) % 32) as i32))); r += 1; } R(_o) }), splat(255u32 as u32));
																					v1050 = clt_r(v1049, splat(6u32 as u32));
																					v1051 = v1050;
																					v1052 = and_r(v1038, v1051);
																					v1053 = any(&v1052);
																					if v1053 {
																						v1057 = and_r(({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(v1047.0[r], vdupq_n_s32(-(((16u32 as u32) % 32) as i32))); r += 1; } R(_o) }), splat(255u32 as u32));
																						v1059 = ceq_r(v1049, splat(2u32 as u32));
																						v1060 = bic_r(v1052, v1059);
																						v1062 = ceq_r(v1049, splat(3u32 as u32));
																						v1063 = bic_r(v1060, v1062);
																						v1065 = ceq_r(v1049, splat(6u32 as u32));
																						v1066 = bic_r(v1063, v1065);
																						v1071 = bsl_r(v1052, ceq_r(v1057, bsl_r(v1060, bsl_r(v1063, bsl_r(v1066, splat(1u32 as u32), splat(4294967295u32 as u32)), splat(2u32 as u32)), splat(3u32 as u32))), v1050);
																						v1074 = v1071;
																						break 'b226;
																					} else {
																						v1074 = v1050;
																						break 'b226;
																					}
																				}
																				v1075 = v1074;
																				v1076 = and_r(v1038, v1075);
																				v1077 = bsl_r(v1076, v1047, splat(4294967295u32 as u32));
																				v1014 = v1077;
																				break 'b201;
																			} else {
																				v1014 = splat(4294967295u32 as u32);
																				break 'b201;
																			}
																		} else {
																			v1014 = splat(4294967295u32 as u32);
																			break 'b201;
																		}
																	} else {
																		v1014 = splat(4294967295u32 as u32);
																		break 'b201;
																	}
																}
																'b212: {
																	v1016 = cne_r(v1014, splat(4294967295u32 as u32));
																	v1017 = and_r(v922, v1016);
																	v1018 = bic_r(v922, v1016);
																	v1019 = any(&v1017);
																	if v1019 {
																		v1080 = bsl_r(v1017, and_r(v1014, splat(255u32 as u32)), splat(255u32 as u32));
																		v1083 = v1080;
																		break 'b212;
																	} else {
																		v1083 = splat(255u32 as u32);
																		break 'b212;
																	}
																}
																v1088 = orr_r(ceq_r(and_r(v74, ceq_r(v768, splat(6u32 as u32))), R([vdupq_n_u32(0); 2])), v666);
																v1089 = and_r(v1018, v1088);
																v1090 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(12288)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) };
																v1091 = bsl_r(v1089, v1090, splat(4294967295u32 as u32));
																v1092 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(12288)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) };
																v1093 = bsl_r(v1089, v1092, v1083);
																v1094 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(12288)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) };
																{ let v = add_r(v1094, splat(1u32 as u32)); { let o: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(12288)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let w: R<2> = bsl_r(v1089, v, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(12288)).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } }
																(v932, v933) = (v1091, v1093);
																break 'b188;
															} else {
																(v932, v933) = (splat(4294967295u32 as u32), splat(255u32 as u32));
																break 'b188;
															}
														}
														v935 = add_r(a4, mul_r(splat(4u32 as u32), v645));
														{ let i = words2(v935); stj_u32(v871, v866, |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
														v941 = add_r(a4, mul_r(splat(4u32 as u32), add_r(v645, splat(1u32 as u32))));
														v943 = add64(splat64(a1 as u64), cat_w(v941, R([vdupq_n_u32(0); 2])));
														{ let i = words2(v941); stj_u32(v871, (lo::<2, 4>(v467)), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
														v948 = add_r(a4, mul_r(splat(4u32 as u32), add_r(v645, splat(2u32 as u32))));
														{ let i = words2(v948); stj_u32(v871, v469, |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
														v954 = add_r(a4, mul_r(splat(4u32 as u32), add_r(v645, splat(3u32 as u32))));
														v956 = add64(splat64(a1 as u64), cat_w(v954, R([vdupq_n_u32(0); 2])));
														v958 = orr_r(v867, ({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(v679.0[r], vdupq_n_s32((((8u32 as u32) % 32) as i32))); r += 1; } R(_o) }));
														{ let i = words2(v954); stj_u32(v871, orr_r(v958, ({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(v868.0[r], vdupq_n_s32((((16u32 as u32) % 32) as i32))); r += 1; } R(_o) })), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
														v964 = add_r(a4, mul_r(splat(4u32 as u32), add_r(v645, splat(4u32 as u32))));
														v966 = add64(splat64(a1 as u64), cat_w(v964, R([vdupq_n_u32(0); 2])));
														v967 = ld64n((fp as u64).wrapping_add(13824) as u64);
														{ let i = words2(v964); stj_u32(v871, (lo::<2, 4>(v967)), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
														v972 = add_r(a4, mul_r(splat(4u32 as u32), add_r(v645, splat(5u32 as u32))));
														v974 = add64(splat64(a1 as u64), cat_w(v972, R([vdupq_n_u32(0); 2])));
														{ let i = words2(v972); stj_u32(v871, (lo::<2, 4>(v465)), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
														v979 = add_r(a4, mul_r(splat(4u32 as u32), add_r(v645, splat(6u32 as u32))));
														{ let i = words2(v979); stj_u32(v871, v932, |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
														(v1098, v1099, v1100) = (v871, 0u32, splat(0u32 as u32));
														'l192: loop {
															'b204: {
																v1101 = any(&v1098);
																if v1101 {
																	v1120 = clt_r(splat(v1099 as u32), v469);
																	v1121 = and_r(v1098, v1120);
																	v1122 = any(&v1121);
																	if v1122 {
																		'b215: {
																			v1125 = ld64n((fp as u64).wrapping_add(13824) as u64);
																			v1127 = { let c0: R<4> = splat64(((v1099 as i64)) as u64); i589ba6386a44d88f(cx, fp.wrapping_add(20480), v1121[0], v1121[1], a0, v71[0], v71[1], v71[2], v71[3], v72[0], v72[1], v72[2], v72[3], v1125[0], v1125[1], v1125[2], v1125[3], v465[0], v465[1], v465[2], v465[3], c0[0], c0[1], c0[2], c0[3]) };
																			v1128 = cat_w(v1127, R([vdupq_n_u32(0); 2]));
																			v1129 = fla((fp as u64).wrapping_add(18432), 8);
																			v1130 = { let c0: R<4> = splat64(a0 as u64); i1376f5d4891293df(cx, fp.wrapping_add(20480), v1121[0], v1121[1], c0[0], c0[1], c0[2], c0[3], v71[0], v71[1], v71[2], v71[3], v1128[0], v1128[1], v1128[2], v1128[3], v1129[0], v1129[1], v1129[2], v1129[3]) };
																			v1131 = add_r(v645, splat(8u32 as u32));
																			v1133 = add_r(v1131, splat(4u32.wrapping_mul(v1099) as u32));
																			v1135 = add_r(a4, mul_r(splat(4u32 as u32), v1133));
																			v1137 = add64(splat64(a1 as u64), cat_w(v1135, R([vdupq_n_u32(0); 2])));
																			{ let i = words2(v1135); stj_u32(v1121, splat(0u32 as u32), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																			v1140 = ceq_r(v1130, splat(1u32 as u32));
																			v1141 = and_r(v1121, v1140);
																			v1142 = any(&v1141);
																			if v1142 {
																				v1145 = ld64n((fp as u64).wrapping_add(18432) as u64);
																				v1146 = { let c0: R<4> = splat64(a1 as u64); ibbca0afe255ad777(cx, fp.wrapping_add(20480), v1141[0], v1141[1], c0[0], c0[1], c0[2], c0[3], a4[0], a4[1], v1133[0], v1133[1], v1145[0], v1145[1], v1145[2], v1145[3]) };
																				v1147 = cne_r(v1146, splat(4294967295u32 as u32));
																				v1150 = and_r(v1147, cge_r(v1146, v645));
																				v1151 = and_r(v1141, v1150);
																				v1152 = bic_r(v1141, v1150);
																				v1153 = bsl_r(v1151, splat(3u32 as u32), v1130);
																				v1156 = add_r(a4, mul_r(splat(4u32 as u32), add_r(v1146, splat(1u32 as u32))));
																				v1158 = add64(splat64(a1 as u64), cat_w(v1156, R([vdupq_n_u32(0); 2])));
																				v1159 = ld_u32(base_on(&v1151, 0u64.wrapping_add((a1 as u64))), ix_on(v1151, v1156), 1);
																				v1160 = bsl_r(v1151, v1159, splat(0u32 as u32));
																				v1161 = any(&v1152);
																				if v1161 {
																					v1204 = v1147;
																					v1205 = and_r(v1152, v1204);
																					v1206 = bic_r(v1152, v1204);
																					v1207 = bsl_r(v1205, splat(2u32 as u32), v1153);
																					v1208 = ld_u32(base_on(&v1205, 0u64.wrapping_add((a1 as u64))), ix_on(v1205, v1156), 1);
																					v1209 = bsl_r(v1205, v1208, v1160);
																					v1210 = any(&v1206);
																					if v1210 {
																						'b227: {
																							v1214 = and_r(v74, cne_r(v768, splat(4294967295u32 as u32)));
																							v1217 = and_r(v1214, splat(if ((v1099 == 0u32)) { u32::MAX } else { 0 }));
																							v1218 = and_r(v1206, v1217);
																							v1219 = bic_r(v1206, v1217);
																							v1220 = any(&v1218);
																							if v1220 {
																								v1223 = bsl_r(v1218, splat(65535u32 as u32), v1209);
																								v1226 = v1223;
																								break 'b227;
																							} else {
																								v1226 = v1209;
																								break 'b227;
																							}
																						}
																						v1227 = any(&v1219);
																						if v1227 {
																							v1230 = ceq_r(v768, splat(4294967295u32 as u32));
																							v1231 = bic_r(v1219, v1230);
																							v1234 = orr_r(v933, ({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(bsl_r(v1231, v768, splat(254u32 as u32)).0[r], vdupq_n_s32((((8u32 as u32) % 32) as i32))); r += 1; } R(_o) }));
																							v1237 = bsl_r(v1219, orr_r(v1234, splat(v1099.wrapping_shl(16u32 as u32) as u32)), v1226);
																							(v1164, v1165) = (v1207, v1237);
																							break 'b215;
																						} else {
																							(v1164, v1165) = (v1207, v1226);
																							break 'b215;
																						}
																					} else {
																						(v1164, v1165) = (v1207, v1209);
																						break 'b215;
																					}
																				} else {
																					(v1164, v1165) = (v1153, v1160);
																					break 'b215;
																				}
																			} else {
																				(v1164, v1165) = (v1130, splat(0u32 as u32));
																				break 'b215;
																			}
																		}
																		v1166 = ceq_r(v1164, splat(2u32 as u32));
																		v1168 = orr_r(v1166, ceq_r(v1164, splat(4u32 as u32)));
																		v1171 = orr_r(v1168, ceq_r(v1164, splat(5u32 as u32)));
																		v1172 = and_r(v1121, v1171);
																		v1175 = bsl_r(v1172, orr_r(v1100, splat(1u32.wrapping_shl(v1099 as u32) as u32)), v1100);
																		{ let i = words2(v1135); stj_u32(v1121, v1164, |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																		v1179 = add_r(a4, mul_r(splat(4u32 as u32), add_r(v1133, splat(1u32 as u32))));
																		{ let i = words2(v1179); stj_u32(v1121, v1165, |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																		v1185 = add_r(a4, mul_r(splat(4u32 as u32), add_r(v1133, splat(2u32 as u32))));
																		v1187 = add64(splat64(a1 as u64), cat_w(v1185, R([vdupq_n_u32(0); 2])));
																		v1188 = ld64n((fp as u64).wrapping_add(18432) as u64);
																		{ let i = words2(v1185); stj_u32(v1121, (lo::<2, 4>(v1188)), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																		v1193 = add_r(a4, mul_r(splat(4u32 as u32), add_r(v1133, splat(3u32 as u32))));
																		v1195 = add64(splat64(a1 as u64), cat_w(v1193, R([vdupq_n_u32(0); 2])));
																		v1196 = ld64n((fp as u64).wrapping_add(18432) as u64);
																		{ let i = words2(v1193); stj_u32(v1121, (lo::<2, 4>(shr64(v1196, (32u64 as u32) % 64))), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																		v1201 = bic_r(v1121, v865);
																		v1202 = any(&v1201);
																		if v1202 {
																			v1240 = v1099.wrapping_add(1u32);
																			(v1098, v1099, v1100) = (v1201, v1240, v1175);
																			continue 'l192;
																		} else {
																			v1103 = v1175;
																			break 'b204;
																		}
																	} else {
																		v1103 = v1100;
																		break 'b204;
																	}
																} else {
																	v1103 = v1100;
																	break 'b204;
																}
															}
															v1106 = add_r(a4, mul_r(splat(4u32 as u32), add_r(v645, splat(7u32 as u32))));
															{ let i = words2(v1106); stj_u32(v871, v1103, |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
															v1113 = bsl_r(v871, add_r(v645, add_r(splat(8u32 as u32), mul_r(splat(4u32 as u32), v469))), v645);
															v1115 = ne64(v466, splat64(v77 as u64));
															v1116 = and_r(v871, v1115);
															v1117 = bsl_r(v1116, splat(if false { u32::MAX } else { 0 }), v424);
															(v653, v654, v655, v656, v657, v658) = (v865, v1113, v869, v866, v867, v1117);
															break 'b88;
														}
													} else {
														(v653, v654, v655, v656, v657, v658) = (v865, v645, v869, v866, v867, v424);
														break 'b88;
													}
												} else {
													(v653, v654, v655, v656, v657, v658) = (v690, v645, v691, v694, v423, v424);
													break 'b88;
												}
											}
										} else {
											(v653, v654, v655, v656, v657, v658) = (v644, v645, v646, v422, v423, v424);
											break 'b88;
										}
									}
									v659 = bic_r(v435, v653);
									v660 = any(&v659);
									if v660 {
										v1243 = v417.wrapping_add(1u32);
										(v416, v417, v418, v419, v420, v421, v422, v423, v424) = (v659, v1243, v460, v654, v653, v655, v656, v657, v658);
										continue 'l33;
									} else {
										(v427, v428, v429) = (v653, v654, v655);
										break 'b45;
									}
								} else {
									(v427, v428, v429) = (v420, v419, v421);
									break 'b45;
								}
							} else {
								(v427, v428, v429) = (v420, v419, v421);
								break 'b45;
							}
						}
						v430 = bic_r(v270, v427);
						v431 = any(&v430);
						if v431 {
							'b62: {
								v1246 = and_r(v430, v188);
								v1247 = any(&v1246);
								if v1247 {
									v1251 = add_r(a4, mul_r(splat(4u32 as u32), v428));
									stg_u32_o((0u64.wrapping_add((a1 as u64))) as *mut u8, v1251, 1, v1246, splat(8u32 as u32));
									v1257 = add_r(a4, mul_r(splat(4u32 as u32), add_r(v428, splat(1u32 as u32))));
									stg_u32_o((0u64.wrapping_add((a1 as u64))) as *mut u8, v1257, 1, v1246, v124);
									v1263 = add_r(a4, mul_r(splat(4u32 as u32), add_r(v428, splat(2u32 as u32))));
									stg_u32_o((0u64.wrapping_add((a1 as u64))) as *mut u8, v1263, 1, v1246, splat(0u32 as u32));
									v1269 = add_r(a4, mul_r(splat(4u32 as u32), add_r(v428, splat(3u32 as u32))));
									stg_u32_o((0u64.wrapping_add((a1 as u64))) as *mut u8, v1269, 1, v1246, splat(255u32 as u32));
									v1275 = add_r(a4, mul_r(splat(4u32 as u32), add_r(v428, splat(4u32 as u32))));
									stg_u32_o((0u64.wrapping_add((a1 as u64))) as *mut u8, v1275, 1, v1246, splat(4294967295u32 as u32));
									v1281 = add_r(a4, mul_r(splat(4u32 as u32), add_r(v428, splat(5u32 as u32))));
									stg_u32_o((0u64.wrapping_add((a1 as u64))) as *mut u8, v1281, 1, v1246, splat(4294967295u32 as u32));
									v1287 = add_r(a4, mul_r(splat(4u32 as u32), add_r(v428, splat(6u32 as u32))));
									stg_u32_o((0u64.wrapping_add((a1 as u64))) as *mut u8, v1287, 1, v1246, splat(4294967295u32 as u32));
									v1293 = add_r(a4, mul_r(splat(4u32 as u32), add_r(v428, splat(7u32 as u32))));
									stg_u32_o((0u64.wrapping_add((a1 as u64))) as *mut u8, v1293, 1, v1246, splat(0u32 as u32));
									v1297 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(12288)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) };
									{ let i = words2(v200); stj_u32(v1246, v1297, |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
									v1299 = bsl_r(v1246, splat(0u32 as u32), v429);
									v1300 = orr_r(v427, v1246);
									(v1303, v1304) = (v1300, v1299);
									break 'b62;
								} else {
									(v1303, v1304) = (v427, v429);
									break 'b62;
								}
							}
							v1305 = bic_r(v430, v1303);
							v1306 = any(&v1305);
							if v1306 {
								v1309 = add_r(a4, mul_r(splat(4u32 as u32), v428));
								stg_u32_o((0u64.wrapping_add((a1 as u64))) as *mut u8, v1309, 1, v1305, splat(6u32 as u32));
								v1315 = add_r(a4, mul_r(splat(4u32 as u32), add_r(v428, splat(1u32 as u32))));
								stg_u32_o((0u64.wrapping_add((a1 as u64))) as *mut u8, v1315, 1, v1305, v124);
								v1321 = add_r(a4, mul_r(splat(4u32 as u32), add_r(v428, splat(2u32 as u32))));
								stg_u32_o((0u64.wrapping_add((a1 as u64))) as *mut u8, v1321, 1, v1305, v110);
								v1327 = add_r(a4, mul_r(splat(4u32 as u32), add_r(v428, splat(3u32 as u32))));
								stg_u32_o((0u64.wrapping_add((a1 as u64))) as *mut u8, v1327, 1, v1305, splat(255u32 as u32));
								v1333 = add_r(a4, mul_r(splat(4u32 as u32), add_r(v428, splat(4u32 as u32))));
								stg_u32_o((0u64.wrapping_add((a1 as u64))) as *mut u8, v1333, 1, v1305, splat(4294967295u32 as u32));
								v1339 = add_r(a4, mul_r(splat(4u32 as u32), add_r(v428, splat(5u32 as u32))));
								stg_u32_o((0u64.wrapping_add((a1 as u64))) as *mut u8, v1339, 1, v1305, splat(4294967295u32 as u32));
								v1345 = add_r(a4, mul_r(splat(4u32 as u32), add_r(v428, splat(6u32 as u32))));
								stg_u32_o((0u64.wrapping_add((a1 as u64))) as *mut u8, v1345, 1, v1305, splat(4294967295u32 as u32));
								(v1351, v1352, v1353, v1354, v1355) = (v1305, 0u32, v1304, v1303, splat(0u32 as u32));
								'l71: loop {
									'b82: {
										v1356 = any(&v1351);
										if v1356 {
											v1365 = clt_r(splat(v1352 as u32), v110);
											v1366 = and_r(v1351, v1365);
											v1367 = any(&v1366);
											if v1367 {
												'b101: {
													v1371 = if9ec72729de04961(cx, fp.wrapping_add(20480), v1366[0], v1366[1], a0, v71[0], v71[1], v71[2], v71[3], v72[0], v72[1], v72[2], v72[3], v109, v109, ((v1352 as i64)));
													v1373 = ceq_r(v1371, splat(4294967295u32 as u32));
													v1374 = and_r(v1366, v1373);
													v1375 = bsl_r(v1374, splat(8u32 as u32), v1353);
													v1376 = orr_r(v1354, v1374);
													v1377 = bic_r(v1366, v1376);
													v1378 = any(&v1377);
													if v1378 {
														'b106: {
															v1381 = cat_w(v1371, R([vdupq_n_u32(0); 2]));
															v1382 = fla((fp as u64).wrapping_add(13824), 8);
															v1383 = { let c0: R<4> = splat64(a0 as u64); i1376f5d4891293df(cx, fp.wrapping_add(20480), v1377[0], v1377[1], c0[0], c0[1], c0[2], c0[3], v71[0], v71[1], v71[2], v71[3], v1381[0], v1381[1], v1381[2], v1381[3], v1382[0], v1382[1], v1382[2], v1382[3]) };
															v1384 = add_r(v428, splat(8u32 as u32));
															v1386 = add_r(v1384, splat(4u32.wrapping_mul(v1352) as u32));
															v1388 = ceq_r(v1383, splat(1u32 as u32));
															v1389 = and_r(v1377, v1388);
															v1390 = bic_r(v1377, v1388);
															v1391 = any(&v1389);
															if v1391 {
																v1400 = ld64n((fp as u64).wrapping_add(13824) as u64);
																v1401 = { let c0: R<4> = splat64(a1 as u64); ibbca0afe255ad777(cx, fp.wrapping_add(20480), v1389[0], v1389[1], c0[0], c0[1], c0[2], c0[3], a4[0], a4[1], v428[0], v428[1], v1400[0], v1400[1], v1400[2], v1400[3]) };
																v1403 = ceq_r(v1401, splat(4294967295u32 as u32));
																v1404 = and_r(v1389, v1403);
																v1405 = bsl_r(v1404, splat(6u32 as u32), v1375);
																v1406 = orr_r(v1376, v1404);
																v1407 = bic_r(v1389, v1406);
																v1408 = bsl_r(v1407, splat(2u32 as u32), v1383);
																v1411 = add_r(a4, mul_r(splat(4u32 as u32), add_r(v1401, splat(1u32 as u32))));
																v1414 = ld_u32(base_on(&v1407, 0u64.wrapping_add((a1 as u64))), ix_on(v1407, v1411), 1);
																v1415 = bsl_r(v1407, v1414, splat(0u32 as u32));
																(v1418, v1419, v1420, v1421) = (v1408, v1405, v1406, v1415);
																break 'b106;
															} else {
																(v1418, v1419, v1420, v1421) = (v1383, v1375, v1376, splat(0u32 as u32));
																break 'b106;
															}
														}
														v1423 = ceq_r(v1418, splat(6u32 as u32));
														v1424 = and_r(v1390, v1423);
														v1425 = bic_r(v1390, v1423);
														v1426 = bsl_r(v1424, splat(6u32 as u32), v1419);
														v1427 = orr_r(v1420, v1424);
														v1429 = ceq_r(v1418, splat(0u32 as u32));
														v1430 = and_r(v1425, v1429);
														v1431 = bsl_r(v1430, splat(8u32 as u32), v1426);
														v1432 = orr_r(v1427, v1430);
														v1433 = bic_r(v1377, v1432);
														v1434 = any(&v1433);
														if v1434 {
															v1438 = bsl_r(v1433, orr_r(v1355, splat(1u32.wrapping_shl(v1352 as u32) as u32)), v1355);
															v1440 = add_r(a4, mul_r(splat(4u32 as u32), v1386));
															{ let i = words2(v1440); stj_u32(v1433, v1418, |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
															v1446 = add_r(a4, mul_r(splat(4u32 as u32), add_r(v1386, splat(1u32 as u32))));
															{ let i = words2(v1446); stj_u32(v1433, v1421, |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
															v1452 = add_r(a4, mul_r(splat(4u32 as u32), add_r(v1386, splat(2u32 as u32))));
															v1454 = add64(splat64(a1 as u64), cat_w(v1452, R([vdupq_n_u32(0); 2])));
															v1455 = ld64n((fp as u64).wrapping_add(13824) as u64);
															{ let i = words2(v1452); stj_u32(v1433, (lo::<2, 4>(v1455)), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
															v1460 = add_r(a4, mul_r(splat(4u32 as u32), add_r(v1386, splat(3u32 as u32))));
															v1462 = add64(splat64(a1 as u64), cat_w(v1460, R([vdupq_n_u32(0); 2])));
															v1463 = ld64n((fp as u64).wrapping_add(13824) as u64);
															{ let i = words2(v1460); stj_u32(v1433, (lo::<2, 4>(shr64(v1463, (32u64 as u32) % 64))), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
															(v1394, v1395, v1396) = (v1432, v1431, v1438);
															break 'b101;
														} else {
															(v1394, v1395, v1396) = (v1432, v1431, v1355);
															break 'b101;
														}
													} else {
														(v1394, v1395, v1396) = (v1376, v1375, v1355);
														break 'b101;
													}
												}
												v1397 = bic_r(v1366, v1394);
												v1398 = any(&v1397);
												if v1398 {
													v1470 = v1352.wrapping_add(1u32);
													(v1351, v1352, v1353, v1354, v1355) = (v1397, v1470, v1395, v1394, v1396);
													continue 'l71;
												} else {
													(v1358, v1359, v1360) = (v1394, v1396, v1395);
													break 'b82;
												}
											} else {
												(v1358, v1359, v1360) = (v1354, v1355, v1353);
												break 'b82;
											}
										} else {
											(v1358, v1359, v1360) = (v1354, v1355, v1353);
											break 'b82;
										}
									}
									v1361 = bic_r(v1305, v1358);
									v1362 = any(&v1361);
									if v1362 {
										v1475 = add_r(a4, mul_r(splat(4u32 as u32), add_r(v428, splat(7u32 as u32))));
										stg_u32_o((0u64.wrapping_add((a1 as u64))) as *mut u8, v1475, 1, v1361, v1359);
										v1479 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(12288)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) };
										{ let i = words2(v200); stj_u32(v1361, v1479, |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
										v1481 = bsl_r(v1361, splat(0u32 as u32), v1360);
										v89 = v1481;
										break 'b4;
									} else {
										v89 = v1360;
										break 'b4;
									}
								}
							} else {
								v89 = v1304;
								break 'b4;
							}
						} else {
							v89 = v429;
							break 'b4;
						}
					}
				} else {
					v89 = v268;
					break 'b4;
				}
			}
		} else {
			v89 = splat(0u32 as u32);
			break 'b4;
		}
	}
	return v89;
}

/// `clif_bloom_mask`, called.
pub(super) unsafe extern "C" fn i9305318ad65b0a5d(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0_0: uint32x4_t, a0_1: uint32x4_t, a0_2: uint32x4_t, a0_3: uint32x4_t, a1_0: uint32x4_t, a1_1: uint32x4_t, a2_0: uint32x4_t, a2_1: uint32x4_t, a2_2: uint32x4_t, a2_3: uint32x4_t) -> R<4> {
	let k = R([k_0, k_1]);
	let a0 = R([a0_0, a0_1, a0_2, a0_3]);
	let a1 = R([a1_0, a1_1]);
	let a2 = R([a2_0, a2_1, a2_2, a2_3]);
	let mut v4: R<2>;
	let mut v11: u64;
	let mut v13: R<2>;
	let mut v14: R<2>;
	let mut v15: bool;
	let mut v23: R<4>;
	let mut v30: R<4>;
	let mut v37: R<4>;
	let mut v44: R<4>;
	let mut v51: R<4>;
	let mut v55: R<4>;
	let mut v53: R<4>;
	'b3: {
		v4 = k;
		v11 = (l64(a0)[first(&v4) & 7] as u64);
		v13 = eq64(a0, splat64(v11 as u64));
		v14 = bic_r(v4, v13);
		v15 = any(&v14);
		if v15 {
			v23 = orr_r(splat64(0u64 as u64), shlv64(splat64(1u64 as u64), and_r(lo::<2, 4>(cat_w(and_r(and_r((lo::<2, 4>(shr64(a2, (0u64 as u32) % 64))), splat(63u32 as u32)), splat(63u32 as u32)), R([vdupq_n_u32(0); 2]))), splat(63))));
			v30 = orr_r(v23, shlv64(splat64(1u64 as u64), and_r(lo::<2, 4>(cat_w(and_r(and_r((lo::<2, 4>(shr64(a2, (6u64 as u32) % 64))), splat(63u32 as u32)), splat(63u32 as u32)), R([vdupq_n_u32(0); 2]))), splat(63))));
			v37 = orr_r(v30, shlv64(splat64(1u64 as u64), and_r(lo::<2, 4>(cat_w(and_r(and_r((lo::<2, 4>(shr64(a2, (12u64 as u32) % 64))), splat(63u32 as u32)), splat(63u32 as u32)), R([vdupq_n_u32(0); 2]))), splat(63))));
			v44 = orr_r(v37, shlv64(splat64(1u64 as u64), and_r(lo::<2, 4>(cat_w(and_r(and_r((lo::<2, 4>(shr64(a2, (18u64 as u32) % 64))), splat(63u32 as u32)), splat(63u32 as u32)), R([vdupq_n_u32(0); 2]))), splat(63))));
			v51 = orr_r(v44, shlv64(splat64(1u64 as u64), and_r(lo::<2, 4>(cat_w(and_r(and_r((lo::<2, 4>(shr64(a2, (24u64 as u32) % 64))), splat(63u32 as u32)), splat(63u32 as u32)), R([vdupq_n_u32(0); 2]))), splat(63))));
			v55 = v51;
			break 'b3;
		} else {
			v53 = ic8942f42a3753fd5(cx, fp.wrapping_add(0), v4[0], v4[1], v11, a1[0], a1[1], a2[0], a2[1], a2[2], a2[3]);
			v55 = v53;
			break 'b3;
		}
	}
	return v55;
}

/// `probe_built`, called.
pub(super) unsafe extern "C" fn i931f66f7cc6127da(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0_0: uint32x4_t, a0_1: uint32x4_t, a0_2: uint32x4_t, a0_3: uint32x4_t, a1_0: uint32x4_t, a1_1: uint32x4_t, a2_0: uint32x4_t, a2_1: uint32x4_t, a2_2: uint32x4_t, a2_3: uint32x4_t, a3_0: uint32x4_t, a3_1: uint32x4_t, a4_0: uint32x4_t, a4_1: uint32x4_t, a4_2: uint32x4_t, a4_3: uint32x4_t) -> R<4> {
	let k = R([k_0, k_1]);
	let a0 = R([a0_0, a0_1, a0_2, a0_3]);
	let a1 = R([a1_0, a1_1]);
	let a2 = R([a2_0, a2_1, a2_2, a2_3]);
	let a3 = R([a3_0, a3_1]);
	let a4 = R([a4_0, a4_1, a4_2, a4_3]);
	let mut v2: R<2>;
	let mut v9: R<2>;
	let mut v10: u64;
	let mut v15: u32;
	let mut v18: R<2>;
	let mut v19: R<2>;
	let mut v20: bool;
	let mut v22: R<4>;
	let mut v25: R<2>;
	let mut v26: R<4>;
	let mut v27: R<2>;
	let mut v28: bool;
	let mut v34: R<2>;
	let mut v35: R<2>;
	let mut v36: R<2>;
	let mut v37: R<2>;
	let mut v38: R<2>;
	let mut v39: R<4>;
	let mut v32: R<4>;
	let mut v40: bool;
	let mut v45: R<2>;
	let mut v46: R<2>;
	let mut v47: bool;
	let mut v50: R<4>;
	let mut v51: u64;
	let mut v53: R<2>;
	let mut v54: R<2>;
	let mut v55: bool;
	let mut v42: R<4>;
	let mut v58: u64;
	let mut v59: u64;
	let mut v63: u64;
	let mut v64: u64;
	let mut v69: R<2>;
	let mut v71: R<2>;
	let mut v73: R<2>;
	let mut v74: R<2>;
	let mut v75: R<2>;
	let mut v76: R<2>;
	let mut v78: R<4>;
	let mut v79: R<2>;
	let mut v81: R<2>;
	let mut v82: R<2>;
	let mut v83: bool;
	let mut v86: R<4>;
	let mut v87: R<4>;
	let mut v92: R<2>;
	'b3: {
		v2 = k;
		v9 = R([vdupq_n_u32(0); 2]);
		v10 = 0u64;
		v15 = 0u32;
		sta_u64(a4, v2, splat64(0u64 as u64));
		v18 = ceq_r(a3, splat(0u32 as u32));
		v19 = and_r(v2, v18);
		v20 = any(&v19);
		if v20 {
			v22 = i28061b01982ce313(cx, fp.wrapping_add(12800), v19[0], v19[1], a0[0], a0[1], a0[2], a0[3], a1[0], a1[1], a2[0], a2[1], a2[2], a2[3], a3[0], a3[1]);
			(v25, v26) = (v19, v22);
			break 'b3;
		} else {
			(v25, v26) = (v9, splat64(v10 as u64));
			break 'b3;
		}
	}
	'b7: {
		v27 = bic_r(v2, v25);
		v28 = any(&v27);
		if v28 {
			(v34, v35, v36, v37, v38, v39) = (v27, a1, splat(v15 as u32), splat(v15 as u32), splat(v15 as u32), splat64(0u64 as u64));
			'l6: loop {
				'b12: {
					v40 = any(&v34);
					if v40 {
						v45 = cne_r(v35, splat(4294967295u32 as u32));
						v46 = and_r(v34, v45);
						v47 = any(&v46);
						if v47 {
							'b15: {
								v50 = fla((fp as u64).wrapping_add(7168), 80);
								v51 = (l64(a0)[first(&v46) & 7] as u64);
								v53 = eq64(a0, splat64(v51 as u64));
								v54 = bic_r(v46, v53);
								v55 = any(&v54);
								if v55 {
									v58 = (fp as u64).wrapping_add(7168);
									v59 = (fp as u64).wrapping_add(21504);
									i6098d306b71ec322(cx, fp.wrapping_add(12800), v46[0], v46[1], a0[0], a0[1], a0[2], a0[3], v35[0], v35[1], v58.wrapping_sub(v59));
									break 'b15;
								} else {
									v63 = (fp as u64).wrapping_add(7168);
									v64 = (fp as u64).wrapping_add(21504);
									i0cbfdec812daf0ed(cx, fp.wrapping_add(12800), v46[0], v46[1], v51, v35[0], v35[1], v63.wrapping_sub(v64));
									break 'b15;
								}
							}
							'b18: {
								v69 = ld_u32(((fp as u64).wrapping_add(7168).wrapping_add(44u64)) as *const u8, iota(0), 80);
								v71 = ld_u32(((fp as u64).wrapping_add(7168).wrapping_add(48u64)) as *const u8, iota(0), 80);
								v73 = ld_u32(((fp as u64).wrapping_add(7168).wrapping_add(52u64)) as *const u8, iota(0), 80);
								v74 = bsl_r(v46, v69, v36);
								v75 = bsl_r(v46, v71, v37);
								v76 = bsl_r(v46, v73, v38);
								v78 = bsl_w(v46, add64(v39, splat64(1u64 as u64)), v39);
								v79 = i50f054267057617d(cx, fp.wrapping_add(12800), v46[0], v46[1], v50[0], v50[1], v50[2], v50[3], a2[0], a2[1], a2[2], a2[3], a3[0], a3[1]);
								v81 = ceq_r(v79, R([vdupq_n_u32(0); 2]));
								v82 = and_r(v46, v81);
								v83 = any(&v82);
								if v83 {
									v86 = cat_w(sub_r(v75, v74), R([vdupq_n_u32(0); 2]));
									v87 = lda_u64(a4, v82);
									sta_u64(a4, v82, add64(v87, v86));
									break 'b18;
								} else {
									break 'b18;
								}
							}
							v92 = bic_r(v46, v25);
							(v34, v35, v36, v37, v38, v39) = (v92, v76, v74, v75, v76, v78);
							continue 'l6;
						} else {
							break 'b12;
						}
					} else {
						break 'b12;
					}
				}
				v42 = bsl_w(v27, v39, v26);
				v32 = v42;
				break 'b7;
			}
		} else {
			v32 = v26;
			break 'b7;
		}
	}
	return v32;
}

/// `probe_cmp`, called.
pub(super) unsafe extern "C" fn i9393b3756c33c21a(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0: u64, a1: u64, a2_0: uint32x4_t, a2_1: uint32x4_t, a3_0: uint32x4_t, a3_1: uint32x4_t) -> R<2> {
	let k = R([k_0, k_1]);
	let a2 = R([a2_0, a2_1]);
	let a3 = R([a3_0, a3_1]);
	let mut v1: R<2>;
	let mut v7: R<2>;
	let mut v12: i32;
	let mut v16: R<2>;
	let mut v17: u32;
	let mut v18: R<2>;
	let mut v19: R<2>;
	let mut v20: bool;
	let mut v28: R<2>;
	let mut v29: R<2>;
	let mut v30: bool;
	let mut v22: R<2>;
	let mut v23: R<2>;
	let mut v34: u64;
	let mut v40: R<4>;
	let mut v41: i64;
	let mut v43: R<2>;
	let mut v44: R<2>;
	let mut v46: R<2>;
	let mut v47: R<2>;
	let mut v49: R<2>;
	let mut v50: R<2>;
	let mut v51: R<2>;
	let mut v52: bool;
	let mut v24: R<2>;
	let mut v55: u32;
	v1 = k;
	v7 = R([vdupq_n_u32(0); 2]);
	v12 = 0i32;
	(v16, v17, v18, v19) = (v1, 0u32, splat(v12 as u32), v7);
	'l1: loop {
		'b6: {
			v20 = any(&v16);
			if v20 {
				v28 = clt_r(splat(v17 as u32), a3);
				v29 = and_r(v16, v28);
				v30 = any(&v29);
				if v30 {
					v34 = (((a0.wrapping_add(280u64) as u64)) as *const u64).read_unaligned();
					v40 = iea4c20f9dae0ace5(cx, fp.wrapping_add(4608), v29[0], v29[1], a1, a2[0], a2[1], ((((v34.wrapping_shr(((4u32.wrapping_mul(v17) as u64)) as u32) as u32)) & 15u32)));
					v41 = i68eff0fcd8f8512d(cx, fp.wrapping_add(4608), v29[0], v29[1], a0, v17);
					v43 = ne64(v40, splat64(v41 as u64));
					v44 = and_r(v29, v43);
					v46 = lt64s(v40, splat64(v41 as u64));
					v47 = bic_r(v44, v46);
					v49 = bsl_r(v44, bsl_r(v47, splat((1i64 as i32) as u32), splat((-1i64 as i32) as u32)), v18);
					v50 = orr_r(v19, v44);
					v51 = bic_r(v29, v50);
					v52 = any(&v51);
					if v52 {
						v55 = v17.wrapping_add(1u32);
						(v16, v17, v18, v19) = (v51, v55, v49, v50);
						continue 'l1;
					} else {
						(v22, v23) = (v50, v49);
						break 'b6;
					}
				} else {
					(v22, v23) = (v19, v18);
					break 'b6;
				}
			} else {
				(v22, v23) = (v19, v18);
				break 'b6;
			}
		}
		v24 = bic_r(v1, v22);
		return bsl_r(v24, splat((0i64 as i32) as u32), v23);
	}
}

/// `clif_f16_end_stated`, called.
pub(super) unsafe extern "C" fn i93a61322907866f2(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0_0: uint32x4_t, a0_1: uint32x4_t, a0_2: uint32x4_t, a0_3: uint32x4_t, a1_0: uint32x4_t, a1_1: uint32x4_t, a1_2: uint32x4_t, a1_3: uint32x4_t, a2_0: uint32x4_t, a2_1: uint32x4_t, a2_2: uint32x4_t, a2_3: uint32x4_t, a3_0: uint32x4_t, a3_1: uint32x4_t) -> R<2> {
	let k = R([k_0, k_1]);
	let a0 = R([a0_0, a0_1, a0_2, a0_3]);
	let a1 = R([a1_0, a1_1, a1_2, a1_3]);
	let a2 = R([a2_0, a2_1, a2_2, a2_3]);
	let a3 = R([a3_0, a3_1]);
	let mut v0: R<2>;
	let mut v6: u64;
	let mut v8: R<2>;
	let mut v9: R<2>;
	let mut v10: u64;
	let mut v12: R<2>;
	let mut v13: R<2>;
	let mut v14: R<2>;
	let mut v15: u64;
	let mut v17: R<2>;
	let mut v18: R<2>;
	let mut v19: R<2>;
	let mut v20: bool;
	let mut v22: R<2>;
	let mut v23: R<4>;
	let mut v25: R<2>;
	let mut v29: R<2>;
	let mut v27: R<2>;
	'b3: {
		v0 = k;
		v6 = (l64(a0)[first(&v0) & 7] as u64);
		v8 = eq64(a0, splat64(v6 as u64));
		v9 = bic_r(v0, v8);
		v10 = (l64(a1)[first(&v0) & 7] as u64);
		v12 = eq64(a1, splat64(v10 as u64));
		v13 = bic_r(v0, v12);
		v14 = orr_r(v9, v13);
		v15 = (l64(a2)[first(&v0) & 7] as u64);
		v17 = eq64(a2, splat64(v15 as u64));
		v18 = bic_r(v0, v17);
		v19 = orr_r(v14, v18);
		v20 = any(&v19);
		if v20 {
			v22 = i847294dca23df8ab(cx, fp.wrapping_add(1536), v0[0], v0[1], a0[0], a0[1], a0[2], a0[3], a1[0], a1[1], a1[2], a1[3], a2[0], a2[1], a2[2], a2[3], a3[0], a3[1]);
			v23 = i07e2febf9a8e2eb6(cx, fp.wrapping_add(3072), v0[0], v0[1], a0[0], a0[1], a0[2], a0[3], a1[0], a1[1], a1[2], a1[3], a2[0], a2[1], a2[2], a2[3], 2u32, a3[0], a3[1]);
			v25 = add_r(v22, (lo::<2, 4>(v23)));
			v29 = v25;
			break 'b3;
		} else {
			v27 = i3b253b11409e553a(cx, fp.wrapping_add(0), v0[0], v0[1], v6, v10, v15, a3[0], a3[1]);
			v29 = v27;
			break 'b3;
		}
	}
	return v29;
}

/// `k0_args`, called.
#[inline(never)]
pub(super) unsafe extern "C" fn i93e4c1ab6c7ddfcd(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0_0: uint32x4_t, a0_1: uint32x4_t, a0_2: uint32x4_t, a0_3: uint32x4_t, a1_0: uint32x4_t, a1_1: uint32x4_t, a1_2: uint32x4_t, a1_3: uint32x4_t, a2_0: uint32x4_t, a2_1: uint32x4_t, a3_0: uint32x4_t, a3_1: uint32x4_t, a4_0: uint32x4_t, a4_1: uint32x4_t, a5_0: uint32x4_t, a5_1: uint32x4_t, a5_2: uint32x4_t, a5_3: uint32x4_t) -> R<2> {
	let k = R([k_0, k_1]);
	let a0 = R([a0_0, a0_1, a0_2, a0_3]);
	let a1 = R([a1_0, a1_1, a1_2, a1_3]);
	let a2 = R([a2_0, a2_1]);
	let a3 = R([a3_0, a3_1]);
	let a4 = R([a4_0, a4_1]);
	let a5 = R([a5_0, a5_1, a5_2, a5_3]);
	let mut v0: R<2>;
	let mut v8: R<2>;
	let mut v16: u32;
	let mut v17: R<4>;
	let mut v18: R<4>;
	let mut v19: R<4>;
	let mut v20: R<4>;
	let mut v21: R<2>;
	let mut v23: R<2>;
	let mut v24: R<2>;
	let mut v25: R<2>;
	let mut v26: R<2>;
	let mut v27: R<2>;
	let mut v28: bool;
	let mut v36: R<2>;
	let mut v37: R<2>;
	let mut v38: bool;
	let mut v30: R<2>;
	let mut v31: R<2>;
	let mut v41: R<2>;
	let mut v43: R<2>;
	let mut v44: R<2>;
	let mut v45: R<2>;
	let mut v46: R<2>;
	let mut v47: bool;
	let mut v32: R<2>;
	let mut v51: R<4>;
	let mut v52: R<4>;
	let mut v53: R<4>;
	let mut v54: i64;
	let mut v56: R<2>;
	let mut v57: R<4>;
	let mut v60: R<2>;
	let mut v62: R<2>;
	let mut v63: R<2>;
	let mut v64: R<2>;
	let mut v65: R<2>;
	let mut v68: R<2>;
	let mut v69: R<2>;
	let mut v70: R<2>;
	let mut v71: R<2>;
	let mut v72: bool;
	let mut v74: R<2>;
	v0 = k;
	v8 = R([vdupq_n_u32(0); 2]);
	v16 = 0u32;
	v17 = add64(a0, splat64(8u64 as u64));
	v18 = lda_u64(v17, v0);
	v19 = add64(a0, splat64(40u64 as u64));
	v20 = lda_u64(v17, v0);
	v21 = i63d3066ababa10ee(cx, fp.wrapping_add(4096), v0[0], v0[1], v18[0], v18[1], v18[2], v18[3], v19[0], v19[1], v19[2], v19[3], v20[0], v20[1], v20[2], v20[3], a4[0], a4[1]);
	(v23, v24, v25, v26, v27) = (v0, v21, v8, splat((0i64 as i32) as u32), splat(v16 as u32));
	'l1: loop {
		'b6: {
			v28 = any(&v23);
			if v28 {
				v36 = cne_r(v24, splat(4294967295u32 as u32));
				v37 = and_r(v23, v36);
				v38 = any(&v37);
				if v38 {
					'b9: {
						v41 = i282ceef37d438baa(cx, fp.wrapping_add(3072), v37[0], v37[1], a0[0], a0[1], a0[2], a0[3], v24[0], v24[1]);
						v43 = ceq_r(v41, R([vdupq_n_u32(0); 2]));
						v44 = and_r(v37, v43);
						v45 = bic_r(v37, v44);
						v46 = bic_r(v45, v25);
						v47 = any(&v46);
						if v47 {
							v51 = lda_u64(add64(a0, splat64(176u64 as u64)), v46);
							v52 = cat_w(a2, R([vdupq_n_u32(0); 2]));
							v53 = sx64(a3);
							v54 = ((-1i64 as i32) as i64);
							v56 = bsl_r(v46, add_r(v26, splat((1i64 as i32) as u32)), v26);
							v57 = sx64(v26);
							{ let c0: R<4> = splat64(v54 as u64); let c1: R<4> = cat_w(v24, R([vdupq_n_u32(0); 2])); i1db6571f4fddd4ae(cx, fp.wrapping_add(3072), v46[0], v46[1], a1[0], a1[1], a1[2], a1[3], 2u32, v51[0], v51[1], v51[2], v51[3], v52[0], v52[1], v52[2], v52[3], v53[0], v53[1], v53[2], v53[3], c0[0], c0[1], c0[2], c0[3], v57[0], v57[1], v57[2], v57[3], c1[0], c1[1], c1[2], c1[3]) };
							v60 = i62fee17bd8afe519(cx, fp.wrapping_add(3072), v46[0], v46[1], a0[0], a0[1], a0[2], a0[3], a1[0], a1[1], a1[2], a1[3], v24[0], v24[1], a5[0], a5[1], a5[2], a5[3]);
							v62 = cne_r(v60, splat(4294967295u32 as u32));
							v63 = and_r(v46, v62);
							v64 = bsl_r(v63, v60, v27);
							v65 = orr_r(v25, v63);
							(v68, v69, v70) = (v65, v56, v64);
							break 'b9;
						} else {
							(v68, v69, v70) = (v25, v26, v27);
							break 'b9;
						}
					}
					v71 = bic_r(v37, v68);
					v72 = any(&v71);
					if v72 {
						v74 = id51de71e2d537073(cx, fp.wrapping_add(3072), v71[0], v71[1], a0[0], a0[1], a0[2], a0[3], a4[0], a4[1], v24[0], v24[1]);
						(v23, v24, v25, v26, v27) = (v71, v74, v68, v69, v70);
						continue 'l1;
					} else {
						(v30, v31) = (v68, v70);
						break 'b6;
					}
				} else {
					(v30, v31) = (v25, v27);
					break 'b6;
				}
			} else {
				(v30, v31) = (v25, v27);
				break 'b6;
			}
		}
		v32 = bic_r(v0, v30);
		return bsl_r(v32, splat(4294967295u32 as u32), v31);
	}
}

/// `cache_index_room`, called.
pub(super) unsafe extern "C" fn i93ef9db115f65b45(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0: u64) -> u32 {
	let k = R([k_0, k_1]);
	let mut v2: R<2>;
	let mut v11: u64;
	let mut v12: u64;
	let mut v13: u32;
	let mut v22: u32;
	let mut v20: u32;
	let mut v23: u32;
	let mut v25: u64;
	let mut v28: u32;
	let mut v29: u64;
	let mut v30: u32;
	let mut v39: u32;
	let mut v37: u32;
	let mut v45: u32;
	let mut v49: u32;
	let mut v51: u32;
	'b3: {
		v2 = k;
		v11 = a0.wrapping_add(360u64);
		v12 = (((v11 as u64)) as *const u64).read_unaligned();
		v13 = (v12 as u32);
		if ((v13 == 0u32)) {
			v22 = 0u32;
			break 'b3;
		} else {
			v20 = (((a0.wrapping_add(((v13.wrapping_add(24u32) as u64))) as u64)) as *const u32).read_unaligned();
			v22 = v20;
			break 'b3;
		}
	}
	'b6: {
		v23 = 2u32.wrapping_mul(v22);
		v25 = (((a0.wrapping_add(368u64) as u64)) as *const u64).read_unaligned();
		v28 = 2u32.wrapping_mul((((v25 as u32)).wrapping_add(1u32)));
		v29 = (((v11 as u64)) as *const u64).read_unaligned();
		v30 = (v29 as u32);
		if ((v30 == 0u32)) {
			v39 = 0u32;
			break 'b6;
		} else {
			v37 = (((a0.wrapping_add(((v30.wrapping_add(24u32) as u64))) as u64)) as *const u32).read_unaligned();
			v39 = v37;
			break 'b6;
		}
	}
	'b11: {
		if ((v28 > v39)) {
			'b12: {
				if ((v23 > 16u32)) {
					v49 = v23;
					break 'b12;
				} else {
					v49 = 16u32;
					break 'b12;
				}
			}
			v51 = 32u32.wrapping_add(4u32.wrapping_mul(v49));
			v45 = v51;
			break 'b11;
		} else {
			v45 = 0u32;
			break 'b11;
		}
	}
	return v45;
}

/// `wv_value`, called.
pub(super) unsafe extern "C" fn i9416770ef9658651(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0: u64, a1: u64, a2: i64, a3: u64, a4: u32, a5: u32) -> i64 {
	let k = R([k_0, k_1]);
	let mut v1: R<2>;
	let mut v17: u32;
	let mut v19: u32;
	let mut v21: u32;
	let mut v27: i64;
	let mut v30: u64;
	let mut v31: u32;
	let mut v33: u32;
	let mut v40: u32;
	let mut v45: u64;
	let mut v46: i64;
	let mut v48: bool;
	let mut v53: bool;
	let mut v51: bool;
	let mut v67: u32;
	let mut v56: u32;
	let mut v58: u32;
	let mut v65: u32;
	let mut v68: i64;
	'b3: {
		v1 = k;
		v17 = (a5 & 255u32);
		v19 = (a5.wrapping_shr(8u32 as u32) & 255u32);
		v21 = (a5.wrapping_shr(16u32 as u32) & 255u32);
		if ((v19 == 255u32)) {
			v27 = a2;
			break 'b3;
		} else {
			if ((v19 == 253u32)) {
				v30 = (((a1.wrapping_add(32u64) as u64)) as *const u64).read_unaligned();
				v31 = 4u32.wrapping_add(v17);
				v33 = (((a3.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
				v40 = (((a3.wrapping_add(((384u32.wrapping_add(4u32.wrapping_mul(v33.wrapping_mul(a4).wrapping_add(v31))) as u64))) as u64)) as *const u32).read_unaligned();
				v45 = (((v30.wrapping_add(((384u32.wrapping_add(16u32.wrapping_mul(v40)) as u64))) as u64)) as *const u64).read_unaligned();
				v46 = (v45 as i64);
				v27 = v46;
				break 'b3;
			} else {
				'b8: {
					v48 = (v19 == 6u32);
					if v48 {
						v53 = v48;
						break 'b8;
					} else {
						v51 = (v17 == 255u32);
						v53 = v51;
						break 'b8;
					}
				}
				'b11: {
					if v53 {
						v67 = 0u32;
						break 'b11;
					} else {
						v56 = 4u32.wrapping_add(v17);
						v58 = (((a3.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
						v65 = (((a3.wrapping_add(((384u32.wrapping_add(4u32.wrapping_mul(v58.wrapping_mul(a4).wrapping_add(v56))) as u64))) as u64)) as *const u32).read_unaligned();
						v67 = v65;
						break 'b11;
					}
				}
				v68 = i877c4d9e7dc2a1d4(cx, fp.wrapping_add(3072), v1[0], v1[1], a0, a1, a2, v19, v67, v21);
				v27 = v68;
				break 'b3;
			}
		}
	}
	return v27;
}

/// `state_live`, called.
#[inline(never)]
pub(super) unsafe extern "C" fn i941aa7cf90b2bc34(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0_0: uint32x4_t, a0_1: uint32x4_t, a0_2: uint32x4_t, a0_3: uint32x4_t, a1_0: uint32x4_t, a1_1: uint32x4_t, a2_0: uint32x4_t, a2_1: uint32x4_t) -> R<2> {
	let k = R([k_0, k_1]);
	let a0 = R([a0_0, a0_1, a0_2, a0_3]);
	let a1 = R([a1_0, a1_1]);
	let a2 = R([a2_0, a2_1]);
	let mut v0: R<2>;
	let mut v5: u64;
	let mut v7: R<2>;
	let mut v8: R<2>;
	let mut v9: bool;
	let mut v11: R<2>;
	let mut v12: R<2>;
	let mut v13: R<2>;
	let mut v14: R<2>;
	let mut v15: bool;
	let mut v17: R<2>;
	let mut v19: R<2>;
	let mut v21: R<4>;
	let mut v22: u64;
	let mut v24: R<2>;
	let mut v25: R<2>;
	let mut v26: bool;
	let mut v29: u64;
	let mut v30: u64;
	let mut v34: u64;
	let mut v35: u64;
	let mut v39: R<2>;
	let mut v40: R<2>;
	'b5: {
		v0 = k;
		v5 = (l64(a0)[first(&v0) & 7] as u64);
		v7 = eq64(a0, splat64(v5 as u64));
		v8 = bic_r(v0, v7);
		v9 = any(&v8);
		if v9 {
			v11 = i466e80cf7e2555f7(cx, fp.wrapping_add(9728), v0[0], v0[1], a0[0], a0[1], a0[2], a0[3], a1[0], a1[1], a2[0], a2[1]);
			v12 = cne_r(v11, splat(4294967295u32 as u32));
			v13 = v12;
			v14 = and_r(v0, v13);
			v15 = any(&v14);
			if v15 {
				'b8: {
					v21 = fla((fp as u64).wrapping_add(6400), 80);
					v22 = (l64(a0)[first(&v14) & 7] as u64);
					v24 = eq64(a0, splat64(v22 as u64));
					v25 = bic_r(v14, v24);
					v26 = any(&v25);
					if v26 {
						v29 = (fp as u64).wrapping_add(6400);
						v30 = (fp as u64).wrapping_add(18432);
						i6098d306b71ec322(cx, fp.wrapping_add(9728), v14[0], v14[1], a0[0], a0[1], a0[2], a0[3], v11[0], v11[1], v29.wrapping_sub(v30));
						break 'b8;
					} else {
						v34 = (fp as u64).wrapping_add(6400);
						v35 = (fp as u64).wrapping_add(18432);
						i0cbfdec812daf0ed(cx, fp.wrapping_add(9728), v14[0], v14[1], v22, v11[0], v11[1], v34.wrapping_sub(v35));
						break 'b8;
					}
				}
				v39 = i9cbcbf20b989c89f(cx, fp.wrapping_add(9728), v14[0], v14[1], a0[0], a0[1], a0[2], a0[3], a1[0], a1[1], v11[0], v11[1], v21[0], v21[1], v21[2], v21[3], a2[0], a2[1]);
				v40 = bsl_r(v14, v39, v12);
				v19 = v40;
				break 'b5;
			} else {
				v19 = v12;
				break 'b5;
			}
		} else {
			v17 = i91678efe9d29c12c(cx, fp.wrapping_add(0), v0[0], v0[1], v5, a1[0], a1[1], a2[0], a2[1]);
			v19 = v17;
			break 'b5;
		}
	}
	return v19;
}

/// `k0_pass_count_inner`, called.
pub(super) unsafe extern "C" fn i9470bb5b7b8c10ac(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a27: u32, a28_0: uint32x4_t, a28_1: uint32x4_t) {
	let k = R([k_0, k_1]);
	let a28 = R([a28_0, a28_1]);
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
	let mut v10: R<2>;
	let mut v52: u32;
	let mut v54: u32;
	let mut v55: u32;
	let mut v56: u64;
	let mut v57: u64;
	let mut v60: R<4>;
	let mut v61: u64;
	let mut v63: u32;
	let mut v67: u32;
	let mut v71: u64;
	let mut v74: u64;
	let mut v80: u64;
	let mut v81: u64;
	let mut v82: u64;
	let mut v84: u32;
	let mut v85: bool;
	let mut v92: bool;
	let mut v89: u32;
	let mut v90: bool;
	let mut v97: R<2>;
	let mut v102: u32;
	let mut v104: R<2>;
	let mut v105: R<2>;
	let mut v106: R<2>;
	let mut v107: bool;
	let mut v109: R<4>;
	let mut v111: R<4>;
	let mut v112: R<4>;
	let mut v188: u64;
	let mut v113: R<2>;
	let mut v114: R<4>;
	let mut v118: R<4>;
	let mut v121: R<4>;
	let mut v124: R<4>;
	let mut v126: R<4>;
	let mut v128: R<2>;
	let mut v130: u32;
	let mut v131: u64;
	let mut v132: u64;
	let mut v134: u64;
	let mut v136: u64;
	let mut v138: u32;
	let mut v139: u64;
	let mut v141: u64;
	let mut v142: u32;
	let mut v145: u32;
	let mut v148: u32;
	let mut v152: R<2>;
	let mut v154: R<4>;
	let mut v156: u64;
	let mut v158: R<2>;
	let mut v162: R<2>;
	let mut v163: R<2>;
	let mut v164: bool;
	let mut v168: u32;
	let mut v178: u32;
	let mut v182: R<2>;
	v10 = k;
	v52 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v54 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v55 = (((a3 as u64)) as *const u32).read_unaligned();
	v56 = (fp as u64).wrapping_add(7936);
	v57 = (fp as u64).wrapping_add(54272);
	ibfefc74f5ae8ffd5(cx, fp.wrapping_add(37376), v10[0], v10[1], v56.wrapping_sub(v57));
	v60 = fla((fp as u64).wrapping_add(7936), 176);
	v61 = (l64(v60)[first(&v10) & 7] as u64);
	core::ptr::copy((v61 as u64) as *const u8, (v56 as u64) as *mut u8, 176);
	v63 = i21caf6f2fed31640(cx, fp.wrapping_add(37376), v10[0], v10[1], a27);
	if ((v63 == 4294967295u32)) {
		return ;
	} else {
		'b5: {
			v67 = i7ae4700ab417ae6a(cx, fp.wrapping_add(37376), v10[0], v10[1], v63);
			v71 = a1.wrapping_add((((v63.wrapping_mul(v52) as u64)).wrapping_mul(4u64)));
			v74 = a2.wrapping_add(((v63.wrapping_mul(v54) as u64)));
			v80 = ((v63.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v81 = a4.wrapping_add(v80);
			v82 = a5.wrapping_add(v80);
			v84 = (((v82.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
			v85 = (v84 != 0u32);
			if v85 {
				v92 = v85;
				break 'b5;
			} else {
				v89 = (((v82.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
				v90 = (v89 != 0u32);
				v92 = v90;
				break 'b5;
			}
		}
		if v92 {
			return ;
		} else {
			v97 = add_r(splat(a27.wrapping_sub(v67).wrapping_mul(8u32) as u32), a28);
			v102 = (((v81.wrapping_add((((0u32.wrapping_add(v55) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v104 = cge_r(v97, splat(v102 as u32));
			v105 = and_r(v10, v104);
			v106 = bic_r(v10, v105);
			v107 = any(&v106);
			if v107 {
				'b13: {
					v109 = fla((fp as u64).wrapping_add(29696), 4);
					{ let p = ((fp as u64).wrapping_add(29696)) as *mut u32; let v: R<2> = splat(4294967295u32 as u32); for r in 0..2 { let o = vld1q_u32(p.add(4 * r)); vst1q_u32(p.add(4 * r), vbslq_u32(v106.0[r], v.0[r], o)); } }
					v111 = fla((fp as u64).wrapping_add(19968), 296);
					v112 = fla((fp as u64).wrapping_add(29440), 4);
					v188 = (fp as u64).wrapping_add(29440);
					v113 = { let c0: R<4> = splat64(v56 as u64); i6f96822863796fa9(cx, fp.wrapping_add(37376), v106[0], v106[1], c0[0], c0[1], c0[2], c0[3], v71, v74, v97[0], v97[1], v111[0], v111[1], v111[2], v111[3], v188) };
					v114 = fla((fp as u64).wrapping_add(30208), 152);
					zrob((fp as u64).wrapping_add(30208), &v106, 152);
					zro(at((fp as u64).wrapping_add(30208), iota(0), 152), &v106, 36);
					stj_u32(v106, splat(0u32 as u32), |j| (((fp as u64).wrapping_add(30208)).wrapping_add(j as u64 * 152)) as *mut u8);
					v118 = fla((fp as u64).wrapping_add(30244), 152);
					zro(at((fp as u64).wrapping_add(30244), iota(0), 152), &v106, 36);
					stj_u32(v106, splat(0u32 as u32), |j| (((fp as u64).wrapping_add(30244)).wrapping_add(j as u64 * 152)) as *mut u8);
					v121 = fla((fp as u64).wrapping_add(30280), 152);
					zro(at((fp as u64).wrapping_add(30280), iota(0), 152), &v106, 72);
					stj_u64(v106, splat64(0u64 as u64), |j| (((fp as u64).wrapping_add(30280)).wrapping_add(j as u64 * 152)) as *mut u8);
					v124 = fla((fp as u64).wrapping_add(30352), 152);
					stj_u8(v106, and_r(splat(if false { u32::MAX } else { 0 }), splat(1)), |j| (((fp as u64).wrapping_add(30352)).wrapping_add(j as u64 * 152)) as *mut u8);
					v126 = fla((fp as u64).wrapping_add(30356), 152);
					stj_u32(v106, splat((0i64 as i32) as u32), |j| (((fp as u64).wrapping_add(30356)).wrapping_add(j as u64 * 152)) as *mut u8);
					v128 = ifd29308106a3d236(cx, fp.wrapping_add(37376), v106[0], v106[1], v111[0], v111[1], v111[2], v111[3], v114[0], v114[1], v114[2], v114[3], v113[0], v113[1], v109[0], v109[1], v109[2], v109[3]);
					v130 = (((v71.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
					v131 = ifb64803d849ff25c(cx, fp.wrapping_add(37376), v106[0], v106[1], v56, v130);
					v132 = (fp as u64).wrapping_add(37376);
					core::ptr::copy((v56 as u64) as *const u8, (v132 as u64) as *mut u8, 176);
					v134 = (((v74 as u64)) as *const u64).read_unaligned();
					v136 = ifb64803d849ff25c(cx, fp.wrapping_add(44032), v106[0], v106[1], v132, ((v134 as u32)));
					v138 = (((v71.wrapping_add(56u64) as u64)) as *const u32).read_unaligned();
					v139 = ifb64803d849ff25c(cx, fp.wrapping_add(37376), v106[0], v106[1], v56, v138);
					v141 = (((v136.wrapping_add(328u64) as u64)) as *const u64).read_unaligned();
					v142 = (v141 as u32);
					if v107 {
						v145 = 0u32;
						'l12: loop {
							v148 = 436u32.wrapping_add(4u32.wrapping_mul(v142.wrapping_add(1u32)));
							v152 = add_r(splat(v148 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(9u32 as u32), v97), splat(v145 as u32))));
							v154 = add64(splat64(v131 as u64), cat_w(v152, R([vdupq_n_u32(0); 2])));
							v156 = ((v145 as u64)).wrapping_mul(4u64);
							v158 = ld_u32(((fp as u64).wrapping_add(30208).wrapping_add((v156 as u64))) as *const u8, iota(0), 152);
							{ let i = words2(v152); stj_u32(v106, v158, |j| ((0u64.wrapping_add((v131 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
							if v107 {
								v168 = v145.wrapping_add(1u32);
								if v107 {
									if ((v168 < 9u32)) {
										v145 = v168;
										continue 'l12;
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
				}
				v162 = cne_r(v128, splat(4294967295u32 as u32));
				v163 = and_r(v106, v162);
				v164 = any(&v163);
				if v164 {
					v178 = 436u32.wrapping_add(4u32.wrapping_mul(v142.wrapping_add(1u32)));
					v182 = add_r(splat(v178 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(9u32 as u32), v97), splat(0u32 as u32))));
					stg_u32_o((0u64.wrapping_add((v131 as u64))) as *mut u8, v182, 1, v163, splat(4294967295u32 as u32));
					return ;
				} else {
					return ;
				}
			} else {
				return ;
			}
		}
	}
}

