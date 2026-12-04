//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use core::arch::aarch64::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::neon::w8::*;
use super::shared::*;

/// `ch_lower`, called.
pub(super) unsafe fn ide08ce5bd85f148d(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: R<2>, a3: R<2>, a4: R<2>, a5: u64, a6: R<2>, a7: bool) -> R<2> {
	let mut v24: R<2>;
	let mut v35: u32;
	let mut v37: i64;
	let mut v56: u32;
	let mut v58: u32;
	let mut v59: R<2>;
	let mut v61: R<2>;
	let mut v62: R<2>;
	let mut v63: R<2>;
	let mut v64: bool;
	let mut v66: R<4>;
	let mut v67: R<4>;
	let mut v68: R<4>;
	let mut v69: R<2>;
	let mut v71: u32;
	let mut v72: i64;
	let mut v74: u32;
	let mut v75: i64;
	let mut v76: R<2>;
	let mut v81: R<2>;
	let mut v82: R<2>;
	let mut v83: R<4>;
	let mut v84: R<4>;
	let mut v85: R<2>;
	let mut v86: R<2>;
	let mut v87: R<2>;
	let mut v88: R<2>;
	let mut v89: R<2>;
	let mut v79: R<2>;
	let mut v90: bool;
	let mut v167: R<2>;
	let mut v168: R<2>;
	let mut v169: bool;
	let mut v92: R<2>;
	let mut v93: R<2>;
	let mut v94: R<2>;
	let mut v95: R<2>;
	let mut v172: R<4>;
	let mut v173: R<4>;
	let mut v174: R<4>;
	let mut v175: R<4>;
	let mut v176: R<2>;
	let mut v177: R<4>;
	let mut v179: R<2>;
	let mut v180: R<2>;
	let mut v182: R<2>;
	let mut v183: R<2>;
	let mut v186: R<2>;
	let mut v187: R<2>;
	let mut v188: R<2>;
	let mut v189: R<2>;
	let mut v191: R<2>;
	let mut v192: R<2>;
	let mut v193: bool;
	let mut v96: R<2>;
	let mut v99: R<2>;
	let mut v100: i64;
	let mut v101: R<2>;
	let mut v102: R<2>;
	let mut v104: R<4>;
	let mut v107: R<2>;
	let mut v109: R<4>;
	let mut v112: R<2>;
	let mut v114: R<4>;
	let mut v115: R<2>;
	let mut v117: R<2>;
	let mut v119: R<4>;
	let mut v120: R<2>;
	let mut v122: R<2>;
	let mut v126: R<2>;
	let mut v128: R<4>;
	let mut v129: R<2>;
	let mut v130: R<2>;
	let mut v131: R<2>;
	let mut v132: R<2>;
	let mut v136: R<2>;
	let mut v138: R<4>;
	let mut v139: R<2>;
	let mut v143: R<2>;
	let mut v145: R<4>;
	let mut v147: R<2>;
	let mut v151: R<2>;
	let mut v155: R<2>;
	let mut v159: R<2>;
	let mut v163: R<2>;
	let mut v164: bool;
	let mut v196: R<2>;
	let mut v197: R<2>;
	let mut v200: R<2>;
	let mut v204: R<2>;
	let mut v208: R<2>;
	let mut v212: R<2>;
	let mut v216: R<2>;
	let mut v220: R<2>;
	let mut v224: R<2>;
	let mut v238: R<2>;
	let mut v239: R<2>;
	let mut v240: R<2>;
	let mut v241: R<2>;
	let mut v242: R<2>;
	let mut v230: R<2>;
	let mut v231: R<2>;
	let mut v232: R<2>;
	let mut v233: R<2>;
	let mut v234: R<2>;
	let mut v243: bool;
	let mut v235: R<2>;
	let mut v236: bool;
	let mut v252: R<2>;
	let mut v253: R<2>;
	let mut v254: bool;
	let mut v245: R<2>;
	let mut v246: R<2>;
	let mut v247: R<2>;
	let mut v381: R<2>;
	let mut v382: R<2>;
	let mut v383: R<4>;
	let mut v384: R<2>;
	let mut v385: R<2>;
	let mut v386: R<4>;
	let mut v387: R<4>;
	let mut v388: R<4>;
	let mut v389: R<2>;
	let mut v390: R<2>;
	let mut v391: R<2>;
	let mut v392: R<2>;
	let mut v393: R<2>;
	let mut v394: R<2>;
	let mut v395: R<4>;
	let mut v396: R<4>;
	let mut v397: R<2>;
	let mut v398: R<2>;
	let mut v399: R<2>;
	let mut v400: R<2>;
	let mut v401: R<2>;
	let mut v402: R<2>;
	let mut v403: R<2>;
	let mut v404: R<2>;
	let mut v405: R<2>;
	let mut v406: R<2>;
	let mut v407: R<2>;
	let mut v408: R<2>;
	let mut v409: R<2>;
	let mut v410: R<2>;
	let mut v411: R<2>;
	let mut v412: R<2>;
	let mut v413: R<2>;
	let mut v414: R<2>;
	let mut v415: R<2>;
	let mut v416: R<2>;
	let mut v257: R<2>;
	let mut v259: R<2>;
	let mut v260: R<2>;
	let mut v261: R<2>;
	let mut v262: R<2>;
	let mut v263: R<2>;
	let mut v264: bool;
	let mut v248: R<2>;
	let mut v249: bool;
	let mut v417: bool;
	let mut v267: R<4>;
	let mut v268: R<4>;
	let mut v269: R<2>;
	let mut v271: R<2>;
	let mut v273: R<2>;
	let mut v275: R<4>;
	let mut v278: R<2>;
	let mut v279: R<2>;
	let mut v280: R<2>;
	let mut v281: bool;
	let mut v284: R<2>;
	let mut v285: R<2>;
	let mut v286: R<2>;
	let mut v367: R<2>;
	let mut v374: R<2>;
	let mut v375: R<2>;
	let mut v376: R<2>;
	let mut v427: R<2>;
	let mut v428: R<2>;
	let mut v429: bool;
	let mut v419: R<2>;
	let mut v420: R<2>;
	let mut v421: R<2>;
	let mut v422: R<2>;
	let mut v290: R<4>;
	let mut v291: R<2>;
	let mut v293: R<2>;
	let mut v294: R<2>;
	let mut v295: R<2>;
	let mut v296: R<2>;
	let mut v299: R<2>;
	let mut v302: R<2>;
	let mut v303: R<2>;
	let mut v304: bool;
	let mut v307: R<2>;
	let mut v308: R<2>;
	let mut v287: R<2>;
	let mut v288: bool;
	let mut v432: R<2>;
	let mut v433: R<2>;
	let mut v434: R<2>;
	let mut v435: R<2>;
	let mut v436: R<2>;
	let mut v437: R<2>;
	let mut v438: R<2>;
	let mut v439: bool;
	let mut v423: R<2>;
	let mut v424: bool;
	let mut v325: R<2>;
	let mut v310: R<2>;
	let mut v311: R<2>;
	let mut v312: R<2>;
	let mut v313: R<2>;
	let mut v314: R<2>;
	let mut v316: R<2>;
	let mut v317: R<2>;
	let mut v318: R<2>;
	let mut v319: R<2>;
	let mut v320: R<2>;
	let mut v321: bool;
	let mut v364: R<2>;
	let mut v444: R<2>;
	let mut v483: R<2>;
	let mut v484: R<2>;
	let mut v485: R<2>;
	let mut v447: R<2>;
	let mut v448: R<4>;
	let mut v1292: R<2>;
	let mut v1293: bool;
	let mut v328: R<2>;
	let mut v331: R<2>;
	let mut v332: R<2>;
	let mut v335: R<2>;
	let mut v339: R<2>;
	let mut v345: R<2>;
	let mut v347: R<4>;
	let mut v348: R<4>;
	let mut v353: R<2>;
	let mut v355: R<4>;
	let mut v356: R<4>;
	let mut v486: bool;
	let mut v452: R<4>;
	let mut v453: R<2>;
	let mut v454: R<4>;
	let mut v455: R<4>;
	let mut v456: R<4>;
	let mut v458: R<4>;
	let mut v459: R<4>;
	let mut v460: R<4>;
	let mut v461: R<4>;
	let mut v462: R<4>;
	let mut v463: R<2>;
	let mut v464: R<2>;
	let mut v465: R<2>;
	let mut v467: R<2>;
	let mut v468: R<2>;
	let mut v469: R<2>;
	let mut v470: R<2>;
	let mut v471: R<2>;
	let mut v472: R<2>;
	let mut v473: R<2>;
	let mut v475: R<2>;
	let mut v476: R<2>;
	let mut v477: R<2>;
	let mut v479: R<2>;
	let mut v480: R<2>;
	let mut v481: R<2>;
	let mut v628: R<2>;
	let mut v629: R<2>;
	let mut v630: R<2>;
	let mut v631: R<2>;
	let mut v632: R<2>;
	let mut v633: R<2>;
	let mut v634: R<2>;
	let mut v1297: R<2>;
	let mut v1303: R<2>;
	let mut v1309: R<2>;
	let mut v1315: R<2>;
	let mut v1321: R<2>;
	let mut v1327: R<2>;
	let mut v1333: R<2>;
	let mut v1339: R<2>;
	let mut v1344: R<2>;
	let mut v1345: R<2>;
	let mut v1348: R<2>;
	let mut v1349: R<2>;
	let mut v492: R<2>;
	let mut v496: R<2>;
	let mut v497: R<2>;
	let mut v498: bool;
	let mut v488: R<2>;
	let mut v635: bool;
	let mut v1350: R<2>;
	let mut v1351: bool;
	let mut v504: R<2>;
	let mut v505: R<2>;
	let mut v506: R<2>;
	let mut v507: bool;
	let mut v489: R<2>;
	let mut v490: R<2>;
	let mut v526: R<2>;
	let mut v527: R<2>;
	let mut v528: R<2>;
	let mut v646: R<2>;
	let mut v647: R<2>;
	let mut v648: bool;
	let mut v637: R<2>;
	let mut v638: R<2>;
	let mut v639: R<2>;
	let mut v640: R<2>;
	let mut v641: R<2>;
	let mut v1354: R<2>;
	let mut v1360: R<2>;
	let mut v1366: R<2>;
	let mut v1372: R<2>;
	let mut v1378: R<2>;
	let mut v1384: R<2>;
	let mut v1390: R<2>;
	let mut v1396: R<2>;
	let mut v1397: R<2>;
	let mut v1398: R<2>;
	let mut v1399: R<2>;
	let mut v1400: R<2>;
	let mut v510: R<2>;
	let mut v511: R<2>;
	let mut v512: R<2>;
	let mut v515: R<2>;
	let mut v529: bool;
	let mut v651: R<4>;
	let mut v652: R<2>;
	let mut v654: R<2>;
	let mut v655: R<2>;
	let mut v656: R<2>;
	let mut v657: R<2>;
	let mut v658: R<2>;
	let mut v659: bool;
	let mut v642: R<2>;
	let mut v643: bool;
	let mut v1401: bool;
	let mut v516: R<2>;
	let mut v517: R<2>;
	let mut v518: R<2>;
	let mut v519: R<2>;
	let mut v520: bool;
	let mut v540: R<2>;
	let mut v543: R<2>;
	let mut v544: R<2>;
	let mut v545: bool;
	let mut v531: R<2>;
	let mut v662: R<4>;
	let mut v663: R<4>;
	let mut v664: R<2>;
	let mut v666: R<2>;
	let mut v667: R<2>;
	let mut v668: R<2>;
	let mut v669: R<2>;
	let mut v670: R<2>;
	let mut v671: bool;
	let mut v674: R<2>;
	let mut v675: R<2>;
	let mut v676: R<2>;
	let mut v677: R<2>;
	let mut v706: R<2>;
	let mut v707: R<2>;
	let mut v708: R<2>;
	let mut v709: R<2>;
	let mut v710: bool;
	let mut v713: R<2>;
	let mut v714: R<2>;
	let mut v715: R<2>;
	let mut v716: R<2>;
	let mut v717: R<2>;
	let mut v718: R<4>;
	let mut v719: R<4>;
	let mut v720: R<2>;
	let mut v721: R<2>;
	let mut v722: R<2>;
	let mut v723: R<2>;
	let mut v724: R<2>;
	let mut v725: R<2>;
	let mut v726: R<2>;
	let mut v727: R<2>;
	let mut v728: R<2>;
	let mut v729: R<2>;
	let mut v730: R<2>;
	let mut v731: R<2>;
	let mut v732: R<2>;
	let mut v733: R<2>;
	let mut v734: R<2>;
	let mut v735: R<2>;
	let mut v736: R<2>;
	let mut v737: R<2>;
	let mut v738: R<2>;
	let mut v739: R<2>;
	let mut v1410: R<2>;
	let mut v1411: R<2>;
	let mut v1412: bool;
	let mut v1403: R<2>;
	let mut v1404: R<2>;
	let mut v1405: R<2>;
	let mut v523: R<2>;
	let mut v552: R<2>;
	let mut v553: R<2>;
	let mut v554: R<2>;
	let mut v555: R<2>;
	let mut v556: bool;
	let mut v533: R<2>;
	let mut v536: R<2>;
	let mut v537: R<2>;
	let mut v538: bool;
	let mut v681: R<2>;
	let mut v682: R<2>;
	let mut v683: R<2>;
	let mut v684: bool;
	let mut v678: R<2>;
	let mut v679: bool;
	let mut v743: R<2>;
	let mut v744: R<2>;
	let mut v747: R<2>;
	let mut v740: R<2>;
	let mut v741: bool;
	let mut v1415: R<2>;
	let mut v1417: R<2>;
	let mut v1418: R<2>;
	let mut v1419: R<2>;
	let mut v1420: R<2>;
	let mut v1421: R<2>;
	let mut v1422: bool;
	let mut v1406: R<2>;
	let mut v1407: bool;
	let mut v560: R<2>;
	let mut v563: R<2>;
	let mut v564: R<4>;
	let mut v565: R<2>;
	let mut v568: R<2>;
	let mut v569: R<2>;
	let mut v570: bool;
	let mut v687: R<4>;
	let mut v688: R<2>;
	let mut v690: R<2>;
	let mut v693: R<2>;
	let mut v703: R<2>;
	let mut v748: bool;
	let mut v1289: R<2>;
	let mut v1425: R<4>;
	let mut v1426: R<4>;
	let mut v1427: R<2>;
	let mut v1428: R<2>;
	let mut v1430: R<2>;
	let mut v1432: R<2>;
	let mut v1433: R<2>;
	let mut v1434: R<2>;
	let mut v1435: bool;
	let mut v1438: R<2>;
	let mut v1439: R<2>;
	let mut v1440: R<2>;
	let mut v1520: R<2>;
	let mut v1525: R<2>;
	let mut v573: R<2>;
	let mut v576: R<2>;
	let mut v577: R<2>;
	let mut v578: R<2>;
	let mut v579: R<4>;
	let mut v694: R<2>;
	let mut v695: R<2>;
	let mut v696: R<2>;
	let mut v698: R<2>;
	let mut v699: R<2>;
	let mut v700: R<2>;
	let mut v759: R<2>;
	let mut v760: R<2>;
	let mut v761: R<2>;
	let mut v762: R<4>;
	let mut v763: R<4>;
	let mut v752: R<2>;
	let mut v753: R<2>;
	let mut v754: R<2>;
	let mut v755: R<2>;
	let mut v756: R<4>;
	let mut v757: R<4>;
	let mut v1444: R<4>;
	let mut v1445: R<2>;
	let mut v1447: R<2>;
	let mut v1448: R<2>;
	let mut v1449: R<2>;
	let mut v1450: R<2>;
	let mut v1451: R<2>;
	let mut v1452: R<2>;
	let mut v1455: R<2>;
	let mut v1458: R<2>;
	let mut v1459: R<2>;
	let mut v1462: R<2>;
	let mut v1463: R<2>;
	let mut v1464: R<2>;
	let mut v1465: R<2>;
	let mut v1441: R<2>;
	let mut v1442: bool;
	let mut v580: bool;
	let mut v764: bool;
	let mut v1467: R<2>;
	let mut v1468: R<2>;
	let mut v1469: R<2>;
	let mut v1470: R<2>;
	let mut v1471: R<2>;
	let mut v1473: R<2>;
	let mut v1474: R<2>;
	let mut v1475: R<2>;
	let mut v1476: R<2>;
	let mut v1477: R<2>;
	let mut v1478: bool;
	let mut v1515: R<2>;
	let mut v582: R<2>;
	let mut v585: R<2>;
	let mut v586: R<2>;
	let mut v587: bool;
	let mut v785: R<2>;
	let mut v788: R<2>;
	let mut v789: R<2>;
	let mut v790: bool;
	let mut v766: R<2>;
	let mut v767: R<4>;
	let mut v768: R<4>;
	let mut v827: R<2>;
	let mut v828: R<2>;
	let mut v829: R<2>;
	let mut v832: R<2>;
	let mut v833: R<2>;
	let mut v834: R<2>;
	let mut v835: R<2>;
	let mut v836: R<2>;
	let mut v837: R<2>;
	let mut v838: R<2>;
	let mut v840: R<2>;
	let mut v841: R<2>;
	let mut v843: R<2>;
	let mut v844: R<2>;
	let mut v845: R<2>;
	let mut v847: R<2>;
	let mut v848: R<2>;
	let mut v849: R<2>;
	let mut v850: bool;
	let mut v853: R<2>;
	let mut v854: R<2>;
	let mut v855: R<2>;
	let mut v856: R<2>;
	let mut v857: R<2>;
	let mut v858: R<2>;
	let mut v859: R<2>;
	let mut v860: R<2>;
	let mut v861: R<2>;
	let mut v862: R<2>;
	let mut v1482: R<2>;
	let mut v1484: R<2>;
	let mut v1490: R<2>;
	let mut v1496: R<2>;
	let mut v1498: R<4>;
	let mut v1499: R<4>;
	let mut v1504: R<2>;
	let mut v1506: R<4>;
	let mut v1507: R<4>;
	let mut v590: R<2>;
	let mut v593: R<2>;
	let mut v594: R<2>;
	let mut v595: R<2>;
	let mut v596: R<2>;
	let mut v597: R<2>;
	let mut v598: R<2>;
	let mut v599: bool;
	let mut v795: R<2>;
	let mut v797: R<4>;
	let mut v798: R<2>;
	let mut v800: R<4>;
	let mut v801: R<2>;
	let mut v802: R<2>;
	let mut v803: R<2>;
	let mut v804: bool;
	let mut v769: R<2>;
	let mut v771: R<2>;
	let mut v772: R<2>;
	let mut v773: R<2>;
	let mut v774: R<2>;
	let mut v775: R<2>;
	let mut v777: R<2>;
	let mut v778: R<2>;
	let mut v779: R<2>;
	let mut v780: R<2>;
	let mut v781: R<2>;
	let mut v782: R<2>;
	let mut v783: R<2>;
	let mut v866: R<2>;
	let mut v869: R<2>;
	let mut v870: R<2>;
	let mut v871: R<2>;
	let mut v872: bool;
	let mut v863: R<2>;
	let mut v864: bool;
	let mut v602: R<2>;
	let mut v603: R<4>;
	let mut v604: R<4>;
	let mut v607: R<4>;
	let mut v807: R<2>;
	let mut v809: R<4>;
	let mut v811: R<2>;
	let mut v814: R<2>;
	let mut v815: R<4>;
	let mut v875: R<2>;
	let mut v876: R<2>;
	let mut v877: bool;
	let mut v880: R<2>;
	let mut v916: R<2>;
	let mut v919: R<2>;
	let mut v920: R<2>;
	let mut v921: bool;
	let mut v608: R<4>;
	let mut v613: R<2>;
	let mut v615: R<2>;
	let mut v618: R<2>;
	let mut v619: R<2>;
	let mut v620: R<2>;
	let mut v621: R<2>;
	let mut v622: bool;
	let mut v816: R<2>;
	let mut v817: R<2>;
	let mut v818: R<2>;
	let mut v819: R<2>;
	let mut v820: bool;
	let mut v900: R<2>;
	let mut v901: R<2>;
	let mut v902: R<2>;
	let mut v903: bool;
	let mut v906: R<2>;
	let mut v883: R<2>;
	let mut v884: R<2>;
	let mut v885: R<2>;
	let mut v886: R<2>;
	let mut v887: R<2>;
	let mut v888: R<2>;
	let mut v889: R<2>;
	let mut v891: R<2>;
	let mut v892: R<2>;
	let mut v893: R<2>;
	let mut v894: R<2>;
	let mut v895: R<2>;
	let mut v897: R<2>;
	let mut v898: R<2>;
	let mut v925: R<2>;
	let mut v926: R<2>;
	let mut v927: R<2>;
	let mut v928: R<2>;
	let mut v929: bool;
	let mut v932: R<2>;
	let mut v933: R<2>;
	let mut v934: R<2>;
	let mut v935: R<2>;
	let mut v936: R<2>;
	let mut v937: R<2>;
	let mut v938: R<2>;
	let mut v939: R<2>;
	let mut v940: R<2>;
	let mut v941: R<2>;
	let mut v942: R<2>;
	let mut v943: R<2>;
	let mut v944: R<2>;
	let mut v945: R<2>;
	let mut v625: R<2>;
	let mut v823: R<2>;
	let mut v909: R<2>;
	let mut v910: R<2>;
	let mut v913: R<2>;
	let mut v907: R<2>;
	let mut v997: R<2>;
	let mut v998: R<2>;
	let mut v999: R<2>;
	let mut v1000: R<2>;
	let mut v1002: R<2>;
	let mut v1003: R<2>;
	let mut v1004: R<2>;
	let mut v1005: R<2>;
	let mut v1007: R<2>;
	let mut v1008: R<2>;
	let mut v1009: R<2>;
	let mut v1011: R<2>;
	let mut v1012: R<2>;
	let mut v1013: R<2>;
	let mut v1014: R<2>;
	let mut v1017: R<2>;
	let mut v1018: R<2>;
	let mut v1019: R<2>;
	let mut v1020: R<2>;
	let mut v947: R<2>;
	let mut v953: R<2>;
	let mut v955: R<4>;
	let mut v960: R<2>;
	let mut v966: R<2>;
	let mut v968: R<4>;
	let mut v970: R<2>;
	let mut v976: R<2>;
	let mut v978: R<4>;
	let mut v979: R<4>;
	let mut v984: R<2>;
	let mut v986: R<4>;
	let mut v991: R<2>;
	let mut v1138: R<2>;
	let mut v1139: R<2>;
	let mut v1140: R<2>;
	let mut v1141: R<2>;
	let mut v914: R<2>;
	let mut v1022: R<2>;
	let mut v1023: R<2>;
	let mut v1024: bool;
	let mut v1142: bool;
	let mut v1026: R<4>;
	let mut v1027: R<2>;
	let mut v1028: R<2>;
	let mut v1029: R<2>;
	let mut v1030: R<2>;
	let mut v1031: bool;
	let mut v1034: R<2>;
	let mut v1035: R<2>;
	let mut v1036: R<2>;
	let mut v1037: R<2>;
	let mut v1038: R<2>;
	let mut v1039: R<2>;
	let mut v1040: R<2>;
	let mut v1041: R<2>;
	let mut v1162: R<2>;
	let mut v1163: R<2>;
	let mut v1164: bool;
	let mut v1144: R<2>;
	let mut v1145: R<2>;
	let mut v1048: R<4>;
	let mut v1049: R<4>;
	let mut v1050: R<2>;
	let mut v1052: R<2>;
	let mut v1055: R<2>;
	let mut v1043: R<2>;
	let mut v1044: R<2>;
	let mut v1045: R<2>;
	let mut v1046: bool;
	let mut v1167: R<4>;
	let mut v1168: R<2>;
	let mut v1169: R<4>;
	let mut v1170: R<4>;
	let mut v1171: R<2>;
	let mut v1172: R<2>;
	let mut v1174: R<2>;
	let mut v1176: R<2>;
	let mut v1178: R<4>;
	let mut v1181: R<2>;
	let mut v1182: R<2>;
	let mut v1183: bool;
	let mut v1148: R<2>;
	let mut v1155: R<2>;
	let mut v1157: R<2>;
	let mut v1158: R<2>;
	let mut v1159: R<2>;
	let mut v1056: R<2>;
	let mut v1057: R<2>;
	let mut v1058: bool;
	let mut v1123: R<2>;
	let mut v1126: R<2>;
	let mut v1186: R<4>;
	let mut v1187: R<2>;
	let mut v1188: R<2>;
	let mut v1191: R<2>;
	let mut v1192: R<2>;
	let mut v1193: R<2>;
	let mut v1194: R<2>;
	let mut v1197: R<2>;
	let mut v1199: R<4>;
	let mut v1200: R<2>;
	let mut v1201: R<2>;
	let mut v1202: bool;
	let mut v1205: R<2>;
	let mut v1206: R<2>;
	let mut v1207: R<2>;
	let mut v1060: R<4>;
	let mut v1061: R<4>;
	let mut v1062: R<2>;
	let mut v1064: R<2>;
	let mut v1065: R<2>;
	let mut v1066: bool;
	let mut v1131: R<2>;
	let mut v1132: R<2>;
	let mut v1133: R<2>;
	let mut v1134: R<2>;
	let mut v1136: R<2>;
	let mut v1246: R<2>;
	let mut v1247: R<2>;
	let mut v1248: R<2>;
	let mut v1249: R<2>;
	let mut v1250: R<2>;
	let mut v1251: R<2>;
	let mut v1252: bool;
	let mut v1208: R<2>;
	let mut v1210: R<2>;
	let mut v1213: R<2>;
	let mut v1214: R<2>;
	let mut v1217: R<2>;
	let mut v1221: R<2>;
	let mut v1227: R<2>;
	let mut v1229: R<4>;
	let mut v1230: R<4>;
	let mut v1235: R<2>;
	let mut v1237: R<4>;
	let mut v1238: R<4>;
	let mut v1243: R<2>;
	let mut v1244: bool;
	let mut v1071: R<2>;
	let mut v1074: R<2>;
	let mut v1076: R<2>;
	let mut v1077: R<2>;
	let mut v1078: R<2>;
	let mut v1079: R<2>;
	let mut v1080: R<2>;
	let mut v1081: bool;
	let mut v1256: R<2>;
	let mut v1259: R<2>;
	let mut v1260: R<2>;
	let mut v1261: R<2>;
	let mut v1262: bool;
	let mut v1285: R<2>;
	let mut v1086: R<2>;
	let mut v1087: R<2>;
	let mut v1089: R<2>;
	let mut v1090: R<2>;
	let mut v1091: R<2>;
	let mut v1092: R<2>;
	let mut v1094: R<2>;
	let mut v1095: R<2>;
	let mut v1096: R<2>;
	let mut v1097: R<2>;
	let mut v1099: R<2>;
	let mut v1100: R<2>;
	let mut v1101: R<2>;
	let mut v1103: R<2>;
	let mut v1104: R<2>;
	let mut v1105: R<2>;
	let mut v1106: R<2>;
	let mut v1108: R<2>;
	let mut v1111: R<2>;
	let mut v1112: R<2>;
	let mut v1113: R<2>;
	let mut v1114: R<2>;
	let mut v1115: R<2>;
	let mut v1116: R<2>;
	let mut v1117: R<2>;
	let mut v1265: R<2>;
	let mut v1268: R<2>;
	let mut v1118: R<2>;
	let mut v1119: R<2>;
	let mut v1120: R<2>;
	let mut v1269: bool;
	let mut v1272: R<2>;
	let mut v1273: R<2>;
	let mut v1274: R<2>;
	let mut v1276: R<2>;
	let mut v1278: R<2>;
	let mut v1281: R<2>;
	'b4: {
		v24 = k;
		v35 = 0u32;
		v37 = 0i64;
		v56 = (((a0.wrapping_add(176u64) as u64)) as *const u32).read_unaligned();
		v58 = (((a0.wrapping_add(180u64) as u64)) as *const u32).read_unaligned();
		v59 = i7ff4648e9f252423(Cx { fp: cx.fp.wrapping_add(19968), ..cx }, v24, a0, a2);
		v61 = ceq_r(v59, splat(4294967295u32 as u32));
		v62 = and_r(v24, v61);
		v63 = bic_r(v24, v62);
		v64 = any(&v63);
		if v64 {
			v66 = ifbc99a1acede6ae8(Cx { fp: cx.fp.wrapping_add(19968), ..cx }, v63, a0, v56, a2, 0u32);
			v67 = ifbc99a1acede6ae8(Cx { fp: cx.fp.wrapping_add(19968), ..cx }, v63, a0, v56, a2, 1u32);
			v68 = ifbc99a1acede6ae8(Cx { fp: cx.fp.wrapping_add(19968), ..cx }, v63, a0, v56, a2, 2u32);
			v69 = ie7ad84d863c50cfd(Cx { fp: cx.fp.wrapping_add(19968), ..cx }, v63, a0, a1, v66, v67);
			v71 = (((a1.wrapping_add(424u64) as u64)) as *const u32).read_unaligned();
			v72 = (v71 as i64);
			v74 = (((a1.wrapping_add(420u64) as u64)) as *const u32).read_unaligned();
			v75 = (v74 as i64);
			v76 = i680c85566afab0d4(Cx { fp: cx.fp.wrapping_add(19968), ..cx }, v63, a0, v66, v67, true, (0i64 as i64), (0i64 as i64));
			(v81, v82, v83, v84, v85, v86, v87, v88, v89) = (v63, v76, splat64((0i64 as i64) as u64), splat64((0i64 as i64) as u64), splat(if true { u32::MAX } else { 0 }), splat(0u32 as u32), splat(4294967295u32 as u32), splat(0u32 as u32), splat(4294967295u32 as u32));
			'l3: loop {
				'b9: {
					v90 = any(&v81);
					if v90 {
						v167 = cne_r(v82, splat(4294967295u32 as u32));
						v168 = and_r(v81, v167);
						v169 = any(&v168);
						if v169 {
							v172 = ifbc99a1acede6ae8(Cx { fp: cx.fp.wrapping_add(27648), ..cx }, v168, a0, v58, v82, 2u32);
							v173 = bsl_w(v168, v172, v83);
							v174 = ifbc99a1acede6ae8(Cx { fp: cx.fp.wrapping_add(27648), ..cx }, v168, a0, v58, v82, 3u32);
							v175 = bsl_w(v168, v174, v84);
							v176 = bsl_r(v168, splat(if false { u32::MAX } else { 0 }), v85);
							v177 = ifbc99a1acede6ae8(Cx { fp: cx.fp.wrapping_add(19968), ..cx }, v168, a0, v58, v82, 4u32);
							v179 = ne64(v177, splat64(v72 as u64));
							v180 = and_r(v168, v179);
							v182 = bsl_r(v180, add_r(v86, splat(1u32 as u32)), v86);
							v183 = cgt_r(a3, splat(0u32 as u32));
							v186 = and_r(v183, ceq_r(v182, a3));
							v187 = and_r(v180, v186);
							v188 = bsl_r(v187, v82, v87);
							v189 = bsl_r(v187, v88, v89);
							v191 = bsl_r(v168, add_r(v88, splat(1u32 as u32)), v88);
							v192 = bic_r(v168, v62);
							v193 = any(&v192);
							if v193 {
								v196 = ic88f87738e205fda(Cx { fp: cx.fp.wrapping_add(19968), ..cx }, v192, a0, v66, v67, v176, v173, v175);
								v197 = bsl_r(v192, v196, v82);
								(v81, v82, v83, v84, v85, v86, v87, v88, v89) = (v192, v197, v173, v175, v176, v182, v188, v191, v189);
								continue 'l3;
							} else {
								(v92, v93, v94, v95) = (v182, v189, v191, v188);
								break 'b9;
							}
						} else {
							(v92, v93, v94, v95) = (v86, v89, v88, v87);
							break 'b9;
						}
					} else {
						(v92, v93, v94, v95) = (v86, v89, v88, v87);
						break 'b9;
					}
				}
				'b15: {
					v96 = ceq_r(v69, R([vdupq_n_u32(0); 2]));
					v99 = and_r(v96, ceq_r(a3, add_r(v92, splat(1u32 as u32))));
					v100 = ((-1i64 as i32) as i64);
					v101 = ia518d67ddee95f27(Cx { fp: cx.fp.wrapping_add(19968), ..cx }, v63, a0, v66, v67, v100, v100);
					v102 = add_r(a4, splat(0u32 as u32));
					v104 = add64(splat64(a1 as u64), cat_w(v102, R([vdupq_n_u32(0); 2])));
					{ let i = words2(v102); stj_u32(v63, (lo::<2, 4>(v66)), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
					v107 = add_r(a4, splat(4u32 as u32));
					v109 = add64(splat64(a1 as u64), cat_w(v107, R([vdupq_n_u32(0); 2])));
					{ let i = words2(v107); stj_u32(v63, (lo::<2, 4>(v67)), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
					v112 = add_r(a4, splat(8u32 as u32));
					v114 = add64(splat64(a1 as u64), cat_w(v112, R([vdupq_n_u32(0); 2])));
					v115 = lo::<2, 4>(v68);
					{ let i = words2(v112); stj_u32(v63, v115, |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
					v117 = add_r(a4, splat(12u32 as u32));
					v119 = add64(splat64(a1 as u64), cat_w(v117, R([vdupq_n_u32(0); 2])));
					v120 = i2e11740be06a57b6(Cx { fp: cx.fp.wrapping_add(19968), ..cx }, v63, a0, v66);
					{ let i = words2(v117); stj_u32(v63, v120, |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
					v122 = add_r(a4, splat(16u32 as u32));
					{ let i = words2(v122); stj_u32(v63, v93, |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
					v126 = add_r(a4, splat(20u32 as u32));
					v128 = add64(splat64(a1 as u64), cat_w(v126, R([vdupq_n_u32(0); 2])));
					v129 = v69;
					v130 = bic_r(v63, v129);
					v131 = v99;
					v132 = bic_r(v130, v131);
					{ let i = words2(v126); stj_u32(v63, bsl_r(v130, bsl_r(v132, splat(1u32 as u32), splat(2u32 as u32)), splat(0u32 as u32)), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
					v136 = add_r(a4, splat(24u32 as u32));
					v138 = add64(splat64(a1 as u64), cat_w(v136, R([vdupq_n_u32(0); 2])));
					v139 = bic_r(v63, v131);
					{ let i = words2(v136); stj_u32(v63, add_r(v94, bsl_r(v139, splat(0u32 as u32), splat(1u32 as u32))), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
					v143 = add_r(a4, splat(28u32 as u32));
					v145 = add64(splat64(a1 as u64), cat_w(v143, R([vdupq_n_u32(0); 2])));
					{ let i = words2(v143); stj_u32(v63, splat(0u32 as u32), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
					v147 = add_r(a4, splat(32u32 as u32));
					{ let i = words2(v147); stj_u32(v63, v101, |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
					v151 = add_r(a4, splat(36u32 as u32));
					{ let i = words2(v151); stj_u32(v63, a2, |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
					v155 = add_r(a4, splat(40u32 as u32));
					{ let i = words2(v155); stj_u32(v63, a3, |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
					v159 = add_r(a4, splat(44u32 as u32));
					{ let i = words2(v159); stj_u32(v63, splat(0u32 as u32), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
					v163 = and_r(v63, v131);
					v164 = any(&v163);
					if v164 {
						v200 = add_r(a4, splat(48u32 as u32));
						{ let i = words2(v200); stj_u32(v163, splat(7u32 as u32), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
						v204 = add_r(a4, splat(52u32 as u32));
						{ let i = words2(v204); stj_u32(v163, v115, |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
						v208 = add_r(a4, splat(56u32 as u32));
						{ let i = words2(v208); stj_u32(v163, v101, |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
						v212 = add_r(a4, splat(60u32 as u32));
						{ let i = words2(v212); stj_u32(v163, splat(511u32 as u32), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
						v216 = add_r(a4, splat(64u32 as u32));
						{ let i = words2(v216); stj_u32(v163, splat(4294967295u32 as u32), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
						v220 = add_r(a4, splat(68u32 as u32));
						{ let i = words2(v220); stj_u32(v163, splat(4294967295u32 as u32), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
						v224 = add_r(a4, splat(72u32 as u32));
						{ let i = words2(v224); stj_u32(v163, splat(0u32 as u32), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
						(v238, v239, v240, v241, v242) = (v163, splat(0u32 as u32), splat(0u32 as u32), v62, splat(0u32 as u32));
						'l14: loop {
							'b22: {
								v243 = any(&v238);
								if v243 {
									v252 = clt_r(v239, v101);
									v253 = and_r(v238, v252);
									v254 = any(&v253);
									if v254 {
										'b32: {
											v257 = i305c0e8abccaa3b1(Cx { fp: cx.fp.wrapping_add(19968), ..cx }, v253, a0, v66, v67, v100, v100, v239);
											v259 = ceq_r(v257, splat(4294967295u32 as u32));
											v260 = and_r(v253, v259);
											v261 = bsl_r(v260, splat(8u32 as u32), v240);
											v262 = orr_r(v241, v260);
											v263 = bic_r(v253, v262);
											v264 = any(&v263);
											if v264 {
												'b38: {
													v267 = cat_w(v257, R([vdupq_n_u32(0); 2]));
													v268 = fla(cx.fp as u64 + 13568, 8);
													v269 = if78ebcb067d3ab91(Cx { fp: cx.fp.wrapping_add(19968), ..cx }, v263, splat64(a0 as u64), v66, v267, v268);
													v271 = add_r(splat(20u32 as u32), mul_r(splat(4u32 as u32), v239));
													v273 = add_r(a4, mul_r(splat(4u32 as u32), v271));
													v275 = add64(splat64(a1 as u64), cat_w(v273, R([vdupq_n_u32(0); 2])));
													{ let i = words2(v273); stj_u32(v263, splat(0u32 as u32), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
													v278 = ceq_r(v269, splat(1u32 as u32));
													v279 = and_r(v263, v278);
													v280 = bic_r(v263, v278);
													v281 = any(&v279);
													if v281 {
														v290 = ld64n((cx.fp as u64 + 13568) as u64);
														v291 = i5b07400771ae4e35(Cx { fp: cx.fp.wrapping_add(19968), ..cx }, v279, splat64(a1 as u64), a4, v271, v290);
														v293 = cne_r(v291, splat(4294967295u32 as u32));
														v294 = and_r(v279, v293);
														v295 = bic_r(v279, v293);
														v296 = bsl_r(v294, splat(3u32 as u32), v269);
														v299 = add_r(a4, mul_r(splat(4u32 as u32), add_r(v291, splat(1u32 as u32))));
														v302 = ld_u32(base_on(&v294, 0u64.wrapping_add((a1 as u64))), ix_on(v294, v299), 1);
														v303 = bsl_r(v294, v302, splat(0u32 as u32));
														v304 = any(&v295);
														if v304 {
															v325 = bsl_r(v295, orr_r(splat(65024u32 as u32), R(core::array::from_fn(|r| vshlq_u32(v239.0[r], vdupq_n_s32((((16u32 as u32) % 32) as i32)))))), v303);
															(v307, v308) = (v296, v325);
															break 'b38;
														} else {
															(v307, v308) = (v296, v303);
															break 'b38;
														}
													} else {
														(v307, v308) = (v269, splat(0u32 as u32));
														break 'b38;
													}
												}
												v310 = ceq_r(v307, splat(6u32 as u32));
												v311 = and_r(v280, v310);
												v312 = bic_r(v280, v310);
												v313 = bsl_r(v311, splat(6u32 as u32), v261);
												v314 = orr_r(v262, v311);
												v316 = ceq_r(v307, splat(0u32 as u32));
												v317 = and_r(v312, v316);
												v318 = bsl_r(v317, splat(8u32 as u32), v313);
												v319 = orr_r(v314, v317);
												v320 = bic_r(v263, v319);
												v321 = any(&v320);
												if v321 {
													v328 = ceq_r(v307, splat(4u32 as u32));
													v331 = orr_r(v328, ceq_r(v307, splat(5u32 as u32)));
													v332 = and_r(v320, v331);
													v335 = bsl_r(v332, orr_r(v242, R(core::array::from_fn(|r| vshlq_u32(splat(1u32 as u32).0[r], vreinterpretq_s32_u32(vandq_u32(v239.0[r], vdupq_n_u32(31))))))), v242);
													{ let i = words2(v273); stj_u32(v320, v307, |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
													v339 = add_r(a4, mul_r(splat(4u32 as u32), add_r(v271, splat(1u32 as u32))));
													{ let i = words2(v339); stj_u32(v320, v308, |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
													v345 = add_r(a4, mul_r(splat(4u32 as u32), add_r(v271, splat(2u32 as u32))));
													v347 = add64(splat64(a1 as u64), cat_w(v345, R([vdupq_n_u32(0); 2])));
													v348 = ld64n((cx.fp as u64 + 13568) as u64);
													{ let i = words2(v345); stj_u32(v320, (lo::<2, 4>(v348)), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
													v353 = add_r(a4, mul_r(splat(4u32 as u32), add_r(v271, splat(3u32 as u32))));
													v355 = add64(splat64(a1 as u64), cat_w(v353, R([vdupq_n_u32(0); 2])));
													v356 = ld64n((cx.fp as u64 + 13568) as u64);
													{ let i = words2(v353); stj_u32(v320, (lo::<2, 4>(shr64(v356, (32u64 as u32) % 64))), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
													(v284, v285, v286) = (v319, v318, v335);
													break 'b32;
												} else {
													(v284, v285, v286) = (v319, v318, v242);
													break 'b32;
												}
											} else {
												(v284, v285, v286) = (v262, v261, v242);
												break 'b32;
											}
										}
										v287 = bic_r(v253, v284);
										v288 = any(&v287);
										if v288 {
											v364 = bsl_r(v287, add_r(v239, splat(1u32 as u32)), v239);
											(v238, v239, v240, v241, v242) = (v287, v364, v285, v284, v286);
											continue 'l14;
										} else {
											(v245, v246, v247) = (v284, v286, v285);
											break 'b22;
										}
									} else {
										(v245, v246, v247) = (v241, v242, v240);
										break 'b22;
									}
								} else {
									(v245, v246, v247) = (v241, v242, v240);
									break 'b22;
								}
							}
							v248 = bic_r(v163, v245);
							v249 = any(&v248);
							if v249 {
								v367 = add_r(a4, splat(76u32 as u32));
								{ let i = words2(v367); stj_u32(v248, v246, |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
								v374 = bsl_r(v248, add_r(splat(12u32 as u32), add_r(splat(8u32 as u32), mul_r(splat(4u32 as u32), v101))), splat(12u32 as u32));
								v375 = bsl_r(v248, splat(1u32 as u32), splat(0u32 as u32));
								v376 = bsl_r(v248, splat(if false { u32::MAX } else { 0 }), splat(if true { u32::MAX } else { 0 }));
								(v230, v231, v232, v233, v234) = (v245, v374, v247, v376, v375);
								break 'b15;
							} else {
								(v230, v231, v232, v233, v234) = (v245, splat(12u32 as u32), v247, splat(if true { u32::MAX } else { 0 }), splat(0u32 as u32));
								break 'b15;
							}
						}
					} else {
						(v230, v231, v232, v233, v234) = (v62, splat(12u32 as u32), splat(0u32 as u32), splat(if true { u32::MAX } else { 0 }), splat(0u32 as u32));
						break 'b15;
					}
				}
				v235 = bic_r(v63, v230);
				v236 = any(&v235);
				if v236 {
					(v381, v382, v383, v384, v385, v386, v387, v388, v389, v390, v391, v392, v393, v394, v395, v396, v397, v398, v399, v400, v401, v402, v403, v404, v405, v406, v407, v408, v409, v410, v411, v412, v413, v414, v415, v416) = (v235, splat(0u32 as u32), splat64(0u64 as u64), v231, v230, splat64(v37 as u64), splat64(v37 as u64), splat64(v37 as u64), splat(v35 as u32), splat(v35 as u32), splat(v35 as u32), splat(v35 as u32), v232, splat(v35 as u32), splat64(v37 as u64), splat64(v37 as u64), splat(v35 as u32), splat(v35 as u32), splat(v35 as u32), v233, splat(v35 as u32), splat(v35 as u32), splat(v35 as u32), splat(v35 as u32), splat(v35 as u32), splat(v35 as u32), splat(v35 as u32), splat(v35 as u32), splat(v35 as u32), splat(v35 as u32), splat(v35 as u32), splat(v35 as u32), splat(v35 as u32), splat(v35 as u32), v234, splat(v35 as u32));
					'l23: loop {
						'b35: {
							v417 = any(&v381);
							if v417 {
								v427 = clt_r(v382, v94);
								v428 = and_r(v381, v427);
								v429 = any(&v428);
								if v429 {
									'b48: {
										v432 = ceq_r(v382, splat(0u32 as u32));
										v433 = cne_r(v95, splat(4294967295u32 as u32));
										v434 = and_r(v432, v433);
										v435 = v434;
										v436 = and_r(v428, v435);
										v437 = bic_r(v428, v435);
										v438 = bsl_r(v436, v93, splat(4294967295u32 as u32));
										v439 = any(&v437);
										if v439 {
											v444 = orr_r(orr_r(cgt_r(v382, splat(0u32 as u32)), v433), v99);
											(v483, v484, v485) = (v437, splat(0u32 as u32), v438);
											'l47: loop {
												'b57: {
													v486 = any(&v483);
													if v486 {
														v492 = clt_r(v484, v94);
														v496 = and_r(and_r(v492, ceq_r(v485, splat(4294967295u32 as u32))), v444);
														v497 = and_r(v483, v496);
														v498 = any(&v497);
														if v498 {
															'b69: {
																v504 = eq64(and_r(shrv64(v383, and_r(lo::<2, 4>(cat_w(v484, R([vdupq_n_u32(0); 2]))), splat(63))), splat64(1u64 as u64)), splat64(0u64 as u64));
																v505 = v504;
																v506 = and_r(v497, v505);
																v507 = any(&v506);
																if v507 {
																	v510 = i048f4c2c1315465d(Cx { fp: cx.fp.wrapping_add(19968), ..cx }, v506, a0, v66, v67, v484);
																	v511 = i699f085bcc70ba4d(Cx { fp: cx.fp.wrapping_add(19968), ..cx }, v506, splat64(a0 as u64), splat64(a1 as u64), a4, v384, v66, v67, v510, v69, v99, v68);
																	v512 = bsl_r(v506, v511, v504);
																	v515 = v512;
																	break 'b69;
																} else {
																	v515 = v504;
																	break 'b69;
																}
															}
															v516 = v515;
															v517 = and_r(v497, v516);
															v518 = bsl_r(v517, v484, v485);
															v519 = bic_r(v497, v385);
															v520 = any(&v519);
															if v520 {
																v523 = bsl_r(v519, add_r(v484, splat(1u32 as u32)), v484);
																(v483, v484, v485) = (v519, v523, v518);
																continue 'l47;
															} else {
																v488 = v518;
																break 'b57;
															}
														} else {
															v488 = v485;
															break 'b57;
														}
													} else {
														v488 = v485;
														break 'b57;
													}
												}
												v489 = bic_r(v437, v385);
												v490 = cne_r(v488, splat(4294967295u32 as u32));
												(v526, v527, v528) = (v489, splat(0u32 as u32), v488);
												'l64: loop {
													'b82: {
														v529 = any(&v526);
														if v529 {
															v540 = clt_r(v527, v94);
															v543 = and_r(v540, ceq_r(v528, splat(4294967295u32 as u32)));
															v544 = and_r(v526, v543);
															v545 = any(&v544);
															if v545 {
																v552 = eq64(and_r(shrv64(v383, and_r(lo::<2, 4>(cat_w(v527, R([vdupq_n_u32(0); 2]))), splat(63))), splat64(1u64 as u64)), splat64(0u64 as u64));
																v553 = and_r(v544, v552);
																v554 = bsl_r(v553, v527, v528);
																v555 = bic_r(v544, v385);
																v556 = any(&v555);
																if v556 {
																	v560 = bsl_r(v555, add_r(v527, splat(1u32 as u32)), v527);
																	(v526, v527, v528) = (v555, v560, v554);
																	continue 'l64;
																} else {
																	v531 = v554;
																	break 'b82;
																}
															} else {
																v531 = v528;
																break 'b82;
															}
														} else {
															v531 = v528;
															break 'b82;
														}
													}
													v533 = and_r(cne_r(v531, splat(4294967295u32 as u32)), splat(if a7 { u32::MAX } else { 0 }));
													v536 = and_r(v533, ceq_r(v490, R([vdupq_n_u32(0); 2])));
													v537 = and_r(v489, v536);
													v538 = any(&v537);
													if v538 {
														v563 = i048f4c2c1315465d(Cx { fp: cx.fp.wrapping_add(19968), ..cx }, v537, a0, v66, v67, v531);
														v564 = ifbc99a1acede6ae8(Cx { fp: cx.fp.wrapping_add(19968), ..cx }, v537, a0, v58, v563, 4u32);
														v565 = ne64(v564, splat64(v72 as u64));
														v568 = and_r(v565, ne64(v564, splat64(v75 as u64)));
														v569 = and_r(v537, v568);
														v570 = any(&v569);
														if v570 {
															v573 = bsl_r(v569, splat(4294967295u32 as u32), v531);
															(v576, v577, v578, v579) = (v569, splat(0u32 as u32), v573, v386);
															'l115: loop {
																v580 = any(&v576);
																if v580 {
																	v582 = clt_r(v577, splat(64u32 as u32));
																	v585 = and_r(v582, ceq_r(v578, splat(4294967295u32 as u32)));
																	v586 = and_r(v576, v585);
																	v587 = any(&v586);
																	if v587 {
																		'b145: {
																			v590 = add_r(a6, v577);
																			v593 = ld_u8((0u64.wrapping_add((a5 as u64))) as *const u8, ix_on(v586, v590), 1);
																			v594 = v593;
																			v595 = clt_r(v594, v94);
																			v596 = v595;
																			v597 = and_r(v586, v596);
																			v598 = bic_r(v586, v596);
																			v599 = any(&v597);
																			if v599 {
																				v602 = i048f4c2c1315465d(Cx { fp: cx.fp.wrapping_add(19968), ..cx }, v597, a0, v66, v67, v594);
																				v603 = ifbc99a1acede6ae8(Cx { fp: cx.fp.wrapping_add(19968), ..cx }, v597, a0, v58, v602, 4u32);
																				v604 = bsl_w(v597, v603, v579);
																				v607 = v604;
																				break 'b145;
																			} else {
																				v607 = v579;
																				break 'b145;
																			}
																		}
																		v608 = bsl_w(v598, splat64(v72 as u64), v607);
																		v613 = and_r(v595, eq64(and_r(shrv64(v383, and_r(lo::<2, 4>(cat_w(v593, R([vdupq_n_u32(0); 2]))), splat(63))), splat64(1u64 as u64)), splat64(0u64 as u64)));
																		v615 = and_r(v613, ne64(v608, splat64(v72 as u64)));
																		v618 = and_r(v615, ne64(v608, splat64(v75 as u64)));
																		v619 = and_r(v586, v618);
																		v620 = bsl_r(v619, v594, v578);
																		v621 = bic_r(v586, v385);
																		v622 = any(&v621);
																		if v622 {
																			v625 = bsl_r(v621, add_r(v577, splat(1u32 as u32)), v577);
																			(v576, v577, v578, v579) = (v621, v625, v620, v608);
																			continue 'l115;
																		} else {
																			(v447, v448) = (v620, v608);
																			break 'b48;
																		}
																	} else {
																		(v447, v448) = (v578, v579);
																		break 'b48;
																	}
																} else {
																	(v447, v448) = (v578, v579);
																	break 'b48;
																}
															}
														} else {
															(v447, v448) = (v531, v386);
															break 'b48;
														}
													} else {
														(v447, v448) = (v531, v386);
														break 'b48;
													}
												}
											}
										} else {
											(v447, v448) = (v438, v386);
											break 'b48;
										}
									}
									v452 = bsl_w(v428, orr_r(v383, shlv64(splat64(1u64 as u64), and_r(lo::<2, 4>(cat_w(v447, R([vdupq_n_u32(0); 2]))), splat(63)))), v383);
									v453 = i048f4c2c1315465d(Cx { fp: cx.fp.wrapping_add(19968), ..cx }, v428, a0, v66, v67, v447);
									v454 = fla(cx.fp as u64 + 13568, 8);
									v455 = ifbc99a1acede6ae8(Cx { fp: cx.fp.wrapping_add(27648), ..cx }, v428, a0, v58, v453, 2u32);
									v456 = bsl_w(v428, v455, v387);
									{ let i = words2(iota(0)); stj_u64(v428, v456, |j| (((cx.fp as u64 + 13568)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
									v458 = ifbc99a1acede6ae8(Cx { fp: cx.fp.wrapping_add(27648), ..cx }, v428, a0, v58, v453, 3u32);
									v459 = bsl_w(v428, v458, v388);
									v460 = ifbc99a1acede6ae8(Cx { fp: cx.fp.wrapping_add(19968), ..cx }, v428, a0, v58, v453, 4u32);
									v461 = ifbc99a1acede6ae8(Cx { fp: cx.fp.wrapping_add(19968), ..cx }, v428, a0, v58, v453, 5u32);
									v462 = ld64n((cx.fp as u64 + 13568) as u64);
									v463 = i53ef277a6bfbd223(Cx { fp: cx.fp.wrapping_add(19968), ..cx }, v428, a0, v66, v67, v462, v459);
									v464 = ceq_r(v95, splat(4294967295u32 as u32));
									v465 = eq64(v460, splat64(v72 as u64));
									v467 = orr_r(v464, v465);
									v468 = and_r(v428, v467);
									v469 = bic_r(v428, v467);
									v470 = bsl_r(v468, splat(0u32 as u32), v389);
									v471 = and_r(v469, v435);
									v472 = bic_r(v469, v435);
									v473 = bsl_r(v471, splat(2u32 as u32), v390);
									v475 = clt_r(v447, v93);
									v476 = and_r(v472, v475);
									v477 = bic_r(v472, v475);
									v479 = bsl_r(v477, splat(3u32 as u32), bsl_r(v476, splat(4u32 as u32), v391));
									v480 = bsl_r(v472, v479, v473);
									v481 = bsl_r(v469, v480, v470);
									(v628, v629, v630, v631, v632, v633, v634) = (v428, splat(0u32 as u32), v392, v393, v385, splat(if false { u32::MAX } else { 0 }), splat(if false { u32::MAX } else { 0 }));
									'l53: loop {
										'b67: {
											v635 = any(&v628);
											if v635 {
												v646 = clt_r(v629, v463);
												v647 = and_r(v628, v646);
												v648 = any(&v647);
												if v648 {
													'b85: {
														v651 = ld64n((cx.fp as u64 + 13568) as u64);
														v652 = ic3e5b9b187acda91(Cx { fp: cx.fp.wrapping_add(19968), ..cx }, v647, a0, v66, v67, v651, v459, v629);
														v654 = ceq_r(v652, splat(4294967295u32 as u32));
														v655 = and_r(v647, v654);
														v656 = bsl_r(v655, splat(8u32 as u32), v631);
														v657 = orr_r(v632, v655);
														v658 = bic_r(v647, v657);
														v659 = any(&v658);
														if v659 {
															v662 = cat_w(v652, R([vdupq_n_u32(0); 2]));
															v663 = fla(cx.fp as u64 + 16384, 8);
															v664 = if78ebcb067d3ab91(Cx { fp: cx.fp.wrapping_add(19968), ..cx }, v658, splat64(a0 as u64), v66, v662, v663);
															v666 = ceq_r(v664, splat(0u32 as u32));
															v667 = and_r(v658, v666);
															v668 = bsl_r(v667, splat(8u32 as u32), v656);
															v669 = orr_r(v657, v667);
															v670 = bic_r(v658, v669);
															v671 = any(&v670);
															if v671 {
																'b109: {
																	v681 = ceq_r(v664, splat(1u32 as u32));
																	v682 = v681;
																	v683 = and_r(v670, v682);
																	v684 = any(&v683);
																	if v684 {
																		v687 = ld64n((cx.fp as u64 + 16384) as u64);
																		v688 = i5b07400771ae4e35(Cx { fp: cx.fp.wrapping_add(19968), ..cx }, v683, splat64(a1 as u64), a4, v384, v687);
																		v690 = bsl_r(v683, ceq_r(v688, splat(4294967295u32 as u32)), v681);
																		v693 = v690;
																		break 'b109;
																	} else {
																		v693 = v681;
																		break 'b109;
																	}
																}
																v694 = v693;
																v695 = and_r(v670, v694);
																v696 = bsl_r(v695, splat(if true { u32::MAX } else { 0 }), v633);
																v698 = ceq_r(v664, splat(6u32 as u32));
																v699 = and_r(v670, v698);
																v700 = bsl_r(v699, splat(if true { u32::MAX } else { 0 }), v634);
																(v674, v675, v676, v677) = (v669, v668, v696, v700);
																break 'b85;
															} else {
																(v674, v675, v676, v677) = (v669, v668, v633, v634);
																break 'b85;
															}
														} else {
															(v674, v675, v676, v677) = (v657, v656, v633, v634);
															break 'b85;
														}
													}
													v678 = bic_r(v647, v674);
													v679 = any(&v678);
													if v679 {
														v703 = bsl_r(v678, add_r(v629, splat(1u32 as u32)), v629);
														(v628, v629, v630, v631, v632, v633, v634) = (v678, v703, v652, v675, v674, v676, v677);
														continue 'l53;
													} else {
														(v637, v638, v639, v640, v641) = (v674, v675, v676, v677, v652);
														break 'b67;
													}
												} else {
													(v637, v638, v639, v640, v641) = (v632, v631, v633, v634, v630);
													break 'b67;
												}
											} else {
												(v637, v638, v639, v640, v641) = (v632, v631, v633, v634, v630);
												break 'b67;
											}
										}
										'b88: {
											v642 = bic_r(v428, v637);
											v643 = any(&v642);
											if v643 {
												'b100: {
													v706 = v465;
													v707 = and_r(v642, v706);
													v708 = bic_r(v642, v706);
													v709 = bsl_r(v707, splat(4294967295u32 as u32), v394);
													v710 = any(&v708);
													if v710 {
														v743 = i71158c144c92c19e(Cx { fp: cx.fp.wrapping_add(19968), ..cx }, v708, splat64(a1 as u64), v461, v463);
														v744 = bsl_r(v708, v743, v709);
														v747 = v744;
														break 'b100;
													} else {
														v747 = v709;
														break 'b100;
													}
												}
												'b117: {
													v748 = any(&v707);
													if v748 {
														(v759, v760, v761, v762, v763) = (v707, splat(0u32 as u32), splat(4294967295u32 as u32), v395, v396);
														'l116: loop {
															'b133: {
																v764 = any(&v759);
																if v764 {
																	v785 = clt_r(v760, splat(6u32 as u32));
																	v788 = and_r(v785, ceq_r(v761, splat(4294967295u32 as u32)));
																	v789 = and_r(v759, v788);
																	v790 = any(&v789);
																	if v790 {
																		'b146: {
																			v795 = add_r(splat(320u32 as u32), mul_r(splat(4u32 as u32), add_r(splat(7u32 as u32), v760)));
																			v797 = add64(splat64(a1 as u64), cat_w(v795, R([vdupq_n_u32(0); 2])));
																			v798 = ld_u32((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v789, v795), 1);
																			v800 = bsl_w(v789, cat_w(v798, R([vdupq_n_u32(0); 2])), v762);
																			v801 = ne64(v800, splat64((0i64 as i64) as u64));
																			v802 = v801;
																			v803 = and_r(v789, v802);
																			v804 = any(&v803);
																			if v804 {
																				v807 = ld_u32((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v803, v795), 1);
																				v809 = bsl_w(v803, cat_w(v807, R([vdupq_n_u32(0); 2])), v763);
																				v811 = bsl_r(v803, eq64(v809, v461), v801);
																				(v814, v815) = (v811, v809);
																				break 'b146;
																			} else {
																				(v814, v815) = (v801, v763);
																				break 'b146;
																			}
																		}
																		v816 = v814;
																		v817 = and_r(v789, v816);
																		v818 = bsl_r(v817, v760, v761);
																		v819 = bic_r(v789, v637);
																		v820 = any(&v819);
																		if v820 {
																			v823 = bsl_r(v819, add_r(v760, splat(1u32 as u32)), v760);
																			(v759, v760, v761, v762, v763) = (v819, v823, v818, v800, v815);
																			continue 'l116;
																		} else {
																			(v766, v767, v768) = (v818, v800, v815);
																			break 'b133;
																		}
																	} else {
																		(v766, v767, v768) = (v761, v762, v763);
																		break 'b133;
																	}
																} else {
																	(v766, v767, v768) = (v761, v762, v763);
																	break 'b133;
																}
															}
															v769 = bic_r(v707, v637);
															v771 = ceq_r(v766, splat(4294967295u32 as u32));
															v772 = and_r(v769, v771);
															v773 = bsl_r(v772, splat(7u32 as u32), v638);
															v774 = orr_r(v637, v772);
															v775 = bic_r(v769, v774);
															v777 = orr_r(v639, v640);
															v778 = and_r(v775, v777);
															v779 = bsl_r(v778, splat(5u32 as u32), v773);
															v780 = orr_r(v774, v778);
															v781 = bic_r(v775, v780);
															v782 = bsl_r(v781, splat(5u32 as u32), v641);
															v783 = bsl_r(v781, v766, v397);
															(v752, v753, v754, v755, v756, v757) = (v779, v780, v782, v783, v767, v768);
															break 'b117;
														}
													} else {
														(v752, v753, v754, v755, v756, v757) = (v638, v637, v641, v397, v395, v396);
														break 'b117;
													}
												}
												'b136: {
													if v710 {
														v827 = eq64(v460, splat64(v75 as u64));
														v828 = and_r(v708, v827);
														v829 = bic_r(v708, v827);
														v832 = and_r(ceq_r(v434, R([vdupq_n_u32(0); 2])), v639);
														v833 = and_r(v828, v832);
														v834 = bsl_r(v833, splat(4u32 as u32), v752);
														v835 = orr_r(v753, v833);
														v836 = bic_r(v828, v835);
														v837 = and_r(v836, v435);
														v838 = bic_r(v836, v435);
														v840 = bsl_r(v838, splat(4u32 as u32), bsl_r(v837, splat(1u32 as u32), v398));
														v841 = bsl_r(v836, v840, v754);
														v843 = ceq_r(v747, splat(4294967295u32 as u32));
														v844 = and_r(v836, v843);
														v845 = bic_r(v836, v843);
														v847 = bsl_r(v845, v747, bsl_r(v844, splat(255u32 as u32), v399));
														v848 = bsl_r(v836, v847, v755);
														v849 = bsl_r(v836, splat(1u32 as u32), splat(0u32 as u32));
														v850 = any(&v829);
														if v850 {
															'b149: {
																v866 = and_r(v640, v96);
																v869 = orr_r(v639, and_r(v866, ceq_r(v99, R([vdupq_n_u32(0); 2]))));
																v870 = v869;
																v871 = bic_r(v829, v870);
																v872 = any(&v871);
																if v872 {
																	'b158: {
																		v875 = v96;
																		v876 = and_r(v871, v875);
																		v877 = any(&v876);
																		if v877 {
																			'b162: {
																				v900 = eq64(v461, v68);
																				v901 = v900;
																				v902 = bic_r(v876, v901);
																				v903 = any(&v902);
																				if v903 {
																					v909 = i29cf6583ef4db06d(Cx { fp: cx.fp.wrapping_add(19968), ..cx }, v902, a0, v461);
																					v910 = bsl_r(v902, v909, v900);
																					v913 = v910;
																					break 'b162;
																				} else {
																					v913 = v900;
																					break 'b162;
																				}
																			}
																			v914 = bsl_r(v876, v913, v96);
																			v906 = v914;
																			break 'b158;
																		} else {
																			v906 = v96;
																			break 'b158;
																		}
																	}
																	v907 = bsl_r(v871, v906, v869);
																	v880 = v907;
																	break 'b149;
																} else {
																	v880 = v869;
																	break 'b149;
																}
															}
															v883 = orr_r(v434, and_r(v880, v400));
															v884 = and_r(v829, v883);
															v885 = bic_r(v829, v883);
															v886 = bsl_r(v884, splat(1u32 as u32), v401);
															v887 = v880;
															v888 = and_r(v885, v887);
															v889 = bic_r(v885, v887);
															v891 = bsl_r(v889, splat(3u32 as u32), bsl_r(v888, splat(2u32 as u32), v402));
															v892 = bsl_r(v885, v891, v886);
															v893 = bsl_r(v829, v892, v841);
															v894 = and_r(v829, v843);
															v895 = bic_r(v829, v843);
															v897 = bsl_r(v895, v747, bsl_r(v894, splat(255u32 as u32), v403));
															v898 = bsl_r(v829, v897, v848);
															(v853, v854, v855, v856, v857, v858, v859, v860, v861, v862) = (v835, v893, v898, v849, v834, v840, v847, v892, v891, v897);
															break 'b136;
														} else {
															(v853, v854, v855, v856, v857, v858, v859, v860, v861, v862) = (v835, v841, v848, v849, v834, v840, v847, v401, v402, v403);
															break 'b136;
														}
													} else {
														(v853, v854, v855, v856, v857, v858, v859, v860, v861, v862) = (v753, v754, v755, splat(0u32 as u32), v752, v398, v399, v401, v402, v403);
														break 'b136;
													}
												}
												v863 = bic_r(v642, v853);
												v864 = any(&v863);
												if v864 {
													'b161: {
														v916 = ceq_r(v854, splat(1u32 as u32));
														v919 = orr_r(v916, ceq_r(v854, splat(2u32 as u32)));
														v920 = and_r(v863, v919);
														v921 = any(&v920);
														if v921 {
															'b163: {
																v925 = ceq_r(v747, splat(4294967295u32 as u32));
																v926 = and_r(v920, v925);
																v927 = bic_r(v920, v925);
																v928 = bsl_r(v926, splat(4294967295u32 as u32), v404);
																v929 = any(&v927);
																if v929 {
																	v997 = ceq_r(v747, splat(2u32 as u32));
																	v998 = and_r(v927, v997);
																	v999 = bic_r(v927, v997);
																	v1000 = bsl_r(v998, splat(3u32 as u32), v405);
																	v1002 = ceq_r(v747, splat(3u32 as u32));
																	v1003 = and_r(v999, v1002);
																	v1004 = bic_r(v999, v1002);
																	v1005 = bsl_r(v1003, splat(2u32 as u32), v406);
																	v1007 = ceq_r(v747, splat(6u32 as u32));
																	v1008 = and_r(v1004, v1007);
																	v1009 = bic_r(v1004, v1007);
																	v1011 = bsl_r(v1009, splat(1u32 as u32), bsl_r(v1008, splat(4294967295u32 as u32), v407));
																	v1012 = bsl_r(v1004, v1011, v1005);
																	v1013 = bsl_r(v999, v1012, v1000);
																	v1014 = bsl_r(v927, v1013, v928);
																	(v1017, v1018, v1019, v1020) = (v1014, v1013, v1012, v1011);
																	break 'b163;
																} else {
																	(v1017, v1018, v1019, v1020) = (v928, v405, v406, v407);
																	break 'b163;
																}
															}
															'b171: {
																v1022 = cne_r(v1017, splat(4294967295u32 as u32));
																v1023 = and_r(v920, v1022);
																v1024 = any(&v1023);
																if v1024 {
																	'b175: {
																		v1026 = ld64n((cx.fp as u64 + 13568) as u64);
																		v1027 = ic3e5b9b187acda91(Cx { fp: cx.fp.wrapping_add(19968), ..cx }, v1023, a0, v66, v67, v1026, v459, v1017);
																		v1028 = cne_r(v1027, splat(4294967295u32 as u32));
																		v1029 = v1028;
																		v1030 = and_r(v1023, v1029);
																		v1031 = any(&v1030);
																		if v1031 {
																			v1048 = cat_w(v1027, R([vdupq_n_u32(0); 2]));
																			v1049 = fla(cx.fp as u64 + 18176, 8);
																			v1050 = if78ebcb067d3ab91(Cx { fp: cx.fp.wrapping_add(19968), ..cx }, v1030, splat64(a0 as u64), v66, v1048, v1049);
																			v1052 = bsl_r(v1030, ceq_r(v1050, splat(1u32 as u32)), v1028);
																			v1055 = v1052;
																			break 'b175;
																		} else {
																			v1055 = v1028;
																			break 'b175;
																		}
																	}
																	v1056 = v1055;
																	v1057 = and_r(v1023, v1056);
																	v1058 = any(&v1057);
																	if v1058 {
																		v1060 = fla(cx.fp as u64 + 18176, 8);
																		v1061 = ld64n((cx.fp as u64 + 18176) as u64);
																		v1062 = i5b07400771ae4e35(Cx { fp: cx.fp.wrapping_add(19968), ..cx }, v1057, splat64(a1 as u64), a4, v384, v1061);
																		v1064 = cne_r(v1062, splat(4294967295u32 as u32));
																		v1065 = and_r(v1057, v1064);
																		v1066 = any(&v1065);
																		if v1066 {
																			'b196: {
																				v1071 = add_r(a4, mul_r(splat(4u32 as u32), add_r(v1062, splat(1u32 as u32))));
																				v1074 = ld_u32((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v1065, v1071), 1);
																				v1076 = and_r(R(core::array::from_fn(|r| vshlq_u32(v1074.0[r], vdupq_n_s32(-(((8u32 as u32) % 32) as i32))))), splat(255u32 as u32));
																				v1077 = bsl_r(v1065, v1076, v408);
																				v1078 = clt_r(v1077, splat(6u32 as u32));
																				v1079 = v1078;
																				v1080 = and_r(v1065, v1079);
																				v1081 = any(&v1080);
																				if v1081 {
																					v1086 = bsl_r(v1080, and_r(R(core::array::from_fn(|r| vshlq_u32(v1074.0[r], vdupq_n_s32(-(((16u32 as u32) % 32) as i32))))), splat(255u32 as u32)), v409);
																					v1087 = bsl_r(v1080, v1076, v410);
																					v1089 = ceq_r(v1087, splat(2u32 as u32));
																					v1090 = and_r(v1080, v1089);
																					v1091 = bic_r(v1080, v1089);
																					v1092 = bsl_r(v1090, splat(3u32 as u32), v411);
																					v1094 = ceq_r(v1087, splat(3u32 as u32));
																					v1095 = and_r(v1091, v1094);
																					v1096 = bic_r(v1091, v1094);
																					v1097 = bsl_r(v1095, splat(2u32 as u32), v412);
																					v1099 = ceq_r(v1087, splat(6u32 as u32));
																					v1100 = and_r(v1096, v1099);
																					v1101 = bic_r(v1096, v1099);
																					v1103 = bsl_r(v1101, splat(1u32 as u32), bsl_r(v1100, splat(4294967295u32 as u32), v413));
																					v1104 = bsl_r(v1096, v1103, v1097);
																					v1105 = bsl_r(v1091, v1104, v1092);
																					v1106 = bsl_r(v1080, v1105, v414);
																					v1108 = bsl_r(v1080, ceq_r(v1086, v1106), v1078);
																					(v1111, v1112, v1113, v1114, v1115, v1116, v1117) = (v1108, v1086, v1087, v1105, v1104, v1103, v1106);
																					break 'b196;
																				} else {
																					(v1111, v1112, v1113, v1114, v1115, v1116, v1117) = (v1078, v409, v410, v411, v412, v413, v414);
																					break 'b196;
																				}
																			}
																			v1118 = v1111;
																			v1119 = and_r(v1065, v1118);
																			v1120 = bsl_r(v1119, v1074, splat(4294967295u32 as u32));
																			(v1034, v1035, v1036, v1037, v1038, v1039, v1040, v1041) = (v1120, v1077, v1112, v1113, v1114, v1115, v1116, v1117);
																			break 'b171;
																		} else {
																			(v1034, v1035, v1036, v1037, v1038, v1039, v1040, v1041) = (splat(4294967295u32 as u32), v408, v409, v410, v411, v412, v413, v414);
																			break 'b171;
																		}
																	} else {
																		(v1034, v1035, v1036, v1037, v1038, v1039, v1040, v1041) = (splat(4294967295u32 as u32), v408, v409, v410, v411, v412, v413, v414);
																		break 'b171;
																	}
																} else {
																	(v1034, v1035, v1036, v1037, v1038, v1039, v1040, v1041) = (splat(4294967295u32 as u32), v408, v409, v410, v411, v412, v413, v414);
																	break 'b171;
																}
															}
															'b182: {
																v1043 = cne_r(v1034, splat(4294967295u32 as u32));
																v1044 = and_r(v920, v1043);
																v1045 = bic_r(v920, v1043);
																v1046 = any(&v1044);
																if v1046 {
																	v1123 = bsl_r(v1044, and_r(v1034, splat(255u32 as u32)), splat(255u32 as u32));
																	v1126 = v1123;
																	break 'b182;
																} else {
																	v1126 = splat(255u32 as u32);
																	break 'b182;
																}
															}
															v1131 = orr_r(ceq_r(and_r(v69, ceq_r(v747, splat(6u32 as u32))), R([vdupq_n_u32(0); 2])), v434);
															v1132 = and_r(v1045, v1131);
															v1133 = bsl_r(v1132, v415, splat(4294967295u32 as u32));
															v1134 = bsl_r(v1132, v415, v1126);
															v1136 = bsl_r(v1132, add_r(v415, splat(1u32 as u32)), v415);
															(v932, v933, v934, v935, v936, v937, v938, v939, v940, v941, v942, v943, v944, v945) = (v1133, v1134, v1017, v1018, v1019, v1020, v1035, v1036, v1037, v1038, v1039, v1040, v1041, v1136);
															break 'b161;
														} else {
															(v932, v933, v934, v935, v936, v937, v938, v939, v940, v941, v942, v943, v944, v945) = (splat(4294967295u32 as u32), splat(255u32 as u32), v404, v405, v406, v407, v408, v409, v410, v411, v412, v413, v414, v415);
															break 'b161;
														}
													}
													v947 = add_r(a4, mul_r(splat(4u32 as u32), v384));
													{ let i = words2(v947); stj_u32(v863, v854, |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
													v953 = add_r(a4, mul_r(splat(4u32 as u32), add_r(v384, splat(1u32 as u32))));
													v955 = add64(splat64(a1 as u64), cat_w(v953, R([vdupq_n_u32(0); 2])));
													{ let i = words2(v953); stj_u32(v863, (lo::<2, 4>(v461)), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
													v960 = add_r(a4, mul_r(splat(4u32 as u32), add_r(v384, splat(2u32 as u32))));
													{ let i = words2(v960); stj_u32(v863, v463, |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
													v966 = add_r(a4, mul_r(splat(4u32 as u32), add_r(v384, splat(3u32 as u32))));
													v968 = add64(splat64(a1 as u64), cat_w(v966, R([vdupq_n_u32(0); 2])));
													v970 = orr_r(v855, R(core::array::from_fn(|r| vshlq_u32(v481.0[r], vdupq_n_s32((((8u32 as u32) % 32) as i32))))));
													{ let i = words2(v966); stj_u32(v863, orr_r(v970, R(core::array::from_fn(|r| vshlq_u32(v856.0[r], vdupq_n_s32((((16u32 as u32) % 32) as i32)))))), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
													v976 = add_r(a4, mul_r(splat(4u32 as u32), add_r(v384, splat(4u32 as u32))));
													v978 = add64(splat64(a1 as u64), cat_w(v976, R([vdupq_n_u32(0); 2])));
													v979 = ld64n((cx.fp as u64 + 13568) as u64);
													{ let i = words2(v976); stj_u32(v863, (lo::<2, 4>(v979)), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
													v984 = add_r(a4, mul_r(splat(4u32 as u32), add_r(v384, splat(5u32 as u32))));
													v986 = add64(splat64(a1 as u64), cat_w(v984, R([vdupq_n_u32(0); 2])));
													{ let i = words2(v984); stj_u32(v863, (lo::<2, 4>(v459)), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
													v991 = add_r(a4, mul_r(splat(4u32 as u32), add_r(v384, splat(6u32 as u32))));
													{ let i = words2(v991); stj_u32(v863, v932, |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
													(v1138, v1139, v1140, v1141) = (v863, splat(0u32 as u32), v416, splat(0u32 as u32));
													'l164: loop {
														'b174: {
															v1142 = any(&v1138);
															if v1142 {
																v1162 = clt_r(v1139, v463);
																v1163 = and_r(v1138, v1162);
																v1164 = any(&v1163);
																if v1164 {
																	'b185: {
																		v1167 = ld64n((cx.fp as u64 + 13568) as u64);
																		v1168 = ic3e5b9b187acda91(Cx { fp: cx.fp.wrapping_add(19968), ..cx }, v1163, a0, v66, v67, v1167, v459, v1139);
																		v1169 = cat_w(v1168, R([vdupq_n_u32(0); 2]));
																		v1170 = fla(cx.fp as u64 + 18176, 8);
																		v1171 = if78ebcb067d3ab91(Cx { fp: cx.fp.wrapping_add(19968), ..cx }, v1163, splat64(a0 as u64), v66, v1169, v1170);
																		v1172 = add_r(v384, splat(8u32 as u32));
																		v1174 = add_r(v1172, mul_r(splat(4u32 as u32), v1139));
																		v1176 = add_r(a4, mul_r(splat(4u32 as u32), v1174));
																		v1178 = add64(splat64(a1 as u64), cat_w(v1176, R([vdupq_n_u32(0); 2])));
																		{ let i = words2(v1176); stj_u32(v1163, splat(0u32 as u32), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																		v1181 = ceq_r(v1171, splat(1u32 as u32));
																		v1182 = and_r(v1163, v1181);
																		v1183 = any(&v1182);
																		if v1183 {
																			v1186 = ld64n((cx.fp as u64 + 18176) as u64);
																			v1187 = i5b07400771ae4e35(Cx { fp: cx.fp.wrapping_add(19968), ..cx }, v1182, splat64(a1 as u64), a4, v1174, v1186);
																			v1188 = cne_r(v1187, splat(4294967295u32 as u32));
																			v1191 = and_r(v1188, cge_r(v1187, v384));
																			v1192 = and_r(v1182, v1191);
																			v1193 = bic_r(v1182, v1191);
																			v1194 = bsl_r(v1192, splat(3u32 as u32), v1171);
																			v1197 = add_r(a4, mul_r(splat(4u32 as u32), add_r(v1187, splat(1u32 as u32))));
																			v1199 = add64(splat64(a1 as u64), cat_w(v1197, R([vdupq_n_u32(0); 2])));
																			v1200 = ld_u32(base_on(&v1192, 0u64.wrapping_add((a1 as u64))), ix_on(v1192, v1197), 1);
																			v1201 = bsl_r(v1192, v1200, splat(0u32 as u32));
																			v1202 = any(&v1193);
																			if v1202 {
																				v1246 = v1188;
																				v1247 = and_r(v1193, v1246);
																				v1248 = bic_r(v1193, v1246);
																				v1249 = bsl_r(v1247, splat(2u32 as u32), v1194);
																				v1250 = ld_u32(base_on(&v1247, 0u64.wrapping_add((a1 as u64))), ix_on(v1247, v1197), 1);
																				v1251 = bsl_r(v1247, v1250, v1201);
																				v1252 = any(&v1248);
																				if v1252 {
																					'b197: {
																						v1256 = and_r(v69, cne_r(v747, splat(4294967295u32 as u32)));
																						v1259 = and_r(v1256, ceq_r(v1139, splat(0u32 as u32)));
																						v1260 = and_r(v1248, v1259);
																						v1261 = bic_r(v1248, v1259);
																						v1262 = any(&v1260);
																						if v1262 {
																							v1265 = bsl_r(v1260, splat(65535u32 as u32), v1251);
																							v1268 = v1265;
																							break 'b197;
																						} else {
																							v1268 = v1251;
																							break 'b197;
																						}
																					}
																					v1269 = any(&v1261);
																					if v1269 {
																						v1272 = ceq_r(v747, splat(4294967295u32 as u32));
																						v1273 = and_r(v1261, v1272);
																						v1274 = bic_r(v1261, v1272);
																						v1276 = bsl_r(v1274, v747, bsl_r(v1273, splat(254u32 as u32), v1140));
																						v1278 = orr_r(v933, R(core::array::from_fn(|r| vshlq_u32(v1276.0[r], vdupq_n_s32((((8u32 as u32) % 32) as i32))))));
																						v1281 = bsl_r(v1261, orr_r(v1278, R(core::array::from_fn(|r| vshlq_u32(v1139.0[r], vdupq_n_s32((((16u32 as u32) % 32) as i32)))))), v1268);
																						(v1205, v1206, v1207) = (v1249, v1281, v1276);
																						break 'b185;
																					} else {
																						(v1205, v1206, v1207) = (v1249, v1268, v1140);
																						break 'b185;
																					}
																				} else {
																					(v1205, v1206, v1207) = (v1249, v1251, v1140);
																					break 'b185;
																				}
																			} else {
																				(v1205, v1206, v1207) = (v1194, v1201, v1140);
																				break 'b185;
																			}
																		} else {
																			(v1205, v1206, v1207) = (v1171, splat(0u32 as u32), v1140);
																			break 'b185;
																		}
																	}
																	v1208 = ceq_r(v1205, splat(2u32 as u32));
																	v1210 = orr_r(v1208, ceq_r(v1205, splat(4u32 as u32)));
																	v1213 = orr_r(v1210, ceq_r(v1205, splat(5u32 as u32)));
																	v1214 = and_r(v1163, v1213);
																	v1217 = bsl_r(v1214, orr_r(v1141, R(core::array::from_fn(|r| vshlq_u32(splat(1u32 as u32).0[r], vreinterpretq_s32_u32(vandq_u32(v1139.0[r], vdupq_n_u32(31))))))), v1141);
																	{ let i = words2(v1176); stj_u32(v1163, v1205, |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																	v1221 = add_r(a4, mul_r(splat(4u32 as u32), add_r(v1174, splat(1u32 as u32))));
																	{ let i = words2(v1221); stj_u32(v1163, v1206, |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																	v1227 = add_r(a4, mul_r(splat(4u32 as u32), add_r(v1174, splat(2u32 as u32))));
																	v1229 = add64(splat64(a1 as u64), cat_w(v1227, R([vdupq_n_u32(0); 2])));
																	v1230 = ld64n((cx.fp as u64 + 18176) as u64);
																	{ let i = words2(v1227); stj_u32(v1163, (lo::<2, 4>(v1230)), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																	v1235 = add_r(a4, mul_r(splat(4u32 as u32), add_r(v1174, splat(3u32 as u32))));
																	v1237 = add64(splat64(a1 as u64), cat_w(v1235, R([vdupq_n_u32(0); 2])));
																	v1238 = ld64n((cx.fp as u64 + 18176) as u64);
																	{ let i = words2(v1235); stj_u32(v1163, (lo::<2, 4>(shr64(v1238, (32u64 as u32) % 64))), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																	v1243 = bic_r(v1163, v853);
																	v1244 = any(&v1243);
																	if v1244 {
																		v1285 = bsl_r(v1243, add_r(v1139, splat(1u32 as u32)), v1139);
																		(v1138, v1139, v1140, v1141) = (v1243, v1285, v1207, v1217);
																		continue 'l164;
																	} else {
																		(v1144, v1145) = (v1217, v1207);
																		break 'b174;
																	}
																} else {
																	(v1144, v1145) = (v1141, v1140);
																	break 'b174;
																}
															} else {
																(v1144, v1145) = (v1141, v1140);
																break 'b174;
															}
														}
														v1148 = add_r(a4, mul_r(splat(4u32 as u32), add_r(v384, splat(7u32 as u32))));
														{ let i = words2(v1148); stj_u32(v863, v1144, |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
														v1155 = bsl_r(v863, add_r(v384, add_r(splat(8u32 as u32), mul_r(splat(4u32 as u32), v463))), v384);
														v1157 = ne64(v460, splat64(v72 as u64));
														v1158 = and_r(v863, v1157);
														v1159 = bsl_r(v1158, splat(if false { u32::MAX } else { 0 }), v400);
														(v713, v714, v715, v716, v717, v718, v719, v720, v721, v722, v723, v724, v725, v726, v727, v728, v729, v730, v731, v732, v733, v734, v735, v736, v737, v738, v739) = (v853, v1155, v854, v857, v747, v756, v757, v855, v858, v859, v1159, v860, v861, v862, v934, v935, v936, v937, v938, v939, v940, v941, v942, v943, v944, v945, v1145);
														break 'b88;
													}
												} else {
													(v713, v714, v715, v716, v717, v718, v719, v720, v721, v722, v723, v724, v725, v726, v727, v728, v729, v730, v731, v732, v733, v734, v735, v736, v737, v738, v739) = (v853, v384, v854, v857, v747, v756, v757, v855, v858, v859, v400, v860, v861, v862, v404, v405, v406, v407, v408, v409, v410, v411, v412, v413, v414, v415, v416);
													break 'b88;
												}
											} else {
												(v713, v714, v715, v716, v717, v718, v719, v720, v721, v722, v723, v724, v725, v726, v727, v728, v729, v730, v731, v732, v733, v734, v735, v736, v737, v738, v739) = (v637, v384, v641, v638, v394, v395, v396, v397, v398, v399, v400, v401, v402, v403, v404, v405, v406, v407, v408, v409, v410, v411, v412, v413, v414, v415, v416);
												break 'b88;
											}
										}
										v740 = bic_r(v428, v713);
										v741 = any(&v740);
										if v741 {
											v1289 = bsl_r(v740, add_r(v382, splat(1u32 as u32)), v382);
											(v381, v382, v383, v384, v385, v386, v387, v388, v389, v390, v391, v392, v393, v394, v395, v396, v397, v398, v399, v400, v401, v402, v403, v404, v405, v406, v407, v408, v409, v410, v411, v412, v413, v414, v415, v416) = (v740, v1289, v452, v714, v713, v448, v456, v459, v481, v480, v479, v715, v716, v717, v718, v719, v720, v721, v722, v723, v724, v725, v726, v727, v728, v729, v730, v731, v732, v733, v734, v735, v736, v737, v738, v739);
											continue 'l23;
										} else {
											(v419, v420, v421, v422) = (v713, v714, v738, v716);
											break 'b35;
										}
									}
								} else {
									(v419, v420, v421, v422) = (v385, v384, v415, v393);
									break 'b35;
								}
							} else {
								(v419, v420, v421, v422) = (v385, v384, v415, v393);
								break 'b35;
							}
						}
						v423 = bic_r(v235, v419);
						v424 = any(&v423);
						if v424 {
							'b54: {
								v1292 = and_r(v423, v131);
								v1293 = any(&v1292);
								if v1293 {
									v1297 = add_r(a4, mul_r(splat(4u32 as u32), v420));
									{ let i = words2(v1297); stj_u32(v1292, splat(8u32 as u32), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
									v1303 = add_r(a4, mul_r(splat(4u32 as u32), add_r(v420, splat(1u32 as u32))));
									{ let i = words2(v1303); stj_u32(v1292, v115, |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
									v1309 = add_r(a4, mul_r(splat(4u32 as u32), add_r(v420, splat(2u32 as u32))));
									{ let i = words2(v1309); stj_u32(v1292, splat(0u32 as u32), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
									v1315 = add_r(a4, mul_r(splat(4u32 as u32), add_r(v420, splat(3u32 as u32))));
									{ let i = words2(v1315); stj_u32(v1292, splat(255u32 as u32), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
									v1321 = add_r(a4, mul_r(splat(4u32 as u32), add_r(v420, splat(4u32 as u32))));
									{ let i = words2(v1321); stj_u32(v1292, splat(4294967295u32 as u32), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
									v1327 = add_r(a4, mul_r(splat(4u32 as u32), add_r(v420, splat(5u32 as u32))));
									{ let i = words2(v1327); stj_u32(v1292, splat(4294967295u32 as u32), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
									v1333 = add_r(a4, mul_r(splat(4u32 as u32), add_r(v420, splat(6u32 as u32))));
									{ let i = words2(v1333); stj_u32(v1292, splat(4294967295u32 as u32), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
									v1339 = add_r(a4, mul_r(splat(4u32 as u32), add_r(v420, splat(7u32 as u32))));
									{ let i = words2(v1339); stj_u32(v1292, splat(0u32 as u32), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
									{ let i = words2(v143); stj_u32(v1292, v421, |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
									v1344 = bsl_r(v1292, splat(0u32 as u32), v422);
									v1345 = orr_r(v419, v1292);
									(v1348, v1349) = (v1345, v1344);
									break 'b54;
								} else {
									(v1348, v1349) = (v419, v422);
									break 'b54;
								}
							}
							v1350 = bic_r(v423, v1348);
							v1351 = any(&v1350);
							if v1351 {
								v1354 = add_r(a4, mul_r(splat(4u32 as u32), v420));
								{ let i = words2(v1354); stj_u32(v1350, splat(6u32 as u32), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
								v1360 = add_r(a4, mul_r(splat(4u32 as u32), add_r(v420, splat(1u32 as u32))));
								{ let i = words2(v1360); stj_u32(v1350, v115, |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
								v1366 = add_r(a4, mul_r(splat(4u32 as u32), add_r(v420, splat(2u32 as u32))));
								{ let i = words2(v1366); stj_u32(v1350, v101, |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
								v1372 = add_r(a4, mul_r(splat(4u32 as u32), add_r(v420, splat(3u32 as u32))));
								{ let i = words2(v1372); stj_u32(v1350, splat(255u32 as u32), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
								v1378 = add_r(a4, mul_r(splat(4u32 as u32), add_r(v420, splat(4u32 as u32))));
								{ let i = words2(v1378); stj_u32(v1350, splat(4294967295u32 as u32), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
								v1384 = add_r(a4, mul_r(splat(4u32 as u32), add_r(v420, splat(5u32 as u32))));
								{ let i = words2(v1384); stj_u32(v1350, splat(4294967295u32 as u32), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
								v1390 = add_r(a4, mul_r(splat(4u32 as u32), add_r(v420, splat(6u32 as u32))));
								{ let i = words2(v1390); stj_u32(v1350, splat(4294967295u32 as u32), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
								(v1396, v1397, v1398, v1399, v1400) = (v1350, splat(0u32 as u32), v1349, v1348, splat(0u32 as u32));
								'l68: loop {
									'b91: {
										v1401 = any(&v1396);
										if v1401 {
											v1410 = clt_r(v1397, v101);
											v1411 = and_r(v1396, v1410);
											v1412 = any(&v1411);
											if v1412 {
												'b114: {
													v1415 = i305c0e8abccaa3b1(Cx { fp: cx.fp.wrapping_add(19968), ..cx }, v1411, a0, v66, v67, v100, v100, v1397);
													v1417 = ceq_r(v1415, splat(4294967295u32 as u32));
													v1418 = and_r(v1411, v1417);
													v1419 = bsl_r(v1418, splat(8u32 as u32), v1398);
													v1420 = orr_r(v1399, v1418);
													v1421 = bic_r(v1411, v1420);
													v1422 = any(&v1421);
													if v1422 {
														'b118: {
															v1425 = cat_w(v1415, R([vdupq_n_u32(0); 2]));
															v1426 = fla(cx.fp as u64 + 13568, 8);
															v1427 = if78ebcb067d3ab91(Cx { fp: cx.fp.wrapping_add(19968), ..cx }, v1421, splat64(a0 as u64), v66, v1425, v1426);
															v1428 = add_r(v420, splat(8u32 as u32));
															v1430 = add_r(v1428, mul_r(splat(4u32 as u32), v1397));
															v1432 = ceq_r(v1427, splat(1u32 as u32));
															v1433 = and_r(v1421, v1432);
															v1434 = bic_r(v1421, v1432);
															v1435 = any(&v1433);
															if v1435 {
																v1444 = ld64n((cx.fp as u64 + 13568) as u64);
																v1445 = i5b07400771ae4e35(Cx { fp: cx.fp.wrapping_add(19968), ..cx }, v1433, splat64(a1 as u64), a4, v420, v1444);
																v1447 = ceq_r(v1445, splat(4294967295u32 as u32));
																v1448 = and_r(v1433, v1447);
																v1449 = bsl_r(v1448, splat(6u32 as u32), v1419);
																v1450 = orr_r(v1420, v1448);
																v1451 = bic_r(v1433, v1450);
																v1452 = bsl_r(v1451, splat(2u32 as u32), v1427);
																v1455 = add_r(a4, mul_r(splat(4u32 as u32), add_r(v1445, splat(1u32 as u32))));
																v1458 = ld_u32(base_on(&v1451, 0u64.wrapping_add((a1 as u64))), ix_on(v1451, v1455), 1);
																v1459 = bsl_r(v1451, v1458, splat(0u32 as u32));
																(v1462, v1463, v1464, v1465) = (v1452, v1449, v1450, v1459);
																break 'b118;
															} else {
																(v1462, v1463, v1464, v1465) = (v1427, v1419, v1420, splat(0u32 as u32));
																break 'b118;
															}
														}
														v1467 = ceq_r(v1462, splat(6u32 as u32));
														v1468 = and_r(v1434, v1467);
														v1469 = bic_r(v1434, v1467);
														v1470 = bsl_r(v1468, splat(6u32 as u32), v1463);
														v1471 = orr_r(v1464, v1468);
														v1473 = ceq_r(v1462, splat(0u32 as u32));
														v1474 = and_r(v1469, v1473);
														v1475 = bsl_r(v1474, splat(8u32 as u32), v1470);
														v1476 = orr_r(v1471, v1474);
														v1477 = bic_r(v1421, v1476);
														v1478 = any(&v1477);
														if v1478 {
															v1482 = bsl_r(v1477, orr_r(v1400, R(core::array::from_fn(|r| vshlq_u32(splat(1u32 as u32).0[r], vreinterpretq_s32_u32(vandq_u32(v1397.0[r], vdupq_n_u32(31))))))), v1400);
															v1484 = add_r(a4, mul_r(splat(4u32 as u32), v1430));
															{ let i = words2(v1484); stj_u32(v1477, v1462, |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
															v1490 = add_r(a4, mul_r(splat(4u32 as u32), add_r(v1430, splat(1u32 as u32))));
															{ let i = words2(v1490); stj_u32(v1477, v1465, |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
															v1496 = add_r(a4, mul_r(splat(4u32 as u32), add_r(v1430, splat(2u32 as u32))));
															v1498 = add64(splat64(a1 as u64), cat_w(v1496, R([vdupq_n_u32(0); 2])));
															v1499 = ld64n((cx.fp as u64 + 13568) as u64);
															{ let i = words2(v1496); stj_u32(v1477, (lo::<2, 4>(v1499)), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
															v1504 = add_r(a4, mul_r(splat(4u32 as u32), add_r(v1430, splat(3u32 as u32))));
															v1506 = add64(splat64(a1 as u64), cat_w(v1504, R([vdupq_n_u32(0); 2])));
															v1507 = ld64n((cx.fp as u64 + 13568) as u64);
															{ let i = words2(v1504); stj_u32(v1477, (lo::<2, 4>(shr64(v1507, (32u64 as u32) % 64))), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
															(v1438, v1439, v1440) = (v1476, v1475, v1482);
															break 'b114;
														} else {
															(v1438, v1439, v1440) = (v1476, v1475, v1400);
															break 'b114;
														}
													} else {
														(v1438, v1439, v1440) = (v1420, v1419, v1400);
														break 'b114;
													}
												}
												v1441 = bic_r(v1411, v1438);
												v1442 = any(&v1441);
												if v1442 {
													v1515 = bsl_r(v1441, add_r(v1397, splat(1u32 as u32)), v1397);
													(v1396, v1397, v1398, v1399, v1400) = (v1441, v1515, v1439, v1438, v1440);
													continue 'l68;
												} else {
													(v1403, v1404, v1405) = (v1438, v1440, v1439);
													break 'b91;
												}
											} else {
												(v1403, v1404, v1405) = (v1399, v1400, v1398);
												break 'b91;
											}
										} else {
											(v1403, v1404, v1405) = (v1399, v1400, v1398);
											break 'b91;
										}
									}
									v1406 = bic_r(v1350, v1403);
									v1407 = any(&v1406);
									if v1407 {
										v1520 = add_r(a4, mul_r(splat(4u32 as u32), add_r(v420, splat(7u32 as u32))));
										{ let i = words2(v1520); stj_u32(v1406, v1404, |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
										{ let i = words2(v143); stj_u32(v1406, v421, |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
										v1525 = bsl_r(v1406, splat(0u32 as u32), v1405);
										v79 = v1525;
										break 'b4;
									} else {
										v79 = v1405;
										break 'b4;
									}
								}
							} else {
								v79 = v1349;
								break 'b4;
							}
						} else {
							v79 = v422;
							break 'b4;
						}
					}
				} else {
					v79 = v232;
					break 'b4;
				}
			}
		} else {
			v79 = splat(0u32 as u32);
			break 'b4;
		}
	}
	return v79;
}

/// `ch_reaches`, called.
pub(super) unsafe fn ide2975d62a372bd7(cx: Cx, k: R<2>, a0: u64, a1: u32, a2: u32, a3: u32, a4: u32) -> bool {
	let mut v2: R<2>;
	let mut v9: u32;
	let mut v15: bool;
	let mut v17: bool;
	let mut v19: u32;
	let mut v41: bool;
	let mut v42: bool;
	let mut v43: u32;
	let mut v44: u32;
	let mut v45: bool;
	let mut v46: u32;
	let mut v47: u32;
	let mut v48: u32;
	let mut v24: u64;
	let mut v25: u32;
	let mut v29: bool;
	let mut v49: bool;
	let mut v50: bool;
	let mut v33: u32;
	let mut v70: bool;
	let mut v71: bool;
	let mut v72: u32;
	let mut v73: u32;
	let mut v74: bool;
	let mut v75: u32;
	let mut v76: u32;
	let mut v77: u32;
	let mut v53: u32;
	let mut v54: bool;
	let mut v55: u32;
	let mut v56: u32;
	let mut v57: bool;
	let mut v58: u32;
	let mut v59: u32;
	let mut v60: u32;
	let mut v61: bool;
	let mut v63: u32;
	let mut v67: u32;
	let mut v68: bool;
	let mut v94: u32;
	let mut v96: bool;
	let mut v99: bool;
	let mut v100: bool;
	let mut v224: bool;
	let mut v83: u32;
	let mut v84: u32;
	let mut v85: bool;
	let mut v86: u32;
	let mut v87: u32;
	let mut v88: u32;
	let mut v89: bool;
	let mut v106: u64;
	let mut v107: u32;
	let mut v108: u32;
	let mut v226: u32;
	let mut v227: u32;
	let mut v228: u32;
	let mut v229: bool;
	let mut v230: u32;
	let mut v210: u32;
	let mut v116: u32;
	let mut v121: u32;
	let mut v125: u32;
	let mut v126: u32;
	let mut v232: u32;
	let mut v235: u64;
	let mut v236: u32;
	let mut v237: u32;
	let mut v247: u32;
	let mut v252: u32;
	let mut v256: u32;
	let mut v257: u32;
	let mut v264: u32;
	let mut v265: bool;
	let mut v129: u32;
	let mut v130: bool;
	let mut v131: u32;
	let mut v132: u32;
	let mut v261: bool;
	let mut v266: u32;
	let mut v267: u32;
	let mut v134: u32;
	let mut v138: u32;
	let mut v139: bool;
	let mut v273: u32;
	let mut v155: u32;
	let mut v157: bool;
	let mut v160: bool;
	let mut v161: bool;
	let mut v145: u32;
	let mut v146: u32;
	let mut v167: u32;
	let mut v172: u32;
	let mut v176: u32;
	let mut v177: u32;
	let mut v183: u32;
	let mut v184: u32;
	let mut v148: u32;
	let mut v201: u32;
	let mut v149: bool;
	let mut v193: u32;
	let mut v194: u32;
	let mut v197: bool;
	'b4: {
		v2 = k;
		v9 = 0u32;
		v15 = false;
		v17 = (0u32 < a1);
		if v17 {
			v19 = 0u32;
			'l3: loop {
				v24 = a0.wrapping_add(((1200u32.wrapping_add(16u32.wrapping_mul(v19)).wrapping_add(8u32) as u64)));
				v25 = (((v24 as u64)) as *const u32).read_unaligned();
				(((v24 as u64)) as *mut u32).write_unaligned(((v25 & ((!4u32)))));
				v29 = any(&v2);
				if v29 {
					v33 = v19.wrapping_add(1u32);
					if v29 {
						if ((v33 < a1)) {
							v19 = v33;
							continue 'l3;
						} else {
							(v41, v42, v43, v44, v45, v46, v47, v48) = (true, v15, v9, v9, v15, v9, v9, v9);
							break 'b4;
						}
					} else {
						(v41, v42, v43, v44, v45, v46, v47, v48) = (true, v15, v9, v9, v15, v9, v9, v9);
						break 'b4;
					}
				} else {
					(v41, v42, v43, v44, v45, v46, v47, v48) = (true, v15, v9, v9, v15, v9, v9, v9);
					break 'b4;
				}
			}
		} else {
			(v41, v42, v43, v44, v45, v46, v47, v48) = (true, v15, v9, v9, v15, v9, v9, v9);
			break 'b4;
		}
	}
	'l4: loop {
		'b13: {
			v49 = if any(&v2) { false } else { v41 };
			v50 = any(&v2);
			if v50 {
				if v17 {
					(v53, v54, v55, v56, v57, v58, v59, v60, v61) = (0u32, v42, v43, v44, v45, v46, v47, v48, v49);
					'l16: loop {
						'b24: {
							v63 = 1200u32.wrapping_add(16u32.wrapping_mul(v53));
							v67 = (((a0.wrapping_add(((v63.wrapping_add(12u32) as u64))) as u64)) as *const u32).read_unaligned();
							v68 = (v67 == 0u32);
							if v68 {
								v94 = (((a0.wrapping_add(((v63.wrapping_add(4u32) as u64))) as u64)) as *const u32).read_unaligned();
								v96 = if any(&v2) { ((v94 > 0u32)) } else { v68 };
								v99 = v96;
								break 'b24;
							} else {
								v99 = v68;
								break 'b24;
							}
						}
						'b32: {
							v100 = if any(&v2) { v99 } else { v54 };
							if ((!v100)) {
								(v83, v84, v85, v86, v87, v88, v89) = (v55, v56, v57, v58, v59, v60, v61);
								break 'b32;
							} else {
								v106 = a0.wrapping_add(((v63.wrapping_add(8u32) as u64)));
								v107 = (((v106 as u64)) as *const u32).read_unaligned();
								v108 = if any(&v2) { v107 } else { v55 };
								if ((((v108 & 4u32)) != 0u32)) {
									(v83, v84, v85, v86, v87, v88, v89) = (v108, v56, v57, v58, v59, v60, v61);
									break 'b32;
								} else {
									if v50 {
										v116 = (((a0.wrapping_add(((v63 as u64))) as u64)) as *const u32).read_unaligned();
										v121 = (((a0.wrapping_add(((a2.wrapping_add(4u32.wrapping_mul(v116)) as u64))) as u64)) as *const u32).read_unaligned();
										v125 = (((a0.wrapping_add(((v121.wrapping_add(8u32) as u64))) as u64)) as *const u32).read_unaligned();
										v126 = if any(&v2) { v125 } else { v56 };
										if v50 {
											if v17 {
												(v129, v130, v131, v132) = (0u32, v57, v58, v59);
												'l55: loop {
													'b62: {
														v134 = 1200u32.wrapping_add(16u32.wrapping_mul(v129));
														v138 = (((a0.wrapping_add(((v134.wrapping_add(12u32) as u64))) as u64)) as *const u32).read_unaligned();
														v139 = (v138 == 0u32);
														if v139 {
															v155 = (((a0.wrapping_add(((v134.wrapping_add(4u32) as u64))) as u64)) as *const u32).read_unaligned();
															v157 = if any(&v2) { ((v155 > 0u32)) } else { v139 };
															v160 = v157;
															break 'b62;
														} else {
															v160 = v139;
															break 'b62;
														}
													}
													'b67: {
														v161 = if any(&v2) { v160 } else { v130 };
														if ((!v161)) {
															(v145, v146) = (v131, v132);
															break 'b67;
														} else {
															'b74: {
																v167 = (((a0.wrapping_add(((v134 as u64))) as u64)) as *const u32).read_unaligned();
																v172 = (((a0.wrapping_add(((a2.wrapping_add(4u32.wrapping_mul(v167)) as u64))) as u64)) as *const u32).read_unaligned();
																v176 = (((a0.wrapping_add(((v172.wrapping_add(8u32) as u64))) as u64)) as *const u32).read_unaligned();
																v177 = if any(&v2) { v176 } else { v131 };
																if ((v177 != a3)) {
																	v183 = (((a0.wrapping_add(((v134.wrapping_add(8u32) as u64))) as u64)) as *const u32).read_unaligned();
																	v184 = if any(&v2) { v183 } else { v132 };
																	if ((((v184 & 4u32)) == 0u32)) {
																		(v145, v146) = (v177, v184);
																		break 'b67;
																	} else {
																		v148 = v184;
																		break 'b74;
																	}
																} else {
																	v148 = v132;
																	break 'b74;
																}
															}
															v149 = i01362cf1f4af63b7(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v2, a0, a2, v129, v126);
															if ((!v149)) {
																(v145, v146) = (v177, v148);
																break 'b67;
															} else {
																if v50 {
																	v193 = (((v106 as u64)) as *const u32).read_unaligned();
																	v194 = if any(&v2) { v193 } else { v60 };
																	(((v106 as u64)) as *mut u32).write_unaligned(((v194 | 4u32)));
																	v197 = if any(&v2) { true } else { v61 };
																	(v83, v84, v85, v86, v87, v88, v89) = (v108, v126, v161, v177, v148, v194, v197);
																	break 'b32;
																} else {
																	(v145, v146) = (v177, v148);
																	break 'b67;
																}
															}
														}
													}
													if v50 {
														v201 = if any(&v2) { v129.wrapping_add(1u32) } else { v129 };
														if v50 {
															if ((v201 < a1)) {
																(v129, v130, v131, v132) = (v201, v161, v145, v146);
																continue 'l55;
															} else {
																(v83, v84, v85, v86, v87, v88, v89) = (v108, v126, v161, v145, v146, v60, v61);
																break 'b32;
															}
														} else {
															(v83, v84, v85, v86, v87, v88, v89) = (v108, v126, v161, v145, v146, v60, v61);
															break 'b32;
														}
													} else {
														(v83, v84, v85, v86, v87, v88, v89) = (v108, v126, v161, v145, v146, v60, v61);
														break 'b32;
													}
												}
											} else {
												(v83, v84, v85, v86, v87, v88, v89) = (v108, v126, v57, v58, v59, v60, v61);
												break 'b32;
											}
										} else {
											(v83, v84, v85, v86, v87, v88, v89) = (v108, v126, v57, v58, v59, v60, v61);
											break 'b32;
										}
									} else {
										(v83, v84, v85, v86, v87, v88, v89) = (v108, v56, v57, v58, v59, v60, v61);
										break 'b32;
									}
								}
							}
						}
						if v50 {
							v210 = if any(&v2) { v53.wrapping_add(1u32) } else { v53 };
							if v50 {
								if ((v210 < a1)) {
									(v53, v54, v55, v56, v57, v58, v59, v60, v61) = (v210, v100, v83, v84, v85, v86, v87, v88, v89);
									continue 'l16;
								} else {
									(v70, v71, v72, v73, v74, v75, v76, v77) = (v89, v100, v83, v84, v85, v86, v87, v88);
									break 'b13;
								}
							} else {
								(v70, v71, v72, v73, v74, v75, v76, v77) = (v89, v100, v83, v84, v85, v86, v87, v88);
								break 'b13;
							}
						} else {
							(v70, v71, v72, v73, v74, v75, v76, v77) = (v89, v100, v83, v84, v85, v86, v87, v88);
							break 'b13;
						}
					}
				} else {
					(v70, v71, v72, v73, v74, v75, v76, v77) = (v49, v42, v43, v44, v45, v46, v47, v48);
					break 'b13;
				}
			} else {
				(v70, v71, v72, v73, v74, v75, v76, v77) = (v49, v42, v43, v44, v45, v46, v47, v48);
				break 'b13;
			}
		}
		'b23: {
			if v50 {
				if v70 {
					(v41, v42, v43, v44, v45, v46, v47, v48) = (v70, v71, v72, v73, v74, v75, v76, v77);
					continue 'l4;
				} else {
					break 'b23;
				}
			} else {
				break 'b23;
			}
		}
		'b31: {
			if v50 {
				if v50 {
					if v17 {
						(v226, v227, v228, v229, v230) = (0u32, v9, v9, false, v9);
						'l41: loop {
							'b54: {
								v232 = 1200u32.wrapping_add(16u32.wrapping_mul(v226));
								v235 = a0.wrapping_add(((v232.wrapping_add(8u32) as u64)));
								v236 = (((v235 as u64)) as *const u32).read_unaligned();
								v237 = if any(&v2) { v236 } else { v227 };
								if ((((v237 & 4u32)) != 0u32)) {
									v247 = (((a0.wrapping_add(((v232 as u64))) as u64)) as *const u32).read_unaligned();
									v252 = (((a0.wrapping_add(((a2.wrapping_add(4u32.wrapping_mul(v247)) as u64))) as u64)) as *const u32).read_unaligned();
									v256 = (((a0.wrapping_add(((v252.wrapping_add(8u32) as u64))) as u64)) as *const u32).read_unaligned();
									v257 = if any(&v2) { v256 } else { v228 };
									if ((v257 == a4)) {
										v261 = if any(&v2) { true } else { v229 };
										(v264, v265) = (v257, v261);
										break 'b54;
									} else {
										(v264, v265) = (v257, v229);
										break 'b54;
									}
								} else {
									(v264, v265) = (v228, v229);
									break 'b54;
								}
							}
							v266 = (((v235 as u64)) as *const u32).read_unaligned();
							v267 = if any(&v2) { v266 } else { v230 };
							(((v235 as u64)) as *mut u32).write_unaligned(((v267 & ((!4u32)))));
							if v50 {
								v273 = if any(&v2) { v226.wrapping_add(1u32) } else { v226 };
								if v50 {
									if ((v273 < a1)) {
										(v226, v227, v228, v229, v230) = (v273, v237, v264, v265, v267);
										continue 'l41;
									} else {
										v224 = v265;
										break 'b31;
									}
								} else {
									v224 = v265;
									break 'b31;
								}
							} else {
								v224 = v265;
								break 'b31;
							}
						}
					} else {
						v224 = false;
						break 'b31;
					}
				} else {
					v224 = false;
					break 'b31;
				}
			} else {
				v224 = v15;
				break 'b31;
			}
		}
		return v224;
	}
}

/// `enc_row`, called.
pub(super) unsafe fn ide70ebd4d6529e8a(cx: Cx, k: R<2>, a0: u64, a1: u32, a2: R<2>) -> R<2> {
	let mut v0: R<2>;
	let mut v10: u64;
	let mut v12: u32;
	let mut v14: u32;
	let mut v16: u32;
	let mut v21: R<2>;
	let mut v24: R<2>;
	v0 = k;
	v10 = (((a0.wrapping_add(248u64) as u64)) as *const u64).read_unaligned();
	v12 = (((a0.wrapping_add(352u64) as u64)) as *const u32).read_unaligned();
	v14 = (((a0.wrapping_add(332u64) as u64)) as *const u32).read_unaligned();
	v16 = (((a0.wrapping_add(312u64) as u64)) as *const u32).read_unaligned();
	v21 = add_r(splat(v12 as u32), mul_r(splat(4u32 as u32), add_r(splat(v14.wrapping_add(a1).wrapping_mul(v16) as u32), a2)));
	v24 = ld_u32((0u64.wrapping_add((v10 as u64))) as *const u8, ix_on(v0, v21), 1);
	return bsl_r(v0, { let w0 = words2(v24); let w1 = words2(splat(v16 as u32)); regs2(core::array::from_fn(|j| ((((w0[j] as u32)).checked_rem(((w1[j] as u32))).unwrap_or(0)) as u32))) }, R([vdupq_n_u32(0); 2]));
}

/// `k0_pass_docs_items`'s chunk of every lane.
pub(super) unsafe fn ide8427446450e493(cx: Cx) {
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
	i2769eb2447de6e05(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64);
	return;
}

/// `delta_tab`, called.
pub(super) unsafe fn ideb17078baaa5355(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64) {
	let mut v0: R<2>;
	let mut v24: u64;
	let mut v26: u64;
	let mut v27: u64;
	let mut v29: u64;
	let mut v32: u64;
	v0 = k;
	v24 = (cx.fp as u64 + 5632);
	(((v24 as u64)) as *mut u64).write_unaligned(a0);
	v26 = v24.wrapping_add(8u64);
	v27 = (cx.fp as u64 + 11264);
	i5afbc820de3b980c(Cx { fp: cx.fp.wrapping_add(22528), ..cx }, v0, a1, a2, a3, a4, a5, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21);
	v29 = (cx.fp as u64 + 33280);
	{ let f = [(v29 as u64); 8]; core::ptr::copy(f[first(&v0)] as *const u8, (v27 as u64) as *mut u8, 168); }
	{ let f = [(v27 as u64); 8]; core::ptr::copy(f[first(&v0)] as *const u8, (v26 as u64) as *mut u8, 168); }
	v32 = (cx.fp as u64 + 16896);
	{ let f = [(v24 as u64); 8]; core::ptr::copy(f[first(&v0)] as *const u8, (v32 as u64) as *mut u8, 176); }
	return ;
}

/// `clif_bloom_mask`, called.
#[inline]
pub(super) unsafe fn idee32e6508f82a50(cx: Cx, k: R<2>, a0: u64, a1: u32, a2: R<4>) -> R<4> {
	let mut v14: R<4>;
	let mut v21: R<4>;
	let mut v28: R<4>;
	let mut v35: R<4>;
	v14 = orr_r(splat64(0u64 as u64), shlv64(splat64(1u64 as u64), and_r(lo::<2, 4>(cat_w(and_r(and_r((lo::<2, 4>(shr64(a2, (0u64 as u32) % 64))), splat(63u32 as u32)), splat(63u32 as u32)), R([vdupq_n_u32(0); 2]))), splat(63))));
	v21 = orr_r(v14, shlv64(splat64(1u64 as u64), and_r(lo::<2, 4>(cat_w(and_r(and_r((lo::<2, 4>(shr64(a2, (6u64 as u32) % 64))), splat(63u32 as u32)), splat(63u32 as u32)), R([vdupq_n_u32(0); 2]))), splat(63))));
	v28 = orr_r(v21, shlv64(splat64(1u64 as u64), and_r(lo::<2, 4>(cat_w(and_r(and_r((lo::<2, 4>(shr64(a2, (12u64 as u32) % 64))), splat(63u32 as u32)), splat(63u32 as u32)), R([vdupq_n_u32(0); 2]))), splat(63))));
	v35 = orr_r(v28, shlv64(splat64(1u64 as u64), and_r(lo::<2, 4>(cat_w(and_r(and_r((lo::<2, 4>(shr64(a2, (18u64 as u32) % 64))), splat(63u32 as u32)), splat(63u32 as u32)), R([vdupq_n_u32(0); 2]))), splat(63))));
	return orr_r(v35, shlv64(splat64(1u64 as u64), and_r(lo::<2, 4>(cat_w(and_r(and_r((lo::<2, 4>(shr64(a2, (24u64 as u32) % 64))), splat(63u32 as u32)), splat(63u32 as u32)), R([vdupq_n_u32(0); 2]))), splat(63))));
}

/// `sk_sat_mul`, called.
pub(super) unsafe fn idf1897bb6670d604(cx: Cx, k: R<2>, a0: R<4>, a1: R<4>) -> R<4> {
	let mut v2: R<2>;
	let mut v7: R<4>;
	let mut v8: R<4>;
	let mut v9: R<4>;
	let mut v10: R<4>;
	let mut v11: R<2>;
	let mut v14: R<2>;
	let mut v15: R<2>;
	let mut v16: R<2>;
	let mut v17: R<4>;
	let mut v19: R<4>;
	let mut v21: R<2>;
	let mut v22: R<2>;
	let mut v23: R<2>;
	let mut v24: R<2>;
	let mut v25: R<4>;
	let mut v27: R<4>;
	let mut v29: R<2>;
	let mut v30: R<2>;
	v2 = k;
	v7 = shr64(a0, (32u64 as u32) % 64);
	v8 = and_r(a0, splat64(4294967295u64 as u64));
	v9 = shr64(a1, (32u64 as u32) % 64);
	v10 = and_r(a1, splat64(4294967295u64 as u64));
	v11 = ne64(v7, splat64(0u64 as u64));
	v14 = and_r(v11, ne64(v9, splat64(0u64 as u64)));
	v15 = and_r(v2, v14);
	v16 = bic_r(v2, v15);
	v17 = mul64(v7, v10);
	v19 = add64(v17, mul64(v8, v9));
	v21 = lt64(splat64(4294967295u64 as u64), v19);
	v22 = and_r(v16, v21);
	v23 = orr_r(v15, v22);
	v24 = bic_r(v16, v23);
	v25 = mul64(v8, v10);
	v27 = add64(v25, shl64(v19, (32u64 as u32) % 64));
	v29 = lt64(v27, v25);
	v30 = bic_r(v24, v29);
	return bsl_w(v24, bsl_w(v30, v27, splat64(18446744073709551615u64 as u64)), splat64(18446744073709551615u64 as u64));
}

/// `wave_gate_lowest`'s chunk of every lane.
pub(super) unsafe fn idf63bd27b51f68fc(cx: Cx) {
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
	i7a6cf9569d4c0ef8(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64, v65);
	return;
}

/// `po_kind`, called.
pub(super) unsafe fn idf6e078af2a6f667(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u32) -> R<4> {
	let mut v0: R<2>;
	let mut v9: u32;
	let mut v11: i64;
	let mut v13: i64;
	let mut v14: R<2>;
	let mut v15: R<4>;
	v0 = k;
	v9 = (((a0.wrapping_add(180u64) as u64)) as *const u32).read_unaligned();
	v11 = (((a1.wrapping_add(24u64) as u64)) as *const i64).read_unaligned();
	v13 = (((a1.wrapping_add(32u64) as u64)) as *const i64).read_unaligned();
	v14 = i11d51a5dd2bf7ec8(Cx { fp: cx.fp.wrapping_add(9728), ..cx }, v0, a0, v11, v13, a2);
	v15 = ifbc99a1acede6ae8(Cx { fp: cx.fp.wrapping_add(9728), ..cx }, v0, a0, v9, v14, 4u32);
	return v15;
}

