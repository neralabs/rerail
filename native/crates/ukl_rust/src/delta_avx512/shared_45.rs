//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use rerail_ukl_lanes::x86::avx512::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::x86::avx512_w16::*;
use super::shared::*;

/// `ch_lower`, called.
#[inline(never)]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i93d504545673e10b(cx: Cx, k: R<1>, a0: R<2>, a1: R<2>, a2: R<1>, a3: R<1>, a4: R<1>, a5: R<2>, a6: R<1>, a7: R<1>, a8: bool) -> R<1> {
	let mut v24: R<1>;
	let mut v34: R<1>;
	let mut v37: u32;
	let mut v43: i64;
	let mut v59: u64;
	let mut v61: R<1>;
	let mut v62: R<1>;
	let mut v63: u64;
	let mut v65: R<1>;
	let mut v66: R<1>;
	let mut v67: R<1>;
	let mut v68: u64;
	let mut v70: R<1>;
	let mut v71: R<1>;
	let mut v72: R<1>;
	let mut v73: bool;
	let mut v75: R<1>;
	let mut v77: R<1>;
	let mut v78: R<1>;
	let mut v79: R<1>;
	let mut v80: bool;
	let mut v82: R<1>;
	let mut v84: R<1>;
	let mut v86: R<2>;
	let mut v87: R<1>;
	let mut v88: R<2>;
	let mut v89: R<1>;
	let mut v90: R<2>;
	let mut v91: R<1>;
	let mut v92: R<2>;
	let mut v93: R<1>;
	let mut v95: R<1>;
	let mut v96: R<2>;
	let mut v98: R<1>;
	let mut v99: R<2>;
	let mut v101: R<1>;
	let mut v102: R<2>;
	let mut v103: R<2>;
	let mut v104: R<1>;
	let mut v108: R<1>;
	let mut v109: R<2>;
	let mut v110: R<2>;
	let mut v111: R<1>;
	let mut v112: R<1>;
	let mut v113: R<1>;
	let mut v114: R<1>;
	let mut v115: R<1>;
	let mut v116: bool;
	let mut v154: R<1>;
	let mut v156: R<1>;
	let mut v157: R<1>;
	let mut v158: bool;
	let mut v118: R<1>;
	let mut v119: R<1>;
	let mut v120: R<1>;
	let mut v121: R<1>;
	let mut v161: R<1>;
	let mut v162: R<2>;
	let mut v163: R<1>;
	let mut v164: R<2>;
	let mut v165: R<2>;
	let mut v166: R<1>;
	let mut v167: R<1>;
	let mut v168: R<2>;
	let mut v169: R<2>;
	let mut v170: R<1>;
	let mut v171: R<1>;
	let mut v172: R<1>;
	let mut v173: R<2>;
	let mut v174: R<1>;
	let mut v176: R<1>;
	let mut v177: R<1>;
	let mut v179: R<1>;
	let mut v180: R<1>;
	let mut v183: R<1>;
	let mut v184: R<1>;
	let mut v185: R<1>;
	let mut v186: R<1>;
	let mut v187: R<1>;
	let mut v189: R<1>;
	let mut v190: R<1>;
	let mut v191: bool;
	let mut v122: R<1>;
	let mut v125: R<1>;
	let mut v126: i64;
	let mut v127: R<1>;
	let mut v130: R<2>;
	let mut v135: R<2>;
	let mut v140: R<2>;
	let mut v141: R<1>;
	let mut v145: R<2>;
	let mut v146: R<2>;
	let mut v147: R<1>;
	let mut v149: R<1>;
	let mut v150: R<1>;
	let mut v151: R<1>;
	let mut v152: bool;
	let mut v194: R<1>;
	let mut v198: R<1>;
	let mut v199: u32;
	let mut v200: R<1>;
	let mut v202: R<1>;
	let mut v203: R<1>;
	let mut v204: bool;
	let mut v207: R<1>;
	let mut v254: R<1>;
	let mut v255: R<2>;
	let mut v257: R<1>;
	let mut v260: R<1>;
	let mut v215: R<2>;
	let mut v216: R<1>;
	let mut v217: R<1>;
	let mut v218: R<1>;
	let mut v219: R<1>;
	let mut v225: R<2>;
	let mut v226: R<1>;
	let mut v232: R<2>;
	let mut v251: R<1>;
	let mut v252: bool;
	let mut v261: R<1>;
	let mut v300: R<1>;
	let mut v301: u32;
	let mut v302: R<1>;
	let mut v303: R<1>;
	let mut v304: R<1>;
	let mut v293: R<1>;
	let mut v294: R<1>;
	let mut v295: R<1>;
	let mut v296: R<1>;
	let mut v305: bool;
	let mut v297: R<1>;
	let mut v298: bool;
	let mut v314: R<1>;
	let mut v315: R<1>;
	let mut v316: bool;
	let mut v307: R<1>;
	let mut v308: R<1>;
	let mut v309: R<1>;
	let mut v443: R<1>;
	let mut v444: u32;
	let mut v445: R<2>;
	let mut v446: R<1>;
	let mut v447: R<1>;
	let mut v448: R<1>;
	let mut v449: R<1>;
	let mut v450: R<1>;
	let mut v451: R<1>;
	let mut v320: R<1>;
	let mut v322: R<1>;
	let mut v323: R<1>;
	let mut v324: R<1>;
	let mut v325: R<1>;
	let mut v326: R<1>;
	let mut v327: bool;
	let mut v310: R<1>;
	let mut v311: bool;
	let mut v452: bool;
	let mut v330: R<2>;
	let mut v331: R<2>;
	let mut v332: R<1>;
	let mut v334: u32;
	let mut v338: R<2>;
	let mut v341: R<1>;
	let mut v342: R<1>;
	let mut v343: R<1>;
	let mut v344: bool;
	let mut v347: R<1>;
	let mut v348: R<1>;
	let mut v349: R<1>;
	let mut v436: R<1>;
	let mut v438: R<1>;
	let mut v461: R<1>;
	let mut v462: R<1>;
	let mut v463: bool;
	let mut v454: R<1>;
	let mut v455: R<1>;
	let mut v456: R<1>;
	let mut v353: R<2>;
	let mut v354: R<1>;
	let mut v356: R<1>;
	let mut v357: R<1>;
	let mut v358: R<1>;
	let mut v359: R<1>;
	let mut v365: R<1>;
	let mut v366: R<1>;
	let mut v367: bool;
	let mut v370: R<1>;
	let mut v371: R<1>;
	let mut v350: R<1>;
	let mut v351: bool;
	let mut v466: bool;
	let mut v457: R<1>;
	let mut v458: bool;
	let mut v388: R<1>;
	let mut v373: R<1>;
	let mut v374: R<1>;
	let mut v375: R<1>;
	let mut v376: R<1>;
	let mut v377: R<1>;
	let mut v379: R<1>;
	let mut v380: R<1>;
	let mut v381: R<1>;
	let mut v382: R<1>;
	let mut v383: R<1>;
	let mut v384: bool;
	let mut v426: u32;
	let mut v470: R<1>;
	let mut v473: R<1>;
	let mut v1351: R<1>;
	let mut v1352: bool;
	let mut v391: R<1>;
	let mut v394: R<1>;
	let mut v395: R<1>;
	let mut v398: R<1>;
	let mut v410: R<2>;
	let mut v411: R<2>;
	let mut v418: R<2>;
	let mut v419: R<2>;
	let mut v474: R<1>;
	let mut v475: R<1>;
	let mut v476: R<1>;
	let mut v477: R<1>;
	let mut v478: bool;
	let mut v1402: R<1>;
	let mut v1404: R<1>;
	let mut v1405: R<1>;
	let mut v1408: R<1>;
	let mut v1409: R<1>;
	let mut v480: bool;
	let mut v483: R<1>;
	let mut v1410: R<1>;
	let mut v1411: bool;
	let mut v505: R<1>;
	let mut v503: R<1>;
	let mut v487: R<2>;
	let mut v488: R<1>;
	let mut v491: R<1>;
	let mut v492: R<1>;
	let mut v493: R<1>;
	let mut v498: R<1>;
	let mut v499: bool;
	let mut v1456: R<1>;
	let mut v1457: u32;
	let mut v1458: R<1>;
	let mut v1459: R<1>;
	let mut v1460: R<1>;
	let mut v506: R<1>;
	let mut v508: R<1>;
	let mut v509: u32;
	let mut v510: R<1>;
	let mut v709: R<1>;
	let mut v710: R<1>;
	let mut v713: R<1>;
	let mut v1461: bool;
	let mut v511: bool;
	let mut v714: R<2>;
	let mut v715: R<2>;
	let mut v716: R<1>;
	let mut v717: R<2>;
	let mut v719: R<1>;
	let mut v720: R<2>;
	let mut v721: R<1>;
	let mut v722: R<2>;
	let mut v723: R<1>;
	let mut v724: R<2>;
	let mut v725: R<2>;
	let mut v726: R<1>;
	let mut v728: R<1>;
	let mut v729: R<1>;
	let mut v730: bool;
	let mut v1470: R<1>;
	let mut v1471: R<1>;
	let mut v1472: bool;
	let mut v1463: R<1>;
	let mut v1464: R<1>;
	let mut v1465: R<1>;
	let mut v517: R<1>;
	let mut v521: R<1>;
	let mut v522: R<1>;
	let mut v523: bool;
	let mut v513: R<1>;
	let mut v732: R<2>;
	let mut v734: R<1>;
	let mut v736: R<1>;
	let mut v737: R<1>;
	let mut v738: R<1>;
	let mut v739: R<1>;
	let mut v740: R<1>;
	let mut v741: R<1>;
	let mut v742: R<1>;
	let mut v745: R<1>;
	let mut v746: R<1>;
	let mut v747: R<1>;
	let mut v748: R<1>;
	let mut v1476: R<1>;
	let mut v1478: R<1>;
	let mut v1479: R<1>;
	let mut v1480: R<1>;
	let mut v1481: R<1>;
	let mut v1482: R<1>;
	let mut v1483: bool;
	let mut v1466: R<1>;
	let mut v1467: bool;
	let mut v526: u64;
	let mut v529: R<1>;
	let mut v530: R<1>;
	let mut v531: R<1>;
	let mut v532: bool;
	let mut v514: R<1>;
	let mut v515: R<1>;
	let mut v567: R<1>;
	let mut v568: u32;
	let mut v569: R<1>;
	let mut v749: R<1>;
	let mut v750: R<1>;
	let mut v751: bool;
	let mut v1486: R<2>;
	let mut v1487: R<2>;
	let mut v1488: R<1>;
	let mut v1489: R<1>;
	let mut v1491: R<1>;
	let mut v1493: R<1>;
	let mut v1494: R<1>;
	let mut v1495: R<1>;
	let mut v1496: bool;
	let mut v1499: R<1>;
	let mut v1500: R<1>;
	let mut v1501: R<1>;
	let mut v1584: R<1>;
	let mut v1586: R<1>;
	let mut v535: R<1>;
	let mut v538: R<1>;
	let mut v539: R<1>;
	let mut v540: R<1>;
	let mut v545: R<1>;
	let mut v546: bool;
	let mut v549: R<1>;
	let mut v570: bool;
	let mut v755: R<1>;
	let mut v756: R<1>;
	let mut v757: R<1>;
	let mut v758: R<1>;
	let mut v759: R<1>;
	let mut v760: R<1>;
	let mut v1505: R<2>;
	let mut v1506: R<1>;
	let mut v1508: R<1>;
	let mut v1509: R<1>;
	let mut v1510: R<1>;
	let mut v1511: R<1>;
	let mut v1512: R<1>;
	let mut v1513: R<1>;
	let mut v1519: R<1>;
	let mut v1520: R<1>;
	let mut v1523: R<1>;
	let mut v1524: R<1>;
	let mut v1525: R<1>;
	let mut v1526: R<1>;
	let mut v1502: R<1>;
	let mut v1503: bool;
	let mut v556: R<1>;
	let mut v557: R<1>;
	let mut v560: R<1>;
	let mut v550: R<1>;
	let mut v551: R<1>;
	let mut v552: R<1>;
	let mut v553: R<1>;
	let mut v554: bool;
	let mut v581: R<1>;
	let mut v584: R<1>;
	let mut v585: R<1>;
	let mut v586: bool;
	let mut v572: R<1>;
	let mut v765: R<1>;
	let mut v768: R<1>;
	let mut v761: R<1>;
	let mut v762: bool;
	let mut v1528: R<1>;
	let mut v1529: R<1>;
	let mut v1530: R<1>;
	let mut v1531: R<1>;
	let mut v1532: R<1>;
	let mut v1534: R<1>;
	let mut v1535: R<1>;
	let mut v1536: R<1>;
	let mut v1537: R<1>;
	let mut v1538: R<1>;
	let mut v1539: bool;
	let mut v1575: u32;
	let mut v561: R<1>;
	let mut v562: R<1>;
	let mut v564: u32;
	let mut v589: u64;
	let mut v593: R<1>;
	let mut v594: R<1>;
	let mut v595: R<1>;
	let mut v596: R<1>;
	let mut v597: bool;
	let mut v574: R<1>;
	let mut v577: R<1>;
	let mut v578: R<1>;
	let mut v579: bool;
	let mut v769: R<1>;
	let mut v770: R<1>;
	let mut v772: R<1>;
	let mut v773: R<1>;
	let mut v774: R<1>;
	let mut v775: R<1>;
	let mut v777: R<1>;
	let mut v778: R<1>;
	let mut v781: R<1>;
	let mut v783: R<1>;
	let mut v784: u32;
	let mut v785: R<1>;
	let mut v786: R<1>;
	let mut v787: R<1>;
	let mut v788: R<1>;
	let mut v789: R<1>;
	let mut v1348: u32;
	let mut v1543: R<1>;
	let mut v1559: R<2>;
	let mut v1560: R<2>;
	let mut v1567: R<2>;
	let mut v1568: R<2>;
	let mut v600: u32;
	let mut v603: R<2>;
	let mut v604: R<1>;
	let mut v605: R<1>;
	let mut v608: R<1>;
	let mut v609: R<1>;
	let mut v610: R<1>;
	let mut v615: R<1>;
	let mut v616: bool;
	let mut v790: bool;
	let mut v619: R<1>;
	let mut v620: R<1>;
	let mut v623: R<1>;
	let mut v801: R<1>;
	let mut v802: R<1>;
	let mut v803: bool;
	let mut v792: R<1>;
	let mut v793: R<1>;
	let mut v794: R<1>;
	let mut v795: R<1>;
	let mut v796: R<1>;
	let mut v624: R<2>;
	let mut v625: R<1>;
	let mut v627: R<1>;
	let mut v630: R<1>;
	let mut v631: R<1>;
	let mut v632: bool;
	let mut v806: R<2>;
	let mut v808: R<1>;
	let mut v810: R<1>;
	let mut v811: R<1>;
	let mut v812: R<1>;
	let mut v813: R<1>;
	let mut v814: R<1>;
	let mut v815: bool;
	let mut v797: R<1>;
	let mut v798: bool;
	let mut v634: R<1>;
	let mut v637: R<1>;
	let mut v638: u32;
	let mut v639: R<1>;
	let mut v818: R<2>;
	let mut v819: R<2>;
	let mut v820: R<1>;
	let mut v822: R<1>;
	let mut v823: R<1>;
	let mut v824: R<1>;
	let mut v825: R<1>;
	let mut v826: R<1>;
	let mut v827: bool;
	let mut v830: R<1>;
	let mut v831: R<1>;
	let mut v832: R<1>;
	let mut v833: R<1>;
	let mut v861: R<1>;
	let mut v862: R<1>;
	let mut v863: bool;
	let mut v640: bool;
	let mut v837: R<1>;
	let mut v838: R<1>;
	let mut v839: R<1>;
	let mut v840: bool;
	let mut v834: R<1>;
	let mut v835: bool;
	let mut v866: R<1>;
	let mut v867: R<1>;
	let mut v870: R<1>;
	let mut v642: bool;
	let mut v843: R<2>;
	let mut v844: R<1>;
	let mut v846: R<1>;
	let mut v849: R<1>;
	let mut v858: u32;
	let mut v871: R<1>;
	let mut v872: bool;
	let mut v646: R<1>;
	let mut v649: R<1>;
	let mut v850: R<1>;
	let mut v851: R<1>;
	let mut v852: R<1>;
	let mut v854: R<1>;
	let mut v855: R<1>;
	let mut v856: R<1>;
	let mut v881: R<1>;
	let mut v882: u32;
	let mut v883: R<1>;
	let mut v876: R<1>;
	let mut v877: R<1>;
	let mut v878: R<1>;
	let mut v879: R<1>;
	let mut v650: R<1>;
	let mut v651: R<1>;
	let mut v652: bool;
	let mut v884: bool;
	let mut v657: R<1>;
	let mut v658: R<1>;
	let mut v659: R<1>;
	let mut v660: R<1>;
	let mut v661: R<1>;
	let mut v662: R<1>;
	let mut v663: bool;
	let mut v905: bool;
	let mut v886: R<1>;
	let mut v947: R<1>;
	let mut v948: R<1>;
	let mut v949: R<1>;
	let mut v952: R<1>;
	let mut v953: R<1>;
	let mut v954: R<1>;
	let mut v955: R<1>;
	let mut v956: R<1>;
	let mut v957: R<1>;
	let mut v958: R<1>;
	let mut v960: R<1>;
	let mut v962: R<1>;
	let mut v963: R<1>;
	let mut v965: R<1>;
	let mut v966: R<1>;
	let mut v967: bool;
	let mut v970: R<1>;
	let mut v971: R<1>;
	let mut v972: R<1>;
	let mut v973: R<1>;
	let mut v974: R<1>;
	let mut v666: R<1>;
	let mut v669: R<1>;
	let mut v670: R<1>;
	let mut v671: R<1>;
	let mut v676: R<1>;
	let mut v677: bool;
	let mut v680: R<2>;
	let mut v909: R<1>;
	let mut v912: R<1>;
	let mut v887: R<1>;
	let mut v889: R<1>;
	let mut v890: R<1>;
	let mut v891: R<1>;
	let mut v892: R<1>;
	let mut v893: R<1>;
	let mut v894: R<1>;
	let mut v896: R<1>;
	let mut v897: R<1>;
	let mut v898: R<1>;
	let mut v899: R<1>;
	let mut v900: R<1>;
	let mut v901: R<1>;
	let mut v902: R<1>;
	let mut v903: R<1>;
	let mut v979: R<1>;
	let mut v982: R<1>;
	let mut v983: R<1>;
	let mut v984: R<1>;
	let mut v985: bool;
	let mut v975: R<1>;
	let mut v976: R<1>;
	let mut v977: bool;
	let mut v699: R<1>;
	let mut v700: R<1>;
	let mut v703: R<1>;
	let mut v681: R<2>;
	let mut v686: R<1>;
	let mut v688: R<1>;
	let mut v690: R<1>;
	let mut v693: R<1>;
	let mut v694: R<1>;
	let mut v695: R<1>;
	let mut v696: R<1>;
	let mut v697: bool;
	let mut v913: R<1>;
	let mut v914: R<1>;
	let mut v915: bool;
	let mut v988: R<1>;
	let mut v989: R<1>;
	let mut v990: bool;
	let mut v993: R<1>;
	let mut v1023: R<1>;
	let mut v1026: R<1>;
	let mut v1027: R<1>;
	let mut v1028: bool;
	let mut v704: R<2>;
	let mut v706: u32;
	let mut v921: R<2>;
	let mut v922: R<1>;
	let mut v924: R<1>;
	let mut v925: R<1>;
	let mut v926: R<1>;
	let mut v927: bool;
	let mut v1007: R<1>;
	let mut v1008: R<1>;
	let mut v1009: R<1>;
	let mut v1010: bool;
	let mut v1013: R<1>;
	let mut v996: R<1>;
	let mut v997: R<1>;
	let mut v998: R<1>;
	let mut v999: R<1>;
	let mut v1002: R<1>;
	let mut v1003: R<1>;
	let mut v1005: R<1>;
	let mut v1032: R<1>;
	let mut v1033: R<1>;
	let mut v1034: bool;
	let mut v1037: R<1>;
	let mut v1038: R<1>;
	let mut v930: R<1>;
	let mut v933: R<1>;
	let mut v936: R<1>;
	let mut v1016: R<1>;
	let mut v1017: R<1>;
	let mut v1020: R<1>;
	let mut v1014: R<1>;
	let mut v1090: R<1>;
	let mut v1091: R<1>;
	let mut v1093: R<1>;
	let mut v1094: R<1>;
	let mut v1096: R<1>;
	let mut v1097: R<1>;
	let mut v1101: R<1>;
	let mut v1104: R<1>;
	let mut v1048: R<2>;
	let mut v1061: R<2>;
	let mut v1063: R<1>;
	let mut v1071: R<2>;
	let mut v1072: R<2>;
	let mut v1079: R<2>;
	let mut v1203: R<1>;
	let mut v1204: u32;
	let mut v1205: R<1>;
	let mut v937: R<1>;
	let mut v938: R<1>;
	let mut v939: R<1>;
	let mut v940: R<1>;
	let mut v941: bool;
	let mut v1021: R<1>;
	let mut v1106: R<1>;
	let mut v1107: R<1>;
	let mut v1108: bool;
	let mut v1206: bool;
	let mut v943: u32;
	let mut v1110: R<2>;
	let mut v1112: R<1>;
	let mut v1113: R<1>;
	let mut v1114: R<1>;
	let mut v1115: R<1>;
	let mut v1116: bool;
	let mut v1119: R<1>;
	let mut v1225: R<1>;
	let mut v1226: R<1>;
	let mut v1227: bool;
	let mut v1208: R<1>;
	let mut v1126: R<2>;
	let mut v1127: R<2>;
	let mut v1128: R<1>;
	let mut v1130: R<1>;
	let mut v1133: R<1>;
	let mut v1121: R<1>;
	let mut v1122: R<1>;
	let mut v1123: R<1>;
	let mut v1124: bool;
	let mut v1230: R<2>;
	let mut v1232: R<1>;
	let mut v1233: R<2>;
	let mut v1234: R<2>;
	let mut v1235: R<1>;
	let mut v1236: R<1>;
	let mut v1238: R<1>;
	let mut v1242: R<2>;
	let mut v1245: R<1>;
	let mut v1246: R<1>;
	let mut v1247: bool;
	let mut v1218: R<1>;
	let mut v1220: R<1>;
	let mut v1221: R<1>;
	let mut v1222: R<1>;
	let mut v1134: R<1>;
	let mut v1135: R<1>;
	let mut v1136: bool;
	let mut v1185: R<1>;
	let mut v1188: R<1>;
	let mut v1250: R<2>;
	let mut v1251: R<1>;
	let mut v1252: R<1>;
	let mut v1255: R<1>;
	let mut v1256: R<1>;
	let mut v1257: R<1>;
	let mut v1258: R<1>;
	let mut v1263: R<2>;
	let mut v1264: R<1>;
	let mut v1265: R<1>;
	let mut v1266: bool;
	let mut v1269: R<1>;
	let mut v1270: R<1>;
	let mut v1138: R<2>;
	let mut v1139: R<2>;
	let mut v1140: R<1>;
	let mut v1142: R<1>;
	let mut v1143: R<1>;
	let mut v1144: bool;
	let mut v1193: R<1>;
	let mut v1194: R<1>;
	let mut v1195: R<1>;
	let mut v1196: R<1>;
	let mut v1197: R<1>;
	let mut v1198: R<1>;
	let mut v1199: R<1>;
	let mut v1309: R<1>;
	let mut v1310: R<1>;
	let mut v1311: R<1>;
	let mut v1312: R<1>;
	let mut v1313: R<1>;
	let mut v1314: R<1>;
	let mut v1315: bool;
	let mut v1271: R<1>;
	let mut v1273: R<1>;
	let mut v1276: R<1>;
	let mut v1277: R<1>;
	let mut v1280: R<1>;
	let mut v1292: R<2>;
	let mut v1293: R<2>;
	let mut v1300: R<2>;
	let mut v1301: R<2>;
	let mut v1306: R<1>;
	let mut v1307: bool;
	let mut v1152: R<1>;
	let mut v1154: R<1>;
	let mut v1155: R<1>;
	let mut v1156: R<1>;
	let mut v1157: R<1>;
	let mut v1158: bool;
	let mut v1319: R<1>;
	let mut v1322: R<1>;
	let mut v1323: R<1>;
	let mut v1324: R<1>;
	let mut v1325: bool;
	let mut v1345: u32;
	let mut v1162: R<1>;
	let mut v1164: R<1>;
	let mut v1165: R<1>;
	let mut v1167: R<1>;
	let mut v1168: R<1>;
	let mut v1170: R<1>;
	let mut v1171: R<1>;
	let mut v1176: R<1>;
	let mut v1179: R<1>;
	let mut v1328: R<1>;
	let mut v1331: R<1>;
	let mut v1180: R<1>;
	let mut v1181: R<1>;
	let mut v1182: R<1>;
	let mut v1332: bool;
	let mut v1335: R<1>;
	let mut v1336: R<1>;
	let mut v1339: R<1>;
	let mut v1342: R<1>;
	'b5: {
		v24 = k;
		v34 = R([vdupq_n_u32(0); 1]);
		v37 = 0u32;
		v43 = 0i64;
		v59 = (l64(a0)[first(&v24) & 15] as u64);
		v61 = eq64(a0, splat64(v59 as u64));
		v62 = bic_r(v24, v61);
		v63 = (l64(a1)[first(&v24) & 15] as u64);
		v65 = eq64(a1, splat64(v63 as u64));
		v66 = bic_r(v24, v65);
		v67 = orr_r(v62, v66);
		v68 = (l64(a5)[first(&v24) & 15] as u64);
		v70 = eq64(a5, splat64(v68 as u64));
		v71 = bic_r(v24, v70);
		v72 = orr_r(v67, v71);
		v73 = any(&v72);
		if v73 {
			v75 = i809844974eacd83e(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v24, a0, a2);
			v77 = ceq_r(v75, splat(4294967295u32 as u32));
			v78 = and_r(v24, v77);
			v79 = bic_r(v24, v78);
			v80 = any(&v79);
			if v80 {
				v86 = add64(a0, splat64(176u64 as u64));
				v87 = lda_u32(v86, v79);
				v88 = id865d4f34f0c8584(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v79, a0, v87, a2, splat(0u32 as u32));
				v89 = lda_u32(v86, v79);
				v90 = id865d4f34f0c8584(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v79, a0, v89, a2, splat(1u32 as u32));
				v91 = lda_u32(v86, v79);
				v92 = id865d4f34f0c8584(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v79, a0, v91, a2, splat(2u32 as u32));
				v93 = id6c955fad6661798(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v79, a0, a1, v88, v90);
				v95 = lda_u32(add64(a1, splat64(436u64 as u64)), v79);
				v96 = cat_w(v95, R([vdupq_n_u32(0); 1]));
				v98 = lda_u32(add64(a1, splat64(432u64 as u64)), v79);
				v99 = cat_w(v98, R([vdupq_n_u32(0); 1]));
				v101 = lda_u32(add64(a1, splat64(440u64 as u64)), v79);
				v102 = cat_w(v101, R([vdupq_n_u32(0); 1]));
				v103 = fla((cx.fp as u64).wrapping_add(12544), 4);
				v104 = ic9baf0eed8a2313e(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v79, a0, v88, v90, splat(if true { u32::MAX } else { 0 }), splat64((0i64 as i64) as u64), splat64((0i64 as i64) as u64));
				{ let i = words1(iota(0)); stj_u32(v79, v104, |j| (((cx.fp as u64).wrapping_add(12544)).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
				(v108, v109, v110, v111, v112, v113, v114, v115) = (v79, splat64((0i64 as i64) as u64), splat64((0i64 as i64) as u64), splat(if true { u32::MAX } else { 0 }), splat(0u32 as u32), splat(4294967295u32 as u32), splat(0u32 as u32), splat(4294967295u32 as u32));
				'l6: loop {
					'b11: {
						v116 = any(&v108);
						if v116 {
							v154 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64).wrapping_add(12544)) as *const u32).add(16 * r))));
							v156 = cne_r(v154, splat(4294967295u32 as u32));
							v157 = and_r(v108, v156);
							v158 = any(&v157);
							if v158 {
								v161 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64).wrapping_add(12544)) as *const u32).add(16 * r))));
								v162 = add64(a0, splat64(180u64 as u64));
								v163 = lda_u32(v162, v157);
								v164 = id865d4f34f0c8584(Cx { fp: cx.fp.wrapping_add(28160), ..cx }, v157, a0, v163, v161, splat(2u32 as u32));
								v165 = bsl_w(v157, v164, v109);
								v166 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64).wrapping_add(12544)) as *const u32).add(16 * r))));
								v167 = lda_u32(v162, v157);
								v168 = id865d4f34f0c8584(Cx { fp: cx.fp.wrapping_add(28160), ..cx }, v157, a0, v167, v166, splat(3u32 as u32));
								v169 = bsl_w(v157, v168, v110);
								v170 = bsl_r(v157, splat(if false { u32::MAX } else { 0 }), v111);
								v171 = lda_u32(v162, v157);
								v172 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64).wrapping_add(12544)) as *const u32).add(16 * r))));
								v173 = id865d4f34f0c8584(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v157, a0, v171, v172, splat(4u32 as u32));
								v174 = i96648e0ebe123a3c(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v157, a1, v173);
								v176 = ceq_r(v174, R([vdupq_n_u32(0); 1]));
								v177 = and_r(v157, v176);
								v179 = bsl_r(v177, add_r(v112, splat(1u32 as u32)), v112);
								v180 = cgt_r(a3, splat(0u32 as u32));
								v183 = and_r(v180, ceq_r(v179, a3));
								v184 = and_r(v177, v183);
								v185 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64).wrapping_add(12544)) as *const u32).add(16 * r))));
								v186 = bsl_r(v184, v185, v113);
								v187 = bsl_r(v184, v114, v115);
								v189 = bsl_r(v157, add_r(v114, splat(1u32 as u32)), v114);
								v190 = bic_r(v157, v78);
								v191 = any(&v190);
								if v191 {
									v194 = ic9baf0eed8a2313e(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v190, a0, v88, v90, v170, v165, v169);
									{ let i = words1(iota(0)); stj_u32(v190, v194, |j| (((cx.fp as u64).wrapping_add(12544)).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
									(v108, v109, v110, v111, v112, v113, v114, v115) = (v190, v165, v169, v170, v179, v186, v189, v187);
									continue 'l6;
								} else {
									(v118, v119, v120, v121) = (v179, v187, v189, v186);
									break 'b11;
								}
							} else {
								(v118, v119, v120, v121) = (v112, v115, v114, v113);
								break 'b11;
							}
						} else {
							(v118, v119, v120, v121) = (v112, v115, v114, v113);
							break 'b11;
						}
					}
					'b18: {
						v122 = ceq_r(v93, R([vdupq_n_u32(0); 1]));
						v125 = and_r(v122, ceq_r(a3, add_r(v118, splat(1u32 as u32))));
						v126 = ((-1i64 as i32) as i64);
						v127 = i8e52061ce7b80010(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v79, a0, v88, v90, splat64(v126 as u64), splat64(v126 as u64));
						v130 = add64(a1, cat_w(add_r(a4, splat(0u32 as u32)), R([vdupq_n_u32(0); 1])));
						sta_u32(v130, v79, (lo::<1, 2>(v88)));
						v135 = add64(a1, cat_w(add_r(a4, splat(4u32 as u32)), R([vdupq_n_u32(0); 1])));
						sta_u32(v135, v79, (lo::<1, 2>(v90)));
						v140 = add64(a1, cat_w(add_r(a4, splat(8u32 as u32)), R([vdupq_n_u32(0); 1])));
						v141 = lo::<1, 2>(v92);
						sta_u32(v140, v79, v141);
						v145 = add64(a1, cat_w(add_r(a4, splat(12u32 as u32)), R([vdupq_n_u32(0); 1])));
						v146 = add64(a0, splat64(204u64 as u64));
						v147 = lda_u32(v146, v79);
						v149 = ceq_r(v147, splat(4294967295u32 as u32));
						v150 = and_r(v79, v149);
						v151 = bic_r(v79, v150);
						v152 = any(&v151);
						if v152 {
							'b19: {
								v198 = lda_u32(v146, v151);
								v199 = (words1(v198)[first(&v151) & 15] as u32);
								v200 = i76a222cd9d40d4e7(Cx { fp: cx.fp.wrapping_add(28672), ..cx }, v151, a0, v199, 0u32, v88);
								v202 = ceq_r(v200, splat(4294967295u32 as u32));
								v203 = bic_r(v151, v202);
								v204 = any(&v203);
								if v204 {
									v254 = lda_u32(v146, v203);
									v255 = id865d4f34f0c8584(Cx { fp: cx.fp.wrapping_add(28672), ..cx }, v203, a0, v254, v200, splat(1u32 as u32));
									v257 = bsl_r(v203, (lo::<1, 2>(v255)), splat(4294967295u32 as u32));
									v260 = v257;
									break 'b19;
								} else {
									v260 = splat(4294967295u32 as u32);
									break 'b19;
								}
							}
							v261 = bsl_r(v151, v260, splat(4294967295u32 as u32));
							v207 = v261;
							break 'b18;
						} else {
							v207 = splat(4294967295u32 as u32);
							break 'b18;
						}
					}
					'b23: {
						sta_u32(v145, v79, v207);
						sta_u32(add64(a1, cat_w(add_r(a4, splat(16u32 as u32)), R([vdupq_n_u32(0); 1]))), v79, v119);
						v215 = add64(a1, cat_w(add_r(a4, splat(20u32 as u32)), R([vdupq_n_u32(0); 1])));
						v216 = v93;
						v217 = bic_r(v79, v216);
						v218 = v125;
						v219 = bic_r(v217, v218);
						sta_u32(v215, v79, bsl_r(v217, bsl_r(v219, splat(1u32 as u32), splat(2u32 as u32)), splat(0u32 as u32)));
						v225 = add64(a1, cat_w(add_r(a4, splat(24u32 as u32)), R([vdupq_n_u32(0); 1])));
						v226 = bic_r(v79, v218);
						sta_u32(v225, v79, add_r(v120, bsl_r(v226, splat(0u32 as u32), splat(1u32 as u32))));
						v232 = add64(a1, cat_w(add_r(a4, splat(28u32 as u32)), R([vdupq_n_u32(0); 1])));
						sta_u32(v232, v79, splat(0u32 as u32));
						sta_u32(add64(a1, cat_w(add_r(a4, splat(32u32 as u32)), R([vdupq_n_u32(0); 1]))), v79, v127);
						sta_u32(add64(a1, cat_w(add_r(a4, splat(36u32 as u32)), R([vdupq_n_u32(0); 1]))), v79, a2);
						sta_u32(add64(a1, cat_w(add_r(a4, splat(40u32 as u32)), R([vdupq_n_u32(0); 1]))), v79, a3);
						sta_u32(add64(a1, cat_w(add_r(a4, splat(44u32 as u32)), R([vdupq_n_u32(0); 1]))), v79, splat(0u32 as u32));
						{ let i = words1(iota(0)); stj_u32(v79, splat(0u32 as u32), |j| (((cx.fp as u64).wrapping_add(12544)).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
						v251 = and_r(v79, v218);
						v252 = any(&v251);
						if v252 {
							sta_u32(add64(a1, cat_w(add_r(a4, splat(48u32 as u32)), R([vdupq_n_u32(0); 1]))), v251, splat(7u32 as u32));
							sta_u32(add64(a1, cat_w(add_r(a4, splat(52u32 as u32)), R([vdupq_n_u32(0); 1]))), v251, v141);
							sta_u32(add64(a1, cat_w(add_r(a4, splat(56u32 as u32)), R([vdupq_n_u32(0); 1]))), v251, v127);
							sta_u32(add64(a1, cat_w(add_r(a4, splat(60u32 as u32)), R([vdupq_n_u32(0); 1]))), v251, splat(511u32 as u32));
							sta_u32(add64(a1, cat_w(add_r(a4, splat(64u32 as u32)), R([vdupq_n_u32(0); 1]))), v251, splat(4294967295u32 as u32));
							sta_u32(add64(a1, cat_w(add_r(a4, splat(68u32 as u32)), R([vdupq_n_u32(0); 1]))), v251, splat(4294967295u32 as u32));
							sta_u32(add64(a1, cat_w(add_r(a4, splat(72u32 as u32)), R([vdupq_n_u32(0); 1]))), v251, splat(0u32 as u32));
							(v300, v301, v302, v303, v304) = (v251, 0u32, splat(0u32 as u32), v78, splat(0u32 as u32));
							'l22: loop {
								'b30: {
									v305 = any(&v300);
									if v305 {
										v314 = clt_r(splat(v301 as u32), v127);
										v315 = and_r(v300, v314);
										v316 = any(&v315);
										if v316 {
											'b40: {
												v320 = ib72dab857cc60ed3(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v315, a0, v88, v90, splat64(v126 as u64), splat64(v126 as u64), splat64(((v301 as i64)) as u64));
												v322 = ceq_r(v320, splat(4294967295u32 as u32));
												v323 = and_r(v315, v322);
												v324 = bsl_r(v323, splat(8u32 as u32), v302);
												v325 = orr_r(v303, v323);
												v326 = bic_r(v315, v325);
												v327 = any(&v326);
												if v327 {
													'b46: {
														v330 = cat_w(v320, R([vdupq_n_u32(0); 1]));
														v331 = fla((cx.fp as u64).wrapping_add(14080), 8);
														v332 = i34dbff918d7ddb4a(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v326, a0, v88, v330, v331);
														v334 = 20u32.wrapping_add(4u32.wrapping_mul(v301));
														v338 = add64(a1, cat_w(add_r(a4, splat(4u32.wrapping_mul(v334) as u32)), R([vdupq_n_u32(0); 1])));
														sta_u32(v338, v326, splat(0u32 as u32));
														v341 = ceq_r(v332, splat(1u32 as u32));
														v342 = and_r(v326, v341);
														v343 = bic_r(v326, v341);
														v344 = any(&v342);
														if v344 {
															v353 = ld64n((cx.fp as u64).wrapping_add(14080) as u64);
															v354 = i14f37b582d2034fc(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v342, a1, a4, splat(v334 as u32), v353);
															v356 = cne_r(v354, splat(4294967295u32 as u32));
															v357 = and_r(v342, v356);
															v358 = bic_r(v342, v356);
															v359 = bsl_r(v357, splat(3u32 as u32), v332);
															v365 = lda_u32(add64(a1, cat_w(add_r(a4, mul_r(splat(4u32 as u32), add_r(v354, splat(1u32 as u32)))), R([vdupq_n_u32(0); 1]))), v357);
															v366 = bsl_r(v357, v365, splat(0u32 as u32));
															v367 = any(&v358);
															if v367 {
																v388 = bsl_r(v358, splat(((65024u32 | v301.wrapping_shl(16u32 as u32))) as u32), v366);
																(v370, v371) = (v359, v388);
																break 'b46;
															} else {
																(v370, v371) = (v359, v366);
																break 'b46;
															}
														} else {
															(v370, v371) = (v332, splat(0u32 as u32));
															break 'b46;
														}
													}
													v373 = ceq_r(v370, splat(6u32 as u32));
													v374 = and_r(v343, v373);
													v375 = bic_r(v343, v373);
													v376 = bsl_r(v374, splat(6u32 as u32), v324);
													v377 = orr_r(v325, v374);
													v379 = ceq_r(v370, splat(0u32 as u32));
													v380 = and_r(v375, v379);
													v381 = bsl_r(v380, splat(8u32 as u32), v376);
													v382 = orr_r(v377, v380);
													v383 = bic_r(v326, v382);
													v384 = any(&v383);
													if v384 {
														v391 = ceq_r(v370, splat(4u32 as u32));
														v394 = orr_r(v391, ceq_r(v370, splat(5u32 as u32)));
														v395 = and_r(v383, v394);
														v398 = bsl_r(v395, orr_r(v304, splat(1u32.wrapping_shl(v301 as u32) as u32)), v304);
														sta_u32(v338, v383, v370);
														sta_u32(add64(a1, cat_w(add_r(a4, splat(4u32.wrapping_mul(v334.wrapping_add(1u32)) as u32)), R([vdupq_n_u32(0); 1]))), v383, v371);
														v410 = add64(a1, cat_w(add_r(a4, splat(4u32.wrapping_mul(v334.wrapping_add(2u32)) as u32)), R([vdupq_n_u32(0); 1])));
														v411 = ld64n((cx.fp as u64).wrapping_add(14080) as u64);
														sta_u32(v410, v383, (lo::<1, 2>(v411)));
														v418 = add64(a1, cat_w(add_r(a4, splat(4u32.wrapping_mul(v334.wrapping_add(3u32)) as u32)), R([vdupq_n_u32(0); 1])));
														v419 = ld64n((cx.fp as u64).wrapping_add(14080) as u64);
														sta_u32(v418, v383, (lo::<1, 2>(shr64(v419, (32u64 as u32) % 64))));
														(v347, v348, v349) = (v382, v381, v398);
														break 'b40;
													} else {
														(v347, v348, v349) = (v382, v381, v304);
														break 'b40;
													}
												} else {
													(v347, v348, v349) = (v325, v324, v304);
													break 'b40;
												}
											}
											v350 = bic_r(v315, v347);
											v351 = any(&v350);
											if v351 {
												v426 = v301.wrapping_add(1u32);
												(v300, v301, v302, v303, v304) = (v350, v426, v348, v347, v349);
												continue 'l22;
											} else {
												(v307, v308, v309) = (v347, v349, v348);
												break 'b30;
											}
										} else {
											(v307, v308, v309) = (v303, v304, v302);
											break 'b30;
										}
									} else {
										(v307, v308, v309) = (v303, v304, v302);
										break 'b30;
									}
								}
								v310 = bic_r(v251, v307);
								v311 = any(&v310);
								if v311 {
									sta_u32(add64(a1, cat_w(add_r(a4, splat(76u32 as u32)), R([vdupq_n_u32(0); 1]))), v310, v308);
									v436 = bsl_r(v310, add_r(splat(12u32 as u32), add_r(splat(8u32 as u32), mul_r(splat(4u32 as u32), v127))), splat(12u32 as u32));
									{ let i = words1(iota(0)); stj_u32(v310, splat(1u32 as u32), |j| (((cx.fp as u64).wrapping_add(12544)).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
									v438 = bsl_r(v310, splat(if false { u32::MAX } else { 0 }), splat(if true { u32::MAX } else { 0 }));
									(v293, v294, v295, v296) = (v307, v436, v309, v438);
									break 'b23;
								} else {
									(v293, v294, v295, v296) = (v307, splat(12u32 as u32), v309, splat(if true { u32::MAX } else { 0 }));
									break 'b23;
								}
							}
						} else {
							(v293, v294, v295, v296) = (v78, splat(12u32 as u32), splat(0u32 as u32), splat(if true { u32::MAX } else { 0 }));
							break 'b23;
						}
					}
					v297 = bic_r(v79, v293);
					v298 = any(&v297);
					if v298 {
						(v443, v444, v445, v446, v447, v448, v449, v450, v451) = (v297, 0u32, splat64(0u64 as u64), v294, v293, v295, splat(v37 as u32), splat(v37 as u32), v296);
						'l31: loop {
							'b43: {
								v452 = any(&v443);
								if v452 {
									v461 = clt_r(splat(v444 as u32), v120);
									v462 = and_r(v443, v461);
									v463 = any(&v462);
									if v463 {
										'b55: {
											v466 = (v444 == 0u32);
											if v466 {
												v470 = bsl_r(v462, cne_r(v121, splat(4294967295u32 as u32)), splat(if v466 { u32::MAX } else { 0 }));
												v473 = v470;
												break 'b55;
											} else {
												v473 = splat(if v466 { u32::MAX } else { 0 });
												break 'b55;
											}
										}
										'b63: {
											v474 = v473;
											v475 = and_r(v462, v474);
											v476 = bic_r(v462, v474);
											v477 = bsl_r(v475, v119, splat(4294967295u32 as u32));
											v478 = any(&v476);
											if v478 {
												'b66: {
													v480 = (v444 > 0u32);
													if v480 {
														v505 = splat(if v480 { u32::MAX } else { 0 });
														break 'b66;
													} else {
														v503 = bsl_r(v476, cne_r(v121, splat(4294967295u32 as u32)), splat(if v480 { u32::MAX } else { 0 }));
														v505 = v503;
														break 'b66;
													}
												}
												v506 = orr_r(v505, v125);
												(v508, v509, v510) = (v476, 0u32, v477);
												'l70: loop {
													'b83: {
														v511 = any(&v508);
														if v511 {
															v517 = clt_r(splat(v509 as u32), v120);
															v521 = and_r(and_r(v517, ceq_r(v510, splat(4294967295u32 as u32))), v506);
															v522 = and_r(v508, v521);
															v523 = any(&v522);
															if v523 {
																'b99: {
																	v526 = (v509 as u64);
																	v529 = eq64(and_r(shr64(v445, (v526 as u32) % 64), splat64(1u64 as u64)), splat64(0u64 as u64));
																	v530 = v529;
																	v531 = and_r(v522, v530);
																	v532 = any(&v531);
																	if v532 {
																		'b108: {
																			v535 = cne_r(a7, splat(4294967295u32 as u32));
																			v538 = and_r(v535, splat(if ((v509 < 64u32)) { u32::MAX } else { 0 }));
																			v539 = and_r(v531, v538);
																			v540 = bic_r(v531, v538);
																			v545 = lda_u32(add64(a5, cat_w(add_r(a7, splat(4u32.wrapping_mul(v509) as u32)), R([vdupq_n_u32(0); 1]))), v539);
																			v546 = any(&v540);
																			if v546 {
																				v556 = i3062d5e6fc5ef634(Cx { fp: cx.fp.wrapping_add(29184), ..cx }, v540, a0, v88, v90, splat(v509 as u32));
																				v557 = bsl_r(v540, v556, v545);
																				v560 = v557;
																				break 'b108;
																			} else {
																				v560 = v545;
																				break 'b108;
																			}
																		}
																		v561 = i4a70035768ed389b(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v531, a0, a1, a4, v446, v88, v90, v560, v93, v125, v92);
																		v562 = bsl_r(v531, v561, v529);
																		v549 = v562;
																		break 'b99;
																	} else {
																		v549 = v529;
																		break 'b99;
																	}
																}
																v550 = v549;
																v551 = and_r(v522, v550);
																v552 = bsl_r(v551, splat(v509 as u32), v510);
																v553 = bic_r(v522, v447);
																v554 = any(&v553);
																if v554 {
																	v564 = v509.wrapping_add(1u32);
																	(v508, v509, v510) = (v553, v564, v552);
																	continue 'l70;
																} else {
																	v513 = v552;
																	break 'b83;
																}
															} else {
																v513 = v510;
																break 'b83;
															}
														} else {
															v513 = v510;
															break 'b83;
														}
													}
													v514 = bic_r(v476, v447);
													v515 = cne_r(v513, splat(4294967295u32 as u32));
													(v567, v568, v569) = (v514, 0u32, v513);
													'l91: loop {
														'b113: {
															v570 = any(&v567);
															if v570 {
																v581 = clt_r(splat(v568 as u32), v120);
																v584 = and_r(v581, ceq_r(v569, splat(4294967295u32 as u32)));
																v585 = and_r(v567, v584);
																v586 = any(&v585);
																if v586 {
																	v589 = (v568 as u64);
																	v593 = eq64(and_r(shr64(v445, (v589 as u32) % 64), splat64(1u64 as u64)), splat64(0u64 as u64));
																	v594 = and_r(v585, v593);
																	v595 = bsl_r(v594, splat(v568 as u32), v569);
																	v596 = bic_r(v585, v447);
																	v597 = any(&v596);
																	if v597 {
																		v600 = v568.wrapping_add(1u32);
																		(v567, v568, v569) = (v596, v600, v595);
																		continue 'l91;
																	} else {
																		v572 = v595;
																		break 'b113;
																	}
																} else {
																	v572 = v569;
																	break 'b113;
																}
															} else {
																v572 = v569;
																break 'b113;
															}
														}
														v574 = and_r(cne_r(v572, splat(4294967295u32 as u32)), splat(if a8 { u32::MAX } else { 0 }));
														v577 = and_r(v574, ceq_r(v515, R([vdupq_n_u32(0); 1])));
														v578 = and_r(v514, v577);
														v579 = any(&v578);
														if v579 {
															'b128: {
																v603 = add64(a0, splat64(180u64 as u64));
																v604 = lda_u32(v603, v578);
																v605 = cne_r(a7, splat(4294967295u32 as u32));
																v608 = and_r(v605, clt_r(v572, splat(64u32 as u32)));
																v609 = and_r(v578, v608);
																v610 = bic_r(v578, v608);
																v615 = lda_u32(add64(a5, cat_w(add_r(a7, mul_r(splat(4u32 as u32), v572)), R([vdupq_n_u32(0); 1]))), v609);
																v616 = any(&v610);
																if v616 {
																	v619 = i3062d5e6fc5ef634(Cx { fp: cx.fp.wrapping_add(29184), ..cx }, v610, a0, v88, v90, v572);
																	v620 = bsl_r(v610, v619, v615);
																	v623 = v620;
																	break 'b128;
																} else {
																	v623 = v615;
																	break 'b128;
																}
															}
															v624 = id865d4f34f0c8584(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v578, a0, v604, v623, splat(4u32 as u32));
															v625 = ne64(v624, v96);
															v627 = and_r(v625, ne64(v624, v99));
															v630 = and_r(v627, ne64(v624, v102));
															v631 = and_r(v578, v630);
															v632 = any(&v631);
															if v632 {
																v634 = bsl_r(v631, splat(4294967295u32 as u32), v572);
																(v637, v638, v639) = (v631, 0u32, v634);
																'l138: loop {
																	v640 = any(&v637);
																	if v640 {
																		'b156: {
																			v642 = (v638 < 64u32);
																			if v642 {
																				v646 = bsl_r(v637, ceq_r(v639, splat(4294967295u32 as u32)), splat(if v642 { u32::MAX } else { 0 }));
																				v649 = v646;
																				break 'b156;
																			} else {
																				v649 = splat(if v642 { u32::MAX } else { 0 });
																				break 'b156;
																			}
																		}
																		v650 = v649;
																		v651 = and_r(v637, v650);
																		v652 = any(&v651);
																		if v652 {
																			'b175: {
																				v657 = lda_u8(add64(a5, cat_w(add_r(a6, splat(v638 as u32)), R([vdupq_n_u32(0); 1]))), v651);
																				v658 = v657;
																				v659 = clt_r(v658, v120);
																				v660 = v659;
																				v661 = and_r(v651, v660);
																				v662 = bic_r(v651, v660);
																				v663 = any(&v661);
																				if v663 {
																					'b181: {
																						v666 = lda_u32(v603, v661);
																						v669 = and_r(v605, clt_r(v658, splat(64u32 as u32)));
																						v670 = and_r(v661, v669);
																						v671 = bic_r(v661, v669);
																						v676 = lda_u32(add64(a5, cat_w(add_r(a7, mul_r(splat(4u32 as u32), v658)), R([vdupq_n_u32(0); 1]))), v670);
																						v677 = any(&v671);
																						if v677 {
																							v699 = i3062d5e6fc5ef634(Cx { fp: cx.fp.wrapping_add(29184), ..cx }, v671, a0, v88, v90, v658);
																							v700 = bsl_r(v671, v699, v676);
																							v703 = v700;
																							break 'b181;
																						} else {
																							v703 = v676;
																							break 'b181;
																						}
																					}
																					v704 = id865d4f34f0c8584(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v661, a0, v666, v703, splat(4u32 as u32));
																					v680 = v704;
																					break 'b175;
																				} else {
																					v680 = splat64(v43 as u64);
																					break 'b175;
																				}
																			}
																			v681 = bsl_w(v662, v96, v680);
																			v686 = and_r(v659, eq64(and_r(shrv64(v445, and_r(lo::<1, 2>(cat_w(v657, R([vdupq_n_u32(0); 1]))), splat(63))), splat64(1u64 as u64)), splat64(0u64 as u64)));
																			v688 = and_r(v686, ne64(v681, v96));
																			v690 = and_r(v688, ne64(v681, v99));
																			v693 = and_r(v690, ne64(v681, v102));
																			v694 = and_r(v651, v693);
																			v695 = bsl_r(v694, v658, v639);
																			v696 = bic_r(v651, v447);
																			v697 = any(&v696);
																			if v697 {
																				v706 = v638.wrapping_add(1u32);
																				(v637, v638, v639) = (v696, v706, v695);
																				continue 'l138;
																			} else {
																				v483 = v695;
																				break 'b63;
																			}
																		} else {
																			v483 = v639;
																			break 'b63;
																		}
																	} else {
																		v483 = v639;
																		break 'b63;
																	}
																}
															} else {
																v483 = v572;
																break 'b63;
															}
														} else {
															v483 = v572;
															break 'b63;
														}
													}
												}
											} else {
												v483 = v477;
												break 'b63;
											}
										}
										'b71: {
											v487 = bsl_w(v462, orr_r(v445, shlv64(splat64(1u64 as u64), and_r(lo::<1, 2>(cat_w(v483, R([vdupq_n_u32(0); 1]))), splat(63)))), v445);
											v488 = cne_r(a7, splat(4294967295u32 as u32));
											v491 = and_r(v488, clt_r(v483, splat(64u32 as u32)));
											v492 = and_r(v462, v491);
											v493 = bic_r(v462, v491);
											v498 = lda_u32(add64(a5, cat_w(add_r(a7, mul_r(splat(4u32 as u32), v483)), R([vdupq_n_u32(0); 1]))), v492);
											v499 = any(&v493);
											if v499 {
												v709 = i3062d5e6fc5ef634(Cx { fp: cx.fp.wrapping_add(29184), ..cx }, v493, a0, v88, v90, v483);
												v710 = bsl_r(v493, v709, v498);
												v713 = v710;
												break 'b71;
											} else {
												v713 = v498;
												break 'b71;
											}
										}
										'b84: {
											v714 = fla((cx.fp as u64).wrapping_add(14080), 8);
											v715 = add64(a0, splat64(180u64 as u64));
											v716 = lda_u32(v715, v462);
											v717 = id865d4f34f0c8584(Cx { fp: cx.fp.wrapping_add(28160), ..cx }, v462, a0, v716, v713, splat(2u32 as u32));
											{ let i = words1(iota(0)); stj_u64(v462, v717, |j| (((cx.fp as u64).wrapping_add(14080)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
											v719 = lda_u32(v715, v462);
											v720 = id865d4f34f0c8584(Cx { fp: cx.fp.wrapping_add(28160), ..cx }, v462, a0, v719, v713, splat(3u32 as u32));
											v721 = lda_u32(v715, v462);
											v722 = id865d4f34f0c8584(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v462, a0, v721, v713, splat(4u32 as u32));
											v723 = lda_u32(v715, v462);
											v724 = id865d4f34f0c8584(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v462, a0, v723, v713, splat(5u32 as u32));
											v725 = ld64n((cx.fp as u64).wrapping_add(14080) as u64);
											v726 = i8e52061ce7b80010(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v462, a0, v88, v90, v725, v720);
											v728 = eq64(v722, v102);
											v729 = and_r(v462, v728);
											v730 = any(&v729);
											if v730 {
												v732 = fla((cx.fp as u64).wrapping_add(15360), 4);
												{ let i = words1(iota(0)); stj_u32(v729, v446, |j| (((cx.fp as u64).wrapping_add(15360)).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
												v734 = ibc78ca6a8bde243f(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v729, a0, a1, a4, v446, v88, v90, v713, v103, v732);
												v736 = cne_r(v734, splat(0u32 as u32));
												v737 = and_r(v729, v736);
												v738 = bsl_r(v737, v734, v448);
												v739 = orr_r(v447, v737);
												v740 = bic_r(v729, v739);
												v741 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64).wrapping_add(15360)) as *const u32).add(16 * r))));
												v742 = bsl_r(v740, v741, v446);
												(v745, v746, v747, v748) = (v740, v739, v742, v738);
												break 'b84;
											} else {
												(v745, v746, v747, v748) = (v34, v447, v446, v448);
												break 'b84;
											}
										}
										'b104: {
											v749 = bic_r(v462, v745);
											v750 = bic_r(v749, v746);
											v751 = any(&v750);
											if v751 {
												'b114: {
													if v466 {
														v765 = bsl_r(v750, cne_r(v121, splat(4294967295u32 as u32)), splat(if v466 { u32::MAX } else { 0 }));
														v768 = v765;
														break 'b114;
													} else {
														v768 = splat(if v466 { u32::MAX } else { 0 });
														break 'b114;
													}
												}
												v769 = ceq_r(v121, splat(4294967295u32 as u32));
												v770 = eq64(v722, v96);
												v772 = orr_r(v769, v770);
												v773 = bic_r(v750, v772);
												v774 = v768;
												v775 = bic_r(v773, v774);
												v777 = clt_r(v483, v119);
												v778 = bic_r(v775, v777);
												v781 = bsl_r(v773, bsl_r(v775, bsl_r(v778, splat(3u32 as u32), splat(4u32 as u32)), splat(2u32 as u32)), splat(0u32 as u32));
												(v783, v784, v785, v786, v787, v788, v789) = (v750, 0u32, v748, v746, splat(if false { u32::MAX } else { 0 }), splat(if false { u32::MAX } else { 0 }), v449);
												'l123: loop {
													'b131: {
														v790 = any(&v783);
														if v790 {
															v801 = clt_r(splat(v784 as u32), v726);
															v802 = and_r(v783, v801);
															v803 = any(&v802);
															if v803 {
																'b141: {
																	v806 = ld64n((cx.fp as u64).wrapping_add(14080) as u64);
																	v808 = ib72dab857cc60ed3(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v802, a0, v88, v90, v806, v720, splat64(((v784 as i64)) as u64));
																	v810 = ceq_r(v808, splat(4294967295u32 as u32));
																	v811 = and_r(v802, v810);
																	v812 = bsl_r(v811, splat(8u32 as u32), v785);
																	v813 = orr_r(v786, v811);
																	v814 = bic_r(v802, v813);
																	v815 = any(&v814);
																	if v815 {
																		v818 = cat_w(v808, R([vdupq_n_u32(0); 1]));
																		v819 = fla((cx.fp as u64).wrapping_add(16896), 8);
																		v820 = i34dbff918d7ddb4a(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v814, a0, v88, v818, v819);
																		v822 = ceq_r(v820, splat(0u32 as u32));
																		v823 = and_r(v814, v822);
																		v824 = bsl_r(v823, splat(8u32 as u32), v812);
																		v825 = orr_r(v813, v823);
																		v826 = bic_r(v814, v825);
																		v827 = any(&v826);
																		if v827 {
																			'b153: {
																				v837 = ceq_r(v820, splat(1u32 as u32));
																				v838 = v837;
																				v839 = and_r(v826, v838);
																				v840 = any(&v839);
																				if v840 {
																					v843 = ld64n((cx.fp as u64).wrapping_add(16896) as u64);
																					v844 = i14f37b582d2034fc(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v839, a1, a4, v747, v843);
																					v846 = bsl_r(v839, ceq_r(v844, splat(4294967295u32 as u32)), v837);
																					v849 = v846;
																					break 'b153;
																				} else {
																					v849 = v837;
																					break 'b153;
																				}
																			}
																			v850 = v849;
																			v851 = and_r(v826, v850);
																			v852 = bsl_r(v851, splat(if true { u32::MAX } else { 0 }), v787);
																			v854 = ceq_r(v820, splat(6u32 as u32));
																			v855 = and_r(v826, v854);
																			v856 = bsl_r(v855, splat(if true { u32::MAX } else { 0 }), v788);
																			(v830, v831, v832, v833) = (v825, v824, v852, v856);
																			break 'b141;
																		} else {
																			(v830, v831, v832, v833) = (v825, v824, v787, v788);
																			break 'b141;
																		}
																	} else {
																		(v830, v831, v832, v833) = (v813, v812, v787, v788);
																		break 'b141;
																	}
																}
																v834 = bic_r(v802, v830);
																v835 = any(&v834);
																if v835 {
																	v858 = v784.wrapping_add(1u32);
																	(v783, v784, v785, v786, v787, v788, v789) = (v834, v858, v831, v830, v832, v833, v808);
																	continue 'l123;
																} else {
																	(v792, v793, v794, v795, v796) = (v830, v831, v832, v833, v808);
																	break 'b131;
																}
															} else {
																(v792, v793, v794, v795, v796) = (v786, v785, v787, v788, v789);
																break 'b131;
															}
														} else {
															(v792, v793, v794, v795, v796) = (v786, v785, v787, v788, v789);
															break 'b131;
														}
													}
													v797 = bic_r(v750, v792);
													v798 = any(&v797);
													if v798 {
														'b150: {
															v861 = v770;
															v862 = bic_r(v797, v861);
															v863 = any(&v862);
															if v863 {
																v866 = ib6f9c133e7beed22(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v862, a1, v724, v726);
																v867 = bsl_r(v862, v866, splat(4294967295u32 as u32));
																v870 = v867;
																break 'b150;
															} else {
																v870 = splat(4294967295u32 as u32);
																break 'b150;
															}
														}
														'b158: {
															v871 = and_r(v797, v861);
															v872 = any(&v871);
															if v872 {
																(v881, v882, v883) = (v871, 0u32, splat(4294967295u32 as u32));
																'l157: loop {
																	'b169: {
																		v884 = any(&v881);
																		if v884 {
																			'b176: {
																				v905 = (v882 < 6u32);
																				if v905 {
																					v909 = bsl_r(v881, ceq_r(v883, splat(4294967295u32 as u32)), splat(if v905 { u32::MAX } else { 0 }));
																					v912 = v909;
																					break 'b176;
																				} else {
																					v912 = splat(if v905 { u32::MAX } else { 0 });
																					break 'b176;
																				}
																			}
																			v913 = v912;
																			v914 = and_r(v881, v913);
																			v915 = any(&v914);
																			if v915 {
																				'b199: {
																					v921 = add64(a1, splat64(((320u32.wrapping_add(4u32.wrapping_mul(7u32.wrapping_add(v882))) as u64)) as u64));
																					v922 = lda_u32(v921, v914);
																					v924 = ne64(cat_w(v922, R([vdupq_n_u32(0); 1])), splat64((0i64 as i64) as u64));
																					v925 = v924;
																					v926 = and_r(v914, v925);
																					v927 = any(&v926);
																					if v927 {
																						v930 = lda_u32(v921, v926);
																						v933 = bsl_r(v926, eq64(cat_w(v930, R([vdupq_n_u32(0); 1])), v724), v924);
																						v936 = v933;
																						break 'b199;
																					} else {
																						v936 = v924;
																						break 'b199;
																					}
																				}
																				v937 = v936;
																				v938 = and_r(v914, v937);
																				v939 = bsl_r(v938, splat(v882 as u32), v883);
																				v940 = bic_r(v914, v792);
																				v941 = any(&v940);
																				if v941 {
																					v943 = v882.wrapping_add(1u32);
																					(v881, v882, v883) = (v940, v943, v939);
																					continue 'l157;
																				} else {
																					v886 = v939;
																					break 'b169;
																				}
																			} else {
																				v886 = v883;
																				break 'b169;
																			}
																		} else {
																			v886 = v883;
																			break 'b169;
																		}
																	}
																	v887 = bic_r(v871, v792);
																	v889 = ceq_r(v886, splat(4294967295u32 as u32));
																	v890 = and_r(v887, v889);
																	v891 = bsl_r(v890, splat(7u32 as u32), v793);
																	v892 = orr_r(v792, v890);
																	v893 = bic_r(v887, v745);
																	v894 = bic_r(v893, v892);
																	v896 = orr_r(v794, v795);
																	v897 = and_r(v894, v896);
																	v898 = bsl_r(v897, splat(5u32 as u32), v891);
																	v899 = orr_r(v892, v897);
																	v900 = bic_r(v894, v745);
																	v901 = bic_r(v900, v899);
																	v902 = bsl_r(v901, splat(5u32 as u32), v796);
																	v903 = bsl_r(v901, v886, v450);
																	(v876, v877, v878, v879) = (v898, v899, v902, v903);
																	break 'b158;
																}
															} else {
																(v876, v877, v878, v879) = (v793, v792, v796, v450);
																break 'b158;
															}
														}
														'b172: {
															if v863 {
																v947 = eq64(v722, v99);
																v948 = and_r(v862, v947);
																v949 = bic_r(v862, v947);
																v952 = and_r(ceq_r(v768, R([vdupq_n_u32(0); 1])), v794);
																v953 = and_r(v948, v952);
																v954 = bsl_r(v953, splat(4u32 as u32), v876);
																v955 = orr_r(v877, v953);
																v956 = bic_r(v948, v745);
																v957 = bic_r(v956, v955);
																v958 = bic_r(v957, v774);
																v960 = bsl_r(v957, bsl_r(v958, splat(4u32 as u32), splat(1u32 as u32)), v878);
																v962 = ceq_r(v870, splat(4294967295u32 as u32));
																v963 = bic_r(v957, v962);
																v965 = bsl_r(v957, bsl_r(v963, v870, splat(255u32 as u32)), v879);
																v966 = bsl_r(v957, splat(1u32 as u32), splat(0u32 as u32));
																v967 = any(&v949);
																if v967 {
																	'b188: {
																		v979 = and_r(v795, v122);
																		v982 = orr_r(v794, and_r(v979, ceq_r(v125, R([vdupq_n_u32(0); 1]))));
																		v983 = v982;
																		v984 = bic_r(v949, v983);
																		v985 = any(&v984);
																		if v985 {
																			'b195: {
																				v988 = v122;
																				v989 = and_r(v984, v988);
																				v990 = any(&v989);
																				if v990 {
																					'b200: {
																						v1007 = eq64(v724, v92);
																						v1008 = v1007;
																						v1009 = bic_r(v989, v1008);
																						v1010 = any(&v1009);
																						if v1010 {
																							v1016 = i2ac3e7c9c42b55a2(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v1009, a0, v724);
																							v1017 = bsl_r(v1009, v1016, v1007);
																							v1020 = v1017;
																							break 'b200;
																						} else {
																							v1020 = v1007;
																							break 'b200;
																						}
																					}
																					v1021 = bsl_r(v989, v1020, v122);
																					v1013 = v1021;
																					break 'b195;
																				} else {
																					v1013 = v122;
																					break 'b195;
																				}
																			}
																			v1014 = bsl_r(v984, v1013, v982);
																			v993 = v1014;
																			break 'b188;
																		} else {
																			v993 = v982;
																			break 'b188;
																		}
																	}
																	v996 = orr_r(v768, and_r(v993, v451));
																	v997 = bic_r(v949, v996);
																	v998 = v993;
																	v999 = bic_r(v997, v998);
																	v1002 = bsl_r(v949, bsl_r(v997, bsl_r(v999, splat(3u32 as u32), splat(2u32 as u32)), splat(1u32 as u32)), v960);
																	v1003 = bic_r(v949, v962);
																	v1005 = bsl_r(v949, bsl_r(v1003, v870, splat(255u32 as u32)), v965);
																	(v970, v971, v972, v973, v974) = (v955, v1002, v1005, v966, v954);
																	break 'b172;
																} else {
																	(v970, v971, v972, v973, v974) = (v955, v960, v965, v966, v954);
																	break 'b172;
																}
															} else {
																(v970, v971, v972, v973, v974) = (v877, v878, v879, splat(0u32 as u32), v876);
																break 'b172;
															}
														}
														v975 = bic_r(v797, v745);
														v976 = bic_r(v975, v970);
														v977 = any(&v976);
														if v977 {
															'b198: {
																v1023 = ceq_r(v971, splat(1u32 as u32));
																v1026 = orr_r(v1023, ceq_r(v971, splat(2u32 as u32)));
																v1027 = and_r(v976, v1026);
																v1028 = any(&v1027);
																if v1028 {
																	'b201: {
																		v1032 = ceq_r(v870, splat(4294967295u32 as u32));
																		v1033 = bic_r(v1027, v1032);
																		v1034 = any(&v1033);
																		if v1034 {
																			v1090 = ceq_r(v870, splat(2u32 as u32));
																			v1091 = bic_r(v1033, v1090);
																			v1093 = ceq_r(v870, splat(3u32 as u32));
																			v1094 = bic_r(v1091, v1093);
																			v1096 = ceq_r(v870, splat(6u32 as u32));
																			v1097 = bic_r(v1094, v1096);
																			v1101 = bsl_r(v1033, bsl_r(v1091, bsl_r(v1094, bsl_r(v1097, splat(1u32 as u32), splat(4294967295u32 as u32)), splat(2u32 as u32)), splat(3u32 as u32)), splat(4294967295u32 as u32));
																			v1104 = v1101;
																			break 'b201;
																		} else {
																			v1104 = splat(4294967295u32 as u32);
																			break 'b201;
																		}
																	}
																	'b211: {
																		v1106 = cne_r(v1104, splat(4294967295u32 as u32));
																		v1107 = and_r(v1027, v1106);
																		v1108 = any(&v1107);
																		if v1108 {
																			'b215: {
																				v1110 = ld64n((cx.fp as u64).wrapping_add(14080) as u64);
																				v1112 = ib72dab857cc60ed3(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v1107, a0, v88, v90, v1110, v720, cat_w(v1104, R([vdupq_n_u32(0); 1])));
																				v1113 = cne_r(v1112, splat(4294967295u32 as u32));
																				v1114 = v1113;
																				v1115 = and_r(v1107, v1114);
																				v1116 = any(&v1115);
																				if v1116 {
																					v1126 = cat_w(v1112, R([vdupq_n_u32(0); 1]));
																					v1127 = fla((cx.fp as u64).wrapping_add(18688), 8);
																					v1128 = i34dbff918d7ddb4a(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v1115, a0, v88, v1126, v1127);
																					v1130 = bsl_r(v1115, ceq_r(v1128, splat(1u32 as u32)), v1113);
																					v1133 = v1130;
																					break 'b215;
																				} else {
																					v1133 = v1113;
																					break 'b215;
																				}
																			}
																			v1134 = v1133;
																			v1135 = and_r(v1107, v1134);
																			v1136 = any(&v1135);
																			if v1136 {
																				v1138 = fla((cx.fp as u64).wrapping_add(18688), 8);
																				v1139 = ld64n((cx.fp as u64).wrapping_add(18688) as u64);
																				v1140 = i14f37b582d2034fc(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v1135, a1, a4, v747, v1139);
																				v1142 = cne_r(v1140, splat(4294967295u32 as u32));
																				v1143 = and_r(v1135, v1142);
																				v1144 = any(&v1143);
																				if v1144 {
																					'b236: {
																						v1152 = lda_u32(add64(a1, cat_w(add_r(a4, mul_r(splat(4u32 as u32), add_r(v1140, splat(1u32 as u32)))), R([vdupq_n_u32(0); 1]))), v1143);
																						v1154 = and_r(R(core::array::from_fn(|r| vshlq_u32(v1152.0[r], vdupq_n_s32(-(((8u32 as u32) % 32) as i32))))), splat(255u32 as u32));
																						v1155 = clt_r(v1154, splat(6u32 as u32));
																						v1156 = v1155;
																						v1157 = and_r(v1143, v1156);
																						v1158 = any(&v1157);
																						if v1158 {
																							v1162 = and_r(R(core::array::from_fn(|r| vshlq_u32(v1152.0[r], vdupq_n_s32(-(((16u32 as u32) % 32) as i32))))), splat(255u32 as u32));
																							v1164 = ceq_r(v1154, splat(2u32 as u32));
																							v1165 = bic_r(v1157, v1164);
																							v1167 = ceq_r(v1154, splat(3u32 as u32));
																							v1168 = bic_r(v1165, v1167);
																							v1170 = ceq_r(v1154, splat(6u32 as u32));
																							v1171 = bic_r(v1168, v1170);
																							v1176 = bsl_r(v1157, ceq_r(v1162, bsl_r(v1165, bsl_r(v1168, bsl_r(v1171, splat(1u32 as u32), splat(4294967295u32 as u32)), splat(2u32 as u32)), splat(3u32 as u32))), v1155);
																							v1179 = v1176;
																							break 'b236;
																						} else {
																							v1179 = v1155;
																							break 'b236;
																						}
																					}
																					v1180 = v1179;
																					v1181 = and_r(v1143, v1180);
																					v1182 = bsl_r(v1181, v1152, splat(4294967295u32 as u32));
																					v1119 = v1182;
																					break 'b211;
																				} else {
																					v1119 = splat(4294967295u32 as u32);
																					break 'b211;
																				}
																			} else {
																				v1119 = splat(4294967295u32 as u32);
																				break 'b211;
																			}
																		} else {
																			v1119 = splat(4294967295u32 as u32);
																			break 'b211;
																		}
																	}
																	'b222: {
																		v1121 = cne_r(v1119, splat(4294967295u32 as u32));
																		v1122 = and_r(v1027, v1121);
																		v1123 = bic_r(v1027, v1121);
																		v1124 = any(&v1122);
																		if v1124 {
																			v1185 = bsl_r(v1122, and_r(v1119, splat(255u32 as u32)), splat(255u32 as u32));
																			v1188 = v1185;
																			break 'b222;
																		} else {
																			v1188 = splat(255u32 as u32);
																			break 'b222;
																		}
																	}
																	v1193 = orr_r(ceq_r(and_r(v93, ceq_r(v870, splat(6u32 as u32))), R([vdupq_n_u32(0); 1])), v768);
																	v1194 = and_r(v1123, v1193);
																	v1195 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64).wrapping_add(12544)) as *const u32).add(16 * r))));
																	v1196 = bsl_r(v1194, v1195, splat(4294967295u32 as u32));
																	v1197 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64).wrapping_add(12544)) as *const u32).add(16 * r))));
																	v1198 = bsl_r(v1194, v1197, v1188);
																	v1199 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64).wrapping_add(12544)) as *const u32).add(16 * r))));
																	{ let i = words1(iota(0)); stj_u32(v1194, add_r(v1199, splat(1u32 as u32)), |j| (((cx.fp as u64).wrapping_add(12544)).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
																	(v1037, v1038) = (v1196, v1198);
																	break 'b198;
																} else {
																	(v1037, v1038) = (splat(4294967295u32 as u32), splat(255u32 as u32));
																	break 'b198;
																}
															}
															sta_u32(add64(a1, cat_w(add_r(a4, mul_r(splat(4u32 as u32), v747)), R([vdupq_n_u32(0); 1]))), v976, v971);
															v1048 = add64(a1, cat_w(add_r(a4, mul_r(splat(4u32 as u32), add_r(v747, splat(1u32 as u32)))), R([vdupq_n_u32(0); 1])));
															sta_u32(v1048, v976, (lo::<1, 2>(v724)));
															sta_u32(add64(a1, cat_w(add_r(a4, mul_r(splat(4u32 as u32), add_r(v747, splat(2u32 as u32)))), R([vdupq_n_u32(0); 1]))), v976, v726);
															v1061 = add64(a1, cat_w(add_r(a4, mul_r(splat(4u32 as u32), add_r(v747, splat(3u32 as u32)))), R([vdupq_n_u32(0); 1])));
															v1063 = orr_r(v972, R(core::array::from_fn(|r| vshlq_u32(v781.0[r], vdupq_n_s32((((8u32 as u32) % 32) as i32))))));
															sta_u32(v1061, v976, orr_r(v1063, R(core::array::from_fn(|r| vshlq_u32(v973.0[r], vdupq_n_s32((((16u32 as u32) % 32) as i32)))))));
															v1071 = add64(a1, cat_w(add_r(a4, mul_r(splat(4u32 as u32), add_r(v747, splat(4u32 as u32)))), R([vdupq_n_u32(0); 1])));
															v1072 = ld64n((cx.fp as u64).wrapping_add(14080) as u64);
															sta_u32(v1071, v976, (lo::<1, 2>(v1072)));
															v1079 = add64(a1, cat_w(add_r(a4, mul_r(splat(4u32 as u32), add_r(v747, splat(5u32 as u32)))), R([vdupq_n_u32(0); 1])));
															sta_u32(v1079, v976, (lo::<1, 2>(v720)));
															sta_u32(add64(a1, cat_w(add_r(a4, mul_r(splat(4u32 as u32), add_r(v747, splat(6u32 as u32)))), R([vdupq_n_u32(0); 1]))), v976, v1037);
															(v1203, v1204, v1205) = (v976, 0u32, splat(0u32 as u32));
															'l202: loop {
																'b214: {
																	v1206 = any(&v1203);
																	if v1206 {
																		v1225 = clt_r(splat(v1204 as u32), v726);
																		v1226 = and_r(v1203, v1225);
																		v1227 = any(&v1226);
																		if v1227 {
																			'b225: {
																				v1230 = ld64n((cx.fp as u64).wrapping_add(14080) as u64);
																				v1232 = ib72dab857cc60ed3(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v1226, a0, v88, v90, v1230, v720, splat64(((v1204 as i64)) as u64));
																				v1233 = cat_w(v1232, R([vdupq_n_u32(0); 1]));
																				v1234 = fla((cx.fp as u64).wrapping_add(18688), 8);
																				v1235 = i34dbff918d7ddb4a(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v1226, a0, v88, v1233, v1234);
																				v1236 = add_r(v747, splat(8u32 as u32));
																				v1238 = add_r(v1236, splat(4u32.wrapping_mul(v1204) as u32));
																				v1242 = add64(a1, cat_w(add_r(a4, mul_r(splat(4u32 as u32), v1238)), R([vdupq_n_u32(0); 1])));
																				sta_u32(v1242, v1226, splat(0u32 as u32));
																				v1245 = ceq_r(v1235, splat(1u32 as u32));
																				v1246 = and_r(v1226, v1245);
																				v1247 = any(&v1246);
																				if v1247 {
																					v1250 = ld64n((cx.fp as u64).wrapping_add(18688) as u64);
																					v1251 = i14f37b582d2034fc(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v1246, a1, a4, v1238, v1250);
																					v1252 = cne_r(v1251, splat(4294967295u32 as u32));
																					v1255 = and_r(v1252, cge_r(v1251, v747));
																					v1256 = and_r(v1246, v1255);
																					v1257 = bic_r(v1246, v1255);
																					v1258 = bsl_r(v1256, splat(3u32 as u32), v1235);
																					v1263 = add64(a1, cat_w(add_r(a4, mul_r(splat(4u32 as u32), add_r(v1251, splat(1u32 as u32)))), R([vdupq_n_u32(0); 1])));
																					v1264 = lda_u32(v1263, v1256);
																					v1265 = bsl_r(v1256, v1264, splat(0u32 as u32));
																					v1266 = any(&v1257);
																					if v1266 {
																						v1309 = v1252;
																						v1310 = and_r(v1257, v1309);
																						v1311 = bic_r(v1257, v1309);
																						v1312 = bsl_r(v1310, splat(2u32 as u32), v1258);
																						v1313 = lda_u32(v1263, v1310);
																						v1314 = bsl_r(v1310, v1313, v1265);
																						v1315 = any(&v1311);
																						if v1315 {
																							'b237: {
																								v1319 = and_r(v93, cne_r(v870, splat(4294967295u32 as u32)));
																								v1322 = and_r(v1319, splat(if ((v1204 == 0u32)) { u32::MAX } else { 0 }));
																								v1323 = and_r(v1311, v1322);
																								v1324 = bic_r(v1311, v1322);
																								v1325 = any(&v1323);
																								if v1325 {
																									v1328 = bsl_r(v1323, splat(65535u32 as u32), v1314);
																									v1331 = v1328;
																									break 'b237;
																								} else {
																									v1331 = v1314;
																									break 'b237;
																								}
																							}
																							v1332 = any(&v1324);
																							if v1332 {
																								v1335 = ceq_r(v870, splat(4294967295u32 as u32));
																								v1336 = bic_r(v1324, v1335);
																								v1339 = orr_r(v1038, R(core::array::from_fn(|r| vshlq_u32(bsl_r(v1336, v870, splat(254u32 as u32)).0[r], vdupq_n_s32((((8u32 as u32) % 32) as i32))))));
																								v1342 = bsl_r(v1324, orr_r(v1339, splat(v1204.wrapping_shl(16u32 as u32) as u32)), v1331);
																								(v1269, v1270) = (v1312, v1342);
																								break 'b225;
																							} else {
																								(v1269, v1270) = (v1312, v1331);
																								break 'b225;
																							}
																						} else {
																							(v1269, v1270) = (v1312, v1314);
																							break 'b225;
																						}
																					} else {
																						(v1269, v1270) = (v1258, v1265);
																						break 'b225;
																					}
																				} else {
																					(v1269, v1270) = (v1235, splat(0u32 as u32));
																					break 'b225;
																				}
																			}
																			v1271 = ceq_r(v1269, splat(2u32 as u32));
																			v1273 = orr_r(v1271, ceq_r(v1269, splat(4u32 as u32)));
																			v1276 = orr_r(v1273, ceq_r(v1269, splat(5u32 as u32)));
																			v1277 = and_r(v1226, v1276);
																			v1280 = bsl_r(v1277, orr_r(v1205, splat(1u32.wrapping_shl(v1204 as u32) as u32)), v1205);
																			sta_u32(v1242, v1226, v1269);
																			sta_u32(add64(a1, cat_w(add_r(a4, mul_r(splat(4u32 as u32), add_r(v1238, splat(1u32 as u32)))), R([vdupq_n_u32(0); 1]))), v1226, v1270);
																			v1292 = add64(a1, cat_w(add_r(a4, mul_r(splat(4u32 as u32), add_r(v1238, splat(2u32 as u32)))), R([vdupq_n_u32(0); 1])));
																			v1293 = ld64n((cx.fp as u64).wrapping_add(18688) as u64);
																			sta_u32(v1292, v1226, (lo::<1, 2>(v1293)));
																			v1300 = add64(a1, cat_w(add_r(a4, mul_r(splat(4u32 as u32), add_r(v1238, splat(3u32 as u32)))), R([vdupq_n_u32(0); 1])));
																			v1301 = ld64n((cx.fp as u64).wrapping_add(18688) as u64);
																			sta_u32(v1300, v1226, (lo::<1, 2>(shr64(v1301, (32u64 as u32) % 64))));
																			v1306 = bic_r(v1226, v970);
																			v1307 = any(&v1306);
																			if v1307 {
																				v1345 = v1204.wrapping_add(1u32);
																				(v1203, v1204, v1205) = (v1306, v1345, v1280);
																				continue 'l202;
																			} else {
																				v1208 = v1280;
																				break 'b214;
																			}
																		} else {
																			v1208 = v1205;
																			break 'b214;
																		}
																	} else {
																		v1208 = v1205;
																		break 'b214;
																	}
																}
																sta_u32(add64(a1, cat_w(add_r(a4, mul_r(splat(4u32 as u32), add_r(v747, splat(7u32 as u32)))), R([vdupq_n_u32(0); 1]))), v976, v1208);
																v1218 = bsl_r(v976, add_r(v747, add_r(splat(8u32 as u32), mul_r(splat(4u32 as u32), v726))), v747);
																v1220 = ne64(v722, v96);
																v1221 = and_r(v976, v1220);
																v1222 = bsl_r(v1221, splat(if false { u32::MAX } else { 0 }), v451);
																(v755, v756, v757, v758, v759, v760) = (v970, v1218, v974, v971, v972, v1222);
																break 'b104;
															}
														} else {
															(v755, v756, v757, v758, v759, v760) = (v970, v747, v974, v971, v972, v451);
															break 'b104;
														}
													} else {
														(v755, v756, v757, v758, v759, v760) = (v792, v747, v793, v796, v450, v451);
														break 'b104;
													}
												}
											} else {
												(v755, v756, v757, v758, v759, v760) = (v746, v747, v748, v449, v450, v451);
												break 'b104;
											}
										}
										v761 = bic_r(v462, v755);
										v762 = any(&v761);
										if v762 {
											v1348 = v444.wrapping_add(1u32);
											(v443, v444, v445, v446, v447, v448, v449, v450, v451) = (v761, v1348, v487, v756, v755, v757, v758, v759, v760);
											continue 'l31;
										} else {
											(v454, v455, v456) = (v755, v756, v757);
											break 'b43;
										}
									} else {
										(v454, v455, v456) = (v447, v446, v448);
										break 'b43;
									}
								} else {
									(v454, v455, v456) = (v447, v446, v448);
									break 'b43;
								}
							}
							v457 = bic_r(v297, v454);
							v458 = any(&v457);
							if v458 {
								'b60: {
									v1351 = and_r(v457, v218);
									v1352 = any(&v1351);
									if v1352 {
										sta_u32(add64(a1, cat_w(add_r(a4, mul_r(splat(4u32 as u32), v455)), R([vdupq_n_u32(0); 1]))), v1351, splat(8u32 as u32));
										sta_u32(add64(a1, cat_w(add_r(a4, mul_r(splat(4u32 as u32), add_r(v455, splat(1u32 as u32)))), R([vdupq_n_u32(0); 1]))), v1351, v141);
										sta_u32(add64(a1, cat_w(add_r(a4, mul_r(splat(4u32 as u32), add_r(v455, splat(2u32 as u32)))), R([vdupq_n_u32(0); 1]))), v1351, splat(0u32 as u32));
										sta_u32(add64(a1, cat_w(add_r(a4, mul_r(splat(4u32 as u32), add_r(v455, splat(3u32 as u32)))), R([vdupq_n_u32(0); 1]))), v1351, splat(255u32 as u32));
										sta_u32(add64(a1, cat_w(add_r(a4, mul_r(splat(4u32 as u32), add_r(v455, splat(4u32 as u32)))), R([vdupq_n_u32(0); 1]))), v1351, splat(4294967295u32 as u32));
										sta_u32(add64(a1, cat_w(add_r(a4, mul_r(splat(4u32 as u32), add_r(v455, splat(5u32 as u32)))), R([vdupq_n_u32(0); 1]))), v1351, splat(4294967295u32 as u32));
										sta_u32(add64(a1, cat_w(add_r(a4, mul_r(splat(4u32 as u32), add_r(v455, splat(6u32 as u32)))), R([vdupq_n_u32(0); 1]))), v1351, splat(4294967295u32 as u32));
										sta_u32(add64(a1, cat_w(add_r(a4, mul_r(splat(4u32 as u32), add_r(v455, splat(7u32 as u32)))), R([vdupq_n_u32(0); 1]))), v1351, splat(0u32 as u32));
										v1402 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64).wrapping_add(12544)) as *const u32).add(16 * r))));
										sta_u32(v232, v1351, v1402);
										v1404 = bsl_r(v1351, splat(0u32 as u32), v456);
										v1405 = orr_r(v454, v1351);
										(v1408, v1409) = (v1405, v1404);
										break 'b60;
									} else {
										(v1408, v1409) = (v454, v456);
										break 'b60;
									}
								}
								v1410 = bic_r(v457, v1408);
								v1411 = any(&v1410);
								if v1411 {
									sta_u32(add64(a1, cat_w(add_r(a4, mul_r(splat(4u32 as u32), v455)), R([vdupq_n_u32(0); 1]))), v1410, splat(6u32 as u32));
									sta_u32(add64(a1, cat_w(add_r(a4, mul_r(splat(4u32 as u32), add_r(v455, splat(1u32 as u32)))), R([vdupq_n_u32(0); 1]))), v1410, v141);
									sta_u32(add64(a1, cat_w(add_r(a4, mul_r(splat(4u32 as u32), add_r(v455, splat(2u32 as u32)))), R([vdupq_n_u32(0); 1]))), v1410, v127);
									sta_u32(add64(a1, cat_w(add_r(a4, mul_r(splat(4u32 as u32), add_r(v455, splat(3u32 as u32)))), R([vdupq_n_u32(0); 1]))), v1410, splat(255u32 as u32));
									sta_u32(add64(a1, cat_w(add_r(a4, mul_r(splat(4u32 as u32), add_r(v455, splat(4u32 as u32)))), R([vdupq_n_u32(0); 1]))), v1410, splat(4294967295u32 as u32));
									sta_u32(add64(a1, cat_w(add_r(a4, mul_r(splat(4u32 as u32), add_r(v455, splat(5u32 as u32)))), R([vdupq_n_u32(0); 1]))), v1410, splat(4294967295u32 as u32));
									sta_u32(add64(a1, cat_w(add_r(a4, mul_r(splat(4u32 as u32), add_r(v455, splat(6u32 as u32)))), R([vdupq_n_u32(0); 1]))), v1410, splat(4294967295u32 as u32));
									(v1456, v1457, v1458, v1459, v1460) = (v1410, 0u32, v1409, v1408, splat(0u32 as u32));
									'l69: loop {
										'b80: {
											v1461 = any(&v1456);
											if v1461 {
												v1470 = clt_r(splat(v1457 as u32), v127);
												v1471 = and_r(v1456, v1470);
												v1472 = any(&v1471);
												if v1472 {
													'b96: {
														v1476 = ib72dab857cc60ed3(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v1471, a0, v88, v90, splat64(v126 as u64), splat64(v126 as u64), splat64(((v1457 as i64)) as u64));
														v1478 = ceq_r(v1476, splat(4294967295u32 as u32));
														v1479 = and_r(v1471, v1478);
														v1480 = bsl_r(v1479, splat(8u32 as u32), v1458);
														v1481 = orr_r(v1459, v1479);
														v1482 = bic_r(v1471, v1481);
														v1483 = any(&v1482);
														if v1483 {
															'b105: {
																v1486 = cat_w(v1476, R([vdupq_n_u32(0); 1]));
																v1487 = fla((cx.fp as u64).wrapping_add(14080), 8);
																v1488 = i34dbff918d7ddb4a(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v1482, a0, v88, v1486, v1487);
																v1489 = add_r(v455, splat(8u32 as u32));
																v1491 = add_r(v1489, splat(4u32.wrapping_mul(v1457) as u32));
																v1493 = ceq_r(v1488, splat(1u32 as u32));
																v1494 = and_r(v1482, v1493);
																v1495 = bic_r(v1482, v1493);
																v1496 = any(&v1494);
																if v1496 {
																	v1505 = ld64n((cx.fp as u64).wrapping_add(14080) as u64);
																	v1506 = i14f37b582d2034fc(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v1494, a1, a4, v455, v1505);
																	v1508 = ceq_r(v1506, splat(4294967295u32 as u32));
																	v1509 = and_r(v1494, v1508);
																	v1510 = bsl_r(v1509, splat(6u32 as u32), v1480);
																	v1511 = orr_r(v1481, v1509);
																	v1512 = bic_r(v1494, v1511);
																	v1513 = bsl_r(v1512, splat(2u32 as u32), v1488);
																	v1519 = lda_u32(add64(a1, cat_w(add_r(a4, mul_r(splat(4u32 as u32), add_r(v1506, splat(1u32 as u32)))), R([vdupq_n_u32(0); 1]))), v1512);
																	v1520 = bsl_r(v1512, v1519, splat(0u32 as u32));
																	(v1523, v1524, v1525, v1526) = (v1513, v1510, v1511, v1520);
																	break 'b105;
																} else {
																	(v1523, v1524, v1525, v1526) = (v1488, v1480, v1481, splat(0u32 as u32));
																	break 'b105;
																}
															}
															v1528 = ceq_r(v1523, splat(6u32 as u32));
															v1529 = and_r(v1495, v1528);
															v1530 = bic_r(v1495, v1528);
															v1531 = bsl_r(v1529, splat(6u32 as u32), v1524);
															v1532 = orr_r(v1525, v1529);
															v1534 = ceq_r(v1523, splat(0u32 as u32));
															v1535 = and_r(v1530, v1534);
															v1536 = bsl_r(v1535, splat(8u32 as u32), v1531);
															v1537 = orr_r(v1532, v1535);
															v1538 = bic_r(v1482, v1537);
															v1539 = any(&v1538);
															if v1539 {
																v1543 = bsl_r(v1538, orr_r(v1460, splat(1u32.wrapping_shl(v1457 as u32) as u32)), v1460);
																sta_u32(add64(a1, cat_w(add_r(a4, mul_r(splat(4u32 as u32), v1491)), R([vdupq_n_u32(0); 1]))), v1538, v1523);
																sta_u32(add64(a1, cat_w(add_r(a4, mul_r(splat(4u32 as u32), add_r(v1491, splat(1u32 as u32)))), R([vdupq_n_u32(0); 1]))), v1538, v1526);
																v1559 = add64(a1, cat_w(add_r(a4, mul_r(splat(4u32 as u32), add_r(v1491, splat(2u32 as u32)))), R([vdupq_n_u32(0); 1])));
																v1560 = ld64n((cx.fp as u64).wrapping_add(14080) as u64);
																sta_u32(v1559, v1538, (lo::<1, 2>(v1560)));
																v1567 = add64(a1, cat_w(add_r(a4, mul_r(splat(4u32 as u32), add_r(v1491, splat(3u32 as u32)))), R([vdupq_n_u32(0); 1])));
																v1568 = ld64n((cx.fp as u64).wrapping_add(14080) as u64);
																sta_u32(v1567, v1538, (lo::<1, 2>(shr64(v1568, (32u64 as u32) % 64))));
																(v1499, v1500, v1501) = (v1537, v1536, v1543);
																break 'b96;
															} else {
																(v1499, v1500, v1501) = (v1537, v1536, v1460);
																break 'b96;
															}
														} else {
															(v1499, v1500, v1501) = (v1481, v1480, v1460);
															break 'b96;
														}
													}
													v1502 = bic_r(v1471, v1499);
													v1503 = any(&v1502);
													if v1503 {
														v1575 = v1457.wrapping_add(1u32);
														(v1456, v1457, v1458, v1459, v1460) = (v1502, v1575, v1500, v1499, v1501);
														continue 'l69;
													} else {
														(v1463, v1464, v1465) = (v1499, v1501, v1500);
														break 'b80;
													}
												} else {
													(v1463, v1464, v1465) = (v1459, v1460, v1458);
													break 'b80;
												}
											} else {
												(v1463, v1464, v1465) = (v1459, v1460, v1458);
												break 'b80;
											}
										}
										v1466 = bic_r(v1410, v1463);
										v1467 = any(&v1466);
										if v1467 {
											sta_u32(add64(a1, cat_w(add_r(a4, mul_r(splat(4u32 as u32), add_r(v455, splat(7u32 as u32)))), R([vdupq_n_u32(0); 1]))), v1466, v1464);
											v1584 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64).wrapping_add(12544)) as *const u32).add(16 * r))));
											sta_u32(v232, v1466, v1584);
											v1586 = bsl_r(v1466, splat(0u32 as u32), v1465);
											v84 = v1586;
											break 'b5;
										} else {
											v84 = v1465;
											break 'b5;
										}
									}
								} else {
									v84 = v1409;
									break 'b5;
								}
							} else {
								v84 = v456;
								break 'b5;
							}
						}
					} else {
						v84 = v295;
						break 'b5;
					}
				}
			} else {
				v84 = splat(0u32 as u32);
				break 'b5;
			}
		} else {
			v82 = ibb6bcaaa06af1917(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v24, v59, v63, a2, a3, a4, v68, a6, a7, a8);
			v84 = v82;
			break 'b5;
		}
	}
	return v84;
}

/// `runs_get`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i94bf8b222039f229(cx: Cx, k: R<1>, a0: u64, a1: u32, a2: u32) -> i64 {
	let mut v0: R<1>;
	let mut v13: u64;
	let mut v17: u8;
	let mut v26: i64;
	let mut v36: i64;
	let mut v33: i32;
	let mut v34: i64;
	'b3: {
		v0 = k;
		v13 = (((a0.wrapping_add(((472u32.wrapping_add(8u32.wrapping_mul(a2)) as u64))) as u64)) as *const u64).read_unaligned();
		v17 = (((a0.wrapping_add(((376u32.wrapping_add(a2) as u64))) as u64)) as *const u8).read_unaligned();
		if ((((v17 as u32)) != 0u32)) {
			v26 = (((a0.wrapping_add(((v13.wrapping_add(((8u32.wrapping_mul(a1) as u64))) as u64))) as u64)) as *const i64).read_unaligned();
			v36 = v26;
			break 'b3;
		} else {
			v33 = (((a0.wrapping_add(((v13.wrapping_add(((4u32.wrapping_mul(a1) as u64))) as u64))) as u64)) as *const i32).read_unaligned();
			v34 = (v33 as i64);
			v36 = v34;
			break 'b3;
		}
	}
	return v36;
}

/// `consolidate_passes_items_n`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i94e5ff55496ce866(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64) -> u32 {
	let mut v2: R<1>;
	let mut v10: u64;
	let mut v12: u64;
	let mut v15: u32;
	let mut v16: u64;
	let mut v17: u32;
	let mut v18: u64;
	let mut v19: u64;
	let mut v21: u64;
	let mut v24: u64;
	let mut v25: u32;
	let mut v26: u64;
	let mut v28: u32;
	let mut v33: u32;
	'b3: {
		v2 = k;
		v10 = (cx.fp as u64).wrapping_add(14336);
		ie5aef0c15d16c696(Cx { fp: cx.fp.wrapping_add(26112), ..cx }, v2, a0, a1, a2, true);
		v12 = (cx.fp as u64).wrapping_add(46080);
		core::ptr::copy((v12 as u64) as *const u8, (v10 as u64) as *mut u8, 216);
		v15 = (((v10.wrapping_add(212u64) as u64)) as *const u32).read_unaligned();
		v16 = a1.wrapping_add(4u64);
		v17 = (((v16 as u64)) as *const u32).read_unaligned();
		v18 = i11be2fa113c414de(Cx { fp: cx.fp.wrapping_add(26112), ..cx }, v2, a0, v17);
		v19 = (cx.fp as u64).wrapping_add(23296);
		idef47040e179673a(Cx { fp: cx.fp.wrapping_add(26112), ..cx }, v2, v18, v15);
		v21 = (cx.fp as u64).wrapping_add(29184);
		core::ptr::copy((v21 as u64) as *const u8, (v19 as u64) as *mut u8, 64);
		v24 = (((v19.wrapping_add(0u64) as u64)) as *const u64).read_unaligned();
		v25 = (((v16 as u64)) as *const u32).read_unaligned();
		v26 = i11be2fa113c414de(Cx { fp: cx.fp.wrapping_add(26112), ..cx }, v2, a0, v25);
		v28 = (((v24.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
		if ((v28 < v15)) {
			v33 = v15;
			break 'b3;
		} else {
			v33 = 0u32;
			break 'b3;
		}
	}
	return v33;
}

/// `wv_rfits`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i94ec8ff69cde3d0f(cx: Cx, k: R<1>, a0: R<2>, a1: R<1>, a2: R<2>, a3: R<1>) -> R<1> {
	let mut v2: R<1>;
	let mut v8: R<1>;
	let mut v17: bool;
	let mut v20: R<1>;
	let mut v21: u32;
	let mut v22: R<1>;
	let mut v23: R<1>;
	let mut v24: bool;
	let mut v31: R<2>;
	let mut v32: R<2>;
	let mut v36: R<1>;
	let mut v38: R<1>;
	let mut v39: R<1>;
	let mut v40: bool;
	let mut v26: R<1>;
	let mut v27: R<1>;
	let mut v46: R<1>;
	let mut v47: R<2>;
	let mut v48: R<2>;
	let mut v50: R<1>;
	let mut v52: R<1>;
	let mut v53: R<1>;
	let mut v54: R<1>;
	let mut v55: bool;
	let mut v28: R<1>;
	let mut v58: R<2>;
	let mut v59: R<2>;
	let mut v63: R<1>;
	let mut v66: R<2>;
	let mut v68: R<1>;
	let mut v69: R<1>;
	let mut v70: R<1>;
	let mut v71: R<1>;
	let mut v74: R<1>;
	let mut v75: R<1>;
	let mut v76: bool;
	let mut v78: R<2>;
	let mut v80: R<1>;
	let mut v81: R<1>;
	let mut v83: R<1>;
	let mut v85: R<1>;
	let mut v86: R<1>;
	let mut v87: R<1>;
	let mut v88: bool;
	let mut v91: R<1>;
	let mut v92: R<1>;
	let mut v96: R<2>;
	let mut v97: R<2>;
	let mut v99: R<1>;
	let mut v102: R<1>;
	let mut v93: R<1>;
	let mut v94: bool;
	let mut v103: R<1>;
	let mut v104: R<1>;
	let mut v105: R<1>;
	let mut v106: R<1>;
	let mut v108: u32;
	v2 = k;
	v8 = R([vdupq_n_u32(0); 1]);
	v17 = false;
	(v20, v21, v22, v23) = (v2, 0u32, splat(if v17 { u32::MAX } else { 0 }), v8);
	'l1: loop {
		'b6: {
			v24 = any(&v20);
			if v24 {
				v31 = add64(a0, splat64(176u64 as u64));
				v32 = lda_u64(v31, v20);
				v36 = lda_u32(add64(v32, cat_w(add_r(a1, splat(8u32 as u32)), R([vdupq_n_u32(0); 1]))), v20);
				v38 = clt_r(splat(v21 as u32), v36);
				v39 = and_r(v20, v38);
				v40 = any(&v39);
				if v40 {
					'b9: {
						v46 = add_r(a1, splat(4u32.wrapping_mul(8u32.wrapping_add(4u32.wrapping_mul(v21))) as u32));
						v47 = lda_u64(v31, v39);
						v48 = cat_w(v46, R([vdupq_n_u32(0); 1]));
						v50 = lda_u32(add64(v47, v48), v39);
						v52 = ceq_r(v50, splat(3u32 as u32));
						v53 = and_r(v39, v52);
						v54 = bic_r(v39, v52);
						v55 = any(&v53);
						if v55 {
							v58 = i83065181902e7d68(Cx { fp: cx.fp.wrapping_add(11264), ..cx }, v53, a2, a3, splat(v21 as u32));
							v59 = lda_u64(v31, v53);
							v63 = lda_u32(add64(v59, cat_w(add_r(v46, splat(4u32 as u32)), R([vdupq_n_u32(0); 1]))), v53);
							v66 = i83065181902e7d68(Cx { fp: cx.fp.wrapping_add(11264), ..cx }, v53, a2, a3, and_r(R(core::array::from_fn(|r| vshlq_u32(v63.0[r], vdupq_n_s32(-(((16u32 as u32) % 32) as i32))))), splat(255u32 as u32)));
							v68 = ne64(v58, v66);
							v69 = and_r(v53, v68);
							v70 = bsl_r(v69, splat(if false { u32::MAX } else { 0 }), v22);
							v71 = orr_r(v23, v69);
							(v74, v75) = (v70, v71);
							break 'b9;
						} else {
							(v74, v75) = (v22, v23);
							break 'b9;
						}
					}
					'b14: {
						v76 = any(&v54);
						if v76 {
							'b15: {
								v78 = lda_u64(v31, v54);
								v80 = lda_u32(add64(v78, v48), v54);
								v81 = ceq_r(v80, splat(2u32 as u32));
								v83 = orr_r(v81, ceq_r(v80, splat(4u32 as u32)));
								v85 = orr_r(v83, ceq_r(v80, splat(5u32 as u32)));
								v86 = v85;
								v87 = and_r(v54, v86);
								v88 = any(&v87);
								if v88 {
									v96 = i83065181902e7d68(Cx { fp: cx.fp.wrapping_add(11264), ..cx }, v87, a2, a3, splat(v21 as u32));
									v97 = i85a7265f1d08c729(Cx { fp: cx.fp.wrapping_add(11264), ..cx }, v87, a0, v46);
									v99 = bsl_r(v87, ne64(v96, v97), v85);
									v102 = v99;
									break 'b15;
								} else {
									v102 = v85;
									break 'b15;
								}
							}
							v103 = v102;
							v104 = and_r(v54, v103);
							v105 = bsl_r(v104, splat(if false { u32::MAX } else { 0 }), v74);
							v106 = orr_r(v75, v104);
							(v91, v92) = (v106, v105);
							break 'b14;
						} else {
							(v91, v92) = (v75, v74);
							break 'b14;
						}
					}
					v93 = bic_r(v39, v91);
					v94 = any(&v93);
					if v94 {
						v108 = v21.wrapping_add(1u32);
						(v20, v21, v22, v23) = (v93, v108, v92, v91);
						continue 'l1;
					} else {
						(v26, v27) = (v91, v92);
						break 'b6;
					}
				} else {
					(v26, v27) = (v23, v22);
					break 'b6;
				}
			} else {
				(v26, v27) = (v23, v22);
				break 'b6;
			}
		}
		v28 = bic_r(v2, v26);
		return bsl_r(v28, splat(if true { u32::MAX } else { 0 }), v27);
	}
}

/// `blob_find`, called.
#[inline(never)]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i951cafb6df7ba5a2(cx: Cx, k: R<1>, a0: R<2>, a1: R<1>, a2: R<2>, a3: R<2>) -> R<1> {
	let mut v4: R<1>;
	let mut v10: R<1>;
	let mut v17: bool;
	let mut v18: R<2>;
	let mut v20: R<2>;
	let mut v21: R<2>;
	let mut v22: R<2>;
	let mut v23: u64;
	let mut v25: R<1>;
	let mut v26: R<1>;
	let mut v27: bool;
	let mut v30: R<2>;
	let mut v34: R<2>;
	let mut v38: R<2>;
	let mut v40: R<2>;
	let mut v42: R<2>;
	let mut v44: R<2>;
	let mut v46: R<2>;
	let mut v49: R<1>;
	let mut v51: R<1>;
	let mut v52: R<1>;
	let mut v53: R<1>;
	let mut v54: R<1>;
	let mut v55: bool;
	let mut v63: R<1>;
	let mut v64: R<1>;
	let mut v65: bool;
	let mut v57: R<1>;
	let mut v58: R<1>;
	let mut v70: R<1>;
	let mut v71: u32;
	let mut v72: R<1>;
	let mut v59: R<1>;
	let mut v73: bool;
	let mut v84: bool;
	let mut v75: R<1>;
	let mut v87: R<1>;
	let mut v90: R<1>;
	let mut v76: R<1>;
	let mut v78: R<1>;
	let mut v79: R<1>;
	let mut v80: R<1>;
	let mut v81: R<1>;
	let mut v82: bool;
	let mut v91: R<1>;
	let mut v92: R<1>;
	let mut v93: bool;
	let mut v109: R<2>;
	let mut v112: R<2>;
	let mut v113: R<2>;
	let mut v116: R<2>;
	let mut v117: R<2>;
	let mut v120: R<1>;
	let mut v121: R<1>;
	let mut v124: R<1>;
	let mut v125: R<1>;
	let mut v95: R<2>;
	let mut v99: R<2>;
	let mut v101: R<1>;
	let mut v102: R<1>;
	let mut v103: bool;
	let mut v126: R<1>;
	let mut v127: bool;
	let mut v106: u32;
	let mut v129: R<1>;
	'b3: {
		v4 = k;
		v10 = R([vdupq_n_u32(0); 1]);
		v17 = false;
		v18 = fla((cx.fp as u64).wrapping_add(6400), 368);
		v20 = lda_u64(add64(a2, splat64(0u64 as u64)), v4);
		v21 = fla((cx.fp as u64).wrapping_add(37632), 368);
		v22 = fla((cx.fp as u64).wrapping_add(49408), 368);
		v23 = (l64(a0)[first(&v4) & 15] as u64);
		v25 = eq64(a0, splat64(v23 as u64));
		v26 = bic_r(v4, v25);
		v27 = any(&v26);
		if v27 {
			ic4804b76b7f99a98(Cx { fp: cx.fp.wrapping_add(73216), ..cx }, v4, a0, a1);
			v30 = fla((cx.fp as u64).wrapping_add(91136), 368);
			cpyb((cx.fp as u64).wrapping_add(49408), (cx.fp as u64).wrapping_add(91136), &v4, 368);
			break 'b3;
		} else {
			ia56d07f47201e4d2(Cx { fp: cx.fp.wrapping_add(73216), ..cx }, v4, v23, a1);
			v34 = fla((cx.fp as u64).wrapping_add(91136), 368);
			cpyb((cx.fp as u64).wrapping_add(49408), (cx.fp as u64).wrapping_add(91136), &v4, 368);
			break 'b3;
		}
	}
	cpyb((cx.fp as u64).wrapping_add(37632), (cx.fp as u64).wrapping_add(49408), &v4, 368);
	v38 = fla((cx.fp as u64).wrapping_add(37936), 368);
	{ let i = words1(iota(0)); stj_u32(v4, splat(1u32 as u32), |j| (((cx.fp as u64).wrapping_add(37936)).wrapping_add(i[j] as u64 * 368)) as *mut u8); }
	v40 = fla((cx.fp as u64).wrapping_add(37912), 368);
	{ let i = words1(iota(0)); stj_u64(v4, splat64(0u64 as u64), |j| (((cx.fp as u64).wrapping_add(37912)).wrapping_add(i[j] as u64 * 368)) as *mut u8); }
	v42 = fla((cx.fp as u64).wrapping_add(37896), 368);
	{ let i = words1(iota(0)); stj_u64(v4, v20, |j| (((cx.fp as u64).wrapping_add(37896)).wrapping_add(i[j] as u64 * 368)) as *mut u8); }
	v44 = fla((cx.fp as u64).wrapping_add(61440), 368);
	cpyb((cx.fp as u64).wrapping_add(61440), (cx.fp as u64).wrapping_add(37632), &v4, 368);
	v46 = fla((cx.fp as u64).wrapping_add(18176), 368);
	cpyb((cx.fp as u64).wrapping_add(18176), (cx.fp as u64).wrapping_add(61440), &v4, 368);
	cpyb((cx.fp as u64).wrapping_add(6400), (cx.fp as u64).wrapping_add(18176), &v4, 368);
	v49 = i096b3a91dd643407(Cx { fp: cx.fp.wrapping_add(31232), ..cx }, v4, v18);
	(v51, v52, v53, v54) = (v4, v49, v10, splat(if v17 { u32::MAX } else { 0 }));
	'l4: loop {
		'b9: {
			v55 = any(&v51);
			if v55 {
				v63 = cne_r(v52, splat(4294967295u32 as u32));
				v64 = and_r(v51, v63);
				v65 = any(&v64);
				if v65 {
					(v70, v71, v72) = (v64, 1u32, splat(if true { u32::MAX } else { 0 }));
					'l10: loop {
						'b15: {
							v73 = any(&v70);
							if v73 {
								'b16: {
									v84 = (v71 < 4u32);
									if v84 {
										v87 = bsl_r(v70, v72, splat(if v84 { u32::MAX } else { 0 }));
										v90 = v87;
										break 'b16;
									} else {
										v90 = splat(if v84 { u32::MAX } else { 0 });
										break 'b16;
									}
								}
								v91 = v90;
								v92 = and_r(v70, v91);
								v93 = any(&v92);
								if v93 {
									v95 = id865d4f34f0c8584(Cx { fp: cx.fp.wrapping_add(31232), ..cx }, v92, a0, a1, v52, splat(v71 as u32));
									v99 = lda_u64(add64(a2, splat64((((v71 as u64)).wrapping_mul(8u64)) as u64)), v92);
									v101 = bsl_r(v92, eq64(v95, v99), v72);
									v102 = bic_r(v92, v53);
									v103 = any(&v102);
									if v103 {
										v106 = v71.wrapping_add(1u32);
										(v70, v71, v72) = (v102, v106, v101);
										continue 'l10;
									} else {
										v75 = v101;
										break 'b15;
									}
								} else {
									v75 = v72;
									break 'b15;
								}
							} else {
								v75 = v72;
								break 'b15;
							}
						}
						'b21: {
							v76 = bic_r(v64, v53);
							v78 = ceq_r(v75, R([vdupq_n_u32(0); 1]));
							v79 = and_r(v76, v78);
							v80 = bic_r(v76, v79);
							v81 = bic_r(v80, v53);
							v82 = any(&v81);
							if v82 {
								v109 = id865d4f34f0c8584(Cx { fp: cx.fp.wrapping_add(31232), ..cx }, v81, a0, a1, v52, splat(4u32 as u32));
								sta_u32(a3, v81, (lo::<1, 2>(v109)));
								v112 = add64(a3, splat64(4u64 as u64));
								v113 = id865d4f34f0c8584(Cx { fp: cx.fp.wrapping_add(31232), ..cx }, v81, a0, a1, v52, splat(5u32 as u32));
								sta_u32(v112, v81, (lo::<1, 2>(v113)));
								v116 = add64(a3, splat64(8u64 as u64));
								v117 = id865d4f34f0c8584(Cx { fp: cx.fp.wrapping_add(31232), ..cx }, v81, a0, a1, v52, splat(6u32 as u32));
								sta_u32(v116, v81, (lo::<1, 2>(v117)));
								v120 = bsl_r(v81, splat(if true { u32::MAX } else { 0 }), v54);
								v121 = orr_r(v53, v81);
								(v124, v125) = (v121, v120);
								break 'b21;
							} else {
								(v124, v125) = (v53, v54);
								break 'b21;
							}
						}
						v126 = bic_r(v64, v124);
						v127 = any(&v126);
						if v127 {
							v129 = i096b3a91dd643407(Cx { fp: cx.fp.wrapping_add(31232), ..cx }, v126, v18);
							(v51, v52, v53, v54) = (v126, v129, v124, v125);
							continue 'l4;
						} else {
							(v57, v58) = (v124, v125);
							break 'b9;
						}
					}
				} else {
					(v57, v58) = (v53, v54);
					break 'b9;
				}
			} else {
				(v57, v58) = (v53, v54);
				break 'b9;
			}
		}
		v59 = bic_r(v4, v57);
		return bsl_r(v59, splat(if false { u32::MAX } else { 0 }), v58);
	}
}

/// `wave_semi_scan_items_inner`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i954376179280dabd(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<1>) {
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
	let mut v60: u64;
	let mut v61: u64;
	let mut v74: u32;
	let mut v80: u64;
	let mut v81: u64;
	let mut v82: u64;
	let mut v87: u32;
	let mut v88: bool;
	let mut v98: u32;
	let mut v99: bool;
	let mut v102: R<1>;
	let mut v113: R<1>;
	let mut v109: u32;
	let mut v111: R<1>;
	let mut v103: R<1>;
	let mut v104: R<1>;
	let mut v105: bool;
	let mut v115: R<1>;
	let mut v120: u64;
	let mut v121: u32;
	let mut v126: R<1>;
	let mut v128: R<2>;
	let mut v132: u32;
	let mut v134: u32;
	let mut v137: u32;
	v6 = k;
	v39 = 0u32;
	v40 = (((a3 as u64)) as *const u32).read_unaligned();
	v42 = (((a3.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	v43 = (cx.fp as u64).wrapping_add(7680);
	v44 = (cx.fp as u64).wrapping_add(13312);
	i90027e66aae944ab(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v6, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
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
				cpy(at((cx.fp as u64).wrapping_add(20480), iota(0), 176), [(v43 as u64); 16], &v52, 176);
				v60 = (l64(v58)[first(&v52) & 15] as u64);
				v61 = iaa91ebe6f01ebd58(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v52, v60);
				if ((v61 != 0u64)) {
					(((v61.wrapping_add(0u64) as u64)) as *mut u32).write_unaligned(0u32);
					(((v61.wrapping_add(4u64) as u64)) as *mut u32).write_unaligned(0u32);
					(((v61.wrapping_add(8u64) as u64)) as *mut u32).write_unaligned(0u32);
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
					v74 = 0u32;
					'l13: loop {
						'b18: {
							v80 = ((v74.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
							v81 = a4.wrapping_add(v80);
							v82 = a5.wrapping_add(v80);
							v87 = (((v81.wrapping_add((((32u32.wrapping_add(v40) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
							v88 = (v87 != 0u32);
							if v88 {
								'b19: {
									v98 = (((v82.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
									v99 = (v98 != 0u32);
									if v99 {
										v113 = splat(if v99 { u32::MAX } else { 0 });
										break 'b19;
									} else {
										v109 = (((v82.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
										v111 = bsl_r(v52, splat(if ((v109 != 0u32)) { u32::MAX } else { 0 }), splat(if v99 { u32::MAX } else { 0 }));
										v113 = v111;
										break 'b19;
									}
								}
								v115 = bsl_r(v52, ceq_r(v113, R([vdupq_n_u32(0); 1])), splat(if v88 { u32::MAX } else { 0 }));
								v102 = v115;
								break 'b18;
							} else {
								v102 = splat(if v88 { u32::MAX } else { 0 });
								break 'b18;
							}
						}
						'b22: {
							v103 = v102;
							v104 = and_r(v52, v103);
							v105 = any(&v104);
							if v105 {
								v120 = v81.wrapping_add((((160u32.wrapping_add(v40) as u64)).wrapping_mul(4u64)));
								v121 = (((v120 as u64)) as *const u32).read_unaligned();
								(((v120 as u64)) as *mut u32).write_unaligned(v121.wrapping_add(1u32));
								break 'b22;
							} else {
								break 'b22;
							}
						}
						'b25: {
							v126 = bic_r(v52, v103);
							if v105 {
								v128 = fla((cx.fp as u64).wrapping_add(20480), 176);
								cpy(at((cx.fp as u64).wrapping_add(20480), iota(0), 176), [(v43 as u64); 16], &v104, 176);
								v132 = 1u32;
								break 'b25;
							} else {
								v132 = v39;
								break 'b25;
							}
						}
						v134 = (words1(bsl_r(v126, splat(0u32 as u32), splat(v132 as u32)))[first(&v52) & 15] as u32);
						i3162c420fef433e4(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v52, v81, a3, v134);
						if v53 {
							v137 = v74.wrapping_add(1u32);
							if v53 {
								if ((v137 < v42)) {
									v74 = v137;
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
		i7e9a1fe775a52a1f(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v52, a5, a3);
		return ;
	} else {
		return ;
	}
}

/// `packed_perm`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i9588a1988e4bf805(cx: Cx, k: R<1>, a0: u64, a1: u32) -> u64 {
	let mut v5: R<1>;
	let mut v9: R<1>;
	let mut v13: u64;
	let mut v16: i64;
	let mut v18: i32;
	let mut v24: u64;
	let mut v26: u32;
	let mut v29: u32;
	let mut v30: R<1>;
	let mut v31: u64;
	let mut v39: R<1>;
	let mut v40: u64;
	let mut v34: u64;
	let mut v36: u32;
	let mut v41: R<1>;
	let mut v46: R<1>;
	let mut v49: R<1>;
	let mut v50: u64;
	let mut v51: R<1>;
	let mut v52: bool;
	let mut v54: u32;
	'b4: {
		v5 = k;
		v9 = R([vdupq_n_u32(0); 1]);
		v13 = 0u64;
		v16 = (((40u32 & ((!7u32)))) as i64);
		v18 = (((a0.wrapping_add(40u64) as u64)) as *const i32).read_unaligned();
		v24 = a0.wrapping_add(((((v16.wrapping_add((((v18 as i64)).wrapping_mul((8i64 as i64)))) as u32)) as u64)));
		v26 = (((a0.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
		if ((0u32 < v26)) {
			(v29, v30, v31) = (0u32, v9, v13);
			'l3: loop {
				'b7: {
					v34 = v24.wrapping_add(((v29.wrapping_mul(200u32) as u64)));
					v36 = (((v34.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
					if ((v36 == a1)) {
						v46 = orr_r(v30, v5);
						(v49, v50) = (v46, v34);
						break 'b7;
					} else {
						(v49, v50) = (v30, v31);
						break 'b7;
					}
				}
				v51 = bic_r(v5, v49);
				v52 = any(&v51);
				if v52 {
					v54 = v29.wrapping_add(1u32);
					if v52 {
						if ((v54 < v26)) {
							(v29, v30, v31) = (v54, v49, v50);
							continue 'l3;
						} else {
							(v39, v40) = (v49, v50);
							break 'b4;
						}
					} else {
						(v39, v40) = (v49, v50);
						break 'b4;
					}
				} else {
					(v39, v40) = (v49, v50);
					break 'b4;
				}
			}
		} else {
			(v39, v40) = (v9, v13);
			break 'b4;
		}
	}
	v41 = bic_r(v5, v39);
	return (if any(&v41) { 0u64 } else { v40 });
}

/// `phase_place`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i959657a3afe67000(cx: Cx, k: R<1>, a0: R<2>, a1: R<2>, a2: R<2>, a3: u32, a4: R<1>, a5: u32, a6: u64) {
	let mut v3: R<1>;
	let mut v29: R<2>;
	let mut v31: R<1>;
	let mut v32: u32;
	let mut v36: R<1>;
	let mut v37: R<2>;
	let mut v39: R<1>;
	let mut v43: R<1>;
	let mut v45: u32;
	let mut v46: R<1>;
	let mut v47: R<1>;
	let mut v50: R<1>;
	let mut v52: R<1>;
	let mut v53: R<1>;
	let mut v54: R<1>;
	let mut v56: R<1>;
	let mut v59: R<1>;
	let mut v60: R<1>;
	let mut v61: R<1>;
	let mut v62: R<2>;
	let mut v64: R<1>;
	let mut v65: R<1>;
	let mut v69: R<1>;
	let mut v70: R<1>;
	let mut v71: R<2>;
	let mut v73: R<1>;
	let mut v74: R<1>;
	let mut v75: R<1>;
	let mut v76: R<2>;
	let mut v78: R<2>;
	let mut v81: R<2>;
	let mut v82: R<1>;
	let mut v83: R<1>;
	let mut v84: R<1>;
	let mut v85: R<1>;
	let mut v86: R<2>;
	let mut v90: R<1>;
	let mut v91: bool;
	let mut v93: R<1>;
	let mut v94: R<1>;
	let mut v95: R<1>;
	let mut v96: R<1>;
	let mut v97: R<2>;
	let mut v98: R<2>;
	let mut v100: R<1>;
	let mut v102: R<1>;
	let mut v104: R<1>;
	let mut v106: R<1>;
	let mut v107: R<1>;
	let mut v112: R<1>;
	let mut v113: R<2>;
	let mut v115: R<1>;
	let mut v116: R<1>;
	let mut v121: R<2>;
	let mut v123: R<1>;
	let mut v126: R<2>;
	let mut v127: R<1>;
	let mut v130: R<2>;
	let mut v132: R<1>;
	let mut v137: R<1>;
	let mut v138: R<2>;
	let mut v139: R<2>;
	let mut v141: R<1>;
	let mut v144: R<1>;
	let mut v145: R<1>;
	let mut v146: R<1>;
	let mut v147: bool;
	let mut v158: R<2>;
	let mut v160: R<1>;
	let mut v150: R<2>;
	let mut v151: R<1>;
	let mut v152: R<1>;
	let mut v153: R<2>;
	let mut v154: R<1>;
	let mut v155: R<1>;
	let mut v156: bool;
	let mut v168: bool;
	let mut v201: u32;
	let mut v170: R<1>;
	let mut v171: bool;
	let mut v174: R<2>;
	let mut v176: R<1>;
	let mut v179: R<1>;
	let mut v180: u32;
	let mut v181: bool;
	let mut v184: R<1>;
	let mut v185: R<1>;
	let mut v186: bool;
	let mut v190: R<2>;
	let mut v191: R<1>;
	let mut v192: R<2>;
	let mut v193: R<1>;
	let mut v195: R<1>;
	let mut v198: u32;
	v3 = k;
	v29 = lda_u64(a1, v3);
	v31 = lda_u32(add64(a1, splat64(28u64 as u64)), v3);
	v32 = 4u32.wrapping_mul(a3);
	v36 = lda_u32(add64(v29, cat_w(add_r(v31, splat(v32 as u32)), R([vdupq_n_u32(0); 1]))), v3);
	v37 = lda_u64(a1, v3);
	v39 = lda_u32(add64(a1, splat64(32u64 as u64)), v3);
	v43 = lda_u32(add64(v37, cat_w(add_r(v39, splat(v32 as u32)), R([vdupq_n_u32(0); 1]))), v3);
	(v45, v46, v47) = (0u32, v36, v43);
	'l1: loop {
		'b6: {
			v50 = add_r(splat(a3.wrapping_mul(64u32).wrapping_add(v45) as u32), a4);
			v52 = clt_r(add_r(splat(v45 as u32), a4), splat(64u32 as u32));
			v53 = v52;
			v54 = and_r(v3, v53);
			v56 = lda_u32(add64(a0, splat64(212u64 as u64)), v54);
			v59 = and_r(v52, clt_r(v50, v56));
			v60 = and_r(v3, v59);
			v61 = bic_r(v3, v59);
			v62 = lda_u64(a1, v60);
			v64 = lda_u32(add64(a1, splat64(24u64 as u64)), v60);
			v65 = mul_r(splat(4u32 as u32), v50);
			v69 = lda_u32(add64(v62, cat_w(add_r(v64, v65), R([vdupq_n_u32(0); 1]))), v60);
			v70 = bsl_r(v61, splat((0i64 as i32) as u32), v69);
			v71 = fla((cx.fp as u64).wrapping_add(11520), 8);
			v73 = cne_r(v70, splat((0i64 as i32) as u32));
			v74 = bic_r(v3, v73);
			v75 = bsl_r(v74, splat(0u32 as u32), splat(1u32 as u32));
			v76 = fla((cx.fp as u64).wrapping_add(11776), 8);
			i6c64b8fab33e10a2(Cx { fp: cx.fp.wrapping_add(14336), ..cx }, v3, v75, a4, a5, a6);
			v78 = fla((cx.fp as u64).wrapping_add(17408), 8);
			cpyb((cx.fp as u64).wrapping_add(11776), (cx.fp as u64).wrapping_add(17408), &v3, 8);
			cpyb((cx.fp as u64).wrapping_add(11520), (cx.fp as u64).wrapping_add(11776), &v3, 8);
			v81 = fla((cx.fp as u64).wrapping_add(12032), 8);
			v82 = R(core::array::from_fn(|r| vcgtq_s32(vreinterpretq_s32_u32(v70.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r]))));
			v83 = v82;
			v84 = bic_r(v3, v83);
			v85 = bsl_r(v84, splat(0u32 as u32), splat(1u32 as u32));
			v86 = fla((cx.fp as u64).wrapping_add(12288), 8);
			i6c64b8fab33e10a2(Cx { fp: cx.fp.wrapping_add(14336), ..cx }, v3, v85, a4, a5, a6);
			cpyb((cx.fp as u64).wrapping_add(12288), (cx.fp as u64).wrapping_add(17408), &v3, 8);
			cpyb((cx.fp as u64).wrapping_add(12032), (cx.fp as u64).wrapping_add(12288), &v3, 8);
			v90 = and_r(v3, v73);
			v91 = any(&v90);
			if v91 {
				'b7: {
					v93 = ld_u32(((cx.fp as u64).wrapping_add(11520)) as *const u8, iota(0), 8);
					v94 = add_r(v46, v93);
					v95 = ld_u32(((cx.fp as u64).wrapping_add(12032)) as *const u8, iota(0), 8);
					v96 = add_r(v47, v95);
					v97 = lda_u64(a1, v90);
					v98 = lda_u64(a1, v90);
					v100 = lda_u32(add64(a1, splat64(16u64 as u64)), v90);
					v102 = lda_u32(add64(a1, splat64(20u64 as u64)), v90);
					v104 = lda_u32(add64(v98, splat64(16u64 as u64)), v90);
					v106 = cne_r(v104, splat(0u32 as u32));
					v107 = bic_r(v90, v106);
					v112 = lda_u32(add64(v97, cat_w(add_r(bsl_r(v107, v100, v102), v65), R([vdupq_n_u32(0); 1]))), v90);
					v113 = lda_u64(a1, v90);
					v115 = lda_u32(add64(a1, splat64(36u64 as u64)), v90);
					v116 = mul_r(splat(4u32 as u32), v94);
					sta_u32(add64(v113, cat_w(add_r(v115, v116), R([vdupq_n_u32(0); 1]))), v90, v112);
					v121 = lda_u64(a1, v90);
					v123 = lda_u32(add64(a1, splat64(40u64 as u64)), v90);
					v126 = add64(v121, cat_w(add_r(v123, v116), R([vdupq_n_u32(0); 1])));
					v127 = bic_r(v90, v83);
					sta_u32(v126, v90, bsl_r(v127, splat(4294967295u32 as u32), splat(1u32 as u32)));
					v130 = lda_u64(a1, v90);
					v132 = lda_u32(add64(a1, splat64(48u64 as u64)), v90);
					sta_u32(add64(v130, cat_w(add_r(v132, v116), R([vdupq_n_u32(0); 1]))), v90, v96);
					v137 = and_r(v90, v83);
					v138 = add64(a0, splat64(184u64 as u64));
					v139 = lda_u64(v138, v137);
					v141 = lda_u32(add64(v139, splat64(12u64 as u64)), v137);
					v144 = and_r(v82, cne_r(v141, splat(0u32 as u32)));
					v145 = and_r(v90, v144);
					v146 = bic_r(v90, v144);
					v147 = any(&v145);
					if v147 {
						v158 = lda_u64(a1, v145);
						v160 = lda_u32(add64(a1, splat64(60u64 as u64)), v145);
						sta_u32(add64(v158, cat_w(add_r(v160, mul_r(splat(4u32 as u32), v96)), R([vdupq_n_u32(0); 1]))), v145, v112);
						break 'b7;
					} else {
						break 'b7;
					}
				}
				v168 = any(&v146);
				if v168 {
					v170 = and_r(v146, v83);
					v171 = any(&v170);
					if v171 {
						v174 = lda_u64(v138, v170);
						v176 = lda_u32(add64(v174, splat64(0u64 as u64)), v170);
						(v179, v180) = (v170, 0u32);
						'l18: loop {
							v181 = any(&v179);
							if v181 {
								v184 = clt_r(splat(v180 as u32), v176);
								v185 = and_r(v179, v184);
								v186 = any(&v185);
								if v186 {
									v190 = lda_u64(add64(a2, splat64(336u64 as u64)), v185);
									v191 = lo::<1, 2>(v190);
									v192 = i6d214f3a16404c05(Cx { fp: cx.fp.wrapping_add(14336), ..cx }, v185, a0, v112, splat(v180 as u32));
									v193 = add_r(v191, splat(40u32 as u32));
									v195 = i6bad62e78096314f(Cx { fp: cx.fp.wrapping_add(16384), ..cx }, v185, a2, v193, v96, v180, v192);
									if v186 {
										v198 = v180.wrapping_add(1u32);
										(v179, v180) = (v185, v198);
										continue 'l18;
									} else {
										break 'b6;
									}
								} else {
									break 'b6;
								}
							} else {
								break 'b6;
							}
						}
					} else {
						break 'b6;
					}
				} else {
					break 'b6;
				}
			} else {
				break 'b6;
			}
		}
		v150 = fla((cx.fp as u64).wrapping_add(11524), 8);
		v151 = ld_u32(((cx.fp as u64).wrapping_add(11524)) as *const u8, iota(0), 8);
		v152 = add_r(v46, v151);
		v153 = fla((cx.fp as u64).wrapping_add(12036), 8);
		v154 = ld_u32(((cx.fp as u64).wrapping_add(12036)) as *const u8, iota(0), 8);
		v155 = add_r(v47, v154);
		v156 = any(&v3);
		if v156 {
			v201 = v45.wrapping_add(a5);
			if v156 {
				if ((v201 < 64u32)) {
					(v45, v46, v47) = (v201, v152, v155);
					continue 'l1;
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

/// `clif_bloom_may`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i95b4ee27c2e2c592(cx: Cx, k: R<1>, a0: R<2>, a1: R<1>, a2: R<2>) -> R<1> {
	let mut v4: R<1>;
	let mut v14: u64;
	let mut v16: R<1>;
	let mut v17: R<1>;
	let mut v18: bool;
	let mut v23: R<1>;
	let mut v28: R<1>;
	let mut v29: R<1>;
	let mut v30: R<1>;
	let mut v31: R<1>;
	let mut v32: bool;
	let mut v34: R<1>;
	let mut v36: R<1>;
	let mut v39: R<1>;
	let mut v42: R<1>;
	let mut v45: R<1>;
	let mut v47: R<1>;
	let mut v48: R<1>;
	let mut v50: R<1>;
	let mut v52: R<1>;
	let mut v57: R<2>;
	let mut v58: R<2>;
	let mut v63: R<1>;
	let mut v64: R<1>;
	let mut v66: R<1>;
	'b5: {
		v4 = k;
		v14 = (l64(a0)[first(&v4) & 15] as u64);
		v16 = eq64(a0, splat64(v14 as u64));
		v17 = bic_r(v4, v16);
		v18 = any(&v17);
		if v18 {
			v23 = lda_u32(add64(a0, cat_w(add_r(a1, splat(4u32 as u32)), R([vdupq_n_u32(0); 1]))), v4);
			v28 = cne_r(and_r(eq64(cat_w(v23, R([vdupq_n_u32(0); 1])), splat64(0u64 as u64)), splat(1)), splat((0i64 as i32) as u32));
			v29 = and_r(v4, v28);
			v30 = bic_r(v4, v28);
			v31 = bsl_r(v29, splat(1u32 as u32), splat(0u32 as u32));
			v32 = any(&v30);
			if v32 {
				v39 = lo::<1, 2>(shr64(a2, (32u64 as u32) % 64));
				v42 = and_r(v39, add_r(v23, splat(((18446744073709551615u64 as u32)) as u32)));
				v45 = lda_u32(add64(a0, cat_w(a1, R([vdupq_n_u32(0); 1]))), v30);
				v47 = v45;
				v48 = add_r(a1, splat(0u32 as u32));
				v50 = and_r(v48, splat(((18446744073709551608u64 as u32)) as u32));
				v52 = add_r(v50, mul_r(v47, splat(8u32 as u32)));
				v57 = lda_u64(add64(a0, cat_w(add_r(v52, R(core::array::from_fn(|r| vshlq_u32(v42.0[r], vdupq_n_s32((((3u32 as u32) % 32) as i32)))))), R([vdupq_n_u32(0); 1]))), v30);
				v58 = ia081d1de09991e14(Cx { fp: cx.fp.wrapping_add(7680), ..cx }, v30, a0, a1, a2);
				v63 = cne_r(and_r(eq64(and_r(v57, v58), v58), splat(1)), splat((0i64 as i32) as u32));
				v64 = bic_r(v30, v63);
				v66 = bsl_r(v30, bsl_r(v64, splat(0u32 as u32), splat(1u32 as u32)), v31);
				v36 = v66;
				break 'b5;
			} else {
				v36 = v31;
				break 'b5;
			}
		} else {
			v34 = id323151a1ca060b5(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v4, v14, a1, a2);
			v36 = v34;
			break 'b5;
		}
	}
	return v36;
}

