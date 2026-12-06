//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, improper_ctypes_definitions, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use rerail_ukl_lanes::x86::avx512::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::x86::avx512_w16::*;
use super::shared::*;

/// `ch_lower`, called.
#[inline(never)]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ibabe48e995e7d923(cx: &Cx, fp: *mut u8, k: R<1>, a0: R<2>, a1: R<2>, a2: R<1>, a3: R<1>, a4: R<1>, a5: R<2>, a6: R<1>, a7: bool) -> R<1> {
	let mut v25: R<1>;
	let mut v34: R<1>;
	let mut v36: u32;
	let mut v55: u64;
	let mut v57: R<1>;
	let mut v58: R<1>;
	let mut v59: u64;
	let mut v61: R<1>;
	let mut v62: R<1>;
	let mut v63: R<1>;
	let mut v64: u64;
	let mut v66: R<1>;
	let mut v67: R<1>;
	let mut v68: R<1>;
	let mut v69: bool;
	let mut v71: R<2>;
	let mut v72: R<1>;
	let mut v74: R<1>;
	let mut v75: R<1>;
	let mut v76: R<1>;
	let mut v77: bool;
	let mut v79: R<1>;
	let mut v81: R<1>;
	let mut v83: R<2>;
	let mut v84: R<2>;
	let mut v85: R<2>;
	let mut v86: R<2>;
	let mut v87: R<1>;
	let mut v88: R<1>;
	let mut v89: R<2>;
	let mut v90: R<1>;
	let mut v91: R<1>;
	let mut v93: R<1>;
	let mut v94: R<2>;
	let mut v96: R<1>;
	let mut v97: R<2>;
	let mut v99: R<1>;
	let mut v100: R<2>;
	let mut v103: R<1>;
	let mut v104: u32;
	let mut v105: R<1>;
	let mut v106: R<1>;
	let mut v107: bool;
	let mut v150: R<1>;
	let mut v151: R<1>;
	let mut v152: bool;
	let mut v109: R<1>;
	let mut v110: R<1>;
	let mut v155: R<1>;
	let mut v156: R<2>;
	let mut v157: R<1>;
	let mut v159: R<1>;
	let mut v160: R<1>;
	let mut v161: bool;
	let mut v111: R<2>;
	let mut v112: R<1>;
	let mut v113: R<1>;
	let mut v114: R<1>;
	let mut v115: R<1>;
	let mut v116: R<1>;
	let mut v117: R<1>;
	let mut v118: R<2>;
	let mut v119: R<1>;
	let mut v122: R<1>;
	let mut v125: R<2>;
	let mut v130: R<2>;
	let mut v135: R<2>;
	let mut v136: R<1>;
	let mut v140: R<2>;
	let mut v141: R<2>;
	let mut v142: R<1>;
	let mut v144: R<1>;
	let mut v145: R<1>;
	let mut v146: R<1>;
	let mut v147: bool;
	let mut v165: R<1>;
	let mut v166: R<2>;
	let mut v167: R<1>;
	let mut v168: R<1>;
	let mut v169: R<1>;
	let mut v170: R<1>;
	let mut v171: R<1>;
	let mut v174: R<1>;
	let mut v175: R<1>;
	let mut v176: R<1>;
	let mut v179: R<1>;
	let mut v180: R<1>;
	let mut v187: R<1>;
	let mut v188: u32;
	let mut v189: R<1>;
	let mut v191: R<1>;
	let mut v192: R<1>;
	let mut v193: bool;
	let mut v196: R<1>;
	let mut v181: R<1>;
	let mut v182: bool;
	let mut v258: R<1>;
	let mut v259: R<2>;
	let mut v261: R<1>;
	let mut v264: R<1>;
	let mut v202: R<1>;
	let mut v203: R<1>;
	let mut v204: R<1>;
	let mut v205: R<1>;
	let mut v207: R<1>;
	let mut v208: R<1>;
	let mut v210: R<1>;
	let mut v211: R<1>;
	let mut v212: R<1>;
	let mut v214: R<1>;
	let mut v215: R<1>;
	let mut v217: R<1>;
	let mut v218: R<1>;
	let mut v219: R<1>;
	let mut v221: R<1>;
	let mut v228: R<2>;
	let mut v229: R<1>;
	let mut v235: R<2>;
	let mut v253: R<2>;
	let mut v1521: u64;
	let mut v255: R<1>;
	let mut v256: bool;
	let mut v184: u32;
	let mut v265: R<1>;
	let mut v304: R<1>;
	let mut v305: u32;
	let mut v306: R<1>;
	let mut v307: R<1>;
	let mut v308: R<1>;
	let mut v297: R<1>;
	let mut v298: R<1>;
	let mut v299: R<1>;
	let mut v300: R<1>;
	let mut v309: bool;
	let mut v301: R<1>;
	let mut v302: bool;
	let mut v318: R<1>;
	let mut v319: R<1>;
	let mut v320: bool;
	let mut v311: R<1>;
	let mut v312: R<1>;
	let mut v313: R<1>;
	let mut v431: R<1>;
	let mut v432: u32;
	let mut v433: R<2>;
	let mut v434: R<1>;
	let mut v435: R<1>;
	let mut v436: R<1>;
	let mut v437: R<1>;
	let mut v438: R<1>;
	let mut v439: R<1>;
	let mut v323: R<2>;
	let mut v324: R<1>;
	let mut v326: u32;
	let mut v330: R<2>;
	let mut v333: R<1>;
	let mut v334: R<1>;
	let mut v335: R<1>;
	let mut v336: bool;
	let mut v314: R<1>;
	let mut v315: bool;
	let mut v440: bool;
	let mut v339: R<2>;
	let mut v340: R<1>;
	let mut v342: R<1>;
	let mut v343: R<1>;
	let mut v344: R<1>;
	let mut v345: R<1>;
	let mut v351: R<1>;
	let mut v352: R<1>;
	let mut v353: bool;
	let mut v356: R<1>;
	let mut v357: R<1>;
	let mut v424: R<1>;
	let mut v426: R<1>;
	let mut v449: R<1>;
	let mut v450: R<1>;
	let mut v451: bool;
	let mut v442: R<1>;
	let mut v443: R<1>;
	let mut v444: R<1>;
	let mut v374: R<1>;
	let mut v359: R<1>;
	let mut v360: R<1>;
	let mut v361: R<1>;
	let mut v362: R<1>;
	let mut v363: R<1>;
	let mut v365: R<1>;
	let mut v366: R<1>;
	let mut v367: R<1>;
	let mut v368: R<1>;
	let mut v369: R<1>;
	let mut v370: bool;
	let mut v454: bool;
	let mut v445: R<1>;
	let mut v446: bool;
	let mut v377: R<1>;
	let mut v380: R<1>;
	let mut v381: R<1>;
	let mut v384: R<1>;
	let mut v396: R<2>;
	let mut v397: R<2>;
	let mut v404: R<2>;
	let mut v405: R<2>;
	let mut v412: R<1>;
	let mut v458: R<1>;
	let mut v461: R<1>;
	let mut v1296: R<1>;
	let mut v1297: bool;
	let mut v462: R<1>;
	let mut v463: R<1>;
	let mut v464: R<1>;
	let mut v465: R<1>;
	let mut v466: bool;
	let mut v1347: R<1>;
	let mut v1349: R<1>;
	let mut v1350: R<1>;
	let mut v1353: R<1>;
	let mut v1354: R<1>;
	let mut v414: u32;
	let mut v468: bool;
	let mut v471: R<1>;
	let mut v1355: R<1>;
	let mut v1356: bool;
	let mut v492: R<1>;
	let mut v490: R<1>;
	let mut v475: R<2>;
	let mut v476: R<1>;
	let mut v477: R<2>;
	let mut v1519: u64;
	let mut v478: R<2>;
	let mut v1520: u64;
	let mut v480: R<2>;
	let mut v481: R<2>;
	let mut v482: R<1>;
	let mut v484: R<1>;
	let mut v485: R<1>;
	let mut v486: bool;
	let mut v1379: R<2>;
	let mut v1402: R<1>;
	let mut v1403: u32;
	let mut v1404: R<1>;
	let mut v1405: R<1>;
	let mut v1406: R<1>;
	let mut v493: R<1>;
	let mut v495: R<1>;
	let mut v496: u32;
	let mut v497: R<1>;
	let mut v685: R<2>;
	let mut v1522: u64;
	let mut v687: R<1>;
	let mut v689: R<1>;
	let mut v690: R<1>;
	let mut v691: R<1>;
	let mut v692: R<1>;
	let mut v693: R<1>;
	let mut v694: R<1>;
	let mut v695: R<1>;
	let mut v698: R<1>;
	let mut v699: R<1>;
	let mut v700: R<1>;
	let mut v701: R<1>;
	let mut v1407: bool;
	let mut v498: bool;
	let mut v702: R<1>;
	let mut v703: R<1>;
	let mut v704: bool;
	let mut v1416: R<1>;
	let mut v1417: R<1>;
	let mut v1418: bool;
	let mut v1409: R<1>;
	let mut v1410: R<1>;
	let mut v1411: R<1>;
	let mut v507: R<1>;
	let mut v511: R<1>;
	let mut v512: R<1>;
	let mut v513: bool;
	let mut v500: R<1>;
	let mut v708: R<1>;
	let mut v709: R<1>;
	let mut v710: R<1>;
	let mut v711: R<1>;
	let mut v712: R<1>;
	let mut v713: R<1>;
	let mut v1421: R<2>;
	let mut v1422: R<1>;
	let mut v1423: R<1>;
	let mut v1425: R<1>;
	let mut v1427: R<1>;
	let mut v1428: R<1>;
	let mut v1429: R<1>;
	let mut v1430: bool;
	let mut v1412: R<1>;
	let mut v1413: bool;
	let mut v516: u64;
	let mut v519: R<1>;
	let mut v520: R<1>;
	let mut v521: R<1>;
	let mut v522: bool;
	let mut v501: R<1>;
	let mut v503: R<1>;
	let mut v504: R<1>;
	let mut v505: bool;
	let mut v718: R<1>;
	let mut v721: R<1>;
	let mut v714: R<1>;
	let mut v715: bool;
	let mut v1433: R<2>;
	let mut v1434: R<1>;
	let mut v1436: R<1>;
	let mut v1437: R<1>;
	let mut v1438: R<1>;
	let mut v1439: R<1>;
	let mut v1440: R<1>;
	let mut v1441: R<1>;
	let mut v1447: R<1>;
	let mut v1448: R<1>;
	let mut v1451: R<1>;
	let mut v1452: R<1>;
	let mut v1453: R<1>;
	let mut v1454: R<1>;
	let mut v1514: R<1>;
	let mut v1516: R<1>;
	let mut v525: R<1>;
	let mut v526: R<1>;
	let mut v529: R<1>;
	let mut v541: R<1>;
	let mut v542: u32;
	let mut v543: R<1>;
	let mut v722: R<1>;
	let mut v723: R<1>;
	let mut v725: R<1>;
	let mut v726: R<1>;
	let mut v727: R<1>;
	let mut v728: R<1>;
	let mut v730: R<1>;
	let mut v731: R<1>;
	let mut v734: R<1>;
	let mut v736: R<1>;
	let mut v737: u32;
	let mut v738: R<1>;
	let mut v739: R<1>;
	let mut v740: R<1>;
	let mut v741: R<1>;
	let mut v742: R<1>;
	let mut v1293: u32;
	let mut v1456: R<1>;
	let mut v1457: R<1>;
	let mut v1458: R<1>;
	let mut v1459: R<1>;
	let mut v1460: R<1>;
	let mut v1462: R<1>;
	let mut v1463: R<1>;
	let mut v1464: R<1>;
	let mut v1465: R<1>;
	let mut v1466: R<1>;
	let mut v1467: bool;
	let mut v530: R<1>;
	let mut v531: R<1>;
	let mut v532: R<1>;
	let mut v533: R<1>;
	let mut v534: bool;
	let mut v544: bool;
	let mut v743: bool;
	let mut v1471: R<1>;
	let mut v1487: R<2>;
	let mut v1488: R<2>;
	let mut v1495: R<2>;
	let mut v1496: R<2>;
	let mut v1503: R<1>;
	let mut v536: u32;
	let mut v549: R<1>;
	let mut v552: R<1>;
	let mut v553: R<1>;
	let mut v554: bool;
	let mut v546: R<1>;
	let mut v754: R<1>;
	let mut v755: R<1>;
	let mut v756: bool;
	let mut v745: R<1>;
	let mut v746: R<1>;
	let mut v747: R<1>;
	let mut v748: R<1>;
	let mut v749: R<1>;
	let mut v557: u64;
	let mut v560: R<1>;
	let mut v561: R<1>;
	let mut v562: R<1>;
	let mut v563: bool;
	let mut v547: R<1>;
	let mut v581: R<1>;
	let mut v582: u32;
	let mut v583: R<1>;
	let mut v759: R<2>;
	let mut v760: R<1>;
	let mut v762: R<1>;
	let mut v763: R<1>;
	let mut v764: R<1>;
	let mut v765: R<1>;
	let mut v766: R<1>;
	let mut v767: bool;
	let mut v750: R<1>;
	let mut v751: bool;
	let mut v1505: u32;
	let mut v566: R<1>;
	let mut v568: R<1>;
	let mut v571: R<1>;
	let mut v584: bool;
	let mut v770: R<1>;
	let mut v771: R<1>;
	let mut v772: R<1>;
	let mut v773: bool;
	let mut v776: R<1>;
	let mut v777: R<1>;
	let mut v797: R<1>;
	let mut v798: R<1>;
	let mut v799: bool;
	let mut v572: R<1>;
	let mut v573: R<1>;
	let mut v574: R<1>;
	let mut v575: R<1>;
	let mut v576: bool;
	let mut v588: R<1>;
	let mut v591: R<1>;
	let mut v592: R<1>;
	let mut v593: bool;
	let mut v586: R<1>;
	let mut v779: R<2>;
	let mut v780: R<1>;
	let mut v782: R<1>;
	let mut v785: R<1>;
	let mut v802: R<1>;
	let mut v803: R<1>;
	let mut v806: R<1>;
	let mut v578: u32;
	let mut v596: u64;
	let mut v600: R<1>;
	let mut v601: R<1>;
	let mut v602: R<1>;
	let mut v603: R<1>;
	let mut v604: bool;
	let mut v786: R<1>;
	let mut v787: R<1>;
	let mut v788: R<1>;
	let mut v790: R<1>;
	let mut v791: R<1>;
	let mut v792: R<1>;
	let mut v794: u32;
	let mut v807: R<1>;
	let mut v808: bool;
	let mut v607: u32;
	let mut v610: R<1>;
	let mut v611: R<1>;
	let mut v614: R<1>;
	let mut v817: R<1>;
	let mut v818: u32;
	let mut v819: R<1>;
	let mut v812: R<1>;
	let mut v813: R<1>;
	let mut v814: R<1>;
	let mut v815: R<1>;
	let mut v615: R<1>;
	let mut v616: R<1>;
	let mut v617: bool;
	let mut v820: bool;
	let mut v621: R<1>;
	let mut v622: u32;
	let mut v623: R<1>;
	let mut v841: bool;
	let mut v822: R<1>;
	let mut v883: R<1>;
	let mut v884: R<1>;
	let mut v885: R<1>;
	let mut v888: R<1>;
	let mut v889: R<1>;
	let mut v890: R<1>;
	let mut v891: R<1>;
	let mut v892: R<1>;
	let mut v893: R<1>;
	let mut v894: R<1>;
	let mut v896: R<1>;
	let mut v898: R<1>;
	let mut v899: R<1>;
	let mut v901: R<1>;
	let mut v902: R<1>;
	let mut v903: bool;
	let mut v906: R<1>;
	let mut v907: R<1>;
	let mut v908: R<1>;
	let mut v909: R<1>;
	let mut v910: R<1>;
	let mut v624: bool;
	let mut v845: R<1>;
	let mut v848: R<1>;
	let mut v823: R<1>;
	let mut v825: R<1>;
	let mut v826: R<1>;
	let mut v827: R<1>;
	let mut v828: R<1>;
	let mut v829: R<1>;
	let mut v830: R<1>;
	let mut v832: R<1>;
	let mut v833: R<1>;
	let mut v834: R<1>;
	let mut v835: R<1>;
	let mut v836: R<1>;
	let mut v837: R<1>;
	let mut v838: R<1>;
	let mut v839: R<1>;
	let mut v915: R<1>;
	let mut v918: R<1>;
	let mut v919: R<1>;
	let mut v920: R<1>;
	let mut v921: bool;
	let mut v911: R<1>;
	let mut v912: R<1>;
	let mut v913: bool;
	let mut v633: bool;
	let mut v626: R<1>;
	let mut v849: R<1>;
	let mut v850: R<1>;
	let mut v851: bool;
	let mut v924: R<1>;
	let mut v925: R<1>;
	let mut v926: bool;
	let mut v929: R<1>;
	let mut v959: R<1>;
	let mut v962: R<1>;
	let mut v963: R<1>;
	let mut v964: bool;
	let mut v637: R<1>;
	let mut v640: R<1>;
	let mut v627: R<1>;
	let mut v629: R<1>;
	let mut v630: R<1>;
	let mut v631: R<1>;
	let mut v857: R<2>;
	let mut v858: R<1>;
	let mut v860: R<1>;
	let mut v861: R<1>;
	let mut v862: R<1>;
	let mut v863: bool;
	let mut v943: R<1>;
	let mut v944: R<1>;
	let mut v945: R<1>;
	let mut v946: bool;
	let mut v949: R<1>;
	let mut v932: R<1>;
	let mut v933: R<1>;
	let mut v934: R<1>;
	let mut v935: R<1>;
	let mut v938: R<1>;
	let mut v939: R<1>;
	let mut v941: R<1>;
	let mut v968: R<1>;
	let mut v969: R<1>;
	let mut v970: bool;
	let mut v973: R<1>;
	let mut v974: R<1>;
	let mut v641: R<1>;
	let mut v642: R<1>;
	let mut v643: bool;
	let mut v866: R<1>;
	let mut v869: R<1>;
	let mut v872: R<1>;
	let mut v952: R<1>;
	let mut v953: R<1>;
	let mut v956: R<1>;
	let mut v950: R<1>;
	let mut v982: R<1>;
	let mut v983: R<1>;
	let mut v985: R<1>;
	let mut v986: R<1>;
	let mut v988: R<1>;
	let mut v989: R<1>;
	let mut v993: R<1>;
	let mut v996: R<1>;
	let mut v975: R<1>;
	let mut v977: R<1>;
	let mut v978: R<1>;
	let mut v979: bool;
	let mut v648: R<1>;
	let mut v649: R<1>;
	let mut v650: R<1>;
	let mut v655: R<1>;
	let mut v656: R<1>;
	let mut v657: R<1>;
	let mut v658: bool;
	let mut v873: R<1>;
	let mut v874: R<1>;
	let mut v875: R<1>;
	let mut v876: R<1>;
	let mut v877: bool;
	let mut v957: R<1>;
	let mut v998: R<1>;
	let mut v999: R<1>;
	let mut v1000: bool;
	let mut v1084: R<1>;
	let mut v1085: R<1>;
	let mut v1088: R<1>;
	let mut v661: R<1>;
	let mut v662: R<1>;
	let mut v665: R<1>;
	let mut v879: u32;
	let mut v1002: R<2>;
	let mut v1003: R<1>;
	let mut v1005: R<1>;
	let mut v1006: R<1>;
	let mut v1007: bool;
	let mut v1010: R<1>;
	let mut v1089: R<1>;
	let mut v1099: R<2>;
	let mut v1112: R<2>;
	let mut v1113: R<2>;
	let mut v1120: R<2>;
	let mut v1121: R<2>;
	let mut v1131: R<1>;
	let mut v1132: u32;
	let mut v1133: R<1>;
	let mut v666: R<1>;
	let mut v667: R<1>;
	let mut v668: bool;
	let mut v1017: R<2>;
	let mut v1018: R<1>;
	let mut v1020: R<1>;
	let mut v1021: R<1>;
	let mut v1022: bool;
	let mut v1012: R<1>;
	let mut v1013: R<1>;
	let mut v1014: R<1>;
	let mut v1015: bool;
	let mut v1134: bool;
	let mut v670: R<1>;
	let mut v672: R<1>;
	let mut v675: R<1>;
	let mut v1030: R<1>;
	let mut v1032: R<1>;
	let mut v1033: R<1>;
	let mut v1034: R<1>;
	let mut v1035: R<1>;
	let mut v1036: bool;
	let mut v1063: R<1>;
	let mut v1066: R<1>;
	let mut v1174: R<1>;
	let mut v1175: R<1>;
	let mut v1176: bool;
	let mut v1136: R<1>;
	let mut v676: R<1>;
	let mut v677: R<1>;
	let mut v678: R<1>;
	let mut v679: R<1>;
	let mut v680: bool;
	let mut v1040: R<1>;
	let mut v1042: R<1>;
	let mut v1043: R<1>;
	let mut v1045: R<1>;
	let mut v1046: R<1>;
	let mut v1048: R<1>;
	let mut v1049: R<1>;
	let mut v1054: R<1>;
	let mut v1057: R<1>;
	let mut v1071: R<1>;
	let mut v1072: R<1>;
	let mut v1073: R<1>;
	let mut v1074: R<1>;
	let mut v1075: R<1>;
	let mut v1076: R<1>;
	let mut v1077: R<1>;
	let mut v1179: R<2>;
	let mut v1180: R<1>;
	let mut v1181: R<1>;
	let mut v1183: R<1>;
	let mut v1187: R<2>;
	let mut v1190: R<1>;
	let mut v1191: R<1>;
	let mut v1192: bool;
	let mut v1138: R<1>;
	let mut v1143: R<2>;
	let mut v1145: R<1>;
	let mut v1147: R<1>;
	let mut v1149: R<1>;
	let mut v1153: R<1>;
	let mut v1154: R<1>;
	let mut v1167: R<1>;
	let mut v1169: R<1>;
	let mut v1170: R<1>;
	let mut v1171: R<1>;
	let mut v682: u32;
	let mut v1058: R<1>;
	let mut v1059: R<1>;
	let mut v1060: R<1>;
	let mut v1195: R<2>;
	let mut v1196: R<1>;
	let mut v1197: R<1>;
	let mut v1200: R<1>;
	let mut v1201: R<1>;
	let mut v1202: R<1>;
	let mut v1203: R<1>;
	let mut v1208: R<2>;
	let mut v1209: R<1>;
	let mut v1210: R<1>;
	let mut v1211: bool;
	let mut v1214: R<1>;
	let mut v1215: R<1>;
	let mut v1254: R<1>;
	let mut v1255: R<1>;
	let mut v1256: R<1>;
	let mut v1257: R<1>;
	let mut v1258: R<1>;
	let mut v1259: R<1>;
	let mut v1260: bool;
	let mut v1216: R<1>;
	let mut v1218: R<1>;
	let mut v1221: R<1>;
	let mut v1222: R<1>;
	let mut v1225: R<1>;
	let mut v1237: R<2>;
	let mut v1238: R<2>;
	let mut v1245: R<2>;
	let mut v1246: R<2>;
	let mut v1251: R<1>;
	let mut v1252: bool;
	let mut v1264: R<1>;
	let mut v1267: R<1>;
	let mut v1268: R<1>;
	let mut v1269: R<1>;
	let mut v1270: bool;
	let mut v1290: u32;
	let mut v1273: R<1>;
	let mut v1276: R<1>;
	let mut v1277: bool;
	let mut v1280: R<1>;
	let mut v1281: R<1>;
	let mut v1284: R<1>;
	let mut v1287: R<1>;
	'b5: {
		v25 = k;
		v34 = R([vdupq_n_u32(0); 1]);
		v36 = 0u32;
		v55 = (l64(a0)[first(&v25) & 15] as u64);
		v57 = eq64(a0, splat64(v55 as u64));
		v58 = bic_r(v25, v57);
		v59 = (l64(a1)[first(&v25) & 15] as u64);
		v61 = eq64(a1, splat64(v59 as u64));
		v62 = bic_r(v25, v61);
		v63 = orr_r(v58, v62);
		v64 = (l64(a5)[first(&v25) & 15] as u64);
		v66 = eq64(a5, splat64(v64 as u64));
		v67 = bic_r(v25, v66);
		v68 = orr_r(v63, v67);
		v69 = any(&v68);
		if v69 {
			v71 = fla((fp as u64).wrapping_add(8704), 56);
			v72 = i6adcd202233fc34b(cx, fp.wrapping_add(23040), v25, a0, a1, a2, a3, v71);
			v74 = ceq_r(v72, R([vdupq_n_u32(0); 1]));
			v75 = and_r(v25, v74);
			v76 = bic_r(v25, v75);
			v77 = any(&v76);
			if v77 {
				v83 = ld_u64(((fp as u64).wrapping_add(8704)) as *const u8, iota(0), 56);
				v84 = fla((fp as u64).wrapping_add(8712), 56);
				v85 = ld_u64(((fp as u64).wrapping_add(8712)) as *const u8, iota(0), 56);
				v86 = fla((fp as u64).wrapping_add(8752), 56);
				v87 = ld_u32(((fp as u64).wrapping_add(8752)) as *const u8, iota(0), 56);
				v88 = i806bd75d1122164d(cx, fp.wrapping_add(23040), v76, a0, a1, v83, v85);
				v89 = i5974ebbf63d0bde3(cx, fp.wrapping_add(23040), v76, a1, v71);
				v90 = i6b2021ce99007435(cx, fp.wrapping_add(23040), v76, a0, a1, v71);
				v91 = i8add987f0923d654(cx, fp.wrapping_add(23040), v76, a1, v71);
				v93 = lda_u32(add64(a1, splat64(424u64 as u64)), v76);
				v94 = cat_w(v93, R([vdupq_n_u32(0); 1]));
				v96 = lda_u32(add64(a1, splat64(420u64 as u64)), v76);
				v97 = cat_w(v96, R([vdupq_n_u32(0); 1]));
				v99 = lda_u32(add64(a1, splat64(428u64 as u64)), v76);
				v100 = cat_w(v99, R([vdupq_n_u32(0); 1]));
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
									v155 = ic4e2afcd610b2320(cx, fp.wrapping_add(23040), v151, a0, a1, v71, splat(v104 as u32));
									v156 = i292e9d7bfdd0d1f0(cx, fp.wrapping_add(23040), v151, a0, a1, v71, v155);
									v157 = if24a622e0ef0d173(cx, fp.wrapping_add(23040), v151, a1, v156);
									v159 = ceq_r(v157, R([vdupq_n_u32(0); 1]));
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
						v114 = ceq_r(v88, R([vdupq_n_u32(0); 1]));
						v115 = and_r(v113, v114);
						v116 = v115;
						v117 = and_r(v76, v116);
						v118 = fla((fp as u64).wrapping_add(8748), 56);
						v119 = ld_u32(((fp as u64).wrapping_add(8748)) as *const u8, iota(0), 56);
						v122 = and_r(v115, ceq_r(v119, add_r(v109, splat(1u32 as u32))));
						v125 = add64(a1, cat_w(add_r(a4, splat(0u32 as u32)), R([vdupq_n_u32(0); 1])));
						sta_u32_o(v125, v76, (lo::<1, 2>(v83)));
						v130 = add64(a1, cat_w(add_r(a4, splat(4u32 as u32)), R([vdupq_n_u32(0); 1])));
						sta_u32_o(v130, v76, (lo::<1, 2>(v85)));
						v135 = add64(a1, cat_w(add_r(a4, splat(8u32 as u32)), R([vdupq_n_u32(0); 1])));
						v136 = lo::<1, 2>(v89);
						sta_u32_o(v135, v76, v136);
						v140 = add64(a1, cat_w(add_r(a4, splat(12u32 as u32)), R([vdupq_n_u32(0); 1])));
						v141 = add64(a0, splat64(204u64 as u64));
						v142 = lda_u32(v141, v76);
						v144 = ceq_r(v142, splat(4294967295u32 as u32));
						v145 = and_r(v76, v144);
						v146 = bic_r(v76, v145);
						v147 = any(&v146);
						if v147 {
							'b22: {
								v187 = lda_u32(v141, v146);
								v188 = (words1(v187)[first(&v146) & 15] as u32);
								v189 = i81554f0ea2b19ac1(cx, fp.wrapping_add(31232), v146, a0, v188, 0u32, v83);
								v191 = ceq_r(v189, splat(4294967295u32 as u32));
								v192 = bic_r(v146, v191);
								v193 = any(&v192);
								if v193 {
									v258 = lda_u32(v141, v192);
									v259 = i619b1e4c01709e64(cx, fp.wrapping_add(31232), v192, a0, v258, v189, splat(1u32 as u32));
									v261 = bsl_r(v192, (lo::<1, 2>(v259)), splat(4294967295u32 as u32));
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
						sta_u32_o(add64(a1, cat_w(add_r(a4, splat(16u32 as u32)), R([vdupq_n_u32(0); 1]))), v76, v110);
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
						sta_u32_o(add64(a1, cat_w(add_r(a4, splat(20u32 as u32)), R([vdupq_n_u32(0); 1]))), v76, v221);
						v228 = add64(a1, cat_w(add_r(a4, splat(24u32 as u32)), R([vdupq_n_u32(0); 1])));
						v229 = bic_r(v76, v204);
						sta_u32_o(v228, v76, add_r(v87, bsl_r(v229, splat(0u32 as u32), splat(1u32 as u32))));
						v235 = add64(a1, cat_w(add_r(a4, splat(28u32 as u32)), R([vdupq_n_u32(0); 1])));
						sta_u32(v235, v76, splat(0u32 as u32));
						sta_u32_o(add64(a1, cat_w(add_r(a4, splat(32u32 as u32)), R([vdupq_n_u32(0); 1]))), v76, v90);
						sta_u32_o(add64(a1, cat_w(add_r(a4, splat(36u32 as u32)), R([vdupq_n_u32(0); 1]))), v76, a2);
						sta_u32_o(add64(a1, cat_w(add_r(a4, splat(40u32 as u32)), R([vdupq_n_u32(0); 1]))), v76, a3);
						sta_u32_o(add64(a1, cat_w(add_r(a4, splat(44u32 as u32)), R([vdupq_n_u32(0); 1]))), v76, splat(0u32 as u32));
						v253 = fla((fp as u64).wrapping_add(14336), 4);
						v1521 = (fp as u64).wrapping_add(14336);
						{ let v = splat(0u32 as u32); { let o: R<1> = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(14336)).wrapping_add(0) as *const u32).add(16 * r)) }]); let w: R<1> = bsl_r(v76, v, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(14336)).wrapping_add(0) as *mut u32).add(16 * r), w.0[r]); } } }
						v255 = and_r(v76, v204);
						v256 = any(&v255);
						if v256 {
							sta_u32_o(add64(a1, cat_w(add_r(a4, splat(48u32 as u32)), R([vdupq_n_u32(0); 1]))), v255, splat(7u32 as u32));
							sta_u32_o(add64(a1, cat_w(add_r(a4, splat(52u32 as u32)), R([vdupq_n_u32(0); 1]))), v255, v136);
							sta_u32_o(add64(a1, cat_w(add_r(a4, splat(56u32 as u32)), R([vdupq_n_u32(0); 1]))), v255, v90);
							sta_u32_o(add64(a1, cat_w(add_r(a4, splat(60u32 as u32)), R([vdupq_n_u32(0); 1]))), v255, splat(511u32 as u32));
							sta_u32_o(add64(a1, cat_w(add_r(a4, splat(64u32 as u32)), R([vdupq_n_u32(0); 1]))), v255, splat(4294967295u32 as u32));
							sta_u32_o(add64(a1, cat_w(add_r(a4, splat(68u32 as u32)), R([vdupq_n_u32(0); 1]))), v255, splat(4294967295u32 as u32));
							sta_u32_o(add64(a1, cat_w(add_r(a4, splat(72u32 as u32)), R([vdupq_n_u32(0); 1]))), v255, splat(0u32 as u32));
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
												v324 = i590142a7f3d90d06(cx, fp.wrapping_add(23040), v319, a0, a1, v71, v305, v323);
												v326 = 20u32.wrapping_add(4u32.wrapping_mul(v305));
												v330 = add64(a1, cat_w(add_r(a4, splat(4u32.wrapping_mul(v326) as u32)), R([vdupq_n_u32(0); 1])));
												sta_u32(v330, v319, splat(0u32 as u32));
												v333 = ceq_r(v324, splat(1u32 as u32));
												v334 = and_r(v319, v333);
												v335 = bic_r(v319, v333);
												v336 = any(&v334);
												if v336 {
													v339 = ld64n((fp as u64).wrapping_add(15616) as u64);
													v340 = i6a8c9787362dcf76(cx, fp.wrapping_add(23040), v334, a1, a4, splat(v326 as u32), v339);
													v342 = cne_r(v340, splat(4294967295u32 as u32));
													v343 = and_r(v334, v342);
													v344 = bic_r(v334, v342);
													v345 = bsl_r(v343, splat(3u32 as u32), v324);
													v351 = lda_u32(add64(a1, cat_w(add_r(a4, mul_r(splat(4u32 as u32), add_r(v340, splat(1u32 as u32)))), R([vdupq_n_u32(0); 1]))), v343);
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
													sta_u32(add64(a1, cat_w(add_r(a4, splat(4u32.wrapping_mul(v326.wrapping_add(1u32)) as u32)), R([vdupq_n_u32(0); 1]))), v369, v357);
													v396 = add64(a1, cat_w(add_r(a4, splat(4u32.wrapping_mul(v326.wrapping_add(2u32)) as u32)), R([vdupq_n_u32(0); 1])));
													v397 = ld64n((fp as u64).wrapping_add(15616) as u64);
													sta_u32(v396, v369, (lo::<1, 2>(v397)));
													v404 = add64(a1, cat_w(add_r(a4, splat(4u32.wrapping_mul(v326.wrapping_add(3u32)) as u32)), R([vdupq_n_u32(0); 1])));
													v405 = ld64n((fp as u64).wrapping_add(15616) as u64);
													sta_u32(v404, v369, (lo::<1, 2>(shr64(v405, (32u64 as u32) % 64))));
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
									sta_u32_o(add64(a1, cat_w(add_r(a4, splat(76u32 as u32)), R([vdupq_n_u32(0); 1]))), v314, v312);
									v424 = bsl_r(v314, add_r(splat(12u32 as u32), add_r(splat(8u32 as u32), mul_r(splat(4u32 as u32), v90))), splat(12u32 as u32));
									{ let v = splat(1u32 as u32); { let o: R<1> = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(14336)).wrapping_add(0) as *const u32).add(16 * r)) }]); let w: R<1> = bsl_r(v314, v, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(14336)).wrapping_add(0) as *mut u32).add(16 * r), w.0[r]); } } }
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
																		v525 = i09faae8df51dbf12(cx, fp.wrapping_add(23040), v521, a0, a1, v71, a4, v434, v496, v88, v122, v89);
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
																				v566 = i4e81318edeb353d4(cx, fp.wrapping_add(23040), v562, a0, a1, v71, splat(v542 as u32), v433, a4, v434);
																				v568 = bsl_r(v562, ceq_r(v566, R([vdupq_n_u32(0); 1])), v560);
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
																		v610 = if3fdfb00a3121494(cx, fp.wrapping_add(23040), v547, a0, a1, v71, v586);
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
																						v648 = lda_u8(add64(a5, cat_w(add_r(a6, splat(v622 as u32)), R([vdupq_n_u32(0); 1]))), v642);
																						v649 = v648;
																						v650 = clt_r(v649, v87);
																						v655 = and_r(v650, eq64(and_r(shrv64(v433, and_r(lo::<1, 2>(cat_w(v648, R([vdupq_n_u32(0); 1]))), splat(63))), splat64(1u64 as u64)), splat64(0u64 as u64)));
																						v656 = v655;
																						v657 = and_r(v642, v656);
																						v658 = any(&v657);
																						if v658 {
																							v661 = if3fdfb00a3121494(cx, fp.wrapping_add(23040), v657, a0, a1, v71, v649);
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
																							v670 = i4e81318edeb353d4(cx, fp.wrapping_add(23040), v667, a0, a1, v71, v649, v433, a4, v434);
																							v672 = bsl_r(v667, ceq_r(v670, R([vdupq_n_u32(0); 1])), v665);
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
											v475 = bsl_w(v450, orr_r(v433, shlv64(splat64(1u64 as u64), and_r(lo::<1, 2>(cat_w(v471, R([vdupq_n_u32(0); 1]))), splat(63)))), v433);
											v476 = ic4e2afcd610b2320(cx, fp.wrapping_add(23040), v450, a0, a1, v71, v471);
											v477 = fla((fp as u64).wrapping_add(15872), 4);
											v1519 = (fp as u64).wrapping_add(15872);
											v478 = fla((fp as u64).wrapping_add(16128), 4);
											v1520 = (fp as u64).wrapping_add(16128);
											ib0ce18a08f88396f(cx, fp.wrapping_add(23040), v450, a0, a1, v71, v476, v1519, v1520);
											v480 = i292e9d7bfdd0d1f0(cx, fp.wrapping_add(23040), v450, a0, a1, v71, v476);
											v481 = ibf40feb01c3e5589(cx, fp.wrapping_add(23040), v450, a0, a1, v71, v476);
											v482 = i86f14189abf08a59(cx, fp.wrapping_add(23040), v450, a0, a1, v71, v476);
											v484 = eq64(v480, v100);
											v485 = and_r(v450, v484);
											v486 = any(&v485);
											if v486 {
												v685 = fla((fp as u64).wrapping_add(17152), 4);
												v1522 = (fp as u64).wrapping_add(17152);
												{ let v = v434; { let o: R<1> = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(17152)).wrapping_add(0) as *const u32).add(16 * r)) }]); let w: R<1> = bsl_r(v485, v, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(17152)).wrapping_add(0) as *mut u32).add(16 * r), w.0[r]); } } }
												v687 = id27c1faf48a05b28(cx, fp.wrapping_add(23040), v485, a0, a1, a4, v434, v83, v85, v476, v1521, v1522);
												v689 = cne_r(v687, splat(0u32 as u32));
												v690 = and_r(v485, v689);
												v691 = bsl_r(v690, v687, v436);
												v692 = orr_r(v435, v690);
												v693 = bic_r(v485, v692);
												v694 = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(17152)).wrapping_add(0) as *const u32).add(16 * r)) }]);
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
																	v760 = i9d4f646664c8d86e(cx, fp.wrapping_add(23040), v755, a0, a1, v71, v476, splat(v737 as u32), v759);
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
																				v780 = i6a8c9787362dcf76(cx, fp.wrapping_add(23040), v772, a1, a4, v700, v779);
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
																v802 = ifeb2060a6f9b1ea1(cx, fp.wrapping_add(23040), v798, a1, v481, v482);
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
																					v860 = ne64(cat_w(v858, R([vdupq_n_u32(0); 1])), splat64((0i64 as i64) as u64));
																					v861 = v860;
																					v862 = and_r(v850, v861);
																					v863 = any(&v862);
																					if v863 {
																						v866 = lda_u32(v857, v862);
																						v869 = bsl_r(v862, eq64(cat_w(v866, R([vdupq_n_u32(0); 1])), v481), v860);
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
																v888 = and_r(ceq_r(v721, R([vdupq_n_u32(0); 1])), v747);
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
																		v918 = orr_r(v747, and_r(v915, ceq_r(v122, R([vdupq_n_u32(0); 1]))));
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
																							v952 = i68d19d0693b119d0(cx, fp.wrapping_add(23040), v945, a0, v481);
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
																			v1003 = i9d4f646664c8d86e(cx, fp.wrapping_add(23040), v999, a0, a1, v71, v476, v996, v1002);
																			v1005 = ceq_r(v1003, splat(1u32 as u32));
																			v1006 = and_r(v999, v1005);
																			v1007 = any(&v1006);
																			if v1007 {
																				v1017 = ld64n((fp as u64).wrapping_add(20224) as u64);
																				v1018 = i6a8c9787362dcf76(cx, fp.wrapping_add(23040), v1006, a1, a4, v700, v1017);
																				v1020 = cne_r(v1018, splat(4294967295u32 as u32));
																				v1021 = and_r(v1006, v1020);
																				v1022 = any(&v1021);
																				if v1022 {
																					'b228: {
																						v1030 = lda_u32(add64(a1, cat_w(add_r(a4, mul_r(splat(4u32 as u32), add_r(v1018, splat(1u32 as u32)))), R([vdupq_n_u32(0); 1]))), v1021);
																						v1032 = and_r(R([{ let r = 0usize; vshlq_u32(v1030.0[r], vdupq_n_s32(-(((8u32 as u32) % 32) as i32))) }]), splat(255u32 as u32));
																						v1033 = clt_r(v1032, splat(6u32 as u32));
																						v1034 = v1033;
																						v1035 = and_r(v1021, v1034);
																						v1036 = any(&v1035);
																						if v1036 {
																							v1040 = and_r(R([{ let r = 0usize; vshlq_u32(v1030.0[r], vdupq_n_s32(-(((16u32 as u32) % 32) as i32))) }]), splat(255u32 as u32));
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
																	v1071 = orr_r(ceq_r(and_r(v88, ceq_r(v806, splat(6u32 as u32))), R([vdupq_n_u32(0); 1])), v721);
																	v1072 = and_r(v1014, v1071);
																	v1073 = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(14336)).wrapping_add(0) as *const u32).add(16 * r)) }]);
																	v1074 = bsl_r(v1072, v1073, splat(4294967295u32 as u32));
																	v1075 = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(14336)).wrapping_add(0) as *const u32).add(16 * r)) }]);
																	v1076 = bsl_r(v1072, v1075, v1066);
																	v1077 = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(14336)).wrapping_add(0) as *const u32).add(16 * r)) }]);
																	{ let v = add_r(v1077, splat(1u32 as u32)); { let o: R<1> = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(14336)).wrapping_add(0) as *const u32).add(16 * r)) }]); let w: R<1> = bsl_r(v1072, v, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(14336)).wrapping_add(0) as *mut u32).add(16 * r), w.0[r]); } } }
																	(v973, v974) = (v1074, v1076);
																	break 'b191;
																} else {
																	(v973, v974) = (splat(4294967295u32 as u32), splat(255u32 as u32));
																	break 'b191;
																}
															}
															'b205: {
																v975 = i1baea0bcdcf0f9ca(cx, fp.wrapping_add(23040), v912, a0, a1, v71, v476);
																v977 = ceq_r(v975, splat(4294967295u32 as u32));
																v978 = bic_r(v912, v977);
																v979 = any(&v978);
																if v979 {
																	v1084 = lda_u32(add64(a1, cat_w(add_r(v975, splat(12u32 as u32)), R([vdupq_n_u32(0); 1]))), v978);
																	v1085 = bsl_r(v978, v1084, splat(0u32 as u32));
																	v1088 = v1085;
																	break 'b205;
																} else {
																	v1088 = splat(0u32 as u32);
																	break 'b205;
																}
															}
															v1089 = i8e8b1ab77b21bc35(cx, fp.wrapping_add(23040), v912, a0, a1, v71, v476);
															sta_u32(add64(a1, cat_w(add_r(a4, mul_r(splat(4u32 as u32), v700)), R([vdupq_n_u32(0); 1]))), v912, v907);
															v1099 = add64(a1, cat_w(add_r(a4, mul_r(splat(4u32 as u32), add_r(v700, splat(1u32 as u32)))), R([vdupq_n_u32(0); 1])));
															sta_u32(v1099, v912, (lo::<1, 2>(v481)));
															sta_u32(add64(a1, cat_w(add_r(a4, mul_r(splat(4u32 as u32), add_r(v700, splat(2u32 as u32)))), R([vdupq_n_u32(0); 1]))), v912, v482);
															v1112 = add64(a1, cat_w(add_r(a4, mul_r(splat(4u32 as u32), add_r(v700, splat(4u32 as u32)))), R([vdupq_n_u32(0); 1])));
															v1113 = { let lo: R<1> = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(15872)).wrapping_add(0) as *const u32).add(16 * r)) }]); let hi: R<1> = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(15872)).wrapping_add(128) as *const u32).add(16 * r)) }]); { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = if r < 1 { lo.0[r] } else { hi.0[r - 1] }; r += 1; } R(_o) } };
															sta_u32(v1112, v912, (lo::<1, 2>(v1113)));
															v1120 = add64(a1, cat_w(add_r(a4, mul_r(splat(4u32 as u32), add_r(v700, splat(5u32 as u32)))), R([vdupq_n_u32(0); 1])));
															v1121 = { let lo: R<1> = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(16128)).wrapping_add(0) as *const u32).add(16 * r)) }]); let hi: R<1> = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(16128)).wrapping_add(128) as *const u32).add(16 * r)) }]); { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = if r < 1 { lo.0[r] } else { hi.0[r - 1] }; r += 1; } R(_o) } };
															sta_u32(v1120, v912, (lo::<1, 2>(v1121)));
															sta_u32(add64(a1, cat_w(add_r(a4, mul_r(splat(4u32 as u32), add_r(v700, splat(6u32 as u32)))), R([vdupq_n_u32(0); 1]))), v912, v973);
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
																				v1180 = i9d4f646664c8d86e(cx, fp.wrapping_add(23040), v1175, a0, a1, v71, v476, splat(v1132 as u32), v1179);
																				v1181 = add_r(v700, splat(8u32 as u32));
																				v1183 = add_r(v1181, splat(4u32.wrapping_mul(v1132) as u32));
																				v1187 = add64(a1, cat_w(add_r(a4, mul_r(splat(4u32 as u32), v1183)), R([vdupq_n_u32(0); 1])));
																				sta_u32(v1187, v1175, splat(0u32 as u32));
																				v1190 = ceq_r(v1180, splat(1u32 as u32));
																				v1191 = and_r(v1175, v1190);
																				v1192 = any(&v1191);
																				if v1192 {
																					v1195 = ld64n((fp as u64).wrapping_add(20992) as u64);
																					v1196 = i6a8c9787362dcf76(cx, fp.wrapping_add(23040), v1191, a1, a4, v1183, v1195);
																					v1197 = cne_r(v1196, splat(4294967295u32 as u32));
																					v1200 = and_r(v1197, cge_r(v1196, v700));
																					v1201 = and_r(v1191, v1200);
																					v1202 = bic_r(v1191, v1200);
																					v1203 = bsl_r(v1201, splat(3u32 as u32), v1180);
																					v1208 = add64(a1, cat_w(add_r(a4, mul_r(splat(4u32 as u32), add_r(v1196, splat(1u32 as u32)))), R([vdupq_n_u32(0); 1])));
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
																								v1284 = orr_r(v974, R([{ let r = 0usize; vshlq_u32(bsl_r(v1281, v806, splat(254u32 as u32)).0[r], vdupq_n_s32((((8u32 as u32) % 32) as i32))) }]));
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
																			sta_u32(add64(a1, cat_w(add_r(a4, mul_r(splat(4u32 as u32), add_r(v1183, splat(1u32 as u32)))), R([vdupq_n_u32(0); 1]))), v1175, v1215);
																			v1237 = add64(a1, cat_w(add_r(a4, mul_r(splat(4u32 as u32), add_r(v1183, splat(2u32 as u32)))), R([vdupq_n_u32(0); 1])));
																			v1238 = ld64n((fp as u64).wrapping_add(20992) as u64);
																			sta_u32(v1237, v1175, (lo::<1, 2>(v1238)));
																			v1245 = add64(a1, cat_w(add_r(a4, mul_r(splat(4u32 as u32), add_r(v1183, splat(3u32 as u32)))), R([vdupq_n_u32(0); 1])));
																			v1246 = ld64n((fp as u64).wrapping_add(20992) as u64);
																			sta_u32(v1245, v1175, (lo::<1, 2>(shr64(v1246, (32u64 as u32) % 64))));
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
																v1138 = sub_r(R([{ let r = 0usize; vshlq_u32(splat(1u32 as u32).0[r], vreinterpretq_s32_u32(vandq_u32(v1088.0[r], vdupq_n_u32(31)))) }]), splat(1u32 as u32));
																v1143 = add64(a1, cat_w(add_r(a4, mul_r(splat(4u32 as u32), add_r(v700, splat(3u32 as u32)))), R([vdupq_n_u32(0); 1])));
																v1145 = orr_r(v908, R([{ let r = 0usize; vshlq_u32(v734.0[r], vdupq_n_s32((((8u32 as u32) % 32) as i32))) }]));
																v1147 = orr_r(v1145, R([{ let r = 0usize; vshlq_u32(v909.0[r], vdupq_n_s32((((16u32 as u32) % 32) as i32))) }]));
																v1149 = ceq_r(and_r(v1136, v1138), v1138);
																v1153 = and_r(v1089, orr_r(v1149, ceq_r(v734, splat(2u32 as u32))));
																v1154 = bic_r(v912, v1153);
																sta_u32(v1143, v912, orr_r(v1147, bsl_r(v1154, splat(0u32 as u32), splat(536870912u32 as u32))));
																sta_u32(add64(a1, cat_w(add_r(a4, mul_r(splat(4u32 as u32), add_r(v700, splat(7u32 as u32)))), R([vdupq_n_u32(0); 1]))), v912, v1136);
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
										sta_u32_o(add64(a1, cat_w(add_r(a4, mul_r(splat(4u32 as u32), v443)), R([vdupq_n_u32(0); 1]))), v1296, splat(8u32 as u32));
										sta_u32_o(add64(a1, cat_w(add_r(a4, mul_r(splat(4u32 as u32), add_r(v443, splat(1u32 as u32)))), R([vdupq_n_u32(0); 1]))), v1296, v136);
										sta_u32_o(add64(a1, cat_w(add_r(a4, mul_r(splat(4u32 as u32), add_r(v443, splat(2u32 as u32)))), R([vdupq_n_u32(0); 1]))), v1296, splat(0u32 as u32));
										sta_u32_o(add64(a1, cat_w(add_r(a4, mul_r(splat(4u32 as u32), add_r(v443, splat(3u32 as u32)))), R([vdupq_n_u32(0); 1]))), v1296, splat(255u32 as u32));
										sta_u32_o(add64(a1, cat_w(add_r(a4, mul_r(splat(4u32 as u32), add_r(v443, splat(4u32 as u32)))), R([vdupq_n_u32(0); 1]))), v1296, splat(4294967295u32 as u32));
										sta_u32_o(add64(a1, cat_w(add_r(a4, mul_r(splat(4u32 as u32), add_r(v443, splat(5u32 as u32)))), R([vdupq_n_u32(0); 1]))), v1296, splat(4294967295u32 as u32));
										sta_u32_o(add64(a1, cat_w(add_r(a4, mul_r(splat(4u32 as u32), add_r(v443, splat(6u32 as u32)))), R([vdupq_n_u32(0); 1]))), v1296, splat(4294967295u32 as u32));
										sta_u32_o(add64(a1, cat_w(add_r(a4, mul_r(splat(4u32 as u32), add_r(v443, splat(7u32 as u32)))), R([vdupq_n_u32(0); 1]))), v1296, splat(0u32 as u32));
										v1347 = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(14336)).wrapping_add(0) as *const u32).add(16 * r)) }]);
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
									sta_u32_o(add64(a1, cat_w(add_r(a4, mul_r(splat(4u32 as u32), v443)), R([vdupq_n_u32(0); 1]))), v1355, splat(6u32 as u32));
									sta_u32_o(add64(a1, cat_w(add_r(a4, mul_r(splat(4u32 as u32), add_r(v443, splat(1u32 as u32)))), R([vdupq_n_u32(0); 1]))), v1355, v136);
									sta_u32_o(add64(a1, cat_w(add_r(a4, mul_r(splat(4u32 as u32), add_r(v443, splat(2u32 as u32)))), R([vdupq_n_u32(0); 1]))), v1355, v90);
									v1379 = add64(a1, cat_w(add_r(a4, mul_r(splat(4u32 as u32), add_r(v443, splat(3u32 as u32)))), R([vdupq_n_u32(0); 1])));
									sta_u32_o(v1379, v1355, orr_r(splat(255u32 as u32), v91));
									sta_u32_o(add64(a1, cat_w(add_r(a4, mul_r(splat(4u32 as u32), add_r(v443, splat(4u32 as u32)))), R([vdupq_n_u32(0); 1]))), v1355, splat(4294967295u32 as u32));
									sta_u32_o(add64(a1, cat_w(add_r(a4, mul_r(splat(4u32 as u32), add_r(v443, splat(5u32 as u32)))), R([vdupq_n_u32(0); 1]))), v1355, splat(4294967295u32 as u32));
									sta_u32_o(add64(a1, cat_w(add_r(a4, mul_r(splat(4u32 as u32), add_r(v443, splat(6u32 as u32)))), R([vdupq_n_u32(0); 1]))), v1355, splat(4294967295u32 as u32));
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
														v1422 = i590142a7f3d90d06(cx, fp.wrapping_add(23040), v1417, a0, a1, v71, v1403, v1421);
														v1423 = add_r(v443, splat(8u32 as u32));
														v1425 = add_r(v1423, splat(4u32.wrapping_mul(v1403) as u32));
														v1427 = ceq_r(v1422, splat(1u32 as u32));
														v1428 = and_r(v1417, v1427);
														v1429 = bic_r(v1417, v1427);
														v1430 = any(&v1428);
														if v1430 {
															v1433 = ld64n((fp as u64).wrapping_add(15616) as u64);
															v1434 = i6a8c9787362dcf76(cx, fp.wrapping_add(23040), v1428, a1, a4, v443, v1433);
															v1436 = ceq_r(v1434, splat(4294967295u32 as u32));
															v1437 = and_r(v1428, v1436);
															v1438 = bsl_r(v1437, splat(6u32 as u32), v1404);
															v1439 = orr_r(v1405, v1437);
															v1440 = bic_r(v1428, v1439);
															v1441 = bsl_r(v1440, splat(2u32 as u32), v1422);
															v1447 = lda_u32(add64(a1, cat_w(add_r(a4, mul_r(splat(4u32 as u32), add_r(v1434, splat(1u32 as u32)))), R([vdupq_n_u32(0); 1]))), v1440);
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
															sta_u32(add64(a1, cat_w(add_r(a4, mul_r(splat(4u32 as u32), v1425)), R([vdupq_n_u32(0); 1]))), v1466, v1451);
															sta_u32(add64(a1, cat_w(add_r(a4, mul_r(splat(4u32 as u32), add_r(v1425, splat(1u32 as u32)))), R([vdupq_n_u32(0); 1]))), v1466, v1454);
															v1487 = add64(a1, cat_w(add_r(a4, mul_r(splat(4u32 as u32), add_r(v1425, splat(2u32 as u32)))), R([vdupq_n_u32(0); 1])));
															v1488 = ld64n((fp as u64).wrapping_add(15616) as u64);
															sta_u32(v1487, v1466, (lo::<1, 2>(v1488)));
															v1495 = add64(a1, cat_w(add_r(a4, mul_r(splat(4u32 as u32), add_r(v1425, splat(3u32 as u32)))), R([vdupq_n_u32(0); 1])));
															v1496 = ld64n((fp as u64).wrapping_add(15616) as u64);
															sta_u32(v1495, v1466, (lo::<1, 2>(shr64(v1496, (32u64 as u32) % 64))));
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
											sta_u32_o(add64(a1, cat_w(add_r(a4, mul_r(splat(4u32 as u32), add_r(v443, splat(7u32 as u32)))), R([vdupq_n_u32(0); 1]))), v1412, v1410);
											v1514 = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(14336)).wrapping_add(0) as *const u32).add(16 * r)) }]);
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
			v79 = id22d421a28421ba6(cx, fp.wrapping_add(0), v25, v55, v59, a2, a3, a4, v64, a6, a7);
			v81 = v79;
			break 'b5;
		}
	}
	return v81;
}

/// `sk_vput`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ibadb1400aeb6612e(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: R<1>, a2: u64) -> R<1> {
	let mut v2: R<1>;
	let mut v9: R<1>;
	let mut v10: u64;
	let mut v19: R<1>;
	let mut v20: u64;
	let mut v11: R<1>;
	let mut v13: R<2>;
	let mut v17: bool;
	let mut v21: R<1>;
	let mut v23: R<2>;
	let mut v29: u64;
	'b4: {
		v2 = k;
		if ((a2 >= 128u64)) {
			(v9, v10) = (a1, a2);
			'l3: loop {
				v11 = add_r(v9, splat(1u32 as u32));
				v13 = add64(splat64(a0 as u64), cat_w(v9, R([vdupq_n_u32(0); 1])));
				{ let i = words1(v9); stj_u8(v2, splat(((((v10 | 128u64)) as u8)) as u32), |j| ((0u64.wrapping_add((a0 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
				v17 = any(&v2);
				if v17 {
					v29 = v10.wrapping_shr(7u64 as u32);
					if v17 {
						if ((v29 >= 128u64)) {
							(v9, v10) = (v11, v29);
							continue 'l3;
						} else {
							(v19, v20) = (v11, v29);
							break 'b4;
						}
					} else {
						(v19, v20) = (v11, v29);
						break 'b4;
					}
				} else {
					(v19, v20) = (v11, v10);
					break 'b4;
				}
			}
		} else {
			(v19, v20) = (a1, a2);
			break 'b4;
		}
	}
	v21 = add_r(v19, splat(1u32 as u32));
	v23 = add64(splat64(a0 as u64), cat_w(v19, R([vdupq_n_u32(0); 1])));
	stg_u8_o((0u64.wrapping_add((a0 as u64))) as *mut u8, v19, 1, v2, splat(((v20 as u8)) as u32));
	return v21;
}

/// `ch_fn_swap`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ibb067cae3fe6e640(cx: &Cx, fp: *mut u8, k: R<1>, a0: R<2>, a1: R<1>) -> R<1> {
	let mut v0: R<1>;
	let mut v8: u64;
	let mut v10: R<1>;
	let mut v11: R<1>;
	let mut v12: bool;
	let mut v19: R<1>;
	let mut v22: R<1>;
	let mut v26: R<1>;
	let mut v24: R<1>;
	'b3: {
		v0 = k;
		v8 = (l64(a0)[first(&v0) & 15] as u64);
		v10 = eq64(a0, splat64(v8 as u64));
		v11 = bic_r(v0, v10);
		v12 = any(&v11);
		if v12 {
			v19 = lda_u32_o(add64(a0, cat_w(add_r(add_r(splat(1232u32 as u32), mul_r(splat(16u32 as u32), a1)), splat(4u32 as u32)), R([vdupq_n_u32(0); 1]))), v0);
			v22 = cne_r(and_r(R([{ let r = 0usize; vshlq_u32(v19.0[r], vdupq_n_s32(-(((16u32 as u32) % 32) as i32))) }]), splat(1u32 as u32)), splat(0u32 as u32));
			v26 = v22;
			break 'b3;
		} else {
			v24 = i5a49bd84ab52a558(cx, fp.wrapping_add(0), v0, v8, a1);
			v26 = v24;
			break 'b3;
		}
	}
	return v26;
}

/// `wv_index`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ibb1731f6c283b13c(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: u32, a2: u32) -> i64 {
	let mut v1: R<1>;
	let mut v9: u64;
	let mut v10: u64;
	let mut v11: u64;
	let mut v12: u64;
	let mut v13: u32;
	let mut v16: u32;
	let mut v17: i64;
	let mut v20: i64;
	let mut v25: bool;
	let mut v27: i64;
	let mut v30: i64;
	let mut v31: bool;
	let mut v33: u32;
	'b4: {
		v1 = k;
		v9 = a0.wrapping_add(8u64);
		v10 = (((v9 as u64)) as *const u64).read_unaligned();
		v11 = a0.wrapping_add(40u64);
		v12 = (((v9 as u64)) as *const u64).read_unaligned();
		v13 = ibe715243489e5abc(cx, fp.wrapping_add(3072), v1, v10, v11, v12, a1);
		if ((v13 != 4294967295u32)) {
			(v16, v17) = (v13, (0i64 as i64));
			'l3: loop {
				if ((v16 == a2)) {
					v20 = v17;
					break 'b4;
				} else {
					'b9: {
						v25 = i5faf18a849832617(cx, fp.wrapping_add(2048), v1, a0, v16);
						if v25 {
							v27 = v17.wrapping_add((1i64 as i64));
							v30 = v27;
							break 'b9;
						} else {
							v30 = v17;
							break 'b9;
						}
					}
					v31 = any(&v1);
					if v31 {
						v33 = i94ee0b328daf6bf1(cx, fp.wrapping_add(2048), v1, a0, a1, v16);
						if v31 {
							if ((v33 != 4294967295u32)) {
								(v16, v17) = (v33, v30);
								continue 'l3;
							} else {
								v20 = v30;
								break 'b4;
							}
						} else {
							v20 = v30;
							break 'b4;
						}
					} else {
						v20 = v30;
						break 'b4;
					}
				}
			}
		} else {
			v20 = (0i64 as i64);
			break 'b4;
		}
	}
	return v20;
}

/// `scan_marked`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ibb438b97890e7776(cx: &Cx, fp: *mut u8, k: R<1>, a0: R<2>, a1: u64, a2: R<1>, a3: R<1>) -> R<1> {
	let mut v1: R<1>;
	let mut v12: R<1>;
	let mut v14: R<1>;
	let mut v15: R<1>;
	let mut v16: R<1>;
	let mut v17: bool;
	let mut v19: R<1>;
	let mut v22: R<1>;
	let mut v23: R<1>;
	let mut v25: R<1>;
	let mut v28: R<1>;
	let mut v30: R<1>;
	let mut v31: R<1>;
	let mut v32: R<1>;
	let mut v33: R<1>;
	let mut v39: R<1>;
	let mut v42: R<1>;
	'b3: {
		v1 = k;
		v12 = add_r(a2, splat(2u32 as u32));
		v14 = clt_r(a3, v12);
		v15 = and_r(v1, v14);
		v16 = bic_r(v1, v15);
		v17 = any(&v16);
		if v17 {
			v19 = sub_r(a3, v12);
			v22 = add_r(splat(328u32 as u32), mul_r(splat(8u32 as u32), R([{ let r = 0usize; vshlq_u32(v19.0[r], vdupq_n_s32(-1)) }])));
			v23 = and_r(v19, splat(1));
			v25 = add_r(v22, mul_r(splat(4u32 as u32), v23));
			v28 = ldg_u32_o((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v16, v25), 1);
			v30 = ceq_r(v23, splat(1u32 as u32));
			v31 = bic_r(v16, v30);
			v32 = ceq_r(v28, splat(4294967295u32 as u32));
			v33 = and_r(v32, splat(1));
			v39 = bsl_r(v16, cne_r(bsl_r(v31, and_r(orr_r(v32, ceq_r(v28, splat(4294967294u32 as u32))), splat(1)), v33), R([vdupq_n_u32(0); 1])), splat(if true { u32::MAX } else { 0 }));
			v42 = v39;
			break 'b3;
		} else {
			v42 = splat(if true { u32::MAX } else { 0 });
			break 'b3;
		}
	}
	return v42;
}

/// `keys_of`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ibb56d6f62e042d1f(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64) {
	let mut v4: R<1>;
	let mut v20: u64;
	let mut v21: u64;
	let mut v24: u32;
	let mut v26: u32;
	let mut v27: bool;
	let mut v29: u32;
	let mut v30: bool;
	let mut v38: bool;
	let mut v35: u32;
	let mut v39: bool;
	let mut v43: bool;
	let mut v47: u64;
	let mut v48: u32;
	let mut v52: u32;
	let mut v53: bool;
	let mut v54: bool;
	let mut v44: bool;
	let mut v72: bool;
	let mut v106: u32;
	let mut v122: u64;
	let mut v123: u32;
	let mut v56: u32;
	let mut v68: bool;
	let mut v57: u32;
	let mut v60: u64;
	let mut v64: u32;
	let mut v65: bool;
	let mut v66: bool;
	let mut v126: u32;
	let mut v137: u64;
	let mut v138: u32;
	let mut v143: u64;
	let mut v144: u32;
	let mut v165: u32;
	let mut v76: u32;
	let mut v90: bool;
	let mut v127: u64;
	let mut v128: u32;
	let mut v131: u64;
	let mut v170: u32;
	let mut v213: u64;
	let mut v79: bool;
	let mut v91: u64;
	let mut v92: u32;
	let mut v97: u64;
	let mut v98: u32;
	let mut v157: u32;
	let mut v84: bool;
	let mut v182: u64;
	let mut v183: u32;
	let mut v188: u64;
	let mut v189: u32;
	let mut v192: u64;
	let mut v193: u64;
	let mut v194: u32;
	let mut v198: u32;
	let mut v200: u32;
	let mut v217: u32;
	let mut v222: u64;
	let mut v223: u32;
	let mut v225: u32;
	let mut v205: u32;
	let mut v219: u32;
	let mut v220: bool;
	let mut v259: u32;
	let mut v236: u32;
	let mut v237: bool;
	let mut v240: bool;
	let mut v262: u64;
	let mut v244: u32;
	let mut v245: u32;
	let mut v249: u32;
	'b4: {
		v4 = k;
		v20 = (((a0.wrapping_add(184u64) as u64)) as *const u64).read_unaligned();
		v21 = (fp as u64).wrapping_add(6912);
		(((v21 as u64)) as *mut u32).write_unaligned(0u32);
		v24 = (((v20.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
		v26 = (((v20.wrapping_add(24u64) as u64)) as *const u32).read_unaligned();
		v27 = (0u32 < v26);
		if v27 {
			(v29, v30) = (0u32, false);
			'l3: loop {
				'b9: {
					v35 = (((v20.wrapping_add(((64u32.wrapping_add(v29.wrapping_mul(16u32)) as u64))) as u64)) as *const u32).read_unaligned();
					if ((v35 != 8u32)) {
						v43 = v30;
						break 'b9;
					} else {
						'b16: {
							v47 = v21.wrapping_add(56u64);
							v48 = (((v21 as u64)) as *const u32).read_unaligned();
							v52 = i99becdc0c03eee39(cx, fp.wrapping_add(23040), v4, v20, v29, v47.wrapping_add((((v48 as u64)).wrapping_mul(32u64))));
							v53 = (v52 == v24);
							v54 = (0u32 < v52);
							if v54 {
								v72 = v53;
								break 'b16;
							} else {
								v72 = v54;
								break 'b16;
							}
						}
						'b31: {
							if v72 {
								v56 = 0u32;
								'l30: loop {
									v57 = (((v21 as u64)) as *const u32).read_unaligned();
									v60 = v47.wrapping_add((((v57 as u64)).wrapping_mul(32u64)));
									v64 = (((v60.wrapping_add((((v56 as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
									v65 = (v64 == v56);
									v66 = any(&v4);
									if v66 {
										v76 = v56.wrapping_add(1u32);
										if v66 {
											'b65: {
												v79 = (v76 < v52);
												if v79 {
													v84 = v65;
													break 'b65;
												} else {
													v84 = v79;
													break 'b65;
												}
											}
											if v84 {
												v56 = v76;
												continue 'l30;
											} else {
												v68 = v65;
												break 'b31;
											}
										} else {
											v68 = v65;
											break 'b31;
										}
									} else {
										v68 = v65;
										break 'b31;
									}
								}
							} else {
								v68 = v53;
								break 'b31;
							}
						}
						'b48: {
							if v30 {
								v90 = v30;
								break 'b48;
							} else {
								v90 = v68;
								break 'b48;
							}
						}
						v91 = v21.wrapping_add(36u64);
						v92 = (((v21 as u64)) as *const u32).read_unaligned();
						(((v91.wrapping_add((((v92 as u64)).wrapping_mul(4u64))) as u64)) as *mut u32).write_unaligned(8u32);
						v97 = v21.wrapping_add(16u64);
						v98 = (((v21 as u64)) as *const u32).read_unaligned();
						(((v21 as u64)) as *mut u32).write_unaligned(v98.wrapping_add(1u32));
						(((v97.wrapping_add((((v98 as u64)).wrapping_mul(4u64))) as u64)) as *mut u32).write_unaligned(v52);
						v43 = v90;
						break 'b9;
					}
				}
				v44 = any(&v4);
				if v44 {
					v106 = v29.wrapping_add(1u32);
					if v44 {
						if ((v106 < v26)) {
							(v29, v30) = (v106, v43);
							continue 'l3;
						} else {
							v38 = v43;
							break 'b4;
						}
					} else {
						v38 = v43;
						break 'b4;
					}
				} else {
					v38 = v43;
					break 'b4;
				}
			}
		} else {
			v38 = false;
			break 'b4;
		}
	}
	v39 = any(&v4);
	if v39 {
		'b19: {
			if ((v24 <= 8u32)) {
				if ((!v38)) {
					'b34: {
						if v39 {
							if ((0u32 < v24)) {
								v126 = 0u32;
								'l42: loop {
									v127 = v21.wrapping_add(56u64);
									v128 = (((v21 as u64)) as *const u32).read_unaligned();
									v131 = v127.wrapping_add((((v128 as u64)).wrapping_mul(32u64)));
									(((v131.wrapping_add((((v126 as u64)).wrapping_mul(4u64))) as u64)) as *mut u32).write_unaligned(v126);
									if v39 {
										v157 = v126.wrapping_add(1u32);
										if v39 {
											if ((v157 < v24)) {
												v126 = v157;
												continue 'l42;
											} else {
												break 'b34;
											}
										} else {
											break 'b34;
										}
									} else {
										break 'b34;
									}
								}
							} else {
								break 'b34;
							}
						} else {
							break 'b34;
						}
					}
					v137 = v21.wrapping_add(36u64);
					v138 = (((v21 as u64)) as *const u32).read_unaligned();
					(((v137.wrapping_add((((v138 as u64)).wrapping_mul(4u64))) as u64)) as *mut u32).write_unaligned(8u32);
					v143 = v21.wrapping_add(16u64);
					v144 = (((v21 as u64)) as *const u32).read_unaligned();
					(((v21 as u64)) as *mut u32).write_unaligned(v144.wrapping_add(1u32));
					(((v143.wrapping_add((((v144 as u64)).wrapping_mul(4u64))) as u64)) as *mut u32).write_unaligned(v24);
					break 'b19;
				} else {
					break 'b19;
				}
			} else {
				break 'b19;
			}
		}
		'b37: {
			v122 = (fp as u64).wrapping_add(6916);
			v123 = (((v21 as u64)) as *const u32).read_unaligned();
			(((v122 as u64)) as *mut u32).write_unaligned(v123);
			if v39 {
				if v27 {
					v165 = 0u32;
					'l43: loop {
						'b59: {
							v170 = (((v20.wrapping_add(((64u32.wrapping_add(v165.wrapping_mul(16u32)) as u64))) as u64)) as *const u32).read_unaligned();
							if ((((v170 & 1u32)) == 0u32)) {
								break 'b59;
							} else {
								if v39 {
									v182 = v21.wrapping_add(36u64);
									v183 = (((v21 as u64)) as *const u32).read_unaligned();
									(((v182.wrapping_add((((v183 as u64)).wrapping_mul(4u64))) as u64)) as *mut u32).write_unaligned(v170);
									v188 = v21.wrapping_add(16u64);
									v189 = (((v21 as u64)) as *const u32).read_unaligned();
									v192 = v188.wrapping_add((((v189 as u64)).wrapping_mul(4u64)));
									v193 = v21.wrapping_add(56u64);
									v194 = (((v21 as u64)) as *const u32).read_unaligned();
									v198 = i99becdc0c03eee39(cx, fp.wrapping_add(23040), v4, v20, v165, v193.wrapping_add((((v194 as u64)).wrapping_mul(32u64))));
									(((v192 as u64)) as *mut u32).write_unaligned(v198);
									v200 = (((v21 as u64)) as *const u32).read_unaligned();
									(((v21 as u64)) as *mut u32).write_unaligned(v200.wrapping_add(1u32));
									break 'b59;
								} else {
									break 'b59;
								}
							}
						}
						if v39 {
							v205 = v165.wrapping_add(1u32);
							if v39 {
								if ((v205 < v26)) {
									v165 = v205;
									continue 'l43;
								} else {
									break 'b37;
								}
							} else {
								break 'b37;
							}
						} else {
							break 'b37;
						}
					}
				} else {
					break 'b37;
				}
			} else {
				break 'b37;
			}
		}
		if v39 {
			'b64: {
				v213 = (fp as u64).wrapping_add(6924);
				(((v213 as u64)) as *mut u32).write_unaligned(0u32);
				if v39 {
					if v27 {
						v217 = 0u32;
						'l70: loop {
							'b82: {
								v219 = (((v20.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
								v220 = (v219 != 0u32);
								if v220 {
									v236 = (((v20.wrapping_add(((64u32.wrapping_add(v217.wrapping_mul(16u32)) as u64))) as u64)) as *const u32).read_unaligned();
									v237 = (v236 == 32u32);
									v240 = v237;
									break 'b82;
								} else {
									v240 = v220;
									break 'b82;
								}
							}
							'b85: {
								if v240 {
									v244 = 1u32;
									break 'b85;
								} else {
									v244 = 0u32;
									break 'b85;
								}
							}
							v245 = (((v213 as u64)) as *const u32).read_unaligned();
							(((v213 as u64)) as *mut u32).write_unaligned(v245.wrapping_add(v244));
							if v39 {
								v249 = v217.wrapping_add(1u32);
								if v39 {
									if ((v249 < v26)) {
										v217 = v249;
										continue 'l70;
									} else {
										break 'b64;
									}
								} else {
									break 'b64;
								}
							} else {
								break 'b64;
							}
						}
					} else {
						break 'b64;
					}
				} else {
					break 'b64;
				}
			}
			'b79: {
				v222 = (fp as u64).wrapping_add(6920);
				v223 = (((v213 as u64)) as *const u32).read_unaligned();
				v225 = (((v20.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
				if ((v225 == 3u32)) {
					v259 = v24;
					break 'b79;
				} else {
					v259 = 0u32;
					break 'b79;
				}
			}
			(((v222 as u64)) as *mut u32).write_unaligned(v223.wrapping_add(v259));
			v262 = (fp as u64).wrapping_add(15872);
			core::ptr::copy((v21 as u64) as *const u8, (v262 as u64) as *mut u8, 216);
			return ;
		} else {
			return ;
		}
	} else {
		return ;
	}
}

/// `doc_of`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ibb72a20b854ab4b6(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: u64, a2: u64) {
	let mut v3: R<1>;
	let mut v9: u64;
	let mut v12: u32;
	let mut v13: u64;
	let mut v14: u64;
	let mut v16: u32;
	let mut v17: u64;
	let mut v18: u64;
	let mut v19: u64;
	let mut v20: u64;
	let mut v21: u64;
	let mut v23: u32;
	let mut v24: u64;
	let mut v26: u32;
	let mut v27: u64;
	let mut v28: R<2>;
	let mut v32: R<2>;
	let mut v36: R<2>;
	let mut v38: R<2>;
	let mut v40: R<2>;
	let mut v42: R<2>;
	let mut v45: R<2>;
	let mut v47: R<2>;
	let mut v49: R<2>;
	v3 = k;
	v9 = (fp as u64).wrapping_add(6144);
	core::ptr::copy((a2 as u64) as *const u8, (v9 as u64) as *mut u8, 32);
	v12 = (((a1.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
	v13 = icf4e1a1928d3c175(cx, fp.wrapping_add(18432), v3, a0, v12);
	v14 = (((v9 as u64)) as *const u64).read_unaligned();
	v16 = (((a1.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
	v17 = icf4e1a1928d3c175(cx, fp.wrapping_add(18432), v3, a0, v16);
	v18 = (fp as u64).wrapping_add(6160);
	v19 = (((v18 as u64)) as *const u64).read_unaligned();
	v20 = (fp as u64).wrapping_add(6168);
	v21 = (((v20 as u64)) as *const u64).read_unaligned();
	v23 = (((a1.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v24 = icf4e1a1928d3c175(cx, fp.wrapping_add(18432), v3, a0, v23);
	v26 = (((a1.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v27 = icf4e1a1928d3c175(cx, fp.wrapping_add(18432), v3, a0, v26);
	v28 = fla((fp as u64).wrapping_add(20224), 176);
	stj_u64(v3, splat64(v13.wrapping_add(((v14 as u64))) as u64), |j| (((fp as u64).wrapping_add(20224)).wrapping_add(j as u64 * 176)) as *mut u8);
	v32 = fla((fp as u64).wrapping_add(20232), 176);
	stj_u64(v3, splat64(v17.wrapping_add(((v19 as u64))) as u64), |j| (((fp as u64).wrapping_add(20232)).wrapping_add(j as u64 * 176)) as *mut u8);
	v36 = fla((fp as u64).wrapping_add(20240), 176);
	stj_u64(v3, splat64(v24 as u64), |j| (((fp as u64).wrapping_add(20240)).wrapping_add(j as u64 * 176)) as *mut u8);
	v38 = fla((fp as u64).wrapping_add(20248), 176);
	stj_u64(v3, splat64(v27 as u64), |j| (((fp as u64).wrapping_add(20248)).wrapping_add(j as u64 * 176)) as *mut u8);
	v40 = fla((fp as u64).wrapping_add(20256), 176);
	stj_u64(v3, splat64(0u64 as u64), |j| (((fp as u64).wrapping_add(20256)).wrapping_add(j as u64 * 176)) as *mut u8);
	v42 = ld_u64(((fp as u64).wrapping_add(20232)) as *const u8, iota(0), 176);
	id8ea2ff8939861fd(cx, fp.wrapping_add(31744), v3, v42, splat64(v21 as u64), add64(v28, splat64(40u64 as u64)));
	v45 = fla((fp as u64).wrapping_add(26112), 176);
	cpyb((fp as u64).wrapping_add(26112), (fp as u64).wrapping_add(20224), &v3, 176);
	v47 = fla((fp as u64).wrapping_add(7168), 176);
	cpyb((fp as u64).wrapping_add(7168), (fp as u64).wrapping_add(26112), &v3, 176);
	v49 = fla((fp as u64).wrapping_add(12800), 176);
	cpyb((fp as u64).wrapping_add(12800), (fp as u64).wrapping_add(7168), &v3, 176);
	return ;
}

/// `wv_chain_part`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ibb77c60f7793e7a5(cx: &Cx, fp: *mut u8, k: R<1>, a0: R<2>, a1: R<1>) -> R<1> {
	let mut v1: R<1>;
	let mut v10: u64;
	let mut v12: R<1>;
	let mut v13: R<1>;
	let mut v14: bool;
	let mut v17: R<1>;
	let mut v22: R<1>;
	let mut v26: R<1>;
	let mut v28: R<1>;
	let mut v29: R<1>;
	let mut v31: R<1>;
	let mut v32: R<1>;
	let mut v34: R<1>;
	let mut v38: R<1>;
	let mut v36: R<1>;
	'b3: {
		v1 = k;
		v10 = (l64(a0)[first(&v1) & 15] as u64);
		v12 = eq64(a0, splat64(v10 as u64));
		v13 = bic_r(v1, v12);
		v14 = any(&v13);
		if v14 {
			v17 = lda_u32_o(add64(a0, splat64(520u64 as u64)), v1);
			v22 = lda_u32_o(add64(a0, cat_w(add_r(v17, mul_r(splat(4u32 as u32), a1)), R([vdupq_n_u32(0); 1]))), v1);
			v26 = lda_u32_o(add64(a0, cat_w(add_r(v22, splat(20u32 as u32)), R([vdupq_n_u32(0); 1]))), v1);
			v28 = ceq_r(v26, splat(3u32 as u32));
			v29 = bic_r(v1, v28);
			v31 = ceq_r(v26, splat(4u32 as u32));
			v32 = bic_r(v29, v31);
			v34 = bsl_r(v29, bsl_r(v32, splat(0u32 as u32), splat(2u32 as u32)), splat(1u32 as u32));
			v38 = v34;
			break 'b3;
		} else {
			v36 = i60101e4982653275(cx, fp.wrapping_add(0), v1, v10, a1);
			v38 = v36;
			break 'b3;
		}
	}
	return v38;
}

/// `merge_encsum_items`'s chunk of every lane.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ibbcdcdcb23a42b17(cx: Cx) {
	let (fp, cx) = (cx.fp, &cx);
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
	let mut v64: R<1>;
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
	v64 = iota(cx.lid0.wrapping_add(cx.l.group[0].wrapping_mul(cx.l.block[0])));
	i0090953dd688a708(cx, fp.wrapping_add(8192), v1, v64);
	return;
}

/// `enc_rel`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ibc109709571c4ad2(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: R<1>, a2: R<1>) -> R<1> {
	let mut v2: R<1>;
	let mut v12: R<1>;
	let mut v13: R<1>;
	let mut v14: R<1>;
	let mut v15: bool;
	let mut v21: R<1>;
	let mut v22: u32;
	let mut v23: R<1>;
	let mut v19: R<1>;
	let mut v24: bool;
	let mut v36: R<1>;
	let mut v37: R<1>;
	let mut v40: R<1>;
	let mut v41: R<1>;
	let mut v42: bool;
	let mut v26: R<1>;
	let mut v45: R<1>;
	let mut v46: R<1>;
	let mut v50: u8;
	let mut v54: R<1>;
	let mut v55: R<1>;
	let mut v56: bool;
	let mut v28: R<1>;
	let mut v29: R<1>;
	let mut v31: u8;
	let mut v59: u32;
	let mut v64: u32;
	let mut v66: R<1>;
	'b4: {
		v2 = k;
		v12 = ceq_r(a2, splat(0u32 as u32));
		v13 = and_r(v2, v12);
		v14 = bic_r(v2, v13);
		v15 = any(&v14);
		if v15 {
			(v21, v22, v23) = (v14, 0u32, splat(if false { u32::MAX } else { 0 }));
			'l3: loop {
				'b9: {
					v24 = any(&v21);
					if v24 {
						v36 = clt_r(a1, splat(8u32 as u32));
						v37 = bic_r(v21, v36);
						v40 = clt_r(splat(v22 as u32), bsl_r(v37, splat(8u32 as u32), a1));
						v41 = and_r(v21, v40);
						v42 = any(&v41);
						if v42 {
							v45 = v23;
							v46 = bic_r(v41, v45);
							v50 = (((base_on(&v46, (a0.wrapping_add(((48u32.wrapping_add(v22) as u64))) as u64)) as u64)) as *const u8).read_unaligned();
							v54 = bsl_r(v41, orr_r(v23, ceq_r(splat(((v50 as u32)) as u32), a2)), v23);
							v55 = bic_r(v41, v13);
							v56 = any(&v55);
							if v56 {
								v59 = v22.wrapping_add(1u32);
								(v21, v22, v23) = (v55, v59, v54);
								continue 'l3;
							} else {
								v26 = v54;
								break 'b9;
							}
						} else {
							v26 = v23;
							break 'b9;
						}
					} else {
						v26 = v23;
						break 'b9;
					}
				}
				'b14: {
					v28 = ceq_r(v26, R([vdupq_n_u32(0); 1]));
					v29 = bic_r(v14, v28);
					v31 = (((base_on(&v29, (a0.wrapping_add(48u64) as u64)) as u64)) as *const u8).read_unaligned();
					if ((((v31 as u32)) == 0u32)) {
						v64 = 1u32;
						break 'b14;
					} else {
						v64 = 0u32;
						break 'b14;
					}
				}
				v66 = bsl_r(v14, bsl_r(v29, splat(v64 as u32), splat(2u32 as u32)), splat(0u32 as u32));
				v19 = v66;
				break 'b4;
			}
		} else {
			v19 = splat(0u32 as u32);
			break 'b4;
		}
	}
	return v19;
}

/// `consolidate_digests_items`'s chunk of every lane.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ibc446cfbf007a041(cx: Cx) {
	let (fp, cx) = (cx.fp, &cx);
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
	let mut v64: R<1>;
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
	v64 = iota(cx.lid0.wrapping_add(cx.l.group[0].wrapping_mul(cx.l.block[0])));
	ib432a750e654c1ed(cx, fp.wrapping_add(8192), v1, v64);
	return;
}

/// `pl_init`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ibc45af0dc6dabc3c(cx: &Cx, fp: *mut u8, k: R<1>, a0: R<2>, a1: R<1>) {
	let mut v2: R<1>;
	let mut v52: u32;
	let mut v56: R<2>;
	let mut v64: R<1>;
	let mut v65: u32;
	let mut v80: R<1>;
	let mut v91: bool;
	let mut v93: u32;
	v2 = k;
	sta_u64_o(add64(a0, cat_w(add_r(a1, splat(0u32 as u32)), R([vdupq_n_u32(0); 1]))), v2, splat64(0u64 as u64));
	sta_u64_o(add64(a0, cat_w(add_r(a1, splat(8u32 as u32)), R([vdupq_n_u32(0); 1]))), v2, splat64(0u64 as u64));
	sta_u64_o(add64(a0, cat_w(add_r(a1, splat(408u32 as u32)), R([vdupq_n_u32(0); 1]))), v2, splat64(0u64 as u64));
	sta_u32_o(add64(a0, cat_w(add_r(a1, splat(16u32 as u32)), R([vdupq_n_u32(0); 1]))), v2, splat(0u32 as u32));
	sta_u32_o(add64(a0, cat_w(add_r(a1, splat(20u32 as u32)), R([vdupq_n_u32(0); 1]))), v2, splat(0u32 as u32));
	sta_u32_o(add64(a0, cat_w(add_r(a1, splat(416u32 as u32)), R([vdupq_n_u32(0); 1]))), v2, splat(0u32 as u32));
	sta_u32_o(add64(a0, cat_w(add_r(a1, splat(420u32 as u32)), R([vdupq_n_u32(0); 1]))), v2, splat(0u32 as u32));
	v52 = 0u32;
	'l1: loop {
		v56 = add64(a0, cat_w(add_r(add_r(a1, splat(24u32 as u32)), splat(v52 as u32)), R([vdupq_n_u32(0); 1])));
		sta_u8(v56, v2, splat(((v52 as u8)) as u32));
		sta_u8(add64(a0, cat_w(add_r(add_r(a1, splat(88u32 as u32)), splat(v52 as u32)), R([vdupq_n_u32(0); 1]))), v2, splat(0u8 as u32));
		v64 = add_r(a1, splat(152u32 as u32));
		v65 = 4u32.wrapping_mul(v52);
		sta_u32(add64(a0, cat_w(add_r(v64, splat(v65 as u32)), R([vdupq_n_u32(0); 1]))), v2, splat(0u32 as u32));
		sta_u32(add64(a0, cat_w(add_r(add_r(a1, splat(424u32 as u32)), splat(v65 as u32)), R([vdupq_n_u32(0); 1]))), v2, splat(0u32 as u32));
		sta_u32(add64(a0, cat_w(add_r(add_r(a1, splat(680u32 as u32)), splat(v65 as u32)), R([vdupq_n_u32(0); 1]))), v2, splat(0u32 as u32));
		v80 = add_r(a1, splat(936u32 as u32));
		sta_u64(add64(a0, cat_w(add_r(v80, splat(8u32.wrapping_mul(v52) as u32)), R([vdupq_n_u32(0); 1]))), v2, splat64(0u64 as u64));
		sta_u32(add64(a0, cat_w(add_r(add_r(a1, splat(1448u32 as u32)), splat(v65 as u32)), R([vdupq_n_u32(0); 1]))), v2, splat(4294967295u32 as u32));
		v91 = any(&v2);
		if v91 {
			v93 = v52.wrapping_add(1u32);
			if v91 {
				if ((v93 < 64u32)) {
					v52 = v93;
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

/// `sw_of`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ibc47fd26fe4b20c9(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: u64, a2: u32) {
	let mut v7: R<1>;
	let mut v52: u32;
	let mut v54: u64;
	let mut v55: u64;
	let mut v57: u64;
	let mut v60: u32;
	let mut v62: u32;
	let mut v64: u32;
	let mut v66: u32;
	let mut v67: u32;
	let mut v69: u32;
	let mut v72: u32;
	let mut v76: u32;
	let mut v81: u32;
	let mut v88: u32;
	let mut v92: u32;
	let mut v93: u32;
	let mut v96: u32;
	let mut v99: u32;
	let mut v101: u32;
	let mut v103: u32;
	let mut v104: u32;
	let mut v106: u32;
	let mut v107: u32;
	let mut v108: bool;
	let mut v112: u32;
	let mut v115: u32;
	let mut v122: u32;
	let mut v120: u32;
	let mut v125: u32;
	let mut v131: u32;
	let mut v127: u32;
	let mut v129: u32;
	let mut v136: u32;
	let mut v141: u32;
	let mut v146: u32;
	let mut v150: u32;
	let mut v151: u32;
	let mut v156: u32;
	let mut v161: u32;
	let mut v162: u32;
	let mut v166: u32;
	let mut v167: u64;
	'b3: {
		v7 = k;
		v52 = (((a1.wrapping_add(212u64) as u64)) as *const u32).read_unaligned();
		v54 = (((a1.wrapping_add(184u64) as u64)) as *const u64).read_unaligned();
		v55 = (fp as u64).wrapping_add(17664);
		ibb56d6f62e042d1f(cx, fp.wrapping_add(29696), v7, a1);
		v57 = (fp as u64).wrapping_add(45568);
		core::ptr::copy((v57 as u64) as *const u8, (v55 as u64) as *mut u8, 216);
		v60 = (((v55.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
		v62 = (((v55.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
		v64 = (((v55.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
		v66 = v60.wrapping_add(v62).wrapping_mul(a2);
		v67 = (!63u32);
		v69 = ((383u32 & v67)).wrapping_add(4194304u32);
		v72 = v52.wrapping_add(64u32).wrapping_sub(1u32).checked_div(64u32).unwrap_or(0);
		v76 = (v69.wrapping_add(8u32.wrapping_mul(v52)).wrapping_add(63u32) & v67);
		v81 = (v76.wrapping_add(8u32.wrapping_mul(v72.wrapping_add(1u32))).wrapping_add(63u32) & v67);
		v88 = (v81.wrapping_add(16u32.wrapping_mul(24u32.wrapping_mul(v52.checked_div(1024u32).unwrap_or(0).wrapping_add(1u32)))).wrapping_add(63u32) & v67);
		v92 = (v88.wrapping_add(8u32.wrapping_mul(v66)).wrapping_add(63u32) & v67);
		v93 = 4u32.wrapping_mul(v66);
		v96 = (v92.wrapping_add(v93).wrapping_add(63u32) & v67);
		v99 = (v96.wrapping_add(v93).wrapping_add(63u32) & v67);
		v101 = (((v54.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
		v103 = (((v54.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
		v104 = a2.wrapping_add(128u32);
		v106 = v104.wrapping_sub(1u32).checked_div(128u32).unwrap_or(0);
		v107 = v104.checked_div(128u32).unwrap_or(0);
		v108 = (v103 == 2u32);
		if v108 {
			v112 = a2.wrapping_add(4096u32).wrapping_sub(1u32).wrapping_shr(12u32 as u32);
			v115 = v112;
			break 'b3;
		} else {
			v115 = 1u32;
			break 'b3;
		}
	}
	'b6: {
		if ((v103 == 0u32)) {
			v122 = 0u32;
			break 'b6;
		} else {
			v120 = v101.wrapping_add(2u32.wrapping_mul(v62));
			v122 = v120;
			break 'b6;
		}
	}
	'b9: {
		if v108 {
			v125 = 2u32.wrapping_mul(v101).wrapping_mul(v115);
			v131 = v125;
			break 'b9;
		} else {
			v127 = 4u32.wrapping_mul(v101);
			v129 = v127.wrapping_add(6u32.wrapping_mul(v64));
			v131 = v129;
			break 'b9;
		}
	}
	v136 = (v99.wrapping_add(384u32.wrapping_mul(v122).wrapping_mul(v106)).wrapping_add(63u32) & v67);
	v141 = (v136.wrapping_add(768u32.wrapping_mul(v122).wrapping_mul(v115)).wrapping_add(63u32) & v67);
	v146 = (v141.wrapping_add(128u32.wrapping_mul(v64).wrapping_mul(v107)).wrapping_add(63u32) & v67);
	v150 = (v146.wrapping_add(256u32.wrapping_mul(v64)).wrapping_add(63u32) & v67);
	v151 = 4u32.wrapping_mul(v62);
	v156 = (v150.wrapping_add(v151.wrapping_mul(a2.wrapping_add(1u32))).wrapping_add(63u32) & v67);
	v161 = (v156.wrapping_add(8u32.wrapping_mul(v62).wrapping_mul(a2)).wrapping_add(63u32) & v67);
	v162 = v161.wrapping_add(64u32);
	v166 = (v162.wrapping_add(32u32.wrapping_mul(v131)).wrapping_add(63u32) & v67);
	v167 = (fp as u64).wrapping_add(26112);
	(((v167.wrapping_add(0u64) as u64)) as *mut u64).write_unaligned(a0);
	(((v167.wrapping_add(8u64) as u64)) as *mut u32).write_unaligned(v69);
	(((v167.wrapping_add(12u64) as u64)) as *mut u32).write_unaligned(v76);
	(((v167.wrapping_add(16u64) as u64)) as *mut u32).write_unaligned(v81);
	(((v167.wrapping_add(20u64) as u64)) as *mut u32).write_unaligned(v88);
	(((v167.wrapping_add(24u64) as u64)) as *mut u32).write_unaligned(v92);
	(((v167.wrapping_add(28u64) as u64)) as *mut u32).write_unaligned(v96);
	(((v167.wrapping_add(32u64) as u64)) as *mut u32).write_unaligned(v166);
	(((v167.wrapping_add(36u64) as u64)) as *mut u32).write_unaligned(v99);
	(((v167.wrapping_add(40u64) as u64)) as *mut u32).write_unaligned(v136);
	(((v167.wrapping_add(44u64) as u64)) as *mut u32).write_unaligned(v141);
	(((v167.wrapping_add(48u64) as u64)) as *mut u32).write_unaligned(v146);
	(((v167.wrapping_add(52u64) as u64)) as *mut u32).write_unaligned(v150);
	(((v167.wrapping_add(56u64) as u64)) as *mut u32).write_unaligned(v156);
	(((v167.wrapping_add(60u64) as u64)) as *mut u32).write_unaligned(v161);
	(((v167.wrapping_add(64u64) as u64)) as *mut u32).write_unaligned(a2);
	(((v167.wrapping_add(68u64) as u64)) as *mut u32).write_unaligned(v101);
	(((v167.wrapping_add(72u64) as u64)) as *mut u32).write_unaligned(v103);
	(((v167.wrapping_add(76u64) as u64)) as *mut u32).write_unaligned(v64);
	(((v167.wrapping_add(80u64) as u64)) as *mut u32).write_unaligned(v62);
	(((v167.wrapping_add(84u64) as u64)) as *mut u32).write_unaligned(v60);
	(((v167.wrapping_add(88u64) as u64)) as *mut u32).write_unaligned(v106);
	(((v167.wrapping_add(92u64) as u64)) as *mut u32).write_unaligned(v107);
	(((v167.wrapping_add(96u64) as u64)) as *mut u32).write_unaligned(v115);
	(((v167.wrapping_add(100u64) as u64)) as *mut u32).write_unaligned(v122);
	return ;
}

