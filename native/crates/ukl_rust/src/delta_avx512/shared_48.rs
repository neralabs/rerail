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
pub(super) unsafe fn ia02eadd5b19575ad(cx: Cx, k: R<1>, a0: R<2>, a1: R<2>, a2: R<1>, a3: R<1>, a4: R<1>, a5: R<2>, a6: R<1>, a7: R<1>, a8: bool) -> R<1> {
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
	let mut v1343: R<1>;
	let mut v1344: bool;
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
	let mut v1394: R<1>;
	let mut v1396: R<1>;
	let mut v1397: R<1>;
	let mut v1400: R<1>;
	let mut v1401: R<1>;
	let mut v480: bool;
	let mut v483: R<1>;
	let mut v1402: R<1>;
	let mut v1403: bool;
	let mut v505: R<1>;
	let mut v503: R<1>;
	let mut v487: R<2>;
	let mut v488: R<1>;
	let mut v491: R<1>;
	let mut v492: R<1>;
	let mut v493: R<1>;
	let mut v498: R<1>;
	let mut v499: bool;
	let mut v1448: R<1>;
	let mut v1449: u32;
	let mut v1450: R<1>;
	let mut v1451: R<1>;
	let mut v1452: R<1>;
	let mut v506: R<1>;
	let mut v508: R<1>;
	let mut v509: u32;
	let mut v510: R<1>;
	let mut v511: R<1>;
	let mut v735: R<1>;
	let mut v736: R<1>;
	let mut v739: R<1>;
	let mut v1453: bool;
	let mut v512: bool;
	let mut v740: R<2>;
	let mut v741: R<2>;
	let mut v742: R<1>;
	let mut v743: R<2>;
	let mut v745: R<1>;
	let mut v746: R<2>;
	let mut v747: R<1>;
	let mut v748: R<2>;
	let mut v749: R<1>;
	let mut v750: R<2>;
	let mut v751: R<1>;
	let mut v753: R<1>;
	let mut v754: R<1>;
	let mut v755: bool;
	let mut v1462: R<1>;
	let mut v1463: R<1>;
	let mut v1464: bool;
	let mut v1455: R<1>;
	let mut v1456: R<1>;
	let mut v1457: R<1>;
	let mut v518: R<1>;
	let mut v522: R<1>;
	let mut v523: R<1>;
	let mut v524: bool;
	let mut v514: R<1>;
	let mut v757: R<2>;
	let mut v759: R<1>;
	let mut v761: R<1>;
	let mut v762: R<1>;
	let mut v763: R<1>;
	let mut v764: R<1>;
	let mut v765: R<1>;
	let mut v766: R<1>;
	let mut v767: R<1>;
	let mut v770: R<1>;
	let mut v771: R<1>;
	let mut v772: R<1>;
	let mut v773: R<1>;
	let mut v1468: R<1>;
	let mut v1470: R<1>;
	let mut v1471: R<1>;
	let mut v1472: R<1>;
	let mut v1473: R<1>;
	let mut v1474: R<1>;
	let mut v1475: bool;
	let mut v1458: R<1>;
	let mut v1459: bool;
	let mut v527: R<1>;
	let mut v528: R<1>;
	let mut v529: R<1>;
	let mut v530: R<1>;
	let mut v531: bool;
	let mut v515: R<1>;
	let mut v516: R<1>;
	let mut v593: R<1>;
	let mut v594: u32;
	let mut v595: R<1>;
	let mut v774: R<1>;
	let mut v775: R<1>;
	let mut v776: bool;
	let mut v1478: R<2>;
	let mut v1479: R<2>;
	let mut v1480: R<1>;
	let mut v1481: R<1>;
	let mut v1483: R<1>;
	let mut v1485: R<1>;
	let mut v1486: R<1>;
	let mut v1487: R<1>;
	let mut v1488: bool;
	let mut v1491: R<1>;
	let mut v1492: R<1>;
	let mut v1493: R<1>;
	let mut v1576: R<1>;
	let mut v1578: R<1>;
	let mut v536: R<1>;
	let mut v537: R<1>;
	let mut v538: R<1>;
	let mut v543: R<1>;
	let mut v544: bool;
	let mut v547: R<1>;
	let mut v596: bool;
	let mut v780: R<1>;
	let mut v781: R<1>;
	let mut v782: R<1>;
	let mut v783: R<1>;
	let mut v784: R<1>;
	let mut v785: R<1>;
	let mut v1497: R<2>;
	let mut v1498: R<1>;
	let mut v1500: R<1>;
	let mut v1501: R<1>;
	let mut v1502: R<1>;
	let mut v1503: R<1>;
	let mut v1504: R<1>;
	let mut v1505: R<1>;
	let mut v1511: R<1>;
	let mut v1512: R<1>;
	let mut v1515: R<1>;
	let mut v1516: R<1>;
	let mut v1517: R<1>;
	let mut v1518: R<1>;
	let mut v1494: R<1>;
	let mut v1495: bool;
	let mut v550: R<1>;
	let mut v551: R<1>;
	let mut v548: bool;
	let mut v607: R<1>;
	let mut v610: R<1>;
	let mut v611: R<1>;
	let mut v612: bool;
	let mut v598: R<1>;
	let mut v790: R<1>;
	let mut v793: R<1>;
	let mut v786: R<1>;
	let mut v787: bool;
	let mut v1520: R<1>;
	let mut v1521: R<1>;
	let mut v1522: R<1>;
	let mut v1523: R<1>;
	let mut v1524: R<1>;
	let mut v1526: R<1>;
	let mut v1527: R<1>;
	let mut v1528: R<1>;
	let mut v1529: R<1>;
	let mut v1530: R<1>;
	let mut v1531: bool;
	let mut v1567: u32;
	let mut v557: R<1>;
	let mut v615: u64;
	let mut v619: R<1>;
	let mut v620: R<1>;
	let mut v621: R<1>;
	let mut v622: R<1>;
	let mut v623: bool;
	let mut v600: R<1>;
	let mut v603: R<1>;
	let mut v604: R<1>;
	let mut v605: bool;
	let mut v794: R<1>;
	let mut v795: R<1>;
	let mut v797: R<1>;
	let mut v798: R<1>;
	let mut v799: R<1>;
	let mut v800: R<1>;
	let mut v802: R<1>;
	let mut v803: R<1>;
	let mut v806: R<1>;
	let mut v808: R<1>;
	let mut v809: u32;
	let mut v810: R<1>;
	let mut v811: R<1>;
	let mut v812: R<1>;
	let mut v813: R<1>;
	let mut v814: R<1>;
	let mut v1340: u32;
	let mut v1535: R<1>;
	let mut v1551: R<2>;
	let mut v1552: R<2>;
	let mut v1559: R<2>;
	let mut v1560: R<2>;
	let mut v567: R<1>;
	let mut v576: R<1>;
	let mut v569: R<2>;
	let mut v570: R<1>;
	let mut v571: R<2>;
	let mut v572: R<1>;
	let mut v573: R<2>;
	let mut v574: R<1>;
	let mut v558: R<1>;
	let mut v559: u64;
	let mut v562: R<1>;
	let mut v563: R<1>;
	let mut v564: R<1>;
	let mut v565: bool;
	let mut v626: u32;
	let mut v629: R<2>;
	let mut v630: R<1>;
	let mut v631: R<1>;
	let mut v634: R<1>;
	let mut v635: R<1>;
	let mut v636: R<1>;
	let mut v641: R<1>;
	let mut v642: bool;
	let mut v815: bool;
	let mut v577: R<1>;
	let mut v579: R<1>;
	let mut v580: R<1>;
	let mut v583: R<1>;
	let mut v645: R<1>;
	let mut v646: R<1>;
	let mut v649: R<1>;
	let mut v826: R<1>;
	let mut v827: R<1>;
	let mut v828: bool;
	let mut v817: R<1>;
	let mut v818: R<1>;
	let mut v819: R<1>;
	let mut v820: R<1>;
	let mut v821: R<1>;
	let mut v584: R<1>;
	let mut v585: R<1>;
	let mut v586: R<1>;
	let mut v587: R<1>;
	let mut v588: bool;
	let mut v650: R<2>;
	let mut v651: R<1>;
	let mut v653: R<1>;
	let mut v656: R<1>;
	let mut v657: R<1>;
	let mut v658: bool;
	let mut v831: R<2>;
	let mut v832: R<1>;
	let mut v833: R<1>;
	let mut v836: R<1>;
	let mut v837: R<1>;
	let mut v838: R<1>;
	let mut v839: R<1>;
	let mut v840: R<1>;
	let mut v841: bool;
	let mut v822: R<1>;
	let mut v823: bool;
	let mut v590: u32;
	let mut v660: R<1>;
	let mut v663: R<1>;
	let mut v664: u32;
	let mut v665: R<1>;
	let mut v844: R<1>;
	let mut v845: R<1>;
	let mut v846: R<1>;
	let mut v847: bool;
	let mut v850: R<1>;
	let mut v851: R<1>;
	let mut v871: R<1>;
	let mut v872: R<1>;
	let mut v873: bool;
	let mut v666: bool;
	let mut v853: R<2>;
	let mut v854: R<1>;
	let mut v856: R<1>;
	let mut v859: R<1>;
	let mut v876: R<1>;
	let mut v877: R<1>;
	let mut v880: R<1>;
	let mut v668: bool;
	let mut v860: R<1>;
	let mut v861: R<1>;
	let mut v862: R<1>;
	let mut v864: R<1>;
	let mut v865: R<1>;
	let mut v866: R<1>;
	let mut v868: u32;
	let mut v881: R<1>;
	let mut v882: bool;
	let mut v672: R<1>;
	let mut v675: R<1>;
	let mut v891: R<1>;
	let mut v892: u32;
	let mut v893: R<1>;
	let mut v886: R<1>;
	let mut v887: R<1>;
	let mut v888: R<1>;
	let mut v889: R<1>;
	let mut v676: R<1>;
	let mut v677: R<1>;
	let mut v678: bool;
	let mut v894: bool;
	let mut v683: R<1>;
	let mut v684: R<1>;
	let mut v685: R<1>;
	let mut v686: R<1>;
	let mut v687: R<1>;
	let mut v688: R<1>;
	let mut v689: bool;
	let mut v915: bool;
	let mut v896: R<1>;
	let mut v957: R<1>;
	let mut v958: R<1>;
	let mut v959: R<1>;
	let mut v962: R<1>;
	let mut v963: R<1>;
	let mut v964: R<1>;
	let mut v965: R<1>;
	let mut v966: R<1>;
	let mut v967: R<1>;
	let mut v968: R<1>;
	let mut v970: R<1>;
	let mut v972: R<1>;
	let mut v973: R<1>;
	let mut v975: R<1>;
	let mut v976: R<1>;
	let mut v977: bool;
	let mut v980: R<1>;
	let mut v981: R<1>;
	let mut v982: R<1>;
	let mut v983: R<1>;
	let mut v984: R<1>;
	let mut v692: R<1>;
	let mut v695: R<1>;
	let mut v696: R<1>;
	let mut v697: R<1>;
	let mut v702: R<1>;
	let mut v703: bool;
	let mut v706: R<2>;
	let mut v919: R<1>;
	let mut v922: R<1>;
	let mut v897: R<1>;
	let mut v899: R<1>;
	let mut v900: R<1>;
	let mut v901: R<1>;
	let mut v902: R<1>;
	let mut v903: R<1>;
	let mut v904: R<1>;
	let mut v906: R<1>;
	let mut v907: R<1>;
	let mut v908: R<1>;
	let mut v909: R<1>;
	let mut v910: R<1>;
	let mut v911: R<1>;
	let mut v912: R<1>;
	let mut v913: R<1>;
	let mut v989: R<1>;
	let mut v992: R<1>;
	let mut v993: R<1>;
	let mut v994: R<1>;
	let mut v995: bool;
	let mut v985: R<1>;
	let mut v986: R<1>;
	let mut v987: bool;
	let mut v725: R<1>;
	let mut v726: R<1>;
	let mut v729: R<1>;
	let mut v707: R<2>;
	let mut v712: R<1>;
	let mut v714: R<1>;
	let mut v716: R<1>;
	let mut v719: R<1>;
	let mut v720: R<1>;
	let mut v721: R<1>;
	let mut v722: R<1>;
	let mut v723: bool;
	let mut v923: R<1>;
	let mut v924: R<1>;
	let mut v925: bool;
	let mut v998: R<1>;
	let mut v999: R<1>;
	let mut v1000: bool;
	let mut v1003: R<1>;
	let mut v1033: R<1>;
	let mut v1036: R<1>;
	let mut v1037: R<1>;
	let mut v1038: bool;
	let mut v730: R<2>;
	let mut v732: u32;
	let mut v931: R<2>;
	let mut v932: R<1>;
	let mut v934: R<1>;
	let mut v935: R<1>;
	let mut v936: R<1>;
	let mut v937: bool;
	let mut v1017: R<1>;
	let mut v1018: R<1>;
	let mut v1019: R<1>;
	let mut v1020: bool;
	let mut v1023: R<1>;
	let mut v1006: R<1>;
	let mut v1007: R<1>;
	let mut v1008: R<1>;
	let mut v1009: R<1>;
	let mut v1012: R<1>;
	let mut v1013: R<1>;
	let mut v1015: R<1>;
	let mut v1042: R<1>;
	let mut v1043: R<1>;
	let mut v1044: bool;
	let mut v1047: R<1>;
	let mut v1048: R<1>;
	let mut v940: R<1>;
	let mut v943: R<1>;
	let mut v946: R<1>;
	let mut v1026: R<1>;
	let mut v1027: R<1>;
	let mut v1030: R<1>;
	let mut v1024: R<1>;
	let mut v1100: R<1>;
	let mut v1101: R<1>;
	let mut v1103: R<1>;
	let mut v1104: R<1>;
	let mut v1106: R<1>;
	let mut v1107: R<1>;
	let mut v1111: R<1>;
	let mut v1114: R<1>;
	let mut v1058: R<2>;
	let mut v1071: R<2>;
	let mut v1073: R<1>;
	let mut v1081: R<2>;
	let mut v1082: R<2>;
	let mut v1089: R<2>;
	let mut v1199: R<1>;
	let mut v1200: u32;
	let mut v1201: R<1>;
	let mut v947: R<1>;
	let mut v948: R<1>;
	let mut v949: R<1>;
	let mut v950: R<1>;
	let mut v951: bool;
	let mut v1031: R<1>;
	let mut v1116: R<1>;
	let mut v1117: R<1>;
	let mut v1118: bool;
	let mut v1202: bool;
	let mut v953: u32;
	let mut v1120: R<2>;
	let mut v1121: R<1>;
	let mut v1123: R<1>;
	let mut v1124: R<1>;
	let mut v1125: bool;
	let mut v1128: R<1>;
	let mut v1221: R<1>;
	let mut v1222: R<1>;
	let mut v1223: bool;
	let mut v1204: R<1>;
	let mut v1135: R<2>;
	let mut v1136: R<1>;
	let mut v1138: R<1>;
	let mut v1139: R<1>;
	let mut v1140: bool;
	let mut v1130: R<1>;
	let mut v1131: R<1>;
	let mut v1132: R<1>;
	let mut v1133: bool;
	let mut v1226: R<2>;
	let mut v1227: R<1>;
	let mut v1228: R<1>;
	let mut v1230: R<1>;
	let mut v1234: R<2>;
	let mut v1237: R<1>;
	let mut v1238: R<1>;
	let mut v1239: bool;
	let mut v1214: R<1>;
	let mut v1216: R<1>;
	let mut v1217: R<1>;
	let mut v1218: R<1>;
	let mut v1148: R<1>;
	let mut v1150: R<1>;
	let mut v1151: R<1>;
	let mut v1152: R<1>;
	let mut v1153: R<1>;
	let mut v1154: bool;
	let mut v1181: R<1>;
	let mut v1184: R<1>;
	let mut v1242: R<2>;
	let mut v1243: R<1>;
	let mut v1244: R<1>;
	let mut v1247: R<1>;
	let mut v1248: R<1>;
	let mut v1249: R<1>;
	let mut v1250: R<1>;
	let mut v1255: R<2>;
	let mut v1256: R<1>;
	let mut v1257: R<1>;
	let mut v1258: bool;
	let mut v1261: R<1>;
	let mut v1262: R<1>;
	let mut v1158: R<1>;
	let mut v1160: R<1>;
	let mut v1161: R<1>;
	let mut v1163: R<1>;
	let mut v1164: R<1>;
	let mut v1166: R<1>;
	let mut v1167: R<1>;
	let mut v1172: R<1>;
	let mut v1175: R<1>;
	let mut v1189: R<1>;
	let mut v1190: R<1>;
	let mut v1191: R<1>;
	let mut v1192: R<1>;
	let mut v1193: R<1>;
	let mut v1194: R<1>;
	let mut v1195: R<1>;
	let mut v1301: R<1>;
	let mut v1302: R<1>;
	let mut v1303: R<1>;
	let mut v1304: R<1>;
	let mut v1305: R<1>;
	let mut v1306: R<1>;
	let mut v1307: bool;
	let mut v1263: R<1>;
	let mut v1265: R<1>;
	let mut v1268: R<1>;
	let mut v1269: R<1>;
	let mut v1272: R<1>;
	let mut v1284: R<2>;
	let mut v1285: R<2>;
	let mut v1292: R<2>;
	let mut v1293: R<2>;
	let mut v1298: R<1>;
	let mut v1299: bool;
	let mut v1176: R<1>;
	let mut v1177: R<1>;
	let mut v1178: R<1>;
	let mut v1311: R<1>;
	let mut v1314: R<1>;
	let mut v1315: R<1>;
	let mut v1316: R<1>;
	let mut v1317: bool;
	let mut v1337: u32;
	let mut v1320: R<1>;
	let mut v1323: R<1>;
	let mut v1324: bool;
	let mut v1327: R<1>;
	let mut v1328: R<1>;
	let mut v1331: R<1>;
	let mut v1334: R<1>;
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
			v75 = ib4716312e5e0a72e(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v24, a0, a2);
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
				v93 = i6ba4ddee5851878c(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v79, a0, a1, v88, v90);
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
								v174 = ic90daa2e2dec46b2(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v157, a1, v173);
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
						v127 = i79090b993a3a2814(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v79, a0, v88, v90, splat64(v126 as u64), splat64(v126 as u64));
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
														v332 = i13f4b6bc6112b2c0(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v326, a0, v88, v330, v331);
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
												(v508, v509, v510, v511) = (v476, 0u32, v477, splat(4294967295u32 as u32));
												'l70: loop {
													'b83: {
														v512 = any(&v508);
														if v512 {
															v518 = clt_r(splat(v509 as u32), v120);
															v522 = and_r(and_r(v518, ceq_r(v510, splat(4294967295u32 as u32))), v506);
															v523 = and_r(v508, v522);
															v524 = any(&v523);
															if v524 {
																'b99: {
																	v527 = cne_r(a7, splat(4294967295u32 as u32));
																	v528 = v527;
																	v529 = and_r(v523, v528);
																	v530 = bic_r(v523, v528);
																	v531 = any(&v529);
																	if v531 {
																		v536 = and_r(v527, splat(if ((v509 < 64u32)) { u32::MAX } else { 0 }));
																		v537 = and_r(v529, v536);
																		v538 = bic_r(v529, v536);
																		v543 = lda_u32(add64(a5, cat_w(add_r(a7, splat(4u32.wrapping_mul(v509) as u32)), R([vdupq_n_u32(0); 1]))), v537);
																		v544 = any(&v538);
																		if v544 {
																			v550 = i3062d5e6fc5ef634(Cx { fp: cx.fp.wrapping_add(29184), ..cx }, v538, a0, v88, v90, splat(v509 as u32));
																			v551 = bsl_r(v538, v550, v543);
																			v547 = v551;
																			break 'b99;
																		} else {
																			v547 = v543;
																			break 'b99;
																		}
																	} else {
																		v547 = splat(v37 as u32);
																		break 'b99;
																	}
																}
																'b120: {
																	v548 = any(&v530);
																	if v548 {
																		'b126: {
																			if ((v509 == 0u32)) {
																				v567 = ic9baf0eed8a2313e(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v530, a0, v88, v90, splat(if true { u32::MAX } else { 0 }), splat64((0i64 as i64) as u64), splat64((0i64 as i64) as u64));
																				v576 = v567;
																				break 'b126;
																			} else {
																				v569 = add64(a0, splat64(180u64 as u64));
																				v570 = lda_u32(v569, v530);
																				v571 = id865d4f34f0c8584(Cx { fp: cx.fp.wrapping_add(28160), ..cx }, v530, a0, v570, v511, splat(2u32 as u32));
																				v572 = lda_u32(v569, v530);
																				v573 = id865d4f34f0c8584(Cx { fp: cx.fp.wrapping_add(28160), ..cx }, v530, a0, v572, v511, splat(3u32 as u32));
																				v574 = ic9baf0eed8a2313e(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v530, a0, v88, v90, splat(if false { u32::MAX } else { 0 }), v571, v573);
																				v576 = v574;
																				break 'b126;
																			}
																		}
																		v577 = bsl_r(v530, v576, v547);
																		v557 = v577;
																		break 'b120;
																	} else {
																		v557 = v547;
																		break 'b120;
																	}
																}
																'b133: {
																	v558 = bsl_r(v523, v557, v511);
																	v559 = (v509 as u64);
																	v562 = eq64(and_r(shr64(v445, (v559 as u32) % 64), splat64(1u64 as u64)), splat64(0u64 as u64));
																	v563 = v562;
																	v564 = and_r(v523, v563);
																	v565 = any(&v564);
																	if v565 {
																		v579 = ia9b2c2baf77712fb(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v564, a0, a1, a4, v446, v88, v90, a5, a7, v509, v558, v93, v125, v92);
																		v580 = bsl_r(v564, v579, v562);
																		v583 = v580;
																		break 'b133;
																	} else {
																		v583 = v562;
																		break 'b133;
																	}
																}
																v584 = v583;
																v585 = and_r(v523, v584);
																v586 = bsl_r(v585, splat(v509 as u32), v510);
																v587 = bic_r(v523, v447);
																v588 = any(&v587);
																if v588 {
																	v590 = v509.wrapping_add(1u32);
																	(v508, v509, v510, v511) = (v587, v590, v586, v558);
																	continue 'l70;
																} else {
																	v514 = v586;
																	break 'b83;
																}
															} else {
																v514 = v510;
																break 'b83;
															}
														} else {
															v514 = v510;
															break 'b83;
														}
													}
													v515 = bic_r(v476, v447);
													v516 = cne_r(v514, splat(4294967295u32 as u32));
													(v593, v594, v595) = (v515, 0u32, v514);
													'l91: loop {
														'b112: {
															v596 = any(&v593);
															if v596 {
																v607 = clt_r(splat(v594 as u32), v120);
																v610 = and_r(v607, ceq_r(v595, splat(4294967295u32 as u32)));
																v611 = and_r(v593, v610);
																v612 = any(&v611);
																if v612 {
																	v615 = (v594 as u64);
																	v619 = eq64(and_r(shr64(v445, (v615 as u32) % 64), splat64(1u64 as u64)), splat64(0u64 as u64));
																	v620 = and_r(v611, v619);
																	v621 = bsl_r(v620, splat(v594 as u32), v595);
																	v622 = bic_r(v611, v447);
																	v623 = any(&v622);
																	if v623 {
																		v626 = v594.wrapping_add(1u32);
																		(v593, v594, v595) = (v622, v626, v621);
																		continue 'l91;
																	} else {
																		v598 = v621;
																		break 'b112;
																	}
																} else {
																	v598 = v595;
																	break 'b112;
																}
															} else {
																v598 = v595;
																break 'b112;
															}
														}
														v600 = and_r(cne_r(v598, splat(4294967295u32 as u32)), splat(if a8 { u32::MAX } else { 0 }));
														v603 = and_r(v600, ceq_r(v516, R([vdupq_n_u32(0); 1])));
														v604 = and_r(v515, v603);
														v605 = any(&v604);
														if v605 {
															'b134: {
																v629 = add64(a0, splat64(180u64 as u64));
																v630 = lda_u32(v629, v604);
																v631 = cne_r(a7, splat(4294967295u32 as u32));
																v634 = and_r(v631, clt_r(v598, splat(64u32 as u32)));
																v635 = and_r(v604, v634);
																v636 = bic_r(v604, v634);
																v641 = lda_u32(add64(a5, cat_w(add_r(a7, mul_r(splat(4u32 as u32), v598)), R([vdupq_n_u32(0); 1]))), v635);
																v642 = any(&v636);
																if v642 {
																	v645 = i3062d5e6fc5ef634(Cx { fp: cx.fp.wrapping_add(29184), ..cx }, v636, a0, v88, v90, v598);
																	v646 = bsl_r(v636, v645, v641);
																	v649 = v646;
																	break 'b134;
																} else {
																	v649 = v641;
																	break 'b134;
																}
															}
															v650 = id865d4f34f0c8584(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v604, a0, v630, v649, splat(4u32 as u32));
															v651 = ne64(v650, v96);
															v653 = and_r(v651, ne64(v650, v99));
															v656 = and_r(v653, ne64(v650, v102));
															v657 = and_r(v604, v656);
															v658 = any(&v657);
															if v658 {
																v660 = bsl_r(v657, splat(4294967295u32 as u32), v598);
																(v663, v664, v665) = (v657, 0u32, v660);
																'l146: loop {
																	v666 = any(&v663);
																	if v666 {
																		'b162: {
																			v668 = (v664 < 64u32);
																			if v668 {
																				v672 = bsl_r(v663, ceq_r(v665, splat(4294967295u32 as u32)), splat(if v668 { u32::MAX } else { 0 }));
																				v675 = v672;
																				break 'b162;
																			} else {
																				v675 = splat(if v668 { u32::MAX } else { 0 });
																				break 'b162;
																			}
																		}
																		v676 = v675;
																		v677 = and_r(v663, v676);
																		v678 = any(&v677);
																		if v678 {
																			'b181: {
																				v683 = lda_u8(add64(a5, cat_w(add_r(a6, splat(v664 as u32)), R([vdupq_n_u32(0); 1]))), v677);
																				v684 = v683;
																				v685 = clt_r(v684, v120);
																				v686 = v685;
																				v687 = and_r(v677, v686);
																				v688 = bic_r(v677, v686);
																				v689 = any(&v687);
																				if v689 {
																					'b187: {
																						v692 = lda_u32(v629, v687);
																						v695 = and_r(v631, clt_r(v684, splat(64u32 as u32)));
																						v696 = and_r(v687, v695);
																						v697 = bic_r(v687, v695);
																						v702 = lda_u32(add64(a5, cat_w(add_r(a7, mul_r(splat(4u32 as u32), v684)), R([vdupq_n_u32(0); 1]))), v696);
																						v703 = any(&v697);
																						if v703 {
																							v725 = i3062d5e6fc5ef634(Cx { fp: cx.fp.wrapping_add(29184), ..cx }, v697, a0, v88, v90, v684);
																							v726 = bsl_r(v697, v725, v702);
																							v729 = v726;
																							break 'b187;
																						} else {
																							v729 = v702;
																							break 'b187;
																						}
																					}
																					v730 = id865d4f34f0c8584(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v687, a0, v692, v729, splat(4u32 as u32));
																					v706 = v730;
																					break 'b181;
																				} else {
																					v706 = splat64(v43 as u64);
																					break 'b181;
																				}
																			}
																			v707 = bsl_w(v688, v96, v706);
																			v712 = and_r(v685, eq64(and_r(shrv64(v445, and_r(lo::<1, 2>(cat_w(v683, R([vdupq_n_u32(0); 1]))), splat(63))), splat64(1u64 as u64)), splat64(0u64 as u64)));
																			v714 = and_r(v712, ne64(v707, v96));
																			v716 = and_r(v714, ne64(v707, v99));
																			v719 = and_r(v716, ne64(v707, v102));
																			v720 = and_r(v677, v719);
																			v721 = bsl_r(v720, v684, v665);
																			v722 = bic_r(v677, v447);
																			v723 = any(&v722);
																			if v723 {
																				v732 = v664.wrapping_add(1u32);
																				(v663, v664, v665) = (v722, v732, v721);
																				continue 'l146;
																			} else {
																				v483 = v721;
																				break 'b63;
																			}
																		} else {
																			v483 = v665;
																			break 'b63;
																		}
																	} else {
																		v483 = v665;
																		break 'b63;
																	}
																}
															} else {
																v483 = v598;
																break 'b63;
															}
														} else {
															v483 = v598;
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
												v735 = i3062d5e6fc5ef634(Cx { fp: cx.fp.wrapping_add(29184), ..cx }, v493, a0, v88, v90, v483);
												v736 = bsl_r(v493, v735, v498);
												v739 = v736;
												break 'b71;
											} else {
												v739 = v498;
												break 'b71;
											}
										}
										'b84: {
											v740 = fla((cx.fp as u64).wrapping_add(14080), 8);
											v741 = add64(a0, splat64(180u64 as u64));
											v742 = lda_u32(v741, v462);
											v743 = id865d4f34f0c8584(Cx { fp: cx.fp.wrapping_add(28160), ..cx }, v462, a0, v742, v739, splat(2u32 as u32));
											{ let i = words1(iota(0)); stj_u64(v462, v743, |j| (((cx.fp as u64).wrapping_add(14080)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
											v745 = lda_u32(v741, v462);
											v746 = id865d4f34f0c8584(Cx { fp: cx.fp.wrapping_add(28160), ..cx }, v462, a0, v745, v739, splat(3u32 as u32));
											v747 = lda_u32(v741, v462);
											v748 = id865d4f34f0c8584(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v462, a0, v747, v739, splat(4u32 as u32));
											v749 = lda_u32(v741, v462);
											v750 = id865d4f34f0c8584(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v462, a0, v749, v739, splat(5u32 as u32));
											v751 = i4f1dc82f54a9d166(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v462, a0, v88, v90, a5, a7, v483, v739);
											v753 = eq64(v748, v102);
											v754 = and_r(v462, v753);
											v755 = any(&v754);
											if v755 {
												v757 = fla((cx.fp as u64).wrapping_add(15360), 4);
												{ let i = words1(iota(0)); stj_u32(v754, v446, |j| (((cx.fp as u64).wrapping_add(15360)).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
												v759 = i0b62d8dd08fc883f(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v754, a0, a1, a4, v446, v88, v90, v739, v103, v757);
												v761 = cne_r(v759, splat(0u32 as u32));
												v762 = and_r(v754, v761);
												v763 = bsl_r(v762, v759, v448);
												v764 = orr_r(v447, v762);
												v765 = bic_r(v754, v764);
												v766 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64).wrapping_add(15360)) as *const u32).add(16 * r))));
												v767 = bsl_r(v765, v766, v446);
												(v770, v771, v772, v773) = (v765, v764, v767, v763);
												break 'b84;
											} else {
												(v770, v771, v772, v773) = (v34, v447, v446, v448);
												break 'b84;
											}
										}
										'b104: {
											v774 = bic_r(v462, v770);
											v775 = bic_r(v774, v771);
											v776 = any(&v775);
											if v776 {
												'b113: {
													if v466 {
														v790 = bsl_r(v775, cne_r(v121, splat(4294967295u32 as u32)), splat(if v466 { u32::MAX } else { 0 }));
														v793 = v790;
														break 'b113;
													} else {
														v793 = splat(if v466 { u32::MAX } else { 0 });
														break 'b113;
													}
												}
												v794 = ceq_r(v121, splat(4294967295u32 as u32));
												v795 = eq64(v748, v96);
												v797 = orr_r(v794, v795);
												v798 = bic_r(v775, v797);
												v799 = v793;
												v800 = bic_r(v798, v799);
												v802 = clt_r(v483, v119);
												v803 = bic_r(v800, v802);
												v806 = bsl_r(v798, bsl_r(v800, bsl_r(v803, splat(3u32 as u32), splat(4u32 as u32)), splat(2u32 as u32)), splat(0u32 as u32));
												(v808, v809, v810, v811, v812, v813, v814) = (v775, 0u32, v773, v771, splat(if false { u32::MAX } else { 0 }), splat(if false { u32::MAX } else { 0 }), v450);
												'l125: loop {
													'b137: {
														v815 = any(&v808);
														if v815 {
															v826 = clt_r(splat(v809 as u32), v751);
															v827 = and_r(v808, v826);
															v828 = any(&v827);
															if v828 {
																'b149: {
																	v831 = fla((cx.fp as u64).wrapping_add(16640), 8);
																	v832 = ib994f4918d48d27a(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v827, a0, v88, v90, a5, a7, v483, v739, splat(v809 as u32), v831);
																	v833 = ceq_r(v832, splat(0u32 as u32));
																	v836 = orr_r(v833, ceq_r(v832, splat(254u32 as u32)));
																	v837 = and_r(v827, v836);
																	v838 = bsl_r(v837, splat(8u32 as u32), v810);
																	v839 = orr_r(v811, v837);
																	v840 = bic_r(v827, v839);
																	v841 = any(&v840);
																	if v841 {
																		'b154: {
																			v844 = ceq_r(v832, splat(1u32 as u32));
																			v845 = v844;
																			v846 = and_r(v840, v845);
																			v847 = any(&v846);
																			if v847 {
																				v853 = ld64n((cx.fp as u64).wrapping_add(16640) as u64);
																				v854 = i14f37b582d2034fc(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v846, a1, a4, v772, v853);
																				v856 = bsl_r(v846, ceq_r(v854, splat(4294967295u32 as u32)), v844);
																				v859 = v856;
																				break 'b154;
																			} else {
																				v859 = v844;
																				break 'b154;
																			}
																		}
																		v860 = v859;
																		v861 = and_r(v840, v860);
																		v862 = bsl_r(v861, splat(if true { u32::MAX } else { 0 }), v812);
																		v864 = ceq_r(v832, splat(6u32 as u32));
																		v865 = and_r(v840, v864);
																		v866 = bsl_r(v865, splat(if true { u32::MAX } else { 0 }), v813);
																		(v850, v851) = (v862, v866);
																		break 'b149;
																	} else {
																		(v850, v851) = (v812, v813);
																		break 'b149;
																	}
																}
																if v841 {
																	v868 = v809.wrapping_add(1u32);
																	(v808, v809, v810, v811, v812, v813, v814) = (v840, v868, v838, v839, v850, v851, v832);
																	continue 'l125;
																} else {
																	(v817, v818, v819, v820, v821) = (v839, v838, v850, v851, v832);
																	break 'b137;
																}
															} else {
																(v817, v818, v819, v820, v821) = (v811, v810, v812, v813, v814);
																break 'b137;
															}
														} else {
															(v817, v818, v819, v820, v821) = (v811, v810, v812, v813, v814);
															break 'b137;
														}
													}
													v822 = bic_r(v775, v817);
													v823 = any(&v822);
													if v823 {
														'b157: {
															v871 = v795;
															v872 = bic_r(v822, v871);
															v873 = any(&v872);
															if v873 {
																v876 = ib6f9c133e7beed22(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v872, a1, v750, v751);
																v877 = bsl_r(v872, v876, splat(4294967295u32 as u32));
																v880 = v877;
																break 'b157;
															} else {
																v880 = splat(4294967295u32 as u32);
																break 'b157;
															}
														}
														'b164: {
															v881 = and_r(v822, v871);
															v882 = any(&v881);
															if v882 {
																(v891, v892, v893) = (v881, 0u32, splat(4294967295u32 as u32));
																'l163: loop {
																	'b175: {
																		v894 = any(&v891);
																		if v894 {
																			'b182: {
																				v915 = (v892 < 6u32);
																				if v915 {
																					v919 = bsl_r(v891, ceq_r(v893, splat(4294967295u32 as u32)), splat(if v915 { u32::MAX } else { 0 }));
																					v922 = v919;
																					break 'b182;
																				} else {
																					v922 = splat(if v915 { u32::MAX } else { 0 });
																					break 'b182;
																				}
																			}
																			v923 = v922;
																			v924 = and_r(v891, v923);
																			v925 = any(&v924);
																			if v925 {
																				'b205: {
																					v931 = add64(a1, splat64(((320u32.wrapping_add(4u32.wrapping_mul(7u32.wrapping_add(v892))) as u64)) as u64));
																					v932 = lda_u32(v931, v924);
																					v934 = ne64(cat_w(v932, R([vdupq_n_u32(0); 1])), splat64((0i64 as i64) as u64));
																					v935 = v934;
																					v936 = and_r(v924, v935);
																					v937 = any(&v936);
																					if v937 {
																						v940 = lda_u32(v931, v936);
																						v943 = bsl_r(v936, eq64(cat_w(v940, R([vdupq_n_u32(0); 1])), v750), v934);
																						v946 = v943;
																						break 'b205;
																					} else {
																						v946 = v934;
																						break 'b205;
																					}
																				}
																				v947 = v946;
																				v948 = and_r(v924, v947);
																				v949 = bsl_r(v948, splat(v892 as u32), v893);
																				v950 = bic_r(v924, v817);
																				v951 = any(&v950);
																				if v951 {
																					v953 = v892.wrapping_add(1u32);
																					(v891, v892, v893) = (v950, v953, v949);
																					continue 'l163;
																				} else {
																					v896 = v949;
																					break 'b175;
																				}
																			} else {
																				v896 = v893;
																				break 'b175;
																			}
																		} else {
																			v896 = v893;
																			break 'b175;
																		}
																	}
																	v897 = bic_r(v881, v817);
																	v899 = ceq_r(v896, splat(4294967295u32 as u32));
																	v900 = and_r(v897, v899);
																	v901 = bsl_r(v900, splat(7u32 as u32), v818);
																	v902 = orr_r(v817, v900);
																	v903 = bic_r(v897, v770);
																	v904 = bic_r(v903, v902);
																	v906 = orr_r(v819, v820);
																	v907 = and_r(v904, v906);
																	v908 = bsl_r(v907, splat(5u32 as u32), v901);
																	v909 = orr_r(v902, v907);
																	v910 = bic_r(v904, v770);
																	v911 = bic_r(v910, v909);
																	v912 = bsl_r(v911, splat(5u32 as u32), v449);
																	v913 = bsl_r(v911, v896, v821);
																	(v886, v887, v888, v889) = (v908, v909, v912, v913);
																	break 'b164;
																}
															} else {
																(v886, v887, v888, v889) = (v818, v817, v449, v821);
																break 'b164;
															}
														}
														'b178: {
															if v873 {
																v957 = eq64(v748, v99);
																v958 = and_r(v872, v957);
																v959 = bic_r(v872, v957);
																v962 = and_r(ceq_r(v793, R([vdupq_n_u32(0); 1])), v819);
																v963 = and_r(v958, v962);
																v964 = bsl_r(v963, splat(4u32 as u32), v886);
																v965 = orr_r(v887, v963);
																v966 = bic_r(v958, v770);
																v967 = bic_r(v966, v965);
																v968 = bic_r(v967, v799);
																v970 = bsl_r(v967, bsl_r(v968, splat(4u32 as u32), splat(1u32 as u32)), v888);
																v972 = ceq_r(v880, splat(4294967295u32 as u32));
																v973 = bic_r(v967, v972);
																v975 = bsl_r(v967, bsl_r(v973, v880, splat(255u32 as u32)), v889);
																v976 = bsl_r(v967, splat(1u32 as u32), splat(0u32 as u32));
																v977 = any(&v959);
																if v977 {
																	'b194: {
																		v989 = and_r(v820, v122);
																		v992 = orr_r(v819, and_r(v989, ceq_r(v125, R([vdupq_n_u32(0); 1]))));
																		v993 = v992;
																		v994 = bic_r(v959, v993);
																		v995 = any(&v994);
																		if v995 {
																			'b201: {
																				v998 = v122;
																				v999 = and_r(v994, v998);
																				v1000 = any(&v999);
																				if v1000 {
																					'b206: {
																						v1017 = eq64(v750, v92);
																						v1018 = v1017;
																						v1019 = bic_r(v999, v1018);
																						v1020 = any(&v1019);
																						if v1020 {
																							v1026 = i2ac3e7c9c42b55a2(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v1019, a0, v750);
																							v1027 = bsl_r(v1019, v1026, v1017);
																							v1030 = v1027;
																							break 'b206;
																						} else {
																							v1030 = v1017;
																							break 'b206;
																						}
																					}
																					v1031 = bsl_r(v999, v1030, v122);
																					v1023 = v1031;
																					break 'b201;
																				} else {
																					v1023 = v122;
																					break 'b201;
																				}
																			}
																			v1024 = bsl_r(v994, v1023, v992);
																			v1003 = v1024;
																			break 'b194;
																		} else {
																			v1003 = v992;
																			break 'b194;
																		}
																	}
																	v1006 = orr_r(v793, and_r(v1003, v451));
																	v1007 = bic_r(v959, v1006);
																	v1008 = v1003;
																	v1009 = bic_r(v1007, v1008);
																	v1012 = bsl_r(v959, bsl_r(v1007, bsl_r(v1009, splat(3u32 as u32), splat(2u32 as u32)), splat(1u32 as u32)), v970);
																	v1013 = bic_r(v959, v972);
																	v1015 = bsl_r(v959, bsl_r(v1013, v880, splat(255u32 as u32)), v975);
																	(v980, v981, v982, v983, v984) = (v965, v1012, v1015, v976, v964);
																	break 'b178;
																} else {
																	(v980, v981, v982, v983, v984) = (v965, v970, v975, v976, v964);
																	break 'b178;
																}
															} else {
																(v980, v981, v982, v983, v984) = (v887, v888, v889, splat(0u32 as u32), v886);
																break 'b178;
															}
														}
														v985 = bic_r(v822, v770);
														v986 = bic_r(v985, v980);
														v987 = any(&v986);
														if v987 {
															'b204: {
																v1033 = ceq_r(v981, splat(1u32 as u32));
																v1036 = orr_r(v1033, ceq_r(v981, splat(2u32 as u32)));
																v1037 = and_r(v986, v1036);
																v1038 = any(&v1037);
																if v1038 {
																	'b207: {
																		v1042 = ceq_r(v880, splat(4294967295u32 as u32));
																		v1043 = bic_r(v1037, v1042);
																		v1044 = any(&v1043);
																		if v1044 {
																			v1100 = ceq_r(v880, splat(2u32 as u32));
																			v1101 = bic_r(v1043, v1100);
																			v1103 = ceq_r(v880, splat(3u32 as u32));
																			v1104 = bic_r(v1101, v1103);
																			v1106 = ceq_r(v880, splat(6u32 as u32));
																			v1107 = bic_r(v1104, v1106);
																			v1111 = bsl_r(v1043, bsl_r(v1101, bsl_r(v1104, bsl_r(v1107, splat(1u32 as u32), splat(4294967295u32 as u32)), splat(2u32 as u32)), splat(3u32 as u32)), splat(4294967295u32 as u32));
																			v1114 = v1111;
																			break 'b207;
																		} else {
																			v1114 = splat(4294967295u32 as u32);
																			break 'b207;
																		}
																	}
																	'b217: {
																		v1116 = cne_r(v1114, splat(4294967295u32 as u32));
																		v1117 = and_r(v1037, v1116);
																		v1118 = any(&v1117);
																		if v1118 {
																			v1120 = fla((cx.fp as u64).wrapping_add(18432), 8);
																			v1121 = ib994f4918d48d27a(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v1117, a0, v88, v90, a5, a7, v483, v739, v1114, v1120);
																			v1123 = ceq_r(v1121, splat(1u32 as u32));
																			v1124 = and_r(v1117, v1123);
																			v1125 = any(&v1124);
																			if v1125 {
																				v1135 = ld64n((cx.fp as u64).wrapping_add(18432) as u64);
																				v1136 = i14f37b582d2034fc(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v1124, a1, a4, v772, v1135);
																				v1138 = cne_r(v1136, splat(4294967295u32 as u32));
																				v1139 = and_r(v1124, v1138);
																				v1140 = any(&v1139);
																				if v1140 {
																					'b233: {
																						v1148 = lda_u32(add64(a1, cat_w(add_r(a4, mul_r(splat(4u32 as u32), add_r(v1136, splat(1u32 as u32)))), R([vdupq_n_u32(0); 1]))), v1139);
																						v1150 = and_r(R(core::array::from_fn(|r| vshlq_u32(v1148.0[r], vdupq_n_s32(-(((8u32 as u32) % 32) as i32))))), splat(255u32 as u32));
																						v1151 = clt_r(v1150, splat(6u32 as u32));
																						v1152 = v1151;
																						v1153 = and_r(v1139, v1152);
																						v1154 = any(&v1153);
																						if v1154 {
																							v1158 = and_r(R(core::array::from_fn(|r| vshlq_u32(v1148.0[r], vdupq_n_s32(-(((16u32 as u32) % 32) as i32))))), splat(255u32 as u32));
																							v1160 = ceq_r(v1150, splat(2u32 as u32));
																							v1161 = bic_r(v1153, v1160);
																							v1163 = ceq_r(v1150, splat(3u32 as u32));
																							v1164 = bic_r(v1161, v1163);
																							v1166 = ceq_r(v1150, splat(6u32 as u32));
																							v1167 = bic_r(v1164, v1166);
																							v1172 = bsl_r(v1153, ceq_r(v1158, bsl_r(v1161, bsl_r(v1164, bsl_r(v1167, splat(1u32 as u32), splat(4294967295u32 as u32)), splat(2u32 as u32)), splat(3u32 as u32))), v1151);
																							v1175 = v1172;
																							break 'b233;
																						} else {
																							v1175 = v1151;
																							break 'b233;
																						}
																					}
																					v1176 = v1175;
																					v1177 = and_r(v1139, v1176);
																					v1178 = bsl_r(v1177, v1148, splat(4294967295u32 as u32));
																					v1128 = v1178;
																					break 'b217;
																				} else {
																					v1128 = splat(4294967295u32 as u32);
																					break 'b217;
																				}
																			} else {
																				v1128 = splat(4294967295u32 as u32);
																				break 'b217;
																			}
																		} else {
																			v1128 = splat(4294967295u32 as u32);
																			break 'b217;
																		}
																	}
																	'b229: {
																		v1130 = cne_r(v1128, splat(4294967295u32 as u32));
																		v1131 = and_r(v1037, v1130);
																		v1132 = bic_r(v1037, v1130);
																		v1133 = any(&v1131);
																		if v1133 {
																			v1181 = bsl_r(v1131, and_r(v1128, splat(255u32 as u32)), splat(255u32 as u32));
																			v1184 = v1181;
																			break 'b229;
																		} else {
																			v1184 = splat(255u32 as u32);
																			break 'b229;
																		}
																	}
																	v1189 = orr_r(ceq_r(and_r(v93, ceq_r(v880, splat(6u32 as u32))), R([vdupq_n_u32(0); 1])), v793);
																	v1190 = and_r(v1132, v1189);
																	v1191 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64).wrapping_add(12544)) as *const u32).add(16 * r))));
																	v1192 = bsl_r(v1190, v1191, splat(4294967295u32 as u32));
																	v1193 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64).wrapping_add(12544)) as *const u32).add(16 * r))));
																	v1194 = bsl_r(v1190, v1193, v1184);
																	v1195 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64).wrapping_add(12544)) as *const u32).add(16 * r))));
																	{ let i = words1(iota(0)); stj_u32(v1190, add_r(v1195, splat(1u32 as u32)), |j| (((cx.fp as u64).wrapping_add(12544)).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
																	(v1047, v1048) = (v1192, v1194);
																	break 'b204;
																} else {
																	(v1047, v1048) = (splat(4294967295u32 as u32), splat(255u32 as u32));
																	break 'b204;
																}
															}
															sta_u32(add64(a1, cat_w(add_r(a4, mul_r(splat(4u32 as u32), v772)), R([vdupq_n_u32(0); 1]))), v986, v981);
															v1058 = add64(a1, cat_w(add_r(a4, mul_r(splat(4u32 as u32), add_r(v772, splat(1u32 as u32)))), R([vdupq_n_u32(0); 1])));
															sta_u32(v1058, v986, (lo::<1, 2>(v750)));
															sta_u32(add64(a1, cat_w(add_r(a4, mul_r(splat(4u32 as u32), add_r(v772, splat(2u32 as u32)))), R([vdupq_n_u32(0); 1]))), v986, v751);
															v1071 = add64(a1, cat_w(add_r(a4, mul_r(splat(4u32 as u32), add_r(v772, splat(3u32 as u32)))), R([vdupq_n_u32(0); 1])));
															v1073 = orr_r(v982, R(core::array::from_fn(|r| vshlq_u32(v806.0[r], vdupq_n_s32((((8u32 as u32) % 32) as i32))))));
															sta_u32(v1071, v986, orr_r(v1073, R(core::array::from_fn(|r| vshlq_u32(v983.0[r], vdupq_n_s32((((16u32 as u32) % 32) as i32)))))));
															v1081 = add64(a1, cat_w(add_r(a4, mul_r(splat(4u32 as u32), add_r(v772, splat(4u32 as u32)))), R([vdupq_n_u32(0); 1])));
															v1082 = ld64n((cx.fp as u64).wrapping_add(14080) as u64);
															sta_u32(v1081, v986, (lo::<1, 2>(v1082)));
															v1089 = add64(a1, cat_w(add_r(a4, mul_r(splat(4u32 as u32), add_r(v772, splat(5u32 as u32)))), R([vdupq_n_u32(0); 1])));
															sta_u32(v1089, v986, (lo::<1, 2>(v746)));
															sta_u32(add64(a1, cat_w(add_r(a4, mul_r(splat(4u32 as u32), add_r(v772, splat(6u32 as u32)))), R([vdupq_n_u32(0); 1]))), v986, v1047);
															(v1199, v1200, v1201) = (v986, 0u32, splat(0u32 as u32));
															'l208: loop {
																'b220: {
																	v1202 = any(&v1199);
																	if v1202 {
																		v1221 = clt_r(splat(v1200 as u32), v751);
																		v1222 = and_r(v1199, v1221);
																		v1223 = any(&v1222);
																		if v1223 {
																			'b232: {
																				v1226 = fla((cx.fp as u64).wrapping_add(18432), 8);
																				v1227 = ib994f4918d48d27a(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v1222, a0, v88, v90, a5, a7, v483, v739, splat(v1200 as u32), v1226);
																				v1228 = add_r(v772, splat(8u32 as u32));
																				v1230 = add_r(v1228, splat(4u32.wrapping_mul(v1200) as u32));
																				v1234 = add64(a1, cat_w(add_r(a4, mul_r(splat(4u32 as u32), v1230)), R([vdupq_n_u32(0); 1])));
																				sta_u32(v1234, v1222, splat(0u32 as u32));
																				v1237 = ceq_r(v1227, splat(1u32 as u32));
																				v1238 = and_r(v1222, v1237);
																				v1239 = any(&v1238);
																				if v1239 {
																					v1242 = ld64n((cx.fp as u64).wrapping_add(18432) as u64);
																					v1243 = i14f37b582d2034fc(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v1238, a1, a4, v1230, v1242);
																					v1244 = cne_r(v1243, splat(4294967295u32 as u32));
																					v1247 = and_r(v1244, cge_r(v1243, v772));
																					v1248 = and_r(v1238, v1247);
																					v1249 = bic_r(v1238, v1247);
																					v1250 = bsl_r(v1248, splat(3u32 as u32), v1227);
																					v1255 = add64(a1, cat_w(add_r(a4, mul_r(splat(4u32 as u32), add_r(v1243, splat(1u32 as u32)))), R([vdupq_n_u32(0); 1])));
																					v1256 = lda_u32(v1255, v1248);
																					v1257 = bsl_r(v1248, v1256, splat(0u32 as u32));
																					v1258 = any(&v1249);
																					if v1258 {
																						v1301 = v1244;
																						v1302 = and_r(v1249, v1301);
																						v1303 = bic_r(v1249, v1301);
																						v1304 = bsl_r(v1302, splat(2u32 as u32), v1250);
																						v1305 = lda_u32(v1255, v1302);
																						v1306 = bsl_r(v1302, v1305, v1257);
																						v1307 = any(&v1303);
																						if v1307 {
																							'b240: {
																								v1311 = and_r(v93, cne_r(v880, splat(4294967295u32 as u32)));
																								v1314 = and_r(v1311, splat(if ((v1200 == 0u32)) { u32::MAX } else { 0 }));
																								v1315 = and_r(v1303, v1314);
																								v1316 = bic_r(v1303, v1314);
																								v1317 = any(&v1315);
																								if v1317 {
																									v1320 = bsl_r(v1315, splat(65535u32 as u32), v1306);
																									v1323 = v1320;
																									break 'b240;
																								} else {
																									v1323 = v1306;
																									break 'b240;
																								}
																							}
																							v1324 = any(&v1316);
																							if v1324 {
																								v1327 = ceq_r(v880, splat(4294967295u32 as u32));
																								v1328 = bic_r(v1316, v1327);
																								v1331 = orr_r(v1048, R(core::array::from_fn(|r| vshlq_u32(bsl_r(v1328, v880, splat(254u32 as u32)).0[r], vdupq_n_s32((((8u32 as u32) % 32) as i32))))));
																								v1334 = bsl_r(v1316, orr_r(v1331, splat(v1200.wrapping_shl(16u32 as u32) as u32)), v1323);
																								(v1261, v1262) = (v1304, v1334);
																								break 'b232;
																							} else {
																								(v1261, v1262) = (v1304, v1323);
																								break 'b232;
																							}
																						} else {
																							(v1261, v1262) = (v1304, v1306);
																							break 'b232;
																						}
																					} else {
																						(v1261, v1262) = (v1250, v1257);
																						break 'b232;
																					}
																				} else {
																					(v1261, v1262) = (v1227, splat(0u32 as u32));
																					break 'b232;
																				}
																			}
																			v1263 = ceq_r(v1261, splat(2u32 as u32));
																			v1265 = orr_r(v1263, ceq_r(v1261, splat(4u32 as u32)));
																			v1268 = orr_r(v1265, ceq_r(v1261, splat(5u32 as u32)));
																			v1269 = and_r(v1222, v1268);
																			v1272 = bsl_r(v1269, orr_r(v1201, splat(1u32.wrapping_shl(v1200 as u32) as u32)), v1201);
																			sta_u32(v1234, v1222, v1261);
																			sta_u32(add64(a1, cat_w(add_r(a4, mul_r(splat(4u32 as u32), add_r(v1230, splat(1u32 as u32)))), R([vdupq_n_u32(0); 1]))), v1222, v1262);
																			v1284 = add64(a1, cat_w(add_r(a4, mul_r(splat(4u32 as u32), add_r(v1230, splat(2u32 as u32)))), R([vdupq_n_u32(0); 1])));
																			v1285 = ld64n((cx.fp as u64).wrapping_add(18432) as u64);
																			sta_u32(v1284, v1222, (lo::<1, 2>(v1285)));
																			v1292 = add64(a1, cat_w(add_r(a4, mul_r(splat(4u32 as u32), add_r(v1230, splat(3u32 as u32)))), R([vdupq_n_u32(0); 1])));
																			v1293 = ld64n((cx.fp as u64).wrapping_add(18432) as u64);
																			sta_u32(v1292, v1222, (lo::<1, 2>(shr64(v1293, (32u64 as u32) % 64))));
																			v1298 = bic_r(v1222, v980);
																			v1299 = any(&v1298);
																			if v1299 {
																				v1337 = v1200.wrapping_add(1u32);
																				(v1199, v1200, v1201) = (v1298, v1337, v1272);
																				continue 'l208;
																			} else {
																				v1204 = v1272;
																				break 'b220;
																			}
																		} else {
																			v1204 = v1201;
																			break 'b220;
																		}
																	} else {
																		v1204 = v1201;
																		break 'b220;
																	}
																}
																sta_u32(add64(a1, cat_w(add_r(a4, mul_r(splat(4u32 as u32), add_r(v772, splat(7u32 as u32)))), R([vdupq_n_u32(0); 1]))), v986, v1204);
																v1214 = bsl_r(v986, add_r(v772, add_r(splat(8u32 as u32), mul_r(splat(4u32 as u32), v751))), v772);
																v1216 = ne64(v748, v96);
																v1217 = and_r(v986, v1216);
																v1218 = bsl_r(v1217, splat(if false { u32::MAX } else { 0 }), v451);
																(v780, v781, v782, v783, v784, v785) = (v980, v1214, v984, v981, v982, v1218);
																break 'b104;
															}
														} else {
															(v780, v781, v782, v783, v784, v785) = (v980, v772, v984, v981, v982, v451);
															break 'b104;
														}
													} else {
														(v780, v781, v782, v783, v784, v785) = (v817, v772, v818, v449, v821, v451);
														break 'b104;
													}
												}
											} else {
												(v780, v781, v782, v783, v784, v785) = (v771, v772, v773, v449, v450, v451);
												break 'b104;
											}
										}
										v786 = bic_r(v462, v780);
										v787 = any(&v786);
										if v787 {
											v1340 = v444.wrapping_add(1u32);
											(v443, v444, v445, v446, v447, v448, v449, v450, v451) = (v786, v1340, v487, v781, v780, v782, v783, v784, v785);
											continue 'l31;
										} else {
											(v454, v455, v456) = (v780, v781, v782);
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
									v1343 = and_r(v457, v218);
									v1344 = any(&v1343);
									if v1344 {
										sta_u32(add64(a1, cat_w(add_r(a4, mul_r(splat(4u32 as u32), v455)), R([vdupq_n_u32(0); 1]))), v1343, splat(8u32 as u32));
										sta_u32(add64(a1, cat_w(add_r(a4, mul_r(splat(4u32 as u32), add_r(v455, splat(1u32 as u32)))), R([vdupq_n_u32(0); 1]))), v1343, v141);
										sta_u32(add64(a1, cat_w(add_r(a4, mul_r(splat(4u32 as u32), add_r(v455, splat(2u32 as u32)))), R([vdupq_n_u32(0); 1]))), v1343, splat(0u32 as u32));
										sta_u32(add64(a1, cat_w(add_r(a4, mul_r(splat(4u32 as u32), add_r(v455, splat(3u32 as u32)))), R([vdupq_n_u32(0); 1]))), v1343, splat(255u32 as u32));
										sta_u32(add64(a1, cat_w(add_r(a4, mul_r(splat(4u32 as u32), add_r(v455, splat(4u32 as u32)))), R([vdupq_n_u32(0); 1]))), v1343, splat(4294967295u32 as u32));
										sta_u32(add64(a1, cat_w(add_r(a4, mul_r(splat(4u32 as u32), add_r(v455, splat(5u32 as u32)))), R([vdupq_n_u32(0); 1]))), v1343, splat(4294967295u32 as u32));
										sta_u32(add64(a1, cat_w(add_r(a4, mul_r(splat(4u32 as u32), add_r(v455, splat(6u32 as u32)))), R([vdupq_n_u32(0); 1]))), v1343, splat(4294967295u32 as u32));
										sta_u32(add64(a1, cat_w(add_r(a4, mul_r(splat(4u32 as u32), add_r(v455, splat(7u32 as u32)))), R([vdupq_n_u32(0); 1]))), v1343, splat(0u32 as u32));
										v1394 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64).wrapping_add(12544)) as *const u32).add(16 * r))));
										sta_u32(v232, v1343, v1394);
										v1396 = bsl_r(v1343, splat(0u32 as u32), v456);
										v1397 = orr_r(v454, v1343);
										(v1400, v1401) = (v1397, v1396);
										break 'b60;
									} else {
										(v1400, v1401) = (v454, v456);
										break 'b60;
									}
								}
								v1402 = bic_r(v457, v1400);
								v1403 = any(&v1402);
								if v1403 {
									sta_u32(add64(a1, cat_w(add_r(a4, mul_r(splat(4u32 as u32), v455)), R([vdupq_n_u32(0); 1]))), v1402, splat(6u32 as u32));
									sta_u32(add64(a1, cat_w(add_r(a4, mul_r(splat(4u32 as u32), add_r(v455, splat(1u32 as u32)))), R([vdupq_n_u32(0); 1]))), v1402, v141);
									sta_u32(add64(a1, cat_w(add_r(a4, mul_r(splat(4u32 as u32), add_r(v455, splat(2u32 as u32)))), R([vdupq_n_u32(0); 1]))), v1402, v127);
									sta_u32(add64(a1, cat_w(add_r(a4, mul_r(splat(4u32 as u32), add_r(v455, splat(3u32 as u32)))), R([vdupq_n_u32(0); 1]))), v1402, splat(255u32 as u32));
									sta_u32(add64(a1, cat_w(add_r(a4, mul_r(splat(4u32 as u32), add_r(v455, splat(4u32 as u32)))), R([vdupq_n_u32(0); 1]))), v1402, splat(4294967295u32 as u32));
									sta_u32(add64(a1, cat_w(add_r(a4, mul_r(splat(4u32 as u32), add_r(v455, splat(5u32 as u32)))), R([vdupq_n_u32(0); 1]))), v1402, splat(4294967295u32 as u32));
									sta_u32(add64(a1, cat_w(add_r(a4, mul_r(splat(4u32 as u32), add_r(v455, splat(6u32 as u32)))), R([vdupq_n_u32(0); 1]))), v1402, splat(4294967295u32 as u32));
									(v1448, v1449, v1450, v1451, v1452) = (v1402, 0u32, v1401, v1400, splat(0u32 as u32));
									'l69: loop {
										'b80: {
											v1453 = any(&v1448);
											if v1453 {
												v1462 = clt_r(splat(v1449 as u32), v127);
												v1463 = and_r(v1448, v1462);
												v1464 = any(&v1463);
												if v1464 {
													'b96: {
														v1468 = ib72dab857cc60ed3(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v1463, a0, v88, v90, splat64(v126 as u64), splat64(v126 as u64), splat64(((v1449 as i64)) as u64));
														v1470 = ceq_r(v1468, splat(4294967295u32 as u32));
														v1471 = and_r(v1463, v1470);
														v1472 = bsl_r(v1471, splat(8u32 as u32), v1450);
														v1473 = orr_r(v1451, v1471);
														v1474 = bic_r(v1463, v1473);
														v1475 = any(&v1474);
														if v1475 {
															'b105: {
																v1478 = cat_w(v1468, R([vdupq_n_u32(0); 1]));
																v1479 = fla((cx.fp as u64).wrapping_add(14080), 8);
																v1480 = i13f4b6bc6112b2c0(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v1474, a0, v88, v1478, v1479);
																v1481 = add_r(v455, splat(8u32 as u32));
																v1483 = add_r(v1481, splat(4u32.wrapping_mul(v1449) as u32));
																v1485 = ceq_r(v1480, splat(1u32 as u32));
																v1486 = and_r(v1474, v1485);
																v1487 = bic_r(v1474, v1485);
																v1488 = any(&v1486);
																if v1488 {
																	v1497 = ld64n((cx.fp as u64).wrapping_add(14080) as u64);
																	v1498 = i14f37b582d2034fc(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v1486, a1, a4, v455, v1497);
																	v1500 = ceq_r(v1498, splat(4294967295u32 as u32));
																	v1501 = and_r(v1486, v1500);
																	v1502 = bsl_r(v1501, splat(6u32 as u32), v1472);
																	v1503 = orr_r(v1473, v1501);
																	v1504 = bic_r(v1486, v1503);
																	v1505 = bsl_r(v1504, splat(2u32 as u32), v1480);
																	v1511 = lda_u32(add64(a1, cat_w(add_r(a4, mul_r(splat(4u32 as u32), add_r(v1498, splat(1u32 as u32)))), R([vdupq_n_u32(0); 1]))), v1504);
																	v1512 = bsl_r(v1504, v1511, splat(0u32 as u32));
																	(v1515, v1516, v1517, v1518) = (v1505, v1502, v1503, v1512);
																	break 'b105;
																} else {
																	(v1515, v1516, v1517, v1518) = (v1480, v1472, v1473, splat(0u32 as u32));
																	break 'b105;
																}
															}
															v1520 = ceq_r(v1515, splat(6u32 as u32));
															v1521 = and_r(v1487, v1520);
															v1522 = bic_r(v1487, v1520);
															v1523 = bsl_r(v1521, splat(6u32 as u32), v1516);
															v1524 = orr_r(v1517, v1521);
															v1526 = ceq_r(v1515, splat(0u32 as u32));
															v1527 = and_r(v1522, v1526);
															v1528 = bsl_r(v1527, splat(8u32 as u32), v1523);
															v1529 = orr_r(v1524, v1527);
															v1530 = bic_r(v1474, v1529);
															v1531 = any(&v1530);
															if v1531 {
																v1535 = bsl_r(v1530, orr_r(v1452, splat(1u32.wrapping_shl(v1449 as u32) as u32)), v1452);
																sta_u32(add64(a1, cat_w(add_r(a4, mul_r(splat(4u32 as u32), v1483)), R([vdupq_n_u32(0); 1]))), v1530, v1515);
																sta_u32(add64(a1, cat_w(add_r(a4, mul_r(splat(4u32 as u32), add_r(v1483, splat(1u32 as u32)))), R([vdupq_n_u32(0); 1]))), v1530, v1518);
																v1551 = add64(a1, cat_w(add_r(a4, mul_r(splat(4u32 as u32), add_r(v1483, splat(2u32 as u32)))), R([vdupq_n_u32(0); 1])));
																v1552 = ld64n((cx.fp as u64).wrapping_add(14080) as u64);
																sta_u32(v1551, v1530, (lo::<1, 2>(v1552)));
																v1559 = add64(a1, cat_w(add_r(a4, mul_r(splat(4u32 as u32), add_r(v1483, splat(3u32 as u32)))), R([vdupq_n_u32(0); 1])));
																v1560 = ld64n((cx.fp as u64).wrapping_add(14080) as u64);
																sta_u32(v1559, v1530, (lo::<1, 2>(shr64(v1560, (32u64 as u32) % 64))));
																(v1491, v1492, v1493) = (v1529, v1528, v1535);
																break 'b96;
															} else {
																(v1491, v1492, v1493) = (v1529, v1528, v1452);
																break 'b96;
															}
														} else {
															(v1491, v1492, v1493) = (v1473, v1472, v1452);
															break 'b96;
														}
													}
													v1494 = bic_r(v1463, v1491);
													v1495 = any(&v1494);
													if v1495 {
														v1567 = v1449.wrapping_add(1u32);
														(v1448, v1449, v1450, v1451, v1452) = (v1494, v1567, v1492, v1491, v1493);
														continue 'l69;
													} else {
														(v1455, v1456, v1457) = (v1491, v1493, v1492);
														break 'b80;
													}
												} else {
													(v1455, v1456, v1457) = (v1451, v1452, v1450);
													break 'b80;
												}
											} else {
												(v1455, v1456, v1457) = (v1451, v1452, v1450);
												break 'b80;
											}
										}
										v1458 = bic_r(v1402, v1455);
										v1459 = any(&v1458);
										if v1459 {
											sta_u32(add64(a1, cat_w(add_r(a4, mul_r(splat(4u32 as u32), add_r(v455, splat(7u32 as u32)))), R([vdupq_n_u32(0); 1]))), v1458, v1456);
											v1576 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64).wrapping_add(12544)) as *const u32).add(16 * r))));
											sta_u32(v232, v1458, v1576);
											v1578 = bsl_r(v1458, splat(0u32 as u32), v1457);
											v84 = v1578;
											break 'b5;
										} else {
											v84 = v1457;
											break 'b5;
										}
									}
								} else {
									v84 = v1401;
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
			v82 = i7bc1a884a788355b(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v24, v59, v63, a2, a3, a4, v68, a6, a7, a8);
			v84 = v82;
			break 'b5;
		}
	}
	return v84;
}

/// `key_cols`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ia0807a825ebffc3d(cx: Cx, k: R<1>, a0: u64, a1: R<1>) -> R<2> {
	let mut v1: R<1>;
	let mut v9: R<1>;
	let mut v10: u32;
	let mut v11: R<2>;
	let mut v12: bool;
	let mut v17: R<1>;
	let mut v18: R<1>;
	let mut v19: bool;
	let mut v14: R<2>;
	let mut v25: u8;
	let mut v26: u64;
	let mut v31: R<2>;
	let mut v34: u32;
	v1 = k;
	(v9, v10, v11) = (v1, 0u32, splat64(0u64 as u64));
	'l1: loop {
		'b6: {
			v12 = any(&v9);
			if v12 {
				v17 = clt_r(splat(v10 as u32), a1);
				v18 = and_r(v9, v17);
				v19 = any(&v18);
				if v19 {
					v25 = (((a0.wrapping_add(((48u32.wrapping_add(v10) as u64))) as u64)) as *const u8).read_unaligned();
					v26 = (v25 as u64);
					v31 = bsl_w(v18, orr_r(v11, splat64(v26.wrapping_shl(((4u32.wrapping_mul(v10) as u64)) as u32) as u64)), v11);
					if v19 {
						v34 = v10.wrapping_add(1u32);
						(v9, v10, v11) = (v18, v34, v31);
						continue 'l1;
					} else {
						v14 = v31;
						break 'b6;
					}
				} else {
					v14 = v11;
					break 'b6;
				}
			} else {
				v14 = v11;
				break 'b6;
			}
		}
		return v14;
	}
}

/// `clif_bloom_mask`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ia081d1de09991e14(cx: Cx, k: R<1>, a0: R<2>, a1: R<1>, a2: R<2>) -> R<2> {
	let mut v4: R<1>;
	let mut v11: u64;
	let mut v13: R<1>;
	let mut v14: R<1>;
	let mut v15: bool;
	let mut v23: R<2>;
	let mut v30: R<2>;
	let mut v37: R<2>;
	let mut v44: R<2>;
	let mut v51: R<2>;
	let mut v55: R<2>;
	let mut v53: R<2>;
	'b3: {
		v4 = k;
		v11 = (l64(a0)[first(&v4) & 15] as u64);
		v13 = eq64(a0, splat64(v11 as u64));
		v14 = bic_r(v4, v13);
		v15 = any(&v14);
		if v15 {
			v23 = orr_r(splat64(0u64 as u64), shlv64(splat64(1u64 as u64), and_r(lo::<1, 2>(cat_w(and_r(and_r((lo::<1, 2>(shr64(a2, (0u64 as u32) % 64))), splat(63u32 as u32)), splat(63u32 as u32)), R([vdupq_n_u32(0); 1]))), splat(63))));
			v30 = orr_r(v23, shlv64(splat64(1u64 as u64), and_r(lo::<1, 2>(cat_w(and_r(and_r((lo::<1, 2>(shr64(a2, (6u64 as u32) % 64))), splat(63u32 as u32)), splat(63u32 as u32)), R([vdupq_n_u32(0); 1]))), splat(63))));
			v37 = orr_r(v30, shlv64(splat64(1u64 as u64), and_r(lo::<1, 2>(cat_w(and_r(and_r((lo::<1, 2>(shr64(a2, (12u64 as u32) % 64))), splat(63u32 as u32)), splat(63u32 as u32)), R([vdupq_n_u32(0); 1]))), splat(63))));
			v44 = orr_r(v37, shlv64(splat64(1u64 as u64), and_r(lo::<1, 2>(cat_w(and_r(and_r((lo::<1, 2>(shr64(a2, (18u64 as u32) % 64))), splat(63u32 as u32)), splat(63u32 as u32)), R([vdupq_n_u32(0); 1]))), splat(63))));
			v51 = orr_r(v44, shlv64(splat64(1u64 as u64), and_r(lo::<1, 2>(cat_w(and_r(and_r((lo::<1, 2>(shr64(a2, (24u64 as u32) % 64))), splat(63u32 as u32)), splat(63u32 as u32)), R([vdupq_n_u32(0); 1]))), splat(63))));
			v55 = v51;
			break 'b3;
		} else {
			v53 = ib07f444418e51258(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v4, v11, a1, a2);
			v55 = v53;
			break 'b3;
		}
	}
	return v55;
}

/// `ch_single`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ia08e211ca819416e(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: R<2>, a3: R<2>) -> R<1> {
	let mut v3: R<1>;
	let mut v8: R<1>;
	let mut v16: bool;
	let mut v18: u32;
	let mut v19: R<1>;
	let mut v21: R<1>;
	let mut v22: R<1>;
	let mut v23: R<2>;
	let mut v24: R<2>;
	let mut v25: R<1>;
	let mut v26: R<1>;
	let mut v27: R<1>;
	let mut v28: R<1>;
	let mut v29: R<2>;
	let mut v30: R<1>;
	let mut v31: bool;
	let mut v40: R<1>;
	let mut v41: R<1>;
	let mut v42: bool;
	let mut v33: R<1>;
	let mut v34: R<1>;
	let mut v35: R<1>;
	let mut v45: R<2>;
	let mut v46: R<2>;
	let mut v47: R<2>;
	let mut v48: R<2>;
	let mut v49: R<1>;
	let mut v50: R<2>;
	let mut v51: R<1>;
	let mut v52: R<1>;
	let mut v53: R<1>;
	let mut v54: R<1>;
	let mut v55: R<1>;
	let mut v56: bool;
	let mut v36: R<1>;
	let mut v59: R<2>;
	let mut v60: R<1>;
	let mut v61: R<1>;
	let mut v63: R<1>;
	let mut v64: R<1>;
	let mut v65: R<1>;
	let mut v66: R<1>;
	let mut v67: R<1>;
	let mut v68: R<1>;
	let mut v69: bool;
	let mut v72: R<1>;
	let mut v73: R<1>;
	let mut v74: R<1>;
	let mut v75: R<2>;
	let mut v76: R<1>;
	let mut v80: R<1>;
	let mut v82: R<1>;
	let mut v83: R<1>;
	let mut v84: R<1>;
	let mut v85: R<1>;
	let mut v86: R<1>;
	let mut v87: R<1>;
	let mut v88: bool;
	let mut v77: R<1>;
	let mut v78: bool;
	let mut v91: R<2>;
	let mut v92: R<2>;
	let mut v93: R<1>;
	let mut v95: R<1>;
	let mut v96: R<1>;
	let mut v97: R<1>;
	let mut v98: R<1>;
	let mut v99: R<1>;
	let mut v100: R<1>;
	let mut v101: R<1>;
	let mut v102: R<1>;
	let mut v103: R<2>;
	let mut v106: R<1>;
	let mut v107: R<1>;
	let mut v108: R<1>;
	let mut v109: R<1>;
	let mut v110: R<1>;
	let mut v111: R<1>;
	let mut v112: R<1>;
	let mut v113: R<1>;
	let mut v114: R<2>;
	let mut v115: R<2>;
	let mut v118: R<1>;
	v3 = k;
	v8 = R([vdupq_n_u32(0); 1]);
	v16 = false;
	v18 = (((a0.wrapping_add(180u64) as u64)) as *const u32).read_unaligned();
	v19 = i76b45cf0934274d0(Cx { fp: cx.fp.wrapping_add(10752), ..cx }, v3, a0, a2, a3, true, (0i64 as i64), (0i64 as i64));
	(v21, v22, v23, v24, v25, v26, v27, v28, v29, v30) = (v3, v19, splat64((0i64 as i64) as u64), splat64((0i64 as i64) as u64), splat(if true { u32::MAX } else { 0 }), v8, splat(if v16 { u32::MAX } else { 0 }), splat(if false { u32::MAX } else { 0 }), splat64((0i64 as i64) as u64), splat(if false { u32::MAX } else { 0 }));
	'l1: loop {
		'b6: {
			v31 = any(&v21);
			if v31 {
				v40 = cne_r(v22, splat(4294967295u32 as u32));
				v41 = and_r(v21, v40);
				v42 = any(&v41);
				if v42 {
					'b11: {
						v45 = i9a4ce25acd7f9b45(Cx { fp: cx.fp.wrapping_add(18432), ..cx }, v41, a0, v18, v22, 2u32);
						v46 = bsl_w(v41, v45, v23);
						v47 = i9a4ce25acd7f9b45(Cx { fp: cx.fp.wrapping_add(18432), ..cx }, v41, a0, v18, v22, 3u32);
						v48 = bsl_w(v41, v47, v24);
						v49 = bsl_r(v41, splat(if false { u32::MAX } else { 0 }), v25);
						v50 = i9a4ce25acd7f9b45(Cx { fp: cx.fp.wrapping_add(10752), ..cx }, v41, a0, v18, v22, 4u32);
						v51 = i21fa594cb479877e(Cx { fp: cx.fp.wrapping_add(10752), ..cx }, v41, a1, v50);
						v52 = v51;
						v53 = and_r(v41, v52);
						v54 = bic_r(v41, v53);
						v55 = bic_r(v54, v26);
						v56 = any(&v55);
						if v56 {
							v59 = i9a4ce25acd7f9b45(Cx { fp: cx.fp.wrapping_add(10752), ..cx }, v55, a0, v18, v22, 5u32);
							v60 = id52ed2817f934cd0(Cx { fp: cx.fp.wrapping_add(10752), ..cx }, v55, a0, a2, a3, v46, v48);
							v61 = i3b5ca8318c6832a5(Cx { fp: cx.fp.wrapping_add(10752), ..cx }, v55, a1, v59, v60);
							v63 = ceq_r(v61, splat(4294967295u32 as u32));
							v64 = and_r(v55, v63);
							v65 = bsl_r(v64, splat(if false { u32::MAX } else { 0 }), v27);
							v66 = orr_r(v26, v64);
							v67 = bic_r(v55, v53);
							v68 = bic_r(v67, v66);
							v69 = any(&v68);
							if v69 {
								v80 = ia9f9c8e7e9db7575(Cx { fp: cx.fp.wrapping_add(10752), ..cx }, v68, a0, a2, a3, v46, v48, (0i64 as i64));
								v82 = ceq_r(v80, splat(4294967295u32 as u32));
								v83 = and_r(v68, v82);
								v84 = bsl_r(v83, splat(if false { u32::MAX } else { 0 }), v65);
								v85 = orr_r(v66, v83);
								v86 = bic_r(v68, v53);
								v87 = bic_r(v86, v85);
								v88 = any(&v87);
								if v88 {
									v91 = cat_w(v80, R([vdupq_n_u32(0); 1]));
									v92 = fla((cx.fp as u64).wrapping_add(9728), 8);
									v93 = i13f4b6bc6112b2c0(Cx { fp: cx.fp.wrapping_add(10752), ..cx }, v87, splat64(a0 as u64), a2, v91, v92);
									v95 = cne_r(v93, splat(1u32 as u32));
									v96 = and_r(v87, v95);
									v97 = bsl_r(v96, splat(if false { u32::MAX } else { 0 }), v84);
									v98 = orr_r(v85, v96);
									v99 = bic_r(v87, v53);
									v100 = bic_r(v99, v98);
									v101 = v28;
									v102 = and_r(v100, v101);
									v103 = ld64n((cx.fp as u64).wrapping_add(9728) as u64);
									v106 = and_r(v28, ne64(v29, v103));
									v107 = and_r(v100, v106);
									v108 = bsl_r(v107, splat(if false { u32::MAX } else { 0 }), v97);
									v109 = orr_r(v98, v107);
									v110 = bic_r(v100, v53);
									v111 = bic_r(v110, v109);
									v112 = bsl_r(v111, splat(if true { u32::MAX } else { 0 }), v30);
									v113 = bsl_r(v111, splat(if true { u32::MAX } else { 0 }), v28);
									v114 = ld64n((cx.fp as u64).wrapping_add(9728) as u64);
									v115 = bsl_w(v111, v114, v29);
									(v72, v73, v74, v75, v76) = (v109, v108, v113, v115, v112);
									break 'b11;
								} else {
									(v72, v73, v74, v75, v76) = (v85, v84, v28, v29, v30);
									break 'b11;
								}
							} else {
								(v72, v73, v74, v75, v76) = (v66, v65, v28, v29, v30);
								break 'b11;
							}
						} else {
							(v72, v73, v74, v75, v76) = (v26, v27, v28, v29, v30);
							break 'b11;
						}
					}
					v77 = bic_r(v41, v72);
					v78 = any(&v77);
					if v78 {
						v118 = id78096d48732971f(Cx { fp: cx.fp.wrapping_add(10752), ..cx }, v77, a0, a2, a3, v49, v46, v48);
						(v21, v22, v23, v24, v25, v26, v27, v28, v29, v30) = (v77, v118, v46, v48, v49, v72, v73, v74, v75, v76);
						continue 'l1;
					} else {
						(v33, v34, v35) = (v72, v76, v73);
						break 'b6;
					}
				} else {
					(v33, v34, v35) = (v26, v30, v27);
					break 'b6;
				}
			} else {
				(v33, v34, v35) = (v26, v30, v27);
				break 'b6;
			}
		}
		v36 = bic_r(v3, v33);
		return bsl_r(v36, v34, v35);
	}
}

/// `span_set`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ia08e8d4b64d6d2d5(cx: Cx, k: R<1>, a0: u64, a1: u32, a2: u32, a3: u32, a4: u32) {
	let mut v0: R<1>;
	let mut v13: i64;
	let mut v15: u64;
	let mut v25: i32;
	let mut v20: i64;
	let mut v23: i32;
	'b3: {
		v0 = k;
		v13 = (((a1 & ((!a4.wrapping_sub(1u32))))) as i64);
		v15 = a0.wrapping_add(((a1 as u64)));
		if ((a3 == 0u32)) {
			v25 = (0i64 as i32);
			break 'b3;
		} else {
			v20 = ((a2 as i64)).wrapping_sub(v13);
			v23 = (v20.checked_div(((a4 as i64))).unwrap_or(0) as i32);
			v25 = v23;
			break 'b3;
		}
	}
	(((v15 as u64)) as *mut i32).write_unaligned(v25);
	(((a0.wrapping_add(((a1.wrapping_add(4u32) as u64))) as u64)) as *mut u32).write_unaligned(a3);
	return ;
}

/// `rx_backreference`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ia092dc863be62950(cx: Cx, k: R<1>, a0: R<2>) -> R<1> {
	let mut v0: R<1>;
	let mut v7: R<2>;
	let mut v8: R<2>;
	let mut v10: R<2>;
	let mut v11: R<2>;
	let mut v12: R<1>;
	let mut v14: R<2>;
	let mut v16: R<2>;
	let mut v18: R<2>;
	let mut v20: R<2>;
	let mut v22: R<2>;
	let mut v25: R<2>;
	let mut v27: R<2>;
	let mut v29: R<2>;
	let mut v31: R<2>;
	let mut v33: R<2>;
	let mut v35: R<2>;
	let mut v37: R<2>;
	let mut v39: R<1>;
	let mut v45: R<2>;
	let mut v48: R<1>;
	let mut v50: R<1>;
	let mut v51: R<1>;
	let mut v52: bool;
	let mut v58: R<1>;
	let mut v59: R<1>;
	let mut v60: bool;
	let mut v54: R<1>;
	let mut v67: R<1>;
	v0 = k;
	v7 = fla((cx.fp as u64).wrapping_add(768), 64);
	v8 = fla((cx.fp as u64).wrapping_add(8448), 40);
	cpy(at((cx.fp as u64).wrapping_add(8448), iota(0), 40), l64(a0), &v0, 24);
	v10 = fla((cx.fp as u64).wrapping_add(8472), 40);
	v11 = add64(a0, splat64(8u64 as u64));
	v12 = lda_u32(v11, v0);
	{ let i = words1(iota(0)); stj_u32(v0, v12, |j| (((cx.fp as u64).wrapping_add(8472)).wrapping_add(i[j] as u64 * 40)) as *mut u8); }
	v14 = fla((cx.fp as u64).wrapping_add(8476), 40);
	{ let i = words1(iota(0)); stj_u32(v0, splat(0u32 as u32), |j| (((cx.fp as u64).wrapping_add(8476)).wrapping_add(i[j] as u64 * 40)) as *mut u8); }
	v16 = fla((cx.fp as u64).wrapping_add(8480), 40);
	{ let i = words1(iota(0)); stj_u32(v0, splat(0u32 as u32), |j| (((cx.fp as u64).wrapping_add(8480)).wrapping_add(i[j] as u64 * 40)) as *mut u8); }
	v18 = fla((cx.fp as u64).wrapping_add(8484), 40);
	{ let i = words1(iota(0)); stj_u32(v0, splat(0u32 as u32), |j| (((cx.fp as u64).wrapping_add(8484)).wrapping_add(i[j] as u64 * 40)) as *mut u8); }
	v20 = fla((cx.fp as u64).wrapping_add(9728), 40);
	cpyb((cx.fp as u64).wrapping_add(9728), (cx.fp as u64).wrapping_add(8448), &v0, 40);
	v22 = fla((cx.fp as u64).wrapping_add(2816), 40);
	cpyb((cx.fp as u64).wrapping_add(2816), (cx.fp as u64).wrapping_add(9728), &v0, 40);
	cpy(at((cx.fp as u64).wrapping_add(768), iota(0), 64), at((cx.fp as u64).wrapping_add(2816), iota(0), 40), &v0, 40);
	v25 = fla((cx.fp as u64).wrapping_add(808), 64);
	{ let i = words1(iota(0)); stj_u32(v0, splat(0u32 as u32), |j| (((cx.fp as u64).wrapping_add(808)).wrapping_add(i[j] as u64 * 64)) as *mut u8); }
	v27 = fla((cx.fp as u64).wrapping_add(812), 64);
	{ let i = words1(iota(0)); stj_u32(v0, splat(0u32 as u32), |j| (((cx.fp as u64).wrapping_add(812)).wrapping_add(i[j] as u64 * 64)) as *mut u8); }
	v29 = fla((cx.fp as u64).wrapping_add(816), 64);
	{ let i = words1(iota(0)); stj_u32(v0, splat(0u32 as u32), |j| (((cx.fp as u64).wrapping_add(816)).wrapping_add(i[j] as u64 * 64)) as *mut u8); }
	v31 = fla((cx.fp as u64).wrapping_add(820), 64);
	{ let i = words1(iota(0)); stj_u32(v0, splat(4294967295u32 as u32), |j| (((cx.fp as u64).wrapping_add(820)).wrapping_add(i[j] as u64 * 64)) as *mut u8); }
	v33 = fla((cx.fp as u64).wrapping_add(828), 64);
	{ let i = words1(iota(0)); stj_u32(v0, splat(1u32 as u32), |j| (((cx.fp as u64).wrapping_add(828)).wrapping_add(i[j] as u64 * 64)) as *mut u8); }
	v35 = fla((cx.fp as u64).wrapping_add(824), 64);
	{ let i = words1(iota(0)); stj_u32(v0, splat(0u32 as u32), |j| (((cx.fp as u64).wrapping_add(824)).wrapping_add(i[j] as u64 * 64)) as *mut u8); }
	v37 = fla((cx.fp as u64).wrapping_add(4096), 40);
	cpy(at((cx.fp as u64).wrapping_add(8448), iota(0), 40), l64(a0), &v0, 24);
	v39 = lda_u32(v11, v0);
	{ let i = words1(iota(0)); stj_u32(v0, v39, |j| (((cx.fp as u64).wrapping_add(8472)).wrapping_add(i[j] as u64 * 40)) as *mut u8); }
	{ let i = words1(iota(0)); stj_u32(v0, splat(0u32 as u32), |j| (((cx.fp as u64).wrapping_add(8476)).wrapping_add(i[j] as u64 * 40)) as *mut u8); }
	{ let i = words1(iota(0)); stj_u32(v0, splat(0u32 as u32), |j| (((cx.fp as u64).wrapping_add(8480)).wrapping_add(i[j] as u64 * 40)) as *mut u8); }
	{ let i = words1(iota(0)); stj_u32(v0, splat(0u32 as u32), |j| (((cx.fp as u64).wrapping_add(8484)).wrapping_add(i[j] as u64 * 40)) as *mut u8); }
	cpyb((cx.fp as u64).wrapping_add(9728), (cx.fp as u64).wrapping_add(8448), &v0, 40);
	v45 = fla((cx.fp as u64).wrapping_add(5376), 40);
	cpyb((cx.fp as u64).wrapping_add(5376), (cx.fp as u64).wrapping_add(9728), &v0, 40);
	cpyb((cx.fp as u64).wrapping_add(4096), (cx.fp as u64).wrapping_add(5376), &v0, 40);
	v48 = ib05233b776792c57(Cx { fp: cx.fp.wrapping_add(7680), ..cx }, v0, v37);
	(v50, v51) = (v0, v48);
	'l1: loop {
		'b6: {
			v52 = any(&v50);
			if v52 {
				v58 = R(core::array::from_fn(|r| vcgeq_s32(vreinterpretq_s32_u32(v51.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r]))));
				v59 = and_r(v50, v58);
				v60 = any(&v59);
				if v60 {
					iacdc4f0c5c76175d(Cx { fp: cx.fp.wrapping_add(7680), ..cx }, v59, v7, v51, a0);
					if v60 {
						v67 = ib05233b776792c57(Cx { fp: cx.fp.wrapping_add(7680), ..cx }, v59, v37);
						(v50, v51) = (v59, v67);
						continue 'l1;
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
		v54 = ld_u32(((cx.fp as u64).wrapping_add(824)) as *const u8, iota(0), 64);
		return cne_r(v54, splat(0u32 as u32));
	}
}

/// `packed_perm`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ia0a74b207867a644(cx: Cx, k: R<1>, a0: R<2>, a1: R<1>) -> R<2> {
	let mut v5: R<1>;
	let mut v8: R<1>;
	let mut v13: u64;
	let mut v14: u64;
	let mut v16: R<1>;
	let mut v17: R<1>;
	let mut v18: bool;
	let mut v22: i64;
	let mut v24: R<1>;
	let mut v30: R<2>;
	let mut v32: R<1>;
	let mut v38: R<1>;
	let mut v39: u32;
	let mut v40: R<2>;
	let mut v41: R<1>;
	let mut v34: R<2>;
	let mut v36: R<2>;
	let mut v42: bool;
	let mut v50: R<1>;
	let mut v51: R<1>;
	let mut v52: bool;
	let mut v44: R<1>;
	let mut v45: R<2>;
	let mut v57: R<2>;
	let mut v59: R<1>;
	let mut v61: R<1>;
	let mut v62: R<1>;
	let mut v63: R<2>;
	let mut v64: R<1>;
	let mut v65: R<1>;
	let mut v66: bool;
	let mut v46: R<1>;
	let mut v47: R<2>;
	let mut v69: u32;
	'b4: {
		v5 = k;
		v8 = R([vdupq_n_u32(0); 1]);
		v13 = 0u64;
		v14 = (l64(a0)[first(&v5) & 15] as u64);
		v16 = eq64(a0, splat64(v14 as u64));
		v17 = bic_r(v5, v16);
		v18 = any(&v17);
		if v18 {
			v22 = (((40u32 & ((!7u32)))) as i64);
			v24 = lda_u32(add64(a0, splat64(40u64 as u64)), v5);
			v30 = add64(a0, cat_w((lo::<1, 2>(add64(splat64(v22 as u64), mul64(sx64(v24), splat64((8i64 as i64) as u64))))), R([vdupq_n_u32(0); 1])));
			v32 = lda_u32(add64(a0, splat64(12u64 as u64)), v5);
			(v38, v39, v40, v41) = (v5, 0u32, splat64(v13 as u64), v8);
			'l3: loop {
				'b9: {
					v42 = any(&v38);
					if v42 {
						v50 = clt_r(splat(v39 as u32), v32);
						v51 = and_r(v38, v50);
						v52 = any(&v51);
						if v52 {
							v57 = add64(v30, splat64(((v39.wrapping_mul(200u32) as u64)) as u64));
							v59 = lda_u32(add64(v57, splat64(0u64 as u64)), v51);
							v61 = ceq_r(v59, a1);
							v62 = and_r(v51, v61);
							v63 = bsl_w(v62, v57, v40);
							v64 = orr_r(v41, v62);
							v65 = bic_r(v51, v64);
							v66 = any(&v65);
							if v66 {
								v69 = v39.wrapping_add(1u32);
								(v38, v39, v40, v41) = (v65, v69, v63, v64);
								continue 'l3;
							} else {
								(v44, v45) = (v64, v63);
								break 'b9;
							}
						} else {
							(v44, v45) = (v41, v40);
							break 'b9;
						}
					} else {
						(v44, v45) = (v41, v40);
						break 'b9;
					}
				}
				v46 = bic_r(v5, v44);
				v47 = bsl_w(v46, splat64(0u64 as u64), v45);
				v36 = v47;
				break 'b4;
			}
		} else {
			v34 = i34e9eb92f7dbb2e5(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v5, v14, a1);
			v36 = v34;
			break 'b4;
		}
	}
	return v36;
}

/// `xt_full`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ia0f35db14d15cc8b(cx: Cx, k: R<1>, a0: R<2>, a1: R<2>, a2: R<2>, a3: R<2>, a4: R<1>, a5: R<2>, a6: R<1>, a7: R<1>, a8: R<1>, a9: R<1>, a10: R<1>, a11: R<1>) {
	let mut v0: R<1>;
	let mut v14: R<2>;
	let mut v16: R<2>;
	let mut v18: R<2>;
	let mut v20: R<2>;
	let mut v22: R<2>;
	let mut v26: R<2>;
	let mut v28: R<2>;
	let mut v30: R<2>;
	let mut v32: R<2>;
	let mut v34: R<2>;
	let mut v36: R<2>;
	let mut v38: R<2>;
	v0 = k;
	v14 = fla((cx.fp as u64).wrapping_add(9984), 288);
	cpy(at((cx.fp as u64).wrapping_add(9984), iota(0), 288), l64(a0), &v0, 176);
	v16 = fla((cx.fp as u64).wrapping_add(10160), 288);
	{ let i = words1(iota(0)); stj_u64(v0, a1, |j| (((cx.fp as u64).wrapping_add(10160)).wrapping_add(i[j] as u64 * 288)) as *mut u8); }
	v18 = fla((cx.fp as u64).wrapping_add(10168), 288);
	{ let i = words1(iota(0)); stj_u64(v0, a2, |j| (((cx.fp as u64).wrapping_add(10168)).wrapping_add(i[j] as u64 * 288)) as *mut u8); }
	v20 = fla((cx.fp as u64).wrapping_add(10176), 288);
	{ let i = words1(iota(0)); stj_u64(v0, a3, |j| (((cx.fp as u64).wrapping_add(10176)).wrapping_add(i[j] as u64 * 288)) as *mut u8); }
	v22 = fla((cx.fp as u64).wrapping_add(10184), 288);
	{ let i = words1(iota(0)); stj_u32(v0, a4, |j| (((cx.fp as u64).wrapping_add(10184)).wrapping_add(i[j] as u64 * 288)) as *mut u8); }
	cpy(at((cx.fp as u64).wrapping_add(9984).wrapping_add(208u64), iota(0), 288), l64(a5), &v0, 56);
	v26 = fla((cx.fp as u64).wrapping_add(10248), 288);
	{ let i = words1(iota(0)); stj_u32(v0, a6, |j| (((cx.fp as u64).wrapping_add(10248)).wrapping_add(i[j] as u64 * 288)) as *mut u8); }
	v28 = fla((cx.fp as u64).wrapping_add(10252), 288);
	{ let i = words1(iota(0)); stj_u32(v0, a7, |j| (((cx.fp as u64).wrapping_add(10252)).wrapping_add(i[j] as u64 * 288)) as *mut u8); }
	v30 = fla((cx.fp as u64).wrapping_add(10256), 288);
	{ let i = words1(iota(0)); stj_u32(v0, a8, |j| (((cx.fp as u64).wrapping_add(10256)).wrapping_add(i[j] as u64 * 288)) as *mut u8); }
	v32 = fla((cx.fp as u64).wrapping_add(10260), 288);
	{ let i = words1(iota(0)); stj_u32(v0, a9, |j| (((cx.fp as u64).wrapping_add(10260)).wrapping_add(i[j] as u64 * 288)) as *mut u8); }
	v34 = fla((cx.fp as u64).wrapping_add(10264), 288);
	{ let i = words1(iota(0)); stj_u32(v0, a10, |j| (((cx.fp as u64).wrapping_add(10264)).wrapping_add(i[j] as u64 * 288)) as *mut u8); }
	v36 = fla((cx.fp as u64).wrapping_add(10268), 288);
	{ let i = words1(iota(0)); stj_u32(v0, a11, |j| (((cx.fp as u64).wrapping_add(10268)).wrapping_add(i[j] as u64 * 288)) as *mut u8); }
	v38 = fla((cx.fp as u64).wrapping_add(19456), 288);
	cpyb((cx.fp as u64).wrapping_add(19456), (cx.fp as u64).wrapping_add(9984), &v0, 288);
	return ;
}

/// `wave_head_write_items_inner`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ia0f8344dda85828f(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<1>) {
	let mut v7: R<1>;
	let mut v42: u32;
	let mut v43: u32;
	let mut v45: u32;
	let mut v47: u32;
	let mut v48: u64;
	let mut v49: u64;
	let mut v51: u64;
	let mut v55: R<1>;
	let mut v56: R<1>;
	let mut v57: R<1>;
	let mut v58: bool;
	let mut v63: R<2>;
	let mut v65: u64;
	let mut v66: u64;
	let mut v79: u32;
	let mut v85: u64;
	let mut v86: u64;
	let mut v87: u64;
	let mut v92: u32;
	let mut v93: bool;
	let mut v103: u32;
	let mut v104: bool;
	let mut v107: R<1>;
	let mut v118: R<1>;
	let mut v114: u32;
	let mut v116: R<1>;
	let mut v108: R<1>;
	let mut v109: R<1>;
	let mut v110: bool;
	let mut v120: R<1>;
	let mut v125: u64;
	let mut v126: u32;
	let mut v131: R<1>;
	let mut v136: u64;
	let mut v137: R<2>;
	let mut v140: u32;
	let mut v141: u64;
	let mut v142: u64;
	let mut v144: u32;
	let mut v147: u32;
	let mut v149: u32;
	let mut v152: u32;
	v7 = k;
	v42 = 0u32;
	v43 = (((a3 as u64)) as *const u32).read_unaligned();
	v45 = (((a3.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	v47 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v48 = (cx.fp as u64).wrapping_add(7680);
	v49 = (cx.fp as u64).wrapping_add(13312);
	i90027e66aae944ab(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v7, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v51 = (cx.fp as u64).wrapping_add(37376);
	core::ptr::copy((v51 as u64) as *const u8, (v49 as u64) as *mut u8, 176);
	core::ptr::copy((v49 as u64) as *const u8, (v48 as u64) as *mut u8, 176);
	v55 = cne_r(a27, splat(0u32 as u32));
	v56 = and_r(v7, v55);
	v57 = bic_r(v7, v56);
	v58 = any(&v57);
	if v58 {
		'b7: {
			if ((v43 == 0u32)) {
				v63 = fla((cx.fp as u64).wrapping_add(20480), 176);
				cpy(at((cx.fp as u64).wrapping_add(20480), iota(0), 176), [(v48 as u64); 16], &v57, 176);
				v65 = (l64(v63)[first(&v57) & 15] as u64);
				v66 = iaa91ebe6f01ebd58(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v57, v65);
				if ((v66 != 0u64)) {
					(((v66.wrapping_add(0u64) as u64)) as *mut u32).write_unaligned(0u32);
					(((v66.wrapping_add(4u64) as u64)) as *mut u32).write_unaligned(0u32);
					(((v66.wrapping_add(8u64) as u64)) as *mut u32).write_unaligned(0u32);
					break 'b7;
				} else {
					break 'b7;
				}
			} else {
				break 'b7;
			}
		}
		'b12: {
			if v58 {
				if ((0u32 < v45)) {
					v79 = 0u32;
					'l13: loop {
						'b18: {
							v85 = ((v79.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
							v86 = a4.wrapping_add(v85);
							v87 = a5.wrapping_add(v85);
							v92 = (((v86.wrapping_add((((32u32.wrapping_add(v43) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
							v93 = (v92 != 0u32);
							if v93 {
								'b19: {
									v103 = (((v87.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
									v104 = (v103 != 0u32);
									if v104 {
										v118 = splat(if v104 { u32::MAX } else { 0 });
										break 'b19;
									} else {
										v114 = (((v87.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
										v116 = bsl_r(v57, splat(if ((v114 != 0u32)) { u32::MAX } else { 0 }), splat(if v104 { u32::MAX } else { 0 }));
										v118 = v116;
										break 'b19;
									}
								}
								v120 = bsl_r(v57, ceq_r(v118, R([vdupq_n_u32(0); 1])), splat(if v93 { u32::MAX } else { 0 }));
								v107 = v120;
								break 'b18;
							} else {
								v107 = splat(if v93 { u32::MAX } else { 0 });
								break 'b18;
							}
						}
						'b22: {
							v108 = v107;
							v109 = and_r(v57, v108);
							v110 = any(&v109);
							if v110 {
								v125 = v86.wrapping_add((((160u32.wrapping_add(v43) as u64)).wrapping_mul(4u64)));
								v126 = (((v125 as u64)) as *const u32).read_unaligned();
								(((v125 as u64)) as *mut u32).write_unaligned(v126.wrapping_add(1u32));
								break 'b22;
							} else {
								break 'b22;
							}
						}
						'b25: {
							v131 = bic_r(v57, v108);
							if v110 {
								v136 = a1.wrapping_add((((v79.wrapping_mul(v47) as u64)).wrapping_mul(4u64)));
								v137 = fla((cx.fp as u64).wrapping_add(20480), 176);
								cpy(at((cx.fp as u64).wrapping_add(20480), iota(0), 176), [(v48 as u64); 16], &v109, 176);
								v140 = (((v136.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
								v141 = (l64(v137)[first(&v109) & 15] as u64);
								v142 = i11be2fa113c414de(Cx { fp: cx.fp.wrapping_add(28672), ..cx }, v109, v141, v140);
								v144 = (((v142.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
								v147 = v144;
								break 'b25;
							} else {
								v147 = v42;
								break 'b25;
							}
						}
						v149 = (words1(bsl_r(v131, splat(0u32 as u32), splat(v147 as u32)))[first(&v57) & 15] as u32);
						i3162c420fef433e4(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v57, v86, a3, v149);
						if v58 {
							v152 = v79.wrapping_add(1u32);
							if v58 {
								if ((v152 < v45)) {
									v79 = v152;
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
		i7e9a1fe775a52a1f(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v57, a5, a3);
		return ;
	} else {
		return ;
	}
}

/// `merge_xpasses`'s chunk of every lane.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ia12d664e6e028166(cx: Cx) {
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
	i7188857644a1a4c8(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64, v65);
	return;
}

/// `clif_t_ld`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ia13b1022ec0b00ac(cx: Cx, k: R<1>, a0: R<2>, a1: R<1>, a2: R<1>, a3: u32) -> R<2> {
	let mut v2: R<1>;
	let mut v9: u64;
	let mut v11: R<1>;
	let mut v12: R<1>;
	let mut v13: bool;
	let mut v15: R<2>;
	let mut v18: R<2>;
	let mut v21: R<2>;
	let mut v23: R<2>;
	let mut v26: u32;
	let mut v29: u64;
	let mut v35: u64;
	let mut v33: u64;
	let mut v36: R<2>;
	'b5: {
		v2 = k;
		v9 = (l64(a0)[first(&v2) & 15] as u64);
		v11 = eq64(a0, splat64(v9 as u64));
		v12 = bic_r(v2, v11);
		v13 = any(&v12);
		if v13 {
			v15 = cat_w(a1, R([vdupq_n_u32(0); 1]));
			v18 = i60bb183acc81a06d(Cx { fp: cx.fp.wrapping_add(2048), ..cx }, v2, a0, add64(v15, cat_w(a2, R([vdupq_n_u32(0); 1]))), a3);
			if ((a3 >= 8u32)) {
				v23 = v18;
				break 'b5;
			} else {
				'b8: {
					v26 = 8u32.wrapping_mul(a3);
					if ((v26 >= 64u32)) {
						v29 = (!0u64);
						v35 = v29;
						break 'b8;
					} else {
						v33 = 1u64.wrapping_shl(((v26 as u64)) as u32).wrapping_sub(1u64);
						v35 = v33;
						break 'b8;
					}
				}
				v36 = and_r(v18, splat64(v35 as u64));
				v23 = v36;
				break 'b5;
			}
		} else {
			v21 = i8f193332f0a24b37(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v2, v9, a1, a2, a3);
			v23 = v21;
			break 'b5;
		}
	}
	return v23;
}

/// `wave_join_count`'s chunk of every lane.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ia1a13e12523ff98f(cx: Cx) {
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
	ie2a431c03096ee9e(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64, v65);
	return;
}

