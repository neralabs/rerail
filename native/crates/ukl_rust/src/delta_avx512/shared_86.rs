//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use rerail_ukl_lanes::x86::avx512::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::x86::avx512_w16::*;
use super::shared::*;

/// `ch_lower`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ib379faf824051896(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: R<1>, a3: R<1>, a4: R<1>, a5: u64, a6: R<1>, a7: bool) -> R<1> {
	let mut v24: R<1>;
	let mut v35: u32;
	let mut v37: i64;
	let mut v56: u32;
	let mut v58: u32;
	let mut v59: R<1>;
	let mut v61: R<1>;
	let mut v62: R<1>;
	let mut v63: R<1>;
	let mut v64: bool;
	let mut v66: R<2>;
	let mut v67: R<2>;
	let mut v68: R<2>;
	let mut v69: R<1>;
	let mut v71: u32;
	let mut v72: i64;
	let mut v74: u32;
	let mut v75: i64;
	let mut v76: R<1>;
	let mut v81: R<1>;
	let mut v82: R<1>;
	let mut v83: R<2>;
	let mut v84: R<2>;
	let mut v85: R<1>;
	let mut v86: R<1>;
	let mut v87: R<1>;
	let mut v88: R<1>;
	let mut v89: R<1>;
	let mut v79: R<1>;
	let mut v90: bool;
	let mut v167: R<1>;
	let mut v168: R<1>;
	let mut v169: bool;
	let mut v92: R<1>;
	let mut v93: R<1>;
	let mut v94: R<1>;
	let mut v95: R<1>;
	let mut v172: R<2>;
	let mut v173: R<2>;
	let mut v174: R<2>;
	let mut v175: R<2>;
	let mut v176: R<1>;
	let mut v177: R<2>;
	let mut v179: R<1>;
	let mut v180: R<1>;
	let mut v182: R<1>;
	let mut v183: R<1>;
	let mut v186: R<1>;
	let mut v187: R<1>;
	let mut v188: R<1>;
	let mut v189: R<1>;
	let mut v191: R<1>;
	let mut v192: R<1>;
	let mut v193: bool;
	let mut v96: R<1>;
	let mut v99: R<1>;
	let mut v100: i64;
	let mut v101: R<1>;
	let mut v102: R<1>;
	let mut v104: R<2>;
	let mut v107: R<1>;
	let mut v109: R<2>;
	let mut v112: R<1>;
	let mut v114: R<2>;
	let mut v115: R<1>;
	let mut v117: R<1>;
	let mut v119: R<2>;
	let mut v120: R<1>;
	let mut v122: R<1>;
	let mut v126: R<1>;
	let mut v128: R<2>;
	let mut v129: R<1>;
	let mut v130: R<1>;
	let mut v131: R<1>;
	let mut v132: R<1>;
	let mut v136: R<1>;
	let mut v138: R<2>;
	let mut v139: R<1>;
	let mut v143: R<1>;
	let mut v145: R<2>;
	let mut v147: R<1>;
	let mut v151: R<1>;
	let mut v155: R<1>;
	let mut v159: R<1>;
	let mut v163: R<1>;
	let mut v164: bool;
	let mut v196: R<1>;
	let mut v197: R<1>;
	let mut v200: R<1>;
	let mut v204: R<1>;
	let mut v208: R<1>;
	let mut v212: R<1>;
	let mut v216: R<1>;
	let mut v220: R<1>;
	let mut v224: R<1>;
	let mut v238: R<1>;
	let mut v239: R<1>;
	let mut v240: R<1>;
	let mut v241: R<1>;
	let mut v242: R<1>;
	let mut v230: R<1>;
	let mut v231: R<1>;
	let mut v232: R<1>;
	let mut v233: R<1>;
	let mut v234: R<1>;
	let mut v243: bool;
	let mut v235: R<1>;
	let mut v236: bool;
	let mut v252: R<1>;
	let mut v253: R<1>;
	let mut v254: bool;
	let mut v245: R<1>;
	let mut v246: R<1>;
	let mut v247: R<1>;
	let mut v381: R<1>;
	let mut v382: R<1>;
	let mut v383: R<2>;
	let mut v384: R<1>;
	let mut v385: R<1>;
	let mut v386: R<2>;
	let mut v387: R<2>;
	let mut v388: R<2>;
	let mut v389: R<1>;
	let mut v390: R<1>;
	let mut v391: R<1>;
	let mut v392: R<1>;
	let mut v393: R<1>;
	let mut v394: R<1>;
	let mut v395: R<2>;
	let mut v396: R<2>;
	let mut v397: R<1>;
	let mut v398: R<1>;
	let mut v399: R<1>;
	let mut v400: R<1>;
	let mut v401: R<1>;
	let mut v402: R<1>;
	let mut v403: R<1>;
	let mut v404: R<1>;
	let mut v405: R<1>;
	let mut v406: R<1>;
	let mut v407: R<1>;
	let mut v408: R<1>;
	let mut v409: R<1>;
	let mut v410: R<1>;
	let mut v411: R<1>;
	let mut v412: R<1>;
	let mut v413: R<1>;
	let mut v414: R<1>;
	let mut v415: R<1>;
	let mut v416: R<1>;
	let mut v257: R<1>;
	let mut v259: R<1>;
	let mut v260: R<1>;
	let mut v261: R<1>;
	let mut v262: R<1>;
	let mut v263: R<1>;
	let mut v264: bool;
	let mut v248: R<1>;
	let mut v249: bool;
	let mut v417: bool;
	let mut v267: R<2>;
	let mut v268: R<2>;
	let mut v269: R<1>;
	let mut v271: R<1>;
	let mut v273: R<1>;
	let mut v275: R<2>;
	let mut v278: R<1>;
	let mut v279: R<1>;
	let mut v280: R<1>;
	let mut v281: bool;
	let mut v284: R<1>;
	let mut v285: R<1>;
	let mut v286: R<1>;
	let mut v367: R<1>;
	let mut v374: R<1>;
	let mut v375: R<1>;
	let mut v376: R<1>;
	let mut v427: R<1>;
	let mut v428: R<1>;
	let mut v429: bool;
	let mut v419: R<1>;
	let mut v420: R<1>;
	let mut v421: R<1>;
	let mut v422: R<1>;
	let mut v290: R<2>;
	let mut v291: R<1>;
	let mut v293: R<1>;
	let mut v294: R<1>;
	let mut v295: R<1>;
	let mut v296: R<1>;
	let mut v299: R<1>;
	let mut v302: R<1>;
	let mut v303: R<1>;
	let mut v304: bool;
	let mut v307: R<1>;
	let mut v308: R<1>;
	let mut v287: R<1>;
	let mut v288: bool;
	let mut v432: R<1>;
	let mut v433: R<1>;
	let mut v434: R<1>;
	let mut v435: R<1>;
	let mut v436: R<1>;
	let mut v437: R<1>;
	let mut v438: R<1>;
	let mut v439: bool;
	let mut v423: R<1>;
	let mut v424: bool;
	let mut v325: R<1>;
	let mut v310: R<1>;
	let mut v311: R<1>;
	let mut v312: R<1>;
	let mut v313: R<1>;
	let mut v314: R<1>;
	let mut v316: R<1>;
	let mut v317: R<1>;
	let mut v318: R<1>;
	let mut v319: R<1>;
	let mut v320: R<1>;
	let mut v321: bool;
	let mut v364: R<1>;
	let mut v444: R<1>;
	let mut v483: R<1>;
	let mut v484: R<1>;
	let mut v485: R<1>;
	let mut v447: R<1>;
	let mut v448: R<2>;
	let mut v1292: R<1>;
	let mut v1293: bool;
	let mut v328: R<1>;
	let mut v331: R<1>;
	let mut v332: R<1>;
	let mut v335: R<1>;
	let mut v339: R<1>;
	let mut v345: R<1>;
	let mut v347: R<2>;
	let mut v348: R<2>;
	let mut v353: R<1>;
	let mut v355: R<2>;
	let mut v356: R<2>;
	let mut v486: bool;
	let mut v452: R<2>;
	let mut v453: R<1>;
	let mut v454: R<2>;
	let mut v455: R<2>;
	let mut v456: R<2>;
	let mut v458: R<2>;
	let mut v459: R<2>;
	let mut v460: R<2>;
	let mut v461: R<2>;
	let mut v462: R<2>;
	let mut v463: R<1>;
	let mut v464: R<1>;
	let mut v465: R<1>;
	let mut v467: R<1>;
	let mut v468: R<1>;
	let mut v469: R<1>;
	let mut v470: R<1>;
	let mut v471: R<1>;
	let mut v472: R<1>;
	let mut v473: R<1>;
	let mut v475: R<1>;
	let mut v476: R<1>;
	let mut v477: R<1>;
	let mut v479: R<1>;
	let mut v480: R<1>;
	let mut v481: R<1>;
	let mut v628: R<1>;
	let mut v629: R<1>;
	let mut v630: R<1>;
	let mut v631: R<1>;
	let mut v632: R<1>;
	let mut v633: R<1>;
	let mut v634: R<1>;
	let mut v1297: R<1>;
	let mut v1303: R<1>;
	let mut v1309: R<1>;
	let mut v1315: R<1>;
	let mut v1321: R<1>;
	let mut v1327: R<1>;
	let mut v1333: R<1>;
	let mut v1339: R<1>;
	let mut v1344: R<1>;
	let mut v1345: R<1>;
	let mut v1348: R<1>;
	let mut v1349: R<1>;
	let mut v492: R<1>;
	let mut v496: R<1>;
	let mut v497: R<1>;
	let mut v498: bool;
	let mut v488: R<1>;
	let mut v635: bool;
	let mut v1350: R<1>;
	let mut v1351: bool;
	let mut v504: R<1>;
	let mut v505: R<1>;
	let mut v506: R<1>;
	let mut v507: bool;
	let mut v489: R<1>;
	let mut v490: R<1>;
	let mut v526: R<1>;
	let mut v527: R<1>;
	let mut v528: R<1>;
	let mut v646: R<1>;
	let mut v647: R<1>;
	let mut v648: bool;
	let mut v637: R<1>;
	let mut v638: R<1>;
	let mut v639: R<1>;
	let mut v640: R<1>;
	let mut v641: R<1>;
	let mut v1354: R<1>;
	let mut v1360: R<1>;
	let mut v1366: R<1>;
	let mut v1372: R<1>;
	let mut v1378: R<1>;
	let mut v1384: R<1>;
	let mut v1390: R<1>;
	let mut v1396: R<1>;
	let mut v1397: R<1>;
	let mut v1398: R<1>;
	let mut v1399: R<1>;
	let mut v1400: R<1>;
	let mut v510: R<1>;
	let mut v511: R<1>;
	let mut v512: R<1>;
	let mut v515: R<1>;
	let mut v529: bool;
	let mut v651: R<2>;
	let mut v652: R<1>;
	let mut v654: R<1>;
	let mut v655: R<1>;
	let mut v656: R<1>;
	let mut v657: R<1>;
	let mut v658: R<1>;
	let mut v659: bool;
	let mut v642: R<1>;
	let mut v643: bool;
	let mut v1401: bool;
	let mut v516: R<1>;
	let mut v517: R<1>;
	let mut v518: R<1>;
	let mut v519: R<1>;
	let mut v520: bool;
	let mut v540: R<1>;
	let mut v543: R<1>;
	let mut v544: R<1>;
	let mut v545: bool;
	let mut v531: R<1>;
	let mut v662: R<2>;
	let mut v663: R<2>;
	let mut v664: R<1>;
	let mut v666: R<1>;
	let mut v667: R<1>;
	let mut v668: R<1>;
	let mut v669: R<1>;
	let mut v670: R<1>;
	let mut v671: bool;
	let mut v674: R<1>;
	let mut v675: R<1>;
	let mut v676: R<1>;
	let mut v677: R<1>;
	let mut v706: R<1>;
	let mut v707: R<1>;
	let mut v708: R<1>;
	let mut v709: R<1>;
	let mut v710: bool;
	let mut v713: R<1>;
	let mut v714: R<1>;
	let mut v715: R<1>;
	let mut v716: R<1>;
	let mut v717: R<1>;
	let mut v718: R<2>;
	let mut v719: R<2>;
	let mut v720: R<1>;
	let mut v721: R<1>;
	let mut v722: R<1>;
	let mut v723: R<1>;
	let mut v724: R<1>;
	let mut v725: R<1>;
	let mut v726: R<1>;
	let mut v727: R<1>;
	let mut v728: R<1>;
	let mut v729: R<1>;
	let mut v730: R<1>;
	let mut v731: R<1>;
	let mut v732: R<1>;
	let mut v733: R<1>;
	let mut v734: R<1>;
	let mut v735: R<1>;
	let mut v736: R<1>;
	let mut v737: R<1>;
	let mut v738: R<1>;
	let mut v739: R<1>;
	let mut v1410: R<1>;
	let mut v1411: R<1>;
	let mut v1412: bool;
	let mut v1403: R<1>;
	let mut v1404: R<1>;
	let mut v1405: R<1>;
	let mut v523: R<1>;
	let mut v552: R<1>;
	let mut v553: R<1>;
	let mut v554: R<1>;
	let mut v555: R<1>;
	let mut v556: bool;
	let mut v533: R<1>;
	let mut v536: R<1>;
	let mut v537: R<1>;
	let mut v538: bool;
	let mut v681: R<1>;
	let mut v682: R<1>;
	let mut v683: R<1>;
	let mut v684: bool;
	let mut v678: R<1>;
	let mut v679: bool;
	let mut v743: R<1>;
	let mut v744: R<1>;
	let mut v747: R<1>;
	let mut v740: R<1>;
	let mut v741: bool;
	let mut v1415: R<1>;
	let mut v1417: R<1>;
	let mut v1418: R<1>;
	let mut v1419: R<1>;
	let mut v1420: R<1>;
	let mut v1421: R<1>;
	let mut v1422: bool;
	let mut v1406: R<1>;
	let mut v1407: bool;
	let mut v560: R<1>;
	let mut v563: R<1>;
	let mut v564: R<2>;
	let mut v565: R<1>;
	let mut v568: R<1>;
	let mut v569: R<1>;
	let mut v570: bool;
	let mut v687: R<2>;
	let mut v688: R<1>;
	let mut v690: R<1>;
	let mut v693: R<1>;
	let mut v703: R<1>;
	let mut v748: bool;
	let mut v1289: R<1>;
	let mut v1425: R<2>;
	let mut v1426: R<2>;
	let mut v1427: R<1>;
	let mut v1428: R<1>;
	let mut v1430: R<1>;
	let mut v1432: R<1>;
	let mut v1433: R<1>;
	let mut v1434: R<1>;
	let mut v1435: bool;
	let mut v1438: R<1>;
	let mut v1439: R<1>;
	let mut v1440: R<1>;
	let mut v1520: R<1>;
	let mut v1525: R<1>;
	let mut v573: R<1>;
	let mut v576: R<1>;
	let mut v577: R<1>;
	let mut v578: R<1>;
	let mut v579: R<2>;
	let mut v694: R<1>;
	let mut v695: R<1>;
	let mut v696: R<1>;
	let mut v698: R<1>;
	let mut v699: R<1>;
	let mut v700: R<1>;
	let mut v759: R<1>;
	let mut v760: R<1>;
	let mut v761: R<1>;
	let mut v762: R<2>;
	let mut v763: R<2>;
	let mut v752: R<1>;
	let mut v753: R<1>;
	let mut v754: R<1>;
	let mut v755: R<1>;
	let mut v756: R<2>;
	let mut v757: R<2>;
	let mut v1444: R<2>;
	let mut v1445: R<1>;
	let mut v1447: R<1>;
	let mut v1448: R<1>;
	let mut v1449: R<1>;
	let mut v1450: R<1>;
	let mut v1451: R<1>;
	let mut v1452: R<1>;
	let mut v1455: R<1>;
	let mut v1458: R<1>;
	let mut v1459: R<1>;
	let mut v1462: R<1>;
	let mut v1463: R<1>;
	let mut v1464: R<1>;
	let mut v1465: R<1>;
	let mut v1441: R<1>;
	let mut v1442: bool;
	let mut v580: bool;
	let mut v764: bool;
	let mut v1467: R<1>;
	let mut v1468: R<1>;
	let mut v1469: R<1>;
	let mut v1470: R<1>;
	let mut v1471: R<1>;
	let mut v1473: R<1>;
	let mut v1474: R<1>;
	let mut v1475: R<1>;
	let mut v1476: R<1>;
	let mut v1477: R<1>;
	let mut v1478: bool;
	let mut v1515: R<1>;
	let mut v582: R<1>;
	let mut v585: R<1>;
	let mut v586: R<1>;
	let mut v587: bool;
	let mut v785: R<1>;
	let mut v788: R<1>;
	let mut v789: R<1>;
	let mut v790: bool;
	let mut v766: R<1>;
	let mut v767: R<2>;
	let mut v768: R<2>;
	let mut v827: R<1>;
	let mut v828: R<1>;
	let mut v829: R<1>;
	let mut v832: R<1>;
	let mut v833: R<1>;
	let mut v834: R<1>;
	let mut v835: R<1>;
	let mut v836: R<1>;
	let mut v837: R<1>;
	let mut v838: R<1>;
	let mut v840: R<1>;
	let mut v841: R<1>;
	let mut v843: R<1>;
	let mut v844: R<1>;
	let mut v845: R<1>;
	let mut v847: R<1>;
	let mut v848: R<1>;
	let mut v849: R<1>;
	let mut v850: bool;
	let mut v853: R<1>;
	let mut v854: R<1>;
	let mut v855: R<1>;
	let mut v856: R<1>;
	let mut v857: R<1>;
	let mut v858: R<1>;
	let mut v859: R<1>;
	let mut v860: R<1>;
	let mut v861: R<1>;
	let mut v862: R<1>;
	let mut v1482: R<1>;
	let mut v1484: R<1>;
	let mut v1490: R<1>;
	let mut v1496: R<1>;
	let mut v1498: R<2>;
	let mut v1499: R<2>;
	let mut v1504: R<1>;
	let mut v1506: R<2>;
	let mut v1507: R<2>;
	let mut v590: R<1>;
	let mut v593: R<1>;
	let mut v594: R<1>;
	let mut v595: R<1>;
	let mut v596: R<1>;
	let mut v597: R<1>;
	let mut v598: R<1>;
	let mut v599: bool;
	let mut v795: R<1>;
	let mut v797: R<2>;
	let mut v798: R<1>;
	let mut v800: R<2>;
	let mut v801: R<1>;
	let mut v802: R<1>;
	let mut v803: R<1>;
	let mut v804: bool;
	let mut v769: R<1>;
	let mut v771: R<1>;
	let mut v772: R<1>;
	let mut v773: R<1>;
	let mut v774: R<1>;
	let mut v775: R<1>;
	let mut v777: R<1>;
	let mut v778: R<1>;
	let mut v779: R<1>;
	let mut v780: R<1>;
	let mut v781: R<1>;
	let mut v782: R<1>;
	let mut v783: R<1>;
	let mut v866: R<1>;
	let mut v869: R<1>;
	let mut v870: R<1>;
	let mut v871: R<1>;
	let mut v872: bool;
	let mut v863: R<1>;
	let mut v864: bool;
	let mut v602: R<1>;
	let mut v603: R<2>;
	let mut v604: R<2>;
	let mut v607: R<2>;
	let mut v807: R<1>;
	let mut v809: R<2>;
	let mut v811: R<1>;
	let mut v814: R<1>;
	let mut v815: R<2>;
	let mut v875: R<1>;
	let mut v876: R<1>;
	let mut v877: bool;
	let mut v880: R<1>;
	let mut v916: R<1>;
	let mut v919: R<1>;
	let mut v920: R<1>;
	let mut v921: bool;
	let mut v608: R<2>;
	let mut v613: R<1>;
	let mut v615: R<1>;
	let mut v618: R<1>;
	let mut v619: R<1>;
	let mut v620: R<1>;
	let mut v621: R<1>;
	let mut v622: bool;
	let mut v816: R<1>;
	let mut v817: R<1>;
	let mut v818: R<1>;
	let mut v819: R<1>;
	let mut v820: bool;
	let mut v900: R<1>;
	let mut v901: R<1>;
	let mut v902: R<1>;
	let mut v903: bool;
	let mut v906: R<1>;
	let mut v883: R<1>;
	let mut v884: R<1>;
	let mut v885: R<1>;
	let mut v886: R<1>;
	let mut v887: R<1>;
	let mut v888: R<1>;
	let mut v889: R<1>;
	let mut v891: R<1>;
	let mut v892: R<1>;
	let mut v893: R<1>;
	let mut v894: R<1>;
	let mut v895: R<1>;
	let mut v897: R<1>;
	let mut v898: R<1>;
	let mut v925: R<1>;
	let mut v926: R<1>;
	let mut v927: R<1>;
	let mut v928: R<1>;
	let mut v929: bool;
	let mut v932: R<1>;
	let mut v933: R<1>;
	let mut v934: R<1>;
	let mut v935: R<1>;
	let mut v936: R<1>;
	let mut v937: R<1>;
	let mut v938: R<1>;
	let mut v939: R<1>;
	let mut v940: R<1>;
	let mut v941: R<1>;
	let mut v942: R<1>;
	let mut v943: R<1>;
	let mut v944: R<1>;
	let mut v945: R<1>;
	let mut v625: R<1>;
	let mut v823: R<1>;
	let mut v909: R<1>;
	let mut v910: R<1>;
	let mut v913: R<1>;
	let mut v907: R<1>;
	let mut v997: R<1>;
	let mut v998: R<1>;
	let mut v999: R<1>;
	let mut v1000: R<1>;
	let mut v1002: R<1>;
	let mut v1003: R<1>;
	let mut v1004: R<1>;
	let mut v1005: R<1>;
	let mut v1007: R<1>;
	let mut v1008: R<1>;
	let mut v1009: R<1>;
	let mut v1011: R<1>;
	let mut v1012: R<1>;
	let mut v1013: R<1>;
	let mut v1014: R<1>;
	let mut v1017: R<1>;
	let mut v1018: R<1>;
	let mut v1019: R<1>;
	let mut v1020: R<1>;
	let mut v947: R<1>;
	let mut v953: R<1>;
	let mut v955: R<2>;
	let mut v960: R<1>;
	let mut v966: R<1>;
	let mut v968: R<2>;
	let mut v970: R<1>;
	let mut v976: R<1>;
	let mut v978: R<2>;
	let mut v979: R<2>;
	let mut v984: R<1>;
	let mut v986: R<2>;
	let mut v991: R<1>;
	let mut v1138: R<1>;
	let mut v1139: R<1>;
	let mut v1140: R<1>;
	let mut v1141: R<1>;
	let mut v914: R<1>;
	let mut v1022: R<1>;
	let mut v1023: R<1>;
	let mut v1024: bool;
	let mut v1142: bool;
	let mut v1026: R<2>;
	let mut v1027: R<1>;
	let mut v1028: R<1>;
	let mut v1029: R<1>;
	let mut v1030: R<1>;
	let mut v1031: bool;
	let mut v1034: R<1>;
	let mut v1035: R<1>;
	let mut v1036: R<1>;
	let mut v1037: R<1>;
	let mut v1038: R<1>;
	let mut v1039: R<1>;
	let mut v1040: R<1>;
	let mut v1041: R<1>;
	let mut v1162: R<1>;
	let mut v1163: R<1>;
	let mut v1164: bool;
	let mut v1144: R<1>;
	let mut v1145: R<1>;
	let mut v1048: R<2>;
	let mut v1049: R<2>;
	let mut v1050: R<1>;
	let mut v1052: R<1>;
	let mut v1055: R<1>;
	let mut v1043: R<1>;
	let mut v1044: R<1>;
	let mut v1045: R<1>;
	let mut v1046: bool;
	let mut v1167: R<2>;
	let mut v1168: R<1>;
	let mut v1169: R<2>;
	let mut v1170: R<2>;
	let mut v1171: R<1>;
	let mut v1172: R<1>;
	let mut v1174: R<1>;
	let mut v1176: R<1>;
	let mut v1178: R<2>;
	let mut v1181: R<1>;
	let mut v1182: R<1>;
	let mut v1183: bool;
	let mut v1148: R<1>;
	let mut v1155: R<1>;
	let mut v1157: R<1>;
	let mut v1158: R<1>;
	let mut v1159: R<1>;
	let mut v1056: R<1>;
	let mut v1057: R<1>;
	let mut v1058: bool;
	let mut v1123: R<1>;
	let mut v1126: R<1>;
	let mut v1186: R<2>;
	let mut v1187: R<1>;
	let mut v1188: R<1>;
	let mut v1191: R<1>;
	let mut v1192: R<1>;
	let mut v1193: R<1>;
	let mut v1194: R<1>;
	let mut v1197: R<1>;
	let mut v1199: R<2>;
	let mut v1200: R<1>;
	let mut v1201: R<1>;
	let mut v1202: bool;
	let mut v1205: R<1>;
	let mut v1206: R<1>;
	let mut v1207: R<1>;
	let mut v1060: R<2>;
	let mut v1061: R<2>;
	let mut v1062: R<1>;
	let mut v1064: R<1>;
	let mut v1065: R<1>;
	let mut v1066: bool;
	let mut v1131: R<1>;
	let mut v1132: R<1>;
	let mut v1133: R<1>;
	let mut v1134: R<1>;
	let mut v1136: R<1>;
	let mut v1246: R<1>;
	let mut v1247: R<1>;
	let mut v1248: R<1>;
	let mut v1249: R<1>;
	let mut v1250: R<1>;
	let mut v1251: R<1>;
	let mut v1252: bool;
	let mut v1208: R<1>;
	let mut v1210: R<1>;
	let mut v1213: R<1>;
	let mut v1214: R<1>;
	let mut v1217: R<1>;
	let mut v1221: R<1>;
	let mut v1227: R<1>;
	let mut v1229: R<2>;
	let mut v1230: R<2>;
	let mut v1235: R<1>;
	let mut v1237: R<2>;
	let mut v1238: R<2>;
	let mut v1243: R<1>;
	let mut v1244: bool;
	let mut v1071: R<1>;
	let mut v1074: R<1>;
	let mut v1076: R<1>;
	let mut v1077: R<1>;
	let mut v1078: R<1>;
	let mut v1079: R<1>;
	let mut v1080: R<1>;
	let mut v1081: bool;
	let mut v1256: R<1>;
	let mut v1259: R<1>;
	let mut v1260: R<1>;
	let mut v1261: R<1>;
	let mut v1262: bool;
	let mut v1285: R<1>;
	let mut v1086: R<1>;
	let mut v1087: R<1>;
	let mut v1089: R<1>;
	let mut v1090: R<1>;
	let mut v1091: R<1>;
	let mut v1092: R<1>;
	let mut v1094: R<1>;
	let mut v1095: R<1>;
	let mut v1096: R<1>;
	let mut v1097: R<1>;
	let mut v1099: R<1>;
	let mut v1100: R<1>;
	let mut v1101: R<1>;
	let mut v1103: R<1>;
	let mut v1104: R<1>;
	let mut v1105: R<1>;
	let mut v1106: R<1>;
	let mut v1108: R<1>;
	let mut v1111: R<1>;
	let mut v1112: R<1>;
	let mut v1113: R<1>;
	let mut v1114: R<1>;
	let mut v1115: R<1>;
	let mut v1116: R<1>;
	let mut v1117: R<1>;
	let mut v1265: R<1>;
	let mut v1268: R<1>;
	let mut v1118: R<1>;
	let mut v1119: R<1>;
	let mut v1120: R<1>;
	let mut v1269: bool;
	let mut v1272: R<1>;
	let mut v1273: R<1>;
	let mut v1274: R<1>;
	let mut v1276: R<1>;
	let mut v1278: R<1>;
	let mut v1281: R<1>;
	'b4: {
		v24 = k;
		v35 = 0u32;
		v37 = 0i64;
		v56 = (((a0.wrapping_add(176u64) as u64)) as *const u32).read_unaligned();
		v58 = (((a0.wrapping_add(180u64) as u64)) as *const u32).read_unaligned();
		v59 = ie272f84e00135f51(Cx { fp: cx.fp.wrapping_add(19968), ..cx }, v24, a0, a2);
		v61 = ceq_r(v59, splat(4294967295u32 as u32));
		v62 = and_r(v24, v61);
		v63 = bic_r(v24, v62);
		v64 = any(&v63);
		if v64 {
			v66 = iee015daca26f746d(Cx { fp: cx.fp.wrapping_add(19968), ..cx }, v63, a0, v56, a2, 0u32);
			v67 = iee015daca26f746d(Cx { fp: cx.fp.wrapping_add(19968), ..cx }, v63, a0, v56, a2, 1u32);
			v68 = iee015daca26f746d(Cx { fp: cx.fp.wrapping_add(19968), ..cx }, v63, a0, v56, a2, 2u32);
			v69 = i72f03490de9fecd9(Cx { fp: cx.fp.wrapping_add(19968), ..cx }, v63, a0, a1, v66, v67);
			v71 = (((a1.wrapping_add(424u64) as u64)) as *const u32).read_unaligned();
			v72 = (v71 as i64);
			v74 = (((a1.wrapping_add(420u64) as u64)) as *const u32).read_unaligned();
			v75 = (v74 as i64);
			v76 = i5c51590df517f398(Cx { fp: cx.fp.wrapping_add(19968), ..cx }, v63, a0, v66, v67, true, (0i64 as i64), (0i64 as i64));
			(v81, v82, v83, v84, v85, v86, v87, v88, v89) = (v63, v76, splat64((0i64 as i64) as u64), splat64((0i64 as i64) as u64), splat(if true { u32::MAX } else { 0 }), splat(0u32 as u32), splat(4294967295u32 as u32), splat(0u32 as u32), splat(4294967295u32 as u32));
			'l3: loop {
				'b9: {
					v90 = any(&v81);
					if v90 {
						v167 = cne_r(v82, splat(4294967295u32 as u32));
						v168 = and_r(v81, v167);
						v169 = any(&v168);
						if v169 {
							v172 = iee015daca26f746d(Cx { fp: cx.fp.wrapping_add(27648), ..cx }, v168, a0, v58, v82, 2u32);
							v173 = bsl_w(v168, v172, v83);
							v174 = iee015daca26f746d(Cx { fp: cx.fp.wrapping_add(27648), ..cx }, v168, a0, v58, v82, 3u32);
							v175 = bsl_w(v168, v174, v84);
							v176 = bsl_r(v168, splat(if false { u32::MAX } else { 0 }), v85);
							v177 = iee015daca26f746d(Cx { fp: cx.fp.wrapping_add(19968), ..cx }, v168, a0, v58, v82, 4u32);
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
								v196 = i33edcf280363921d(Cx { fp: cx.fp.wrapping_add(19968), ..cx }, v192, a0, v66, v67, v176, v173, v175);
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
					v96 = ceq_r(v69, R([vdupq_n_u32(0); 1]));
					v99 = and_r(v96, ceq_r(a3, add_r(v92, splat(1u32 as u32))));
					v100 = ((-1i64 as i32) as i64);
					v101 = i66fcf4369557789d(Cx { fp: cx.fp.wrapping_add(19968), ..cx }, v63, a0, v66, v67, v100, v100);
					v102 = add_r(a4, splat(0u32 as u32));
					v104 = add64(splat64(a1 as u64), cat_w(v102, R([vdupq_n_u32(0); 1])));
					{ let i = words1(v102); stj_u32(v63, (lo::<1, 2>(v66)), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
					v107 = add_r(a4, splat(4u32 as u32));
					v109 = add64(splat64(a1 as u64), cat_w(v107, R([vdupq_n_u32(0); 1])));
					{ let i = words1(v107); stj_u32(v63, (lo::<1, 2>(v67)), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
					v112 = add_r(a4, splat(8u32 as u32));
					v114 = add64(splat64(a1 as u64), cat_w(v112, R([vdupq_n_u32(0); 1])));
					v115 = lo::<1, 2>(v68);
					{ let i = words1(v112); stj_u32(v63, v115, |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
					v117 = add_r(a4, splat(12u32 as u32));
					v119 = add64(splat64(a1 as u64), cat_w(v117, R([vdupq_n_u32(0); 1])));
					v120 = ic5c8cda093a9e928(Cx { fp: cx.fp.wrapping_add(19968), ..cx }, v63, a0, v66);
					{ let i = words1(v117); stj_u32(v63, v120, |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
					v122 = add_r(a4, splat(16u32 as u32));
					{ let i = words1(v122); stj_u32(v63, v93, |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
					v126 = add_r(a4, splat(20u32 as u32));
					v128 = add64(splat64(a1 as u64), cat_w(v126, R([vdupq_n_u32(0); 1])));
					v129 = v69;
					v130 = bic_r(v63, v129);
					v131 = v99;
					v132 = bic_r(v130, v131);
					{ let i = words1(v126); stj_u32(v63, bsl_r(v130, bsl_r(v132, splat(1u32 as u32), splat(2u32 as u32)), splat(0u32 as u32)), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
					v136 = add_r(a4, splat(24u32 as u32));
					v138 = add64(splat64(a1 as u64), cat_w(v136, R([vdupq_n_u32(0); 1])));
					v139 = bic_r(v63, v131);
					{ let i = words1(v136); stj_u32(v63, add_r(v94, bsl_r(v139, splat(0u32 as u32), splat(1u32 as u32))), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
					v143 = add_r(a4, splat(28u32 as u32));
					v145 = add64(splat64(a1 as u64), cat_w(v143, R([vdupq_n_u32(0); 1])));
					{ let i = words1(v143); stj_u32(v63, splat(0u32 as u32), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
					v147 = add_r(a4, splat(32u32 as u32));
					{ let i = words1(v147); stj_u32(v63, v101, |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
					v151 = add_r(a4, splat(36u32 as u32));
					{ let i = words1(v151); stj_u32(v63, a2, |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
					v155 = add_r(a4, splat(40u32 as u32));
					{ let i = words1(v155); stj_u32(v63, a3, |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
					v159 = add_r(a4, splat(44u32 as u32));
					{ let i = words1(v159); stj_u32(v63, splat(0u32 as u32), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
					v163 = and_r(v63, v131);
					v164 = any(&v163);
					if v164 {
						v200 = add_r(a4, splat(48u32 as u32));
						{ let i = words1(v200); stj_u32(v163, splat(7u32 as u32), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
						v204 = add_r(a4, splat(52u32 as u32));
						{ let i = words1(v204); stj_u32(v163, v115, |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
						v208 = add_r(a4, splat(56u32 as u32));
						{ let i = words1(v208); stj_u32(v163, v101, |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
						v212 = add_r(a4, splat(60u32 as u32));
						{ let i = words1(v212); stj_u32(v163, splat(511u32 as u32), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
						v216 = add_r(a4, splat(64u32 as u32));
						{ let i = words1(v216); stj_u32(v163, splat(4294967295u32 as u32), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
						v220 = add_r(a4, splat(68u32 as u32));
						{ let i = words1(v220); stj_u32(v163, splat(4294967295u32 as u32), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
						v224 = add_r(a4, splat(72u32 as u32));
						{ let i = words1(v224); stj_u32(v163, splat(0u32 as u32), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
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
											v257 = i00582523a935565f(Cx { fp: cx.fp.wrapping_add(19968), ..cx }, v253, a0, v66, v67, v100, v100, v239);
											v259 = ceq_r(v257, splat(4294967295u32 as u32));
											v260 = and_r(v253, v259);
											v261 = bsl_r(v260, splat(8u32 as u32), v240);
											v262 = orr_r(v241, v260);
											v263 = bic_r(v253, v262);
											v264 = any(&v263);
											if v264 {
												'b38: {
													v267 = cat_w(v257, R([vdupq_n_u32(0); 1]));
													v268 = fla(cx.fp as u64 + 13568, 8);
													v269 = i2eda9a97895527d7(Cx { fp: cx.fp.wrapping_add(19968), ..cx }, v263, splat64(a0 as u64), v66, v267, v268);
													v271 = add_r(splat(20u32 as u32), mul_r(splat(4u32 as u32), v239));
													v273 = add_r(a4, mul_r(splat(4u32 as u32), v271));
													v275 = add64(splat64(a1 as u64), cat_w(v273, R([vdupq_n_u32(0); 1])));
													{ let i = words1(v273); stj_u32(v263, splat(0u32 as u32), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
													v278 = ceq_r(v269, splat(1u32 as u32));
													v279 = and_r(v263, v278);
													v280 = bic_r(v263, v278);
													v281 = any(&v279);
													if v281 {
														v290 = ld64n((cx.fp as u64 + 13568) as u64);
														v291 = i23a6f9abc625dcb9(Cx { fp: cx.fp.wrapping_add(19968), ..cx }, v279, splat64(a1 as u64), a4, v271, v290);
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
													{ let i = words1(v273); stj_u32(v320, v307, |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
													v339 = add_r(a4, mul_r(splat(4u32 as u32), add_r(v271, splat(1u32 as u32))));
													{ let i = words1(v339); stj_u32(v320, v308, |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
													v345 = add_r(a4, mul_r(splat(4u32 as u32), add_r(v271, splat(2u32 as u32))));
													v347 = add64(splat64(a1 as u64), cat_w(v345, R([vdupq_n_u32(0); 1])));
													v348 = ld64n((cx.fp as u64 + 13568) as u64);
													{ let i = words1(v345); stj_u32(v320, (lo::<1, 2>(v348)), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
													v353 = add_r(a4, mul_r(splat(4u32 as u32), add_r(v271, splat(3u32 as u32))));
													v355 = add64(splat64(a1 as u64), cat_w(v353, R([vdupq_n_u32(0); 1])));
													v356 = ld64n((cx.fp as u64 + 13568) as u64);
													{ let i = words1(v353); stj_u32(v320, (lo::<1, 2>(shr64(v356, (32u64 as u32) % 64))), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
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
								{ let i = words1(v367); stj_u32(v248, v246, |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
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
																v504 = eq64(and_r(shrv64(v383, and_r(lo::<1, 2>(cat_w(v484, R([vdupq_n_u32(0); 1]))), splat(63))), splat64(1u64 as u64)), splat64(0u64 as u64));
																v505 = v504;
																v506 = and_r(v497, v505);
																v507 = any(&v506);
																if v507 {
																	v510 = id9e67ecd67e752f9(Cx { fp: cx.fp.wrapping_add(19968), ..cx }, v506, a0, v66, v67, v484);
																	v511 = i70998ff182dac4af(Cx { fp: cx.fp.wrapping_add(19968), ..cx }, v506, splat64(a0 as u64), splat64(a1 as u64), a4, v384, v66, v67, v510, v69, v99, v68);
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
																v552 = eq64(and_r(shrv64(v383, and_r(lo::<1, 2>(cat_w(v527, R([vdupq_n_u32(0); 1]))), splat(63))), splat64(1u64 as u64)), splat64(0u64 as u64));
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
													v536 = and_r(v533, ceq_r(v490, R([vdupq_n_u32(0); 1])));
													v537 = and_r(v489, v536);
													v538 = any(&v537);
													if v538 {
														v563 = id9e67ecd67e752f9(Cx { fp: cx.fp.wrapping_add(19968), ..cx }, v537, a0, v66, v67, v531);
														v564 = iee015daca26f746d(Cx { fp: cx.fp.wrapping_add(19968), ..cx }, v537, a0, v58, v563, 4u32);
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
																				v602 = id9e67ecd67e752f9(Cx { fp: cx.fp.wrapping_add(19968), ..cx }, v597, a0, v66, v67, v594);
																				v603 = iee015daca26f746d(Cx { fp: cx.fp.wrapping_add(19968), ..cx }, v597, a0, v58, v602, 4u32);
																				v604 = bsl_w(v597, v603, v579);
																				v607 = v604;
																				break 'b145;
																			} else {
																				v607 = v579;
																				break 'b145;
																			}
																		}
																		v608 = bsl_w(v598, splat64(v72 as u64), v607);
																		v613 = and_r(v595, eq64(and_r(shrv64(v383, and_r(lo::<1, 2>(cat_w(v593, R([vdupq_n_u32(0); 1]))), splat(63))), splat64(1u64 as u64)), splat64(0u64 as u64)));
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
									v452 = bsl_w(v428, orr_r(v383, shlv64(splat64(1u64 as u64), and_r(lo::<1, 2>(cat_w(v447, R([vdupq_n_u32(0); 1]))), splat(63)))), v383);
									v453 = id9e67ecd67e752f9(Cx { fp: cx.fp.wrapping_add(19968), ..cx }, v428, a0, v66, v67, v447);
									v454 = fla(cx.fp as u64 + 13568, 8);
									v455 = iee015daca26f746d(Cx { fp: cx.fp.wrapping_add(27648), ..cx }, v428, a0, v58, v453, 2u32);
									v456 = bsl_w(v428, v455, v387);
									{ let i = words1(iota(0)); stj_u64(v428, v456, |j| (((cx.fp as u64 + 13568)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
									v458 = iee015daca26f746d(Cx { fp: cx.fp.wrapping_add(27648), ..cx }, v428, a0, v58, v453, 3u32);
									v459 = bsl_w(v428, v458, v388);
									v460 = iee015daca26f746d(Cx { fp: cx.fp.wrapping_add(19968), ..cx }, v428, a0, v58, v453, 4u32);
									v461 = iee015daca26f746d(Cx { fp: cx.fp.wrapping_add(19968), ..cx }, v428, a0, v58, v453, 5u32);
									v462 = ld64n((cx.fp as u64 + 13568) as u64);
									v463 = i51ddf739ab192d69(Cx { fp: cx.fp.wrapping_add(19968), ..cx }, v428, a0, v66, v67, v462, v459);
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
														v652 = idd50385545e8a73f(Cx { fp: cx.fp.wrapping_add(19968), ..cx }, v647, a0, v66, v67, v651, v459, v629);
														v654 = ceq_r(v652, splat(4294967295u32 as u32));
														v655 = and_r(v647, v654);
														v656 = bsl_r(v655, splat(8u32 as u32), v631);
														v657 = orr_r(v632, v655);
														v658 = bic_r(v647, v657);
														v659 = any(&v658);
														if v659 {
															v662 = cat_w(v652, R([vdupq_n_u32(0); 1]));
															v663 = fla(cx.fp as u64 + 16384, 8);
															v664 = i2eda9a97895527d7(Cx { fp: cx.fp.wrapping_add(19968), ..cx }, v658, splat64(a0 as u64), v66, v662, v663);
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
																		v688 = i23a6f9abc625dcb9(Cx { fp: cx.fp.wrapping_add(19968), ..cx }, v683, splat64(a1 as u64), a4, v384, v687);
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
														v743 = i84b340e7d997daa9(Cx { fp: cx.fp.wrapping_add(19968), ..cx }, v708, splat64(a1 as u64), v461, v463);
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
																			v797 = add64(splat64(a1 as u64), cat_w(v795, R([vdupq_n_u32(0); 1])));
																			v798 = ld_u32((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v789, v795), 1);
																			v800 = bsl_w(v789, cat_w(v798, R([vdupq_n_u32(0); 1])), v762);
																			v801 = ne64(v800, splat64((0i64 as i64) as u64));
																			v802 = v801;
																			v803 = and_r(v789, v802);
																			v804 = any(&v803);
																			if v804 {
																				v807 = ld_u32((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v803, v795), 1);
																				v809 = bsl_w(v803, cat_w(v807, R([vdupq_n_u32(0); 1])), v763);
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
														v832 = and_r(ceq_r(v434, R([vdupq_n_u32(0); 1])), v639);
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
																v869 = orr_r(v639, and_r(v866, ceq_r(v99, R([vdupq_n_u32(0); 1]))));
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
																					v909 = i5f6f08a3a9da30fc(Cx { fp: cx.fp.wrapping_add(19968), ..cx }, v902, a0, v461);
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
																		v1027 = idd50385545e8a73f(Cx { fp: cx.fp.wrapping_add(19968), ..cx }, v1023, a0, v66, v67, v1026, v459, v1017);
																		v1028 = cne_r(v1027, splat(4294967295u32 as u32));
																		v1029 = v1028;
																		v1030 = and_r(v1023, v1029);
																		v1031 = any(&v1030);
																		if v1031 {
																			v1048 = cat_w(v1027, R([vdupq_n_u32(0); 1]));
																			v1049 = fla(cx.fp as u64 + 18176, 8);
																			v1050 = i2eda9a97895527d7(Cx { fp: cx.fp.wrapping_add(19968), ..cx }, v1030, splat64(a0 as u64), v66, v1048, v1049);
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
																		v1062 = i23a6f9abc625dcb9(Cx { fp: cx.fp.wrapping_add(19968), ..cx }, v1057, splat64(a1 as u64), a4, v384, v1061);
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
															v1131 = orr_r(ceq_r(and_r(v69, ceq_r(v747, splat(6u32 as u32))), R([vdupq_n_u32(0); 1])), v434);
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
													{ let i = words1(v947); stj_u32(v863, v854, |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
													v953 = add_r(a4, mul_r(splat(4u32 as u32), add_r(v384, splat(1u32 as u32))));
													v955 = add64(splat64(a1 as u64), cat_w(v953, R([vdupq_n_u32(0); 1])));
													{ let i = words1(v953); stj_u32(v863, (lo::<1, 2>(v461)), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
													v960 = add_r(a4, mul_r(splat(4u32 as u32), add_r(v384, splat(2u32 as u32))));
													{ let i = words1(v960); stj_u32(v863, v463, |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
													v966 = add_r(a4, mul_r(splat(4u32 as u32), add_r(v384, splat(3u32 as u32))));
													v968 = add64(splat64(a1 as u64), cat_w(v966, R([vdupq_n_u32(0); 1])));
													v970 = orr_r(v855, R(core::array::from_fn(|r| vshlq_u32(v481.0[r], vdupq_n_s32((((8u32 as u32) % 32) as i32))))));
													{ let i = words1(v966); stj_u32(v863, orr_r(v970, R(core::array::from_fn(|r| vshlq_u32(v856.0[r], vdupq_n_s32((((16u32 as u32) % 32) as i32)))))), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
													v976 = add_r(a4, mul_r(splat(4u32 as u32), add_r(v384, splat(4u32 as u32))));
													v978 = add64(splat64(a1 as u64), cat_w(v976, R([vdupq_n_u32(0); 1])));
													v979 = ld64n((cx.fp as u64 + 13568) as u64);
													{ let i = words1(v976); stj_u32(v863, (lo::<1, 2>(v979)), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
													v984 = add_r(a4, mul_r(splat(4u32 as u32), add_r(v384, splat(5u32 as u32))));
													v986 = add64(splat64(a1 as u64), cat_w(v984, R([vdupq_n_u32(0); 1])));
													{ let i = words1(v984); stj_u32(v863, (lo::<1, 2>(v459)), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
													v991 = add_r(a4, mul_r(splat(4u32 as u32), add_r(v384, splat(6u32 as u32))));
													{ let i = words1(v991); stj_u32(v863, v932, |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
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
																		v1168 = idd50385545e8a73f(Cx { fp: cx.fp.wrapping_add(19968), ..cx }, v1163, a0, v66, v67, v1167, v459, v1139);
																		v1169 = cat_w(v1168, R([vdupq_n_u32(0); 1]));
																		v1170 = fla(cx.fp as u64 + 18176, 8);
																		v1171 = i2eda9a97895527d7(Cx { fp: cx.fp.wrapping_add(19968), ..cx }, v1163, splat64(a0 as u64), v66, v1169, v1170);
																		v1172 = add_r(v384, splat(8u32 as u32));
																		v1174 = add_r(v1172, mul_r(splat(4u32 as u32), v1139));
																		v1176 = add_r(a4, mul_r(splat(4u32 as u32), v1174));
																		v1178 = add64(splat64(a1 as u64), cat_w(v1176, R([vdupq_n_u32(0); 1])));
																		{ let i = words1(v1176); stj_u32(v1163, splat(0u32 as u32), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																		v1181 = ceq_r(v1171, splat(1u32 as u32));
																		v1182 = and_r(v1163, v1181);
																		v1183 = any(&v1182);
																		if v1183 {
																			v1186 = ld64n((cx.fp as u64 + 18176) as u64);
																			v1187 = i23a6f9abc625dcb9(Cx { fp: cx.fp.wrapping_add(19968), ..cx }, v1182, splat64(a1 as u64), a4, v1174, v1186);
																			v1188 = cne_r(v1187, splat(4294967295u32 as u32));
																			v1191 = and_r(v1188, cge_r(v1187, v384));
																			v1192 = and_r(v1182, v1191);
																			v1193 = bic_r(v1182, v1191);
																			v1194 = bsl_r(v1192, splat(3u32 as u32), v1171);
																			v1197 = add_r(a4, mul_r(splat(4u32 as u32), add_r(v1187, splat(1u32 as u32))));
																			v1199 = add64(splat64(a1 as u64), cat_w(v1197, R([vdupq_n_u32(0); 1])));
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
																	{ let i = words1(v1176); stj_u32(v1163, v1205, |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																	v1221 = add_r(a4, mul_r(splat(4u32 as u32), add_r(v1174, splat(1u32 as u32))));
																	{ let i = words1(v1221); stj_u32(v1163, v1206, |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																	v1227 = add_r(a4, mul_r(splat(4u32 as u32), add_r(v1174, splat(2u32 as u32))));
																	v1229 = add64(splat64(a1 as u64), cat_w(v1227, R([vdupq_n_u32(0); 1])));
																	v1230 = ld64n((cx.fp as u64 + 18176) as u64);
																	{ let i = words1(v1227); stj_u32(v1163, (lo::<1, 2>(v1230)), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																	v1235 = add_r(a4, mul_r(splat(4u32 as u32), add_r(v1174, splat(3u32 as u32))));
																	v1237 = add64(splat64(a1 as u64), cat_w(v1235, R([vdupq_n_u32(0); 1])));
																	v1238 = ld64n((cx.fp as u64 + 18176) as u64);
																	{ let i = words1(v1235); stj_u32(v1163, (lo::<1, 2>(shr64(v1238, (32u64 as u32) % 64))), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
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
														{ let i = words1(v1148); stj_u32(v863, v1144, |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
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
									{ let i = words1(v1297); stj_u32(v1292, splat(8u32 as u32), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
									v1303 = add_r(a4, mul_r(splat(4u32 as u32), add_r(v420, splat(1u32 as u32))));
									{ let i = words1(v1303); stj_u32(v1292, v115, |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
									v1309 = add_r(a4, mul_r(splat(4u32 as u32), add_r(v420, splat(2u32 as u32))));
									{ let i = words1(v1309); stj_u32(v1292, splat(0u32 as u32), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
									v1315 = add_r(a4, mul_r(splat(4u32 as u32), add_r(v420, splat(3u32 as u32))));
									{ let i = words1(v1315); stj_u32(v1292, splat(255u32 as u32), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
									v1321 = add_r(a4, mul_r(splat(4u32 as u32), add_r(v420, splat(4u32 as u32))));
									{ let i = words1(v1321); stj_u32(v1292, splat(4294967295u32 as u32), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
									v1327 = add_r(a4, mul_r(splat(4u32 as u32), add_r(v420, splat(5u32 as u32))));
									{ let i = words1(v1327); stj_u32(v1292, splat(4294967295u32 as u32), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
									v1333 = add_r(a4, mul_r(splat(4u32 as u32), add_r(v420, splat(6u32 as u32))));
									{ let i = words1(v1333); stj_u32(v1292, splat(4294967295u32 as u32), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
									v1339 = add_r(a4, mul_r(splat(4u32 as u32), add_r(v420, splat(7u32 as u32))));
									{ let i = words1(v1339); stj_u32(v1292, splat(0u32 as u32), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
									{ let i = words1(v143); stj_u32(v1292, v421, |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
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
								{ let i = words1(v1354); stj_u32(v1350, splat(6u32 as u32), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
								v1360 = add_r(a4, mul_r(splat(4u32 as u32), add_r(v420, splat(1u32 as u32))));
								{ let i = words1(v1360); stj_u32(v1350, v115, |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
								v1366 = add_r(a4, mul_r(splat(4u32 as u32), add_r(v420, splat(2u32 as u32))));
								{ let i = words1(v1366); stj_u32(v1350, v101, |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
								v1372 = add_r(a4, mul_r(splat(4u32 as u32), add_r(v420, splat(3u32 as u32))));
								{ let i = words1(v1372); stj_u32(v1350, splat(255u32 as u32), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
								v1378 = add_r(a4, mul_r(splat(4u32 as u32), add_r(v420, splat(4u32 as u32))));
								{ let i = words1(v1378); stj_u32(v1350, splat(4294967295u32 as u32), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
								v1384 = add_r(a4, mul_r(splat(4u32 as u32), add_r(v420, splat(5u32 as u32))));
								{ let i = words1(v1384); stj_u32(v1350, splat(4294967295u32 as u32), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
								v1390 = add_r(a4, mul_r(splat(4u32 as u32), add_r(v420, splat(6u32 as u32))));
								{ let i = words1(v1390); stj_u32(v1350, splat(4294967295u32 as u32), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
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
													v1415 = i00582523a935565f(Cx { fp: cx.fp.wrapping_add(19968), ..cx }, v1411, a0, v66, v67, v100, v100, v1397);
													v1417 = ceq_r(v1415, splat(4294967295u32 as u32));
													v1418 = and_r(v1411, v1417);
													v1419 = bsl_r(v1418, splat(8u32 as u32), v1398);
													v1420 = orr_r(v1399, v1418);
													v1421 = bic_r(v1411, v1420);
													v1422 = any(&v1421);
													if v1422 {
														'b118: {
															v1425 = cat_w(v1415, R([vdupq_n_u32(0); 1]));
															v1426 = fla(cx.fp as u64 + 13568, 8);
															v1427 = i2eda9a97895527d7(Cx { fp: cx.fp.wrapping_add(19968), ..cx }, v1421, splat64(a0 as u64), v66, v1425, v1426);
															v1428 = add_r(v420, splat(8u32 as u32));
															v1430 = add_r(v1428, mul_r(splat(4u32 as u32), v1397));
															v1432 = ceq_r(v1427, splat(1u32 as u32));
															v1433 = and_r(v1421, v1432);
															v1434 = bic_r(v1421, v1432);
															v1435 = any(&v1433);
															if v1435 {
																v1444 = ld64n((cx.fp as u64 + 13568) as u64);
																v1445 = i23a6f9abc625dcb9(Cx { fp: cx.fp.wrapping_add(19968), ..cx }, v1433, splat64(a1 as u64), a4, v420, v1444);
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
															{ let i = words1(v1484); stj_u32(v1477, v1462, |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
															v1490 = add_r(a4, mul_r(splat(4u32 as u32), add_r(v1430, splat(1u32 as u32))));
															{ let i = words1(v1490); stj_u32(v1477, v1465, |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
															v1496 = add_r(a4, mul_r(splat(4u32 as u32), add_r(v1430, splat(2u32 as u32))));
															v1498 = add64(splat64(a1 as u64), cat_w(v1496, R([vdupq_n_u32(0); 1])));
															v1499 = ld64n((cx.fp as u64 + 13568) as u64);
															{ let i = words1(v1496); stj_u32(v1477, (lo::<1, 2>(v1499)), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
															v1504 = add_r(a4, mul_r(splat(4u32 as u32), add_r(v1430, splat(3u32 as u32))));
															v1506 = add64(splat64(a1 as u64), cat_w(v1504, R([vdupq_n_u32(0); 1])));
															v1507 = ld64n((cx.fp as u64 + 13568) as u64);
															{ let i = words1(v1504); stj_u32(v1477, (lo::<1, 2>(shr64(v1507, (32u64 as u32) % 64))), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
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
										{ let i = words1(v1520); stj_u32(v1406, v1404, |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
										{ let i = words1(v143); stj_u32(v1406, v421, |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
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

/// `phase_enc`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ib3d91ccfcffbafa0(cx: Cx, k: R<1>, a0: R<2>, a1: R<1>) {
	let mut v6: R<1>;
	let mut v10: u32;
	let mut v19: i64;
	let mut v32: u64;
	let mut v34: R<1>;
	let mut v35: R<1>;
	let mut v36: bool;
	let mut v38: R<2>;
	let mut v39: R<1>;
	let mut v40: R<1>;
	let mut v41: R<1>;
	let mut v42: R<1>;
	let mut v43: R<2>;
	let mut v45: R<2>;
	let mut v46: R<1>;
	let mut v48: R<1>;
	let mut v49: R<1>;
	let mut v50: R<1>;
	let mut v51: bool;
	let mut v55: R<2>;
	let mut v57: R<1>;
	let mut v59: R<1>;
	let mut v60: R<1>;
	let mut v61: R<1>;
	let mut v63: R<1>;
	let mut v64: R<2>;
	let mut v65: u64;
	let mut v67: R<1>;
	let mut v68: R<1>;
	let mut v69: bool;
	let mut v73: R<2>;
	let mut v77: R<2>;
	let mut v81: R<2>;
	let mut v82: R<1>;
	let mut v83: R<1>;
	let mut v84: R<2>;
	let mut v85: R<1>;
	let mut v86: R<1>;
	let mut v88: R<1>;
	let mut v89: R<1>;
	let mut v90: R<1>;
	let mut v91: R<1>;
	let mut v92: R<2>;
	let mut v93: R<2>;
	let mut v94: R<1>;
	let mut v96: R<2>;
	let mut v97: R<1>;
	let mut v99: R<2>;
	let mut v100: R<1>;
	let mut v101: R<1>;
	let mut v102: R<1>;
	let mut v103: R<1>;
	let mut v104: bool;
	let mut v107: R<2>;
	let mut v110: R<2>;
	let mut v111: R<2>;
	let mut v114: R<2>;
	let mut v117: R<2>;
	let mut v118: R<2>;
	let mut v120: R<1>;
	let mut v121: R<1>;
	let mut v122: bool;
	let mut v125: R<1>;
	let mut v126: R<1>;
	let mut v127: bool;
	let mut v179: R<1>;
	let mut v180: R<1>;
	let mut v181: R<1>;
	let mut v182: R<2>;
	let mut v183: R<2>;
	let mut v184: R<1>;
	let mut v185: R<1>;
	let mut v130: R<2>;
	let mut v131: R<2>;
	let mut v132: R<2>;
	let mut v133: R<2>;
	let mut v134: R<2>;
	let mut v136: R<2>;
	let mut v137: R<2>;
	let mut v138: R<2>;
	let mut v139: R<2>;
	let mut v140: R<1>;
	let mut v141: R<2>;
	let mut v143: R<2>;
	let mut v146: R<2>;
	let mut v147: R<2>;
	let mut v148: i64;
	let mut v150: R<2>;
	let mut v151: R<2>;
	let mut v152: R<2>;
	let mut v154: R<2>;
	let mut v155: R<2>;
	let mut v158: R<2>;
	let mut v161: R<2>;
	let mut v164: R<2>;
	let mut v167: R<2>;
	let mut v171: R<1>;
	let mut v172: bool;
	let mut v186: bool;
	let mut v176: R<1>;
	let mut v191: R<1>;
	let mut v192: R<1>;
	let mut v193: bool;
	let mut v188: R<1>;
	let mut v196: R<2>;
	let mut v197: R<2>;
	let mut v198: R<2>;
	let mut v201: R<2>;
	let mut v202: R<2>;
	let mut v208: R<1>;
	let mut v211: R<1>;
	let mut v212: R<1>;
	let mut v213: R<2>;
	let mut v214: R<2>;
	let mut v215: R<1>;
	let mut v366: R<1>;
	let mut v367: R<1>;
	let mut v368: R<1>;
	let mut v369: R<1>;
	let mut v216: bool;
	let mut v370: bool;
	let mut v226: R<1>;
	let mut v227: R<1>;
	let mut v228: bool;
	let mut v218: R<2>;
	let mut v219: R<2>;
	let mut v220: R<1>;
	let mut v373: R<1>;
	let mut v374: R<1>;
	let mut v375: bool;
	let mut v231: R<2>;
	let mut v232: R<2>;
	let mut v233: R<2>;
	let mut v234: R<2>;
	let mut v235: R<2>;
	let mut v236: R<2>;
	let mut v238: R<1>;
	let mut v239: R<1>;
	let mut v240: R<1>;
	let mut v241: R<2>;
	let mut v242: R<2>;
	let mut v243: R<2>;
	let mut v245: R<2>;
	let mut v246: R<2>;
	let mut v247: R<2>;
	let mut v249: R<1>;
	let mut v250: R<1>;
	let mut v251: R<1>;
	let mut v252: R<2>;
	let mut v253: R<2>;
	let mut v254: R<2>;
	let mut v256: R<2>;
	let mut v258: R<2>;
	let mut v259: R<1>;
	let mut v260: R<1>;
	let mut v261: R<1>;
	let mut v262: R<2>;
	let mut v263: R<2>;
	let mut v264: R<2>;
	let mut v267: R<1>;
	let mut v268: R<1>;
	let mut v269: R<1>;
	let mut v271: R<1>;
	let mut v272: R<1>;
	let mut v276: R<2>;
	let mut v277: R<2>;
	let mut v279: R<2>;
	let mut v280: R<2>;
	let mut v282: R<2>;
	let mut v283: R<2>;
	let mut v285: R<2>;
	let mut v288: R<2>;
	let mut v289: R<2>;
	let mut v290: R<2>;
	let mut v291: R<2>;
	let mut v293: R<2>;
	let mut v294: R<2>;
	let mut v295: R<2>;
	let mut v296: R<2>;
	let mut v298: R<2>;
	let mut v299: R<2>;
	let mut v300: R<2>;
	let mut v301: R<2>;
	let mut v303: R<2>;
	let mut v304: R<2>;
	let mut v305: R<2>;
	let mut v306: R<2>;
	let mut v308: R<2>;
	let mut v309: u64;
	let mut v311: R<1>;
	let mut v312: R<1>;
	let mut v313: u64;
	let mut v315: R<1>;
	let mut v316: R<1>;
	let mut v317: R<1>;
	let mut v318: bool;
	let mut v221: R<1>;
	let mut v222: R<1>;
	let mut v223: bool;
	let mut v378: R<2>;
	let mut v380: R<2>;
	let mut v381: R<1>;
	let mut v382: R<2>;
	let mut v383: R<1>;
	let mut v390: R<1>;
	let mut v391: R<2>;
	let mut v393: R<2>;
	let mut v394: R<2>;
	let mut v395: R<2>;
	let mut v396: R<2>;
	let mut v398: R<2>;
	let mut v400: R<2>;
	let mut v403: R<2>;
	let mut v404: R<2>;
	let mut v406: R<2>;
	let mut v408: R<2>;
	let mut v411: R<2>;
	let mut v412: R<2>;
	let mut v414: R<2>;
	let mut v416: R<2>;
	let mut v419: R<2>;
	let mut v420: R<2>;
	let mut v422: R<2>;
	let mut v424: R<2>;
	let mut v427: R<2>;
	let mut v428: R<2>;
	let mut v430: R<2>;
	let mut v432: R<2>;
	let mut v435: R<2>;
	let mut v436: R<2>;
	let mut v438: R<2>;
	let mut v440: R<2>;
	let mut v443: R<2>;
	let mut v444: R<2>;
	let mut v447: R<1>;
	let mut v450: R<1>;
	let mut v451: R<1>;
	let mut v452: R<1>;
	let mut v454: R<1>;
	let mut v457: R<1>;
	let mut v458: bool;
	let mut v322: R<2>;
	let mut v326: u64;
	let mut v363: R<1>;
	let mut v462: R<1>;
	let mut v330: R<2>;
	let mut v331: u64;
	let mut v333: R<1>;
	let mut v334: R<1>;
	let mut v335: R<1>;
	let mut v336: bool;
	let mut v339: R<2>;
	let mut v343: u64;
	let mut v347: R<2>;
	let mut v349: R<2>;
	let mut v351: R<2>;
	let mut v353: R<2>;
	let mut v355: R<1>;
	let mut v356: bool;
	let mut v359: R<1>;
	v6 = k;
	v10 = 0u32;
	v19 = 0i64;
	v32 = (l64(a0)[first(&v6)] as u64);
	v34 = eq64(a0, splat64(v32 as u64));
	v35 = bic_r(v6, v34);
	v36 = any(&v35);
	if v36 {
		v38 = add64(a0, splat64(336u64 as u64));
		v39 = lda_u32(v38, v6);
		v40 = bsl_r(v6, { let w0 = words1(a1); let w1 = words1(v39); regs1(core::array::from_fn(|j| ((((w0[j] as u32)).checked_div(((w1[j] as u32))).unwrap_or(0)) as u32))) }, R([vdupq_n_u32(0); 1]));
		v41 = lda_u32(v38, v6);
		v42 = bsl_r(v6, { let w0 = words1(a1); let w1 = words1(v41); regs1(core::array::from_fn(|j| ((((w0[j] as u32)).checked_rem(((w1[j] as u32))).unwrap_or(0)) as u32))) }, R([vdupq_n_u32(0); 1]));
		v43 = add64(a0, splat64(248u64 as u64));
		v45 = lda_u64(add64(a0, splat64(216u64 as u64)), v6);
		v46 = i9933775d5da19263(Cx { fp: cx.fp.wrapping_add(37376), ..cx }, v6, v43, v45, v40);
		v48 = ceq_r(v46, splat(0u32 as u32));
		v49 = and_r(v6, v48);
		v50 = bic_r(v6, v49);
		v51 = any(&v50);
		if v51 {
			'b7: {
				v55 = fla(cx.fp as u64 + 12544, 32);
				v57 = lda_u32(add64(a0, splat64(320u64 as u64)), v50);
				v59 = ceq_r(v57, splat(2u32 as u32));
				v60 = bic_r(v50, v59);
				v61 = mul_r(v42, splat(128u32 as u32));
				v63 = bsl_r(v60, splat(0u32 as u32), R(core::array::from_fn(|r| vshlq_u32(v61.0[r], vdupq_n_s32(-(((12u32 as u32) % 32) as i32))))));
				v64 = fla(cx.fp as u64 + 13568, 32);
				v65 = (l64(v43)[first(&v50)] as u64);
				v67 = eq64(v43, splat64(v65 as u64));
				v68 = bic_r(v50, v67);
				v69 = any(&v68);
				if v69 {
					i980db000d105f057(Cx { fp: cx.fp.wrapping_add(37376), ..cx }, v50, v43, v40, splat(0u32 as u32), v63);
					v73 = fla(cx.fp as u64 + 42496, 32);
					cpy(at((cx.fp as u64 + 13568), iota(0), 32), at((cx.fp as u64 + 42496), iota(0), 32), &v50, 32);
					break 'b7;
				} else {
					i2c9c1b01c7db8c9a(Cx { fp: cx.fp.wrapping_add(37376), ..cx }, v50, v65, v40, 0u32, v63);
					v77 = fla(cx.fp as u64 + 42496, 32);
					cpy(at((cx.fp as u64 + 13568), iota(0), 32), at((cx.fp as u64 + 42496), iota(0), 32), &v50, 32);
					break 'b7;
				}
			}
			'b10: {
				cpy(at((cx.fp as u64 + 12544), iota(0), 32), at((cx.fp as u64 + 13568), iota(0), 32), &v50, 32);
				v81 = fla(cx.fp as u64 + 12560, 32);
				v82 = ld_u32(((cx.fp as u64 + 12560)) as *const u8, iota(0), 32);
				v83 = sub_r(v61, v82);
				v84 = fla(cx.fp as u64 + 12564, 32);
				v85 = ld_u32(((cx.fp as u64 + 12564)) as *const u8, iota(0), 32);
				v86 = add_r(v83, splat(128u32 as u32));
				v88 = clt_r(v85, v86);
				v89 = bic_r(v50, v88);
				v90 = bsl_r(v89, v86, v85);
				v91 = ceq_r(v46, splat(6u32 as u32));
				v92 = i433a355fa650f365(Cx { fp: cx.fp.wrapping_add(37376), ..cx }, v50, a0, v55, splat(0u32 as u32));
				v93 = ibe4238ec4c652d09(Cx { fp: cx.fp.wrapping_add(37376), ..cx }, v50, a0, v55, splat(0u32 as u32), v91);
				v94 = ld_u32(((cx.fp as u64 + 12564)) as *const u8, iota(0), 32);
				v96 = i433a355fa650f365(Cx { fp: cx.fp.wrapping_add(37376), ..cx }, v50, a0, v55, sub_r(v94, splat(1u32 as u32)));
				v97 = ld_u32(((cx.fp as u64 + 12564)) as *const u8, iota(0), 32);
				v99 = ibe4238ec4c652d09(Cx { fp: cx.fp.wrapping_add(37376), ..cx }, v50, a0, v55, sub_r(v97, splat(1u32 as u32)), v91);
				v100 = cgt_r(v83, splat(0u32 as u32));
				v101 = v100;
				v102 = and_r(v50, v101);
				v103 = bic_r(v50, v101);
				v104 = any(&v102);
				if v104 {
					v107 = i433a355fa650f365(Cx { fp: cx.fp.wrapping_add(37376), ..cx }, v102, a0, v55, sub_r(v83, splat(1u32 as u32)));
					v110 = v107;
					break 'b10;
				} else {
					v110 = splat64(v19 as u64);
					break 'b10;
				}
			}
			'b13: {
				v111 = bsl_w(v103, splat64((0i64 as i64) as u64), v110);
				if v104 {
					v114 = ibe4238ec4c652d09(Cx { fp: cx.fp.wrapping_add(37376), ..cx }, v102, a0, v55, sub_r(v83, splat(1u32 as u32)), v91);
					v117 = v114;
					break 'b13;
				} else {
					v117 = splat64(v19 as u64);
					break 'b13;
				}
			}
			v118 = bsl_w(v103, splat64((0i64 as i64) as u64), v117);
			(v120, v121) = (v50, splat(0u32 as u32));
			'l14: loop {
				'b19: {
					v122 = any(&v120);
					if v122 {
						v125 = clt_r(v121, v46);
						v126 = and_r(v120, v125);
						v127 = any(&v126);
						if v127 {
							v130 = fla(cx.fp as u64 + 15360, 48);
							v131 = cat_w(v121, R([vdupq_n_u32(0); 1]));
							v132 = mul64(v131, splat64(8u64 as u64));
							v133 = add64(v130, v132);
							v134 = iaef2f9e7b7d3d837(Cx { fp: cx.fp.wrapping_add(37376), ..cx }, v126, v121, v92, v93);
							sta_u64(v133, v126, v134);
							v136 = fla(cx.fp as u64 + 16896, 48);
							v137 = add64(v136, v132);
							v138 = lda_u64(v133, v126);
							v139 = iaef2f9e7b7d3d837(Cx { fp: cx.fp.wrapping_add(37376), ..cx }, v126, v121, v96, v99);
							v140 = ld_u32(((cx.fp as u64 + 12564)) as *const u8, iota(0), 32);
							v141 = i0e4750cc3f51e36b(Cx { fp: cx.fp.wrapping_add(37376), ..cx }, v126, v138, v139, v140);
							sta_u64(v137, v126, v141);
							v143 = fla(cx.fp as u64 + 18432, 48);
							sta_u64(add64(v143, v132), v126, splat64((9223372036854775807i64 as i64) as u64));
							v146 = fla(cx.fp as u64 + 19968, 48);
							v147 = add64(v146, v132);
							v148 = (-9223372036854775807i64 as i64).wrapping_sub((1i64 as i64));
							sta_u64(v147, v126, splat64(v148 as u64));
							v150 = fla(cx.fp as u64 + 21504, 48);
							v151 = add64(v150, v132);
							v152 = iaef2f9e7b7d3d837(Cx { fp: cx.fp.wrapping_add(37376), ..cx }, v126, v121, v111, v118);
							sta_u64(v151, v126, v152);
							v154 = fla(cx.fp as u64 + 23040, 48);
							v155 = add64(v154, v132);
							sta_u64(v155, v126, splat64(((!0u64)) as u64));
							v158 = fla(cx.fp as u64 + 26112, 48);
							sta_u64(add64(v158, v132), v126, splat64((9223372036854775807i64 as i64) as u64));
							v161 = fla(cx.fp as u64 + 24576, 48);
							sta_u64(add64(v161, v132), v126, splat64(0u64 as u64));
							v164 = fla(cx.fp as u64 + 27648, 48);
							sta_u64(add64(v164, v132), v126, splat64(v148 as u64));
							v167 = fla(cx.fp as u64 + 29184, 24);
							sta_u32(add64(v167, mul64(v131, splat64(4u64 as u64))), v126, splat(0u32 as u32));
							v171 = bic_r(v126, v49);
							v172 = any(&v171);
							if v172 {
								v176 = bsl_r(v171, add_r(v121, splat(1u32 as u32)), v121);
								(v120, v121) = (v171, v176);
								continue 'l14;
							} else {
								(v179, v180, v181, v182, v183, v184, v185) = (v50, v83, splat(if false { u32::MAX } else { 0 }), splat64(v19 as u64), splat64(v19 as u64), v100, splat(v10 as u32));
								break 'b19;
							}
						} else {
							(v179, v180, v181, v182, v183, v184, v185) = (v50, v83, splat(if false { u32::MAX } else { 0 }), splat64(v19 as u64), splat64(v19 as u64), v100, splat(v10 as u32));
							break 'b19;
						}
					} else {
						(v179, v180, v181, v182, v183, v184, v185) = (v50, v83, splat(if false { u32::MAX } else { 0 }), splat64(v19 as u64), splat64(v19 as u64), v100, splat(v10 as u32));
						break 'b19;
					}
				}
				'l19: loop {
					'b26: {
						v186 = any(&v179);
						if v186 {
							v191 = clt_r(v180, v90);
							v192 = and_r(v179, v191);
							v193 = any(&v192);
							if v193 {
								v196 = i433a355fa650f365(Cx { fp: cx.fp.wrapping_add(37376), ..cx }, v192, a0, v55, v180);
								v197 = ibe4238ec4c652d09(Cx { fp: cx.fp.wrapping_add(37376), ..cx }, v192, a0, v55, v180, v91);
								v198 = v196;
								v201 = sub64(v198, v197);
								v202 = eor_r(v196, v197);
								v208 = bsl_r(v192, orr_r(v181, and_r(v91, lt64s(and_r(v202, eor_r(v196, v201)), splat64((0i64 as i64) as u64)))), v181);
								(v211, v212, v213, v214, v215) = (v192, splat(0u32 as u32), v182, v183, v185);
								'l27: loop {
									'b35: {
										v216 = any(&v211);
										if v216 {
											v226 = clt_r(v212, v46);
											v227 = and_r(v211, v226);
											v228 = any(&v227);
											if v228 {
												'b44: {
													v231 = iaef2f9e7b7d3d837(Cx { fp: cx.fp.wrapping_add(37376), ..cx }, v227, v212, v196, v197);
													v232 = fla(cx.fp as u64 + 18432, 48);
													v233 = cat_w(v212, R([vdupq_n_u32(0); 1]));
													v234 = mul64(v233, splat64(8u64 as u64));
													v235 = add64(v232, v234);
													v236 = lda_u64(v235, v227);
													v238 = lt64s(v231, v236);
													v239 = and_r(v227, v238);
													v240 = bic_r(v227, v238);
													v241 = bsl_w(v239, v231, v213);
													v242 = lda_u64(v235, v240);
													v243 = bsl_w(v240, v242, v241);
													sta_u64(v235, v227, v243);
													v245 = fla(cx.fp as u64 + 19968, 48);
													v246 = add64(v245, v234);
													v247 = lda_u64(v246, v227);
													v249 = lt64s(v247, v231);
													v250 = and_r(v227, v249);
													v251 = bic_r(v227, v249);
													v252 = bsl_w(v250, v231, v214);
													v253 = lda_u64(v246, v251);
													v254 = bsl_w(v251, v253, v252);
													sta_u64(v246, v227, v254);
													v256 = fla(cx.fp as u64 + 29184, 24);
													v258 = add64(v256, mul64(v233, splat64(4u64 as u64)));
													v259 = ceq_r(v184, R([vdupq_n_u32(0); 1]));
													v260 = v259;
													v261 = bic_r(v227, v260);
													v262 = fla(cx.fp as u64 + 21504, 48);
													v263 = add64(v262, v234);
													v264 = lda_u64(v263, v261);
													v267 = orr_r(v259, ne64(v231, v264));
													v268 = and_r(v227, v267);
													v269 = bic_r(v227, v267);
													v271 = bsl_r(v269, splat(0u32 as u32), bsl_r(v268, splat(1u32 as u32), v215));
													v272 = lda_u32(v258, v227);
													sta_u32(v258, v227, add_r(v272, v271));
													sta_u64(v263, v227, v231);
													v276 = fla(cx.fp as u64 + 33536, 16);
													v277 = fla(cx.fp as u64 + 15360, 48);
													v279 = lda_u64(add64(v277, v234), v227);
													v280 = fla(cx.fp as u64 + 16896, 48);
													v282 = lda_u64(add64(v280, v234), v227);
													v283 = fla(cx.fp as u64 + 34048, 16);
													i8ffa4da3da22818e(Cx { fp: cx.fp.wrapping_add(37376), ..cx }, v227, v231, v279, v180, v282);
													v285 = fla(cx.fp as u64 + 41984, 16);
													cpy(at((cx.fp as u64 + 34048), iota(0), 16), at((cx.fp as u64 + 41984), iota(0), 16), &v227, 16);
													cpy(at((cx.fp as u64 + 33536), iota(0), 16), at((cx.fp as u64 + 34048), iota(0), 16), &v227, 16);
													v288 = fla(cx.fp as u64 + 34560, 16);
													v289 = fla(cx.fp as u64 + 23040, 48);
													v290 = add64(v289, v234);
													v291 = lda_u64(v290, v227);
													{ let i = words1(iota(0)); stj_u64(v227, v291, |j| (((cx.fp as u64 + 34560)).wrapping_add(i[j] as u64 * 16)) as *mut u8); }
													v293 = fla(cx.fp as u64 + 34568, 16);
													v294 = fla(cx.fp as u64 + 26112, 48);
													v295 = add64(v294, v234);
													v296 = lda_u64(v295, v227);
													{ let i = words1(iota(0)); stj_u64(v227, v296, |j| (((cx.fp as u64 + 34568)).wrapping_add(i[j] as u64 * 16)) as *mut u8); }
													v298 = fla(cx.fp as u64 + 35072, 16);
													v299 = fla(cx.fp as u64 + 24576, 48);
													v300 = add64(v299, v234);
													v301 = lda_u64(v300, v227);
													{ let i = words1(iota(0)); stj_u64(v227, v301, |j| (((cx.fp as u64 + 35072)).wrapping_add(i[j] as u64 * 16)) as *mut u8); }
													v303 = fla(cx.fp as u64 + 35080, 16);
													v304 = fla(cx.fp as u64 + 27648, 48);
													v305 = add64(v304, v234);
													v306 = lda_u64(v305, v227);
													{ let i = words1(iota(0)); stj_u64(v227, v306, |j| (((cx.fp as u64 + 35080)).wrapping_add(i[j] as u64 * 16)) as *mut u8); }
													v308 = fla(cx.fp as u64 + 35584, 16);
													v309 = (l64(v288)[first(&v227)] as u64);
													v311 = eq64(v288, splat64(v309 as u64));
													v312 = bic_r(v227, v311);
													v313 = (l64(v276)[first(&v227)] as u64);
													v315 = eq64(v276, splat64(v313 as u64));
													v316 = bic_r(v227, v315);
													v317 = orr_r(v312, v316);
													v318 = any(&v317);
													if v318 {
														ic86306dd1ba6441f(Cx { fp: cx.fp.wrapping_add(37376), ..cx }, v227, v288, v276);
														v322 = fla(cx.fp as u64 + 38912, 16);
														cpy(at((cx.fp as u64 + 35584), iota(0), 16), at((cx.fp as u64 + 38912), iota(0), 16), &v227, 16);
														break 'b44;
													} else {
														i47ec761f83fdb7d4(Cx { fp: cx.fp.wrapping_add(37376), ..cx }, v227, v309, v313);
														v326 = (cx.fp as u64 + 38912);
														cpy(at((cx.fp as u64 + 35584), iota(0), 16), [(v326 as u64); 16], &v227, 16);
														break 'b44;
													}
												}
												'b47: {
													cpy(at((cx.fp as u64 + 34560), iota(0), 16), at((cx.fp as u64 + 35584), iota(0), 16), &v227, 16);
													v330 = fla(cx.fp as u64 + 36096, 16);
													v331 = (l64(v298)[first(&v227)] as u64);
													v333 = eq64(v298, splat64(v331 as u64));
													v334 = bic_r(v227, v333);
													v335 = orr_r(v334, v316);
													v336 = any(&v335);
													if v336 {
														i0f127fdee437cd2b(Cx { fp: cx.fp.wrapping_add(37376), ..cx }, v227, v298, v276);
														v339 = fla(cx.fp as u64 + 38912, 16);
														cpy(at((cx.fp as u64 + 36096), iota(0), 16), at((cx.fp as u64 + 38912), iota(0), 16), &v227, 16);
														break 'b47;
													} else {
														iad5ca5f26ffb3204(Cx { fp: cx.fp.wrapping_add(37376), ..cx }, v227, v331, v313);
														v343 = (cx.fp as u64 + 38912);
														cpy(at((cx.fp as u64 + 36096), iota(0), 16), [(v343 as u64); 16], &v227, 16);
														break 'b47;
													}
												}
												cpy(at((cx.fp as u64 + 35072), iota(0), 16), at((cx.fp as u64 + 36096), iota(0), 16), &v227, 16);
												v347 = ld_u64(((cx.fp as u64 + 34560)) as *const u8, iota(0), 16);
												sta_u64(v290, v227, v347);
												v349 = ld_u64(((cx.fp as u64 + 34568)) as *const u8, iota(0), 16);
												sta_u64(v295, v227, v349);
												v351 = ld_u64(((cx.fp as u64 + 35072)) as *const u8, iota(0), 16);
												sta_u64(v300, v227, v351);
												v353 = ld_u64(((cx.fp as u64 + 35080)) as *const u8, iota(0), 16);
												sta_u64(v305, v227, v353);
												v355 = bic_r(v227, v49);
												v356 = any(&v355);
												if v356 {
													v359 = bsl_r(v355, add_r(v212, splat(1u32 as u32)), v212);
													(v211, v212, v213, v214, v215) = (v355, v359, v243, v254, v271);
													continue 'l27;
												} else {
													(v218, v219, v220) = (v243, v254, v271);
													break 'b35;
												}
											} else {
												(v218, v219, v220) = (v213, v214, v215);
												break 'b35;
											}
										} else {
											(v218, v219, v220) = (v213, v214, v215);
											break 'b35;
										}
									}
									v221 = bic_r(v192, v49);
									v222 = bsl_r(v221, splat(if true { u32::MAX } else { 0 }), v184);
									v223 = any(&v221);
									if v223 {
										v363 = bsl_r(v221, add_r(v180, splat(1u32 as u32)), v180);
										(v179, v180, v181, v182, v183, v184, v185) = (v221, v363, v208, v218, v219, v222, v220);
										continue 'l19;
									} else {
										v188 = v208;
										break 'b26;
									}
								}
							} else {
								v188 = v181;
								break 'b26;
							}
						} else {
							v188 = v181;
							break 'b26;
						}
					}
					(v366, v367, v368, v369) = (v50, splat(0u32 as u32), splat(v10 as u32), splat(v10 as u32));
					'l28: loop {
						v370 = any(&v366);
						if v370 {
							v373 = clt_r(v367, v46);
							v374 = and_r(v366, v373);
							v375 = any(&v374);
							if v375 {
								v378 = fla(cx.fp as u64 + 37376, 104);
								cpy(at((cx.fp as u64 + 37376), iota(0), 104), l64(v43), &v374, 104);
								v380 = fla(cx.fp as u64 + 37412, 104);
								v381 = ld_u32(((cx.fp as u64 + 37412)) as *const u8, iota(0), 104);
								v382 = fla(cx.fp as u64 + 37464, 104);
								v383 = ld_u32(((cx.fp as u64 + 37464)) as *const u8, iota(0), 104);
								v390 = bsl_r(v374, add_r(v381, mul_r(add_r(mul_r(add_r(mul_r(v40, v383), v42), splat(6u32 as u32)), v367), splat(64u32 as u32))), v368);
								v391 = lda_u64(v43, v374);
								v393 = add64(v391, cat_w(v390, R([vdupq_n_u32(0); 1])));
								v394 = fla(cx.fp as u64 + 18432, 48);
								v395 = cat_w(v367, R([vdupq_n_u32(0); 1]));
								v396 = mul64(v395, splat64(8u64 as u64));
								v398 = lda_u64(add64(v394, v396), v374);
								sta_u64(v393, v374, v398);
								v400 = lda_u64(v43, v374);
								v403 = add64(v400, cat_w(add_r(v390, splat(8u32 as u32)), R([vdupq_n_u32(0); 1])));
								v404 = fla(cx.fp as u64 + 19968, 48);
								v406 = lda_u64(add64(v404, v396), v374);
								sta_u64(v403, v374, v406);
								v408 = lda_u64(v43, v374);
								v411 = add64(v408, cat_w(add_r(v390, splat(16u32 as u32)), R([vdupq_n_u32(0); 1])));
								v412 = fla(cx.fp as u64 + 23040, 48);
								v414 = lda_u64(add64(v412, v396), v374);
								sta_u64(v411, v374, v414);
								v416 = lda_u64(v43, v374);
								v419 = add64(v416, cat_w(add_r(v390, splat(24u32 as u32)), R([vdupq_n_u32(0); 1])));
								v420 = fla(cx.fp as u64 + 26112, 48);
								v422 = lda_u64(add64(v420, v396), v374);
								sta_u64(v419, v374, v422);
								v424 = lda_u64(v43, v374);
								v427 = add64(v424, cat_w(add_r(v390, splat(32u32 as u32)), R([vdupq_n_u32(0); 1])));
								v428 = fla(cx.fp as u64 + 24576, 48);
								v430 = lda_u64(add64(v428, v396), v374);
								sta_u64(v427, v374, v430);
								v432 = lda_u64(v43, v374);
								v435 = add64(v432, cat_w(add_r(v390, splat(40u32 as u32)), R([vdupq_n_u32(0); 1])));
								v436 = fla(cx.fp as u64 + 27648, 48);
								v438 = lda_u64(add64(v436, v396), v374);
								sta_u64(v435, v374, v438);
								v440 = lda_u64(v43, v374);
								v443 = add64(v440, cat_w(add_r(v390, splat(56u32 as u32)), R([vdupq_n_u32(0); 1])));
								v444 = fla(cx.fp as u64 + 29184, 24);
								v447 = lda_u32(add64(v444, mul64(v395, splat64(4u64 as u64))), v374);
								v450 = and_r(ceq_r(v367, splat(0u32 as u32)), v188);
								v451 = and_r(v374, v450);
								v452 = bic_r(v374, v450);
								v454 = bsl_r(v452, splat(0u32 as u32), bsl_r(v451, splat(65536u32 as u32), v369));
								sta_u32(v443, v374, orr_r(v447, v454));
								v457 = bic_r(v374, v49);
								v458 = any(&v457);
								if v458 {
									v462 = bsl_r(v457, add_r(v367, splat(1u32 as u32)), v367);
									(v366, v367, v368, v369) = (v457, v462, v390, v454);
									continue 'l28;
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
			}
		} else {
			return ;
		}
	} else {
		i0b275b5ec6e408cc(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v6, v32, a1);
		return ;
	}
}

