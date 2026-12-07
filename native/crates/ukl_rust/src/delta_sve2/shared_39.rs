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
pub(super) unsafe fn i85fd491ffa2abede(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: u64, a2: R<2>, a3: u32, a4: R<2>, a5: u64, a6: u32, a7: bool) -> R<2> {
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
		v64 = ib74cb4f245e86a56(cx, fp.wrapping_add(20480), v24, a0, a2);
		v66 = ceq_r(v64, splat(4294967295u32 as u32));
		v67 = and_r(v24, v66);
		v68 = bic_r(v24, v67);
		v69 = any(&v68);
		if v69 {
			v71 = i19bff0384550b6c3(cx, fp.wrapping_add(20480), v68, a0, v59, a2, 0u32);
			v72 = i19bff0384550b6c3(cx, fp.wrapping_add(20480), v68, a0, v59, a2, 1u32);
			v73 = i19bff0384550b6c3(cx, fp.wrapping_add(20480), v68, a0, v59, a2, 2u32);
			v74 = i995c09b0fddd63c7(cx, fp.wrapping_add(20480), v68, a0, a1, v71, v72);
			v76 = (((a1.wrapping_add(436u64) as u64)) as *const u32).read_unaligned();
			v77 = (v76 as i64);
			v79 = (((a1.wrapping_add(432u64) as u64)) as *const u32).read_unaligned();
			v80 = (v79 as i64);
			v82 = (((a1.wrapping_add(440u64) as u64)) as *const u32).read_unaligned();
			v83 = (v82 as i64);
			v84 = fla((fp as u64).wrapping_add(12288), 4);
			v1484 = (fp as u64).wrapping_add(12288);
			v85 = i70ba710c19b13bf8(cx, fp.wrapping_add(20480), v68, a0, v71, v72, true, (0i64 as i64), (0i64 as i64));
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
								v139 = i874e253c314a16cf(cx, fp.wrapping_add(28160), v134, a0, splat(v61 as u32), v138, splat(2u32 as u32));
								v140 = bsl_w(v134, v139, v92);
								v141 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(12288)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) };
								v142 = i874e253c314a16cf(cx, fp.wrapping_add(28160), v134, a0, splat(v61 as u32), v141, splat(3u32 as u32));
								v143 = bsl_w(v134, v142, v93);
								v144 = bsl_r(v134, splat(if false { u32::MAX } else { 0 }), v94);
								v145 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(12288)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) };
								v146 = i874e253c314a16cf(cx, fp.wrapping_add(20480), v134, a0, splat(v61 as u32), v145, splat(4u32 as u32));
								v147 = id200bbf21e97bf08(cx, fp.wrapping_add(20480), v134, a1, v146);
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
								v171 = i1c7768db3464dc79(cx, fp.wrapping_add(20480), v168, a0, v71, v72, v144, v140, v143);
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
					v110 = i2d2d4f6d1be02e70(cx, fp.wrapping_add(20480), v68, a0, v71, v72, v109, v109);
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
							v224 = i90bc7a833b59f0cc(cx, fp.wrapping_add(28672), v68, a0, v63, 0u32, v71);
							v226 = ceq_r(v224, splat(4294967295u32 as u32));
							v227 = bic_r(v68, v226);
							v228 = any(&v227);
							if v228 {
								v231 = i19bff0384550b6c3(cx, fp.wrapping_add(28672), v227, a0, v63, v224, 1u32);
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
											v293 = i0701759224a545af(cx, fp.wrapping_add(20480), v288, a0, v71, v72, v109, v109, ((v274 as i64)));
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
													v305 = i0fa60714122efc6c(cx, fp.wrapping_add(20480), v299, splat64(a0 as u64), v71, v303, v304);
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
														v327 = i0978926a3f0b12c5(cx, fp.wrapping_add(20480), v315, splat64(a1 as u64), a4, splat(v307 as u32), v326);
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
																	v509 = i57a6e0a2648c46b7(cx, fp.wrapping_add(20480), v505, a0, v71, v72, v483);
																	v510 = i35b9c820fa43bfcf(cx, fp.wrapping_add(20480), v505, splat64(a0 as u64), splat64(a1 as u64), a4, v419, v71, v72, v509, v74, v108, v73);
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
														v560 = i5ab27d56cebf987f(cx, fp.wrapping_add(20480), v535, a0, v71, v72, v529);
														v561 = i19bff0384550b6c3(cx, fp.wrapping_add(20480), v535, a0, v61, v560, 4u32);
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
																				v604 = i57a6e0a2648c46b7(cx, fp.wrapping_add(20480), v599, a0, v71, v72, v596);
																				v605 = i19bff0384550b6c3(cx, fp.wrapping_add(20480), v599, a0, v61, v604, 4u32);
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
										v461 = i5ab27d56cebf987f(cx, fp.wrapping_add(20480), v435, a0, v71, v72, v456);
										v462 = fla((fp as u64).wrapping_add(13824), 8);
										v463 = i874e253c314a16cf(cx, fp.wrapping_add(28160), v435, a0, splat(v61 as u32), v461, splat(2u32 as u32));
										{ let o = ld64n((fp as u64).wrapping_add(13824) as u64); st64n((fp as u64).wrapping_add(13824) as u64, bsl_w(v435, v463, o)); }
										v465 = i874e253c314a16cf(cx, fp.wrapping_add(28160), v435, a0, splat(v61 as u32), v461, splat(3u32 as u32));
										v466 = i19bff0384550b6c3(cx, fp.wrapping_add(20480), v435, a0, v61, v461, 4u32);
										v467 = i19bff0384550b6c3(cx, fp.wrapping_add(20480), v435, a0, v61, v461, 5u32);
										v468 = ld64n((fp as u64).wrapping_add(13824) as u64);
										v469 = i2fa3ddc1036a1650(cx, fp.wrapping_add(20480), v435, a0, v71, v72, v468, v465);
										v471 = eq64(v466, splat64(v83 as u64));
										v472 = and_r(v435, v471);
										v473 = any(&v472);
										if v473 {
											v630 = fla((fp as u64).wrapping_add(15104), 4);
											v1485 = (fp as u64).wrapping_add(15104);
											{ let v = v419; { let o: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(15104)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let w: R<2> = bsl_r(v472, v, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(15104)).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } }
											v632 = ic5c17c8f19feaf09(cx, fp.wrapping_add(20480), v472, splat64(a0 as u64), splat64(a1 as u64), a4, v419, v71, v72, v461, v1484, v1485);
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
																v706 = ic052e8cd8ce85030(cx, fp.wrapping_add(20480), v700, a0, v71, v72, v704, v465, splat64(((v682 as i64)) as u64));
																v708 = ceq_r(v706, splat(4294967295u32 as u32));
																v709 = and_r(v700, v708);
																v710 = bsl_r(v709, splat(8u32 as u32), v683);
																v711 = orr_r(v684, v709);
																v712 = bic_r(v700, v711);
																v713 = any(&v712);
																if v713 {
																	v716 = cat_w(v706, R([vdupq_n_u32(0); 2]));
																	v717 = fla((fp as u64).wrapping_add(16640), 8);
																	v718 = i0fa60714122efc6c(cx, fp.wrapping_add(20480), v712, splat64(a0 as u64), v71, v716, v717);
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
																				v742 = i0978926a3f0b12c5(cx, fp.wrapping_add(20480), v737, splat64(a1 as u64), a4, v645, v741);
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
															v764 = i5b99a8197d686f2a(cx, fp.wrapping_add(20480), v760, a1, v467, v469);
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
																						v911 = i1091c49894a7be18(cx, fp.wrapping_add(20480), v904, splat64(a0 as u64), v467);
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
																			v1007 = ic052e8cd8ce85030(cx, fp.wrapping_add(20480), v1002, a0, v71, v72, v1005, v465, cat_w(v999, R([vdupq_n_u32(0); 2])));
																			v1008 = cne_r(v1007, splat(4294967295u32 as u32));
																			v1009 = v1008;
																			v1010 = and_r(v1002, v1009);
																			v1011 = any(&v1010);
																			if v1011 {
																				v1021 = cat_w(v1007, R([vdupq_n_u32(0); 2]));
																				v1022 = fla((fp as u64).wrapping_add(18432), 8);
																				v1023 = i0fa60714122efc6c(cx, fp.wrapping_add(20480), v1010, splat64(a0 as u64), v71, v1021, v1022);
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
																			v1035 = i0978926a3f0b12c5(cx, fp.wrapping_add(20480), v1030, splat64(a1 as u64), a4, v645, v1034);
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
																			v1127 = ic052e8cd8ce85030(cx, fp.wrapping_add(20480), v1121, a0, v71, v72, v1125, v465, splat64(((v1099 as i64)) as u64));
																			v1128 = cat_w(v1127, R([vdupq_n_u32(0); 2]));
																			v1129 = fla((fp as u64).wrapping_add(18432), 8);
																			v1130 = i0fa60714122efc6c(cx, fp.wrapping_add(20480), v1121, splat64(a0 as u64), v71, v1128, v1129);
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
																				v1146 = i0978926a3f0b12c5(cx, fp.wrapping_add(20480), v1141, splat64(a1 as u64), a4, v1133, v1145);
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
													v1371 = i0701759224a545af(cx, fp.wrapping_add(20480), v1366, a0, v71, v72, v109, v109, ((v1352 as i64)));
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
															v1383 = i0fa60714122efc6c(cx, fp.wrapping_add(20480), v1377, splat64(a0 as u64), v71, v1381, v1382);
															v1384 = add_r(v428, splat(8u32 as u32));
															v1386 = add_r(v1384, splat(4u32.wrapping_mul(v1352) as u32));
															v1388 = ceq_r(v1383, splat(1u32 as u32));
															v1389 = and_r(v1377, v1388);
															v1390 = bic_r(v1377, v1388);
															v1391 = any(&v1389);
															if v1391 {
																v1400 = ld64n((fp as u64).wrapping_add(13824) as u64);
																v1401 = i0978926a3f0b12c5(cx, fp.wrapping_add(20480), v1389, splat64(a1 as u64), a4, v428, v1400);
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

/// `src_get`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i8619f9e30916cf55(cx: &Cx, fp: *mut u8, k: R<2>, a0: R<4>, a1: R<2>, a2: R<2>) -> R<4> {
	let mut v1: R<2>;
	let mut v6: R<2>;
	let mut v7: i64;
	let mut v9: R<4>;
	let mut v10: R<4>;
	let mut v12: R<2>;
	let mut v13: R<2>;
	let mut v14: bool;
	let mut v16: R<4>;
	let mut v17: R<4>;
	let mut v20: R<2>;
	let mut v21: R<4>;
	let mut v22: R<2>;
	let mut v23: bool;
	let mut v25: R<4>;
	let mut v58: u64;
	let mut v26: R<4>;
	let mut v27: u64;
	let mut v28: u64;
	let mut v31: R<2>;
	let mut v32: R<2>;
	let mut v33: R<2>;
	let mut v34: R<2>;
	let mut v35: bool;
	let mut v38: R<4>;
	let mut v41: R<2>;
	let mut v42: R<2>;
	let mut v43: R<4>;
	let mut v46: R<4>;
	let mut v47: bool;
	let mut v49: R<4>;
	let mut v50: R<2>;
	let mut v51: R<4>;
	let mut v52: R<4>;
	let mut v55: R<4>;
	let mut v56: R<4>;
	'b3: {
		v1 = k;
		v6 = R([vdupq_n_u32(0); 2]);
		v7 = 0i64;
		v9 = add64(a0, splat64(176u64 as u64));
		v10 = lda_u64(v9, v1);
		v12 = ne64(v10, splat64(0u64 as u64));
		v13 = and_r(v1, v12);
		v14 = any(&v13);
		if v14 {
			v16 = lda_u64(v9, v13);
			v17 = i76a67fe81132699f(cx, fp.wrapping_add(13824), v13, v16, a1, a2);
			(v20, v21) = (v13, v17);
			break 'b3;
		} else {
			(v20, v21) = (v6, splat64(v7 as u64));
			break 'b3;
		}
	}
	'b8: {
		v22 = bic_r(v1, v20);
		v23 = any(&v22);
		if v23 {
			'b9: {
				v25 = fla((fp as u64).wrapping_add(7424), 4);
				v58 = (fp as u64).wrapping_add(7424);
				v26 = fla((fp as u64).wrapping_add(7680), 1);
				v27 = (fp as u64).wrapping_add(7936);
				v28 = (fp as u64).wrapping_add(30208);
				id7d1c2222df3cd49(cx, fp.wrapping_add(13824), v22, a0, a1, v58, v26, v27.wrapping_sub(v28));
				v31 = cne_r(ld_u8(((fp as u64).wrapping_add(7680)) as *const u8, iota(0), 1), R([vdupq_n_u32(0); 2]));
				v32 = v31;
				v33 = and_r(v22, v32);
				v34 = bic_r(v22, v32);
				v35 = any(&v33);
				if v35 {
					v41 = lda_u32(add64(a0, splat64(200u64 as u64)), v33);
					v42 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(7424)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) };
					v43 = i92a77de643c91a0a(cx, fp.wrapping_add(13824), v33, a0, v41, v42, a2);
					v46 = v43;
					break 'b9;
				} else {
					v46 = splat64(v7 as u64);
					break 'b9;
				}
			}
			'b12: {
				v47 = any(&v34);
				if v47 {
					v49 = fla((fp as u64).wrapping_add(7936), 80);
					v50 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(7424)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) };
					v51 = i74bd6b5b7d04d110(cx, fp.wrapping_add(13824), v34, v49, v50, a2);
					v52 = bsl_w(v34, v51, v46);
					v55 = v52;
					break 'b12;
				} else {
					v55 = v46;
					break 'b12;
				}
			}
			v56 = bsl_w(v22, v55, v21);
			v38 = v56;
			break 'b8;
		} else {
			v38 = v21;
			break 'b8;
		}
	}
	return v38;
}

/// `bloom_x`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i86672da441e8a651(cx: &Cx, fp: *mut u8, k: R<2>, a0: R<4>, a1: R<2>) -> R<2> {
	let mut v1: R<2>;
	let mut v4: R<2>;
	let mut v8: u32;
	let mut v11: u64;
	let mut v13: R<2>;
	let mut v14: R<2>;
	let mut v15: bool;
	let mut v22: R<2>;
	let mut v23: u32;
	let mut v24: R<2>;
	let mut v25: R<2>;
	let mut v26: R<2>;
	let mut v18: R<2>;
	let mut v20: R<2>;
	let mut v27: bool;
	let mut v35: R<2>;
	let mut v37: R<2>;
	let mut v38: R<2>;
	let mut v39: bool;
	let mut v29: R<2>;
	let mut v30: R<2>;
	let mut v46: R<2>;
	let mut v47: R<2>;
	let mut v48: R<2>;
	let mut v49: R<2>;
	let mut v51: R<2>;
	let mut v54: R<2>;
	let mut v55: R<2>;
	let mut v56: R<2>;
	let mut v57: R<2>;
	let mut v58: R<2>;
	let mut v59: bool;
	let mut v31: R<2>;
	let mut v32: R<2>;
	let mut v62: u32;
	'b4: {
		v1 = k;
		v4 = R([vdupq_n_u32(0); 2]);
		v8 = 0u32;
		v11 = (l64(a0)[first(&v1) & 7] as u64);
		v13 = eq64(a0, splat64(v11 as u64));
		v14 = bic_r(v1, v13);
		v15 = any(&v14);
		if v15 {
			(v22, v23, v24, v25, v26) = (v1, 0u32, a1, splat(v8 as u32), v4);
			'l3: loop {
				'b9: {
					v27 = any(&v22);
					if v27 {
						v35 = lda_u32(add64(a0, splat64(24u64 as u64)), v22);
						v37 = clt_r(splat(v23 as u32), v35);
						v38 = and_r(v22, v37);
						v39 = any(&v38);
						if v39 {
							v46 = lda_u32(add64(a0, splat64(((64u32.wrapping_add(v23.wrapping_mul(16u32)) as u64)) as u64)), v38);
							v47 = ceq_r(v46, splat(16u32 as u32));
							v48 = v47;
							v49 = and_r(v38, v48);
							v51 = bsl_r(v49, sub_r(v24, splat(1u32 as u32)), v24);
							v54 = bsl_r(v49, ceq_r(v24, splat(0u32 as u32)), v47);
							v55 = and_r(v38, v54);
							v56 = bsl_r(v55, splat(v23 as u32), v25);
							v57 = orr_r(v26, v55);
							v58 = bic_r(v38, v57);
							v59 = any(&v58);
							if v59 {
								v62 = v23.wrapping_add(1u32);
								(v22, v23, v24, v25, v26) = (v58, v62, v51, v56, v57);
								continue 'l3;
							} else {
								(v29, v30) = (v57, v56);
								break 'b9;
							}
						} else {
							(v29, v30) = (v26, v25);
							break 'b9;
						}
					} else {
						(v29, v30) = (v26, v25);
						break 'b9;
					}
				}
				v31 = bic_r(v1, v29);
				v32 = bsl_r(v31, splat(4294967295u32 as u32), v30);
				v20 = v32;
				break 'b4;
			}
		} else {
			v18 = iadbb7b18b291409c(cx, fp.wrapping_add(0), v1, v11, a1);
			v20 = v18;
			break 'b4;
		}
	}
	return v20;
}

/// `ch_fn_state`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i86730b841108da86(cx: &Cx, fp: *mut u8, k: R<2>, a0: R<4>, a1: R<4>, a2: R<2>, a3: R<2>, a4: R<4>, a5: R<4>, a6: R<2>, a7: R<2>, a8: u64, a9: u64) -> R<2> {
	let mut v3: R<2>;
	let mut v129: R<4>;
	let mut v130: u64;
	let mut v131: u64;
	let mut v132: R<4>;
	let mut v133: R<4>;
	let mut v134: u64;
	let mut v135: u64;
	let mut v136: R<4>;
	let mut v15: R<2>;
	let mut v21: bool;
	let mut v25: R<2>;
	let mut v26: u32;
	let mut v27: R<2>;
	let mut v28: R<2>;
	let mut v29: bool;
	let mut v37: R<2>;
	let mut v38: R<2>;
	let mut v39: bool;
	let mut v31: R<2>;
	let mut v32: R<2>;
	let mut v42: R<2>;
	let mut v43: R<4>;
	let mut v46: R<2>;
	let mut v47: R<2>;
	let mut v48: bool;
	let mut v33: R<2>;
	let mut v52: R<2>;
	let mut v53: R<2>;
	let mut v56: R<2>;
	let mut v57: R<2>;
	let mut v60: R<2>;
	let mut v61: R<2>;
	let mut v62: R<2>;
	let mut v63: bool;
	let mut v65: u32;
	let mut v66: R<2>;
	let mut v71: bool;
	let mut v73: R<2>;
	let mut v74: R<2>;
	let mut v75: R<2>;
	let mut v76: bool;
	let mut v79: R<2>;
	let mut v80: R<2>;
	let mut v84: R<4>;
	let mut v85: R<2>;
	let mut v87: R<2>;
	let mut v90: R<2>;
	let mut v81: R<2>;
	let mut v82: bool;
	let mut v91: R<2>;
	let mut v92: R<2>;
	let mut v93: R<2>;
	let mut v94: bool;
	let mut v126: u32;
	let mut v96: u32;
	let mut v97: R<2>;
	let mut v102: bool;
	let mut v105: R<2>;
	let mut v106: R<2>;
	let mut v107: R<2>;
	let mut v108: bool;
	let mut v111: u32;
	let mut v112: R<2>;
	let mut v117: R<2>;
	let mut v121: R<2>;
	let mut v122: R<2>;
	let mut v123: R<2>;
	let mut v124: R<2>;
	v3 = k;
	v129 = fla((fp as u64).wrapping_add(0), 4);
	v130 = (fp as u64).wrapping_add(0);
	v131 = a8.wrapping_sub(v130);
	v132 = add64(v129, splat64(v131 as u64));
	v133 = fla((fp as u64).wrapping_add(0), 4);
	v134 = (fp as u64).wrapping_add(0);
	v135 = a9.wrapping_sub(v134);
	v136 = add64(v133, splat64(v135 as u64));
	v15 = R([vdupq_n_u32(0); 2]);
	v21 = false;
	{ let v = splat(0u32 as u32); { let o: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v131 as u64))).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let w: R<2> = bsl_r(v3, v, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v131 as u64))).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } }
	{ let v = splat(0u32 as u32); { let o: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v135 as u64))).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let w: R<2> = bsl_r(v3, v, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v135 as u64))).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } }
	(v25, v26, v27, v28) = (v3, 0u32, splat(if v21 { u32::MAX } else { 0 }), v15);
	'l1: loop {
		'b6: {
			v29 = any(&v25);
			if v29 {
				v37 = clt_r(splat(v26 as u32), a7);
				v38 = and_r(v25, v37);
				v39 = any(&v38);
				if v39 {
					'b9: {
						v42 = ia5f412077573594b(cx, fp.wrapping_add(10752), v38, a0, a1, a4, a5, a6, splat(v26 as u32));
						v43 = fla((fp as u64).wrapping_add(9728), 8);
						{ let o = ld64n((fp as u64).wrapping_add(9728) as u64); st64n((fp as u64).wrapping_add(9728) as u64, bsl_w(v38, splat64((0i64 as i64) as u64), o)); }
						v46 = ceq_r(v42, splat(4294967295u32 as u32));
						v47 = bic_r(v38, v46);
						v48 = any(&v47);
						if v48 {
							v52 = i0fa60714122efc6c(cx, fp.wrapping_add(10752), v47, a0, a4, cat_w(v42, R([vdupq_n_u32(0); 2])), v43);
							v53 = bsl_r(v47, v52, splat(0u32 as u32));
							v56 = v53;
							break 'b9;
						} else {
							v56 = splat(0u32 as u32);
							break 'b9;
						}
					}
					'b12: {
						v57 = ceq_r(v56, splat(4u32 as u32));
						v60 = orr_r(v57, ceq_r(v56, splat(5u32 as u32)));
						v61 = and_r(v38, v60);
						v62 = bic_r(v38, v60);
						v63 = any(&v61);
						if v63 {
							v65 = 1u32.wrapping_shl(v26 as u32);
							v66 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v131 as u64))).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) };
							{ let v = orr_r(v66, splat(v65 as u32)); { let o: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v131 as u64))).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let w: R<2> = bsl_r(v61, v, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v131 as u64))).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } }
							break 'b12;
						} else {
							break 'b12;
						}
					}
					'b17: {
						v71 = any(&v62);
						if v71 {
							'b18: {
								v73 = ceq_r(v56, splat(1u32 as u32));
								v74 = v73;
								v75 = and_r(v62, v74);
								v76 = any(&v75);
								if v76 {
									v84 = ld64n((fp as u64).wrapping_add(9728) as u64);
									v85 = i0978926a3f0b12c5(cx, fp.wrapping_add(10752), v75, a1, a2, a3, v84);
									v87 = bsl_r(v75, cne_r(v85, splat(4294967295u32 as u32)), v73);
									v90 = v87;
									break 'b18;
								} else {
									v90 = v73;
									break 'b18;
								}
							}
							'b23: {
								v91 = v90;
								v92 = and_r(v62, v91);
								v93 = bic_r(v62, v91);
								v94 = any(&v92);
								if v94 {
									v96 = 1u32.wrapping_shl(v26 as u32);
									v97 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v131 as u64))).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) };
									{ let v = orr_r(v97, splat(v96 as u32)); { let o: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v131 as u64))).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let w: R<2> = bsl_r(v92, v, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v131 as u64))).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } }
									break 'b23;
								} else {
									break 'b23;
								}
							}
							v102 = any(&v93);
							if v102 {
								'b28: {
									v105 = ceq_r(v56, splat(6u32 as u32));
									v106 = and_r(v93, v105);
									v107 = bic_r(v93, v105);
									v108 = any(&v106);
									if v108 {
										v111 = 1u32.wrapping_shl(v26 as u32);
										v112 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v135 as u64))).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) };
										{ let v = orr_r(v112, splat(v111 as u32)); { let o: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v135 as u64))).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let w: R<2> = bsl_r(v106, v, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v135 as u64))).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } }
										break 'b28;
									} else {
										break 'b28;
									}
								}
								v117 = ceq_r(v56, splat(0u32 as u32));
								v121 = and_r(v117, clt_r(splat(v26.wrapping_add(1u32) as u32), a7));
								v122 = and_r(v107, v121);
								v123 = bsl_r(v122, splat(if false { u32::MAX } else { 0 }), v27);
								v124 = orr_r(v28, v122);
								(v79, v80) = (v124, v123);
								break 'b17;
							} else {
								(v79, v80) = (v28, v27);
								break 'b17;
							}
						} else {
							(v79, v80) = (v28, v27);
							break 'b17;
						}
					}
					v81 = bic_r(v38, v79);
					v82 = any(&v81);
					if v82 {
						v126 = v26.wrapping_add(1u32);
						(v25, v26, v27, v28) = (v81, v126, v80, v79);
						continue 'l1;
					} else {
						(v31, v32) = (v79, v80);
						break 'b6;
					}
				} else {
					(v31, v32) = (v28, v27);
					break 'b6;
				}
			} else {
				(v31, v32) = (v28, v27);
				break 'b6;
			}
		}
		v33 = bic_r(v3, v31);
		return bsl_r(v33, splat(if true { u32::MAX } else { 0 }), v32);
	}
}

/// `wave_join_scan_items`'s chunk of every lane.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i86c03a53f39b5de7(cx: Cx) {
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
	let mut v64: R<2>;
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
	v64 = iota(cx.lid0.wrapping_add(cx.l.group[0].wrapping_mul(cx.l.block[0])));
	i77b0a71bc8aefe18(cx, fp.wrapping_add(8192), v1, v64);
	return;
}

/// `src_of`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i8700638f15d95730(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: u64, a2: u64, a3: bool, a4: u64) {
	let mut v5: R<2>;
	let mut v29: u64;
	let mut v32: u32;
	let mut v33: u64;
	let mut v34: u64;
	let mut v37: u32;
	let mut v38: u64;
	let mut v39: u64;
	let mut v40: u32;
	let mut v42: u32;
	let mut v44: u32;
	let mut v47: u64;
	let mut v49: u32;
	let mut v50: u64;
	let mut v51: u32;
	let mut v52: u64;
	let mut v53: u32;
	let mut v54: u32;
	let mut v55: u64;
	let mut v56: u32;
	let mut v57: u64;
	let mut v59: u32;
	let mut v64: u32;
	let mut v87: u32;
	let mut v65: u64;
	let mut v66: u64;
	let mut v67: u64;
	let mut v68: u64;
	let mut v89: u64;
	let mut v90: u32;
	let mut v91: u32;
	let mut v94: u32;
	let mut v95: u32;
	let mut v96: u32;
	let mut v113: u32;
	let mut v97: u64;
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
	let mut v117: u64;
	let mut v136: u32;
	let mut v139: u32;
	v5 = k;
	v29 = (fp as u64).wrapping_add(6400);
	core::ptr::copy((a0 as u64) as *const u8, (v29 as u64) as *mut u8, 176);
	v32 = (((a1.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
	v33 = if4d177b29973b08b(cx, fp.wrapping_add(27136), v5, a0, v32);
	v34 = v33.wrapping_add(432u64);
	if a3 {
		'b7: {
			v37 = (((a1.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
			v38 = if4d177b29973b08b(cx, fp.wrapping_add(27136), v5, a0, v37);
			v39 = v38.wrapping_add(344u64);
			v40 = (((a2 as u64)) as *const u32).read_unaligned();
			v42 = (((v38.wrapping_add(336u64) as u64)) as *const u32).read_unaligned();
			v44 = (((v38.wrapping_add(332u64) as u64)) as *const u32).read_unaligned();
			if ((v42 < v44)) {
				v64 = v42;
				break 'b7;
			} else {
				v64 = v44;
				break 'b7;
			}
		}
		v65 = (fp as u64).wrapping_add(19968);
		v66 = a4.wrapping_add(v65);
		v67 = v66.wrapping_add(0u64);
		v68 = v29.wrapping_add(0u64);
		core::ptr::copy((v68 as u64) as *const u8, (v67 as u64) as *mut u8, 176);
		(((v66.wrapping_add(176u64) as u64)) as *mut u64).write_unaligned(v38);
		(((v66.wrapping_add(184u64) as u64)) as *mut u64).write_unaligned(v34);
		(((v66.wrapping_add(192u64) as u64)) as *mut u64).write_unaligned(v39);
		(((v66.wrapping_add(200u64) as u64)) as *mut u32).write_unaligned(4294967295u32);
		(((v66.wrapping_add(204u64) as u64)) as *mut u32).write_unaligned(0u32);
		(((v66.wrapping_add(208u64) as u64)) as *mut u32).write_unaligned(v40);
		(((v66.wrapping_add(212u64) as u64)) as *mut u32).write_unaligned(v64);
		return ;
	} else {
		'b8: {
			v47 = (fp as u64).wrapping_add(13312);
			core::ptr::copy((a2 as u64) as *const u8, (v47 as u64) as *mut u8, 20);
			v49 = (((v47 as u64)) as *const u32).read_unaligned();
			v50 = (fp as u64).wrapping_add(13316);
			v51 = (((v50 as u64)) as *const u32).read_unaligned();
			v52 = (fp as u64).wrapping_add(13320);
			v53 = (((v52 as u64)) as *const u32).read_unaligned();
			v54 = (((v47 as u64)) as *const u32).read_unaligned();
			v55 = if4d177b29973b08b(cx, fp.wrapping_add(27136), v5, a0, v54);
			v56 = (((v47 as u64)) as *const u32).read_unaligned();
			v57 = if4d177b29973b08b(cx, fp.wrapping_add(27136), v5, a0, v56);
			v59 = (((v57.wrapping_add(328u64) as u64)) as *const u32).read_unaligned();
			if ((v59 == 810440018u32)) {
				v87 = 344u32;
				break 'b8;
			} else {
				v87 = 432u32;
				break 'b8;
			}
		}
		'b12: {
			v89 = v55.wrapping_add(((v87 as u64)));
			v90 = (((v47 as u64)) as *const u32).read_unaligned();
			v91 = (((v50 as u64)) as *const u32).read_unaligned();
			if ((0u32 < v91)) {
				(v94, v95, v96) = (v90, 0u32, 0u32);
				'l11: loop {
					v97 = (fp as u64).wrapping_add(14592);
					v98 = (fp as u64).wrapping_add(35840);
					ic3c611bb678d94ac(cx, fp.wrapping_add(27136), v5, a0, v94, v97.wrapping_sub(v98));
					v102 = (((v97.wrapping_add(44u64) as u64)) as *const u32).read_unaligned();
					v104 = (((v97.wrapping_add(48u64) as u64)) as *const u32).read_unaligned();
					v106 = (((v97.wrapping_add(52u64) as u64)) as *const u32).read_unaligned();
					v107 = v104.wrapping_sub(v102);
					v108 = i5b2b9be2d0159a11(cx, fp.wrapping_add(27136), v5, v97);
					v110 = v95.wrapping_add(v107.wrapping_add(v108));
					v111 = any(&v5);
					if v111 {
						v136 = v96.wrapping_add(1u32);
						if v111 {
							v139 = (((v50 as u64)) as *const u32).read_unaligned();
							if ((v136 < v139)) {
								(v94, v95, v96) = (v106, v110, v136);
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
		v115 = a4.wrapping_add(v114);
		v116 = v115.wrapping_add(0u64);
		v117 = v29.wrapping_add(0u64);
		core::ptr::copy((v117 as u64) as *const u8, (v116 as u64) as *mut u8, 176);
		(((v115.wrapping_add(176u64) as u64)) as *mut u64).write_unaligned(0u64);
		(((v115.wrapping_add(184u64) as u64)) as *mut u64).write_unaligned(v34);
		(((v115.wrapping_add(192u64) as u64)) as *mut u64).write_unaligned(v89);
		(((v115.wrapping_add(200u64) as u64)) as *mut u32).write_unaligned(v49);
		(((v115.wrapping_add(204u64) as u64)) as *mut u32).write_unaligned(v51);
		(((v115.wrapping_add(208u64) as u64)) as *mut u32).write_unaligned(v53);
		(((v115.wrapping_add(212u64) as u64)) as *mut u32).write_unaligned(v113);
		return ;
	}
}

/// `replace_rows_header`'s chunk of every lane.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i8722cd522e468757(cx: Cx) {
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
	i3626746261e79a93(cx, fp.wrapping_add(8192), v1, v64, v65);
	return;
}

/// `delta_runs_end`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i87364df5e10fc58c(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: u32, a2: u64) -> u64 {
	let mut v6: R<2>;
	let mut v16: u64;
	let mut v17: bool;
	let mut v19: u64;
	let mut v20: u32;
	let mut v28: u64;
	let mut v24: u8;
	let mut v29: u64;
	let mut v37: u64;
	let mut v38: u64;
	let mut v45: u32;
	let mut v62: u64;
	let mut v66: u64;
	let mut v51: u64;
	let mut v52: bool;
	let mut v63: u64;
	let mut v64: bool;
	let mut v67: u64;
	let mut v75: u64;
	let mut v54: u32;
	let mut v84: u32;
	let mut v85: u64;
	let mut v88: u64;
	let mut v86: bool;
	let mut v99: u64;
	let mut v102: u64;
	let mut v103: bool;
	let mut v105: u32;
	'b4: {
		v6 = k;
		v16 = 1103u64.checked_div(64u64).unwrap_or(0).wrapping_mul(64u64);
		v17 = (0u32 < a1);
		if v17 {
			(v19, v20) = (v16, 0u32);
			'l3: loop {
				'b9: {
					v24 = (((a0.wrapping_add(((376u32.wrapping_add(v20) as u64))) as u64)) as *const u8).read_unaligned();
					if ((((v24 as u32)) == 1u32)) {
						v45 = 8u32;
						break 'b9;
					} else {
						v45 = 4u32;
						break 'b9;
					}
				}
				v51 = v19.wrapping_add((((v45 as u64)).wrapping_mul(a2))).wrapping_add(63u64).checked_div(64u64).unwrap_or(0).wrapping_mul(64u64);
				v52 = any(&v6);
				if v52 {
					v54 = v20.wrapping_add(1u32);
					if v52 {
						if ((v54 < a1)) {
							(v19, v20) = (v51, v54);
							continue 'l3;
						} else {
							v28 = v51;
							break 'b4;
						}
					} else {
						v28 = v51;
						break 'b4;
					}
				} else {
					v28 = v51;
					break 'b4;
				}
			}
		} else {
			v28 = v16;
			break 'b4;
		}
	}
	'b11: {
		v29 = 4u64.wrapping_mul(a2);
		v37 = v28.wrapping_add(v29).wrapping_add(63u64).checked_div(64u64).unwrap_or(0).wrapping_mul(64u64).wrapping_add(v29).wrapping_add(63u64).checked_div(64u64).unwrap_or(0).wrapping_mul(64u64);
		v38 = 2u64.wrapping_mul(a2);
		if ((16u64 < v38)) {
			v62 = 16u64;
			'l10: loop {
				v63 = v62.wrapping_mul(2u64);
				v64 = any(&v6);
				if v64 {
					if ((v63 < v38)) {
						v62 = v63;
						continue 'l10;
					} else {
						v66 = v63;
						break 'b11;
					}
				} else {
					v66 = v63;
					break 'b11;
				}
			}
		} else {
			v66 = 16u64;
			break 'b11;
		}
	}
	'b23: {
		v67 = 4u64.wrapping_mul(v66);
		v75 = v37.wrapping_add(v67).wrapping_add(63u64).checked_div(64u64).unwrap_or(0).wrapping_mul(64u64).wrapping_add(v67).wrapping_add(63u64).checked_div(64u64).unwrap_or(0).wrapping_mul(64u64);
		if v17 {
			(v84, v85) = (0u32, v75);
			'l22: loop {
				'b28: {
					v86 = i67520c59e280edd0(cx, fp.wrapping_add(2048), v6, a0, v84);
					if v86 {
						v99 = v85.wrapping_add(v67).wrapping_add(63u64).checked_div(64u64).unwrap_or(0).wrapping_mul(64u64).wrapping_add(v29).wrapping_add(63u64).checked_div(64u64).unwrap_or(0).wrapping_mul(64u64);
						v102 = v99;
						break 'b28;
					} else {
						v102 = v85;
						break 'b28;
					}
				}
				v103 = any(&v6);
				if v103 {
					v105 = v84.wrapping_add(1u32);
					if v103 {
						if ((v105 < a1)) {
							(v84, v85) = (v105, v102);
							continue 'l22;
						} else {
							v88 = v102;
							break 'b23;
						}
					} else {
						v88 = v102;
						break 'b23;
					}
				} else {
					v88 = v102;
					break 'b23;
				}
			}
		} else {
			v88 = v75;
			break 'b23;
		}
	}
	return v88;
}

/// `state_get`, called.
#[inline(never)]
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i874e253c314a16cf(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: R<2>, a2: R<2>, a3: R<2>) -> R<4> {
	let mut v0: R<2>;
	let mut v5: R<2>;
	let mut v6: R<4>;
	let mut v7: u64;
	let mut v8: u64;
	let mut v11: R<4>;
	v0 = k;
	v5 = ib825bef5e38c6723(cx, fp.wrapping_add(9728), v0, a0, a1, a2);
	v6 = fla((fp as u64).wrapping_add(6400), 80);
	v7 = (fp as u64).wrapping_add(6400);
	v8 = (fp as u64).wrapping_add(18432);
	i65c45821d81e97ad(cx, fp.wrapping_add(9728), v0, a0, v5, v7.wrapping_sub(v8));
	v11 = i74bd6b5b7d04d110(cx, fp.wrapping_add(9728), v0, v6, a2, a3);
	return v11;
}

/// `text_byte`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i876086cd256e5123(cx: &Cx, fp: *mut u8, k: R<2>, a0: R<4>) -> R<2> {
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
			v26 = i7efbe6f0d0209fed(cx, fp.wrapping_add(1024), v21, a0, v24, add64(a0, splat64(28u64 as u64)));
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

