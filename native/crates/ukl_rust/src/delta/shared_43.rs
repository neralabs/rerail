//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, improper_ctypes_definitions, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use core::arch::aarch64::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::neon::w8::*;
use super::shared::*;

/// `ch_lower`, called.
#[inline(never)]
pub(super) unsafe extern "C" fn i7f19fb7fb70a73b1(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0_0: uint32x4_t, a0_1: uint32x4_t, a0_2: uint32x4_t, a0_3: uint32x4_t, a1_0: uint32x4_t, a1_1: uint32x4_t, a1_2: uint32x4_t, a1_3: uint32x4_t, a2_0: uint32x4_t, a2_1: uint32x4_t, a3_0: uint32x4_t, a3_1: uint32x4_t, a4_0: uint32x4_t, a4_1: uint32x4_t, a5_0: uint32x4_t, a5_1: uint32x4_t, a5_2: uint32x4_t, a5_3: uint32x4_t, a6_0: uint32x4_t, a6_1: uint32x4_t, a7: bool) -> R<2> {
	let k = R([k_0, k_1]);
	let a0 = R([a0_0, a0_1, a0_2, a0_3]);
	let a1 = R([a1_0, a1_1, a1_2, a1_3]);
	let a2 = R([a2_0, a2_1]);
	let a3 = R([a3_0, a3_1]);
	let a4 = R([a4_0, a4_1]);
	let a5 = R([a5_0, a5_1, a5_2, a5_3]);
	let a6 = R([a6_0, a6_1]);
	let mut v25: R<2>;
	let mut v34: R<2>;
	let mut v36: u32;
	let mut v55: u64;
	let mut v57: R<2>;
	let mut v58: R<2>;
	let mut v59: u64;
	let mut v61: R<2>;
	let mut v62: R<2>;
	let mut v63: R<2>;
	let mut v64: u64;
	let mut v66: R<2>;
	let mut v67: R<2>;
	let mut v68: R<2>;
	let mut v69: bool;
	let mut v71: R<4>;
	let mut v72: R<2>;
	let mut v74: R<2>;
	let mut v75: R<2>;
	let mut v76: R<2>;
	let mut v77: bool;
	let mut v79: R<2>;
	let mut v81: R<2>;
	let mut v83: R<4>;
	let mut v84: R<4>;
	let mut v85: R<4>;
	let mut v86: R<4>;
	let mut v87: R<2>;
	let mut v88: R<2>;
	let mut v89: R<4>;
	let mut v90: R<2>;
	let mut v91: R<2>;
	let mut v93: R<2>;
	let mut v94: R<4>;
	let mut v96: R<2>;
	let mut v97: R<4>;
	let mut v99: R<2>;
	let mut v100: R<4>;
	let mut v103: R<2>;
	let mut v104: u32;
	let mut v105: R<2>;
	let mut v106: R<2>;
	let mut v107: bool;
	let mut v150: R<2>;
	let mut v151: R<2>;
	let mut v152: bool;
	let mut v109: R<2>;
	let mut v110: R<2>;
	let mut v155: R<2>;
	let mut v156: R<4>;
	let mut v157: R<2>;
	let mut v159: R<2>;
	let mut v160: R<2>;
	let mut v161: bool;
	let mut v111: R<4>;
	let mut v112: R<2>;
	let mut v113: R<2>;
	let mut v114: R<2>;
	let mut v115: R<2>;
	let mut v116: R<2>;
	let mut v117: R<2>;
	let mut v118: R<4>;
	let mut v119: R<2>;
	let mut v122: R<2>;
	let mut v125: R<4>;
	let mut v130: R<4>;
	let mut v135: R<4>;
	let mut v136: R<2>;
	let mut v140: R<4>;
	let mut v141: R<4>;
	let mut v142: R<2>;
	let mut v144: R<2>;
	let mut v145: R<2>;
	let mut v146: R<2>;
	let mut v147: bool;
	let mut v165: R<2>;
	let mut v166: R<4>;
	let mut v167: R<2>;
	let mut v168: R<2>;
	let mut v169: R<2>;
	let mut v170: R<2>;
	let mut v171: R<2>;
	let mut v174: R<2>;
	let mut v175: R<2>;
	let mut v176: R<2>;
	let mut v179: R<2>;
	let mut v180: R<2>;
	let mut v187: R<2>;
	let mut v188: u32;
	let mut v189: R<2>;
	let mut v191: R<2>;
	let mut v192: R<2>;
	let mut v193: bool;
	let mut v196: R<2>;
	let mut v181: R<2>;
	let mut v182: bool;
	let mut v258: R<2>;
	let mut v259: R<4>;
	let mut v261: R<2>;
	let mut v264: R<2>;
	let mut v202: R<2>;
	let mut v203: R<2>;
	let mut v204: R<2>;
	let mut v205: R<2>;
	let mut v207: R<2>;
	let mut v208: R<2>;
	let mut v210: R<2>;
	let mut v211: R<2>;
	let mut v212: R<2>;
	let mut v214: R<2>;
	let mut v215: R<2>;
	let mut v217: R<2>;
	let mut v218: R<2>;
	let mut v219: R<2>;
	let mut v221: R<2>;
	let mut v228: R<4>;
	let mut v229: R<2>;
	let mut v235: R<4>;
	let mut v253: R<4>;
	let mut v1521: u64;
	let mut v255: R<2>;
	let mut v256: bool;
	let mut v184: u32;
	let mut v265: R<2>;
	let mut v304: R<2>;
	let mut v305: u32;
	let mut v306: R<2>;
	let mut v307: R<2>;
	let mut v308: R<2>;
	let mut v297: R<2>;
	let mut v298: R<2>;
	let mut v299: R<2>;
	let mut v300: R<2>;
	let mut v309: bool;
	let mut v301: R<2>;
	let mut v302: bool;
	let mut v318: R<2>;
	let mut v319: R<2>;
	let mut v320: bool;
	let mut v311: R<2>;
	let mut v312: R<2>;
	let mut v313: R<2>;
	let mut v431: R<2>;
	let mut v432: u32;
	let mut v433: R<4>;
	let mut v434: R<2>;
	let mut v435: R<2>;
	let mut v436: R<2>;
	let mut v437: R<2>;
	let mut v438: R<2>;
	let mut v439: R<2>;
	let mut v323: R<4>;
	let mut v324: R<2>;
	let mut v326: u32;
	let mut v330: R<4>;
	let mut v333: R<2>;
	let mut v334: R<2>;
	let mut v335: R<2>;
	let mut v336: bool;
	let mut v314: R<2>;
	let mut v315: bool;
	let mut v440: bool;
	let mut v339: R<4>;
	let mut v340: R<2>;
	let mut v342: R<2>;
	let mut v343: R<2>;
	let mut v344: R<2>;
	let mut v345: R<2>;
	let mut v351: R<2>;
	let mut v352: R<2>;
	let mut v353: bool;
	let mut v356: R<2>;
	let mut v357: R<2>;
	let mut v424: R<2>;
	let mut v426: R<2>;
	let mut v449: R<2>;
	let mut v450: R<2>;
	let mut v451: bool;
	let mut v442: R<2>;
	let mut v443: R<2>;
	let mut v444: R<2>;
	let mut v374: R<2>;
	let mut v359: R<2>;
	let mut v360: R<2>;
	let mut v361: R<2>;
	let mut v362: R<2>;
	let mut v363: R<2>;
	let mut v365: R<2>;
	let mut v366: R<2>;
	let mut v367: R<2>;
	let mut v368: R<2>;
	let mut v369: R<2>;
	let mut v370: bool;
	let mut v454: bool;
	let mut v445: R<2>;
	let mut v446: bool;
	let mut v377: R<2>;
	let mut v380: R<2>;
	let mut v381: R<2>;
	let mut v384: R<2>;
	let mut v396: R<4>;
	let mut v397: R<4>;
	let mut v404: R<4>;
	let mut v405: R<4>;
	let mut v412: R<2>;
	let mut v458: R<2>;
	let mut v461: R<2>;
	let mut v1296: R<2>;
	let mut v1297: bool;
	let mut v462: R<2>;
	let mut v463: R<2>;
	let mut v464: R<2>;
	let mut v465: R<2>;
	let mut v466: bool;
	let mut v1347: R<2>;
	let mut v1349: R<2>;
	let mut v1350: R<2>;
	let mut v1353: R<2>;
	let mut v1354: R<2>;
	let mut v414: u32;
	let mut v468: bool;
	let mut v471: R<2>;
	let mut v1355: R<2>;
	let mut v1356: bool;
	let mut v492: R<2>;
	let mut v490: R<2>;
	let mut v475: R<4>;
	let mut v476: R<2>;
	let mut v477: R<4>;
	let mut v1519: u64;
	let mut v478: R<4>;
	let mut v1520: u64;
	let mut v480: R<4>;
	let mut v481: R<4>;
	let mut v482: R<2>;
	let mut v484: R<2>;
	let mut v485: R<2>;
	let mut v486: bool;
	let mut v1379: R<4>;
	let mut v1402: R<2>;
	let mut v1403: u32;
	let mut v1404: R<2>;
	let mut v1405: R<2>;
	let mut v1406: R<2>;
	let mut v493: R<2>;
	let mut v495: R<2>;
	let mut v496: u32;
	let mut v497: R<2>;
	let mut v685: R<4>;
	let mut v1522: u64;
	let mut v687: R<2>;
	let mut v689: R<2>;
	let mut v690: R<2>;
	let mut v691: R<2>;
	let mut v692: R<2>;
	let mut v693: R<2>;
	let mut v694: R<2>;
	let mut v695: R<2>;
	let mut v698: R<2>;
	let mut v699: R<2>;
	let mut v700: R<2>;
	let mut v701: R<2>;
	let mut v1407: bool;
	let mut v498: bool;
	let mut v702: R<2>;
	let mut v703: R<2>;
	let mut v704: bool;
	let mut v1416: R<2>;
	let mut v1417: R<2>;
	let mut v1418: bool;
	let mut v1409: R<2>;
	let mut v1410: R<2>;
	let mut v1411: R<2>;
	let mut v507: R<2>;
	let mut v511: R<2>;
	let mut v512: R<2>;
	let mut v513: bool;
	let mut v500: R<2>;
	let mut v708: R<2>;
	let mut v709: R<2>;
	let mut v710: R<2>;
	let mut v711: R<2>;
	let mut v712: R<2>;
	let mut v713: R<2>;
	let mut v1421: R<4>;
	let mut v1422: R<2>;
	let mut v1423: R<2>;
	let mut v1425: R<2>;
	let mut v1427: R<2>;
	let mut v1428: R<2>;
	let mut v1429: R<2>;
	let mut v1430: bool;
	let mut v1412: R<2>;
	let mut v1413: bool;
	let mut v516: u64;
	let mut v519: R<2>;
	let mut v520: R<2>;
	let mut v521: R<2>;
	let mut v522: bool;
	let mut v501: R<2>;
	let mut v503: R<2>;
	let mut v504: R<2>;
	let mut v505: bool;
	let mut v718: R<2>;
	let mut v721: R<2>;
	let mut v714: R<2>;
	let mut v715: bool;
	let mut v1433: R<4>;
	let mut v1434: R<2>;
	let mut v1436: R<2>;
	let mut v1437: R<2>;
	let mut v1438: R<2>;
	let mut v1439: R<2>;
	let mut v1440: R<2>;
	let mut v1441: R<2>;
	let mut v1447: R<2>;
	let mut v1448: R<2>;
	let mut v1451: R<2>;
	let mut v1452: R<2>;
	let mut v1453: R<2>;
	let mut v1454: R<2>;
	let mut v1514: R<2>;
	let mut v1516: R<2>;
	let mut v525: R<2>;
	let mut v526: R<2>;
	let mut v529: R<2>;
	let mut v541: R<2>;
	let mut v542: u32;
	let mut v543: R<2>;
	let mut v722: R<2>;
	let mut v723: R<2>;
	let mut v725: R<2>;
	let mut v726: R<2>;
	let mut v727: R<2>;
	let mut v728: R<2>;
	let mut v730: R<2>;
	let mut v731: R<2>;
	let mut v734: R<2>;
	let mut v736: R<2>;
	let mut v737: u32;
	let mut v738: R<2>;
	let mut v739: R<2>;
	let mut v740: R<2>;
	let mut v741: R<2>;
	let mut v742: R<2>;
	let mut v1293: u32;
	let mut v1456: R<2>;
	let mut v1457: R<2>;
	let mut v1458: R<2>;
	let mut v1459: R<2>;
	let mut v1460: R<2>;
	let mut v1462: R<2>;
	let mut v1463: R<2>;
	let mut v1464: R<2>;
	let mut v1465: R<2>;
	let mut v1466: R<2>;
	let mut v1467: bool;
	let mut v530: R<2>;
	let mut v531: R<2>;
	let mut v532: R<2>;
	let mut v533: R<2>;
	let mut v534: bool;
	let mut v544: bool;
	let mut v743: bool;
	let mut v1471: R<2>;
	let mut v1487: R<4>;
	let mut v1488: R<4>;
	let mut v1495: R<4>;
	let mut v1496: R<4>;
	let mut v1503: R<2>;
	let mut v536: u32;
	let mut v549: R<2>;
	let mut v552: R<2>;
	let mut v553: R<2>;
	let mut v554: bool;
	let mut v546: R<2>;
	let mut v754: R<2>;
	let mut v755: R<2>;
	let mut v756: bool;
	let mut v745: R<2>;
	let mut v746: R<2>;
	let mut v747: R<2>;
	let mut v748: R<2>;
	let mut v749: R<2>;
	let mut v557: u64;
	let mut v560: R<2>;
	let mut v561: R<2>;
	let mut v562: R<2>;
	let mut v563: bool;
	let mut v547: R<2>;
	let mut v581: R<2>;
	let mut v582: u32;
	let mut v583: R<2>;
	let mut v759: R<4>;
	let mut v760: R<2>;
	let mut v762: R<2>;
	let mut v763: R<2>;
	let mut v764: R<2>;
	let mut v765: R<2>;
	let mut v766: R<2>;
	let mut v767: bool;
	let mut v750: R<2>;
	let mut v751: bool;
	let mut v1505: u32;
	let mut v566: R<2>;
	let mut v568: R<2>;
	let mut v571: R<2>;
	let mut v584: bool;
	let mut v770: R<2>;
	let mut v771: R<2>;
	let mut v772: R<2>;
	let mut v773: bool;
	let mut v776: R<2>;
	let mut v777: R<2>;
	let mut v797: R<2>;
	let mut v798: R<2>;
	let mut v799: bool;
	let mut v572: R<2>;
	let mut v573: R<2>;
	let mut v574: R<2>;
	let mut v575: R<2>;
	let mut v576: bool;
	let mut v588: R<2>;
	let mut v591: R<2>;
	let mut v592: R<2>;
	let mut v593: bool;
	let mut v586: R<2>;
	let mut v779: R<4>;
	let mut v780: R<2>;
	let mut v782: R<2>;
	let mut v785: R<2>;
	let mut v802: R<2>;
	let mut v803: R<2>;
	let mut v806: R<2>;
	let mut v578: u32;
	let mut v596: u64;
	let mut v600: R<2>;
	let mut v601: R<2>;
	let mut v602: R<2>;
	let mut v603: R<2>;
	let mut v604: bool;
	let mut v786: R<2>;
	let mut v787: R<2>;
	let mut v788: R<2>;
	let mut v790: R<2>;
	let mut v791: R<2>;
	let mut v792: R<2>;
	let mut v794: u32;
	let mut v807: R<2>;
	let mut v808: bool;
	let mut v607: u32;
	let mut v610: R<2>;
	let mut v611: R<2>;
	let mut v614: R<2>;
	let mut v817: R<2>;
	let mut v818: u32;
	let mut v819: R<2>;
	let mut v812: R<2>;
	let mut v813: R<2>;
	let mut v814: R<2>;
	let mut v815: R<2>;
	let mut v615: R<2>;
	let mut v616: R<2>;
	let mut v617: bool;
	let mut v820: bool;
	let mut v621: R<2>;
	let mut v622: u32;
	let mut v623: R<2>;
	let mut v841: bool;
	let mut v822: R<2>;
	let mut v883: R<2>;
	let mut v884: R<2>;
	let mut v885: R<2>;
	let mut v888: R<2>;
	let mut v889: R<2>;
	let mut v890: R<2>;
	let mut v891: R<2>;
	let mut v892: R<2>;
	let mut v893: R<2>;
	let mut v894: R<2>;
	let mut v896: R<2>;
	let mut v898: R<2>;
	let mut v899: R<2>;
	let mut v901: R<2>;
	let mut v902: R<2>;
	let mut v903: bool;
	let mut v906: R<2>;
	let mut v907: R<2>;
	let mut v908: R<2>;
	let mut v909: R<2>;
	let mut v910: R<2>;
	let mut v624: bool;
	let mut v845: R<2>;
	let mut v848: R<2>;
	let mut v823: R<2>;
	let mut v825: R<2>;
	let mut v826: R<2>;
	let mut v827: R<2>;
	let mut v828: R<2>;
	let mut v829: R<2>;
	let mut v830: R<2>;
	let mut v832: R<2>;
	let mut v833: R<2>;
	let mut v834: R<2>;
	let mut v835: R<2>;
	let mut v836: R<2>;
	let mut v837: R<2>;
	let mut v838: R<2>;
	let mut v839: R<2>;
	let mut v915: R<2>;
	let mut v918: R<2>;
	let mut v919: R<2>;
	let mut v920: R<2>;
	let mut v921: bool;
	let mut v911: R<2>;
	let mut v912: R<2>;
	let mut v913: bool;
	let mut v633: bool;
	let mut v626: R<2>;
	let mut v849: R<2>;
	let mut v850: R<2>;
	let mut v851: bool;
	let mut v924: R<2>;
	let mut v925: R<2>;
	let mut v926: bool;
	let mut v929: R<2>;
	let mut v959: R<2>;
	let mut v962: R<2>;
	let mut v963: R<2>;
	let mut v964: bool;
	let mut v637: R<2>;
	let mut v640: R<2>;
	let mut v627: R<2>;
	let mut v629: R<2>;
	let mut v630: R<2>;
	let mut v631: R<2>;
	let mut v857: R<4>;
	let mut v858: R<2>;
	let mut v860: R<2>;
	let mut v861: R<2>;
	let mut v862: R<2>;
	let mut v863: bool;
	let mut v943: R<2>;
	let mut v944: R<2>;
	let mut v945: R<2>;
	let mut v946: bool;
	let mut v949: R<2>;
	let mut v932: R<2>;
	let mut v933: R<2>;
	let mut v934: R<2>;
	let mut v935: R<2>;
	let mut v938: R<2>;
	let mut v939: R<2>;
	let mut v941: R<2>;
	let mut v968: R<2>;
	let mut v969: R<2>;
	let mut v970: bool;
	let mut v973: R<2>;
	let mut v974: R<2>;
	let mut v641: R<2>;
	let mut v642: R<2>;
	let mut v643: bool;
	let mut v866: R<2>;
	let mut v869: R<2>;
	let mut v872: R<2>;
	let mut v952: R<2>;
	let mut v953: R<2>;
	let mut v956: R<2>;
	let mut v950: R<2>;
	let mut v982: R<2>;
	let mut v983: R<2>;
	let mut v985: R<2>;
	let mut v986: R<2>;
	let mut v988: R<2>;
	let mut v989: R<2>;
	let mut v993: R<2>;
	let mut v996: R<2>;
	let mut v975: R<2>;
	let mut v977: R<2>;
	let mut v978: R<2>;
	let mut v979: bool;
	let mut v648: R<2>;
	let mut v649: R<2>;
	let mut v650: R<2>;
	let mut v655: R<2>;
	let mut v656: R<2>;
	let mut v657: R<2>;
	let mut v658: bool;
	let mut v873: R<2>;
	let mut v874: R<2>;
	let mut v875: R<2>;
	let mut v876: R<2>;
	let mut v877: bool;
	let mut v957: R<2>;
	let mut v998: R<2>;
	let mut v999: R<2>;
	let mut v1000: bool;
	let mut v1084: R<2>;
	let mut v1085: R<2>;
	let mut v1088: R<2>;
	let mut v661: R<2>;
	let mut v662: R<2>;
	let mut v665: R<2>;
	let mut v879: u32;
	let mut v1002: R<4>;
	let mut v1003: R<2>;
	let mut v1005: R<2>;
	let mut v1006: R<2>;
	let mut v1007: bool;
	let mut v1010: R<2>;
	let mut v1089: R<2>;
	let mut v1099: R<4>;
	let mut v1112: R<4>;
	let mut v1113: R<4>;
	let mut v1120: R<4>;
	let mut v1121: R<4>;
	let mut v1131: R<2>;
	let mut v1132: u32;
	let mut v1133: R<2>;
	let mut v666: R<2>;
	let mut v667: R<2>;
	let mut v668: bool;
	let mut v1017: R<4>;
	let mut v1018: R<2>;
	let mut v1020: R<2>;
	let mut v1021: R<2>;
	let mut v1022: bool;
	let mut v1012: R<2>;
	let mut v1013: R<2>;
	let mut v1014: R<2>;
	let mut v1015: bool;
	let mut v1134: bool;
	let mut v670: R<2>;
	let mut v672: R<2>;
	let mut v675: R<2>;
	let mut v1030: R<2>;
	let mut v1032: R<2>;
	let mut v1033: R<2>;
	let mut v1034: R<2>;
	let mut v1035: R<2>;
	let mut v1036: bool;
	let mut v1063: R<2>;
	let mut v1066: R<2>;
	let mut v1174: R<2>;
	let mut v1175: R<2>;
	let mut v1176: bool;
	let mut v1136: R<2>;
	let mut v676: R<2>;
	let mut v677: R<2>;
	let mut v678: R<2>;
	let mut v679: R<2>;
	let mut v680: bool;
	let mut v1040: R<2>;
	let mut v1042: R<2>;
	let mut v1043: R<2>;
	let mut v1045: R<2>;
	let mut v1046: R<2>;
	let mut v1048: R<2>;
	let mut v1049: R<2>;
	let mut v1054: R<2>;
	let mut v1057: R<2>;
	let mut v1071: R<2>;
	let mut v1072: R<2>;
	let mut v1073: R<2>;
	let mut v1074: R<2>;
	let mut v1075: R<2>;
	let mut v1076: R<2>;
	let mut v1077: R<2>;
	let mut v1179: R<4>;
	let mut v1180: R<2>;
	let mut v1181: R<2>;
	let mut v1183: R<2>;
	let mut v1187: R<4>;
	let mut v1190: R<2>;
	let mut v1191: R<2>;
	let mut v1192: bool;
	let mut v1138: R<2>;
	let mut v1143: R<4>;
	let mut v1145: R<2>;
	let mut v1147: R<2>;
	let mut v1149: R<2>;
	let mut v1153: R<2>;
	let mut v1154: R<2>;
	let mut v1167: R<2>;
	let mut v1169: R<2>;
	let mut v1170: R<2>;
	let mut v1171: R<2>;
	let mut v682: u32;
	let mut v1058: R<2>;
	let mut v1059: R<2>;
	let mut v1060: R<2>;
	let mut v1195: R<4>;
	let mut v1196: R<2>;
	let mut v1197: R<2>;
	let mut v1200: R<2>;
	let mut v1201: R<2>;
	let mut v1202: R<2>;
	let mut v1203: R<2>;
	let mut v1208: R<4>;
	let mut v1209: R<2>;
	let mut v1210: R<2>;
	let mut v1211: bool;
	let mut v1214: R<2>;
	let mut v1215: R<2>;
	let mut v1254: R<2>;
	let mut v1255: R<2>;
	let mut v1256: R<2>;
	let mut v1257: R<2>;
	let mut v1258: R<2>;
	let mut v1259: R<2>;
	let mut v1260: bool;
	let mut v1216: R<2>;
	let mut v1218: R<2>;
	let mut v1221: R<2>;
	let mut v1222: R<2>;
	let mut v1225: R<2>;
	let mut v1237: R<4>;
	let mut v1238: R<4>;
	let mut v1245: R<4>;
	let mut v1246: R<4>;
	let mut v1251: R<2>;
	let mut v1252: bool;
	let mut v1264: R<2>;
	let mut v1267: R<2>;
	let mut v1268: R<2>;
	let mut v1269: R<2>;
	let mut v1270: bool;
	let mut v1290: u32;
	let mut v1273: R<2>;
	let mut v1276: R<2>;
	let mut v1277: bool;
	let mut v1280: R<2>;
	let mut v1281: R<2>;
	let mut v1284: R<2>;
	let mut v1287: R<2>;
	'b5: {
		v25 = k;
		v34 = R([vdupq_n_u32(0); 2]);
		v36 = 0u32;
		v55 = (l64(a0)[first(&v25) & 7] as u64);
		v57 = eq64(a0, splat64(v55 as u64));
		v58 = bic_r(v25, v57);
		v59 = (l64(a1)[first(&v25) & 7] as u64);
		v61 = eq64(a1, splat64(v59 as u64));
		v62 = bic_r(v25, v61);
		v63 = orr_r(v58, v62);
		v64 = (l64(a5)[first(&v25) & 7] as u64);
		v66 = eq64(a5, splat64(v64 as u64));
		v67 = bic_r(v25, v66);
		v68 = orr_r(v63, v67);
		v69 = any(&v68);
		if v69 {
			v71 = fla((fp as u64).wrapping_add(8704), 56);
			v72 = ia31690a255a33190(cx, fp.wrapping_add(23040), v25[0], v25[1], a0[0], a0[1], a0[2], a0[3], a1[0], a1[1], a1[2], a1[3], a2[0], a2[1], a3[0], a3[1], v71[0], v71[1], v71[2], v71[3]);
			v74 = ceq_r(v72, R([vdupq_n_u32(0); 2]));
			v75 = and_r(v25, v74);
			v76 = bic_r(v25, v75);
			v77 = any(&v76);
			if v77 {
				v83 = ld_u64(((fp as u64).wrapping_add(8704)) as *const u8, iota(0), 56);
				v84 = fla((fp as u64).wrapping_add(8712), 56);
				v85 = ld_u64(((fp as u64).wrapping_add(8712)) as *const u8, iota(0), 56);
				v86 = fla((fp as u64).wrapping_add(8752), 56);
				v87 = ld_u32(((fp as u64).wrapping_add(8752)) as *const u8, iota(0), 56);
				v88 = if9df7f9c1e38531b(cx, fp.wrapping_add(23040), v76[0], v76[1], a0[0], a0[1], a0[2], a0[3], a1[0], a1[1], a1[2], a1[3], v83[0], v83[1], v83[2], v83[3], v85[0], v85[1], v85[2], v85[3]);
				v89 = i391081f260f00d8e(cx, fp.wrapping_add(23040), v76[0], v76[1], a1[0], a1[1], a1[2], a1[3], v71[0], v71[1], v71[2], v71[3]);
				v90 = ief4b5129d0c609b3(cx, fp.wrapping_add(23040), v76[0], v76[1], a0[0], a0[1], a0[2], a0[3], a1[0], a1[1], a1[2], a1[3], v71[0], v71[1], v71[2], v71[3]);
				v91 = i2d3e0fc48248c99e(cx, fp.wrapping_add(23040), v76[0], v76[1], a1[0], a1[1], a1[2], a1[3], v71[0], v71[1], v71[2], v71[3]);
				v93 = lda_u32(add64(a1, splat64(424u64 as u64)), v76);
				v94 = cat_w(v93, R([vdupq_n_u32(0); 2]));
				v96 = lda_u32(add64(a1, splat64(420u64 as u64)), v76);
				v97 = cat_w(v96, R([vdupq_n_u32(0); 2]));
				v99 = lda_u32(add64(a1, splat64(428u64 as u64)), v76);
				v100 = cat_w(v99, R([vdupq_n_u32(0); 2]));
				(v103, v104, v105, v106) = (v76, 0u32, splat(0u32 as u32), splat(4294967295u32 as u32));
				'l6: loop {
					'b11: {
						v107 = any(&v103);
						if v107 {
							v150 = clt_r(splat(v104 as u32), v87);
							v151 = and_r(v103, v150);
							v152 = any(&v151);
							if v152 {
								'b16: {
									v155 = { let c0: R<2> = splat(v104 as u32); if96168648d74a46c(cx, fp.wrapping_add(23040), v151[0], v151[1], a0[0], a0[1], a0[2], a0[3], a1[0], a1[1], a1[2], a1[3], v71[0], v71[1], v71[2], v71[3], c0[0], c0[1]) };
									v156 = ibb88a3ece673216d(cx, fp.wrapping_add(23040), v151[0], v151[1], a0[0], a0[1], a0[2], a0[3], a1[0], a1[1], a1[2], a1[3], v71[0], v71[1], v71[2], v71[3], v155[0], v155[1]);
									v157 = id2785084b1d40e74(cx, fp.wrapping_add(23040), v151[0], v151[1], a1[0], a1[1], a1[2], a1[3], v156[0], v156[1], v156[2], v156[3]);
									v159 = ceq_r(v157, R([vdupq_n_u32(0); 2]));
									v160 = and_r(v151, v159);
									v161 = any(&v160);
									if v161 {
										v165 = bsl_r(v160, add_r(v105, splat(1u32 as u32)), v105);
										v166 = fla((fp as u64).wrapping_add(8748), 56);
										v167 = ld_u32(((fp as u64).wrapping_add(8748)) as *const u8, iota(0), 56);
										v168 = cgt_r(v167, splat(0u32 as u32));
										v169 = v168;
										v170 = and_r(v160, v169);
										v171 = ld_u32(((fp as u64).wrapping_add(8748)) as *const u8, iota(0), 56);
										v174 = and_r(v168, ceq_r(v165, v171));
										v175 = and_r(v160, v174);
										v176 = bsl_r(v175, splat(v104 as u32), v106);
										(v179, v180) = (v165, v176);
										break 'b16;
									} else {
										(v179, v180) = (v105, v106);
										break 'b16;
									}
								}
								v181 = bic_r(v151, v75);
								v182 = any(&v181);
								if v182 {
									v184 = v104.wrapping_add(1u32);
									(v103, v104, v105, v106) = (v181, v184, v179, v180);
									continue 'l6;
								} else {
									(v109, v110) = (v179, v180);
									break 'b11;
								}
							} else {
								(v109, v110) = (v105, v106);
								break 'b11;
							}
						} else {
							(v109, v110) = (v105, v106);
							break 'b11;
						}
					}
					'b19: {
						v111 = fla((fp as u64).wrapping_add(8732), 56);
						v112 = ld_u32(((fp as u64).wrapping_add(8732)) as *const u8, iota(0), 56);
						v113 = ceq_r(v112, splat(0u32 as u32));
						v114 = ceq_r(v88, R([vdupq_n_u32(0); 2]));
						v115 = and_r(v113, v114);
						v116 = v115;
						v117 = and_r(v76, v116);
						v118 = fla((fp as u64).wrapping_add(8748), 56);
						v119 = ld_u32(((fp as u64).wrapping_add(8748)) as *const u8, iota(0), 56);
						v122 = and_r(v115, ceq_r(v119, add_r(v109, splat(1u32 as u32))));
						v125 = add64(a1, cat_w(add_r(a4, splat(0u32 as u32)), R([vdupq_n_u32(0); 2])));
						sta_u32_o(v125, v76, (lo::<2, 4>(v83)));
						v130 = add64(a1, cat_w(add_r(a4, splat(4u32 as u32)), R([vdupq_n_u32(0); 2])));
						sta_u32_o(v130, v76, (lo::<2, 4>(v85)));
						v135 = add64(a1, cat_w(add_r(a4, splat(8u32 as u32)), R([vdupq_n_u32(0); 2])));
						v136 = lo::<2, 4>(v89);
						sta_u32_o(v135, v76, v136);
						v140 = add64(a1, cat_w(add_r(a4, splat(12u32 as u32)), R([vdupq_n_u32(0); 2])));
						v141 = add64(a0, splat64(204u64 as u64));
						v142 = lda_u32(v141, v76);
						v144 = ceq_r(v142, splat(4294967295u32 as u32));
						v145 = and_r(v76, v144);
						v146 = bic_r(v76, v145);
						v147 = any(&v146);
						if v147 {
							'b22: {
								v187 = lda_u32(v141, v146);
								v188 = (words2(v187)[first(&v146) & 7] as u32);
								v189 = i2451bde5b56a4ba3(cx, fp.wrapping_add(31232), v146[0], v146[1], a0[0], a0[1], a0[2], a0[3], v188, 0u32, v83[0], v83[1], v83[2], v83[3]);
								v191 = ceq_r(v189, splat(4294967295u32 as u32));
								v192 = bic_r(v146, v191);
								v193 = any(&v192);
								if v193 {
									v258 = lda_u32(v141, v192);
									v259 = { let c0: R<2> = splat(1u32 as u32); i6fda181baa576b4a(cx, fp.wrapping_add(31232), v192[0], v192[1], a0[0], a0[1], a0[2], a0[3], v258[0], v258[1], v189[0], v189[1], c0[0], c0[1]) };
									v261 = bsl_r(v192, (lo::<2, 4>(v259)), splat(4294967295u32 as u32));
									v264 = v261;
									break 'b22;
								} else {
									v264 = splat(4294967295u32 as u32);
									break 'b22;
								}
							}
							v265 = bsl_r(v146, v264, splat(4294967295u32 as u32));
							v196 = v265;
							break 'b19;
						} else {
							v196 = splat(4294967295u32 as u32);
							break 'b19;
						}
					}
					'b26: {
						sta_u32_o(v140, v76, v196);
						sta_u32_o(add64(a1, cat_w(add_r(a4, splat(16u32 as u32)), R([vdupq_n_u32(0); 2]))), v76, v110);
						v202 = v88;
						v203 = bic_r(v76, v202);
						v204 = v122;
						v205 = bic_r(v203, v204);
						v207 = bsl_r(v203, bsl_r(v205, splat(1u32 as u32), splat(2u32 as u32)), splat(0u32 as u32));
						v208 = ld_u32(((fp as u64).wrapping_add(8732)) as *const u8, iota(0), 56);
						v210 = ceq_r(v208, splat(1u32 as u32));
						v211 = and_r(v76, v210);
						v212 = bic_r(v211, v202);
						v214 = bsl_r(v211, bsl_r(v212, splat(3u32 as u32), splat(5u32 as u32)), v207);
						v215 = ld_u32(((fp as u64).wrapping_add(8732)) as *const u8, iota(0), 56);
						v217 = ceq_r(v215, splat(2u32 as u32));
						v218 = and_r(v76, v217);
						v219 = bic_r(v218, v202);
						v221 = bsl_r(v218, bsl_r(v219, splat(4u32 as u32), splat(6u32 as u32)), v214);
						sta_u32_o(add64(a1, cat_w(add_r(a4, splat(20u32 as u32)), R([vdupq_n_u32(0); 2]))), v76, v221);
						v228 = add64(a1, cat_w(add_r(a4, splat(24u32 as u32)), R([vdupq_n_u32(0); 2])));
						v229 = bic_r(v76, v204);
						sta_u32_o(v228, v76, add_r(v87, bsl_r(v229, splat(0u32 as u32), splat(1u32 as u32))));
						v235 = add64(a1, cat_w(add_r(a4, splat(28u32 as u32)), R([vdupq_n_u32(0); 2])));
						sta_u32(v235, v76, splat(0u32 as u32));
						sta_u32_o(add64(a1, cat_w(add_r(a4, splat(32u32 as u32)), R([vdupq_n_u32(0); 2]))), v76, v90);
						sta_u32_o(add64(a1, cat_w(add_r(a4, splat(36u32 as u32)), R([vdupq_n_u32(0); 2]))), v76, a2);
						sta_u32_o(add64(a1, cat_w(add_r(a4, splat(40u32 as u32)), R([vdupq_n_u32(0); 2]))), v76, a3);
						sta_u32_o(add64(a1, cat_w(add_r(a4, splat(44u32 as u32)), R([vdupq_n_u32(0); 2]))), v76, splat(0u32 as u32));
						v253 = fla((fp as u64).wrapping_add(14336), 4);
						v1521 = (fp as u64).wrapping_add(14336);
						{ let v = splat(0u32 as u32); { let o: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(14336)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let w: R<2> = bsl_r(v76, v, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(14336)).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } }
						v255 = and_r(v76, v204);
						v256 = any(&v255);
						if v256 {
							sta_u32_o(add64(a1, cat_w(add_r(a4, splat(48u32 as u32)), R([vdupq_n_u32(0); 2]))), v255, splat(7u32 as u32));
							sta_u32_o(add64(a1, cat_w(add_r(a4, splat(52u32 as u32)), R([vdupq_n_u32(0); 2]))), v255, v136);
							sta_u32_o(add64(a1, cat_w(add_r(a4, splat(56u32 as u32)), R([vdupq_n_u32(0); 2]))), v255, v90);
							sta_u32_o(add64(a1, cat_w(add_r(a4, splat(60u32 as u32)), R([vdupq_n_u32(0); 2]))), v255, splat(511u32 as u32));
							sta_u32_o(add64(a1, cat_w(add_r(a4, splat(64u32 as u32)), R([vdupq_n_u32(0); 2]))), v255, splat(4294967295u32 as u32));
							sta_u32_o(add64(a1, cat_w(add_r(a4, splat(68u32 as u32)), R([vdupq_n_u32(0); 2]))), v255, splat(4294967295u32 as u32));
							sta_u32_o(add64(a1, cat_w(add_r(a4, splat(72u32 as u32)), R([vdupq_n_u32(0); 2]))), v255, splat(0u32 as u32));
							(v304, v305, v306, v307, v308) = (v255, 0u32, splat(0u32 as u32), v75, splat(0u32 as u32));
							'l25: loop {
								'b33: {
									v309 = any(&v304);
									if v309 {
										v318 = clt_r(splat(v305 as u32), v90);
										v319 = and_r(v304, v318);
										v320 = any(&v319);
										if v320 {
											'b43: {
												v323 = fla((fp as u64).wrapping_add(15616), 8);
												v324 = id0f6fa23a65f7f89(cx, fp.wrapping_add(23040), v319[0], v319[1], a0[0], a0[1], a0[2], a0[3], a1[0], a1[1], a1[2], a1[3], v71[0], v71[1], v71[2], v71[3], v305, v323[0], v323[1], v323[2], v323[3]);
												v326 = 20u32.wrapping_add(4u32.wrapping_mul(v305));
												v330 = add64(a1, cat_w(add_r(a4, splat(4u32.wrapping_mul(v326) as u32)), R([vdupq_n_u32(0); 2])));
												sta_u32(v330, v319, splat(0u32 as u32));
												v333 = ceq_r(v324, splat(1u32 as u32));
												v334 = and_r(v319, v333);
												v335 = bic_r(v319, v333);
												v336 = any(&v334);
												if v336 {
													v339 = ld64n((fp as u64).wrapping_add(15616) as u64);
													v340 = { let c0: R<2> = splat(v326 as u32); ib0f11a9e51c19e3c(cx, fp.wrapping_add(23040), v334[0], v334[1], a1[0], a1[1], a1[2], a1[3], a4[0], a4[1], c0[0], c0[1], v339[0], v339[1], v339[2], v339[3]) };
													v342 = cne_r(v340, splat(4294967295u32 as u32));
													v343 = and_r(v334, v342);
													v344 = bic_r(v334, v342);
													v345 = bsl_r(v343, splat(3u32 as u32), v324);
													v351 = lda_u32(add64(a1, cat_w(add_r(a4, mul_r(splat(4u32 as u32), add_r(v340, splat(1u32 as u32)))), R([vdupq_n_u32(0); 2]))), v343);
													v352 = bsl_r(v343, v351, splat(0u32 as u32));
													v353 = any(&v344);
													if v353 {
														v374 = bsl_r(v344, splat(((65024u32 | v305.wrapping_shl(16u32 as u32))) as u32), v352);
														(v356, v357) = (v345, v374);
														break 'b43;
													} else {
														(v356, v357) = (v345, v352);
														break 'b43;
													}
												} else {
													(v356, v357) = (v324, splat(0u32 as u32));
													break 'b43;
												}
											}
											'b53: {
												v359 = ceq_r(v356, splat(6u32 as u32));
												v360 = and_r(v335, v359);
												v361 = bic_r(v335, v359);
												v362 = bsl_r(v360, splat(6u32 as u32), v306);
												v363 = orr_r(v307, v360);
												v365 = ceq_r(v356, splat(0u32 as u32));
												v366 = and_r(v361, v365);
												v367 = bsl_r(v366, splat(8u32 as u32), v362);
												v368 = orr_r(v363, v366);
												v369 = bic_r(v319, v368);
												v370 = any(&v369);
												if v370 {
													v377 = ceq_r(v356, splat(4u32 as u32));
													v380 = orr_r(v377, ceq_r(v356, splat(5u32 as u32)));
													v381 = and_r(v369, v380);
													v384 = bsl_r(v381, orr_r(v308, splat(1u32.wrapping_shl(v305 as u32) as u32)), v308);
													sta_u32(v330, v369, v356);
													sta_u32(add64(a1, cat_w(add_r(a4, splat(4u32.wrapping_mul(v326.wrapping_add(1u32)) as u32)), R([vdupq_n_u32(0); 2]))), v369, v357);
													v396 = add64(a1, cat_w(add_r(a4, splat(4u32.wrapping_mul(v326.wrapping_add(2u32)) as u32)), R([vdupq_n_u32(0); 2])));
													v397 = ld64n((fp as u64).wrapping_add(15616) as u64);
													sta_u32(v396, v369, (lo::<2, 4>(v397)));
													v404 = add64(a1, cat_w(add_r(a4, splat(4u32.wrapping_mul(v326.wrapping_add(3u32)) as u32)), R([vdupq_n_u32(0); 2])));
													v405 = ld64n((fp as u64).wrapping_add(15616) as u64);
													sta_u32(v404, v369, (lo::<2, 4>(shr64(v405, (32u64 as u32) % 64))));
													v412 = v384;
													break 'b53;
												} else {
													v412 = v308;
													break 'b53;
												}
											}
											if v370 {
												v414 = v305.wrapping_add(1u32);
												(v304, v305, v306, v307, v308) = (v369, v414, v367, v368, v412);
												continue 'l25;
											} else {
												(v311, v312, v313) = (v368, v412, v367);
												break 'b33;
											}
										} else {
											(v311, v312, v313) = (v307, v308, v306);
											break 'b33;
										}
									} else {
										(v311, v312, v313) = (v307, v308, v306);
										break 'b33;
									}
								}
								v314 = bic_r(v255, v311);
								v315 = any(&v314);
								if v315 {
									sta_u32_o(add64(a1, cat_w(add_r(a4, splat(76u32 as u32)), R([vdupq_n_u32(0); 2]))), v314, v312);
									v424 = bsl_r(v314, add_r(splat(12u32 as u32), add_r(splat(8u32 as u32), mul_r(splat(4u32 as u32), v90))), splat(12u32 as u32));
									{ let v = splat(1u32 as u32); { let o: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(14336)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let w: R<2> = bsl_r(v314, v, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(14336)).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } }
									v426 = bsl_r(v314, splat(if false { u32::MAX } else { 0 }), splat(if true { u32::MAX } else { 0 }));
									(v297, v298, v299, v300) = (v311, v424, v313, v426);
									break 'b26;
								} else {
									(v297, v298, v299, v300) = (v311, splat(12u32 as u32), v313, splat(if true { u32::MAX } else { 0 }));
									break 'b26;
								}
							}
						} else {
							(v297, v298, v299, v300) = (v75, splat(12u32 as u32), splat(0u32 as u32), splat(if true { u32::MAX } else { 0 }));
							break 'b26;
						}
					}
					v301 = bic_r(v76, v297);
					v302 = any(&v301);
					if v302 {
						(v431, v432, v433, v434, v435, v436, v437, v438, v439) = (v301, 0u32, splat64(0u64 as u64), v298, v297, v299, splat(v36 as u32), splat(v36 as u32), v300);
						'l34: loop {
							'b46: {
								v440 = any(&v431);
								if v440 {
									v449 = clt_r(splat(v432 as u32), v87);
									v450 = and_r(v431, v449);
									v451 = any(&v450);
									if v451 {
										'b54: {
											v454 = (v432 == 0u32);
											if v454 {
												v458 = bsl_r(v450, cne_r(v110, splat(4294967295u32 as u32)), splat(if v454 { u32::MAX } else { 0 }));
												v461 = v458;
												break 'b54;
											} else {
												v461 = splat(if v454 { u32::MAX } else { 0 });
												break 'b54;
											}
										}
										'b64: {
											v462 = v461;
											v463 = and_r(v450, v462);
											v464 = bic_r(v450, v462);
											v465 = bsl_r(v463, v110, splat(4294967295u32 as u32));
											v466 = any(&v464);
											if v466 {
												'b67: {
													v468 = (v432 > 0u32);
													if v468 {
														v492 = splat(if v468 { u32::MAX } else { 0 });
														break 'b67;
													} else {
														v490 = bsl_r(v464, cne_r(v110, splat(4294967295u32 as u32)), splat(if v468 { u32::MAX } else { 0 }));
														v492 = v490;
														break 'b67;
													}
												}
												v493 = orr_r(v492, v122);
												(v495, v496, v497) = (v464, 0u32, v465);
												'l71: loop {
													'b84: {
														v498 = any(&v495);
														if v498 {
															v507 = clt_r(splat(v496 as u32), v87);
															v511 = and_r(and_r(v507, ceq_r(v497, splat(4294967295u32 as u32))), v493);
															v512 = and_r(v495, v511);
															v513 = any(&v512);
															if v513 {
																'b100: {
																	v516 = (v496 as u64);
																	v519 = eq64(and_r(shr64(v433, (v516 as u32) % 64), splat64(1u64 as u64)), splat64(0u64 as u64));
																	v520 = v519;
																	v521 = and_r(v512, v520);
																	v522 = any(&v521);
																	if v522 {
																		v525 = ifab49f9e7ccd46af(cx, fp.wrapping_add(23040), v521[0], v521[1], a0[0], a0[1], a0[2], a0[3], a1[0], a1[1], a1[2], a1[3], v71[0], v71[1], v71[2], v71[3], a4[0], a4[1], v434[0], v434[1], v496, v88[0], v88[1], v122[0], v122[1], v89[0], v89[1], v89[2], v89[3]);
																		v526 = bsl_r(v521, v525, v519);
																		v529 = v526;
																		break 'b100;
																	} else {
																		v529 = v519;
																		break 'b100;
																	}
																}
																v530 = v529;
																v531 = and_r(v512, v530);
																v532 = bsl_r(v531, splat(v496 as u32), v497);
																v533 = bic_r(v512, v435);
																v534 = any(&v533);
																if v534 {
																	v536 = v496.wrapping_add(1u32);
																	(v495, v496, v497) = (v533, v536, v532);
																	continue 'l71;
																} else {
																	v500 = v532;
																	break 'b84;
																}
															} else {
																v500 = v497;
																break 'b84;
															}
														} else {
															v500 = v497;
															break 'b84;
														}
													}
													v501 = bic_r(v464, v435);
													v503 = ceq_r(v500, splat(4294967295u32 as u32));
													v504 = and_r(v501, v503);
													v505 = any(&v504);
													if v505 {
														(v541, v542, v543) = (v504, 0u32, v500);
														'l101: loop {
															'b114: {
																v544 = any(&v541);
																if v544 {
																	v549 = clt_r(splat(v542 as u32), v87);
																	v552 = and_r(v549, ceq_r(v543, splat(4294967295u32 as u32)));
																	v553 = and_r(v541, v552);
																	v554 = any(&v553);
																	if v554 {
																		'b127: {
																			v557 = (v542 as u64);
																			v560 = eq64(and_r(shr64(v433, (v557 as u32) % 64), splat64(1u64 as u64)), splat64(0u64 as u64));
																			v561 = v560;
																			v562 = and_r(v553, v561);
																			v563 = any(&v562);
																			if v563 {
																				v566 = { let c0: R<2> = splat(v542 as u32); i24e6b43a95e59d8e(cx, fp.wrapping_add(23040), v562[0], v562[1], a0[0], a0[1], a0[2], a0[3], a1[0], a1[1], a1[2], a1[3], v71[0], v71[1], v71[2], v71[3], c0[0], c0[1], v433[0], v433[1], v433[2], v433[3], a4[0], a4[1], v434[0], v434[1]) };
																				v568 = bsl_r(v562, ceq_r(v566, R([vdupq_n_u32(0); 2])), v560);
																				v571 = v568;
																				break 'b127;
																			} else {
																				v571 = v560;
																				break 'b127;
																			}
																		}
																		v572 = v571;
																		v573 = and_r(v553, v572);
																		v574 = bsl_r(v573, splat(v542 as u32), v543);
																		v575 = bic_r(v553, v435);
																		v576 = any(&v575);
																		if v576 {
																			v578 = v542.wrapping_add(1u32);
																			(v541, v542, v543) = (v575, v578, v574);
																			continue 'l101;
																		} else {
																			v546 = v574;
																			break 'b114;
																		}
																	} else {
																		v546 = v543;
																		break 'b114;
																	}
																} else {
																	v546 = v543;
																	break 'b114;
																}
															}
															v547 = bic_r(v504, v435);
															(v581, v582, v583) = (v547, 0u32, v546);
															'l122: loop {
																'b139: {
																	v584 = any(&v581);
																	if v584 {
																		v588 = clt_r(splat(v582 as u32), v87);
																		v591 = and_r(v588, ceq_r(v583, splat(4294967295u32 as u32)));
																		v592 = and_r(v581, v591);
																		v593 = any(&v592);
																		if v593 {
																			v596 = (v582 as u64);
																			v600 = eq64(and_r(shr64(v433, (v596 as u32) % 64), splat64(1u64 as u64)), splat64(0u64 as u64));
																			v601 = and_r(v592, v600);
																			v602 = bsl_r(v601, splat(v582 as u32), v583);
																			v603 = bic_r(v592, v435);
																			v604 = any(&v603);
																			if v604 {
																				v607 = v582.wrapping_add(1u32);
																				(v581, v582, v583) = (v603, v607, v602);
																				continue 'l122;
																			} else {
																				v586 = v602;
																				break 'b139;
																			}
																		} else {
																			v586 = v583;
																			break 'b139;
																		}
																	} else {
																		v586 = v583;
																		break 'b139;
																	}
																}
																'b150: {
																	if a7 {
																		v610 = i79ef28a0df9f6991(cx, fp.wrapping_add(23040), v547[0], v547[1], a0[0], a0[1], a0[2], a0[3], a1[0], a1[1], a1[2], a1[3], v71[0], v71[1], v71[2], v71[3], v586[0], v586[1]);
																		v611 = bsl_r(v547, v610, splat(if a7 { u32::MAX } else { 0 }));
																		v614 = v611;
																		break 'b150;
																	} else {
																		v614 = splat(if a7 { u32::MAX } else { 0 });
																		break 'b150;
																	}
																}
																v615 = v614;
																v616 = and_r(v547, v615);
																v617 = any(&v616);
																if v617 {
																	(v621, v622, v623) = (v616, 0u32, splat(4294967295u32 as u32));
																	'l159: loop {
																		'b175: {
																			v624 = any(&v621);
																			if v624 {
																				'b183: {
																					v633 = (v622 < 64u32);
																					if v633 {
																						v637 = bsl_r(v621, ceq_r(v623, splat(4294967295u32 as u32)), splat(if v633 { u32::MAX } else { 0 }));
																						v640 = v637;
																						break 'b183;
																					} else {
																						v640 = splat(if v633 { u32::MAX } else { 0 });
																						break 'b183;
																					}
																				}
																				v641 = v640;
																				v642 = and_r(v621, v641);
																				v643 = any(&v642);
																				if v643 {
																					'b206: {
																						v648 = lda_u8(add64(a5, cat_w(add_r(a6, splat(v622 as u32)), R([vdupq_n_u32(0); 2]))), v642);
																						v649 = v648;
																						v650 = clt_r(v649, v87);
																						v655 = and_r(v650, eq64(and_r(shrv64(v433, and_r(lo::<2, 4>(cat_w(v648, R([vdupq_n_u32(0); 2]))), splat(63))), splat64(1u64 as u64)), splat64(0u64 as u64)));
																						v656 = v655;
																						v657 = and_r(v642, v656);
																						v658 = any(&v657);
																						if v658 {
																							v661 = i79ef28a0df9f6991(cx, fp.wrapping_add(23040), v657[0], v657[1], a0[0], a0[1], a0[2], a0[3], a1[0], a1[1], a1[2], a1[3], v71[0], v71[1], v71[2], v71[3], v649[0], v649[1]);
																							v662 = bsl_r(v657, v661, v655);
																							v665 = v662;
																							break 'b206;
																						} else {
																							v665 = v655;
																							break 'b206;
																						}
																					}
																					'b219: {
																						v666 = v665;
																						v667 = and_r(v642, v666);
																						v668 = any(&v667);
																						if v668 {
																							v670 = i24e6b43a95e59d8e(cx, fp.wrapping_add(23040), v667[0], v667[1], a0[0], a0[1], a0[2], a0[3], a1[0], a1[1], a1[2], a1[3], v71[0], v71[1], v71[2], v71[3], v649[0], v649[1], v433[0], v433[1], v433[2], v433[3], a4[0], a4[1], v434[0], v434[1]);
																							v672 = bsl_r(v667, ceq_r(v670, R([vdupq_n_u32(0); 2])), v665);
																							v675 = v672;
																							break 'b219;
																						} else {
																							v675 = v665;
																							break 'b219;
																						}
																					}
																					v676 = v675;
																					v677 = and_r(v642, v676);
																					v678 = bsl_r(v677, v649, v623);
																					v679 = bic_r(v642, v435);
																					v680 = any(&v679);
																					if v680 {
																						v682 = v622.wrapping_add(1u32);
																						(v621, v622, v623) = (v679, v682, v678);
																						continue 'l159;
																					} else {
																						v626 = v678;
																						break 'b175;
																					}
																				} else {
																					v626 = v623;
																					break 'b175;
																				}
																			} else {
																				v626 = v623;
																				break 'b175;
																			}
																		}
																		v627 = bic_r(v616, v435);
																		v629 = cne_r(v626, splat(4294967295u32 as u32));
																		v630 = and_r(v627, v629);
																		v631 = bsl_r(v630, v626, v586);
																		v471 = v631;
																		break 'b64;
																	}
																} else {
																	v471 = v586;
																	break 'b64;
																}
															}
														}
													} else {
														v471 = v500;
														break 'b64;
													}
												}
											} else {
												v471 = v465;
												break 'b64;
											}
										}
										'b72: {
											v475 = bsl_w(v450, orr_r(v433, shlv64(splat64(1u64 as u64), and_r(lo::<2, 4>(cat_w(v471, R([vdupq_n_u32(0); 2]))), splat(63)))), v433);
											v476 = if96168648d74a46c(cx, fp.wrapping_add(23040), v450[0], v450[1], a0[0], a0[1], a0[2], a0[3], a1[0], a1[1], a1[2], a1[3], v71[0], v71[1], v71[2], v71[3], v471[0], v471[1]);
											v477 = fla((fp as u64).wrapping_add(15872), 4);
											v1519 = (fp as u64).wrapping_add(15872);
											v478 = fla((fp as u64).wrapping_add(16128), 4);
											v1520 = (fp as u64).wrapping_add(16128);
											ie16b19ba53ce9000(cx, fp.wrapping_add(23040), v450[0], v450[1], a0[0], a0[1], a0[2], a0[3], a1[0], a1[1], a1[2], a1[3], v71[0], v71[1], v71[2], v71[3], v476[0], v476[1], v1519, v1520);
											v480 = ibb88a3ece673216d(cx, fp.wrapping_add(23040), v450[0], v450[1], a0[0], a0[1], a0[2], a0[3], a1[0], a1[1], a1[2], a1[3], v71[0], v71[1], v71[2], v71[3], v476[0], v476[1]);
											v481 = ib2df9d7d56261027(cx, fp.wrapping_add(23040), v450[0], v450[1], a0[0], a0[1], a0[2], a0[3], a1[0], a1[1], a1[2], a1[3], v71[0], v71[1], v71[2], v71[3], v476[0], v476[1]);
											v482 = i6c0465326fbf54b6(cx, fp.wrapping_add(23040), v450[0], v450[1], a0[0], a0[1], a0[2], a0[3], a1[0], a1[1], a1[2], a1[3], v71[0], v71[1], v71[2], v71[3], v476[0], v476[1]);
											v484 = eq64(v480, v100);
											v485 = and_r(v450, v484);
											v486 = any(&v485);
											if v486 {
												v685 = fla((fp as u64).wrapping_add(17152), 4);
												v1522 = (fp as u64).wrapping_add(17152);
												{ let v = v434; { let o: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(17152)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let w: R<2> = bsl_r(v485, v, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(17152)).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } }
												v687 = ib7bb9cc532d0d8ba(cx, fp.wrapping_add(23040), v485[0], v485[1], a0[0], a0[1], a0[2], a0[3], a1[0], a1[1], a1[2], a1[3], a4[0], a4[1], v434[0], v434[1], v83[0], v83[1], v83[2], v83[3], v85[0], v85[1], v85[2], v85[3], v476[0], v476[1], v1521, v1522);
												v689 = cne_r(v687, splat(0u32 as u32));
												v690 = and_r(v485, v689);
												v691 = bsl_r(v690, v687, v436);
												v692 = orr_r(v435, v690);
												v693 = bic_r(v485, v692);
												v694 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(17152)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) };
												v695 = bsl_r(v693, v694, v434);
												(v698, v699, v700, v701) = (v693, v692, v695, v691);
												break 'b72;
											} else {
												(v698, v699, v700, v701) = (v34, v435, v434, v436);
												break 'b72;
											}
										}
										'b87: {
											v702 = bic_r(v450, v698);
											v703 = bic_r(v702, v699);
											v704 = any(&v703);
											if v704 {
												'b96: {
													if v454 {
														v718 = bsl_r(v703, cne_r(v110, splat(4294967295u32 as u32)), splat(if v454 { u32::MAX } else { 0 }));
														v721 = v718;
														break 'b96;
													} else {
														v721 = splat(if v454 { u32::MAX } else { 0 });
														break 'b96;
													}
												}
												v722 = ceq_r(v110, splat(4294967295u32 as u32));
												v723 = eq64(v480, v94);
												v725 = orr_r(v722, v723);
												v726 = bic_r(v703, v725);
												v727 = v721;
												v728 = bic_r(v726, v727);
												v730 = clt_r(v471, v110);
												v731 = bic_r(v728, v730);
												v734 = bsl_r(v726, bsl_r(v728, bsl_r(v731, splat(3u32 as u32), splat(4u32 as u32)), splat(2u32 as u32)), splat(0u32 as u32));
												(v736, v737, v738, v739, v740, v741, v742) = (v703, 0u32, v701, v699, splat(if false { u32::MAX } else { 0 }), splat(if false { u32::MAX } else { 0 }), v438);
												'l102: loop {
													'b117: {
														v743 = any(&v736);
														if v743 {
															v754 = clt_r(splat(v737 as u32), v482);
															v755 = and_r(v736, v754);
															v756 = any(&v755);
															if v756 {
																'b132: {
																	v759 = fla((fp as u64).wrapping_add(18432), 8);
																	v760 = { let c0: R<2> = splat(v737 as u32); i1de3a50fd91a1db3(cx, fp.wrapping_add(23040), v755[0], v755[1], a0[0], a0[1], a0[2], a0[3], a1[0], a1[1], a1[2], a1[3], v71[0], v71[1], v71[2], v71[3], v476[0], v476[1], c0[0], c0[1], v759[0], v759[1], v759[2], v759[3]) };
																	v762 = ceq_r(v760, splat(0u32 as u32));
																	v763 = and_r(v755, v762);
																	v764 = bsl_r(v763, splat(8u32 as u32), v738);
																	v765 = orr_r(v739, v763);
																	v766 = bic_r(v755, v765);
																	v767 = any(&v766);
																	if v767 {
																		'b140: {
																			v770 = ceq_r(v760, splat(1u32 as u32));
																			v771 = v770;
																			v772 = and_r(v766, v771);
																			v773 = any(&v772);
																			if v773 {
																				v779 = ld64n((fp as u64).wrapping_add(18432) as u64);
																				v780 = ib0f11a9e51c19e3c(cx, fp.wrapping_add(23040), v772[0], v772[1], a1[0], a1[1], a1[2], a1[3], a4[0], a4[1], v700[0], v700[1], v779[0], v779[1], v779[2], v779[3]);
																				v782 = bsl_r(v772, ceq_r(v780, splat(4294967295u32 as u32)), v770);
																				v785 = v782;
																				break 'b140;
																			} else {
																				v785 = v770;
																				break 'b140;
																			}
																		}
																		v786 = v785;
																		v787 = and_r(v766, v786);
																		v788 = bsl_r(v787, splat(if true { u32::MAX } else { 0 }), v740);
																		v790 = ceq_r(v760, splat(6u32 as u32));
																		v791 = and_r(v766, v790);
																		v792 = bsl_r(v791, splat(if true { u32::MAX } else { 0 }), v741);
																		(v776, v777) = (v788, v792);
																		break 'b132;
																	} else {
																		(v776, v777) = (v740, v741);
																		break 'b132;
																	}
																}
																if v767 {
																	v794 = v737.wrapping_add(1u32);
																	(v736, v737, v738, v739, v740, v741, v742) = (v766, v794, v764, v765, v776, v777, v760);
																	continue 'l102;
																} else {
																	(v745, v746, v747, v748, v749) = (v765, v764, v776, v777, v760);
																	break 'b117;
																}
															} else {
																(v745, v746, v747, v748, v749) = (v739, v738, v740, v741, v742);
																break 'b117;
															}
														} else {
															(v745, v746, v747, v748, v749) = (v739, v738, v740, v741, v742);
															break 'b117;
														}
													}
													v750 = bic_r(v703, v745);
													v751 = any(&v750);
													if v751 {
														'b143: {
															v797 = v723;
															v798 = bic_r(v750, v797);
															v799 = any(&v798);
															if v799 {
																v802 = i6e568d29ed083069(cx, fp.wrapping_add(23040), v798[0], v798[1], a1[0], a1[1], a1[2], a1[3], v481[0], v481[1], v481[2], v481[3], v482[0], v482[1]);
																v803 = bsl_r(v798, v802, splat(4294967295u32 as u32));
																v806 = v803;
																break 'b143;
															} else {
																v806 = splat(4294967295u32 as u32);
																break 'b143;
															}
														}
														'b152: {
															v807 = and_r(v750, v797);
															v808 = any(&v807);
															if v808 {
																(v817, v818, v819) = (v807, 0u32, splat(4294967295u32 as u32));
																'l151: loop {
																	'b162: {
																		v820 = any(&v817);
																		if v820 {
																			'b168: {
																				v841 = (v818 < 6u32);
																				if v841 {
																					v845 = bsl_r(v817, ceq_r(v819, splat(4294967295u32 as u32)), splat(if v841 { u32::MAX } else { 0 }));
																					v848 = v845;
																					break 'b168;
																				} else {
																					v848 = splat(if v841 { u32::MAX } else { 0 });
																					break 'b168;
																				}
																			}
																			v849 = v848;
																			v850 = and_r(v817, v849);
																			v851 = any(&v850);
																			if v851 {
																				'b194: {
																					v857 = add64(a1, splat64(((320u32.wrapping_add(4u32.wrapping_mul(7u32.wrapping_add(v818))) as u64)) as u64));
																					v858 = lda_u32(v857, v850);
																					v860 = ne64(cat_w(v858, R([vdupq_n_u32(0); 2])), splat64((0i64 as i64) as u64));
																					v861 = v860;
																					v862 = and_r(v850, v861);
																					v863 = any(&v862);
																					if v863 {
																						v866 = lda_u32(v857, v862);
																						v869 = bsl_r(v862, eq64(cat_w(v866, R([vdupq_n_u32(0); 2])), v481), v860);
																						v872 = v869;
																						break 'b194;
																					} else {
																						v872 = v860;
																						break 'b194;
																					}
																				}
																				v873 = v872;
																				v874 = and_r(v850, v873);
																				v875 = bsl_r(v874, splat(v818 as u32), v819);
																				v876 = bic_r(v850, v745);
																				v877 = any(&v876);
																				if v877 {
																					v879 = v818.wrapping_add(1u32);
																					(v817, v818, v819) = (v876, v879, v875);
																					continue 'l151;
																				} else {
																					v822 = v875;
																					break 'b162;
																				}
																			} else {
																				v822 = v819;
																				break 'b162;
																			}
																		} else {
																			v822 = v819;
																			break 'b162;
																		}
																	}
																	v823 = bic_r(v807, v745);
																	v825 = ceq_r(v822, splat(4294967295u32 as u32));
																	v826 = and_r(v823, v825);
																	v827 = bsl_r(v826, splat(7u32 as u32), v746);
																	v828 = orr_r(v745, v826);
																	v829 = bic_r(v823, v698);
																	v830 = bic_r(v829, v828);
																	v832 = orr_r(v747, v748);
																	v833 = and_r(v830, v832);
																	v834 = bsl_r(v833, splat(5u32 as u32), v827);
																	v835 = orr_r(v828, v833);
																	v836 = bic_r(v830, v698);
																	v837 = bic_r(v836, v835);
																	v838 = bsl_r(v837, splat(5u32 as u32), v437);
																	v839 = bsl_r(v837, v822, v749);
																	(v812, v813, v814, v815) = (v834, v835, v838, v839);
																	break 'b152;
																}
															} else {
																(v812, v813, v814, v815) = (v746, v745, v437, v749);
																break 'b152;
															}
														}
														'b165: {
															if v799 {
																v883 = eq64(v480, v97);
																v884 = and_r(v798, v883);
																v885 = bic_r(v798, v883);
																v888 = and_r(ceq_r(v721, R([vdupq_n_u32(0); 2])), v747);
																v889 = and_r(v884, v888);
																v890 = bsl_r(v889, splat(4u32 as u32), v812);
																v891 = orr_r(v813, v889);
																v892 = bic_r(v884, v698);
																v893 = bic_r(v892, v891);
																v894 = bic_r(v893, v727);
																v896 = bsl_r(v893, bsl_r(v894, splat(4u32 as u32), splat(1u32 as u32)), v814);
																v898 = ceq_r(v806, splat(4294967295u32 as u32));
																v899 = bic_r(v893, v898);
																v901 = bsl_r(v893, bsl_r(v899, v806, splat(255u32 as u32)), v815);
																v902 = bsl_r(v893, splat(1u32 as u32), splat(0u32 as u32));
																v903 = any(&v885);
																if v903 {
																	'b180: {
																		v915 = and_r(v748, v114);
																		v918 = orr_r(v747, and_r(v915, ceq_r(v122, R([vdupq_n_u32(0); 2]))));
																		v919 = v918;
																		v920 = bic_r(v885, v919);
																		v921 = any(&v920);
																		if v921 {
																			'b188: {
																				v924 = v114;
																				v925 = and_r(v920, v924);
																				v926 = any(&v925);
																				if v926 {
																					'b195: {
																						v943 = eq64(v481, v89);
																						v944 = v943;
																						v945 = bic_r(v925, v944);
																						v946 = any(&v945);
																						if v946 {
																							v952 = i24366c197c8ec665(cx, fp.wrapping_add(23040), v945[0], v945[1], a0[0], a0[1], a0[2], a0[3], v481[0], v481[1], v481[2], v481[3]);
																							v953 = bsl_r(v945, v952, v943);
																							v956 = v953;
																							break 'b195;
																						} else {
																							v956 = v943;
																							break 'b195;
																						}
																					}
																					v957 = bsl_r(v925, v956, v114);
																					v949 = v957;
																					break 'b188;
																				} else {
																					v949 = v114;
																					break 'b188;
																				}
																			}
																			v950 = bsl_r(v920, v949, v918);
																			v929 = v950;
																			break 'b180;
																		} else {
																			v929 = v918;
																			break 'b180;
																		}
																	}
																	v932 = orr_r(v721, and_r(v929, v439));
																	v933 = bic_r(v885, v932);
																	v934 = v929;
																	v935 = bic_r(v933, v934);
																	v938 = bsl_r(v885, bsl_r(v933, bsl_r(v935, splat(3u32 as u32), splat(2u32 as u32)), splat(1u32 as u32)), v896);
																	v939 = bic_r(v885, v898);
																	v941 = bsl_r(v885, bsl_r(v939, v806, splat(255u32 as u32)), v901);
																	(v906, v907, v908, v909, v910) = (v891, v938, v941, v902, v890);
																	break 'b165;
																} else {
																	(v906, v907, v908, v909, v910) = (v891, v896, v901, v902, v890);
																	break 'b165;
																}
															} else {
																(v906, v907, v908, v909, v910) = (v813, v814, v815, splat(0u32 as u32), v812);
																break 'b165;
															}
														}
														v911 = bic_r(v750, v698);
														v912 = bic_r(v911, v906);
														v913 = any(&v912);
														if v913 {
															'b191: {
																v959 = ceq_r(v907, splat(1u32 as u32));
																v962 = orr_r(v959, ceq_r(v907, splat(2u32 as u32)));
																v963 = and_r(v912, v962);
																v964 = any(&v963);
																if v964 {
																	'b196: {
																		v968 = ceq_r(v806, splat(4294967295u32 as u32));
																		v969 = bic_r(v963, v968);
																		v970 = any(&v969);
																		if v970 {
																			v982 = ceq_r(v806, splat(2u32 as u32));
																			v983 = bic_r(v969, v982);
																			v985 = ceq_r(v806, splat(3u32 as u32));
																			v986 = bic_r(v983, v985);
																			v988 = ceq_r(v806, splat(6u32 as u32));
																			v989 = bic_r(v986, v988);
																			v993 = bsl_r(v969, bsl_r(v983, bsl_r(v986, bsl_r(v989, splat(1u32 as u32), splat(4294967295u32 as u32)), splat(2u32 as u32)), splat(3u32 as u32)), splat(4294967295u32 as u32));
																			v996 = v993;
																			break 'b196;
																		} else {
																			v996 = splat(4294967295u32 as u32);
																			break 'b196;
																		}
																	}
																	'b209: {
																		v998 = cne_r(v996, splat(4294967295u32 as u32));
																		v999 = and_r(v963, v998);
																		v1000 = any(&v999);
																		if v1000 {
																			v1002 = fla((fp as u64).wrapping_add(20224), 8);
																			v1003 = i1de3a50fd91a1db3(cx, fp.wrapping_add(23040), v999[0], v999[1], a0[0], a0[1], a0[2], a0[3], a1[0], a1[1], a1[2], a1[3], v71[0], v71[1], v71[2], v71[3], v476[0], v476[1], v996[0], v996[1], v1002[0], v1002[1], v1002[2], v1002[3]);
																			v1005 = ceq_r(v1003, splat(1u32 as u32));
																			v1006 = and_r(v999, v1005);
																			v1007 = any(&v1006);
																			if v1007 {
																				v1017 = ld64n((fp as u64).wrapping_add(20224) as u64);
																				v1018 = ib0f11a9e51c19e3c(cx, fp.wrapping_add(23040), v1006[0], v1006[1], a1[0], a1[1], a1[2], a1[3], a4[0], a4[1], v700[0], v700[1], v1017[0], v1017[1], v1017[2], v1017[3]);
																				v1020 = cne_r(v1018, splat(4294967295u32 as u32));
																				v1021 = and_r(v1006, v1020);
																				v1022 = any(&v1021);
																				if v1022 {
																					'b228: {
																						v1030 = lda_u32(add64(a1, cat_w(add_r(a4, mul_r(splat(4u32 as u32), add_r(v1018, splat(1u32 as u32)))), R([vdupq_n_u32(0); 2]))), v1021);
																						v1032 = and_r(({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(v1030.0[r], vdupq_n_s32(-(((8u32 as u32) % 32) as i32))); r += 1; } R(_o) }), splat(255u32 as u32));
																						v1033 = clt_r(v1032, splat(6u32 as u32));
																						v1034 = v1033;
																						v1035 = and_r(v1021, v1034);
																						v1036 = any(&v1035);
																						if v1036 {
																							v1040 = and_r(({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(v1030.0[r], vdupq_n_s32(-(((16u32 as u32) % 32) as i32))); r += 1; } R(_o) }), splat(255u32 as u32));
																							v1042 = ceq_r(v1032, splat(2u32 as u32));
																							v1043 = bic_r(v1035, v1042);
																							v1045 = ceq_r(v1032, splat(3u32 as u32));
																							v1046 = bic_r(v1043, v1045);
																							v1048 = ceq_r(v1032, splat(6u32 as u32));
																							v1049 = bic_r(v1046, v1048);
																							v1054 = bsl_r(v1035, ceq_r(v1040, bsl_r(v1043, bsl_r(v1046, bsl_r(v1049, splat(1u32 as u32), splat(4294967295u32 as u32)), splat(2u32 as u32)), splat(3u32 as u32))), v1033);
																							v1057 = v1054;
																							break 'b228;
																						} else {
																							v1057 = v1033;
																							break 'b228;
																						}
																					}
																					v1058 = v1057;
																					v1059 = and_r(v1021, v1058);
																					v1060 = bsl_r(v1059, v1030, splat(4294967295u32 as u32));
																					v1010 = v1060;
																					break 'b209;
																				} else {
																					v1010 = splat(4294967295u32 as u32);
																					break 'b209;
																				}
																			} else {
																				v1010 = splat(4294967295u32 as u32);
																				break 'b209;
																			}
																		} else {
																			v1010 = splat(4294967295u32 as u32);
																			break 'b209;
																		}
																	}
																	'b222: {
																		v1012 = cne_r(v1010, splat(4294967295u32 as u32));
																		v1013 = and_r(v963, v1012);
																		v1014 = bic_r(v963, v1012);
																		v1015 = any(&v1013);
																		if v1015 {
																			v1063 = bsl_r(v1013, and_r(v1010, splat(255u32 as u32)), splat(255u32 as u32));
																			v1066 = v1063;
																			break 'b222;
																		} else {
																			v1066 = splat(255u32 as u32);
																			break 'b222;
																		}
																	}
																	v1071 = orr_r(ceq_r(and_r(v88, ceq_r(v806, splat(6u32 as u32))), R([vdupq_n_u32(0); 2])), v721);
																	v1072 = and_r(v1014, v1071);
																	v1073 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(14336)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) };
																	v1074 = bsl_r(v1072, v1073, splat(4294967295u32 as u32));
																	v1075 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(14336)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) };
																	v1076 = bsl_r(v1072, v1075, v1066);
																	v1077 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(14336)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) };
																	{ let v = add_r(v1077, splat(1u32 as u32)); { let o: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(14336)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let w: R<2> = bsl_r(v1072, v, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(14336)).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } }
																	(v973, v974) = (v1074, v1076);
																	break 'b191;
																} else {
																	(v973, v974) = (splat(4294967295u32 as u32), splat(255u32 as u32));
																	break 'b191;
																}
															}
															'b205: {
																v975 = i4be522ee21fb967e(cx, fp.wrapping_add(23040), v912[0], v912[1], a0[0], a0[1], a0[2], a0[3], a1[0], a1[1], a1[2], a1[3], v71[0], v71[1], v71[2], v71[3], v476[0], v476[1]);
																v977 = ceq_r(v975, splat(4294967295u32 as u32));
																v978 = bic_r(v912, v977);
																v979 = any(&v978);
																if v979 {
																	v1084 = lda_u32(add64(a1, cat_w(add_r(v975, splat(12u32 as u32)), R([vdupq_n_u32(0); 2]))), v978);
																	v1085 = bsl_r(v978, v1084, splat(0u32 as u32));
																	v1088 = v1085;
																	break 'b205;
																} else {
																	v1088 = splat(0u32 as u32);
																	break 'b205;
																}
															}
															v1089 = i43804a4494385c3b(cx, fp.wrapping_add(23040), v912[0], v912[1], a0[0], a0[1], a0[2], a0[3], a1[0], a1[1], a1[2], a1[3], v71[0], v71[1], v71[2], v71[3], v476[0], v476[1]);
															sta_u32(add64(a1, cat_w(add_r(a4, mul_r(splat(4u32 as u32), v700)), R([vdupq_n_u32(0); 2]))), v912, v907);
															v1099 = add64(a1, cat_w(add_r(a4, mul_r(splat(4u32 as u32), add_r(v700, splat(1u32 as u32)))), R([vdupq_n_u32(0); 2])));
															sta_u32(v1099, v912, (lo::<2, 4>(v481)));
															sta_u32(add64(a1, cat_w(add_r(a4, mul_r(splat(4u32 as u32), add_r(v700, splat(2u32 as u32)))), R([vdupq_n_u32(0); 2]))), v912, v482);
															v1112 = add64(a1, cat_w(add_r(a4, mul_r(splat(4u32 as u32), add_r(v700, splat(4u32 as u32)))), R([vdupq_n_u32(0); 2])));
															v1113 = { let lo: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(15872)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let hi: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(15872)).wrapping_add(128) as *const u32).add(4 * r)); r += 1; } R(_o) }; { let mut _o = [Z; 4]; let mut r = 0usize; while r < 4 { _o[r] = if r < 2 { lo.0[r] } else { hi.0[r - 2] }; r += 1; } R(_o) } };
															sta_u32(v1112, v912, (lo::<2, 4>(v1113)));
															v1120 = add64(a1, cat_w(add_r(a4, mul_r(splat(4u32 as u32), add_r(v700, splat(5u32 as u32)))), R([vdupq_n_u32(0); 2])));
															v1121 = { let lo: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(16128)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let hi: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(16128)).wrapping_add(128) as *const u32).add(4 * r)); r += 1; } R(_o) }; { let mut _o = [Z; 4]; let mut r = 0usize; while r < 4 { _o[r] = if r < 2 { lo.0[r] } else { hi.0[r - 2] }; r += 1; } R(_o) } };
															sta_u32(v1120, v912, (lo::<2, 4>(v1121)));
															sta_u32(add64(a1, cat_w(add_r(a4, mul_r(splat(4u32 as u32), add_r(v700, splat(6u32 as u32)))), R([vdupq_n_u32(0); 2]))), v912, v973);
															(v1131, v1132, v1133) = (v912, 0u32, splat(0u32 as u32));
															'l210: loop {
																'b225: {
																	v1134 = any(&v1131);
																	if v1134 {
																		v1174 = clt_r(splat(v1132 as u32), v482);
																		v1175 = and_r(v1131, v1174);
																		v1176 = any(&v1175);
																		if v1176 {
																			'b233: {
																				v1179 = fla((fp as u64).wrapping_add(20992), 8);
																				v1180 = { let c0: R<2> = splat(v1132 as u32); i1de3a50fd91a1db3(cx, fp.wrapping_add(23040), v1175[0], v1175[1], a0[0], a0[1], a0[2], a0[3], a1[0], a1[1], a1[2], a1[3], v71[0], v71[1], v71[2], v71[3], v476[0], v476[1], c0[0], c0[1], v1179[0], v1179[1], v1179[2], v1179[3]) };
																				v1181 = add_r(v700, splat(8u32 as u32));
																				v1183 = add_r(v1181, splat(4u32.wrapping_mul(v1132) as u32));
																				v1187 = add64(a1, cat_w(add_r(a4, mul_r(splat(4u32 as u32), v1183)), R([vdupq_n_u32(0); 2])));
																				sta_u32(v1187, v1175, splat(0u32 as u32));
																				v1190 = ceq_r(v1180, splat(1u32 as u32));
																				v1191 = and_r(v1175, v1190);
																				v1192 = any(&v1191);
																				if v1192 {
																					v1195 = ld64n((fp as u64).wrapping_add(20992) as u64);
																					v1196 = ib0f11a9e51c19e3c(cx, fp.wrapping_add(23040), v1191[0], v1191[1], a1[0], a1[1], a1[2], a1[3], a4[0], a4[1], v1183[0], v1183[1], v1195[0], v1195[1], v1195[2], v1195[3]);
																					v1197 = cne_r(v1196, splat(4294967295u32 as u32));
																					v1200 = and_r(v1197, cge_r(v1196, v700));
																					v1201 = and_r(v1191, v1200);
																					v1202 = bic_r(v1191, v1200);
																					v1203 = bsl_r(v1201, splat(3u32 as u32), v1180);
																					v1208 = add64(a1, cat_w(add_r(a4, mul_r(splat(4u32 as u32), add_r(v1196, splat(1u32 as u32)))), R([vdupq_n_u32(0); 2])));
																					v1209 = lda_u32(v1208, v1201);
																					v1210 = bsl_r(v1201, v1209, splat(0u32 as u32));
																					v1211 = any(&v1202);
																					if v1211 {
																						v1254 = v1197;
																						v1255 = and_r(v1202, v1254);
																						v1256 = bic_r(v1202, v1254);
																						v1257 = bsl_r(v1255, splat(2u32 as u32), v1203);
																						v1258 = lda_u32(v1208, v1255);
																						v1259 = bsl_r(v1255, v1258, v1210);
																						v1260 = any(&v1256);
																						if v1260 {
																							'b240: {
																								v1264 = and_r(v88, cne_r(v806, splat(4294967295u32 as u32)));
																								v1267 = and_r(v1264, splat(if ((v1132 == 0u32)) { u32::MAX } else { 0 }));
																								v1268 = and_r(v1256, v1267);
																								v1269 = bic_r(v1256, v1267);
																								v1270 = any(&v1268);
																								if v1270 {
																									v1273 = bsl_r(v1268, splat(65535u32 as u32), v1259);
																									v1276 = v1273;
																									break 'b240;
																								} else {
																									v1276 = v1259;
																									break 'b240;
																								}
																							}
																							v1277 = any(&v1269);
																							if v1277 {
																								v1280 = ceq_r(v806, splat(4294967295u32 as u32));
																								v1281 = bic_r(v1269, v1280);
																								v1284 = orr_r(v974, ({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(bsl_r(v1281, v806, splat(254u32 as u32)).0[r], vdupq_n_s32((((8u32 as u32) % 32) as i32))); r += 1; } R(_o) }));
																								v1287 = bsl_r(v1269, orr_r(v1284, splat(v1132.wrapping_shl(16u32 as u32) as u32)), v1276);
																								(v1214, v1215) = (v1257, v1287);
																								break 'b233;
																							} else {
																								(v1214, v1215) = (v1257, v1276);
																								break 'b233;
																							}
																						} else {
																							(v1214, v1215) = (v1257, v1259);
																							break 'b233;
																						}
																					} else {
																						(v1214, v1215) = (v1203, v1210);
																						break 'b233;
																					}
																				} else {
																					(v1214, v1215) = (v1180, splat(0u32 as u32));
																					break 'b233;
																				}
																			}
																			v1216 = ceq_r(v1214, splat(2u32 as u32));
																			v1218 = orr_r(v1216, ceq_r(v1214, splat(4u32 as u32)));
																			v1221 = orr_r(v1218, ceq_r(v1214, splat(5u32 as u32)));
																			v1222 = and_r(v1175, v1221);
																			v1225 = bsl_r(v1222, orr_r(v1133, splat(1u32.wrapping_shl(v1132 as u32) as u32)), v1133);
																			sta_u32(v1187, v1175, v1214);
																			sta_u32(add64(a1, cat_w(add_r(a4, mul_r(splat(4u32 as u32), add_r(v1183, splat(1u32 as u32)))), R([vdupq_n_u32(0); 2]))), v1175, v1215);
																			v1237 = add64(a1, cat_w(add_r(a4, mul_r(splat(4u32 as u32), add_r(v1183, splat(2u32 as u32)))), R([vdupq_n_u32(0); 2])));
																			v1238 = ld64n((fp as u64).wrapping_add(20992) as u64);
																			sta_u32(v1237, v1175, (lo::<2, 4>(v1238)));
																			v1245 = add64(a1, cat_w(add_r(a4, mul_r(splat(4u32 as u32), add_r(v1183, splat(3u32 as u32)))), R([vdupq_n_u32(0); 2])));
																			v1246 = ld64n((fp as u64).wrapping_add(20992) as u64);
																			sta_u32(v1245, v1175, (lo::<2, 4>(shr64(v1246, (32u64 as u32) % 64))));
																			v1251 = bic_r(v1175, v906);
																			v1252 = any(&v1251);
																			if v1252 {
																				v1290 = v1132.wrapping_add(1u32);
																				(v1131, v1132, v1133) = (v1251, v1290, v1225);
																				continue 'l210;
																			} else {
																				v1136 = v1225;
																				break 'b225;
																			}
																		} else {
																			v1136 = v1133;
																			break 'b225;
																		}
																	} else {
																		v1136 = v1133;
																		break 'b225;
																	}
																}
																v1138 = sub_r(({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(splat(1u32 as u32).0[r], vreinterpretq_s32_u32(vandq_u32(v1088.0[r], vdupq_n_u32(31)))); r += 1; } R(_o) }), splat(1u32 as u32));
																v1143 = add64(a1, cat_w(add_r(a4, mul_r(splat(4u32 as u32), add_r(v700, splat(3u32 as u32)))), R([vdupq_n_u32(0); 2])));
																v1145 = orr_r(v908, ({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(v734.0[r], vdupq_n_s32((((8u32 as u32) % 32) as i32))); r += 1; } R(_o) }));
																v1147 = orr_r(v1145, ({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(v909.0[r], vdupq_n_s32((((16u32 as u32) % 32) as i32))); r += 1; } R(_o) }));
																v1149 = ceq_r(and_r(v1136, v1138), v1138);
																v1153 = and_r(v1089, orr_r(v1149, ceq_r(v734, splat(2u32 as u32))));
																v1154 = bic_r(v912, v1153);
																sta_u32(v1143, v912, orr_r(v1147, bsl_r(v1154, splat(0u32 as u32), splat(536870912u32 as u32))));
																sta_u32(add64(a1, cat_w(add_r(a4, mul_r(splat(4u32 as u32), add_r(v700, splat(7u32 as u32)))), R([vdupq_n_u32(0); 2]))), v912, v1136);
																v1167 = bsl_r(v912, add_r(v700, add_r(splat(8u32 as u32), mul_r(splat(4u32 as u32), v482))), v700);
																v1169 = ne64(v480, v94);
																v1170 = and_r(v912, v1169);
																v1171 = bsl_r(v1170, splat(if false { u32::MAX } else { 0 }), v439);
																(v708, v709, v710, v711, v712, v713) = (v906, v1167, v910, v907, v908, v1171);
																break 'b87;
															}
														} else {
															(v708, v709, v710, v711, v712, v713) = (v906, v700, v910, v907, v908, v439);
															break 'b87;
														}
													} else {
														(v708, v709, v710, v711, v712, v713) = (v745, v700, v746, v437, v749, v439);
														break 'b87;
													}
												}
											} else {
												(v708, v709, v710, v711, v712, v713) = (v699, v700, v701, v437, v438, v439);
												break 'b87;
											}
										}
										v714 = bic_r(v450, v708);
										v715 = any(&v714);
										if v715 {
											v1293 = v432.wrapping_add(1u32);
											(v431, v432, v433, v434, v435, v436, v437, v438, v439) = (v714, v1293, v475, v709, v708, v710, v711, v712, v713);
											continue 'l34;
										} else {
											(v442, v443, v444) = (v708, v709, v710);
											break 'b46;
										}
									} else {
										(v442, v443, v444) = (v435, v434, v436);
										break 'b46;
									}
								} else {
									(v442, v443, v444) = (v435, v434, v436);
									break 'b46;
								}
							}
							v445 = bic_r(v301, v442);
							v446 = any(&v445);
							if v446 {
								'b61: {
									v1296 = and_r(v445, v204);
									v1297 = any(&v1296);
									if v1297 {
										sta_u32_o(add64(a1, cat_w(add_r(a4, mul_r(splat(4u32 as u32), v443)), R([vdupq_n_u32(0); 2]))), v1296, splat(8u32 as u32));
										sta_u32_o(add64(a1, cat_w(add_r(a4, mul_r(splat(4u32 as u32), add_r(v443, splat(1u32 as u32)))), R([vdupq_n_u32(0); 2]))), v1296, v136);
										sta_u32_o(add64(a1, cat_w(add_r(a4, mul_r(splat(4u32 as u32), add_r(v443, splat(2u32 as u32)))), R([vdupq_n_u32(0); 2]))), v1296, splat(0u32 as u32));
										sta_u32_o(add64(a1, cat_w(add_r(a4, mul_r(splat(4u32 as u32), add_r(v443, splat(3u32 as u32)))), R([vdupq_n_u32(0); 2]))), v1296, splat(255u32 as u32));
										sta_u32_o(add64(a1, cat_w(add_r(a4, mul_r(splat(4u32 as u32), add_r(v443, splat(4u32 as u32)))), R([vdupq_n_u32(0); 2]))), v1296, splat(4294967295u32 as u32));
										sta_u32_o(add64(a1, cat_w(add_r(a4, mul_r(splat(4u32 as u32), add_r(v443, splat(5u32 as u32)))), R([vdupq_n_u32(0); 2]))), v1296, splat(4294967295u32 as u32));
										sta_u32_o(add64(a1, cat_w(add_r(a4, mul_r(splat(4u32 as u32), add_r(v443, splat(6u32 as u32)))), R([vdupq_n_u32(0); 2]))), v1296, splat(4294967295u32 as u32));
										sta_u32_o(add64(a1, cat_w(add_r(a4, mul_r(splat(4u32 as u32), add_r(v443, splat(7u32 as u32)))), R([vdupq_n_u32(0); 2]))), v1296, splat(0u32 as u32));
										v1347 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(14336)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) };
										sta_u32(v235, v1296, v1347);
										v1349 = bsl_r(v1296, splat(0u32 as u32), v444);
										v1350 = orr_r(v442, v1296);
										(v1353, v1354) = (v1350, v1349);
										break 'b61;
									} else {
										(v1353, v1354) = (v442, v444);
										break 'b61;
									}
								}
								v1355 = bic_r(v445, v1353);
								v1356 = any(&v1355);
								if v1356 {
									sta_u32_o(add64(a1, cat_w(add_r(a4, mul_r(splat(4u32 as u32), v443)), R([vdupq_n_u32(0); 2]))), v1355, splat(6u32 as u32));
									sta_u32_o(add64(a1, cat_w(add_r(a4, mul_r(splat(4u32 as u32), add_r(v443, splat(1u32 as u32)))), R([vdupq_n_u32(0); 2]))), v1355, v136);
									sta_u32_o(add64(a1, cat_w(add_r(a4, mul_r(splat(4u32 as u32), add_r(v443, splat(2u32 as u32)))), R([vdupq_n_u32(0); 2]))), v1355, v90);
									v1379 = add64(a1, cat_w(add_r(a4, mul_r(splat(4u32 as u32), add_r(v443, splat(3u32 as u32)))), R([vdupq_n_u32(0); 2])));
									sta_u32_o(v1379, v1355, orr_r(splat(255u32 as u32), v91));
									sta_u32_o(add64(a1, cat_w(add_r(a4, mul_r(splat(4u32 as u32), add_r(v443, splat(4u32 as u32)))), R([vdupq_n_u32(0); 2]))), v1355, splat(4294967295u32 as u32));
									sta_u32_o(add64(a1, cat_w(add_r(a4, mul_r(splat(4u32 as u32), add_r(v443, splat(5u32 as u32)))), R([vdupq_n_u32(0); 2]))), v1355, splat(4294967295u32 as u32));
									sta_u32_o(add64(a1, cat_w(add_r(a4, mul_r(splat(4u32 as u32), add_r(v443, splat(6u32 as u32)))), R([vdupq_n_u32(0); 2]))), v1355, splat(4294967295u32 as u32));
									(v1402, v1403, v1404, v1405, v1406) = (v1355, 0u32, v1354, v1353, splat(0u32 as u32));
									'l70: loop {
										'b81: {
											v1407 = any(&v1402);
											if v1407 {
												v1416 = clt_r(splat(v1403 as u32), v90);
												v1417 = and_r(v1402, v1416);
												v1418 = any(&v1417);
												if v1418 {
													'b99: {
														v1421 = fla((fp as u64).wrapping_add(15616), 8);
														v1422 = id0f6fa23a65f7f89(cx, fp.wrapping_add(23040), v1417[0], v1417[1], a0[0], a0[1], a0[2], a0[3], a1[0], a1[1], a1[2], a1[3], v71[0], v71[1], v71[2], v71[3], v1403, v1421[0], v1421[1], v1421[2], v1421[3]);
														v1423 = add_r(v443, splat(8u32 as u32));
														v1425 = add_r(v1423, splat(4u32.wrapping_mul(v1403) as u32));
														v1427 = ceq_r(v1422, splat(1u32 as u32));
														v1428 = and_r(v1417, v1427);
														v1429 = bic_r(v1417, v1427);
														v1430 = any(&v1428);
														if v1430 {
															v1433 = ld64n((fp as u64).wrapping_add(15616) as u64);
															v1434 = ib0f11a9e51c19e3c(cx, fp.wrapping_add(23040), v1428[0], v1428[1], a1[0], a1[1], a1[2], a1[3], a4[0], a4[1], v443[0], v443[1], v1433[0], v1433[1], v1433[2], v1433[3]);
															v1436 = ceq_r(v1434, splat(4294967295u32 as u32));
															v1437 = and_r(v1428, v1436);
															v1438 = bsl_r(v1437, splat(6u32 as u32), v1404);
															v1439 = orr_r(v1405, v1437);
															v1440 = bic_r(v1428, v1439);
															v1441 = bsl_r(v1440, splat(2u32 as u32), v1422);
															v1447 = lda_u32(add64(a1, cat_w(add_r(a4, mul_r(splat(4u32 as u32), add_r(v1434, splat(1u32 as u32)))), R([vdupq_n_u32(0); 2]))), v1440);
															v1448 = bsl_r(v1440, v1447, splat(0u32 as u32));
															(v1451, v1452, v1453, v1454) = (v1441, v1438, v1439, v1448);
															break 'b99;
														} else {
															(v1451, v1452, v1453, v1454) = (v1422, v1404, v1405, splat(0u32 as u32));
															break 'b99;
														}
													}
													'b111: {
														v1456 = ceq_r(v1451, splat(6u32 as u32));
														v1457 = and_r(v1429, v1456);
														v1458 = bic_r(v1429, v1456);
														v1459 = bsl_r(v1457, splat(6u32 as u32), v1452);
														v1460 = orr_r(v1453, v1457);
														v1462 = ceq_r(v1451, splat(0u32 as u32));
														v1463 = and_r(v1458, v1462);
														v1464 = bsl_r(v1463, splat(8u32 as u32), v1459);
														v1465 = orr_r(v1460, v1463);
														v1466 = bic_r(v1417, v1465);
														v1467 = any(&v1466);
														if v1467 {
															v1471 = bsl_r(v1466, orr_r(v1406, splat(1u32.wrapping_shl(v1403 as u32) as u32)), v1406);
															sta_u32(add64(a1, cat_w(add_r(a4, mul_r(splat(4u32 as u32), v1425)), R([vdupq_n_u32(0); 2]))), v1466, v1451);
															sta_u32(add64(a1, cat_w(add_r(a4, mul_r(splat(4u32 as u32), add_r(v1425, splat(1u32 as u32)))), R([vdupq_n_u32(0); 2]))), v1466, v1454);
															v1487 = add64(a1, cat_w(add_r(a4, mul_r(splat(4u32 as u32), add_r(v1425, splat(2u32 as u32)))), R([vdupq_n_u32(0); 2])));
															v1488 = ld64n((fp as u64).wrapping_add(15616) as u64);
															sta_u32(v1487, v1466, (lo::<2, 4>(v1488)));
															v1495 = add64(a1, cat_w(add_r(a4, mul_r(splat(4u32 as u32), add_r(v1425, splat(3u32 as u32)))), R([vdupq_n_u32(0); 2])));
															v1496 = ld64n((fp as u64).wrapping_add(15616) as u64);
															sta_u32(v1495, v1466, (lo::<2, 4>(shr64(v1496, (32u64 as u32) % 64))));
															v1503 = v1471;
															break 'b111;
														} else {
															v1503 = v1406;
															break 'b111;
														}
													}
													if v1467 {
														v1505 = v1403.wrapping_add(1u32);
														(v1402, v1403, v1404, v1405, v1406) = (v1466, v1505, v1464, v1465, v1503);
														continue 'l70;
													} else {
														(v1409, v1410, v1411) = (v1465, v1503, v1464);
														break 'b81;
													}
												} else {
													(v1409, v1410, v1411) = (v1405, v1406, v1404);
													break 'b81;
												}
											} else {
												(v1409, v1410, v1411) = (v1405, v1406, v1404);
												break 'b81;
											}
										}
										v1412 = bic_r(v1355, v1409);
										v1413 = any(&v1412);
										if v1413 {
											sta_u32_o(add64(a1, cat_w(add_r(a4, mul_r(splat(4u32 as u32), add_r(v443, splat(7u32 as u32)))), R([vdupq_n_u32(0); 2]))), v1412, v1410);
											v1514 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(14336)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) };
											sta_u32(v235, v1412, v1514);
											v1516 = bsl_r(v1412, splat(0u32 as u32), v1411);
											v81 = v1516;
											break 'b5;
										} else {
											v81 = v1411;
											break 'b5;
										}
									}
								} else {
									v81 = v1354;
									break 'b5;
								}
							} else {
								v81 = v444;
								break 'b5;
							}
						}
					} else {
						v81 = v299;
						break 'b5;
					}
				}
			} else {
				v81 = splat(0u32 as u32);
				break 'b5;
			}
		} else {
			v79 = if52598bda5e034dc(cx, fp.wrapping_add(0), v25[0], v25[1], v55, v59, a2[0], a2[1], a3[0], a3[1], a4[0], a4[1], v64, a6[0], a6[1], a7);
			v81 = v79;
			break 'b5;
		}
	}
	return v81;
}

/// `runs_net`, called.
#[inline]
pub(super) unsafe extern "C" fn i7f586b390b178dd0(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0: u64, a1: u32) -> i32 {
	let k = R([k_0, k_1]);
	let mut v1: R<2>;
	let mut v6: u64;
	let mut v12: u32;
	let mut v13: i32;
	v1 = k;
	v6 = (((a0.wrapping_add(608u64) as u64)) as *const u64).read_unaligned();
	v12 = (((a0.wrapping_add(((v6.wrapping_add(((4u32.wrapping_mul(a1) as u64))) as u64))) as u64)) as *const u32).read_unaligned();
	v13 = i9d08a2749b2550ec(cx, fp.wrapping_add(1024), v1[0], v1[1], a0, v12);
	return v13;
}

/// `k0_pass_place_items_n`, called.
pub(super) unsafe extern "C" fn i7fd5feaf480fe0e5(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0: u64, a1: u64, a2: u64, a4: u64, a5: u64) -> u32 {
	let k = R([k_0, k_1]);
	let a3: u64 = (*cx.argv.add(3) as u64);
	let mut v5: R<2>;
	let mut v13: u32;
	let mut v14: u64;
	let mut v15: u64;
	let mut v17: u64;
	let mut v19: u32;
	let mut v20: u64;
	let mut v22: u64;
	let mut v23: u32;
	let mut v25: u64;
	let mut v35: u32;
	let mut v33: u32;
	'b3: {
		v5 = k;
		v13 = (((a1.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
		v14 = ifb64803d849ff25c(cx, fp.wrapping_add(9216), v5[0], v5[1], a0, v13);
		v15 = (((a2 as u64)) as *const u64).read_unaligned();
		v17 = ifb64803d849ff25c(cx, fp.wrapping_add(15872), v5[0], v5[1], a0, ((v15 as u32)));
		v19 = (((a1.wrapping_add(56u64) as u64)) as *const u32).read_unaligned();
		v20 = ifb64803d849ff25c(cx, fp.wrapping_add(9216), v5[0], v5[1], a0, v19);
		v22 = (((v17.wrapping_add(328u64) as u64)) as *const u64).read_unaligned();
		v23 = (v22 as u32);
		v25 = (((v14.wrapping_add(320u64) as u64)) as *const u64).read_unaligned();
		if ((v25 != 18446744073709551615u64)) {
			v35 = 0u32;
			break 'b3;
		} else {
			v33 = (((v14.wrapping_add(((428u32.wrapping_add(4u32.wrapping_mul(v23)) as u64))) as u64)) as *const u32).read_unaligned();
			v35 = v33;
			break 'b3;
		}
	}
	return v35;
}

/// `po_drawn`, called.
pub(super) unsafe extern "C" fn i7ffc744f9987c37c(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0: u64, a1_0: uint32x4_t, a1_1: uint32x4_t, a2: u64, a3_0: uint32x4_t, a3_1: uint32x4_t) {
	let k = R([k_0, k_1]);
	let a1 = R([a1_0, a1_1]);
	let a3 = R([a3_0, a3_1]);
	let mut v4: R<2>;
	let mut v17: R<4>;
	let mut v19: R<4>;
	let mut v20: u32;
	let mut v21: R<4>;
	let mut v24: R<4>;
	let mut v27: R<4>;
	let mut v29: R<4>;
	let mut v31: u64;
	let mut v33: R<2>;
	let mut v34: R<2>;
	let mut v35: R<2>;
	let mut v37: R<4>;
	let mut v38: R<2>;
	let mut v39: R<2>;
	let mut v41: R<4>;
	let mut v42: R<2>;
	let mut v45: bool;
	let mut v47: u32;
	v4 = k;
	ide25f6e30bb81073(cx, fp.wrapping_add(3072), v4[0], v4[1], a0, a1[0], a1[1]);
	v17 = eor_r(splat64(a2 as u64), mul64(cat_w(a3, R([vdupq_n_u32(0); 2])), splat64(11400714819323198485u64 as u64)));
	(v19, v20) = (v17, 63u32);
	'l1: loop {
		v21 = add64(v19, splat64(11400714819323198485u64 as u64));
		v24 = mul64(eor_r(v21, shr64(v21, (30u64 as u32) % 64)), splat64(13787848793156543929u64 as u64));
		v27 = mul64(eor_r(v24, shr64(v24, (27u64 as u32) % 64)), splat64(10723151780598845931u64 as u64));
		v29 = eor_r(v27, shr64(v27, (31u64 as u32) % 64));
		v31 = (v20.wrapping_add(1u32) as u64);
		v33 = lo::<2, 4>(bsl_w(v4, { let w0 = l64(v29); let w1 = l64(splat64(v31 as u64)); r64({ let mut _o = [0u64; 8]; let mut j = 0usize; while j < 8 { _o[j] = ((((w0[j] as u64)).checked_rem(((w1[j] as u64))).unwrap_or(0)) as u64); j += 1; } _o }) }, R([vdupq_n_u32(0); 4])));
		v34 = add_r(a1, splat(24u32 as u32));
		v35 = add_r(v34, splat(v20 as u32));
		v37 = add64(splat64(a0 as u64), cat_w(v35, R([vdupq_n_u32(0); 2])));
		v38 = ld_u8((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v4, v35), 1);
		v39 = add_r(v34, v33);
		v41 = add64(splat64(a0 as u64), cat_w(v39, R([vdupq_n_u32(0); 2])));
		v42 = ld_u8((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v4, v39), 1);
		{ let i = words2(v35); stj_u8(v4, v42, |j| ((0u64.wrapping_add((a0 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
		{ let i = words2(v39); stj_u8(v4, v38, |j| ((0u64.wrapping_add((a0 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
		v45 = any(&v4);
		if v45 {
			v47 = v20.wrapping_sub(1u32);
			if v45 {
				if ((v47 >= 1u32)) {
					(v19, v20) = (v21, v47);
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

/// `text_hex`, called.
pub(super) unsafe extern "C" fn i800c154926cbcfdf(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0: u64, a1_0: uint32x4_t, a1_1: uint32x4_t, a2_0: uint32x4_t, a2_1: uint32x4_t) -> R<2> {
	let k = R([k_0, k_1]);
	let a1 = R([a1_0, a1_1]);
	let a2 = R([a2_0, a2_1]);
	let mut v4: R<2>;
	let mut v16: R<2>;
	let mut v17: R<2>;
	let mut v18: R<2>;
	let mut v21: R<2>;
	let mut v25: R<2>;
	let mut v26: R<2>;
	let mut v28: R<2>;
	let mut v30: R<2>;
	let mut v31: R<2>;
	let mut v32: R<2>;
	let mut v33: bool;
	let mut v39: R<2>;
	let mut v40: R<2>;
	let mut v41: R<2>;
	let mut v42: R<2>;
	let mut v43: R<4>;
	let mut v37: R<2>;
	let mut v44: bool;
	let mut v54: R<2>;
	let mut v55: R<2>;
	let mut v56: bool;
	let mut v46: R<2>;
	let mut v47: R<4>;
	let mut v48: R<2>;
	let mut v61: R<2>;
	let mut v62: R<2>;
	let mut v63: R<2>;
	let mut v65: R<2>;
	let mut v66: R<2>;
	let mut v68: R<2>;
	let mut v70: R<2>;
	let mut v71: R<2>;
	let mut v74: R<2>;
	let mut v76: R<2>;
	let mut v77: R<2>;
	let mut v78: R<2>;
	let mut v79: R<2>;
	let mut v80: R<2>;
	let mut v81: R<4>;
	let mut v84: R<4>;
	let mut v86: R<2>;
	let mut v87: R<2>;
	let mut v88: R<2>;
	let mut v89: R<2>;
	let mut v90: R<2>;
	let mut v91: bool;
	let mut v49: R<2>;
	let mut v51: R<2>;
	let mut v95: R<2>;
	'b4: {
		v4 = k;
		v16 = clt_r(a1, a2);
		v17 = v16;
		v18 = and_r(v4, v17);
		v21 = ldg_u8_o(base_on(&v18, 0u64.wrapping_add((a0 as u64))), ix_on(v18, a1), 1);
		v25 = and_r(v16, ceq_r(v21, splat((43i64 as i32) as u32)));
		v26 = and_r(v4, v25);
		v28 = bsl_r(v26, add_r(a1, splat(1u32 as u32)), a1);
		v30 = ceq_r(v28, a2);
		v31 = and_r(v4, v30);
		v32 = bic_r(v4, v31);
		v33 = any(&v32);
		if v33 {
			(v39, v40, v41, v42, v43) = (v32, v28, splat(4294967295u32 as u32), v31, splat64(0u64 as u64));
			'l3: loop {
				'b9: {
					v44 = any(&v39);
					if v44 {
						v54 = clt_r(v40, a2);
						v55 = and_r(v39, v54);
						v56 = any(&v55);
						if v56 {
							v61 = ld_u8((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v55, v40), 1);
							v62 = v61;
							v63 = sub_r(v62, splat(48u32 as u32));
							v65 = clt_r(v63, splat(10u32 as u32));
							v66 = bic_r(v55, v65);
							v68 = sub_r(orr_r(v62, splat(32u32 as u32)), splat(97u32 as u32));
							v70 = clt_r(v68, splat(6u32 as u32));
							v71 = bic_r(v66, v70);
							v74 = bsl_r(v66, bsl_r(v71, splat(16u32 as u32), add_r(v68, splat(10u32 as u32))), v63);
							v76 = ceq_r(v74, splat(16u32 as u32));
							v77 = and_r(v55, v76);
							v78 = bsl_r(v77, splat(4294967295u32 as u32), v41);
							v79 = orr_r(v42, v77);
							v80 = bic_r(v55, v79);
							v81 = mul64(v43, splat64(16u64 as u64));
							v84 = bsl_w(v80, add64(v81, cat_w(v74, R([vdupq_n_u32(0); 2]))), v43);
							v86 = lt64(splat64(4294967295u64 as u64), v84);
							v87 = and_r(v80, v86);
							v88 = bsl_r(v87, splat(4294967295u32 as u32), v78);
							v89 = orr_r(v79, v87);
							v90 = bic_r(v55, v89);
							v91 = any(&v90);
							if v91 {
								v95 = bsl_r(v90, add_r(v40, splat(1u32 as u32)), v40);
								(v39, v40, v41, v42, v43) = (v90, v95, v88, v89, v84);
								continue 'l3;
							} else {
								(v46, v47, v48) = (v89, v84, v88);
								break 'b9;
							}
						} else {
							(v46, v47, v48) = (v42, v43, v41);
							break 'b9;
						}
					} else {
						(v46, v47, v48) = (v42, v43, v41);
						break 'b9;
					}
				}
				v49 = bic_r(v32, v46);
				v51 = bsl_r(v49, (lo::<2, 4>(v47)), v48);
				v37 = v51;
				break 'b4;
			}
		} else {
			v37 = splat(4294967295u32 as u32);
			break 'b4;
		}
	}
	return v37;
}

/// `names_of`, called.
pub(super) unsafe extern "C" fn i806b3d9db5f9295f(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0_0: uint32x4_t, a0_1: uint32x4_t, a0_2: uint32x4_t, a0_3: uint32x4_t, a1_0: uint32x4_t, a1_1: uint32x4_t) {
	let k = R([k_0, k_1]);
	let a0 = R([a0_0, a0_1, a0_2, a0_3]);
	let a1 = R([a1_0, a1_1]);
	let mut v1: R<2>;
	let mut v14: R<2>;
	let mut v15: R<2>;
	let mut v16: R<4>;
	let mut v17: R<4>;
	let mut v19: R<4>;
	let mut v21: R<4>;
	let mut v22: R<4>;
	let mut v23: R<4>;
	let mut v24: R<4>;
	let mut v25: R<4>;
	let mut v26: R<2>;
	let mut v28: R<4>;
	let mut v29: R<4>;
	let mut v30: R<4>;
	let mut v31: R<2>;
	let mut v33: R<4>;
	let mut v35: R<4>;
	let mut v37: R<4>;
	let mut v40: R<4>;
	let mut v41: R<2>;
	let mut v45: R<4>;
	let mut v46: R<2>;
	let mut v47: R<2>;
	let mut v48: R<2>;
	let mut v49: bool;
	let mut v51: R<2>;
	let mut v52: R<2>;
	let mut v53: R<2>;
	let mut v54: bool;
	let mut v57: R<2>;
	let mut v66: R<2>;
	let mut v69: R<2>;
	let mut v70: R<2>;
	let mut v71: R<2>;
	let mut v72: bool;
	let mut v75: R<2>;
	let mut v59: R<4>;
	let mut v61: R<2>;
	let mut v63: R<4>;
	let mut v78: R<4>;
	let mut v79: R<4>;
	let mut v80: R<2>;
	let mut v82: R<2>;
	let mut v85: R<2>;
	let mut v76: R<2>;
	let mut v86: R<2>;
	'b5: {
		v1 = k;
		v14 = i2622886fb706ae2e(cx, fp.wrapping_add(6656), v1[0], v1[1], a0[0], a0[1], a0[2], a0[3], a1[0], a1[1]);
		v15 = and_r(v14, splat(65535u32 as u32));
		v16 = fla((fp as u64).wrapping_add(768), 56);
		v17 = fla((fp as u64).wrapping_add(6144), 24);
		zrob((fp as u64).wrapping_add(6144), &v1, 24);
		v19 = lda_u64(a0, v1);
		stj_u64(v1, v19, |j| (((fp as u64).wrapping_add(6144)).wrapping_add(j as u64 * 24)) as *mut u8);
		v21 = fla((fp as u64).wrapping_add(6152), 24);
		v22 = add64(a0, splat64(8u64 as u64));
		v23 = lda_u64(v22, v1);
		v24 = add64(a0, splat64(40u64 as u64));
		v25 = lda_u64(v22, v1);
		v26 = i9ffb244ac9ba8128(cx, fp.wrapping_add(8192), v1[0], v1[1], v23[0], v23[1], v23[2], v23[3], v24[0], v24[1], v24[2], v24[3], v25[0], v25[1], v25[2], v25[3], a1[0], a1[1]);
		stj_u32(v1, v26, |j| (((fp as u64).wrapping_add(6152)).wrapping_add(j as u64 * 24)) as *mut u8);
		v28 = fla((fp as u64).wrapping_add(6156), 24);
		v29 = lda_u64(v22, v1);
		v30 = lda_u64(v22, v1);
		v31 = i27bb0989c706bb1d(cx, fp.wrapping_add(8192), v1[0], v1[1], v29[0], v29[1], v29[2], v29[3], v24[0], v24[1], v24[2], v24[3], v30[0], v30[1], v30[2], v30[3], a1[0], a1[1]);
		stj_u32(v1, v31, |j| (((fp as u64).wrapping_add(6156)).wrapping_add(j as u64 * 24)) as *mut u8);
		v33 = fla((fp as u64).wrapping_add(6160), 24);
		stj_u8(v1, and_r(splat(if false { u32::MAX } else { 0 }), splat(1)), |j| (((fp as u64).wrapping_add(6160)).wrapping_add(j as u64 * 24)) as *mut u8);
		v35 = fla((fp as u64).wrapping_add(7168), 24);
		cpyb((fp as u64).wrapping_add(7168), (fp as u64).wrapping_add(6144), &v1, 24);
		v37 = fla((fp as u64).wrapping_add(2560), 24);
		cpyb((fp as u64).wrapping_add(2560), (fp as u64).wrapping_add(7168), &v1, 24);
		cpy(at((fp as u64).wrapping_add(768), iota(0), 56), at((fp as u64).wrapping_add(2560), iota(0), 24), &v1, 24);
		v40 = fla((fp as u64).wrapping_add(817), 56);
		v41 = ceq_r(v15, splat(41u32 as u32));
		stj_u8(v1, and_r(orr_r(v41, ceq_r(v15, splat(42u32 as u32))), splat(1)), |j| (((fp as u64).wrapping_add(817)).wrapping_add(j as u64 * 56)) as *mut u8);
		v45 = fla((fp as u64).wrapping_add(816), 56);
		v46 = cne_r(ld_u8(((fp as u64).wrapping_add(817)) as *const u8, iota(0), 56), R([vdupq_n_u32(0); 2]));
		v47 = v46;
		v48 = bic_r(v1, v47);
		v49 = any(&v48);
		if v49 {
			'b8: {
				v51 = cge_r(v15, splat(51u32 as u32));
				v52 = v51;
				v53 = and_r(v48, v52);
				v54 = any(&v53);
				if v54 {
					'b9: {
						v66 = i2622886fb706ae2e(cx, fp.wrapping_add(7680), v53[0], v53[1], a0[0], a0[1], a0[2], a0[3], a1[0], a1[1]);
						v69 = ceq_r(cne_r(and_r(v66, splat(2147483648u32 as u32)), splat(0u32 as u32)), R([vdupq_n_u32(0); 2]));
						v70 = v69;
						v71 = and_r(v53, v70);
						v72 = any(&v71);
						if v72 {
							v78 = lda_u64(v22, v71);
							v79 = lda_u64(v22, v71);
							v80 = i36e133f8e901fe8a(cx, fp.wrapping_add(6656), v71[0], v71[1], v78[0], v78[1], v78[2], v78[3], v24[0], v24[1], v24[2], v24[3], v79[0], v79[1], v79[2], v79[3], a1[0], a1[1]);
							v82 = bsl_r(v71, ceq_r(v80, splat(4294967295u32 as u32)), v69);
							v85 = v82;
							break 'b9;
						} else {
							v85 = v69;
							break 'b9;
						}
					}
					v86 = bsl_r(v53, v85, v51);
					v75 = v86;
					break 'b8;
				} else {
					v75 = v51;
					break 'b8;
				}
			}
			v76 = bsl_r(v48, v75, v46);
			v57 = v76;
			break 'b5;
		} else {
			v57 = v46;
			break 'b5;
		}
	}
	stj_u8(v1, and_r(v57, splat(1)), |j| (((fp as u64).wrapping_add(816)).wrapping_add(j as u64 * 56)) as *mut u8);
	v59 = fla((fp as u64).wrapping_add(818), 56);
	v61 = { let c0: R<4> = add64(v16, splat64(24u64 as u64)); i0df7b7b9b632bdfb(cx, fp.wrapping_add(5632), v1[0], v1[1], a0[0], a0[1], a0[2], a0[3], a1[0], a1[1], c0[0], c0[1], c0[2], c0[3]) };
	stj_u8(v1, and_r(v61, splat(1)), |j| (((fp as u64).wrapping_add(818)).wrapping_add(j as u64 * 56)) as *mut u8);
	v63 = fla((fp as u64).wrapping_add(3584), 56);
	cpyb((fp as u64).wrapping_add(3584), (fp as u64).wrapping_add(768), &v1, 56);
	return ;
}

/// `merge_header`'s chunk of every lane.
pub(super) unsafe fn i807e6f8d358e2979(cx: Cx) {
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
	if74a2001bd7dc138(cx, fp.wrapping_add(8192), v1[0], v1[1], v64, v65[0], v65[1]);
	return;
}

/// `wv_key_hash`, called.
pub(super) unsafe extern "C" fn i80e85392a2f2b15c(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0_0: uint32x4_t, a0_1: uint32x4_t, a1_0: uint32x4_t, a1_1: uint32x4_t, a1_2: uint32x4_t, a1_3: uint32x4_t, a2_0: uint32x4_t, a2_1: uint32x4_t) -> R<2> {
	let k = R([k_0, k_1]);
	let a0 = R([a0_0, a0_1]);
	let a1 = R([a1_0, a1_1, a1_2, a1_3]);
	let a2 = R([a2_0, a2_1]);
	let mut v1: R<2>;
	let mut v12: u64;
	let mut v14: R<2>;
	let mut v15: R<2>;
	let mut v16: bool;
	let mut v18: R<2>;
	let mut v24: R<2>;
	let mut v25: u32;
	let mut v26: R<2>;
	let mut v20: R<2>;
	let mut v22: R<2>;
	let mut v27: bool;
	let mut v34: R<2>;
	let mut v35: R<2>;
	let mut v36: bool;
	let mut v29: R<2>;
	let mut v42: R<4>;
	let mut v43: R<4>;
	let mut v47: R<2>;
	let mut v52: R<2>;
	let mut v31: R<2>;
	let mut v55: u32;
	'b4: {
		v1 = k;
		v12 = (l64(a1)[first(&v1) & 7] as u64);
		v14 = eq64(a1, splat64(v12 as u64));
		v15 = bic_r(v1, v14);
		v16 = any(&v15);
		if v16 {
			v18 = eor_r(splat(2654435769u32 as u32), a0);
			(v24, v25, v26) = (v1, 0u32, v18);
			'l3: loop {
				'b9: {
					v27 = any(&v24);
					if v27 {
						v34 = clt_r(splat(v25 as u32), a2);
						v35 = and_r(v24, v34);
						v36 = any(&v35);
						if v36 {
							v42 = lda_u64(add64(a1, splat64((((v25 as u64)).wrapping_mul(8u64)) as u64)), v35);
							v43 = v42;
							v47 = bsl_r(v35, mul_r(eor_r(v26, (lo::<2, 4>(v43))), splat(2246822519u32 as u32)), v26);
							v52 = bsl_r(v35, mul_r(eor_r(v47, (lo::<2, 4>(shr64(v43, (32u64 as u32) % 64)))), splat(3266489917u32 as u32)), v26);
							if v36 {
								v55 = v25.wrapping_add(1u32);
								(v24, v25, v26) = (v35, v55, v52);
								continue 'l3;
							} else {
								v29 = v52;
								break 'b9;
							}
						} else {
							v29 = v26;
							break 'b9;
						}
					} else {
						v29 = v26;
						break 'b9;
					}
				}
				v31 = eor_r(v29, ({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(v29.0[r], vdupq_n_s32(-(((15u32 as u32) % 32) as i32))); r += 1; } R(_o) }));
				v22 = v31;
				break 'b4;
			}
		} else {
			v20 = i3febe13575ecf7ca(cx, fp.wrapping_add(0), v1[0], v1[1], a0[0], a0[1], v12, a2[0], a2[1]);
			v22 = v20;
			break 'b4;
		}
	}
	return v22;
}

/// `named_blocks_named_blocks_items`'s chunk of every lane.
pub(super) unsafe fn i80f2ba0bbf4e4341(cx: Cx) {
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
	i3d9b484adab199be(cx, fp.wrapping_add(8192), v1[0], v1[1], v64[0], v64[1]);
	return;
}

/// `semi_row`, called.
pub(super) unsafe extern "C" fn i80fedf1fa78b4129(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0_0: uint32x4_t, a0_1: uint32x4_t, a0_2: uint32x4_t, a0_3: uint32x4_t, a1: u64, a2: bool, a3_0: uint32x4_t, a3_1: uint32x4_t, a4: u64) -> R<2> {
	let k = R([k_0, k_1]);
	let a0 = R([a0_0, a0_1, a0_2, a0_3]);
	let a3 = R([a3_0, a3_1]);
	let mut v0: R<2>;
	let mut v175: R<4>;
	let mut v176: u64;
	let mut v177: u64;
	let mut v178: R<4>;
	let mut v6: R<2>;
	let mut v16: i32;
	let mut v19: u64;
	let mut v20: u64;
	let mut v22: u64;
	let mut v25: u64;
	let mut v27: u64;
	let mut v30: u64;
	let mut v32: u64;
	let mut v35: u64;
	let mut v38: u64;
	let mut v42: u64;
	let mut v46: u64;
	let mut v50: u32;
	let mut v52: i32;
	let mut v53: u32;
	let mut v54: R<2>;
	let mut v55: u64;
	let mut v56: u32;
	let mut v57: R<2>;
	let mut v60: R<2>;
	let mut v61: R<2>;
	let mut v62: bool;
	let mut v64: u32;
	let mut v66: bool;
	let mut v69: R<2>;
	let mut v70: R<2>;
	let mut v88: R<2>;
	let mut v75: u32;
	let mut v77: u32;
	let mut v78: u32;
	let mut v80: u32;
	let mut v81: R<4>;
	let mut v82: R<2>;
	let mut v86: R<2>;
	let mut v71: R<2>;
	let mut v72: bool;
	let mut v89: R<2>;
	let mut v90: R<2>;
	let mut v91: R<2>;
	let mut v93: R<2>;
	let mut v95: R<2>;
	let mut v96: R<2>;
	let mut v97: bool;
	let mut v100: R<2>;
	let mut v102: u32;
	let mut v104: bool;
	let mut v107: R<2>;
	let mut v108: R<2>;
	let mut v127: R<2>;
	let mut v113: u64;
	let mut v114: u32;
	let mut v116: u32;
	let mut v117: u32;
	let mut v119: u32;
	let mut v120: R<4>;
	let mut v121: R<2>;
	let mut v125: R<2>;
	let mut v109: R<2>;
	let mut v110: bool;
	let mut v128: R<2>;
	let mut v129: R<2>;
	let mut v131: R<2>;
	let mut v132: R<2>;
	let mut v136: R<2>;
	let mut v137: R<2>;
	let mut v138: R<2>;
	let mut v139: R<2>;
	let mut v140: R<2>;
	let mut v141: bool;
	let mut v144: u32;
	let mut v146: u32;
	let mut v148: u32;
	let mut v149: R<4>;
	let mut v150: u32;
	let mut v151: u64;
	let mut v152: u32;
	let mut v153: R<2>;
	let mut v155: R<2>;
	let mut v156: u64;
	let mut v157: u32;
	let mut v158: u32;
	let mut v159: R<2>;
	let mut v161: R<2>;
	let mut v163: R<2>;
	let mut v164: R<2>;
	let mut v165: R<2>;
	let mut v166: R<2>;
	let mut v167: R<2>;
	let mut v169: R<2>;
	let mut v170: R<2>;
	let mut v172: R<2>;
	'b5: {
		v0 = k;
		v175 = fla((fp as u64).wrapping_add(0), 4);
		v176 = (fp as u64).wrapping_add(0);
		v177 = a4.wrapping_sub(v176);
		v178 = add64(v175, splat64(v177 as u64));
		v6 = R([vdupq_n_u32(0); 2]);
		v16 = 0i32;
		v19 = (fp as u64).wrapping_add(6656);
		v20 = (fp as u64).wrapping_add(9984);
		core::ptr::write_bytes((v20 as u64) as *mut u8, 0, 8);
		v22 = (((a1 as u64)) as *const u64).read_unaligned();
		(((v20 as u64)) as *mut u32).write_unaligned(((v22 as u32)));
		v25 = (fp as u64).wrapping_add(9988);
		v27 = (((a1.wrapping_add(8u64) as u64)) as *const u64).read_unaligned();
		(((v25 as u64)) as *mut u32).write_unaligned(((v27 as u32)));
		v30 = (fp as u64).wrapping_add(10240);
		core::ptr::copy((v20 as u64) as *const u8, (v30 as u64) as *mut u8, 8);
		v32 = (fp as u64).wrapping_add(6912);
		core::ptr::copy((v30 as u64) as *const u8, (v32 as u64) as *mut u8, 8);
		core::ptr::copy((v32 as u64) as *const u8, (v19 as u64) as *mut u8, 8);
		v35 = (fp as u64).wrapping_add(7168);
		core::ptr::write_bytes((v20 as u64) as *mut u8, 0, 8);
		v38 = (((a1.wrapping_add(16u64) as u64)) as *const u64).read_unaligned();
		(((v20 as u64)) as *mut u32).write_unaligned(((v38 as u32)));
		v42 = (((a1.wrapping_add(24u64) as u64)) as *const u64).read_unaligned();
		(((v25 as u64)) as *mut u32).write_unaligned(((v42 as u32)));
		core::ptr::copy((v20 as u64) as *const u8, (v30 as u64) as *mut u8, 8);
		v46 = (fp as u64).wrapping_add(7424);
		core::ptr::copy((v30 as u64) as *const u8, (v46 as u64) as *mut u8, 8);
		core::ptr::copy((v46 as u64) as *const u8, (v35 as u64) as *mut u8, 8);
		v50 = (((a1.wrapping_add(48u64) as u64)) as *const u32).read_unaligned();
		v52 = (((v50 != 0u32)) as i32);
		v53 = (((v19 as u64)) as *const u32).read_unaligned();
		v54 = { let c0: R<2> = splat(v53 as u32); ie9cd64f9f6b8b98b(cx, fp.wrapping_add(9728), v0[0], v0[1], a0[0], a0[1], a0[2], a0[3], c0[0], c0[1], a3[0], a3[1]) };
		v55 = (fp as u64).wrapping_add(6660);
		v56 = (((v55 as u64)) as *const u32).read_unaligned();
		v57 = { let c0: R<2> = splat(v56 as u32); ie9cd64f9f6b8b98b(cx, fp.wrapping_add(9728), v0[0], v0[1], a0[0], a0[1], a0[2], a0[3], c0[0], c0[1], a3[0], a3[1]) };
		v60 = and_r(v54, ceq_r(v57, R([vdupq_n_u32(0); 2])));
		v61 = and_r(v0, v60);
		v62 = any(&v61);
		if v62 {
			'b6: {
				v64 = (((v19 as u64)) as *const u32).read_unaligned();
				{ let v = splat(v64 as u32); { let o: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v177 as u64))).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let w: R<2> = bsl_r(v61, v, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v177 as u64))).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } }
				v66 = (!a2);
				if v66 {
					v88 = splat(if v66 { u32::MAX } else { 0 });
					break 'b6;
				} else {
					v75 = (((v35 as u64)) as *const u32).read_unaligned();
					v77 = (((a1.wrapping_add(44u64) as u64)) as *const u32).read_unaligned();
					v78 = (((v19 as u64)) as *const u32).read_unaligned();
					v80 = (((a1.wrapping_add(40u64) as u64)) as *const u32).read_unaligned();
					v81 = { let c0: R<2> = splat(v78 as u32); let c1: R<2> = splat(v80 as u32); i6fda181baa576b4a(cx, fp.wrapping_add(9728), v61[0], v61[1], a0[0], a0[1], a0[2], a0[3], c0[0], c0[1], a3[0], a3[1], c1[0], c1[1]) };
					v82 = i2451bde5b56a4ba3(cx, fp.wrapping_add(16896), v61[0], v61[1], a0[0], a0[1], a0[2], a0[3], v75, v77, v81[0], v81[1], v81[2], v81[3]);
					v86 = bsl_r(v61, cne_r(and_r(cne_r(v82, splat(4294967295u32 as u32)), splat(1)), splat(v52 as u32)), splat(if v66 { u32::MAX } else { 0 }));
					v88 = v86;
					break 'b6;
				}
			}
			v89 = v88;
			v90 = bic_r(v61, v89);
			v91 = bsl_r(v90, splat((0i64 as i32) as u32), splat((-1i64 as i32) as u32));
			(v69, v70) = (v61, v91);
			break 'b5;
		} else {
			(v69, v70) = (v6, splat(v16 as u32));
			break 'b5;
		}
	}
	'b11: {
		v71 = bic_r(v0, v69);
		v72 = any(&v71);
		if v72 {
			'b14: {
				v93 = ceq_r(v54, R([vdupq_n_u32(0); 2]));
				v95 = and_r(v57, v93);
				v96 = and_r(v71, v95);
				v97 = any(&v96);
				if v97 {
					'b15: {
						v102 = (((v55 as u64)) as *const u32).read_unaligned();
						{ let v = splat(v102 as u32); { let o: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v177 as u64))).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let w: R<2> = bsl_r(v96, v, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v177 as u64))).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } }
						v104 = (!a2);
						if v104 {
							v127 = splat(if v104 { u32::MAX } else { 0 });
							break 'b15;
						} else {
							v113 = (fp as u64).wrapping_add(7172);
							v114 = (((v113 as u64)) as *const u32).read_unaligned();
							v116 = (((a1.wrapping_add(44u64) as u64)) as *const u32).read_unaligned();
							v117 = (((v55 as u64)) as *const u32).read_unaligned();
							v119 = (((a1.wrapping_add(40u64) as u64)) as *const u32).read_unaligned();
							v120 = { let c0: R<2> = splat(v117 as u32); let c1: R<2> = splat(v119 as u32); i6fda181baa576b4a(cx, fp.wrapping_add(9728), v96[0], v96[1], a0[0], a0[1], a0[2], a0[3], c0[0], c0[1], a3[0], a3[1], c1[0], c1[1]) };
							v121 = i2451bde5b56a4ba3(cx, fp.wrapping_add(16896), v96[0], v96[1], a0[0], a0[1], a0[2], a0[3], v114, v116, v120[0], v120[1], v120[2], v120[3]);
							v125 = bsl_r(v96, cne_r(and_r(cne_r(v121, splat(4294967295u32 as u32)), splat(1)), splat(v52 as u32)), splat(if v104 { u32::MAX } else { 0 }));
							v127 = v125;
							break 'b15;
						}
					}
					v128 = v127;
					v129 = bic_r(v96, v128);
					v131 = bsl_r(v96, bsl_r(v129, splat((0i64 as i32) as u32), splat((1i64 as i32) as u32)), v70);
					v132 = orr_r(v69, v96);
					(v107, v108) = (v132, v131);
					break 'b14;
				} else {
					(v107, v108) = (v69, v70);
					break 'b14;
				}
			}
			v109 = bic_r(v71, v107);
			v110 = any(&v109);
			if v110 {
				v136 = orr_r(v93, splat(if ((!a2)) { u32::MAX } else { 0 }));
				v137 = and_r(v109, v136);
				v138 = bsl_r(v137, splat((0i64 as i32) as u32), v108);
				v139 = orr_r(v107, v137);
				v140 = bic_r(v109, v139);
				v141 = any(&v140);
				if v141 {
					v144 = (((v55 as u64)) as *const u32).read_unaligned();
					{ let v = splat(v144 as u32); { let o: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v177 as u64))).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let w: R<2> = bsl_r(v140, v, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v177 as u64))).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } }
					v146 = (((v55 as u64)) as *const u32).read_unaligned();
					v148 = (((a1.wrapping_add(40u64) as u64)) as *const u32).read_unaligned();
					v149 = { let c0: R<2> = splat(v146 as u32); let c1: R<2> = splat(v148 as u32); i6fda181baa576b4a(cx, fp.wrapping_add(9728), v140[0], v140[1], a0[0], a0[1], a0[2], a0[3], c0[0], c0[1], a3[0], a3[1], c1[0], c1[1]) };
					v150 = (((v35 as u64)) as *const u32).read_unaligned();
					v151 = a1.wrapping_add(44u64);
					v152 = (((v151 as u64)) as *const u32).read_unaligned();
					v153 = i2451bde5b56a4ba3(cx, fp.wrapping_add(16896), v140[0], v140[1], a0[0], a0[1], a0[2], a0[3], v150, v152, v149[0], v149[1], v149[2], v149[3]);
					v155 = and_r(cne_r(v153, splat(4294967295u32 as u32)), splat(1));
					v156 = (fp as u64).wrapping_add(7172);
					v157 = (((v156 as u64)) as *const u32).read_unaligned();
					v158 = (((v151 as u64)) as *const u32).read_unaligned();
					v159 = i2451bde5b56a4ba3(cx, fp.wrapping_add(16896), v140[0], v140[1], a0[0], a0[1], a0[2], a0[3], v157, v158, v149[0], v149[1], v149[2], v149[3]);
					v161 = and_r(cne_r(v159, splat(4294967295u32 as u32)), splat(1));
					v163 = ceq_r(v161, v155);
					v164 = and_r(v140, v163);
					v165 = bsl_r(v164, splat((0i64 as i32) as u32), v138);
					v166 = orr_r(v139, v164);
					v167 = bic_r(v140, v166);
					v169 = cne_r(v161, splat(v52 as u32));
					v170 = bic_r(v167, v169);
					v172 = bsl_r(v167, bsl_r(v170, splat((-1i64 as i32) as u32), splat((1i64 as i32) as u32)), v165);
					v100 = v172;
					break 'b11;
				} else {
					v100 = v138;
					break 'b11;
				}
			} else {
				v100 = v108;
				break 'b11;
			}
		} else {
			v100 = v70;
			break 'b11;
		}
	}
	return v100;
}

