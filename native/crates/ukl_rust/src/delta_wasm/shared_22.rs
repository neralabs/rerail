//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use rerail_ukl_lanes::wasm::simd128::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::wasm::w8::*;
use super::shared::*;

/// `ch_lower`, called.
#[inline(never)]
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i4f2eaa11988cd5d5(cx: Cx, k: R<2>, a0: R<4>, a1: R<4>, a2: R<2>, a3: R<2>, a4: R<2>, a5: R<4>, a6: R<2>, a7: R<2>, a8: bool) -> R<2> {
	let mut v24: R<2>;
	let mut v34: R<2>;
	let mut v37: u32;
	let mut v43: i64;
	let mut v59: u64;
	let mut v61: R<2>;
	let mut v62: R<2>;
	let mut v63: u64;
	let mut v65: R<2>;
	let mut v66: R<2>;
	let mut v67: R<2>;
	let mut v68: u64;
	let mut v70: R<2>;
	let mut v71: R<2>;
	let mut v72: R<2>;
	let mut v73: bool;
	let mut v75: R<2>;
	let mut v77: R<2>;
	let mut v78: R<2>;
	let mut v79: R<2>;
	let mut v80: bool;
	let mut v82: R<2>;
	let mut v84: R<2>;
	let mut v86: R<4>;
	let mut v87: R<2>;
	let mut v88: R<4>;
	let mut v89: R<2>;
	let mut v90: R<4>;
	let mut v91: R<2>;
	let mut v92: R<4>;
	let mut v93: R<2>;
	let mut v95: R<2>;
	let mut v96: R<4>;
	let mut v98: R<2>;
	let mut v99: R<4>;
	let mut v101: R<2>;
	let mut v102: R<4>;
	let mut v103: R<4>;
	let mut v104: R<2>;
	let mut v108: R<2>;
	let mut v109: R<4>;
	let mut v110: R<4>;
	let mut v111: R<2>;
	let mut v112: R<2>;
	let mut v113: R<2>;
	let mut v114: R<2>;
	let mut v115: R<2>;
	let mut v116: bool;
	let mut v154: R<2>;
	let mut v156: R<2>;
	let mut v157: R<2>;
	let mut v158: bool;
	let mut v118: R<2>;
	let mut v119: R<2>;
	let mut v120: R<2>;
	let mut v121: R<2>;
	let mut v161: R<2>;
	let mut v162: R<4>;
	let mut v163: R<2>;
	let mut v164: R<4>;
	let mut v165: R<4>;
	let mut v166: R<2>;
	let mut v167: R<2>;
	let mut v168: R<4>;
	let mut v169: R<4>;
	let mut v170: R<2>;
	let mut v171: R<2>;
	let mut v172: R<2>;
	let mut v173: R<4>;
	let mut v174: R<2>;
	let mut v176: R<2>;
	let mut v177: R<2>;
	let mut v179: R<2>;
	let mut v180: R<2>;
	let mut v183: R<2>;
	let mut v184: R<2>;
	let mut v185: R<2>;
	let mut v186: R<2>;
	let mut v187: R<2>;
	let mut v189: R<2>;
	let mut v190: R<2>;
	let mut v191: bool;
	let mut v122: R<2>;
	let mut v125: R<2>;
	let mut v126: i64;
	let mut v127: R<2>;
	let mut v130: R<4>;
	let mut v135: R<4>;
	let mut v140: R<4>;
	let mut v141: R<2>;
	let mut v145: R<4>;
	let mut v146: R<4>;
	let mut v147: R<2>;
	let mut v149: R<2>;
	let mut v150: R<2>;
	let mut v151: R<2>;
	let mut v152: bool;
	let mut v194: R<2>;
	let mut v198: R<2>;
	let mut v199: u32;
	let mut v200: R<2>;
	let mut v202: R<2>;
	let mut v203: R<2>;
	let mut v204: bool;
	let mut v207: R<2>;
	let mut v254: R<2>;
	let mut v255: R<4>;
	let mut v257: R<2>;
	let mut v260: R<2>;
	let mut v215: R<4>;
	let mut v216: R<2>;
	let mut v217: R<2>;
	let mut v218: R<2>;
	let mut v219: R<2>;
	let mut v225: R<4>;
	let mut v226: R<2>;
	let mut v232: R<4>;
	let mut v251: R<2>;
	let mut v252: bool;
	let mut v261: R<2>;
	let mut v300: R<2>;
	let mut v301: u32;
	let mut v302: R<2>;
	let mut v303: R<2>;
	let mut v304: R<2>;
	let mut v293: R<2>;
	let mut v294: R<2>;
	let mut v295: R<2>;
	let mut v296: R<2>;
	let mut v305: bool;
	let mut v297: R<2>;
	let mut v298: bool;
	let mut v314: R<2>;
	let mut v315: R<2>;
	let mut v316: bool;
	let mut v307: R<2>;
	let mut v308: R<2>;
	let mut v309: R<2>;
	let mut v443: R<2>;
	let mut v444: u32;
	let mut v445: R<4>;
	let mut v446: R<2>;
	let mut v447: R<2>;
	let mut v448: R<2>;
	let mut v449: R<2>;
	let mut v450: R<2>;
	let mut v451: R<2>;
	let mut v320: R<2>;
	let mut v322: R<2>;
	let mut v323: R<2>;
	let mut v324: R<2>;
	let mut v325: R<2>;
	let mut v326: R<2>;
	let mut v327: bool;
	let mut v310: R<2>;
	let mut v311: bool;
	let mut v452: bool;
	let mut v330: R<4>;
	let mut v331: R<4>;
	let mut v332: R<2>;
	let mut v334: u32;
	let mut v338: R<4>;
	let mut v341: R<2>;
	let mut v342: R<2>;
	let mut v343: R<2>;
	let mut v344: bool;
	let mut v347: R<2>;
	let mut v348: R<2>;
	let mut v349: R<2>;
	let mut v436: R<2>;
	let mut v438: R<2>;
	let mut v461: R<2>;
	let mut v462: R<2>;
	let mut v463: bool;
	let mut v454: R<2>;
	let mut v455: R<2>;
	let mut v456: R<2>;
	let mut v353: R<4>;
	let mut v354: R<2>;
	let mut v356: R<2>;
	let mut v357: R<2>;
	let mut v358: R<2>;
	let mut v359: R<2>;
	let mut v365: R<2>;
	let mut v366: R<2>;
	let mut v367: bool;
	let mut v370: R<2>;
	let mut v371: R<2>;
	let mut v350: R<2>;
	let mut v351: bool;
	let mut v466: bool;
	let mut v457: R<2>;
	let mut v458: bool;
	let mut v388: R<2>;
	let mut v373: R<2>;
	let mut v374: R<2>;
	let mut v375: R<2>;
	let mut v376: R<2>;
	let mut v377: R<2>;
	let mut v379: R<2>;
	let mut v380: R<2>;
	let mut v381: R<2>;
	let mut v382: R<2>;
	let mut v383: R<2>;
	let mut v384: bool;
	let mut v426: u32;
	let mut v470: R<2>;
	let mut v473: R<2>;
	let mut v1351: R<2>;
	let mut v1352: bool;
	let mut v391: R<2>;
	let mut v394: R<2>;
	let mut v395: R<2>;
	let mut v398: R<2>;
	let mut v410: R<4>;
	let mut v411: R<4>;
	let mut v418: R<4>;
	let mut v419: R<4>;
	let mut v474: R<2>;
	let mut v475: R<2>;
	let mut v476: R<2>;
	let mut v477: R<2>;
	let mut v478: bool;
	let mut v1402: R<2>;
	let mut v1404: R<2>;
	let mut v1405: R<2>;
	let mut v1408: R<2>;
	let mut v1409: R<2>;
	let mut v480: bool;
	let mut v483: R<2>;
	let mut v1410: R<2>;
	let mut v1411: bool;
	let mut v505: R<2>;
	let mut v503: R<2>;
	let mut v487: R<4>;
	let mut v488: R<2>;
	let mut v491: R<2>;
	let mut v492: R<2>;
	let mut v493: R<2>;
	let mut v498: R<2>;
	let mut v499: bool;
	let mut v1456: R<2>;
	let mut v1457: u32;
	let mut v1458: R<2>;
	let mut v1459: R<2>;
	let mut v1460: R<2>;
	let mut v506: R<2>;
	let mut v508: R<2>;
	let mut v509: u32;
	let mut v510: R<2>;
	let mut v709: R<2>;
	let mut v710: R<2>;
	let mut v713: R<2>;
	let mut v1461: bool;
	let mut v511: bool;
	let mut v714: R<4>;
	let mut v715: R<4>;
	let mut v716: R<2>;
	let mut v717: R<4>;
	let mut v719: R<2>;
	let mut v720: R<4>;
	let mut v721: R<2>;
	let mut v722: R<4>;
	let mut v723: R<2>;
	let mut v724: R<4>;
	let mut v725: R<4>;
	let mut v726: R<2>;
	let mut v728: R<2>;
	let mut v729: R<2>;
	let mut v730: bool;
	let mut v1470: R<2>;
	let mut v1471: R<2>;
	let mut v1472: bool;
	let mut v1463: R<2>;
	let mut v1464: R<2>;
	let mut v1465: R<2>;
	let mut v517: R<2>;
	let mut v521: R<2>;
	let mut v522: R<2>;
	let mut v523: bool;
	let mut v513: R<2>;
	let mut v732: R<4>;
	let mut v734: R<2>;
	let mut v736: R<2>;
	let mut v737: R<2>;
	let mut v738: R<2>;
	let mut v739: R<2>;
	let mut v740: R<2>;
	let mut v741: R<2>;
	let mut v742: R<2>;
	let mut v745: R<2>;
	let mut v746: R<2>;
	let mut v747: R<2>;
	let mut v748: R<2>;
	let mut v1476: R<2>;
	let mut v1478: R<2>;
	let mut v1479: R<2>;
	let mut v1480: R<2>;
	let mut v1481: R<2>;
	let mut v1482: R<2>;
	let mut v1483: bool;
	let mut v1466: R<2>;
	let mut v1467: bool;
	let mut v526: u64;
	let mut v529: R<2>;
	let mut v530: R<2>;
	let mut v531: R<2>;
	let mut v532: bool;
	let mut v514: R<2>;
	let mut v515: R<2>;
	let mut v567: R<2>;
	let mut v568: u32;
	let mut v569: R<2>;
	let mut v749: R<2>;
	let mut v750: R<2>;
	let mut v751: bool;
	let mut v1486: R<4>;
	let mut v1487: R<4>;
	let mut v1488: R<2>;
	let mut v1489: R<2>;
	let mut v1491: R<2>;
	let mut v1493: R<2>;
	let mut v1494: R<2>;
	let mut v1495: R<2>;
	let mut v1496: bool;
	let mut v1499: R<2>;
	let mut v1500: R<2>;
	let mut v1501: R<2>;
	let mut v1584: R<2>;
	let mut v1586: R<2>;
	let mut v535: R<2>;
	let mut v538: R<2>;
	let mut v539: R<2>;
	let mut v540: R<2>;
	let mut v545: R<2>;
	let mut v546: bool;
	let mut v549: R<2>;
	let mut v570: bool;
	let mut v755: R<2>;
	let mut v756: R<2>;
	let mut v757: R<2>;
	let mut v758: R<2>;
	let mut v759: R<2>;
	let mut v760: R<2>;
	let mut v1505: R<4>;
	let mut v1506: R<2>;
	let mut v1508: R<2>;
	let mut v1509: R<2>;
	let mut v1510: R<2>;
	let mut v1511: R<2>;
	let mut v1512: R<2>;
	let mut v1513: R<2>;
	let mut v1519: R<2>;
	let mut v1520: R<2>;
	let mut v1523: R<2>;
	let mut v1524: R<2>;
	let mut v1525: R<2>;
	let mut v1526: R<2>;
	let mut v1502: R<2>;
	let mut v1503: bool;
	let mut v556: R<2>;
	let mut v557: R<2>;
	let mut v560: R<2>;
	let mut v550: R<2>;
	let mut v551: R<2>;
	let mut v552: R<2>;
	let mut v553: R<2>;
	let mut v554: bool;
	let mut v581: R<2>;
	let mut v584: R<2>;
	let mut v585: R<2>;
	let mut v586: bool;
	let mut v572: R<2>;
	let mut v765: R<2>;
	let mut v768: R<2>;
	let mut v761: R<2>;
	let mut v762: bool;
	let mut v1528: R<2>;
	let mut v1529: R<2>;
	let mut v1530: R<2>;
	let mut v1531: R<2>;
	let mut v1532: R<2>;
	let mut v1534: R<2>;
	let mut v1535: R<2>;
	let mut v1536: R<2>;
	let mut v1537: R<2>;
	let mut v1538: R<2>;
	let mut v1539: bool;
	let mut v1575: u32;
	let mut v561: R<2>;
	let mut v562: R<2>;
	let mut v564: u32;
	let mut v589: u64;
	let mut v593: R<2>;
	let mut v594: R<2>;
	let mut v595: R<2>;
	let mut v596: R<2>;
	let mut v597: bool;
	let mut v574: R<2>;
	let mut v577: R<2>;
	let mut v578: R<2>;
	let mut v579: bool;
	let mut v769: R<2>;
	let mut v770: R<2>;
	let mut v772: R<2>;
	let mut v773: R<2>;
	let mut v774: R<2>;
	let mut v775: R<2>;
	let mut v777: R<2>;
	let mut v778: R<2>;
	let mut v781: R<2>;
	let mut v783: R<2>;
	let mut v784: u32;
	let mut v785: R<2>;
	let mut v786: R<2>;
	let mut v787: R<2>;
	let mut v788: R<2>;
	let mut v789: R<2>;
	let mut v1348: u32;
	let mut v1543: R<2>;
	let mut v1559: R<4>;
	let mut v1560: R<4>;
	let mut v1567: R<4>;
	let mut v1568: R<4>;
	let mut v600: u32;
	let mut v603: R<4>;
	let mut v604: R<2>;
	let mut v605: R<2>;
	let mut v608: R<2>;
	let mut v609: R<2>;
	let mut v610: R<2>;
	let mut v615: R<2>;
	let mut v616: bool;
	let mut v790: bool;
	let mut v619: R<2>;
	let mut v620: R<2>;
	let mut v623: R<2>;
	let mut v801: R<2>;
	let mut v802: R<2>;
	let mut v803: bool;
	let mut v792: R<2>;
	let mut v793: R<2>;
	let mut v794: R<2>;
	let mut v795: R<2>;
	let mut v796: R<2>;
	let mut v624: R<4>;
	let mut v625: R<2>;
	let mut v627: R<2>;
	let mut v630: R<2>;
	let mut v631: R<2>;
	let mut v632: bool;
	let mut v806: R<4>;
	let mut v808: R<2>;
	let mut v810: R<2>;
	let mut v811: R<2>;
	let mut v812: R<2>;
	let mut v813: R<2>;
	let mut v814: R<2>;
	let mut v815: bool;
	let mut v797: R<2>;
	let mut v798: bool;
	let mut v634: R<2>;
	let mut v637: R<2>;
	let mut v638: u32;
	let mut v639: R<2>;
	let mut v818: R<4>;
	let mut v819: R<4>;
	let mut v820: R<2>;
	let mut v822: R<2>;
	let mut v823: R<2>;
	let mut v824: R<2>;
	let mut v825: R<2>;
	let mut v826: R<2>;
	let mut v827: bool;
	let mut v830: R<2>;
	let mut v831: R<2>;
	let mut v832: R<2>;
	let mut v833: R<2>;
	let mut v861: R<2>;
	let mut v862: R<2>;
	let mut v863: bool;
	let mut v640: bool;
	let mut v837: R<2>;
	let mut v838: R<2>;
	let mut v839: R<2>;
	let mut v840: bool;
	let mut v834: R<2>;
	let mut v835: bool;
	let mut v866: R<2>;
	let mut v867: R<2>;
	let mut v870: R<2>;
	let mut v642: bool;
	let mut v843: R<4>;
	let mut v844: R<2>;
	let mut v846: R<2>;
	let mut v849: R<2>;
	let mut v858: u32;
	let mut v871: R<2>;
	let mut v872: bool;
	let mut v646: R<2>;
	let mut v649: R<2>;
	let mut v850: R<2>;
	let mut v851: R<2>;
	let mut v852: R<2>;
	let mut v854: R<2>;
	let mut v855: R<2>;
	let mut v856: R<2>;
	let mut v881: R<2>;
	let mut v882: u32;
	let mut v883: R<2>;
	let mut v876: R<2>;
	let mut v877: R<2>;
	let mut v878: R<2>;
	let mut v879: R<2>;
	let mut v650: R<2>;
	let mut v651: R<2>;
	let mut v652: bool;
	let mut v884: bool;
	let mut v657: R<2>;
	let mut v658: R<2>;
	let mut v659: R<2>;
	let mut v660: R<2>;
	let mut v661: R<2>;
	let mut v662: R<2>;
	let mut v663: bool;
	let mut v905: bool;
	let mut v886: R<2>;
	let mut v947: R<2>;
	let mut v948: R<2>;
	let mut v949: R<2>;
	let mut v952: R<2>;
	let mut v953: R<2>;
	let mut v954: R<2>;
	let mut v955: R<2>;
	let mut v956: R<2>;
	let mut v957: R<2>;
	let mut v958: R<2>;
	let mut v960: R<2>;
	let mut v962: R<2>;
	let mut v963: R<2>;
	let mut v965: R<2>;
	let mut v966: R<2>;
	let mut v967: bool;
	let mut v970: R<2>;
	let mut v971: R<2>;
	let mut v972: R<2>;
	let mut v973: R<2>;
	let mut v974: R<2>;
	let mut v666: R<2>;
	let mut v669: R<2>;
	let mut v670: R<2>;
	let mut v671: R<2>;
	let mut v676: R<2>;
	let mut v677: bool;
	let mut v680: R<4>;
	let mut v909: R<2>;
	let mut v912: R<2>;
	let mut v887: R<2>;
	let mut v889: R<2>;
	let mut v890: R<2>;
	let mut v891: R<2>;
	let mut v892: R<2>;
	let mut v893: R<2>;
	let mut v894: R<2>;
	let mut v896: R<2>;
	let mut v897: R<2>;
	let mut v898: R<2>;
	let mut v899: R<2>;
	let mut v900: R<2>;
	let mut v901: R<2>;
	let mut v902: R<2>;
	let mut v903: R<2>;
	let mut v979: R<2>;
	let mut v982: R<2>;
	let mut v983: R<2>;
	let mut v984: R<2>;
	let mut v985: bool;
	let mut v975: R<2>;
	let mut v976: R<2>;
	let mut v977: bool;
	let mut v699: R<2>;
	let mut v700: R<2>;
	let mut v703: R<2>;
	let mut v681: R<4>;
	let mut v686: R<2>;
	let mut v688: R<2>;
	let mut v690: R<2>;
	let mut v693: R<2>;
	let mut v694: R<2>;
	let mut v695: R<2>;
	let mut v696: R<2>;
	let mut v697: bool;
	let mut v913: R<2>;
	let mut v914: R<2>;
	let mut v915: bool;
	let mut v988: R<2>;
	let mut v989: R<2>;
	let mut v990: bool;
	let mut v993: R<2>;
	let mut v1023: R<2>;
	let mut v1026: R<2>;
	let mut v1027: R<2>;
	let mut v1028: bool;
	let mut v704: R<4>;
	let mut v706: u32;
	let mut v921: R<4>;
	let mut v922: R<2>;
	let mut v924: R<2>;
	let mut v925: R<2>;
	let mut v926: R<2>;
	let mut v927: bool;
	let mut v1007: R<2>;
	let mut v1008: R<2>;
	let mut v1009: R<2>;
	let mut v1010: bool;
	let mut v1013: R<2>;
	let mut v996: R<2>;
	let mut v997: R<2>;
	let mut v998: R<2>;
	let mut v999: R<2>;
	let mut v1002: R<2>;
	let mut v1003: R<2>;
	let mut v1005: R<2>;
	let mut v1032: R<2>;
	let mut v1033: R<2>;
	let mut v1034: bool;
	let mut v1037: R<2>;
	let mut v1038: R<2>;
	let mut v930: R<2>;
	let mut v933: R<2>;
	let mut v936: R<2>;
	let mut v1016: R<2>;
	let mut v1017: R<2>;
	let mut v1020: R<2>;
	let mut v1014: R<2>;
	let mut v1090: R<2>;
	let mut v1091: R<2>;
	let mut v1093: R<2>;
	let mut v1094: R<2>;
	let mut v1096: R<2>;
	let mut v1097: R<2>;
	let mut v1101: R<2>;
	let mut v1104: R<2>;
	let mut v1048: R<4>;
	let mut v1061: R<4>;
	let mut v1063: R<2>;
	let mut v1071: R<4>;
	let mut v1072: R<4>;
	let mut v1079: R<4>;
	let mut v1203: R<2>;
	let mut v1204: u32;
	let mut v1205: R<2>;
	let mut v937: R<2>;
	let mut v938: R<2>;
	let mut v939: R<2>;
	let mut v940: R<2>;
	let mut v941: bool;
	let mut v1021: R<2>;
	let mut v1106: R<2>;
	let mut v1107: R<2>;
	let mut v1108: bool;
	let mut v1206: bool;
	let mut v943: u32;
	let mut v1110: R<4>;
	let mut v1112: R<2>;
	let mut v1113: R<2>;
	let mut v1114: R<2>;
	let mut v1115: R<2>;
	let mut v1116: bool;
	let mut v1119: R<2>;
	let mut v1225: R<2>;
	let mut v1226: R<2>;
	let mut v1227: bool;
	let mut v1208: R<2>;
	let mut v1126: R<4>;
	let mut v1127: R<4>;
	let mut v1128: R<2>;
	let mut v1130: R<2>;
	let mut v1133: R<2>;
	let mut v1121: R<2>;
	let mut v1122: R<2>;
	let mut v1123: R<2>;
	let mut v1124: bool;
	let mut v1230: R<4>;
	let mut v1232: R<2>;
	let mut v1233: R<4>;
	let mut v1234: R<4>;
	let mut v1235: R<2>;
	let mut v1236: R<2>;
	let mut v1238: R<2>;
	let mut v1242: R<4>;
	let mut v1245: R<2>;
	let mut v1246: R<2>;
	let mut v1247: bool;
	let mut v1218: R<2>;
	let mut v1220: R<2>;
	let mut v1221: R<2>;
	let mut v1222: R<2>;
	let mut v1134: R<2>;
	let mut v1135: R<2>;
	let mut v1136: bool;
	let mut v1185: R<2>;
	let mut v1188: R<2>;
	let mut v1250: R<4>;
	let mut v1251: R<2>;
	let mut v1252: R<2>;
	let mut v1255: R<2>;
	let mut v1256: R<2>;
	let mut v1257: R<2>;
	let mut v1258: R<2>;
	let mut v1263: R<4>;
	let mut v1264: R<2>;
	let mut v1265: R<2>;
	let mut v1266: bool;
	let mut v1269: R<2>;
	let mut v1270: R<2>;
	let mut v1138: R<4>;
	let mut v1139: R<4>;
	let mut v1140: R<2>;
	let mut v1142: R<2>;
	let mut v1143: R<2>;
	let mut v1144: bool;
	let mut v1193: R<2>;
	let mut v1194: R<2>;
	let mut v1195: R<2>;
	let mut v1196: R<2>;
	let mut v1197: R<2>;
	let mut v1198: R<2>;
	let mut v1199: R<2>;
	let mut v1309: R<2>;
	let mut v1310: R<2>;
	let mut v1311: R<2>;
	let mut v1312: R<2>;
	let mut v1313: R<2>;
	let mut v1314: R<2>;
	let mut v1315: bool;
	let mut v1271: R<2>;
	let mut v1273: R<2>;
	let mut v1276: R<2>;
	let mut v1277: R<2>;
	let mut v1280: R<2>;
	let mut v1292: R<4>;
	let mut v1293: R<4>;
	let mut v1300: R<4>;
	let mut v1301: R<4>;
	let mut v1306: R<2>;
	let mut v1307: bool;
	let mut v1152: R<2>;
	let mut v1154: R<2>;
	let mut v1155: R<2>;
	let mut v1156: R<2>;
	let mut v1157: R<2>;
	let mut v1158: bool;
	let mut v1319: R<2>;
	let mut v1322: R<2>;
	let mut v1323: R<2>;
	let mut v1324: R<2>;
	let mut v1325: bool;
	let mut v1345: u32;
	let mut v1162: R<2>;
	let mut v1164: R<2>;
	let mut v1165: R<2>;
	let mut v1167: R<2>;
	let mut v1168: R<2>;
	let mut v1170: R<2>;
	let mut v1171: R<2>;
	let mut v1176: R<2>;
	let mut v1179: R<2>;
	let mut v1328: R<2>;
	let mut v1331: R<2>;
	let mut v1180: R<2>;
	let mut v1181: R<2>;
	let mut v1182: R<2>;
	let mut v1332: bool;
	let mut v1335: R<2>;
	let mut v1336: R<2>;
	let mut v1339: R<2>;
	let mut v1342: R<2>;
	'b5: {
		v24 = k;
		v34 = R([vdupq_n_u32(0); 2]);
		v37 = 0u32;
		v43 = 0i64;
		v59 = (l64(a0)[first(&v24) & 7] as u64);
		v61 = eq64(a0, splat64(v59 as u64));
		v62 = bic_r(v24, v61);
		v63 = (l64(a1)[first(&v24) & 7] as u64);
		v65 = eq64(a1, splat64(v63 as u64));
		v66 = bic_r(v24, v65);
		v67 = orr_r(v62, v66);
		v68 = (l64(a5)[first(&v24) & 7] as u64);
		v70 = eq64(a5, splat64(v68 as u64));
		v71 = bic_r(v24, v70);
		v72 = orr_r(v67, v71);
		v73 = any(&v72);
		if v73 {
			v75 = i94958e2e818b194b(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v24, a0, a2);
			v77 = ceq_r(v75, splat(4294967295u32 as u32));
			v78 = and_r(v24, v77);
			v79 = bic_r(v24, v78);
			v80 = any(&v79);
			if v80 {
				v86 = add64(a0, splat64(176u64 as u64));
				v87 = lda_u32(v86, v79);
				v88 = i5d83fee86b5c4c99(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v79, a0, v87, a2, splat(0u32 as u32));
				v89 = lda_u32(v86, v79);
				v90 = i5d83fee86b5c4c99(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v79, a0, v89, a2, splat(1u32 as u32));
				v91 = lda_u32(v86, v79);
				v92 = i5d83fee86b5c4c99(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v79, a0, v91, a2, splat(2u32 as u32));
				v93 = iba071bf40bb531bb(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v79, a0, a1, v88, v90);
				v95 = lda_u32(add64(a1, splat64(436u64 as u64)), v79);
				v96 = cat_w(v95, R([vdupq_n_u32(0); 2]));
				v98 = lda_u32(add64(a1, splat64(432u64 as u64)), v79);
				v99 = cat_w(v98, R([vdupq_n_u32(0); 2]));
				v101 = lda_u32(add64(a1, splat64(440u64 as u64)), v79);
				v102 = cat_w(v101, R([vdupq_n_u32(0); 2]));
				v103 = fla((cx.fp as u64).wrapping_add(12544), 4);
				v104 = i787b4e3889e15776(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v79, a0, v88, v90, splat(if true { u32::MAX } else { 0 }), splat64((0i64 as i64) as u64), splat64((0i64 as i64) as u64));
				{ let i = words2(iota(0)); stj_u32(v79, v104, |j| (((cx.fp as u64).wrapping_add(12544)).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
				(v108, v109, v110, v111, v112, v113, v114, v115) = (v79, splat64((0i64 as i64) as u64), splat64((0i64 as i64) as u64), splat(if true { u32::MAX } else { 0 }), splat(0u32 as u32), splat(4294967295u32 as u32), splat(0u32 as u32), splat(4294967295u32 as u32));
				'l6: loop {
					'b11: {
						v116 = any(&v108);
						if v116 {
							v154 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((cx.fp as u64).wrapping_add(12544)) as *const u32).add(4 * r))));
							v156 = cne_r(v154, splat(4294967295u32 as u32));
							v157 = and_r(v108, v156);
							v158 = any(&v157);
							if v158 {
								v161 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((cx.fp as u64).wrapping_add(12544)) as *const u32).add(4 * r))));
								v162 = add64(a0, splat64(180u64 as u64));
								v163 = lda_u32(v162, v157);
								v164 = i5d83fee86b5c4c99(Cx { fp: cx.fp.wrapping_add(28160), ..cx }, v157, a0, v163, v161, splat(2u32 as u32));
								v165 = bsl_w(v157, v164, v109);
								v166 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((cx.fp as u64).wrapping_add(12544)) as *const u32).add(4 * r))));
								v167 = lda_u32(v162, v157);
								v168 = i5d83fee86b5c4c99(Cx { fp: cx.fp.wrapping_add(28160), ..cx }, v157, a0, v167, v166, splat(3u32 as u32));
								v169 = bsl_w(v157, v168, v110);
								v170 = bsl_r(v157, splat(if false { u32::MAX } else { 0 }), v111);
								v171 = lda_u32(v162, v157);
								v172 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((cx.fp as u64).wrapping_add(12544)) as *const u32).add(4 * r))));
								v173 = i5d83fee86b5c4c99(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v157, a0, v171, v172, splat(4u32 as u32));
								v174 = i014d6016b5efcb27(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v157, a1, v173);
								v176 = ceq_r(v174, R([vdupq_n_u32(0); 2]));
								v177 = and_r(v157, v176);
								v179 = bsl_r(v177, add_r(v112, splat(1u32 as u32)), v112);
								v180 = cgt_r(a3, splat(0u32 as u32));
								v183 = and_r(v180, ceq_r(v179, a3));
								v184 = and_r(v177, v183);
								v185 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((cx.fp as u64).wrapping_add(12544)) as *const u32).add(4 * r))));
								v186 = bsl_r(v184, v185, v113);
								v187 = bsl_r(v184, v114, v115);
								v189 = bsl_r(v157, add_r(v114, splat(1u32 as u32)), v114);
								v190 = bic_r(v157, v78);
								v191 = any(&v190);
								if v191 {
									v194 = i787b4e3889e15776(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v190, a0, v88, v90, v170, v165, v169);
									{ let i = words2(iota(0)); stj_u32(v190, v194, |j| (((cx.fp as u64).wrapping_add(12544)).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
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
						v122 = ceq_r(v93, R([vdupq_n_u32(0); 2]));
						v125 = and_r(v122, ceq_r(a3, add_r(v118, splat(1u32 as u32))));
						v126 = ((-1i64 as i32) as i64);
						v127 = i6425cbd36bd29bc5(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v79, a0, v88, v90, splat64(v126 as u64), splat64(v126 as u64));
						v130 = add64(a1, cat_w(add_r(a4, splat(0u32 as u32)), R([vdupq_n_u32(0); 2])));
						sta_u32(v130, v79, (lo::<2, 4>(v88)));
						v135 = add64(a1, cat_w(add_r(a4, splat(4u32 as u32)), R([vdupq_n_u32(0); 2])));
						sta_u32(v135, v79, (lo::<2, 4>(v90)));
						v140 = add64(a1, cat_w(add_r(a4, splat(8u32 as u32)), R([vdupq_n_u32(0); 2])));
						v141 = lo::<2, 4>(v92);
						sta_u32(v140, v79, v141);
						v145 = add64(a1, cat_w(add_r(a4, splat(12u32 as u32)), R([vdupq_n_u32(0); 2])));
						v146 = add64(a0, splat64(204u64 as u64));
						v147 = lda_u32(v146, v79);
						v149 = ceq_r(v147, splat(4294967295u32 as u32));
						v150 = and_r(v79, v149);
						v151 = bic_r(v79, v150);
						v152 = any(&v151);
						if v152 {
							'b19: {
								v198 = lda_u32(v146, v151);
								v199 = (words2(v198)[first(&v151) & 7] as u32);
								v200 = i3bb9bfd15b86a7c7(Cx { fp: cx.fp.wrapping_add(28672), ..cx }, v151, a0, v199, 0u32, v88);
								v202 = ceq_r(v200, splat(4294967295u32 as u32));
								v203 = bic_r(v151, v202);
								v204 = any(&v203);
								if v204 {
									v254 = lda_u32(v146, v203);
									v255 = i5d83fee86b5c4c99(Cx { fp: cx.fp.wrapping_add(28672), ..cx }, v203, a0, v254, v200, splat(1u32 as u32));
									v257 = bsl_r(v203, (lo::<2, 4>(v255)), splat(4294967295u32 as u32));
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
						sta_u32(add64(a1, cat_w(add_r(a4, splat(16u32 as u32)), R([vdupq_n_u32(0); 2]))), v79, v119);
						v215 = add64(a1, cat_w(add_r(a4, splat(20u32 as u32)), R([vdupq_n_u32(0); 2])));
						v216 = v93;
						v217 = bic_r(v79, v216);
						v218 = v125;
						v219 = bic_r(v217, v218);
						sta_u32(v215, v79, bsl_r(v217, bsl_r(v219, splat(1u32 as u32), splat(2u32 as u32)), splat(0u32 as u32)));
						v225 = add64(a1, cat_w(add_r(a4, splat(24u32 as u32)), R([vdupq_n_u32(0); 2])));
						v226 = bic_r(v79, v218);
						sta_u32(v225, v79, add_r(v120, bsl_r(v226, splat(0u32 as u32), splat(1u32 as u32))));
						v232 = add64(a1, cat_w(add_r(a4, splat(28u32 as u32)), R([vdupq_n_u32(0); 2])));
						sta_u32(v232, v79, splat(0u32 as u32));
						sta_u32(add64(a1, cat_w(add_r(a4, splat(32u32 as u32)), R([vdupq_n_u32(0); 2]))), v79, v127);
						sta_u32(add64(a1, cat_w(add_r(a4, splat(36u32 as u32)), R([vdupq_n_u32(0); 2]))), v79, a2);
						sta_u32(add64(a1, cat_w(add_r(a4, splat(40u32 as u32)), R([vdupq_n_u32(0); 2]))), v79, a3);
						sta_u32(add64(a1, cat_w(add_r(a4, splat(44u32 as u32)), R([vdupq_n_u32(0); 2]))), v79, splat(0u32 as u32));
						{ let i = words2(iota(0)); stj_u32(v79, splat(0u32 as u32), |j| (((cx.fp as u64).wrapping_add(12544)).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
						v251 = and_r(v79, v218);
						v252 = any(&v251);
						if v252 {
							sta_u32(add64(a1, cat_w(add_r(a4, splat(48u32 as u32)), R([vdupq_n_u32(0); 2]))), v251, splat(7u32 as u32));
							sta_u32(add64(a1, cat_w(add_r(a4, splat(52u32 as u32)), R([vdupq_n_u32(0); 2]))), v251, v141);
							sta_u32(add64(a1, cat_w(add_r(a4, splat(56u32 as u32)), R([vdupq_n_u32(0); 2]))), v251, v127);
							sta_u32(add64(a1, cat_w(add_r(a4, splat(60u32 as u32)), R([vdupq_n_u32(0); 2]))), v251, splat(511u32 as u32));
							sta_u32(add64(a1, cat_w(add_r(a4, splat(64u32 as u32)), R([vdupq_n_u32(0); 2]))), v251, splat(4294967295u32 as u32));
							sta_u32(add64(a1, cat_w(add_r(a4, splat(68u32 as u32)), R([vdupq_n_u32(0); 2]))), v251, splat(4294967295u32 as u32));
							sta_u32(add64(a1, cat_w(add_r(a4, splat(72u32 as u32)), R([vdupq_n_u32(0); 2]))), v251, splat(0u32 as u32));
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
												v320 = i44d1ee691d2131c2(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v315, a0, v88, v90, splat64(v126 as u64), splat64(v126 as u64), splat64(((v301 as i64)) as u64));
												v322 = ceq_r(v320, splat(4294967295u32 as u32));
												v323 = and_r(v315, v322);
												v324 = bsl_r(v323, splat(8u32 as u32), v302);
												v325 = orr_r(v303, v323);
												v326 = bic_r(v315, v325);
												v327 = any(&v326);
												if v327 {
													'b46: {
														v330 = cat_w(v320, R([vdupq_n_u32(0); 2]));
														v331 = fla((cx.fp as u64).wrapping_add(14080), 8);
														v332 = icd9069b3b1809b11(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v326, a0, v88, v330, v331);
														v334 = 20u32.wrapping_add(4u32.wrapping_mul(v301));
														v338 = add64(a1, cat_w(add_r(a4, splat(4u32.wrapping_mul(v334) as u32)), R([vdupq_n_u32(0); 2])));
														sta_u32(v338, v326, splat(0u32 as u32));
														v341 = ceq_r(v332, splat(1u32 as u32));
														v342 = and_r(v326, v341);
														v343 = bic_r(v326, v341);
														v344 = any(&v342);
														if v344 {
															v353 = ld64n((cx.fp as u64).wrapping_add(14080) as u64);
															v354 = iea462cc8a5394938(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v342, a1, a4, v334, v353);
															v356 = cne_r(v354, splat(4294967295u32 as u32));
															v357 = and_r(v342, v356);
															v358 = bic_r(v342, v356);
															v359 = bsl_r(v357, splat(3u32 as u32), v332);
															v365 = lda_u32(add64(a1, cat_w(add_r(a4, mul_r(splat(4u32 as u32), add_r(v354, splat(1u32 as u32)))), R([vdupq_n_u32(0); 2]))), v357);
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
														sta_u32(add64(a1, cat_w(add_r(a4, splat(4u32.wrapping_mul(v334.wrapping_add(1u32)) as u32)), R([vdupq_n_u32(0); 2]))), v383, v371);
														v410 = add64(a1, cat_w(add_r(a4, splat(4u32.wrapping_mul(v334.wrapping_add(2u32)) as u32)), R([vdupq_n_u32(0); 2])));
														v411 = ld64n((cx.fp as u64).wrapping_add(14080) as u64);
														sta_u32(v410, v383, (lo::<2, 4>(v411)));
														v418 = add64(a1, cat_w(add_r(a4, splat(4u32.wrapping_mul(v334.wrapping_add(3u32)) as u32)), R([vdupq_n_u32(0); 2])));
														v419 = ld64n((cx.fp as u64).wrapping_add(14080) as u64);
														sta_u32(v418, v383, (lo::<2, 4>(shr64(v419, (32u64 as u32) % 64))));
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
									sta_u32(add64(a1, cat_w(add_r(a4, splat(76u32 as u32)), R([vdupq_n_u32(0); 2]))), v310, v308);
									v436 = bsl_r(v310, add_r(splat(12u32 as u32), add_r(splat(8u32 as u32), mul_r(splat(4u32 as u32), v127))), splat(12u32 as u32));
									{ let i = words2(iota(0)); stj_u32(v310, splat(1u32 as u32), |j| (((cx.fp as u64).wrapping_add(12544)).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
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
																			v545 = lda_u32(add64(a5, cat_w(add_r(a7, splat(4u32.wrapping_mul(v509) as u32)), R([vdupq_n_u32(0); 2]))), v539);
																			v546 = any(&v540);
																			if v546 {
																				v556 = icb434ce01828c263(Cx { fp: cx.fp.wrapping_add(29184), ..cx }, v540, a0, v88, v90, splat(v509 as u32));
																				v557 = bsl_r(v540, v556, v545);
																				v560 = v557;
																				break 'b108;
																			} else {
																				v560 = v545;
																				break 'b108;
																			}
																		}
																		v561 = i330e2d20030f37b1(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v531, a0, a1, a4, v446, v88, v90, v560, v93, v125, v92);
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
														v577 = and_r(v574, ceq_r(v515, R([vdupq_n_u32(0); 2])));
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
																v615 = lda_u32(add64(a5, cat_w(add_r(a7, mul_r(splat(4u32 as u32), v572)), R([vdupq_n_u32(0); 2]))), v609);
																v616 = any(&v610);
																if v616 {
																	v619 = icb434ce01828c263(Cx { fp: cx.fp.wrapping_add(29184), ..cx }, v610, a0, v88, v90, v572);
																	v620 = bsl_r(v610, v619, v615);
																	v623 = v620;
																	break 'b128;
																} else {
																	v623 = v615;
																	break 'b128;
																}
															}
															v624 = i5d83fee86b5c4c99(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v578, a0, v604, v623, splat(4u32 as u32));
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
																				v657 = lda_u8(add64(a5, cat_w(add_r(a6, splat(v638 as u32)), R([vdupq_n_u32(0); 2]))), v651);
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
																						v676 = lda_u32(add64(a5, cat_w(add_r(a7, mul_r(splat(4u32 as u32), v658)), R([vdupq_n_u32(0); 2]))), v670);
																						v677 = any(&v671);
																						if v677 {
																							v699 = icb434ce01828c263(Cx { fp: cx.fp.wrapping_add(29184), ..cx }, v671, a0, v88, v90, v658);
																							v700 = bsl_r(v671, v699, v676);
																							v703 = v700;
																							break 'b181;
																						} else {
																							v703 = v676;
																							break 'b181;
																						}
																					}
																					v704 = i5d83fee86b5c4c99(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v661, a0, v666, v703, splat(4u32 as u32));
																					v680 = v704;
																					break 'b175;
																				} else {
																					v680 = splat64(v43 as u64);
																					break 'b175;
																				}
																			}
																			v681 = bsl_w(v662, v96, v680);
																			v686 = and_r(v659, eq64(and_r(shrv64(v445, and_r(lo::<2, 4>(cat_w(v657, R([vdupq_n_u32(0); 2]))), splat(63))), splat64(1u64 as u64)), splat64(0u64 as u64)));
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
											v487 = bsl_w(v462, orr_r(v445, shlv64(splat64(1u64 as u64), and_r(lo::<2, 4>(cat_w(v483, R([vdupq_n_u32(0); 2]))), splat(63)))), v445);
											v488 = cne_r(a7, splat(4294967295u32 as u32));
											v491 = and_r(v488, clt_r(v483, splat(64u32 as u32)));
											v492 = and_r(v462, v491);
											v493 = bic_r(v462, v491);
											v498 = lda_u32(add64(a5, cat_w(add_r(a7, mul_r(splat(4u32 as u32), v483)), R([vdupq_n_u32(0); 2]))), v492);
											v499 = any(&v493);
											if v499 {
												v709 = icb434ce01828c263(Cx { fp: cx.fp.wrapping_add(29184), ..cx }, v493, a0, v88, v90, v483);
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
											v717 = i5d83fee86b5c4c99(Cx { fp: cx.fp.wrapping_add(28160), ..cx }, v462, a0, v716, v713, splat(2u32 as u32));
											{ let i = words2(iota(0)); stj_u64(v462, v717, |j| (((cx.fp as u64).wrapping_add(14080)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
											v719 = lda_u32(v715, v462);
											v720 = i5d83fee86b5c4c99(Cx { fp: cx.fp.wrapping_add(28160), ..cx }, v462, a0, v719, v713, splat(3u32 as u32));
											v721 = lda_u32(v715, v462);
											v722 = i5d83fee86b5c4c99(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v462, a0, v721, v713, splat(4u32 as u32));
											v723 = lda_u32(v715, v462);
											v724 = i5d83fee86b5c4c99(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v462, a0, v723, v713, splat(5u32 as u32));
											v725 = ld64n((cx.fp as u64).wrapping_add(14080) as u64);
											v726 = i6425cbd36bd29bc5(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v462, a0, v88, v90, v725, v720);
											v728 = eq64(v722, v102);
											v729 = and_r(v462, v728);
											v730 = any(&v729);
											if v730 {
												v732 = fla((cx.fp as u64).wrapping_add(15360), 4);
												{ let i = words2(iota(0)); stj_u32(v729, v446, |j| (((cx.fp as u64).wrapping_add(15360)).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
												v734 = ice28f0bca527842a(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v729, a0, a1, a4, v446, v88, v90, v713, v103, v732);
												v736 = cne_r(v734, splat(0u32 as u32));
												v737 = and_r(v729, v736);
												v738 = bsl_r(v737, v734, v448);
												v739 = orr_r(v447, v737);
												v740 = bic_r(v729, v739);
												v741 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((cx.fp as u64).wrapping_add(15360)) as *const u32).add(4 * r))));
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
																	v808 = i44d1ee691d2131c2(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v802, a0, v88, v90, v806, v720, splat64(((v784 as i64)) as u64));
																	v810 = ceq_r(v808, splat(4294967295u32 as u32));
																	v811 = and_r(v802, v810);
																	v812 = bsl_r(v811, splat(8u32 as u32), v785);
																	v813 = orr_r(v786, v811);
																	v814 = bic_r(v802, v813);
																	v815 = any(&v814);
																	if v815 {
																		v818 = cat_w(v808, R([vdupq_n_u32(0); 2]));
																		v819 = fla((cx.fp as u64).wrapping_add(16896), 8);
																		v820 = icd9069b3b1809b11(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v814, a0, v88, v818, v819);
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
																					v844 = ica753dedf41e0542(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v839, a1, a4, v747, v843);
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
																v866 = iabe8cc8c17c29fb6(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v862, a1, v724, v726);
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
																					v924 = ne64(cat_w(v922, R([vdupq_n_u32(0); 2])), splat64((0i64 as i64) as u64));
																					v925 = v924;
																					v926 = and_r(v914, v925);
																					v927 = any(&v926);
																					if v927 {
																						v930 = lda_u32(v921, v926);
																						v933 = bsl_r(v926, eq64(cat_w(v930, R([vdupq_n_u32(0); 2])), v724), v924);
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
																v952 = and_r(ceq_r(v768, R([vdupq_n_u32(0); 2])), v794);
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
																		v982 = orr_r(v794, and_r(v979, ceq_r(v125, R([vdupq_n_u32(0); 2]))));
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
																							v1016 = i4e1555bb93ac1805(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v1009, a0, v724);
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
																				v1112 = i44d1ee691d2131c2(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v1107, a0, v88, v90, v1110, v720, cat_w(v1104, R([vdupq_n_u32(0); 2])));
																				v1113 = cne_r(v1112, splat(4294967295u32 as u32));
																				v1114 = v1113;
																				v1115 = and_r(v1107, v1114);
																				v1116 = any(&v1115);
																				if v1116 {
																					v1126 = cat_w(v1112, R([vdupq_n_u32(0); 2]));
																					v1127 = fla((cx.fp as u64).wrapping_add(18688), 8);
																					v1128 = icd9069b3b1809b11(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v1115, a0, v88, v1126, v1127);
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
																				v1140 = ica753dedf41e0542(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v1135, a1, a4, v747, v1139);
																				v1142 = cne_r(v1140, splat(4294967295u32 as u32));
																				v1143 = and_r(v1135, v1142);
																				v1144 = any(&v1143);
																				if v1144 {
																					'b236: {
																						v1152 = lda_u32(add64(a1, cat_w(add_r(a4, mul_r(splat(4u32 as u32), add_r(v1140, splat(1u32 as u32)))), R([vdupq_n_u32(0); 2]))), v1143);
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
																	v1193 = orr_r(ceq_r(and_r(v93, ceq_r(v870, splat(6u32 as u32))), R([vdupq_n_u32(0); 2])), v768);
																	v1194 = and_r(v1123, v1193);
																	v1195 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((cx.fp as u64).wrapping_add(12544)) as *const u32).add(4 * r))));
																	v1196 = bsl_r(v1194, v1195, splat(4294967295u32 as u32));
																	v1197 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((cx.fp as u64).wrapping_add(12544)) as *const u32).add(4 * r))));
																	v1198 = bsl_r(v1194, v1197, v1188);
																	v1199 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((cx.fp as u64).wrapping_add(12544)) as *const u32).add(4 * r))));
																	{ let i = words2(iota(0)); stj_u32(v1194, add_r(v1199, splat(1u32 as u32)), |j| (((cx.fp as u64).wrapping_add(12544)).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
																	(v1037, v1038) = (v1196, v1198);
																	break 'b198;
																} else {
																	(v1037, v1038) = (splat(4294967295u32 as u32), splat(255u32 as u32));
																	break 'b198;
																}
															}
															sta_u32(add64(a1, cat_w(add_r(a4, mul_r(splat(4u32 as u32), v747)), R([vdupq_n_u32(0); 2]))), v976, v971);
															v1048 = add64(a1, cat_w(add_r(a4, mul_r(splat(4u32 as u32), add_r(v747, splat(1u32 as u32)))), R([vdupq_n_u32(0); 2])));
															sta_u32(v1048, v976, (lo::<2, 4>(v724)));
															sta_u32(add64(a1, cat_w(add_r(a4, mul_r(splat(4u32 as u32), add_r(v747, splat(2u32 as u32)))), R([vdupq_n_u32(0); 2]))), v976, v726);
															v1061 = add64(a1, cat_w(add_r(a4, mul_r(splat(4u32 as u32), add_r(v747, splat(3u32 as u32)))), R([vdupq_n_u32(0); 2])));
															v1063 = orr_r(v972, R(core::array::from_fn(|r| vshlq_u32(v781.0[r], vdupq_n_s32((((8u32 as u32) % 32) as i32))))));
															sta_u32(v1061, v976, orr_r(v1063, R(core::array::from_fn(|r| vshlq_u32(v973.0[r], vdupq_n_s32((((16u32 as u32) % 32) as i32)))))));
															v1071 = add64(a1, cat_w(add_r(a4, mul_r(splat(4u32 as u32), add_r(v747, splat(4u32 as u32)))), R([vdupq_n_u32(0); 2])));
															v1072 = ld64n((cx.fp as u64).wrapping_add(14080) as u64);
															sta_u32(v1071, v976, (lo::<2, 4>(v1072)));
															v1079 = add64(a1, cat_w(add_r(a4, mul_r(splat(4u32 as u32), add_r(v747, splat(5u32 as u32)))), R([vdupq_n_u32(0); 2])));
															sta_u32(v1079, v976, (lo::<2, 4>(v720)));
															sta_u32(add64(a1, cat_w(add_r(a4, mul_r(splat(4u32 as u32), add_r(v747, splat(6u32 as u32)))), R([vdupq_n_u32(0); 2]))), v976, v1037);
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
																				v1232 = i44d1ee691d2131c2(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v1226, a0, v88, v90, v1230, v720, splat64(((v1204 as i64)) as u64));
																				v1233 = cat_w(v1232, R([vdupq_n_u32(0); 2]));
																				v1234 = fla((cx.fp as u64).wrapping_add(18688), 8);
																				v1235 = icd9069b3b1809b11(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v1226, a0, v88, v1233, v1234);
																				v1236 = add_r(v747, splat(8u32 as u32));
																				v1238 = add_r(v1236, splat(4u32.wrapping_mul(v1204) as u32));
																				v1242 = add64(a1, cat_w(add_r(a4, mul_r(splat(4u32 as u32), v1238)), R([vdupq_n_u32(0); 2])));
																				sta_u32(v1242, v1226, splat(0u32 as u32));
																				v1245 = ceq_r(v1235, splat(1u32 as u32));
																				v1246 = and_r(v1226, v1245);
																				v1247 = any(&v1246);
																				if v1247 {
																					v1250 = ld64n((cx.fp as u64).wrapping_add(18688) as u64);
																					v1251 = ica753dedf41e0542(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v1246, a1, a4, v1238, v1250);
																					v1252 = cne_r(v1251, splat(4294967295u32 as u32));
																					v1255 = and_r(v1252, cge_r(v1251, v747));
																					v1256 = and_r(v1246, v1255);
																					v1257 = bic_r(v1246, v1255);
																					v1258 = bsl_r(v1256, splat(3u32 as u32), v1235);
																					v1263 = add64(a1, cat_w(add_r(a4, mul_r(splat(4u32 as u32), add_r(v1251, splat(1u32 as u32)))), R([vdupq_n_u32(0); 2])));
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
																			sta_u32(add64(a1, cat_w(add_r(a4, mul_r(splat(4u32 as u32), add_r(v1238, splat(1u32 as u32)))), R([vdupq_n_u32(0); 2]))), v1226, v1270);
																			v1292 = add64(a1, cat_w(add_r(a4, mul_r(splat(4u32 as u32), add_r(v1238, splat(2u32 as u32)))), R([vdupq_n_u32(0); 2])));
																			v1293 = ld64n((cx.fp as u64).wrapping_add(18688) as u64);
																			sta_u32(v1292, v1226, (lo::<2, 4>(v1293)));
																			v1300 = add64(a1, cat_w(add_r(a4, mul_r(splat(4u32 as u32), add_r(v1238, splat(3u32 as u32)))), R([vdupq_n_u32(0); 2])));
																			v1301 = ld64n((cx.fp as u64).wrapping_add(18688) as u64);
																			sta_u32(v1300, v1226, (lo::<2, 4>(shr64(v1301, (32u64 as u32) % 64))));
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
																sta_u32(add64(a1, cat_w(add_r(a4, mul_r(splat(4u32 as u32), add_r(v747, splat(7u32 as u32)))), R([vdupq_n_u32(0); 2]))), v976, v1208);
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
										sta_u32(add64(a1, cat_w(add_r(a4, mul_r(splat(4u32 as u32), v455)), R([vdupq_n_u32(0); 2]))), v1351, splat(8u32 as u32));
										sta_u32(add64(a1, cat_w(add_r(a4, mul_r(splat(4u32 as u32), add_r(v455, splat(1u32 as u32)))), R([vdupq_n_u32(0); 2]))), v1351, v141);
										sta_u32(add64(a1, cat_w(add_r(a4, mul_r(splat(4u32 as u32), add_r(v455, splat(2u32 as u32)))), R([vdupq_n_u32(0); 2]))), v1351, splat(0u32 as u32));
										sta_u32(add64(a1, cat_w(add_r(a4, mul_r(splat(4u32 as u32), add_r(v455, splat(3u32 as u32)))), R([vdupq_n_u32(0); 2]))), v1351, splat(255u32 as u32));
										sta_u32(add64(a1, cat_w(add_r(a4, mul_r(splat(4u32 as u32), add_r(v455, splat(4u32 as u32)))), R([vdupq_n_u32(0); 2]))), v1351, splat(4294967295u32 as u32));
										sta_u32(add64(a1, cat_w(add_r(a4, mul_r(splat(4u32 as u32), add_r(v455, splat(5u32 as u32)))), R([vdupq_n_u32(0); 2]))), v1351, splat(4294967295u32 as u32));
										sta_u32(add64(a1, cat_w(add_r(a4, mul_r(splat(4u32 as u32), add_r(v455, splat(6u32 as u32)))), R([vdupq_n_u32(0); 2]))), v1351, splat(4294967295u32 as u32));
										sta_u32(add64(a1, cat_w(add_r(a4, mul_r(splat(4u32 as u32), add_r(v455, splat(7u32 as u32)))), R([vdupq_n_u32(0); 2]))), v1351, splat(0u32 as u32));
										v1402 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((cx.fp as u64).wrapping_add(12544)) as *const u32).add(4 * r))));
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
									sta_u32(add64(a1, cat_w(add_r(a4, mul_r(splat(4u32 as u32), v455)), R([vdupq_n_u32(0); 2]))), v1410, splat(6u32 as u32));
									sta_u32(add64(a1, cat_w(add_r(a4, mul_r(splat(4u32 as u32), add_r(v455, splat(1u32 as u32)))), R([vdupq_n_u32(0); 2]))), v1410, v141);
									sta_u32(add64(a1, cat_w(add_r(a4, mul_r(splat(4u32 as u32), add_r(v455, splat(2u32 as u32)))), R([vdupq_n_u32(0); 2]))), v1410, v127);
									sta_u32(add64(a1, cat_w(add_r(a4, mul_r(splat(4u32 as u32), add_r(v455, splat(3u32 as u32)))), R([vdupq_n_u32(0); 2]))), v1410, splat(255u32 as u32));
									sta_u32(add64(a1, cat_w(add_r(a4, mul_r(splat(4u32 as u32), add_r(v455, splat(4u32 as u32)))), R([vdupq_n_u32(0); 2]))), v1410, splat(4294967295u32 as u32));
									sta_u32(add64(a1, cat_w(add_r(a4, mul_r(splat(4u32 as u32), add_r(v455, splat(5u32 as u32)))), R([vdupq_n_u32(0); 2]))), v1410, splat(4294967295u32 as u32));
									sta_u32(add64(a1, cat_w(add_r(a4, mul_r(splat(4u32 as u32), add_r(v455, splat(6u32 as u32)))), R([vdupq_n_u32(0); 2]))), v1410, splat(4294967295u32 as u32));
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
														v1476 = i44d1ee691d2131c2(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v1471, a0, v88, v90, splat64(v126 as u64), splat64(v126 as u64), splat64(((v1457 as i64)) as u64));
														v1478 = ceq_r(v1476, splat(4294967295u32 as u32));
														v1479 = and_r(v1471, v1478);
														v1480 = bsl_r(v1479, splat(8u32 as u32), v1458);
														v1481 = orr_r(v1459, v1479);
														v1482 = bic_r(v1471, v1481);
														v1483 = any(&v1482);
														if v1483 {
															'b105: {
																v1486 = cat_w(v1476, R([vdupq_n_u32(0); 2]));
																v1487 = fla((cx.fp as u64).wrapping_add(14080), 8);
																v1488 = icd9069b3b1809b11(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v1482, a0, v88, v1486, v1487);
																v1489 = add_r(v455, splat(8u32 as u32));
																v1491 = add_r(v1489, splat(4u32.wrapping_mul(v1457) as u32));
																v1493 = ceq_r(v1488, splat(1u32 as u32));
																v1494 = and_r(v1482, v1493);
																v1495 = bic_r(v1482, v1493);
																v1496 = any(&v1494);
																if v1496 {
																	v1505 = ld64n((cx.fp as u64).wrapping_add(14080) as u64);
																	v1506 = ica753dedf41e0542(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v1494, a1, a4, v455, v1505);
																	v1508 = ceq_r(v1506, splat(4294967295u32 as u32));
																	v1509 = and_r(v1494, v1508);
																	v1510 = bsl_r(v1509, splat(6u32 as u32), v1480);
																	v1511 = orr_r(v1481, v1509);
																	v1512 = bic_r(v1494, v1511);
																	v1513 = bsl_r(v1512, splat(2u32 as u32), v1488);
																	v1519 = lda_u32(add64(a1, cat_w(add_r(a4, mul_r(splat(4u32 as u32), add_r(v1506, splat(1u32 as u32)))), R([vdupq_n_u32(0); 2]))), v1512);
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
																sta_u32(add64(a1, cat_w(add_r(a4, mul_r(splat(4u32 as u32), v1491)), R([vdupq_n_u32(0); 2]))), v1538, v1523);
																sta_u32(add64(a1, cat_w(add_r(a4, mul_r(splat(4u32 as u32), add_r(v1491, splat(1u32 as u32)))), R([vdupq_n_u32(0); 2]))), v1538, v1526);
																v1559 = add64(a1, cat_w(add_r(a4, mul_r(splat(4u32 as u32), add_r(v1491, splat(2u32 as u32)))), R([vdupq_n_u32(0); 2])));
																v1560 = ld64n((cx.fp as u64).wrapping_add(14080) as u64);
																sta_u32(v1559, v1538, (lo::<2, 4>(v1560)));
																v1567 = add64(a1, cat_w(add_r(a4, mul_r(splat(4u32 as u32), add_r(v1491, splat(3u32 as u32)))), R([vdupq_n_u32(0); 2])));
																v1568 = ld64n((cx.fp as u64).wrapping_add(14080) as u64);
																sta_u32(v1567, v1538, (lo::<2, 4>(shr64(v1568, (32u64 as u32) % 64))));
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
											sta_u32(add64(a1, cat_w(add_r(a4, mul_r(splat(4u32 as u32), add_r(v455, splat(7u32 as u32)))), R([vdupq_n_u32(0); 2]))), v1466, v1464);
											v1584 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((cx.fp as u64).wrapping_add(12544)) as *const u32).add(4 * r))));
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
			v82 = ib91baa87e2548b22(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v24, v59, v63, a2, a3, a4, v68, a6, a7, a8);
			v84 = v82;
			break 'b5;
		}
	}
	return v84;
}

/// `clif_tape_first_child`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i4f3764c14abc0ace(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u32) -> u32 {
	let mut v0: R<2>;
	let mut v15: u32;
	let mut v18: u32;
	let mut v23: u32;
	let mut v20: u32;
	let mut v25: u32;
	'b3: {
		v0 = k;
		v15 = (((a1.wrapping_add((((12u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
		if ((v15 == 17u32)) {
			v18 = i4320cbb4a25f3690(Cx { fp: cx.fp.wrapping_add(1536), ..cx }, v0, a0, a1, a2, a3);
			v23 = v18;
			break 'b3;
		} else {
			v20 = i2e02b9bbbc8d9ff5(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v0, a0, a1, a2, a3);
			if ((v20 > 1u32)) {
				v25 = a3.wrapping_add(1u32);
				v23 = v25;
				break 'b3;
			} else {
				v23 = 4294967295u32;
				break 'b3;
			}
		}
	}
	return v23;
}

/// `ch_next_step`, called.
#[inline(never)]
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i4f94ae626d24512a(cx: Cx, k: R<2>, a0: u64, a1: R<4>, a2: R<4>, a3: bool, a4: i64, a5: i64) -> R<2> {
	let mut v2: R<2>;
	let mut v14: u32;
	let mut v40: R<2>;
	let mut v18: R<4>;
	let mut v19: R<4>;
	let mut v20: R<4>;
	let mut v22: R<4>;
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
	let mut v55: R<4>;
	let mut v56: R<4>;
	let mut v57: bool;
	let mut v60: R<2>;
	let mut v61: R<2>;
	let mut v66: R<2>;
	let mut v69: R<2>;
	let mut v70: R<2>;
	let mut v71: R<2>;
	let mut v72: R<2>;
	let mut v73: bool;
	let mut v75: R<2>;
	let mut v76: R<2>;
	let mut v77: R<2>;
	let mut v78: bool;
	let mut v81: R<2>;
	let mut v82: R<4>;
	let mut v83: R<4>;
	let mut v85: R<2>;
	let mut v86: R<2>;
	let mut v90: R<2>;
	let mut v93: R<2>;
	let mut v94: R<2>;
	let mut v95: R<2>;
	let mut v96: R<2>;
	let mut v97: R<4>;
	let mut v98: R<4>;
	let mut v100: R<2>;
	'b3: {
		v2 = k;
		v14 = (((a0.wrapping_add(180u64) as u64)) as *const u32).read_unaligned();
		if ((v14 == 4294967295u32)) {
			v40 = splat(4294967295u32 as u32);
			break 'b3;
		} else {
			v18 = fla((cx.fp as u64).wrapping_add(8960), 368);
			v19 = fla((cx.fp as u64).wrapping_add(40704), 368);
			v20 = fla((cx.fp as u64).wrapping_add(52480), 368);
			i68a880680c5e1fbf(Cx { fp: cx.fp.wrapping_add(76288), ..cx }, v2, a0, splat(v14 as u32));
			v22 = fla((cx.fp as u64).wrapping_add(94208), 368);
			cpyb((cx.fp as u64).wrapping_add(52480), (cx.fp as u64).wrapping_add(94208), &v2, 368);
			cpyb((cx.fp as u64).wrapping_add(40704), (cx.fp as u64).wrapping_add(52480), &v2, 368);
			v25 = fla((cx.fp as u64).wrapping_add(41008), 368);
			{ let i = words2(iota(0)); stj_u32(v2, splat(2u32 as u32), |j| (((cx.fp as u64).wrapping_add(41008)).wrapping_add(i[j] as u64 * 368)) as *mut u8); }
			v27 = fla((cx.fp as u64).wrapping_add(40984), 368);
			{ let i = words2(iota(0)); stj_u64(v2, splat64(16u64 as u64), |j| (((cx.fp as u64).wrapping_add(40984)).wrapping_add(i[j] as u64 * 368)) as *mut u8); }
			v29 = fla((cx.fp as u64).wrapping_add(40968), 368);
			{ let i = words2(iota(0)); stj_u64(v2, a1, |j| (((cx.fp as u64).wrapping_add(40968)).wrapping_add(i[j] as u64 * 368)) as *mut u8); }
			v31 = fla((cx.fp as u64).wrapping_add(40976), 368);
			{ let i = words2(iota(0)); stj_u64(v2, a2, |j| (((cx.fp as u64).wrapping_add(40976)).wrapping_add(i[j] as u64 * 368)) as *mut u8); }
			v33 = fla((cx.fp as u64).wrapping_add(64512), 368);
			cpyb((cx.fp as u64).wrapping_add(64512), (cx.fp as u64).wrapping_add(40704), &v2, 368);
			v35 = fla((cx.fp as u64).wrapping_add(20736), 368);
			cpyb((cx.fp as u64).wrapping_add(20736), (cx.fp as u64).wrapping_add(64512), &v2, 368);
			cpyb((cx.fp as u64).wrapping_add(8960), (cx.fp as u64).wrapping_add(20736), &v2, 368);
			v38 = ia17054bbfa63e32c(Cx { fp: cx.fp.wrapping_add(33792), ..cx }, v2, v18);
			(v42, v43, v44, v45, v46) = (v2, v38, splat(4294967295u32 as u32), splat64((0i64 as i64) as u64), splat64((0i64 as i64) as u64));
			'l4: loop {
				v47 = any(&v42);
				if v47 {
					v50 = cne_r(v43, splat(4294967295u32 as u32));
					v51 = and_r(v42, v50);
					v52 = any(&v51);
					if v52 {
						'b11: {
							v55 = i385239220fe29495(Cx { fp: cx.fp.wrapping_add(33792), ..cx }, v51, a0, v14, v43, 2u32);
							v56 = i385239220fe29495(Cx { fp: cx.fp.wrapping_add(33792), ..cx }, v51, a0, v14, v43, 3u32);
							v57 = (!a3);
							if v57 {
								v60 = lt64s(splat64(a4 as u64), v55);
								v61 = eq64(splat64(a4 as u64), v55);
								v66 = bsl_r(v51, ceq_r(orr_r(v60, and_r(v61, lt64s(splat64(a5 as u64), v56))), R([vdupq_n_u32(0); 2])), splat(if v57 { u32::MAX } else { 0 }));
								v69 = v66;
								break 'b11;
							} else {
								v69 = splat(if v57 { u32::MAX } else { 0 });
								break 'b11;
							}
						}
						'b16: {
							v70 = v69;
							v71 = and_r(v51, v70);
							v72 = bic_r(v51, v71);
							v73 = any(&v72);
							if v73 {
								'b17: {
									v75 = ceq_r(v44, splat(4294967295u32 as u32));
									v76 = v75;
									v77 = bic_r(v72, v76);
									v78 = any(&v77);
									if v78 {
										v85 = lt64s(v55, v45);
										v86 = eq64(v55, v45);
										v90 = bsl_r(v77, orr_r(v85, and_r(v86, lt64s(v56, v46))), v75);
										v93 = v90;
										break 'b17;
									} else {
										v93 = v75;
										break 'b17;
									}
								}
								v94 = v93;
								v95 = and_r(v72, v94);
								v96 = bsl_r(v95, v43, v44);
								v97 = bsl_w(v95, v55, v45);
								v98 = bsl_w(v95, v56, v46);
								(v81, v82, v83) = (v96, v97, v98);
								break 'b16;
							} else {
								(v81, v82, v83) = (v44, v45, v46);
								break 'b16;
							}
						}
						if v52 {
							v100 = ia17054bbfa63e32c(Cx { fp: cx.fp.wrapping_add(33792), ..cx }, v51, v18);
							(v42, v43, v44, v45, v46) = (v51, v100, v81, v82, v83);
							continue 'l4;
						} else {
							v40 = v81;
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

/// `probe_open`, called.
#[inline(never)]
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i50383b159c3c4fe4(cx: Cx, k: R<2>, a0: R<4>, a1: R<2>) {
	let mut v12: R<2>;
	let mut v41: u64;
	let mut v52: R<4>;
	let mut v53: R<4>;
	let mut v54: u64;
	let mut v56: R<2>;
	let mut v57: R<2>;
	let mut v58: bool;
	let mut v61: R<4>;
	let mut v65: R<4>;
	let mut v70: R<4>;
	let mut v72: R<4>;
	let mut v74: R<4>;
	let mut v76: R<2>;
	let mut v78: R<2>;
	let mut v80: R<2>;
	let mut v82: R<2>;
	let mut v84: R<2>;
	let mut v86: R<2>;
	let mut v93: R<4>;
	let mut v95: R<4>;
	let mut v97: R<4>;
	let mut v99: R<2>;
	let mut v100: R<2>;
	let mut v101: R<2>;
	let mut v102: R<4>;
	let mut v103: R<2>;
	let mut v104: R<2>;
	let mut v105: R<2>;
	let mut v106: R<2>;
	let mut v108: R<2>;
	let mut v112: R<2>;
	let mut v113: R<2>;
	let mut v114: R<2>;
	let mut v115: bool;
	let mut v117: R<2>;
	let mut v118: R<2>;
	let mut v119: bool;
	let mut v122: R<2>;
	let mut v124: R<2>;
	let mut v125: R<2>;
	let mut v126: R<2>;
	let mut v127: R<2>;
	let mut v128: bool;
	let mut v131: R<2>;
	let mut v135: R<4>;
	let mut v136: R<4>;
	let mut v141: R<2>;
	let mut v142: R<2>;
	let mut v143: R<2>;
	let mut v144: bool;
	let mut v132: R<2>;
	let mut v133: bool;
	let mut v147: R<4>;
	let mut v155: R<4>;
	let mut v158: R<4>;
	let mut v200: R<2>;
	let mut v201: R<2>;
	let mut v202: R<2>;
	let mut v203: R<2>;
	let mut v204: bool;
	let mut v159: R<4>;
	let mut v161: R<2>;
	let mut v162: R<2>;
	let mut v163: R<2>;
	let mut v164: R<2>;
	let mut v165: bool;
	let mut v207: R<2>;
	let mut v209: R<2>;
	let mut v212: R<2>;
	let mut v168: R<2>;
	let mut v170: R<4>;
	let mut v172: R<4>;
	let mut v181: R<4>;
	let mut v194: R<2>;
	let mut v197: R<2>;
	let mut v213: R<2>;
	let mut v214: R<2>;
	let mut v215: bool;
	let mut v217: R<2>;
	let mut v219: R<2>;
	let mut v222: R<2>;
	let mut v223: R<2>;
	let mut v224: bool;
	let mut v226: R<2>;
	let mut v227: R<2>;
	let mut v228: R<2>;
	let mut v229: R<2>;
	let mut v230: R<2>;
	let mut v231: bool;
	let mut v234: R<2>;
	let mut v236: R<2>;
	let mut v237: R<2>;
	let mut v238: R<2>;
	let mut v239: R<2>;
	let mut v240: bool;
	let mut v245: R<2>;
	let mut v246: R<2>;
	let mut v247: bool;
	let mut v249: R<2>;
	let mut v250: R<2>;
	let mut v252: R<2>;
	let mut v253: R<2>;
	let mut v254: R<2>;
	let mut v255: bool;
	let mut v283: R<2>;
	let mut v284: u32;
	let mut v285: R<2>;
	let mut v260: R<2>;
	let mut v261: R<2>;
	let mut v263: R<4>;
	let mut v270: R<2>;
	let mut v273: R<2>;
	let mut v286: bool;
	let mut v274: R<2>;
	let mut v275: R<2>;
	let mut v276: bool;
	let mut v292: bool;
	let mut v288: R<2>;
	let mut v279: R<2>;
	let mut v280: R<2>;
	let mut v295: R<2>;
	let mut v297: R<2>;
	let mut v300: R<2>;
	let mut v289: R<2>;
	let mut v290: bool;
	let mut v301: R<2>;
	let mut v302: R<2>;
	let mut v303: bool;
	let mut v528: R<2>;
	let mut v529: R<2>;
	let mut v530: R<2>;
	let mut v531: R<2>;
	let mut v532: bool;
	let mut v305: bool;
	let mut v537: R<2>;
	let mut v538: R<2>;
	let mut v539: R<2>;
	let mut v308: R<2>;
	let mut v310: R<2>;
	let mut v313: R<2>;
	let mut v540: bool;
	let mut v315: R<2>;
	let mut v318: R<2>;
	let mut v319: R<2>;
	let mut v320: bool;
	let mut v548: R<2>;
	let mut v549: R<2>;
	let mut v550: bool;
	let mut v323: R<4>;
	let mut v327: R<4>;
	let mut v329: R<2>;
	let mut v330: R<2>;
	let mut v331: bool;
	let mut v334: R<2>;
	let mut v554: R<2>;
	let mut v555: R<2>;
	let mut v557: R<2>;
	let mut v558: R<2>;
	let mut v559: R<2>;
	let mut v561: R<2>;
	let mut v562: R<2>;
	let mut v563: R<2>;
	let mut v338: R<4>;
	let mut v339: R<4>;
	let mut v340: R<4>;
	let mut v341: u64;
	let mut v343: R<2>;
	let mut v344: R<2>;
	let mut v345: bool;
	let mut v335: R<2>;
	let mut v336: bool;
	let mut v349: R<4>;
	let mut v353: R<4>;
	let mut v373: R<4>;
	let mut v375: R<4>;
	let mut v376: R<2>;
	let mut v377: R<2>;
	let mut v378: R<2>;
	let mut v379: R<4>;
	let mut v381: R<2>;
	let mut v382: R<2>;
	let mut v389: R<2>;
	let mut v390: u32;
	let mut v391: R<2>;
	let mut v385: R<2>;
	let mut v358: R<4>;
	let mut v360: R<4>;
	let mut v362: R<4>;
	let mut v366: R<2>;
	let mut v368: R<4>;
	let mut v369: R<2>;
	let mut v371: R<2>;
	let mut v392: bool;
	let mut v386: R<2>;
	let mut v387: bool;
	let mut v395: R<2>;
	let mut v396: R<2>;
	let mut v397: bool;
	let mut v524: u32;
	let mut v400: R<4>;
	let mut v402: R<2>;
	let mut v404: R<2>;
	let mut v405: bool;
	let mut v408: R<2>;
	let mut v409: R<2>;
	let mut v410: R<2>;
	let mut v411: R<2>;
	let mut v414: R<2>;
	let mut v424: R<2>;
	let mut v416: R<2>;
	let mut v417: R<2>;
	let mut v418: R<2>;
	let mut v419: R<2>;
	let mut v422: R<2>;
	let mut v425: R<2>;
	let mut v427: R<2>;
	let mut v428: u32;
	let mut v429: R<2>;
	let mut v430: bool;
	let mut v441: R<2>;
	let mut v444: R<2>;
	let mut v445: R<2>;
	let mut v446: bool;
	let mut v432: R<2>;
	let mut v449: R<4>;
	let mut v453: R<2>;
	let mut v454: R<2>;
	let mut v456: R<4>;
	let mut v458: u64;
	let mut v463: R<2>;
	let mut v464: R<2>;
	let mut v465: bool;
	let mut v433: R<2>;
	let mut v435: R<2>;
	let mut v436: R<2>;
	let mut v437: R<2>;
	let mut v438: R<2>;
	let mut v439: bool;
	let mut v468: u32;
	let mut v473: R<2>;
	let mut v479: R<2>;
	let mut v474: R<2>;
	let mut v475: bool;
	let mut v484: R<2>;
	let mut v485: u32;
	let mut v486: R<4>;
	let mut v521: u32;
	let mut v487: bool;
	let mut v503: R<2>;
	let mut v505: R<2>;
	let mut v506: R<2>;
	let mut v507: bool;
	let mut v489: R<4>;
	let mut v510: R<4>;
	let mut v512: R<4>;
	let mut v513: R<4>;
	let mut v514: R<2>;
	let mut v515: bool;
	let mut v490: R<4>;
	let mut v497: R<2>;
	let mut v501: R<2>;
	let mut v518: u32;
	'b3: {
		v12 = k;
		v41 = 0u64;
		v52 = fla((cx.fp as u64).wrapping_add(512), 80);
		v53 = fla((cx.fp as u64).wrapping_add(3072), 80);
		v54 = (l64(a0)[first(&v12) & 7] as u64);
		v56 = eq64(a0, splat64(v54 as u64));
		v57 = bic_r(v12, v56);
		v58 = any(&v57);
		if v58 {
			i4645fe5f6341f6c1(Cx { fp: cx.fp.wrapping_add(8704), ..cx }, v12, a0, a1);
			v61 = fla((cx.fp as u64).wrapping_add(17408), 80);
			cpyb((cx.fp as u64).wrapping_add(3072), (cx.fp as u64).wrapping_add(17408), &v12, 80);
			break 'b3;
		} else {
			i4a076a391f9fa6f9(Cx { fp: cx.fp.wrapping_add(8704), ..cx }, v12, v54, a1);
			v65 = fla((cx.fp as u64).wrapping_add(17408), 80);
			cpyb((cx.fp as u64).wrapping_add(3072), (cx.fp as u64).wrapping_add(17408), &v12, 80);
			break 'b3;
		}
	}
	cpyb((cx.fp as u64).wrapping_add(512), (cx.fp as u64).wrapping_add(3072), &v12, 80);
	v70 = ld_u64(((cx.fp as u64).wrapping_add(3072).wrapping_add(0u64)) as *const u8, iota(0), 80);
	v72 = ld_u64(((cx.fp as u64).wrapping_add(3072).wrapping_add(24u64)) as *const u8, iota(0), 80);
	v74 = ld_u64(((cx.fp as u64).wrapping_add(3072).wrapping_add(32u64)) as *const u8, iota(0), 80);
	v76 = ld_u32(((cx.fp as u64).wrapping_add(3072).wrapping_add(40u64)) as *const u8, iota(0), 80);
	v78 = ld_u32(((cx.fp as u64).wrapping_add(3072).wrapping_add(44u64)) as *const u8, iota(0), 80);
	v80 = ld_u32(((cx.fp as u64).wrapping_add(3072).wrapping_add(48u64)) as *const u8, iota(0), 80);
	v82 = ld_u32(((cx.fp as u64).wrapping_add(3072).wrapping_add(52u64)) as *const u8, iota(0), 80);
	v84 = ld_u32(((cx.fp as u64).wrapping_add(3072).wrapping_add(56u64)) as *const u8, iota(0), 80);
	v86 = cne_r(ld_u8(((cx.fp as u64).wrapping_add(3072).wrapping_add(64u64)) as *const u8, iota(0), 80), R([vdupq_n_u32(0); 2]));
	cpy(l64(add64(a0, splat64(184u64 as u64))), at((cx.fp as u64).wrapping_add(512), iota(0), 80), &v12, 80);
	sta_u32(add64(a0, splat64(312u64 as u64)), v12, a1);
	sta_u32(add64(a0, splat64(316u64 as u64)), v12, v82);
	v93 = add64(a0, splat64(328u64 as u64));
	sta_u32(v93, v12, v78);
	v95 = add64(a0, splat64(332u64 as u64));
	sta_u32(v95, v12, v80);
	v97 = add64(a0, splat64(320u64 as u64));
	sta_u32(v97, v12, splat(2u32 as u32));
	v99 = ceq_r(v80, v78);
	v100 = v99;
	v101 = bic_r(v12, v100);
	v102 = add64(a0, splat64(304u64 as u64));
	v103 = lda_u32(v102, v101);
	v104 = ceq_r(v103, splat(0u32 as u32));
	v105 = v104;
	v106 = and_r(v101, v105);
	v108 = lda_u32(add64(a0, splat64(352u64 as u64)), v106);
	v112 = orr_r(v99, and_r(v104, ceq_r(v108, splat(4294967295u32 as u32))));
	v113 = and_r(v12, v112);
	v114 = bic_r(v12, v113);
	v115 = any(&v114);
	if v115 {
		'b10: {
			v117 = v86;
			v118 = and_r(v114, v117);
			v119 = any(&v118);
			if v119 {
				v122 = lda_u32(v102, v118);
				v124 = ceq_r(v122, splat(0u32 as u32));
				v125 = and_r(v118, v124);
				v126 = orr_r(v113, v125);
				v127 = bic_r(v118, v126);
				v128 = any(&v127);
				if v128 {
					'b15: {
						v135 = add64(a0, splat64(280u64 as u64));
						v136 = lda_u64(v135, v127);
						v141 = clt_r(and_r((lo::<2, 4>(shr64(v136, (0u64 as u32) % 64))), splat(15u32 as u32)), splat(16u32 as u32));
						v142 = and_r(v127, v141);
						v143 = bic_r(v127, v141);
						v144 = any(&v142);
						if v144 {
							v147 = lda_u64(v135, v142);
							v155 = lda_u64(add64(v70, cat_w(add_r(splat(648u32 as u32), mul_r(splat(8u32 as u32), and_r((lo::<2, 4>(shr64(v147, (0u64 as u32) % 64))), splat(15u32 as u32)))), R([vdupq_n_u32(0); 2]))), v142);
							v158 = v155;
							break 'b15;
						} else {
							v158 = splat64(v41 as u64);
							break 'b15;
						}
					}
					v159 = bsl_w(v143, splat64(0u64 as u64), v158);
					v161 = eq64(v159, splat64(0u64 as u64));
					v162 = and_r(v127, v161);
					v163 = orr_r(v126, v162);
					v164 = bic_r(v127, v163);
					v165 = any(&v164);
					if v165 {
						v168 = lda_u32(add64(v70, splat64(632u64 as u64)), v164);
						sta_u32(v97, v164, splat(3u32 as u32));
						v170 = add64(a0, splat64(344u64 as u64));
						v172 = v159;
						sta_u64(v170, v164, mul64(shr64(add64(add64(v172, mul64(splat64(4u64 as u64), add64(cat_w(v168, R([vdupq_n_u32(0); 2])), splat64(1u64 as u64)))), splat64(63u64 as u64)), 6), splat64(64u64 as u64)));
						v181 = ie36e8aeeb41f4752(Cx { fp: cx.fp.wrapping_add(8704), ..cx }, v164, a0, 0u32);
						v194 = lda_u32(add64(v70, add64(v159, cat_w(mul_r(splat(4u32 as u32), and_r((lo::<2, 4>(shr64(mul64(v181, splat64(11400714819323198485u64 as u64)), (32u64 as u32) % 64))), v168)), R([vdupq_n_u32(0); 2])))), v164);
						sta_u32(v93, v164, v194);
						sta_u32(v95, v164, splat(0u32 as u32));
						v197 = orr_r(v163, v164);
						v131 = v197;
						break 'b10;
					} else {
						v131 = v163;
						break 'b10;
					}
				} else {
					v131 = v126;
					break 'b10;
				}
			} else {
				v131 = v113;
				break 'b10;
			}
		}
		v132 = bic_r(v114, v131);
		v133 = any(&v132);
		if v133 {
			'b20: {
				v200 = lda_u32(v102, v132);
				v201 = cne_r(v200, splat(0u32 as u32));
				v202 = v201;
				v203 = and_r(v132, v202);
				v204 = any(&v203);
				if v204 {
					v207 = ic29f3c02a7cf5da7(Cx { fp: cx.fp.wrapping_add(8704), ..cx }, v203, a0, a1);
					v209 = bsl_r(v203, ceq_r(v207, R([vdupq_n_u32(0); 2])), v201);
					v212 = v209;
					break 'b20;
				} else {
					v212 = v201;
					break 'b20;
				}
			}
			'b23: {
				v213 = v212;
				v214 = and_r(v132, v213);
				v215 = any(&v214);
				if v215 {
					v217 = lda_u32(v93, v214);
					sta_u32(v95, v214, v217);
					v219 = orr_r(v131, v214);
					v222 = v219;
					break 'b23;
				} else {
					v222 = v131;
					break 'b23;
				}
			}
			v223 = bic_r(v132, v222);
			v224 = any(&v223);
			if v224 {
				v226 = i846a5be440116bec(Cx { fp: cx.fp.wrapping_add(8704), ..cx }, v223, a0, v52);
				v227 = v226;
				v228 = and_r(v223, v227);
				v229 = orr_r(v222, v228);
				v230 = bic_r(v223, v229);
				v231 = any(&v230);
				if v231 {
					v234 = lda_u32(v102, v230);
					v236 = ceq_r(v234, splat(0u32 as u32));
					v237 = and_r(v230, v236);
					v238 = orr_r(v229, v237);
					v239 = bic_r(v230, v238);
					v240 = any(&v239);
					if v240 {
						(v245, v246) = (v239, splat(0u32 as u32));
						'l30: loop {
							'b35: {
								v247 = any(&v245);
								if v247 {
									'b36: {
										v249 = lda_u32(v102, v245);
										v250 = clt_r(v246, v249);
										v252 = and_r(v250, clt_r(v246, v84));
										v253 = v252;
										v254 = and_r(v245, v253);
										v255 = any(&v254);
										if v255 {
											v260 = lda_u8(add64(v72, cat_w(v246, R([vdupq_n_u32(0); 2]))), v254);
											v261 = v260;
											v263 = lda_u64(add64(a0, splat64(280u64 as u64)), v254);
											v270 = bsl_r(v254, ceq_r(v261, and_r((lo::<2, 4>(shrv64(v263, and_r(lo::<2, 4>(cat_w(mul_r(splat(4u32 as u32), v246), R([vdupq_n_u32(0); 2]))), splat(63))))), splat(15u32 as u32))), v252);
											v273 = v270;
											break 'b36;
										} else {
											v273 = v252;
											break 'b36;
										}
									}
									v274 = v273;
									v275 = and_r(v245, v274);
									v276 = any(&v275);
									if v276 {
										v279 = bsl_r(v275, add_r(v246, splat(1u32 as u32)), v246);
										v280 = bic_r(v275, v238);
										(v245, v246) = (v280, v279);
										continue 'l30;
									} else {
										(v283, v284, v285) = (v239, 0u32, v238);
										break 'b35;
									}
								} else {
									(v283, v284, v285) = (v239, 0u32, v238);
									break 'b35;
								}
							}
							'l35: loop {
								'b43: {
									v286 = any(&v283);
									if v286 {
										'b44: {
											v292 = (v284 < 2u32);
											if v292 {
												v295 = lda_u32(v102, v283);
												v297 = bsl_r(v283, clt_r(v246, v295), splat(if v292 { u32::MAX } else { 0 }));
												v300 = v297;
												break 'b44;
											} else {
												v300 = splat(if v292 { u32::MAX } else { 0 });
												break 'b44;
											}
										}
										v301 = v300;
										v302 = and_r(v283, v301);
										v303 = any(&v302);
										if v303 {
											'b54: {
												v305 = (v284 == 1u32);
												if v305 {
													v308 = lda_u32(v102, v302);
													v310 = bsl_r(v302, ceq_r(v308, splat(1u32 as u32)), splat(if v305 { u32::MAX } else { 0 }));
													v313 = v310;
													break 'b54;
												} else {
													v313 = splat(if v305 { u32::MAX } else { 0 });
													break 'b54;
												}
											}
											'b64: {
												v315 = and_r(v313, ne64(v74, splat64(0u64 as u64)));
												v318 = and_r(v315, cne_r(v76, splat(2u32 as u32)));
												v319 = and_r(v302, v318);
												v320 = any(&v319);
												if v320 {
													v323 = lda_u64(add64(a0, splat64(280u64 as u64)), v319);
													v327 = id5857985c94ee1b0(Cx { fp: cx.fp.wrapping_add(8704), ..cx }, v319, v74, and_r((lo::<2, 4>(shr64(v323, (0u64 as u32) % 64))), splat(15u32 as u32)));
													v329 = ne64(v327, splat64(0u64 as u64));
													v330 = and_r(v319, v329);
													v331 = any(&v330);
													if v331 {
														'b69: {
															v338 = fla((cx.fp as u64).wrapping_add(6400), 8);
															v339 = ie36e8aeeb41f4752(Cx { fp: cx.fp.wrapping_add(8704), ..cx }, v330, a0, 0u32);
															v340 = fla((cx.fp as u64).wrapping_add(6656), 8);
															v341 = (l64(v327)[first(&v330) & 7] as u64);
															v343 = eq64(v327, splat64(v341 as u64));
															v344 = bic_r(v330, v343);
															v345 = any(&v344);
															if v345 {
																i398580042e012710(Cx { fp: cx.fp.wrapping_add(8704), ..cx }, v330, v327, v339);
																v349 = fla((cx.fp as u64).wrapping_add(10240), 8);
																cpyb((cx.fp as u64).wrapping_add(6656), (cx.fp as u64).wrapping_add(10240), &v330, 8);
																break 'b69;
															} else {
																ie55896b3758c9146(Cx { fp: cx.fp.wrapping_add(8704), ..cx }, v330, v341, v339);
																v353 = fla((cx.fp as u64).wrapping_add(10240), 8);
																cpyb((cx.fp as u64).wrapping_add(6656), (cx.fp as u64).wrapping_add(10240), &v330, 8);
																break 'b69;
															}
														}
														cpyb((cx.fp as u64).wrapping_add(6400), (cx.fp as u64).wrapping_add(6656), &v330, 8);
														sta_u32(v97, v330, splat(5u32 as u32));
														v358 = add64(a0, splat64(340u64 as u64));
														v360 = add64(v327, splat64(136u64 as u64));
														v362 = sub64(v360, v74);
														sta_u32(v358, v330, (lo::<2, 4>(({ let w0 = l64(v362); let w1 = l64(splat64((1i64 as i64) as u64)); r64(core::array::from_fn(|j| ((((w0[j] as i64)) / ((w1[j] as i64))) as u64))) }))));
														v366 = ld_u32(((cx.fp as u64).wrapping_add(6400)) as *const u8, iota(0), 8);
														sta_u32(v93, v330, v366);
														v368 = fla((cx.fp as u64).wrapping_add(6404), 8);
														v369 = ld_u32(((cx.fp as u64).wrapping_add(6404)) as *const u8, iota(0), 8);
														sta_u32(v95, v330, v369);
														v371 = orr_r(v285, v330);
														v334 = v371;
														break 'b64;
													} else {
														v334 = v285;
														break 'b64;
													}
												} else {
													v334 = v285;
													break 'b64;
												}
											}
											'b71: {
												v335 = bic_r(v302, v334);
												v336 = any(&v335);
												if v336 {
													v373 = fla((cx.fp as u64).wrapping_add(8704), 80);
													cpyb((cx.fp as u64).wrapping_add(8704), (cx.fp as u64).wrapping_add(512), &v335, 80);
													v375 = fla((cx.fp as u64).wrapping_add(8768), 80);
													v376 = cne_r(ld_u8(((cx.fp as u64).wrapping_add(8768)) as *const u8, iota(0), 80), R([vdupq_n_u32(0); 2]));
													v377 = v376;
													v378 = bic_r(v335, v377);
													v379 = ld_u64(((cx.fp as u64).wrapping_add(8704)) as *const u8, iota(0), 80);
													v381 = lda_u32(add64(v379, splat64(36u64 as u64)), v378);
													v382 = bsl_r(v378, v381, splat(0u32 as u32));
													(v389, v390, v391) = (v335, 0u32, v334);
													'l70: loop {
														v392 = any(&v389);
														if v392 {
															v395 = clt_r(splat(v390 as u32), v382);
															v396 = and_r(v389, v395);
															v397 = any(&v396);
															if v397 {
																'b80: {
																	v400 = i510445097ca77c33(Cx { fp: cx.fp.wrapping_add(8704), ..cx }, v396, v52, v390);
																	v402 = lda_u32(add64(v400, splat64(0u64 as u64)), v396);
																	v404 = lda_u32(add64(v400, splat64(4u64 as u64)), v396);
																	v405 = (v284 == 0u32);
																	if v405 {
																		v408 = ceq_r(v404, splat(2u32 as u32));
																		v409 = v408;
																		v410 = and_r(v396, v409);
																		v411 = lda_u32(v102, v410);
																		v414 = and_r(and_r(v408, cge_r(v402, v411)), splat(1));
																		v424 = v414;
																		break 'b80;
																	} else {
																		v416 = ceq_r(v404, splat(0u32 as u32));
																		v417 = v416;
																		v418 = and_r(v396, v417);
																		v419 = lda_u32(v102, v418);
																		v422 = and_r(and_r(v416, ceq_r(v402, v419)), splat(1));
																		v424 = v422;
																		break 'b80;
																	}
																}
																v425 = cne_r(v424, R([vdupq_n_u32(0); 2]));
																(v427, v428, v429) = (v396, 0u32, v425);
																'l81: loop {
																	'b86: {
																		v430 = any(&v427);
																		if v430 {
																			v441 = lda_u32(v102, v427);
																			v444 = and_r(clt_r(splat(v428 as u32), v441), v429);
																			v445 = and_r(v427, v444);
																			v446 = any(&v445);
																			if v446 {
																				v449 = add64(v400, splat64(8u64 as u64));
																				v453 = lda_u16(add64(v449, splat64(((2u32.wrapping_mul(v428) as u64)) as u64)), v445);
																				v454 = v453;
																				v456 = lda_u64(add64(a0, splat64(280u64 as u64)), v445);
																				v458 = (4u32.wrapping_mul(v428) as u64);
																				v463 = bsl_r(v445, ceq_r(v454, and_r((lo::<2, 4>(shr64(v456, (v458 as u32) % 64))), splat(15u32 as u32))), v429);
																				v464 = bic_r(v445, v391);
																				v465 = any(&v464);
																				if v465 {
																					v468 = v428.wrapping_add(1u32);
																					(v427, v428, v429) = (v464, v468, v463);
																					continue 'l81;
																				} else {
																					v432 = v463;
																					break 'b86;
																				}
																			} else {
																				v432 = v429;
																				break 'b86;
																			}
																		} else {
																			v432 = v429;
																			break 'b86;
																		}
																	}
																	'b93: {
																		v433 = bic_r(v396, v391);
																		v435 = ceq_r(v432, R([vdupq_n_u32(0); 2]));
																		v436 = and_r(v433, v435);
																		v437 = bic_r(v433, v436);
																		v438 = bic_r(v437, v391);
																		v439 = any(&v438);
																		if v439 {
																			if v405 {
																				sta_u32(v97, v438, splat(4u32 as u32));
																				i142698f18443ff6c(Cx { fp: cx.fp.wrapping_add(8704), ..cx }, v438, a0, v400);
																				v479 = orr_r(v391, v438);
																				v473 = v479;
																				break 'b93;
																			} else {
																				if v439 {
																					(v484, v485, v486) = (v438, 0u32, splat64(2611923443488327891u64 as u64));
																					'l98: loop {
																						'b103: {
																							v487 = any(&v484);
																							if v487 {
																								v503 = lda_u32(v102, v484);
																								v505 = clt_r(splat(v485 as u32), v503);
																								v506 = and_r(v484, v505);
																								v507 = any(&v506);
																								if v507 {
																									v510 = ie36e8aeeb41f4752(Cx { fp: cx.fp.wrapping_add(8704), ..cx }, v506, a0, v485);
																									v512 = i5a7d6956e4d7ee6c(Cx { fp: cx.fp.wrapping_add(8704), ..cx }, v506, v70, 0u32, v486, v510);
																									v513 = bsl_w(v506, v512, v486);
																									v514 = bic_r(v506, v391);
																									v515 = any(&v514);
																									if v515 {
																										v518 = v485.wrapping_add(1u32);
																										(v484, v485, v486) = (v514, v518, v513);
																										continue 'l98;
																									} else {
																										v489 = v513;
																										break 'b103;
																									}
																								} else {
																									v489 = v486;
																									break 'b103;
																								}
																							} else {
																								v489 = v486;
																								break 'b103;
																							}
																						}
																						v490 = id76d4e68c49b1dbd(Cx { fp: cx.fp.wrapping_add(8704), ..cx }, v438, v70, 0u32, v390, v489);
																						sta_u32(v97, v438, splat(1u32 as u32));
																						sta_u32(add64(a0, splat64(324u64 as u64)), v438, splat(v390 as u32));
																						sta_u32(v93, v438, (lo::<2, 4>(shr64(v490, (32u64 as u32) % 64))));
																						v497 = lda_u32(v93, v438);
																						sta_u32(v95, v438, add_r(v497, (lo::<2, 4>(v490))));
																						v501 = orr_r(v391, v438);
																						v473 = v501;
																						break 'b93;
																					}
																				} else {
																					v473 = v391;
																					break 'b93;
																				}
																			}
																		} else {
																			v473 = v391;
																			break 'b93;
																		}
																	}
																	v474 = bic_r(v396, v473);
																	v475 = any(&v474);
																	if v475 {
																		v521 = v390.wrapping_add(1u32);
																		(v389, v390, v391) = (v474, v521, v473);
																		continue 'l70;
																	} else {
																		v385 = v473;
																		break 'b71;
																	}
																}
															} else {
																v385 = v391;
																break 'b71;
															}
														} else {
															v385 = v391;
															break 'b71;
														}
													}
												} else {
													v385 = v334;
													break 'b71;
												}
											}
											v386 = bic_r(v302, v385);
											v387 = any(&v386);
											if v387 {
												v524 = v284.wrapping_add(1u32);
												(v283, v284, v285) = (v386, v524, v385);
												continue 'l35;
											} else {
												v288 = v385;
												break 'b43;
											}
										} else {
											v288 = v285;
											break 'b43;
										}
									} else {
										v288 = v285;
										break 'b43;
									}
								}
								v289 = bic_r(v239, v288);
								v290 = any(&v289);
								if v290 {
									v528 = ceq_r(v246, splat(0u32 as u32));
									v529 = and_r(v289, v528);
									v530 = orr_r(v288, v529);
									v531 = bic_r(v289, v530);
									v532 = any(&v531);
									if v532 {
										(v537, v538, v539) = (v531, v78, v80);
										'l53: loop {
											'b61: {
												v540 = any(&v537);
												if v540 {
													v548 = clt_r(v538, v539);
													v549 = and_r(v537, v548);
													v550 = any(&v549);
													if v550 {
														v554 = R(core::array::from_fn(|r| vshlq_u32(add_r(v538, v539).0[r], vdupq_n_s32(-1))));
														v555 = id0270dfc98723349(Cx { fp: cx.fp.wrapping_add(8704), ..cx }, v549, a0, v52, v554, v246);
														v557 = R(core::array::from_fn(|r| vcltq_s32(vreinterpretq_s32_u32(v555.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r]))));
														v558 = and_r(v549, v557);
														v559 = bic_r(v549, v557);
														v561 = bsl_r(v558, add_r(v554, splat(1u32 as u32)), v538);
														v562 = bsl_r(v559, v554, v539);
														v563 = bic_r(v549, v530);
														(v537, v538, v539) = (v563, v561, v562);
														continue 'l53;
													} else {
														break 'b61;
													}
												} else {
													break 'b61;
												}
											}
											sta_u32(v97, v531, splat(0u32 as u32));
											sta_u32(add64(a0, splat64(336u64 as u64)), v531, v246);
											sta_u32(v93, v531, v538);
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
					} else {
						return ;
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
	} else {
		return ;
	}
}

/// `state_get`, called.
#[inline(never)]
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i505cf6c37bb4eca6(cx: Cx, k: R<2>, a0: u64, a1: u32, a2: u32, a3: u32) -> R<4> {
	let mut v0: R<2>;
	let mut v5: R<2>;
	let mut v6: R<4>;
	let mut v8: R<4>;
	let mut v10: R<4>;
	v0 = k;
	v5 = i1850912fa92b0d5a(Cx { fp: cx.fp.wrapping_add(9728), ..cx }, v0, a0, a1, a2);
	v6 = fla((cx.fp as u64).wrapping_add(6400), 80);
	i4a076a391f9fa6f9(Cx { fp: cx.fp.wrapping_add(9728), ..cx }, v0, a0, v5);
	v8 = fla((cx.fp as u64).wrapping_add(18432), 80);
	cpyb((cx.fp as u64).wrapping_add(6400), (cx.fp as u64).wrapping_add(18432), &v0, 80);
	v10 = i6be8f2d22acb69a0(Cx { fp: cx.fp.wrapping_add(9728), ..cx }, v0, v6, splat(a2 as u32), splat(a3 as u32));
	return v10;
}

