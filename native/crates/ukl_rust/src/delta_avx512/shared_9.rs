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
pub(super) unsafe fn i19f7605ba3ce5bab(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: u64, a2: R<1>, a3: R<1>, a4: R<1>, a5: u64, a6: R<1>, a7: R<1>, a8: bool) -> R<1> {
	let mut v25: R<1>;
	let mut v35: R<1>;
	let mut v37: u32;
	let mut v57: u32;
	let mut v58: R<2>;
	let mut v59: R<1>;
	let mut v61: R<1>;
	let mut v62: R<1>;
	let mut v63: R<1>;
	let mut v64: bool;
	let mut v66: R<2>;
	let mut v67: R<2>;
	let mut v68: R<2>;
	let mut v69: R<2>;
	let mut v70: R<1>;
	let mut v71: R<1>;
	let mut v72: R<2>;
	let mut v73: R<1>;
	let mut v74: R<1>;
	let mut v76: u32;
	let mut v77: i64;
	let mut v79: u32;
	let mut v80: i64;
	let mut v82: u32;
	let mut v83: i64;
	let mut v88: R<1>;
	let mut v89: u32;
	let mut v90: R<1>;
	let mut v91: R<1>;
	let mut v86: R<1>;
	let mut v92: bool;
	let mut v130: R<1>;
	let mut v131: R<1>;
	let mut v132: bool;
	let mut v94: R<1>;
	let mut v95: R<1>;
	let mut v135: R<2>;
	let mut v137: R<1>;
	let mut v140: R<1>;
	let mut v141: R<1>;
	let mut v142: R<1>;
	let mut v143: u32;
	let mut v144: R<1>;
	let mut v147: R<1>;
	let mut v148: bool;
	let mut v96: R<2>;
	let mut v97: R<1>;
	let mut v98: R<1>;
	let mut v99: R<1>;
	let mut v100: R<1>;
	let mut v101: R<1>;
	let mut v102: R<1>;
	let mut v103: R<2>;
	let mut v104: R<1>;
	let mut v107: R<1>;
	let mut v108: R<1>;
	let mut v110: R<2>;
	let mut v113: R<1>;
	let mut v115: R<2>;
	let mut v118: R<1>;
	let mut v120: R<2>;
	let mut v121: R<1>;
	let mut v123: R<1>;
	let mut v125: R<2>;
	let mut v126: R<2>;
	let mut v151: R<1>;
	let mut v152: R<1>;
	let mut v155: R<1>;
	let mut v188: R<1>;
	let mut v156: R<2>;
	let mut v157: R<1>;
	let mut v159: R<1>;
	let mut v160: R<1>;
	let mut v161: bool;
	let mut v190: R<1>;
	let mut v194: R<1>;
	let mut v195: R<1>;
	let mut v196: R<1>;
	let mut v197: R<1>;
	let mut v199: R<1>;
	let mut v200: R<1>;
	let mut v202: R<1>;
	let mut v203: R<1>;
	let mut v204: R<1>;
	let mut v206: R<1>;
	let mut v207: R<1>;
	let mut v209: R<1>;
	let mut v210: R<1>;
	let mut v211: R<1>;
	let mut v213: R<1>;
	let mut v214: R<1>;
	let mut v218: R<1>;
	let mut v220: R<2>;
	let mut v221: R<1>;
	let mut v225: R<1>;
	let mut v227: R<2>;
	let mut v229: R<1>;
	let mut v233: R<1>;
	let mut v237: R<1>;
	let mut v241: R<1>;
	let mut v245: R<2>;
	let mut v1559: u64;
	let mut v247: R<1>;
	let mut v248: bool;
	let mut v251: R<1>;
	let mut v253: R<1>;
	let mut v254: R<1>;
	let mut v255: bool;
	let mut v164: R<1>;
	let mut v165: R<2>;
	let mut v166: R<1>;
	let mut v167: R<1>;
	let mut v168: R<1>;
	let mut v169: R<1>;
	let mut v170: R<1>;
	let mut v173: R<1>;
	let mut v174: R<1>;
	let mut v175: R<1>;
	let mut v178: R<1>;
	let mut v179: R<1>;
	let mut v263: R<1>;
	let mut v267: R<1>;
	let mut v271: R<1>;
	let mut v275: R<1>;
	let mut v279: R<1>;
	let mut v283: R<1>;
	let mut v287: R<1>;
	let mut v300: R<1>;
	let mut v301: u32;
	let mut v302: R<1>;
	let mut v303: R<1>;
	let mut v304: R<1>;
	let mut v293: R<1>;
	let mut v294: R<1>;
	let mut v295: R<1>;
	let mut v296: R<1>;
	let mut v258: R<2>;
	let mut v260: R<1>;
	let mut v180: R<1>;
	let mut v181: bool;
	let mut v305: bool;
	let mut v297: R<1>;
	let mut v298: bool;
	let mut v183: u32;
	let mut v314: R<1>;
	let mut v315: R<1>;
	let mut v316: bool;
	let mut v307: R<1>;
	let mut v308: R<1>;
	let mut v309: R<1>;
	let mut v427: R<1>;
	let mut v428: u32;
	let mut v429: R<2>;
	let mut v430: R<1>;
	let mut v431: R<1>;
	let mut v432: R<1>;
	let mut v433: R<1>;
	let mut v434: R<1>;
	let mut v435: R<1>;
	let mut v319: R<2>;
	let mut v320: R<1>;
	let mut v322: u32;
	let mut v323: u32;
	let mut v324: R<1>;
	let mut v326: R<2>;
	let mut v329: R<1>;
	let mut v330: R<1>;
	let mut v331: R<1>;
	let mut v332: bool;
	let mut v310: R<1>;
	let mut v311: bool;
	let mut v436: bool;
	let mut v335: R<2>;
	let mut v336: R<1>;
	let mut v338: R<1>;
	let mut v339: R<1>;
	let mut v340: R<1>;
	let mut v341: R<1>;
	let mut v344: R<1>;
	let mut v347: R<1>;
	let mut v348: R<1>;
	let mut v349: bool;
	let mut v352: R<1>;
	let mut v353: R<1>;
	let mut v413: R<1>;
	let mut v420: R<1>;
	let mut v422: R<1>;
	let mut v445: R<1>;
	let mut v446: R<1>;
	let mut v447: bool;
	let mut v438: R<1>;
	let mut v439: R<1>;
	let mut v440: R<1>;
	let mut v370: R<1>;
	let mut v355: R<1>;
	let mut v356: R<1>;
	let mut v357: R<1>;
	let mut v358: R<1>;
	let mut v359: R<1>;
	let mut v361: R<1>;
	let mut v362: R<1>;
	let mut v363: R<1>;
	let mut v364: R<1>;
	let mut v365: R<1>;
	let mut v366: bool;
	let mut v450: bool;
	let mut v441: R<1>;
	let mut v442: bool;
	let mut v373: R<1>;
	let mut v376: R<1>;
	let mut v377: R<1>;
	let mut v380: R<1>;
	let mut v383: u32;
	let mut v384: R<1>;
	let mut v389: u32;
	let mut v390: R<1>;
	let mut v392: R<2>;
	let mut v393: R<2>;
	let mut v397: u32;
	let mut v398: R<1>;
	let mut v400: R<2>;
	let mut v401: R<2>;
	let mut v408: R<1>;
	let mut v454: R<1>;
	let mut v457: R<1>;
	let mut v1334: R<1>;
	let mut v1335: bool;
	let mut v458: R<1>;
	let mut v459: R<1>;
	let mut v460: R<1>;
	let mut v461: R<1>;
	let mut v462: bool;
	let mut v1339: R<1>;
	let mut v1345: R<1>;
	let mut v1351: R<1>;
	let mut v1357: R<1>;
	let mut v1363: R<1>;
	let mut v1369: R<1>;
	let mut v1375: R<1>;
	let mut v1381: R<1>;
	let mut v1385: R<1>;
	let mut v1387: R<1>;
	let mut v1388: R<1>;
	let mut v1391: R<1>;
	let mut v1392: R<1>;
	let mut v410: u32;
	let mut v464: bool;
	let mut v467: R<1>;
	let mut v1393: R<1>;
	let mut v1394: bool;
	let mut v491: R<1>;
	let mut v489: R<1>;
	let mut v471: R<2>;
	let mut v472: R<2>;
	let mut v474: R<1>;
	let mut v477: R<1>;
	let mut v478: R<1>;
	let mut v479: R<1>;
	let mut v481: R<1>;
	let mut v484: R<1>;
	let mut v485: bool;
	let mut v1397: R<1>;
	let mut v1403: R<1>;
	let mut v1409: R<1>;
	let mut v1415: R<1>;
	let mut v1417: R<2>;
	let mut v1422: R<1>;
	let mut v1428: R<1>;
	let mut v1434: R<1>;
	let mut v1440: R<1>;
	let mut v1441: u32;
	let mut v1442: R<1>;
	let mut v1443: R<1>;
	let mut v1444: R<1>;
	let mut v492: R<1>;
	let mut v494: R<1>;
	let mut v495: u32;
	let mut v496: R<1>;
	let mut v704: R<1>;
	let mut v705: R<1>;
	let mut v708: R<1>;
	let mut v1445: bool;
	let mut v497: bool;
	let mut v709: R<2>;
	let mut v1557: u64;
	let mut v710: R<2>;
	let mut v1558: u64;
	let mut v712: R<2>;
	let mut v713: R<2>;
	let mut v714: R<1>;
	let mut v716: R<1>;
	let mut v717: R<1>;
	let mut v718: bool;
	let mut v1454: R<1>;
	let mut v1455: R<1>;
	let mut v1456: bool;
	let mut v1447: R<1>;
	let mut v1448: R<1>;
	let mut v1449: R<1>;
	let mut v506: R<1>;
	let mut v510: R<1>;
	let mut v511: R<1>;
	let mut v512: bool;
	let mut v499: R<1>;
	let mut v720: R<2>;
	let mut v1560: u64;
	let mut v722: R<1>;
	let mut v724: R<1>;
	let mut v725: R<1>;
	let mut v726: R<1>;
	let mut v727: R<1>;
	let mut v728: R<1>;
	let mut v729: R<1>;
	let mut v730: R<1>;
	let mut v733: R<1>;
	let mut v734: R<1>;
	let mut v735: R<1>;
	let mut v736: R<1>;
	let mut v1459: R<2>;
	let mut v1460: R<1>;
	let mut v1461: R<1>;
	let mut v1463: R<1>;
	let mut v1465: R<1>;
	let mut v1466: R<1>;
	let mut v1467: R<1>;
	let mut v1468: bool;
	let mut v1450: R<1>;
	let mut v1451: bool;
	let mut v515: R<2>;
	let mut v517: R<1>;
	let mut v520: R<1>;
	let mut v521: R<1>;
	let mut v522: R<1>;
	let mut v523: u32;
	let mut v524: R<1>;
	let mut v527: R<1>;
	let mut v528: bool;
	let mut v500: R<1>;
	let mut v502: R<1>;
	let mut v503: R<1>;
	let mut v504: bool;
	let mut v737: R<1>;
	let mut v738: R<1>;
	let mut v739: bool;
	let mut v1471: R<2>;
	let mut v1472: R<1>;
	let mut v1474: R<1>;
	let mut v1475: R<1>;
	let mut v1476: R<1>;
	let mut v1477: R<1>;
	let mut v1478: R<1>;
	let mut v1479: R<1>;
	let mut v1482: R<1>;
	let mut v1485: R<1>;
	let mut v1486: R<1>;
	let mut v1489: R<1>;
	let mut v1490: R<1>;
	let mut v1491: R<1>;
	let mut v1492: R<1>;
	let mut v1548: R<1>;
	let mut v1552: R<1>;
	let mut v1554: R<1>;
	let mut v531: R<1>;
	let mut v532: R<1>;
	let mut v535: R<1>;
	let mut v560: R<1>;
	let mut v561: u32;
	let mut v562: R<1>;
	let mut v743: R<1>;
	let mut v744: R<1>;
	let mut v745: R<1>;
	let mut v746: R<1>;
	let mut v747: R<1>;
	let mut v748: R<1>;
	let mut v1494: R<1>;
	let mut v1495: R<1>;
	let mut v1496: R<1>;
	let mut v1497: R<1>;
	let mut v1498: R<1>;
	let mut v1500: R<1>;
	let mut v1501: R<1>;
	let mut v1502: R<1>;
	let mut v1503: R<1>;
	let mut v1504: R<1>;
	let mut v1505: bool;
	let mut v536: u64;
	let mut v539: R<1>;
	let mut v540: R<1>;
	let mut v541: R<1>;
	let mut v542: bool;
	let mut v563: bool;
	let mut v753: R<1>;
	let mut v756: R<1>;
	let mut v749: R<1>;
	let mut v750: bool;
	let mut v1509: R<1>;
	let mut v1511: R<1>;
	let mut v1517: R<1>;
	let mut v1523: R<1>;
	let mut v1525: R<2>;
	let mut v1526: R<2>;
	let mut v1531: R<1>;
	let mut v1533: R<2>;
	let mut v1534: R<2>;
	let mut v1541: R<1>;
	let mut v544: R<1>;
	let mut v545: R<1>;
	let mut v548: R<1>;
	let mut v568: R<1>;
	let mut v571: R<1>;
	let mut v572: R<1>;
	let mut v573: bool;
	let mut v565: R<1>;
	let mut v757: R<1>;
	let mut v758: R<1>;
	let mut v760: R<1>;
	let mut v761: R<1>;
	let mut v762: R<1>;
	let mut v763: R<1>;
	let mut v765: R<1>;
	let mut v766: R<1>;
	let mut v769: R<1>;
	let mut v771: R<1>;
	let mut v772: u32;
	let mut v773: R<1>;
	let mut v774: R<1>;
	let mut v775: R<1>;
	let mut v776: R<1>;
	let mut v777: R<1>;
	let mut v1331: u32;
	let mut v549: R<1>;
	let mut v550: R<1>;
	let mut v551: R<1>;
	let mut v552: R<1>;
	let mut v553: bool;
	let mut v576: u64;
	let mut v579: R<1>;
	let mut v580: R<1>;
	let mut v581: R<1>;
	let mut v582: bool;
	let mut v566: R<1>;
	let mut v600: R<1>;
	let mut v601: u32;
	let mut v602: R<1>;
	let mut v778: bool;
	let mut v1543: u32;
	let mut v555: u32;
	let mut v585: R<1>;
	let mut v587: R<1>;
	let mut v590: R<1>;
	let mut v603: bool;
	let mut v789: R<1>;
	let mut v790: R<1>;
	let mut v791: bool;
	let mut v780: R<1>;
	let mut v781: R<1>;
	let mut v782: R<1>;
	let mut v783: R<1>;
	let mut v784: R<1>;
	let mut v591: R<1>;
	let mut v592: R<1>;
	let mut v593: R<1>;
	let mut v594: R<1>;
	let mut v595: bool;
	let mut v607: R<1>;
	let mut v610: R<1>;
	let mut v611: R<1>;
	let mut v612: bool;
	let mut v605: R<1>;
	let mut v794: R<2>;
	let mut v795: R<1>;
	let mut v796: R<1>;
	let mut v799: R<1>;
	let mut v800: R<1>;
	let mut v801: R<1>;
	let mut v802: R<1>;
	let mut v803: R<1>;
	let mut v804: bool;
	let mut v785: R<1>;
	let mut v786: bool;
	let mut v597: u32;
	let mut v615: u64;
	let mut v619: R<1>;
	let mut v620: R<1>;
	let mut v621: R<1>;
	let mut v622: R<1>;
	let mut v623: bool;
	let mut v807: R<1>;
	let mut v808: R<1>;
	let mut v809: R<1>;
	let mut v810: bool;
	let mut v813: R<1>;
	let mut v814: R<1>;
	let mut v834: R<1>;
	let mut v835: R<1>;
	let mut v836: bool;
	let mut v626: u32;
	let mut v629: R<1>;
	let mut v630: R<1>;
	let mut v633: R<1>;
	let mut v816: R<2>;
	let mut v817: R<1>;
	let mut v819: R<1>;
	let mut v822: R<1>;
	let mut v839: R<1>;
	let mut v840: R<1>;
	let mut v843: R<1>;
	let mut v634: R<1>;
	let mut v635: R<1>;
	let mut v636: bool;
	let mut v823: R<1>;
	let mut v824: R<1>;
	let mut v825: R<1>;
	let mut v827: R<1>;
	let mut v828: R<1>;
	let mut v829: R<1>;
	let mut v831: u32;
	let mut v844: R<1>;
	let mut v845: bool;
	let mut v640: R<1>;
	let mut v641: u32;
	let mut v642: R<1>;
	let mut v854: R<1>;
	let mut v855: u32;
	let mut v856: R<1>;
	let mut v849: R<1>;
	let mut v850: R<1>;
	let mut v851: R<1>;
	let mut v852: R<1>;
	let mut v643: bool;
	let mut v857: bool;
	let mut v652: bool;
	let mut v645: R<1>;
	let mut v878: bool;
	let mut v859: R<1>;
	let mut v917: R<1>;
	let mut v918: R<1>;
	let mut v919: R<1>;
	let mut v922: R<1>;
	let mut v923: R<1>;
	let mut v924: R<1>;
	let mut v925: R<1>;
	let mut v926: R<1>;
	let mut v927: R<1>;
	let mut v928: R<1>;
	let mut v930: R<1>;
	let mut v932: R<1>;
	let mut v933: R<1>;
	let mut v935: R<1>;
	let mut v936: R<1>;
	let mut v937: bool;
	let mut v940: R<1>;
	let mut v941: R<1>;
	let mut v942: R<1>;
	let mut v943: R<1>;
	let mut v944: R<1>;
	let mut v656: R<1>;
	let mut v659: R<1>;
	let mut v646: R<1>;
	let mut v648: R<1>;
	let mut v649: R<1>;
	let mut v650: R<1>;
	let mut v882: R<1>;
	let mut v885: R<1>;
	let mut v860: R<1>;
	let mut v862: R<1>;
	let mut v863: R<1>;
	let mut v864: R<1>;
	let mut v865: R<1>;
	let mut v866: R<1>;
	let mut v867: R<1>;
	let mut v869: R<1>;
	let mut v870: R<1>;
	let mut v871: R<1>;
	let mut v872: R<1>;
	let mut v873: R<1>;
	let mut v874: R<1>;
	let mut v875: R<1>;
	let mut v876: R<1>;
	let mut v949: R<1>;
	let mut v952: R<1>;
	let mut v953: R<1>;
	let mut v954: R<1>;
	let mut v955: bool;
	let mut v945: R<1>;
	let mut v946: R<1>;
	let mut v947: bool;
	let mut v660: R<1>;
	let mut v661: R<1>;
	let mut v662: bool;
	let mut v886: R<1>;
	let mut v887: R<1>;
	let mut v888: bool;
	let mut v958: R<1>;
	let mut v959: R<1>;
	let mut v960: bool;
	let mut v963: R<1>;
	let mut v993: R<1>;
	let mut v996: R<1>;
	let mut v997: R<1>;
	let mut v998: bool;
	let mut v664: R<1>;
	let mut v667: R<1>;
	let mut v668: R<1>;
	let mut v669: R<1>;
	let mut v674: R<1>;
	let mut v675: R<1>;
	let mut v676: R<1>;
	let mut v677: bool;
	let mut v894: u64;
	let mut v895: u32;
	let mut v897: bool;
	let mut v977: R<1>;
	let mut v978: R<1>;
	let mut v979: R<1>;
	let mut v980: bool;
	let mut v983: R<1>;
	let mut v966: R<1>;
	let mut v967: R<1>;
	let mut v968: R<1>;
	let mut v969: R<1>;
	let mut v972: R<1>;
	let mut v973: R<1>;
	let mut v975: R<1>;
	let mut v1002: R<1>;
	let mut v1003: R<1>;
	let mut v1004: bool;
	let mut v1007: R<1>;
	let mut v1008: R<1>;
	let mut v680: R<1>;
	let mut v681: R<1>;
	let mut v684: R<1>;
	let mut v900: u32;
	let mut v903: R<1>;
	let mut v906: R<1>;
	let mut v986: R<1>;
	let mut v987: R<1>;
	let mut v990: R<1>;
	let mut v984: R<1>;
	let mut v1016: R<1>;
	let mut v1017: R<1>;
	let mut v1019: R<1>;
	let mut v1020: R<1>;
	let mut v1022: R<1>;
	let mut v1023: R<1>;
	let mut v1027: R<1>;
	let mut v1030: R<1>;
	let mut v1009: R<1>;
	let mut v1011: R<1>;
	let mut v1012: R<1>;
	let mut v1013: bool;
	let mut v685: R<1>;
	let mut v686: R<1>;
	let mut v687: bool;
	let mut v907: R<1>;
	let mut v908: R<1>;
	let mut v909: R<1>;
	let mut v910: R<1>;
	let mut v911: bool;
	let mut v991: R<1>;
	let mut v1032: R<1>;
	let mut v1033: R<1>;
	let mut v1034: bool;
	let mut v1115: R<1>;
	let mut v1118: R<1>;
	let mut v1119: R<1>;
	let mut v1122: R<1>;
	let mut v689: R<1>;
	let mut v691: R<1>;
	let mut v694: R<1>;
	let mut v913: u32;
	let mut v1036: R<2>;
	let mut v1037: R<1>;
	let mut v1039: R<1>;
	let mut v1040: R<1>;
	let mut v1041: bool;
	let mut v1044: R<1>;
	let mut v1123: R<1>;
	let mut v1125: R<1>;
	let mut v1131: R<1>;
	let mut v1133: R<2>;
	let mut v1138: R<1>;
	let mut v1144: R<1>;
	let mut v1146: R<2>;
	let mut v1147: R<2>;
	let mut v1152: R<1>;
	let mut v1154: R<2>;
	let mut v1155: R<2>;
	let mut v1160: R<1>;
	let mut v1165: R<1>;
	let mut v1166: u32;
	let mut v1167: R<1>;
	let mut v695: R<1>;
	let mut v696: R<1>;
	let mut v697: R<1>;
	let mut v698: R<1>;
	let mut v699: bool;
	let mut v1051: R<2>;
	let mut v1052: R<1>;
	let mut v1054: R<1>;
	let mut v1055: R<1>;
	let mut v1056: bool;
	let mut v1046: R<1>;
	let mut v1047: R<1>;
	let mut v1048: R<1>;
	let mut v1049: bool;
	let mut v1168: bool;
	let mut v701: u32;
	let mut v1061: R<1>;
	let mut v1064: R<1>;
	let mut v1066: R<1>;
	let mut v1067: R<1>;
	let mut v1068: R<1>;
	let mut v1069: R<1>;
	let mut v1070: bool;
	let mut v1097: R<1>;
	let mut v1100: R<1>;
	let mut v1208: R<1>;
	let mut v1209: R<1>;
	let mut v1210: bool;
	let mut v1170: R<1>;
	let mut v1074: R<1>;
	let mut v1076: R<1>;
	let mut v1077: R<1>;
	let mut v1079: R<1>;
	let mut v1080: R<1>;
	let mut v1082: R<1>;
	let mut v1083: R<1>;
	let mut v1088: R<1>;
	let mut v1091: R<1>;
	let mut v1105: R<1>;
	let mut v1106: R<1>;
	let mut v1107: R<1>;
	let mut v1108: R<1>;
	let mut v1109: R<1>;
	let mut v1110: R<1>;
	let mut v1111: R<1>;
	let mut v1213: R<2>;
	let mut v1214: R<1>;
	let mut v1216: R<1>;
	let mut v1217: R<1>;
	let mut v1218: R<1>;
	let mut v1219: R<1>;
	let mut v1221: R<1>;
	let mut v1223: R<1>;
	let mut v1225: R<2>;
	let mut v1228: R<1>;
	let mut v1229: R<1>;
	let mut v1230: bool;
	let mut v1172: R<1>;
	let mut v1175: R<1>;
	let mut v1177: R<2>;
	let mut v1179: R<1>;
	let mut v1181: R<1>;
	let mut v1183: R<1>;
	let mut v1187: R<1>;
	let mut v1188: R<1>;
	let mut v1194: R<1>;
	let mut v1201: R<1>;
	let mut v1203: R<1>;
	let mut v1204: R<1>;
	let mut v1205: R<1>;
	let mut v1092: R<1>;
	let mut v1093: R<1>;
	let mut v1094: R<1>;
	let mut v1233: R<2>;
	let mut v1234: R<1>;
	let mut v1235: R<1>;
	let mut v1238: R<1>;
	let mut v1239: R<1>;
	let mut v1240: R<1>;
	let mut v1241: R<1>;
	let mut v1244: R<1>;
	let mut v1246: R<2>;
	let mut v1247: R<1>;
	let mut v1248: R<1>;
	let mut v1249: bool;
	let mut v1252: R<1>;
	let mut v1253: R<1>;
	let mut v1292: R<1>;
	let mut v1293: R<1>;
	let mut v1294: R<1>;
	let mut v1295: R<1>;
	let mut v1296: R<1>;
	let mut v1297: R<1>;
	let mut v1298: bool;
	let mut v1254: R<1>;
	let mut v1256: R<1>;
	let mut v1259: R<1>;
	let mut v1260: R<1>;
	let mut v1263: R<1>;
	let mut v1267: R<1>;
	let mut v1273: R<1>;
	let mut v1275: R<2>;
	let mut v1276: R<2>;
	let mut v1281: R<1>;
	let mut v1283: R<2>;
	let mut v1284: R<2>;
	let mut v1289: R<1>;
	let mut v1290: bool;
	let mut v1302: R<1>;
	let mut v1305: R<1>;
	let mut v1306: R<1>;
	let mut v1307: R<1>;
	let mut v1308: bool;
	let mut v1328: u32;
	let mut v1311: R<1>;
	let mut v1314: R<1>;
	let mut v1315: bool;
	let mut v1318: R<1>;
	let mut v1319: R<1>;
	let mut v1322: R<1>;
	let mut v1325: R<1>;
	'b4: {
		v25 = k;
		v35 = R([vdupq_n_u32(0); 1]);
		v37 = 0u32;
		v57 = (((a0.wrapping_add(204u64) as u64)) as *const u32).read_unaligned();
		v58 = fla((fp as u64).wrapping_add(8960), 56);
		v59 = i38ab2820378339af(cx, fp.wrapping_add(23040), v25, splat64(a0 as u64), splat64(a1 as u64), a2, a3, v58);
		v61 = ceq_r(v59, R([vdupq_n_u32(0); 1]));
		v62 = and_r(v25, v61);
		v63 = bic_r(v25, v62);
		v64 = any(&v63);
		if v64 {
			v66 = ld_u64(((fp as u64).wrapping_add(8960)) as *const u8, iota(0), 56);
			v67 = fla((fp as u64).wrapping_add(8968), 56);
			v68 = ld_u64(((fp as u64).wrapping_add(8968)) as *const u8, iota(0), 56);
			v69 = fla((fp as u64).wrapping_add(9008), 56);
			v70 = ld_u32(((fp as u64).wrapping_add(9008)) as *const u8, iota(0), 56);
			v71 = id6a55e61f3cbab74(cx, fp.wrapping_add(23040), v63, a0, a1, v66, v68);
			v72 = i72299ba9a908f3a5(cx, fp.wrapping_add(23040), v63, splat64(a1 as u64), v58);
			v73 = id6fb7933b1298ad3(cx, fp.wrapping_add(23040), v63, splat64(a0 as u64), splat64(a1 as u64), v58);
			v74 = i400d9b9c38a261d5(cx, fp.wrapping_add(23040), v63, splat64(a1 as u64), v58);
			v76 = (((a1.wrapping_add(424u64) as u64)) as *const u32).read_unaligned();
			v77 = (v76 as i64);
			v79 = (((a1.wrapping_add(420u64) as u64)) as *const u32).read_unaligned();
			v80 = (v79 as i64);
			v82 = (((a1.wrapping_add(428u64) as u64)) as *const u32).read_unaligned();
			v83 = (v82 as i64);
			(v88, v89, v90, v91) = (v63, 0u32, splat(0u32 as u32), splat(4294967295u32 as u32));
			'l3: loop {
				'b9: {
					v92 = any(&v88);
					if v92 {
						v130 = clt_r(splat(v89 as u32), v70);
						v131 = and_r(v88, v130);
						v132 = any(&v131);
						if v132 {
							'b14: {
								v135 = fla((fp as u64).wrapping_add(30208), 56);
								cpyb((fp as u64).wrapping_add(30208), (fp as u64).wrapping_add(8960), &v131, 56);
								v137 = cne_r(a7, splat(4294967295u32 as u32));
								v140 = and_r(v137, splat(if ((v89 < 64u32)) { u32::MAX } else { 0 }));
								v141 = and_r(v131, v140);
								v142 = bic_r(v131, v140);
								v143 = 4u32.wrapping_mul(v89);
								v144 = add_r(a7, splat(v143 as u32));
								v147 = ld_u32(base_on(&v141, 0u64.wrapping_add((a5 as u64))), ix_on(v141, v144), 1);
								v148 = any(&v142);
								if v148 {
									v151 = ic083f3ea8343b8a6(cx, fp.wrapping_add(33280), v142, splat64(a0 as u64), splat64(a1 as u64), v135, splat(v89 as u32));
									v152 = bsl_r(v142, v151, v147);
									v155 = v152;
									break 'b14;
								} else {
									v155 = v147;
									break 'b14;
								}
							}
							'b24: {
								v156 = i2073a69d612c5f3a(cx, fp.wrapping_add(23040), v131, splat64(a0 as u64), splat64(a1 as u64), v58, splat64(a5 as u64), a7, splat(v89 as u32), v155);
								v157 = i3e2acf600683c08c(cx, fp.wrapping_add(23040), v131, a1, v156);
								v159 = ceq_r(v157, R([vdupq_n_u32(0); 1]));
								v160 = and_r(v131, v159);
								v161 = any(&v160);
								if v161 {
									v164 = bsl_r(v160, add_r(v90, splat(1u32 as u32)), v90);
									v165 = fla((fp as u64).wrapping_add(9004), 56);
									v166 = ld_u32(((fp as u64).wrapping_add(9004)) as *const u8, iota(0), 56);
									v167 = cgt_r(v166, splat(0u32 as u32));
									v168 = v167;
									v169 = and_r(v160, v168);
									v170 = ld_u32(((fp as u64).wrapping_add(9004)) as *const u8, iota(0), 56);
									v173 = and_r(v167, ceq_r(v164, v170));
									v174 = and_r(v160, v173);
									v175 = bsl_r(v174, splat(v89 as u32), v91);
									(v178, v179) = (v164, v175);
									break 'b24;
								} else {
									(v178, v179) = (v90, v91);
									break 'b24;
								}
							}
							v180 = bic_r(v131, v62);
							v181 = any(&v180);
							if v181 {
								v183 = v89.wrapping_add(1u32);
								(v88, v89, v90, v91) = (v180, v183, v178, v179);
								continue 'l3;
							} else {
								(v94, v95) = (v178, v179);
								break 'b9;
							}
						} else {
							(v94, v95) = (v90, v91);
							break 'b9;
						}
					} else {
						(v94, v95) = (v90, v91);
						break 'b9;
					}
				}
				'b15: {
					v96 = fla((fp as u64).wrapping_add(8988), 56);
					v97 = ld_u32(((fp as u64).wrapping_add(8988)) as *const u8, iota(0), 56);
					v98 = ceq_r(v97, splat(0u32 as u32));
					v99 = ceq_r(v71, R([vdupq_n_u32(0); 1]));
					v100 = and_r(v98, v99);
					v101 = v100;
					v102 = and_r(v63, v101);
					v103 = fla((fp as u64).wrapping_add(9004), 56);
					v104 = ld_u32(((fp as u64).wrapping_add(9004)) as *const u8, iota(0), 56);
					v107 = and_r(v100, ceq_r(v104, add_r(v94, splat(1u32 as u32))));
					v108 = add_r(a4, splat(0u32 as u32));
					v110 = add64(splat64(a1 as u64), cat_w(v108, R([vdupq_n_u32(0); 1])));
					stg_u32_o((0u64.wrapping_add((a1 as u64))) as *mut u8, v108, 1, v63, (lo::<1, 2>(v66)));
					v113 = add_r(a4, splat(4u32 as u32));
					v115 = add64(splat64(a1 as u64), cat_w(v113, R([vdupq_n_u32(0); 1])));
					stg_u32_o((0u64.wrapping_add((a1 as u64))) as *mut u8, v113, 1, v63, (lo::<1, 2>(v68)));
					v118 = add_r(a4, splat(8u32 as u32));
					v120 = add64(splat64(a1 as u64), cat_w(v118, R([vdupq_n_u32(0); 1])));
					v121 = lo::<1, 2>(v72);
					stg_u32_o((0u64.wrapping_add((a1 as u64))) as *mut u8, v118, 1, v63, v121);
					v123 = add_r(a4, splat(12u32 as u32));
					v125 = add64(splat64(a1 as u64), cat_w(v123, R([vdupq_n_u32(0); 1])));
					v126 = v66;
					if ((v57 == 4294967295u32)) {
						v188 = splat(4294967295u32 as u32);
						break 'b15;
					} else {
						if v64 {
							v251 = i398a8203369b8a07(cx, fp.wrapping_add(31232), v63, a0, v57, 0u32, v126);
							v253 = ceq_r(v251, splat(4294967295u32 as u32));
							v254 = bic_r(v63, v253);
							v255 = any(&v254);
							if v255 {
								v258 = i13b7b439943db71b(cx, fp.wrapping_add(31232), v254, a0, v57, v251, 1u32);
								v260 = bsl_r(v254, (lo::<1, 2>(v258)), splat(4294967295u32 as u32));
								v188 = v260;
								break 'b15;
							} else {
								v188 = splat(4294967295u32 as u32);
								break 'b15;
							}
						} else {
							v188 = splat(v37 as u32);
							break 'b15;
						}
					}
				}
				'b26: {
					stg_u32_o((0u64.wrapping_add((a1 as u64))) as *mut u8, v123, 1, v63, v188);
					v190 = add_r(a4, splat(16u32 as u32));
					stg_u32_o((0u64.wrapping_add((a1 as u64))) as *mut u8, v190, 1, v63, v95);
					v194 = v71;
					v195 = bic_r(v63, v194);
					v196 = v107;
					v197 = bic_r(v195, v196);
					v199 = bsl_r(v195, bsl_r(v197, splat(1u32 as u32), splat(2u32 as u32)), splat(0u32 as u32));
					v200 = ld_u32(((fp as u64).wrapping_add(8988)) as *const u8, iota(0), 56);
					v202 = ceq_r(v200, splat(1u32 as u32));
					v203 = and_r(v63, v202);
					v204 = bic_r(v203, v194);
					v206 = bsl_r(v203, bsl_r(v204, splat(3u32 as u32), splat(5u32 as u32)), v199);
					v207 = ld_u32(((fp as u64).wrapping_add(8988)) as *const u8, iota(0), 56);
					v209 = ceq_r(v207, splat(2u32 as u32));
					v210 = and_r(v63, v209);
					v211 = bic_r(v210, v194);
					v213 = bsl_r(v210, bsl_r(v211, splat(4u32 as u32), splat(6u32 as u32)), v206);
					v214 = add_r(a4, splat(20u32 as u32));
					stg_u32_o((0u64.wrapping_add((a1 as u64))) as *mut u8, v214, 1, v63, v213);
					v218 = add_r(a4, splat(24u32 as u32));
					v220 = add64(splat64(a1 as u64), cat_w(v218, R([vdupq_n_u32(0); 1])));
					v221 = bic_r(v63, v196);
					stg_u32_o((0u64.wrapping_add((a1 as u64))) as *mut u8, v218, 1, v63, add_r(v70, bsl_r(v221, splat(0u32 as u32), splat(1u32 as u32))));
					v225 = add_r(a4, splat(28u32 as u32));
					v227 = add64(splat64(a1 as u64), cat_w(v225, R([vdupq_n_u32(0); 1])));
					{ let i = words1(v225); stj_u32(v63, splat(0u32 as u32), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
					v229 = add_r(a4, splat(32u32 as u32));
					stg_u32_o((0u64.wrapping_add((a1 as u64))) as *mut u8, v229, 1, v63, v73);
					v233 = add_r(a4, splat(36u32 as u32));
					stg_u32_o((0u64.wrapping_add((a1 as u64))) as *mut u8, v233, 1, v63, a2);
					v237 = add_r(a4, splat(40u32 as u32));
					stg_u32_o((0u64.wrapping_add((a1 as u64))) as *mut u8, v237, 1, v63, a3);
					v241 = add_r(a4, splat(44u32 as u32));
					stg_u32_o((0u64.wrapping_add((a1 as u64))) as *mut u8, v241, 1, v63, splat(0u32 as u32));
					v245 = fla((fp as u64).wrapping_add(14592), 4);
					v1559 = (fp as u64).wrapping_add(14592);
					{ let v = splat(0u32 as u32); { let o: R<1> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(14592)).wrapping_add(0) as *const u32).add(16 * r)))); let w: R<1> = bsl_r(v63, v, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(14592)).wrapping_add(0) as *mut u32).add(16 * r), w.0[r]); } } }
					v247 = and_r(v63, v196);
					v248 = any(&v247);
					if v248 {
						v263 = add_r(a4, splat(48u32 as u32));
						stg_u32_o((0u64.wrapping_add((a1 as u64))) as *mut u8, v263, 1, v247, splat(7u32 as u32));
						v267 = add_r(a4, splat(52u32 as u32));
						stg_u32_o((0u64.wrapping_add((a1 as u64))) as *mut u8, v267, 1, v247, v121);
						v271 = add_r(a4, splat(56u32 as u32));
						stg_u32_o((0u64.wrapping_add((a1 as u64))) as *mut u8, v271, 1, v247, v73);
						v275 = add_r(a4, splat(60u32 as u32));
						stg_u32_o((0u64.wrapping_add((a1 as u64))) as *mut u8, v275, 1, v247, splat(511u32 as u32));
						v279 = add_r(a4, splat(64u32 as u32));
						stg_u32_o((0u64.wrapping_add((a1 as u64))) as *mut u8, v279, 1, v247, splat(4294967295u32 as u32));
						v283 = add_r(a4, splat(68u32 as u32));
						stg_u32_o((0u64.wrapping_add((a1 as u64))) as *mut u8, v283, 1, v247, splat(4294967295u32 as u32));
						v287 = add_r(a4, splat(72u32 as u32));
						stg_u32_o((0u64.wrapping_add((a1 as u64))) as *mut u8, v287, 1, v247, splat(0u32 as u32));
						(v300, v301, v302, v303, v304) = (v247, 0u32, splat(0u32 as u32), v62, splat(0u32 as u32));
						'l25: loop {
							'b35: {
								v305 = any(&v300);
								if v305 {
									v314 = clt_r(splat(v301 as u32), v73);
									v315 = and_r(v300, v314);
									v316 = any(&v315);
									if v316 {
										'b45: {
											v319 = fla((fp as u64).wrapping_add(15872), 8);
											v320 = id06bd32b6e115046(cx, fp.wrapping_add(23040), v315, splat64(a0 as u64), splat64(a1 as u64), v58, v301, v319);
											v322 = 20u32.wrapping_add(4u32.wrapping_mul(v301));
											v323 = 4u32.wrapping_mul(v322);
											v324 = add_r(a4, splat(v323 as u32));
											v326 = add64(splat64(a1 as u64), cat_w(v324, R([vdupq_n_u32(0); 1])));
											{ let i = words1(v324); stj_u32(v315, splat(0u32 as u32), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
											v329 = ceq_r(v320, splat(1u32 as u32));
											v330 = and_r(v315, v329);
											v331 = bic_r(v315, v329);
											v332 = any(&v330);
											if v332 {
												v335 = ld64n((fp as u64).wrapping_add(15872) as u64);
												v336 = i063c1a788acef3ac(cx, fp.wrapping_add(23040), v330, a1, a4, splat(v322 as u32), v335);
												v338 = cne_r(v336, splat(4294967295u32 as u32));
												v339 = and_r(v330, v338);
												v340 = bic_r(v330, v338);
												v341 = bsl_r(v339, splat(3u32 as u32), v320);
												v344 = add_r(a4, mul_r(splat(4u32 as u32), add_r(v336, splat(1u32 as u32))));
												v347 = ld_u32(base_on(&v339, 0u64.wrapping_add((a1 as u64))), ix_on(v339, v344), 1);
												v348 = bsl_r(v339, v347, splat(0u32 as u32));
												v349 = any(&v340);
												if v349 {
													v370 = bsl_r(v340, splat(((65024u32 | v301.wrapping_shl(16u32 as u32))) as u32), v348);
													(v352, v353) = (v341, v370);
													break 'b45;
												} else {
													(v352, v353) = (v341, v348);
													break 'b45;
												}
											} else {
												(v352, v353) = (v320, splat(0u32 as u32));
												break 'b45;
											}
										}
										'b55: {
											v355 = ceq_r(v352, splat(6u32 as u32));
											v356 = and_r(v331, v355);
											v357 = bic_r(v331, v355);
											v358 = bsl_r(v356, splat(6u32 as u32), v302);
											v359 = orr_r(v303, v356);
											v361 = ceq_r(v352, splat(0u32 as u32));
											v362 = and_r(v357, v361);
											v363 = bsl_r(v362, splat(8u32 as u32), v358);
											v364 = orr_r(v359, v362);
											v365 = bic_r(v315, v364);
											v366 = any(&v365);
											if v366 {
												v373 = ceq_r(v352, splat(4u32 as u32));
												v376 = orr_r(v373, ceq_r(v352, splat(5u32 as u32)));
												v377 = and_r(v365, v376);
												v380 = bsl_r(v377, orr_r(v304, splat(1u32.wrapping_shl(v301 as u32) as u32)), v304);
												{ let i = words1(v324); stj_u32(v365, v352, |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
												v383 = 4u32.wrapping_mul(v322.wrapping_add(1u32));
												v384 = add_r(a4, splat(v383 as u32));
												{ let i = words1(v384); stj_u32(v365, v353, |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
												v389 = 4u32.wrapping_mul(v322.wrapping_add(2u32));
												v390 = add_r(a4, splat(v389 as u32));
												v392 = add64(splat64(a1 as u64), cat_w(v390, R([vdupq_n_u32(0); 1])));
												v393 = ld64n((fp as u64).wrapping_add(15872) as u64);
												{ let i = words1(v390); stj_u32(v365, (lo::<1, 2>(v393)), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
												v397 = 4u32.wrapping_mul(v322.wrapping_add(3u32));
												v398 = add_r(a4, splat(v397 as u32));
												v400 = add64(splat64(a1 as u64), cat_w(v398, R([vdupq_n_u32(0); 1])));
												v401 = ld64n((fp as u64).wrapping_add(15872) as u64);
												{ let i = words1(v398); stj_u32(v365, (lo::<1, 2>(shr64(v401, (32u64 as u32) % 64))), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
												v408 = v380;
												break 'b55;
											} else {
												v408 = v304;
												break 'b55;
											}
										}
										if v366 {
											v410 = v301.wrapping_add(1u32);
											(v300, v301, v302, v303, v304) = (v365, v410, v363, v364, v408);
											continue 'l25;
										} else {
											(v307, v308, v309) = (v364, v408, v363);
											break 'b35;
										}
									} else {
										(v307, v308, v309) = (v303, v304, v302);
										break 'b35;
									}
								} else {
									(v307, v308, v309) = (v303, v304, v302);
									break 'b35;
								}
							}
							v310 = bic_r(v247, v307);
							v311 = any(&v310);
							if v311 {
								v413 = add_r(a4, splat(76u32 as u32));
								stg_u32_o((0u64.wrapping_add((a1 as u64))) as *mut u8, v413, 1, v310, v308);
								v420 = bsl_r(v310, add_r(splat(12u32 as u32), add_r(splat(8u32 as u32), mul_r(splat(4u32 as u32), v73))), splat(12u32 as u32));
								{ let v = splat(1u32 as u32); { let o: R<1> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(14592)).wrapping_add(0) as *const u32).add(16 * r)))); let w: R<1> = bsl_r(v310, v, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(14592)).wrapping_add(0) as *mut u32).add(16 * r), w.0[r]); } } }
								v422 = bsl_r(v310, splat(if false { u32::MAX } else { 0 }), splat(if true { u32::MAX } else { 0 }));
								(v293, v294, v295, v296) = (v307, v420, v309, v422);
								break 'b26;
							} else {
								(v293, v294, v295, v296) = (v307, splat(12u32 as u32), v309, splat(if true { u32::MAX } else { 0 }));
								break 'b26;
							}
						}
					} else {
						(v293, v294, v295, v296) = (v62, splat(12u32 as u32), splat(0u32 as u32), splat(if true { u32::MAX } else { 0 }));
						break 'b26;
					}
				}
				v297 = bic_r(v63, v293);
				v298 = any(&v297);
				if v298 {
					(v427, v428, v429, v430, v431, v432, v433, v434, v435) = (v297, 0u32, splat64(0u64 as u64), v294, v293, v295, splat(v37 as u32), splat(v37 as u32), v296);
					'l36: loop {
						'b48: {
							v436 = any(&v427);
							if v436 {
								v445 = clt_r(splat(v428 as u32), v70);
								v446 = and_r(v427, v445);
								v447 = any(&v446);
								if v447 {
									'b56: {
										v450 = (v428 == 0u32);
										if v450 {
											v454 = bsl_r(v446, cne_r(v95, splat(4294967295u32 as u32)), splat(if v450 { u32::MAX } else { 0 }));
											v457 = v454;
											break 'b56;
										} else {
											v457 = splat(if v450 { u32::MAX } else { 0 });
											break 'b56;
										}
									}
									'b66: {
										v458 = v457;
										v459 = and_r(v446, v458);
										v460 = bic_r(v446, v458);
										v461 = bsl_r(v459, v95, splat(4294967295u32 as u32));
										v462 = any(&v460);
										if v462 {
											'b69: {
												v464 = (v428 > 0u32);
												if v464 {
													v491 = splat(if v464 { u32::MAX } else { 0 });
													break 'b69;
												} else {
													v489 = bsl_r(v460, cne_r(v95, splat(4294967295u32 as u32)), splat(if v464 { u32::MAX } else { 0 }));
													v491 = v489;
													break 'b69;
												}
											}
											v492 = orr_r(v491, v107);
											(v494, v495, v496) = (v460, 0u32, v461);
											'l73: loop {
												'b86: {
													v497 = any(&v494);
													if v497 {
														v506 = clt_r(splat(v495 as u32), v70);
														v510 = and_r(and_r(v506, ceq_r(v496, splat(4294967295u32 as u32))), v492);
														v511 = and_r(v494, v510);
														v512 = any(&v511);
														if v512 {
															'b99: {
																v515 = fla((fp as u64).wrapping_add(30208), 56);
																cpyb((fp as u64).wrapping_add(30208), (fp as u64).wrapping_add(8960), &v511, 56);
																v517 = cne_r(a7, splat(4294967295u32 as u32));
																v520 = and_r(v517, splat(if ((v495 < 64u32)) { u32::MAX } else { 0 }));
																v521 = and_r(v511, v520);
																v522 = bic_r(v511, v520);
																v523 = 4u32.wrapping_mul(v495);
																v524 = add_r(a7, splat(v523 as u32));
																v527 = ld_u32(base_on(&v521, 0u64.wrapping_add((a5 as u64))), ix_on(v521, v524), 1);
																v528 = any(&v522);
																if v528 {
																	v531 = ic083f3ea8343b8a6(cx, fp.wrapping_add(33280), v522, splat64(a0 as u64), splat64(a1 as u64), v515, splat(v495 as u32));
																	v532 = bsl_r(v522, v531, v527);
																	v535 = v532;
																	break 'b99;
																} else {
																	v535 = v527;
																	break 'b99;
																}
															}
															'b114: {
																v536 = (v495 as u64);
																v539 = eq64(and_r(shr64(v429, (v536 as u32) % 64), splat64(1u64 as u64)), splat64(0u64 as u64));
																v540 = v539;
																v541 = and_r(v511, v540);
																v542 = any(&v541);
																if v542 {
																	v544 = i8ffa024a88dc63cf(cx, fp.wrapping_add(23040), v541, splat64(a0 as u64), splat64(a1 as u64), v58, a4, v430, splat64(a5 as u64), a7, v495, v535, v71, v107, v72);
																	v545 = bsl_r(v541, v544, v539);
																	v548 = v545;
																	break 'b114;
																} else {
																	v548 = v539;
																	break 'b114;
																}
															}
															v549 = v548;
															v550 = and_r(v511, v549);
															v551 = bsl_r(v550, splat(v495 as u32), v496);
															v552 = bic_r(v511, v431);
															v553 = any(&v552);
															if v553 {
																v555 = v495.wrapping_add(1u32);
																(v494, v495, v496) = (v552, v555, v551);
																continue 'l73;
															} else {
																v499 = v551;
																break 'b86;
															}
														} else {
															v499 = v496;
															break 'b86;
														}
													} else {
														v499 = v496;
														break 'b86;
													}
												}
												v500 = bic_r(v460, v431);
												v502 = ceq_r(v499, splat(4294967295u32 as u32));
												v503 = and_r(v500, v502);
												v504 = any(&v503);
												if v504 {
													(v560, v561, v562) = (v503, 0u32, v499);
													'l100: loop {
														'b117: {
															v563 = any(&v560);
															if v563 {
																v568 = clt_r(splat(v561 as u32), v70);
																v571 = and_r(v568, ceq_r(v562, splat(4294967295u32 as u32)));
																v572 = and_r(v560, v571);
																v573 = any(&v572);
																if v573 {
																	'b128: {
																		v576 = (v561 as u64);
																		v579 = eq64(and_r(shr64(v429, (v576 as u32) % 64), splat64(1u64 as u64)), splat64(0u64 as u64));
																		v580 = v579;
																		v581 = and_r(v572, v580);
																		v582 = any(&v581);
																		if v582 {
																			v585 = i6acc8afb8442f86d(cx, fp.wrapping_add(23040), v581, splat64(a0 as u64), splat64(a1 as u64), v58, splat64(a5 as u64), a7, splat(v561 as u32), v429, a4, v430);
																			v587 = bsl_r(v581, ceq_r(v585, R([vdupq_n_u32(0); 1])), v579);
																			v590 = v587;
																			break 'b128;
																		} else {
																			v590 = v579;
																			break 'b128;
																		}
																	}
																	v591 = v590;
																	v592 = and_r(v572, v591);
																	v593 = bsl_r(v592, splat(v561 as u32), v562);
																	v594 = bic_r(v572, v431);
																	v595 = any(&v594);
																	if v595 {
																		v597 = v561.wrapping_add(1u32);
																		(v560, v561, v562) = (v594, v597, v593);
																		continue 'l100;
																	} else {
																		v565 = v593;
																		break 'b117;
																	}
																} else {
																	v565 = v562;
																	break 'b117;
																}
															} else {
																v565 = v562;
																break 'b117;
															}
														}
														v566 = bic_r(v503, v431);
														(v600, v601, v602) = (v566, 0u32, v565);
														'l125: loop {
															'b138: {
																v603 = any(&v600);
																if v603 {
																	v607 = clt_r(splat(v601 as u32), v70);
																	v610 = and_r(v607, ceq_r(v602, splat(4294967295u32 as u32)));
																	v611 = and_r(v600, v610);
																	v612 = any(&v611);
																	if v612 {
																		v615 = (v601 as u64);
																		v619 = eq64(and_r(shr64(v429, (v615 as u32) % 64), splat64(1u64 as u64)), splat64(0u64 as u64));
																		v620 = and_r(v611, v619);
																		v621 = bsl_r(v620, splat(v601 as u32), v602);
																		v622 = bic_r(v611, v431);
																		v623 = any(&v622);
																		if v623 {
																			v626 = v601.wrapping_add(1u32);
																			(v600, v601, v602) = (v622, v626, v621);
																			continue 'l125;
																		} else {
																			v605 = v621;
																			break 'b138;
																		}
																	} else {
																		v605 = v602;
																		break 'b138;
																	}
																} else {
																	v605 = v602;
																	break 'b138;
																}
															}
															'b152: {
																if a8 {
																	v629 = i309121f40a6674e3(cx, fp.wrapping_add(23040), v566, splat64(a0 as u64), splat64(a1 as u64), v58, splat64(a5 as u64), a7, v605);
																	v630 = bsl_r(v566, v629, splat(if a8 { u32::MAX } else { 0 }));
																	v633 = v630;
																	break 'b152;
																} else {
																	v633 = splat(if a8 { u32::MAX } else { 0 });
																	break 'b152;
																}
															}
															v634 = v633;
															v635 = and_r(v566, v634);
															v636 = any(&v635);
															if v636 {
																(v640, v641, v642) = (v635, 0u32, splat(4294967295u32 as u32));
																'l161: loop {
																	'b172: {
																		v643 = any(&v640);
																		if v643 {
																			'b179: {
																				v652 = (v641 < 64u32);
																				if v652 {
																					v656 = bsl_r(v640, ceq_r(v642, splat(4294967295u32 as u32)), splat(if v652 { u32::MAX } else { 0 }));
																					v659 = v656;
																					break 'b179;
																				} else {
																					v659 = splat(if v652 { u32::MAX } else { 0 });
																					break 'b179;
																				}
																			}
																			v660 = v659;
																			v661 = and_r(v640, v660);
																			v662 = any(&v661);
																			if v662 {
																				'b204: {
																					v664 = add_r(a6, splat(v641 as u32));
																					v667 = ld_u8((0u64.wrapping_add((a5 as u64))) as *const u8, ix_on(v661, v664), 1);
																					v668 = v667;
																					v669 = clt_r(v668, v70);
																					v674 = and_r(v669, eq64(and_r(shrv64(v429, and_r(lo::<1, 2>(cat_w(v667, R([vdupq_n_u32(0); 1]))), splat(63))), splat64(1u64 as u64)), splat64(0u64 as u64)));
																					v675 = v674;
																					v676 = and_r(v661, v675);
																					v677 = any(&v676);
																					if v677 {
																						v680 = i309121f40a6674e3(cx, fp.wrapping_add(23040), v676, splat64(a0 as u64), splat64(a1 as u64), v58, splat64(a5 as u64), a7, v668);
																						v681 = bsl_r(v676, v680, v674);
																						v684 = v681;
																						break 'b204;
																					} else {
																						v684 = v674;
																						break 'b204;
																					}
																				}
																				'b217: {
																					v685 = v684;
																					v686 = and_r(v661, v685);
																					v687 = any(&v686);
																					if v687 {
																						v689 = i6acc8afb8442f86d(cx, fp.wrapping_add(23040), v686, splat64(a0 as u64), splat64(a1 as u64), v58, splat64(a5 as u64), a7, v668, v429, a4, v430);
																						v691 = bsl_r(v686, ceq_r(v689, R([vdupq_n_u32(0); 1])), v684);
																						v694 = v691;
																						break 'b217;
																					} else {
																						v694 = v684;
																						break 'b217;
																					}
																				}
																				v695 = v694;
																				v696 = and_r(v661, v695);
																				v697 = bsl_r(v696, v668, v642);
																				v698 = bic_r(v661, v431);
																				v699 = any(&v698);
																				if v699 {
																					v701 = v641.wrapping_add(1u32);
																					(v640, v641, v642) = (v698, v701, v697);
																					continue 'l161;
																				} else {
																					v645 = v697;
																					break 'b172;
																				}
																			} else {
																				v645 = v642;
																				break 'b172;
																			}
																		} else {
																			v645 = v642;
																			break 'b172;
																		}
																	}
																	v646 = bic_r(v635, v431);
																	v648 = cne_r(v645, splat(4294967295u32 as u32));
																	v649 = and_r(v646, v648);
																	v650 = bsl_r(v649, v645, v605);
																	v467 = v650;
																	break 'b66;
																}
															} else {
																v467 = v605;
																break 'b66;
															}
														}
													}
												} else {
													v467 = v499;
													break 'b66;
												}
											}
										} else {
											v467 = v461;
											break 'b66;
										}
									}
									'b74: {
										v471 = bsl_w(v446, orr_r(v429, shlv64(splat64(1u64 as u64), and_r(lo::<1, 2>(cat_w(v467, R([vdupq_n_u32(0); 1]))), splat(63)))), v429);
										v472 = fla((fp as u64).wrapping_add(30208), 56);
										cpyb((fp as u64).wrapping_add(30208), (fp as u64).wrapping_add(8960), &v446, 56);
										v474 = cne_r(a7, splat(4294967295u32 as u32));
										v477 = and_r(v474, clt_r(v467, splat(64u32 as u32)));
										v478 = and_r(v446, v477);
										v479 = bic_r(v446, v477);
										v481 = add_r(a7, mul_r(splat(4u32 as u32), v467));
										v484 = ld_u32(base_on(&v478, 0u64.wrapping_add((a5 as u64))), ix_on(v478, v481), 1);
										v485 = any(&v479);
										if v485 {
											v704 = ic083f3ea8343b8a6(cx, fp.wrapping_add(33280), v479, splat64(a0 as u64), splat64(a1 as u64), v472, v467);
											v705 = bsl_r(v479, v704, v484);
											v708 = v705;
											break 'b74;
										} else {
											v708 = v484;
											break 'b74;
										}
									}
									'b87: {
										v709 = fla((fp as u64).wrapping_add(16128), 4);
										v1557 = (fp as u64).wrapping_add(16128);
										v710 = fla((fp as u64).wrapping_add(16384), 4);
										v1558 = (fp as u64).wrapping_add(16384);
										i5521d0af6603e131(cx, fp.wrapping_add(23040), v446, splat64(a0 as u64), splat64(a1 as u64), v58, v708, v1557, v1558);
										v712 = i2073a69d612c5f3a(cx, fp.wrapping_add(23040), v446, splat64(a0 as u64), splat64(a1 as u64), v58, splat64(a5 as u64), a7, v467, v708);
										v713 = i3f147a6eed717e34(cx, fp.wrapping_add(23040), v446, splat64(a0 as u64), splat64(a1 as u64), v58, splat64(a5 as u64), a7, v467, v708);
										v714 = id2c629805bb178b7(cx, fp.wrapping_add(23040), v446, splat64(a0 as u64), splat64(a1 as u64), v58, splat64(a5 as u64), a7, v467, v708);
										v716 = eq64(v712, splat64(v83 as u64));
										v717 = and_r(v446, v716);
										v718 = any(&v717);
										if v718 {
											v720 = fla((fp as u64).wrapping_add(17408), 4);
											v1560 = (fp as u64).wrapping_add(17408);
											{ let v = v430; { let o: R<1> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(17408)).wrapping_add(0) as *const u32).add(16 * r)))); let w: R<1> = bsl_r(v717, v, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(17408)).wrapping_add(0) as *mut u32).add(16 * r), w.0[r]); } } }
											v722 = i8428801d0d590919(cx, fp.wrapping_add(23040), v717, splat64(a0 as u64), splat64(a1 as u64), v58, a4, v430, splat64(a5 as u64), a7, v467, v708, v1559, v1560);
											v724 = cne_r(v722, splat(0u32 as u32));
											v725 = and_r(v717, v724);
											v726 = bsl_r(v725, v722, v432);
											v727 = orr_r(v431, v725);
											v728 = bic_r(v717, v727);
											v729 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((fp as u64).wrapping_add(17408)).wrapping_add(0) as *const u32).add(16 * r))));
											v730 = bsl_r(v728, v729, v430);
											(v733, v734, v735, v736) = (v728, v727, v730, v726);
											break 'b87;
										} else {
											(v733, v734, v735, v736) = (v35, v431, v430, v432);
											break 'b87;
										}
									}
									'b103: {
										v737 = bic_r(v446, v733);
										v738 = bic_r(v737, v734);
										v739 = any(&v738);
										if v739 {
											'b110: {
												if v450 {
													v753 = bsl_r(v738, cne_r(v95, splat(4294967295u32 as u32)), splat(if v450 { u32::MAX } else { 0 }));
													v756 = v753;
													break 'b110;
												} else {
													v756 = splat(if v450 { u32::MAX } else { 0 });
													break 'b110;
												}
											}
											v757 = ceq_r(v95, splat(4294967295u32 as u32));
											v758 = eq64(v712, splat64(v77 as u64));
											v760 = orr_r(v757, v758);
											v761 = bic_r(v738, v760);
											v762 = v756;
											v763 = bic_r(v761, v762);
											v765 = clt_r(v467, v95);
											v766 = bic_r(v763, v765);
											v769 = bsl_r(v761, bsl_r(v763, bsl_r(v766, splat(3u32 as u32), splat(4u32 as u32)), splat(2u32 as u32)), splat(0u32 as u32));
											(v771, v772, v773, v774, v775, v776, v777) = (v738, 0u32, v736, v734, splat(if false { u32::MAX } else { 0 }), splat(if false { u32::MAX } else { 0 }), v434);
											'l118: loop {
												'b133: {
													v778 = any(&v771);
													if v778 {
														v789 = clt_r(splat(v772 as u32), v714);
														v790 = and_r(v771, v789);
														v791 = any(&v790);
														if v791 {
															'b149: {
																v794 = fla((fp as u64).wrapping_add(18688), 8);
																v795 = ib063d27bd782be86(cx, fp.wrapping_add(23040), v790, splat64(a0 as u64), splat64(a1 as u64), v58, splat64(a5 as u64), a7, v467, v708, splat(v772 as u32), v794);
																v796 = ceq_r(v795, splat(0u32 as u32));
																v799 = orr_r(v796, ceq_r(v795, splat(254u32 as u32)));
																v800 = and_r(v790, v799);
																v801 = bsl_r(v800, splat(8u32 as u32), v773);
																v802 = orr_r(v774, v800);
																v803 = bic_r(v790, v802);
																v804 = any(&v803);
																if v804 {
																	'b153: {
																		v807 = ceq_r(v795, splat(1u32 as u32));
																		v808 = v807;
																		v809 = and_r(v803, v808);
																		v810 = any(&v809);
																		if v810 {
																			v816 = ld64n((fp as u64).wrapping_add(18688) as u64);
																			v817 = i063c1a788acef3ac(cx, fp.wrapping_add(23040), v809, a1, a4, v735, v816);
																			v819 = bsl_r(v809, ceq_r(v817, splat(4294967295u32 as u32)), v807);
																			v822 = v819;
																			break 'b153;
																		} else {
																			v822 = v807;
																			break 'b153;
																		}
																	}
																	v823 = v822;
																	v824 = and_r(v803, v823);
																	v825 = bsl_r(v824, splat(if true { u32::MAX } else { 0 }), v775);
																	v827 = ceq_r(v795, splat(6u32 as u32));
																	v828 = and_r(v803, v827);
																	v829 = bsl_r(v828, splat(if true { u32::MAX } else { 0 }), v776);
																	(v813, v814) = (v825, v829);
																	break 'b149;
																} else {
																	(v813, v814) = (v775, v776);
																	break 'b149;
																}
															}
															if v804 {
																v831 = v772.wrapping_add(1u32);
																(v771, v772, v773, v774, v775, v776, v777) = (v803, v831, v801, v802, v813, v814, v795);
																continue 'l118;
															} else {
																(v780, v781, v782, v783, v784) = (v802, v801, v813, v814, v795);
																break 'b133;
															}
														} else {
															(v780, v781, v782, v783, v784) = (v774, v773, v775, v776, v777);
															break 'b133;
														}
													} else {
														(v780, v781, v782, v783, v784) = (v774, v773, v775, v776, v777);
														break 'b133;
													}
												}
												v785 = bic_r(v738, v780);
												v786 = any(&v785);
												if v786 {
													'b156: {
														v834 = v758;
														v835 = bic_r(v785, v834);
														v836 = any(&v835);
														if v836 {
															v839 = i739bcc51bf7f2e50(cx, fp.wrapping_add(23040), v835, a1, v713, v714);
															v840 = bsl_r(v835, v839, splat(4294967295u32 as u32));
															v843 = v840;
															break 'b156;
														} else {
															v843 = splat(4294967295u32 as u32);
															break 'b156;
														}
													}
													'b163: {
														v844 = and_r(v785, v834);
														v845 = any(&v844);
														if v845 {
															(v854, v855, v856) = (v844, 0u32, splat(4294967295u32 as u32));
															'l162: loop {
																'b175: {
																	v857 = any(&v854);
																	if v857 {
																		'b180: {
																			v878 = (v855 < 6u32);
																			if v878 {
																				v882 = bsl_r(v854, ceq_r(v856, splat(4294967295u32 as u32)), splat(if v878 { u32::MAX } else { 0 }));
																				v885 = v882;
																				break 'b180;
																			} else {
																				v885 = splat(if v878 { u32::MAX } else { 0 });
																				break 'b180;
																			}
																		}
																		v886 = v885;
																		v887 = and_r(v854, v886);
																		v888 = any(&v887);
																		if v888 {
																			'b205: {
																				v894 = a1.wrapping_add(((320u32.wrapping_add(4u32.wrapping_mul(7u32.wrapping_add(v855))) as u64)));
																				v895 = (((v894 as u64)) as *const u32).read_unaligned();
																				v897 = (((v895 as i64)) != (0i64 as i64));
																				if v897 {
																					v900 = (((v894 as u64)) as *const u32).read_unaligned();
																					v903 = bsl_r(v887, eq64(splat64(((v900 as i64)) as u64), v713), splat(if v897 { u32::MAX } else { 0 }));
																					v906 = v903;
																					break 'b205;
																				} else {
																					v906 = splat(if v897 { u32::MAX } else { 0 });
																					break 'b205;
																				}
																			}
																			v907 = v906;
																			v908 = and_r(v887, v907);
																			v909 = bsl_r(v908, splat(v855 as u32), v856);
																			v910 = bic_r(v887, v780);
																			v911 = any(&v910);
																			if v911 {
																				v913 = v855.wrapping_add(1u32);
																				(v854, v855, v856) = (v910, v913, v909);
																				continue 'l162;
																			} else {
																				v859 = v909;
																				break 'b175;
																			}
																		} else {
																			v859 = v856;
																			break 'b175;
																		}
																	} else {
																		v859 = v856;
																		break 'b175;
																	}
																}
																v860 = bic_r(v844, v780);
																v862 = ceq_r(v859, splat(4294967295u32 as u32));
																v863 = and_r(v860, v862);
																v864 = bsl_r(v863, splat(7u32 as u32), v781);
																v865 = orr_r(v780, v863);
																v866 = bic_r(v860, v733);
																v867 = bic_r(v866, v865);
																v869 = orr_r(v782, v783);
																v870 = and_r(v867, v869);
																v871 = bsl_r(v870, splat(5u32 as u32), v864);
																v872 = orr_r(v865, v870);
																v873 = bic_r(v867, v733);
																v874 = bic_r(v873, v872);
																v875 = bsl_r(v874, splat(5u32 as u32), v433);
																v876 = bsl_r(v874, v859, v784);
																(v849, v850, v851, v852) = (v871, v872, v875, v876);
																break 'b163;
															}
														} else {
															(v849, v850, v851, v852) = (v781, v780, v433, v784);
															break 'b163;
														}
													}
													'b178: {
														if v836 {
															v917 = eq64(v712, splat64(v80 as u64));
															v918 = and_r(v835, v917);
															v919 = bic_r(v835, v917);
															v922 = and_r(ceq_r(v756, R([vdupq_n_u32(0); 1])), v782);
															v923 = and_r(v918, v922);
															v924 = bsl_r(v923, splat(4u32 as u32), v849);
															v925 = orr_r(v850, v923);
															v926 = bic_r(v918, v733);
															v927 = bic_r(v926, v925);
															v928 = bic_r(v927, v762);
															v930 = bsl_r(v927, bsl_r(v928, splat(4u32 as u32), splat(1u32 as u32)), v851);
															v932 = ceq_r(v843, splat(4294967295u32 as u32));
															v933 = bic_r(v927, v932);
															v935 = bsl_r(v927, bsl_r(v933, v843, splat(255u32 as u32)), v852);
															v936 = bsl_r(v927, splat(1u32 as u32), splat(0u32 as u32));
															v937 = any(&v919);
															if v937 {
																'b191: {
																	v949 = and_r(v783, v99);
																	v952 = orr_r(v782, and_r(v949, ceq_r(v107, R([vdupq_n_u32(0); 1]))));
																	v953 = v952;
																	v954 = bic_r(v919, v953);
																	v955 = any(&v954);
																	if v955 {
																		'b200: {
																			v958 = v99;
																			v959 = and_r(v954, v958);
																			v960 = any(&v959);
																			if v960 {
																				'b206: {
																					v977 = eq64(v713, v72);
																					v978 = v977;
																					v979 = bic_r(v959, v978);
																					v980 = any(&v979);
																					if v980 {
																						v986 = i218e626ddb110b40(cx, fp.wrapping_add(23040), v979, splat64(a0 as u64), splat64(a5 as u64), a7, v467, v713);
																						v987 = bsl_r(v979, v986, v977);
																						v990 = v987;
																						break 'b206;
																					} else {
																						v990 = v977;
																						break 'b206;
																					}
																				}
																				v991 = bsl_r(v959, v990, v99);
																				v983 = v991;
																				break 'b200;
																			} else {
																				v983 = v99;
																				break 'b200;
																			}
																		}
																		v984 = bsl_r(v954, v983, v952);
																		v963 = v984;
																		break 'b191;
																	} else {
																		v963 = v952;
																		break 'b191;
																	}
																}
																v966 = orr_r(v756, and_r(v963, v435));
																v967 = bic_r(v919, v966);
																v968 = v963;
																v969 = bic_r(v967, v968);
																v972 = bsl_r(v919, bsl_r(v967, bsl_r(v969, splat(3u32 as u32), splat(2u32 as u32)), splat(1u32 as u32)), v930);
																v973 = bic_r(v919, v932);
																v975 = bsl_r(v919, bsl_r(v973, v843, splat(255u32 as u32)), v935);
																(v940, v941, v942, v943, v944) = (v925, v972, v975, v936, v924);
																break 'b178;
															} else {
																(v940, v941, v942, v943, v944) = (v925, v930, v935, v936, v924);
																break 'b178;
															}
														} else {
															(v940, v941, v942, v943, v944) = (v850, v851, v852, splat(0u32 as u32), v849);
															break 'b178;
														}
													}
													v945 = bic_r(v785, v733);
													v946 = bic_r(v945, v940);
													v947 = any(&v946);
													if v947 {
														'b203: {
															v993 = ceq_r(v941, splat(1u32 as u32));
															v996 = orr_r(v993, ceq_r(v941, splat(2u32 as u32)));
															v997 = and_r(v946, v996);
															v998 = any(&v997);
															if v998 {
																'b207: {
																	v1002 = ceq_r(v843, splat(4294967295u32 as u32));
																	v1003 = bic_r(v997, v1002);
																	v1004 = any(&v1003);
																	if v1004 {
																		v1016 = ceq_r(v843, splat(2u32 as u32));
																		v1017 = bic_r(v1003, v1016);
																		v1019 = ceq_r(v843, splat(3u32 as u32));
																		v1020 = bic_r(v1017, v1019);
																		v1022 = ceq_r(v843, splat(6u32 as u32));
																		v1023 = bic_r(v1020, v1022);
																		v1027 = bsl_r(v1003, bsl_r(v1017, bsl_r(v1020, bsl_r(v1023, splat(1u32 as u32), splat(4294967295u32 as u32)), splat(2u32 as u32)), splat(3u32 as u32)), splat(4294967295u32 as u32));
																		v1030 = v1027;
																		break 'b207;
																	} else {
																		v1030 = splat(4294967295u32 as u32);
																		break 'b207;
																	}
																}
																'b220: {
																	v1032 = cne_r(v1030, splat(4294967295u32 as u32));
																	v1033 = and_r(v997, v1032);
																	v1034 = any(&v1033);
																	if v1034 {
																		v1036 = fla((fp as u64).wrapping_add(20480), 8);
																		v1037 = ib063d27bd782be86(cx, fp.wrapping_add(23040), v1033, splat64(a0 as u64), splat64(a1 as u64), v58, splat64(a5 as u64), a7, v467, v708, v1030, v1036);
																		v1039 = ceq_r(v1037, splat(1u32 as u32));
																		v1040 = and_r(v1033, v1039);
																		v1041 = any(&v1040);
																		if v1041 {
																			v1051 = ld64n((fp as u64).wrapping_add(20480) as u64);
																			v1052 = i063c1a788acef3ac(cx, fp.wrapping_add(23040), v1040, a1, a4, v735, v1051);
																			v1054 = cne_r(v1052, splat(4294967295u32 as u32));
																			v1055 = and_r(v1040, v1054);
																			v1056 = any(&v1055);
																			if v1056 {
																				'b236: {
																					v1061 = add_r(a4, mul_r(splat(4u32 as u32), add_r(v1052, splat(1u32 as u32))));
																					v1064 = ld_u32((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v1055, v1061), 1);
																					v1066 = and_r(R(core::array::from_fn(|r| vshlq_u32(v1064.0[r], vdupq_n_s32(-(((8u32 as u32) % 32) as i32))))), splat(255u32 as u32));
																					v1067 = clt_r(v1066, splat(6u32 as u32));
																					v1068 = v1067;
																					v1069 = and_r(v1055, v1068);
																					v1070 = any(&v1069);
																					if v1070 {
																						v1074 = and_r(R(core::array::from_fn(|r| vshlq_u32(v1064.0[r], vdupq_n_s32(-(((16u32 as u32) % 32) as i32))))), splat(255u32 as u32));
																						v1076 = ceq_r(v1066, splat(2u32 as u32));
																						v1077 = bic_r(v1069, v1076);
																						v1079 = ceq_r(v1066, splat(3u32 as u32));
																						v1080 = bic_r(v1077, v1079);
																						v1082 = ceq_r(v1066, splat(6u32 as u32));
																						v1083 = bic_r(v1080, v1082);
																						v1088 = bsl_r(v1069, ceq_r(v1074, bsl_r(v1077, bsl_r(v1080, bsl_r(v1083, splat(1u32 as u32), splat(4294967295u32 as u32)), splat(2u32 as u32)), splat(3u32 as u32))), v1067);
																						v1091 = v1088;
																						break 'b236;
																					} else {
																						v1091 = v1067;
																						break 'b236;
																					}
																				}
																				v1092 = v1091;
																				v1093 = and_r(v1055, v1092);
																				v1094 = bsl_r(v1093, v1064, splat(4294967295u32 as u32));
																				v1044 = v1094;
																				break 'b220;
																			} else {
																				v1044 = splat(4294967295u32 as u32);
																				break 'b220;
																			}
																		} else {
																			v1044 = splat(4294967295u32 as u32);
																			break 'b220;
																		}
																	} else {
																		v1044 = splat(4294967295u32 as u32);
																		break 'b220;
																	}
																}
																'b232: {
																	v1046 = cne_r(v1044, splat(4294967295u32 as u32));
																	v1047 = and_r(v997, v1046);
																	v1048 = bic_r(v997, v1046);
																	v1049 = any(&v1047);
																	if v1049 {
																		v1097 = bsl_r(v1047, and_r(v1044, splat(255u32 as u32)), splat(255u32 as u32));
																		v1100 = v1097;
																		break 'b232;
																	} else {
																		v1100 = splat(255u32 as u32);
																		break 'b232;
																	}
																}
																v1105 = orr_r(ceq_r(and_r(v71, ceq_r(v843, splat(6u32 as u32))), R([vdupq_n_u32(0); 1])), v756);
																v1106 = and_r(v1048, v1105);
																v1107 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((fp as u64).wrapping_add(14592)).wrapping_add(0) as *const u32).add(16 * r))));
																v1108 = bsl_r(v1106, v1107, splat(4294967295u32 as u32));
																v1109 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((fp as u64).wrapping_add(14592)).wrapping_add(0) as *const u32).add(16 * r))));
																v1110 = bsl_r(v1106, v1109, v1100);
																v1111 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((fp as u64).wrapping_add(14592)).wrapping_add(0) as *const u32).add(16 * r))));
																{ let v = add_r(v1111, splat(1u32 as u32)); { let o: R<1> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(14592)).wrapping_add(0) as *const u32).add(16 * r)))); let w: R<1> = bsl_r(v1106, v, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(14592)).wrapping_add(0) as *mut u32).add(16 * r), w.0[r]); } } }
																(v1007, v1008) = (v1108, v1110);
																break 'b203;
															} else {
																(v1007, v1008) = (splat(4294967295u32 as u32), splat(255u32 as u32));
																break 'b203;
															}
														}
														'b216: {
															v1009 = i4752b7dc72e004f5(cx, fp.wrapping_add(23040), v946, splat64(a0 as u64), splat64(a1 as u64), v58, v708);
															v1011 = ceq_r(v1009, splat(4294967295u32 as u32));
															v1012 = bic_r(v946, v1011);
															v1013 = any(&v1012);
															if v1013 {
																v1115 = add_r(v1009, splat(12u32 as u32));
																v1118 = ld_u32((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v1012, v1115), 1);
																v1119 = bsl_r(v1012, v1118, splat(0u32 as u32));
																v1122 = v1119;
																break 'b216;
															} else {
																v1122 = splat(0u32 as u32);
																break 'b216;
															}
														}
														v1123 = i72e448c3a97d9295(cx, fp.wrapping_add(23040), v946, splat64(a0 as u64), splat64(a1 as u64), v58, v708);
														v1125 = add_r(a4, mul_r(splat(4u32 as u32), v735));
														{ let i = words1(v1125); stj_u32(v946, v941, |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
														v1131 = add_r(a4, mul_r(splat(4u32 as u32), add_r(v735, splat(1u32 as u32))));
														v1133 = add64(splat64(a1 as u64), cat_w(v1131, R([vdupq_n_u32(0); 1])));
														{ let i = words1(v1131); stj_u32(v946, (lo::<1, 2>(v713)), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
														v1138 = add_r(a4, mul_r(splat(4u32 as u32), add_r(v735, splat(2u32 as u32))));
														{ let i = words1(v1138); stj_u32(v946, v714, |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
														v1144 = add_r(a4, mul_r(splat(4u32 as u32), add_r(v735, splat(4u32 as u32))));
														v1146 = add64(splat64(a1 as u64), cat_w(v1144, R([vdupq_n_u32(0); 1])));
														v1147 = { let lo: R<1> = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((fp as u64).wrapping_add(16128)).wrapping_add(0) as *const u32).add(16 * r)))); let hi: R<1> = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((fp as u64).wrapping_add(16128)).wrapping_add(128) as *const u32).add(16 * r)))); R::<2>(core::array::from_fn(|r| if r < 1 { lo.0[r] } else { hi.0[r - 1] })) };
														{ let i = words1(v1144); stj_u32(v946, (lo::<1, 2>(v1147)), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
														v1152 = add_r(a4, mul_r(splat(4u32 as u32), add_r(v735, splat(5u32 as u32))));
														v1154 = add64(splat64(a1 as u64), cat_w(v1152, R([vdupq_n_u32(0); 1])));
														v1155 = { let lo: R<1> = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((fp as u64).wrapping_add(16384)).wrapping_add(0) as *const u32).add(16 * r)))); let hi: R<1> = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((fp as u64).wrapping_add(16384)).wrapping_add(128) as *const u32).add(16 * r)))); R::<2>(core::array::from_fn(|r| if r < 1 { lo.0[r] } else { hi.0[r - 1] })) };
														{ let i = words1(v1152); stj_u32(v946, (lo::<1, 2>(v1155)), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
														v1160 = add_r(a4, mul_r(splat(4u32 as u32), add_r(v735, splat(6u32 as u32))));
														{ let i = words1(v1160); stj_u32(v946, v1007, |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
														(v1165, v1166, v1167) = (v946, 0u32, splat(0u32 as u32));
														'l221: loop {
															'b235: {
																v1168 = any(&v1165);
																if v1168 {
																	v1208 = clt_r(splat(v1166 as u32), v714);
																	v1209 = and_r(v1165, v1208);
																	v1210 = any(&v1209);
																	if v1210 {
																		'b241: {
																			v1213 = fla((fp as u64).wrapping_add(21248), 8);
																			v1214 = ib063d27bd782be86(cx, fp.wrapping_add(23040), v1209, splat64(a0 as u64), splat64(a1 as u64), v58, splat64(a5 as u64), a7, v467, v708, splat(v1166 as u32), v1213);
																			v1216 = ceq_r(v1214, splat(254u32 as u32));
																			v1217 = and_r(v1209, v1216);
																			v1218 = bsl_r(v1217, splat(0u32 as u32), v1214);
																			v1219 = add_r(v735, splat(8u32 as u32));
																			v1221 = add_r(v1219, splat(4u32.wrapping_mul(v1166) as u32));
																			v1223 = add_r(a4, mul_r(splat(4u32 as u32), v1221));
																			v1225 = add64(splat64(a1 as u64), cat_w(v1223, R([vdupq_n_u32(0); 1])));
																			{ let i = words1(v1223); stj_u32(v1209, splat(0u32 as u32), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																			v1228 = ceq_r(v1218, splat(1u32 as u32));
																			v1229 = and_r(v1209, v1228);
																			v1230 = any(&v1229);
																			if v1230 {
																				v1233 = ld64n((fp as u64).wrapping_add(21248) as u64);
																				v1234 = i063c1a788acef3ac(cx, fp.wrapping_add(23040), v1229, a1, a4, v1221, v1233);
																				v1235 = cne_r(v1234, splat(4294967295u32 as u32));
																				v1238 = and_r(v1235, cge_r(v1234, v735));
																				v1239 = and_r(v1229, v1238);
																				v1240 = bic_r(v1229, v1238);
																				v1241 = bsl_r(v1239, splat(3u32 as u32), v1218);
																				v1244 = add_r(a4, mul_r(splat(4u32 as u32), add_r(v1234, splat(1u32 as u32))));
																				v1246 = add64(splat64(a1 as u64), cat_w(v1244, R([vdupq_n_u32(0); 1])));
																				v1247 = ld_u32(base_on(&v1239, 0u64.wrapping_add((a1 as u64))), ix_on(v1239, v1244), 1);
																				v1248 = bsl_r(v1239, v1247, splat(0u32 as u32));
																				v1249 = any(&v1240);
																				if v1249 {
																					v1292 = v1235;
																					v1293 = and_r(v1240, v1292);
																					v1294 = bic_r(v1240, v1292);
																					v1295 = bsl_r(v1293, splat(2u32 as u32), v1241);
																					v1296 = ld_u32(base_on(&v1293, 0u64.wrapping_add((a1 as u64))), ix_on(v1293, v1244), 1);
																					v1297 = bsl_r(v1293, v1296, v1248);
																					v1298 = any(&v1294);
																					if v1298 {
																						'b248: {
																							v1302 = and_r(v71, cne_r(v843, splat(4294967295u32 as u32)));
																							v1305 = and_r(v1302, splat(if ((v1166 == 0u32)) { u32::MAX } else { 0 }));
																							v1306 = and_r(v1294, v1305);
																							v1307 = bic_r(v1294, v1305);
																							v1308 = any(&v1306);
																							if v1308 {
																								v1311 = bsl_r(v1306, splat(65535u32 as u32), v1297);
																								v1314 = v1311;
																								break 'b248;
																							} else {
																								v1314 = v1297;
																								break 'b248;
																							}
																						}
																						v1315 = any(&v1307);
																						if v1315 {
																							v1318 = ceq_r(v843, splat(4294967295u32 as u32));
																							v1319 = bic_r(v1307, v1318);
																							v1322 = orr_r(v1008, R(core::array::from_fn(|r| vshlq_u32(bsl_r(v1319, v843, splat(254u32 as u32)).0[r], vdupq_n_s32((((8u32 as u32) % 32) as i32))))));
																							v1325 = bsl_r(v1307, orr_r(v1322, splat(v1166.wrapping_shl(16u32 as u32) as u32)), v1314);
																							(v1252, v1253) = (v1295, v1325);
																							break 'b241;
																						} else {
																							(v1252, v1253) = (v1295, v1314);
																							break 'b241;
																						}
																					} else {
																						(v1252, v1253) = (v1295, v1297);
																						break 'b241;
																					}
																				} else {
																					(v1252, v1253) = (v1241, v1248);
																					break 'b241;
																				}
																			} else {
																				(v1252, v1253) = (v1218, splat(0u32 as u32));
																				break 'b241;
																			}
																		}
																		v1254 = ceq_r(v1252, splat(2u32 as u32));
																		v1256 = orr_r(v1254, ceq_r(v1252, splat(4u32 as u32)));
																		v1259 = orr_r(v1256, ceq_r(v1252, splat(5u32 as u32)));
																		v1260 = and_r(v1209, v1259);
																		v1263 = bsl_r(v1260, orr_r(v1167, splat(1u32.wrapping_shl(v1166 as u32) as u32)), v1167);
																		{ let i = words1(v1223); stj_u32(v1209, v1252, |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																		v1267 = add_r(a4, mul_r(splat(4u32 as u32), add_r(v1221, splat(1u32 as u32))));
																		{ let i = words1(v1267); stj_u32(v1209, v1253, |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																		v1273 = add_r(a4, mul_r(splat(4u32 as u32), add_r(v1221, splat(2u32 as u32))));
																		v1275 = add64(splat64(a1 as u64), cat_w(v1273, R([vdupq_n_u32(0); 1])));
																		v1276 = ld64n((fp as u64).wrapping_add(21248) as u64);
																		{ let i = words1(v1273); stj_u32(v1209, (lo::<1, 2>(v1276)), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																		v1281 = add_r(a4, mul_r(splat(4u32 as u32), add_r(v1221, splat(3u32 as u32))));
																		v1283 = add64(splat64(a1 as u64), cat_w(v1281, R([vdupq_n_u32(0); 1])));
																		v1284 = ld64n((fp as u64).wrapping_add(21248) as u64);
																		{ let i = words1(v1281); stj_u32(v1209, (lo::<1, 2>(shr64(v1284, (32u64 as u32) % 64))), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																		v1289 = bic_r(v1209, v940);
																		v1290 = any(&v1289);
																		if v1290 {
																			v1328 = v1166.wrapping_add(1u32);
																			(v1165, v1166, v1167) = (v1289, v1328, v1263);
																			continue 'l221;
																		} else {
																			v1170 = v1263;
																			break 'b235;
																		}
																	} else {
																		v1170 = v1167;
																		break 'b235;
																	}
																} else {
																	v1170 = v1167;
																	break 'b235;
																}
															}
															v1172 = sub_r(R(core::array::from_fn(|r| vshlq_u32(splat(1u32 as u32).0[r], vreinterpretq_s32_u32(vandq_u32(v1122.0[r], vdupq_n_u32(31)))))), splat(1u32 as u32));
															v1175 = add_r(a4, mul_r(splat(4u32 as u32), add_r(v735, splat(3u32 as u32))));
															v1177 = add64(splat64(a1 as u64), cat_w(v1175, R([vdupq_n_u32(0); 1])));
															v1179 = orr_r(v942, R(core::array::from_fn(|r| vshlq_u32(v769.0[r], vdupq_n_s32((((8u32 as u32) % 32) as i32))))));
															v1181 = orr_r(v1179, R(core::array::from_fn(|r| vshlq_u32(v943.0[r], vdupq_n_s32((((16u32 as u32) % 32) as i32))))));
															v1183 = ceq_r(and_r(v1170, v1172), v1172);
															v1187 = and_r(v1123, orr_r(v1183, ceq_r(v769, splat(2u32 as u32))));
															v1188 = bic_r(v946, v1187);
															{ let i = words1(v1175); stj_u32(v946, orr_r(v1181, bsl_r(v1188, splat(0u32 as u32), splat(536870912u32 as u32))), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
															v1194 = add_r(a4, mul_r(splat(4u32 as u32), add_r(v735, splat(7u32 as u32))));
															{ let i = words1(v1194); stj_u32(v946, v1170, |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
															v1201 = bsl_r(v946, add_r(v735, add_r(splat(8u32 as u32), mul_r(splat(4u32 as u32), v714))), v735);
															v1203 = ne64(v712, splat64(v77 as u64));
															v1204 = and_r(v946, v1203);
															v1205 = bsl_r(v1204, splat(if false { u32::MAX } else { 0 }), v435);
															(v743, v744, v745, v746, v747, v748) = (v940, v1201, v944, v941, v942, v1205);
															break 'b103;
														}
													} else {
														(v743, v744, v745, v746, v747, v748) = (v940, v735, v944, v941, v942, v435);
														break 'b103;
													}
												} else {
													(v743, v744, v745, v746, v747, v748) = (v780, v735, v781, v433, v784, v435);
													break 'b103;
												}
											}
										} else {
											(v743, v744, v745, v746, v747, v748) = (v734, v735, v736, v433, v434, v435);
											break 'b103;
										}
									}
									v749 = bic_r(v446, v743);
									v750 = any(&v749);
									if v750 {
										v1331 = v428.wrapping_add(1u32);
										(v427, v428, v429, v430, v431, v432, v433, v434, v435) = (v749, v1331, v471, v744, v743, v745, v746, v747, v748);
										continue 'l36;
									} else {
										(v438, v439, v440) = (v743, v744, v745);
										break 'b48;
									}
								} else {
									(v438, v439, v440) = (v431, v430, v432);
									break 'b48;
								}
							} else {
								(v438, v439, v440) = (v431, v430, v432);
								break 'b48;
							}
						}
						v441 = bic_r(v297, v438);
						v442 = any(&v441);
						if v442 {
							'b63: {
								v1334 = and_r(v441, v196);
								v1335 = any(&v1334);
								if v1335 {
									v1339 = add_r(a4, mul_r(splat(4u32 as u32), v439));
									stg_u32_o((0u64.wrapping_add((a1 as u64))) as *mut u8, v1339, 1, v1334, splat(8u32 as u32));
									v1345 = add_r(a4, mul_r(splat(4u32 as u32), add_r(v439, splat(1u32 as u32))));
									stg_u32_o((0u64.wrapping_add((a1 as u64))) as *mut u8, v1345, 1, v1334, v121);
									v1351 = add_r(a4, mul_r(splat(4u32 as u32), add_r(v439, splat(2u32 as u32))));
									stg_u32_o((0u64.wrapping_add((a1 as u64))) as *mut u8, v1351, 1, v1334, splat(0u32 as u32));
									v1357 = add_r(a4, mul_r(splat(4u32 as u32), add_r(v439, splat(3u32 as u32))));
									stg_u32_o((0u64.wrapping_add((a1 as u64))) as *mut u8, v1357, 1, v1334, splat(255u32 as u32));
									v1363 = add_r(a4, mul_r(splat(4u32 as u32), add_r(v439, splat(4u32 as u32))));
									stg_u32_o((0u64.wrapping_add((a1 as u64))) as *mut u8, v1363, 1, v1334, splat(4294967295u32 as u32));
									v1369 = add_r(a4, mul_r(splat(4u32 as u32), add_r(v439, splat(5u32 as u32))));
									stg_u32_o((0u64.wrapping_add((a1 as u64))) as *mut u8, v1369, 1, v1334, splat(4294967295u32 as u32));
									v1375 = add_r(a4, mul_r(splat(4u32 as u32), add_r(v439, splat(6u32 as u32))));
									stg_u32_o((0u64.wrapping_add((a1 as u64))) as *mut u8, v1375, 1, v1334, splat(4294967295u32 as u32));
									v1381 = add_r(a4, mul_r(splat(4u32 as u32), add_r(v439, splat(7u32 as u32))));
									stg_u32_o((0u64.wrapping_add((a1 as u64))) as *mut u8, v1381, 1, v1334, splat(0u32 as u32));
									v1385 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((fp as u64).wrapping_add(14592)).wrapping_add(0) as *const u32).add(16 * r))));
									{ let i = words1(v225); stj_u32(v1334, v1385, |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
									v1387 = bsl_r(v1334, splat(0u32 as u32), v440);
									v1388 = orr_r(v438, v1334);
									(v1391, v1392) = (v1388, v1387);
									break 'b63;
								} else {
									(v1391, v1392) = (v438, v440);
									break 'b63;
								}
							}
							v1393 = bic_r(v441, v1391);
							v1394 = any(&v1393);
							if v1394 {
								v1397 = add_r(a4, mul_r(splat(4u32 as u32), v439));
								stg_u32_o((0u64.wrapping_add((a1 as u64))) as *mut u8, v1397, 1, v1393, splat(6u32 as u32));
								v1403 = add_r(a4, mul_r(splat(4u32 as u32), add_r(v439, splat(1u32 as u32))));
								stg_u32_o((0u64.wrapping_add((a1 as u64))) as *mut u8, v1403, 1, v1393, v121);
								v1409 = add_r(a4, mul_r(splat(4u32 as u32), add_r(v439, splat(2u32 as u32))));
								stg_u32_o((0u64.wrapping_add((a1 as u64))) as *mut u8, v1409, 1, v1393, v73);
								v1415 = add_r(a4, mul_r(splat(4u32 as u32), add_r(v439, splat(3u32 as u32))));
								v1417 = add64(splat64(a1 as u64), cat_w(v1415, R([vdupq_n_u32(0); 1])));
								stg_u32_o((0u64.wrapping_add((a1 as u64))) as *mut u8, v1415, 1, v1393, orr_r(splat(255u32 as u32), v74));
								v1422 = add_r(a4, mul_r(splat(4u32 as u32), add_r(v439, splat(4u32 as u32))));
								stg_u32_o((0u64.wrapping_add((a1 as u64))) as *mut u8, v1422, 1, v1393, splat(4294967295u32 as u32));
								v1428 = add_r(a4, mul_r(splat(4u32 as u32), add_r(v439, splat(5u32 as u32))));
								stg_u32_o((0u64.wrapping_add((a1 as u64))) as *mut u8, v1428, 1, v1393, splat(4294967295u32 as u32));
								v1434 = add_r(a4, mul_r(splat(4u32 as u32), add_r(v439, splat(6u32 as u32))));
								stg_u32_o((0u64.wrapping_add((a1 as u64))) as *mut u8, v1434, 1, v1393, splat(4294967295u32 as u32));
								(v1440, v1441, v1442, v1443, v1444) = (v1393, 0u32, v1392, v1391, splat(0u32 as u32));
								'l72: loop {
									'b83: {
										v1445 = any(&v1440);
										if v1445 {
											v1454 = clt_r(splat(v1441 as u32), v73);
											v1455 = and_r(v1440, v1454);
											v1456 = any(&v1455);
											if v1456 {
												'b98: {
													v1459 = fla((fp as u64).wrapping_add(15872), 8);
													v1460 = id06bd32b6e115046(cx, fp.wrapping_add(23040), v1455, splat64(a0 as u64), splat64(a1 as u64), v58, v1441, v1459);
													v1461 = add_r(v439, splat(8u32 as u32));
													v1463 = add_r(v1461, splat(4u32.wrapping_mul(v1441) as u32));
													v1465 = ceq_r(v1460, splat(1u32 as u32));
													v1466 = and_r(v1455, v1465);
													v1467 = bic_r(v1455, v1465);
													v1468 = any(&v1466);
													if v1468 {
														v1471 = ld64n((fp as u64).wrapping_add(15872) as u64);
														v1472 = i063c1a788acef3ac(cx, fp.wrapping_add(23040), v1466, a1, a4, v439, v1471);
														v1474 = ceq_r(v1472, splat(4294967295u32 as u32));
														v1475 = and_r(v1466, v1474);
														v1476 = bsl_r(v1475, splat(6u32 as u32), v1442);
														v1477 = orr_r(v1443, v1475);
														v1478 = bic_r(v1466, v1477);
														v1479 = bsl_r(v1478, splat(2u32 as u32), v1460);
														v1482 = add_r(a4, mul_r(splat(4u32 as u32), add_r(v1472, splat(1u32 as u32))));
														v1485 = ld_u32(base_on(&v1478, 0u64.wrapping_add((a1 as u64))), ix_on(v1478, v1482), 1);
														v1486 = bsl_r(v1478, v1485, splat(0u32 as u32));
														(v1489, v1490, v1491, v1492) = (v1479, v1476, v1477, v1486);
														break 'b98;
													} else {
														(v1489, v1490, v1491, v1492) = (v1460, v1442, v1443, splat(0u32 as u32));
														break 'b98;
													}
												}
												'b113: {
													v1494 = ceq_r(v1489, splat(6u32 as u32));
													v1495 = and_r(v1467, v1494);
													v1496 = bic_r(v1467, v1494);
													v1497 = bsl_r(v1495, splat(6u32 as u32), v1490);
													v1498 = orr_r(v1491, v1495);
													v1500 = ceq_r(v1489, splat(0u32 as u32));
													v1501 = and_r(v1496, v1500);
													v1502 = bsl_r(v1501, splat(8u32 as u32), v1497);
													v1503 = orr_r(v1498, v1501);
													v1504 = bic_r(v1455, v1503);
													v1505 = any(&v1504);
													if v1505 {
														v1509 = bsl_r(v1504, orr_r(v1444, splat(1u32.wrapping_shl(v1441 as u32) as u32)), v1444);
														v1511 = add_r(a4, mul_r(splat(4u32 as u32), v1463));
														{ let i = words1(v1511); stj_u32(v1504, v1489, |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
														v1517 = add_r(a4, mul_r(splat(4u32 as u32), add_r(v1463, splat(1u32 as u32))));
														{ let i = words1(v1517); stj_u32(v1504, v1492, |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
														v1523 = add_r(a4, mul_r(splat(4u32 as u32), add_r(v1463, splat(2u32 as u32))));
														v1525 = add64(splat64(a1 as u64), cat_w(v1523, R([vdupq_n_u32(0); 1])));
														v1526 = ld64n((fp as u64).wrapping_add(15872) as u64);
														{ let i = words1(v1523); stj_u32(v1504, (lo::<1, 2>(v1526)), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
														v1531 = add_r(a4, mul_r(splat(4u32 as u32), add_r(v1463, splat(3u32 as u32))));
														v1533 = add64(splat64(a1 as u64), cat_w(v1531, R([vdupq_n_u32(0); 1])));
														v1534 = ld64n((fp as u64).wrapping_add(15872) as u64);
														{ let i = words1(v1531); stj_u32(v1504, (lo::<1, 2>(shr64(v1534, (32u64 as u32) % 64))), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
														v1541 = v1509;
														break 'b113;
													} else {
														v1541 = v1444;
														break 'b113;
													}
												}
												if v1505 {
													v1543 = v1441.wrapping_add(1u32);
													(v1440, v1441, v1442, v1443, v1444) = (v1504, v1543, v1502, v1503, v1541);
													continue 'l72;
												} else {
													(v1447, v1448, v1449) = (v1503, v1541, v1502);
													break 'b83;
												}
											} else {
												(v1447, v1448, v1449) = (v1443, v1444, v1442);
												break 'b83;
											}
										} else {
											(v1447, v1448, v1449) = (v1443, v1444, v1442);
											break 'b83;
										}
									}
									v1450 = bic_r(v1393, v1447);
									v1451 = any(&v1450);
									if v1451 {
										v1548 = add_r(a4, mul_r(splat(4u32 as u32), add_r(v439, splat(7u32 as u32))));
										stg_u32_o((0u64.wrapping_add((a1 as u64))) as *mut u8, v1548, 1, v1450, v1448);
										v1552 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((fp as u64).wrapping_add(14592)).wrapping_add(0) as *const u32).add(16 * r))));
										{ let i = words1(v225); stj_u32(v1450, v1552, |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
										v1554 = bsl_r(v1450, splat(0u32 as u32), v1449);
										v86 = v1554;
										break 'b4;
									} else {
										v86 = v1449;
										break 'b4;
									}
								}
							} else {
								v86 = v1392;
								break 'b4;
							}
						} else {
							v86 = v440;
							break 'b4;
						}
					}
				} else {
					v86 = v295;
					break 'b4;
				}
			}
		} else {
			v86 = splat(0u32 as u32);
			break 'b4;
		}
	}
	return v86;
}

/// `wv_end`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i19f7717ab5a26b32(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u32, a4: u32, a5: u32) -> u32 {
	let mut v2: R<1>;
	let mut v10: R<1>;
	let mut v20: u32;
	let mut v26: u32;
	let mut v33: u32;
	let mut v34: u32;
	let mut v36: u64;
	let mut v37: u32;
	let mut v38: bool;
	let mut v43: bool;
	let mut v41: bool;
	let mut v50: u32;
	let mut v47: u32;
	let mut v53: u64;
	let mut v54: u32;
	let mut v55: u32;
	let mut v59: u32;
	let mut v63: u32;
	let mut v66: u32;
	let mut v70: u32;
	let mut v74: u32;
	let mut v83: R<1>;
	let mut v84: u32;
	let mut v85: u32;
	let mut v86: u32;
	let mut v79: u32;
	let mut v80: u32;
	let mut v87: bool;
	let mut v95: u64;
	let mut v96: u32;
	let mut v100: u32;
	let mut v105: u32;
	let mut v119: u32;
	let mut v130: u32;
	let mut v144: u32;
	let mut v142: u32;
	let mut v156: u32;
	let mut v147: u32;
	'b3: {
		v2 = k;
		v10 = R([vdupq_n_u32(0); 1]);
		v20 = 0u32;
		v26 = (((a2.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
		v33 = (((a2.wrapping_add(((384u32.wrapping_add(4u32.wrapping_mul(v26.wrapping_mul(a3).wrapping_add(0u32))) as u64))) as u64)) as *const u32).read_unaligned();
		v34 = i4445c39fcefbe17c(cx, fp.wrapping_add(3584), v2, a0, v33, a4);
		v36 = a0.wrapping_add(((v34 as u64)));
		v37 = (((v36 as u64)) as *const u32).read_unaligned();
		v38 = (v37 == 6u32);
		if v38 {
			v43 = v38;
			break 'b3;
		} else {
			v41 = (v37 == 8u32);
			v43 = v41;
			break 'b3;
		}
	}
	'b6: {
		if ((!v43)) {
			v50 = 4294967295u32;
			break 'b6;
		} else {
			v47 = (((v36 as u64)) as *const u32).read_unaligned();
			if ((v47 == 8u32)) {
				v50 = 4294967294u32;
				break 'b6;
			} else {
				'b11: {
					v53 = a0.wrapping_add(520u64);
					v54 = (((v53 as u64)) as *const u32).read_unaligned();
					v55 = 4u32.wrapping_mul(v33);
					v59 = (((a0.wrapping_add(((v54.wrapping_add(v55) as u64))) as u64)) as *const u32).read_unaligned();
					v63 = (((a0.wrapping_add(((v59.wrapping_add(20u32) as u64))) as u64)) as *const u32).read_unaligned();
					if ((v63 == 0u32)) {
						v66 = (((v53 as u64)) as *const u32).read_unaligned();
						v70 = (((a0.wrapping_add(((v66.wrapping_add(v55) as u64))) as u64)) as *const u32).read_unaligned();
						v74 = (((a0.wrapping_add(((v70.wrapping_add(44u32) as u64))) as u64)) as *const u32).read_unaligned();
						(v83, v84, v85, v86) = (v2, v74, v20, 4294967295u32);
						break 'b11;
					} else {
						v79 = (((a0.wrapping_add(((v34.wrapping_add(4u32) as u64))) as u64)) as *const u32).read_unaligned();
						v80 = i38eb2617c2b822c3(cx, fp.wrapping_add(3584), v2, a1, v79);
						if ((v80 == 4294967295u32)) {
							(v83, v84, v85, v86) = (v10, v20, 4294967293u32, v80);
							break 'b11;
						} else {
							v95 = a1.wrapping_add(((384u32.wrapping_add(4u32.wrapping_mul(8u32.wrapping_mul(v80).wrapping_add(4u32))) as u64)));
							v96 = (((v95 as u64)) as *const u32).read_unaligned();
							if ((v96 == 4294967295u32)) {
								(v83, v84, v85, v86) = (v10, v20, 4294967293u32, v80);
								break 'b11;
							} else {
								v100 = (((v95 as u64)) as *const u32).read_unaligned();
								(v83, v84, v85, v86) = (v2, v100, v20, v80);
								break 'b11;
							}
						}
					}
				}
				v87 = any(&v83);
				if v87 {
					'b20: {
						if ((v84 == 4294967295u32)) {
							break 'b20;
						} else {
							if ((v84.checked_div(8u32).unwrap_or(0) != a5)) {
								break 'b20;
							} else {
								if v87 {
									'b29: {
										if ((v86 != 4294967295u32)) {
											v119 = (((a0.wrapping_add(((v34.wrapping_add(12u32) as u64))) as u64)) as *const u32).read_unaligned();
											if ((((v119 & 16777216u32)) != 0u32)) {
												'b34: {
													v130 = (((a1.wrapping_add(((384u32.wrapping_add(4u32.wrapping_mul(8u32.wrapping_mul(v86).wrapping_add(7u32))) as u64))) as u64)) as *const u32).read_unaligned();
													if ((v130 == 4294967295u32)) {
														v144 = 4294967295u32;
														break 'b34;
													} else {
														v142 = (((a1.wrapping_add(((384u32.wrapping_add(4u32.wrapping_mul(8u32.wrapping_mul(v130).wrapping_add(4u32))) as u64))) as u64)) as *const u32).read_unaligned();
														v144 = v142;
														break 'b34;
													}
												}
												'b37: {
													if ((v144 == 4294967295u32)) {
														break 'b37;
													} else {
														if ((v144.checked_div(8u32).unwrap_or(0) != a5)) {
															break 'b37;
														} else {
															break 'b29;
														}
													}
												}
												v147 = if any(&v83) { 4294967292u32 } else { v85 };
												v50 = v147;
												break 'b6;
											} else {
												break 'b29;
											}
										} else {
											break 'b29;
										}
									}
									if v87 {
										v156 = if any(&v83) { v84.checked_rem(8u32).unwrap_or(0) } else { v85 };
										v50 = v156;
										break 'b6;
									} else {
										v50 = v85;
										break 'b6;
									}
								} else {
									v50 = v85;
									break 'b6;
								}
							}
						}
					}
					v105 = if any(&v83) { 4294967295u32 } else { v85 };
					v50 = v105;
					break 'b6;
				} else {
					v50 = v85;
					break 'b6;
				}
			}
		}
	}
	return v50;
}

/// `k0_pass_header_items_inner`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i1a1a0ddaa6cd8a2b(cx: &Cx, fp: *mut u8, k: R<1>, a27: R<1>) {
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
	let mut v58: u64;
	let mut v60: u64;
	let mut v73: u32;
	let mut v79: u64;
	let mut v80: u64;
	let mut v81: u64;
	let mut v86: u32;
	let mut v87: bool;
	let mut v97: u32;
	let mut v98: bool;
	let mut v101: R<1>;
	let mut v112: R<1>;
	let mut v108: u32;
	let mut v110: R<1>;
	let mut v102: R<1>;
	let mut v103: R<1>;
	let mut v104: bool;
	let mut v114: R<1>;
	let mut v119: u64;
	let mut v120: u32;
	let mut v125: R<1>;
	let mut v127: u64;
	let mut v131: u32;
	let mut v133: u32;
	let mut v136: u32;
	v6 = k;
	v39 = 0u32;
	v40 = (((a3 as u64)) as *const u32).read_unaligned();
	v42 = (((a3.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	v43 = (fp as u64).wrapping_add(7680);
	v44 = (fp as u64).wrapping_add(13312);
	ia00a3a82d2e474a1(cx, fp.wrapping_add(20480), v6);
	v46 = (fp as u64).wrapping_add(37376);
	core::ptr::copy((v46 as u64) as *const u8, (v44 as u64) as *mut u8, 176);
	core::ptr::copy((v44 as u64) as *const u8, (v43 as u64) as *mut u8, 176);
	v50 = cne_r(a27, splat(0u32 as u32));
	v51 = and_r(v6, v50);
	v52 = bic_r(v6, v51);
	v53 = any(&v52);
	if v53 {
		'b7: {
			if ((v40 == 0u32)) {
				v58 = (fp as u64).wrapping_add(20480);
				core::ptr::copy((v43 as u64) as *const u8, (v58 as u64) as *mut u8, 176);
				v60 = i5cbde5dde234a015(cx, fp.wrapping_add(27136), v52, v58);
				if ((v60 != 0u64)) {
					(((v60.wrapping_add(0u64) as u64)) as *mut u32).write_unaligned(0u32);
					(((v60.wrapping_add(4u64) as u64)) as *mut u32).write_unaligned(0u32);
					(((v60.wrapping_add(8u64) as u64)) as *mut u32).write_unaligned(0u32);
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
					v73 = 0u32;
					'l13: loop {
						'b18: {
							v79 = ((v73.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
							v80 = a4.wrapping_add(v79);
							v81 = a5.wrapping_add(v79);
							v86 = (((v80.wrapping_add((((32u32.wrapping_add(v40) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
							v87 = (v86 != 0u32);
							if v87 {
								'b19: {
									v97 = (((v81.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
									v98 = (v97 != 0u32);
									if v98 {
										v112 = splat(if v98 { u32::MAX } else { 0 });
										break 'b19;
									} else {
										v108 = (((v81.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
										v110 = bsl_r(v52, splat(if ((v108 != 0u32)) { u32::MAX } else { 0 }), splat(if v98 { u32::MAX } else { 0 }));
										v112 = v110;
										break 'b19;
									}
								}
								v114 = bsl_r(v52, ceq_r(v112, R([vdupq_n_u32(0); 1])), splat(if v87 { u32::MAX } else { 0 }));
								v101 = v114;
								break 'b18;
							} else {
								v101 = splat(if v87 { u32::MAX } else { 0 });
								break 'b18;
							}
						}
						'b22: {
							v102 = v101;
							v103 = and_r(v52, v102);
							v104 = any(&v103);
							if v104 {
								v119 = v80.wrapping_add((((160u32.wrapping_add(v40) as u64)).wrapping_mul(4u64)));
								v120 = (((v119 as u64)) as *const u32).read_unaligned();
								(((v119 as u64)) as *mut u32).write_unaligned(v120.wrapping_add(1u32));
								break 'b22;
							} else {
								break 'b22;
							}
						}
						'b25: {
							v125 = bic_r(v52, v102);
							if v104 {
								v127 = (fp as u64).wrapping_add(20480);
								core::ptr::copy((v43 as u64) as *const u8, (v127 as u64) as *mut u8, 176);
								v131 = 1u32;
								break 'b25;
							} else {
								v131 = v39;
								break 'b25;
							}
						}
						v133 = (words1(bsl_r(v125, splat(0u32 as u32), splat(v131 as u32)))[first(&v52) & 15] as u32);
						i0473b65f59e811e9(cx, fp.wrapping_add(20480), v52, v80, v133);
						if v53 {
							v136 = v73.wrapping_add(1u32);
							if v53 {
								if ((v136 < v42)) {
									v73 = v136;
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
		i0fe80873dfae2586(cx, fp.wrapping_add(20480), v52);
		return ;
	} else {
		return ;
	}
}

/// `span_set`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i1a4f7a2d2a2111f4(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: u32, a2: u32, a3: u32, a4: u32) {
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

/// `plan_lines_fold`'s chunk of every lane.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i1a94445e490593a8(cx: Cx) {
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
	id150c486c8973510(cx, fp.wrapping_add(8192), v1, v64, v65);
	return;
}

/// `i128_line`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i1af3f3df0aef34b5(cx: &Cx, fp: *mut u8, k: R<1>, a0: R<1>, a1: R<2>) {
	let mut v5: R<1>;
	let mut v10: R<2>;
	let mut v11: R<2>;
	let mut v12: R<2>;
	let mut v13: R<2>;
	let mut v15: R<1>;
	let mut v16: R<1>;
	let mut v18: R<2>;
	let mut v19: R<2>;
	let mut v21: R<2>;
	let mut v23: R<2>;
	let mut v24: R<2>;
	v5 = k;
	v10 = cat_w(a0, R([vdupq_n_u32(0); 1]));
	v11 = a1;
	v12 = mul64(v10, v11);
	v13 = { let w0 = l64(v10); let w1 = l64(v11); r64(core::array::from_fn(|j| (((((((w0[j] as u64)) as u128) * (((w1[j] as u64)) as u128)) >> 64) as u64) as u64))) };
	v15 = lt64s(a1, splat64((0i64 as i64) as u64));
	v16 = bic_r(v5, v15);
	v18 = sub64(v13, bsl_w(v16, splat64(0u64 as u64), v10));
	v19 = shr64(v12, (16u64 as u32) % 64);
	v21 = orr_r(v19, shl64(v18, (48u64 as u32) % 64));
	v23 = sar64(v18, ((16i64 as i64) as u32) % 64);
	v24 = fla((fp as u64).wrapping_add(1536), 4);
	{ let v: R<2> = v21; let lo: R<1> = R(core::array::from_fn(|r| v.0[r])); let hi: R<1> = R(core::array::from_fn(|r| v.0[r + 1])); { let o: R<1> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(1536).wrapping_add(0u64)).wrapping_add(0) as *const u32).add(16 * r)))); let w: R<1> = bsl_r(v5, lo, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(1536).wrapping_add(0u64)).wrapping_add(0) as *mut u32).add(16 * r), w.0[r]); } } { let o: R<1> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(1536).wrapping_add(0u64)).wrapping_add(128) as *const u32).add(16 * r)))); let w: R<1> = bsl_r(v5, hi, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(1536).wrapping_add(0u64)).wrapping_add(128) as *mut u32).add(16 * r), w.0[r]); } } }
	{ let v: R<2> = v23; let lo: R<1> = R(core::array::from_fn(|r| v.0[r])); let hi: R<1> = R(core::array::from_fn(|r| v.0[r + 1])); { let o: R<1> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(1536).wrapping_add(256u64)).wrapping_add(0) as *const u32).add(16 * r)))); let w: R<1> = bsl_r(v5, lo, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(1536).wrapping_add(256u64)).wrapping_add(0) as *mut u32).add(16 * r), w.0[r]); } } { let o: R<1> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(1536).wrapping_add(256u64)).wrapping_add(128) as *const u32).add(16 * r)))); let w: R<1> = bsl_r(v5, hi, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(1536).wrapping_add(256u64)).wrapping_add(128) as *mut u32).add(16 * r), w.0[r]); } } }
	return ;
}

/// `packed_col`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i1b05e6b88a41590e(cx: &Cx, fp: *mut u8, k: R<1>, a0: R<2>, a1: R<1>) -> R<2> {
	let mut v3: R<1>;
	let mut v8: u64;
	let mut v10: R<1>;
	let mut v11: R<1>;
	let mut v12: bool;
	let mut v16: i64;
	let mut v18: R<1>;
	let mut v24: R<2>;
	let mut v27: R<2>;
	let mut v31: R<2>;
	let mut v29: R<2>;
	'b3: {
		v3 = k;
		v8 = (l64(a0)[first(&v3) & 15] as u64);
		v10 = eq64(a0, splat64(v8 as u64));
		v11 = bic_r(v3, v10);
		v12 = any(&v11);
		if v12 {
			v16 = (((32u32 & ((!7u32)))) as i64);
			v18 = lda_u32_o(add64(a0, splat64(32u64 as u64)), v3);
			v24 = add64(a0, cat_w((lo::<1, 2>(add64(splat64(v16 as u64), mul64(sx64(v18), splat64((8i64 as i64) as u64))))), R([vdupq_n_u32(0); 1])));
			v27 = add64(v24, cat_w(mul_r(a1, splat(136u32 as u32)), R([vdupq_n_u32(0); 1])));
			v31 = v27;
			break 'b3;
		} else {
			v29 = i28e47b050562c414(cx, fp.wrapping_add(0), v3, v8, a1);
			v31 = v29;
			break 'b3;
		}
	}
	return v31;
}

/// `own_get`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i1b1ab8797cf335db(cx: &Cx, fp: *mut u8, k: R<1>, a0: R<2>, a1: R<1>, a2: R<1>) -> R<2> {
	let mut v0: R<1>;
	let mut v10: i64;
	let mut v14: R<1>;
	let mut v16: R<1>;
	let mut v17: R<1>;
	let mut v18: R<1>;
	let mut v19: bool;
	let mut v21: R<2>;
	let mut v23: R<2>;
	let mut v25: R<1>;
	let mut v30: R<1>;
	let mut v31: R<2>;
	let mut v34: R<2>;
	let mut v35: bool;
	let mut v37: R<2>;
	let mut v39: R<1>;
	let mut v41: R<2>;
	let mut v43: R<2>;
	let mut v46: R<2>;
	'b3: {
		v0 = k;
		v10 = 0i64;
		v14 = lda_u32(add64(a0, splat64(24u64 as u64)), v0);
		v16 = cne_r(v14, splat(0u32 as u32));
		v17 = and_r(v0, v16);
		v18 = bic_r(v0, v16);
		v19 = any(&v17);
		if v19 {
			v21 = add64(a0, splat64(32u64 as u64));
			v23 = lda_u64(add64(a0, splat64(8u64 as u64)), v17);
			v25 = lda_u32(add64(a0, splat64(20u64 as u64)), v17);
			v30 = lda_u32_o(add64(v23, cat_w(add_r(v25, mul_r(splat(4u32 as u32), a1)), R([vdupq_n_u32(0); 1]))), v17);
			v31 = i242ed5b1632b4d14(cx, fp.wrapping_add(9216), v17, v21, v30, a2);
			v34 = v31;
			break 'b3;
		} else {
			v34 = splat64(v10 as u64);
			break 'b3;
		}
	}
	'b6: {
		v35 = any(&v18);
		if v35 {
			v37 = lda_u64(a0, v18);
			v39 = lda_u32(add64(a0, splat64(16u64 as u64)), v18);
			v41 = i1b83606d16d627f7(cx, fp.wrapping_add(10752), v18, v37, add_r(v39, splat(40u32 as u32)), a1, a2);
			v43 = bsl_w(v18, v41, v34);
			v46 = v43;
			break 'b6;
		} else {
			v46 = v34;
			break 'b6;
		}
	}
	return v46;
}

/// `anti_rows_clear_items_n`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i1b4da6d6897898f1(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: u64, a2: u64, a4: u64, a5: u64) -> u32 {
	let a3: u64 = (*cx.argv.add(3) as u64);
	let mut v4: R<1>;
	let mut v13: u32;
	let mut v19: u32;
	let mut v20: u64;
	let mut v22: u32;
	let mut v23: u32;
	let mut v25: u32;
	let mut v27: u32;
	let mut v30: u32;
	let mut v35: u32;
	'b3: {
		v4 = k;
		v13 = (((a2.wrapping_add(36u64) as u64)) as *const u32).read_unaligned();
		if ((((v13.wrapping_shr(0u32 as u32) & 1u32)) != 0u32)) {
			v19 = (((a1.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
			v20 = icf4e1a1928d3c175(cx, fp.wrapping_add(8704), v4, a0, v19);
			v22 = (((v20.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
			v23 = 320u32.wrapping_add(v22);
			v25 = (((v20.wrapping_add(616u64) as u64)) as *const u32).read_unaligned();
			v27 = v23.wrapping_sub(v25).checked_div(4u32).unwrap_or(0);
			v30 = v27;
			break 'b3;
		} else {
			v30 = 0u32;
			break 'b3;
		}
	}
	'b6: {
		if ((v30 > 0u32)) {
			v35 = v30;
			break 'b6;
		} else {
			v35 = 0u32;
			break 'b6;
		}
	}
	return v35;
}

/// `xt_full`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i1b730ed2e23260b2(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u32, a5: u64, a6: R<1>, a7: u32, a8: u32, a9: u32, a10: u32, a11: u32) {
	let mut v0: R<1>;
	let mut v25: u64;
	let mut v27: u64;
	let mut v29: R<2>;
	let mut v30: R<2>;
	v0 = k;
	v25 = (fp as u64).wrapping_add(9984);
	core::ptr::copy((a0 as u64) as *const u8, (v25 as u64) as *mut u8, 176);
	v27 = v25.wrapping_add(208u64);
	core::ptr::copy((a5 as u64) as *const u8, (v27 as u64) as *mut u8, 56);
	v29 = fla((fp as u64).wrapping_add(19456), 288);
	v30 = add64(v29, splat64(0u64 as u64));
	cpy(at((fp as u64).wrapping_add(19456).wrapping_add(0u64), iota(0), 288), [(v25.wrapping_add(0u64) as u64); 16], &v0, 176);
	cpy(at((fp as u64).wrapping_add(19456).wrapping_add(208u64), iota(0), 288), [(v27 as u64); 16], &v0, 56);
	stj_u64(v0, splat64(a1 as u64), |j| (((fp as u64).wrapping_add(19456).wrapping_add(176u64)).wrapping_add(j as u64 * 288)) as *mut u8);
	stj_u64(v0, splat64(a2 as u64), |j| (((fp as u64).wrapping_add(19456).wrapping_add(184u64)).wrapping_add(j as u64 * 288)) as *mut u8);
	stj_u64(v0, splat64(a3 as u64), |j| (((fp as u64).wrapping_add(19456).wrapping_add(192u64)).wrapping_add(j as u64 * 288)) as *mut u8);
	stj_u32(v0, splat(a4 as u32), |j| (((fp as u64).wrapping_add(19456).wrapping_add(200u64)).wrapping_add(j as u64 * 288)) as *mut u8);
	stj_u32(v0, a6, |j| (((fp as u64).wrapping_add(19456).wrapping_add(264u64)).wrapping_add(j as u64 * 288)) as *mut u8);
	stj_u32(v0, splat(a7 as u32), |j| (((fp as u64).wrapping_add(19456).wrapping_add(268u64)).wrapping_add(j as u64 * 288)) as *mut u8);
	stj_u32(v0, splat(a8 as u32), |j| (((fp as u64).wrapping_add(19456).wrapping_add(272u64)).wrapping_add(j as u64 * 288)) as *mut u8);
	stj_u32(v0, splat(a9 as u32), |j| (((fp as u64).wrapping_add(19456).wrapping_add(276u64)).wrapping_add(j as u64 * 288)) as *mut u8);
	stj_u32(v0, splat(a10 as u32), |j| (((fp as u64).wrapping_add(19456).wrapping_add(280u64)).wrapping_add(j as u64 * 288)) as *mut u8);
	stj_u32(v0, splat(a11 as u32), |j| (((fp as u64).wrapping_add(19456).wrapping_add(284u64)).wrapping_add(j as u64 * 288)) as *mut u8);
	return ;
}

/// `clif_rows_get`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i1b83606d16d627f7(cx: &Cx, fp: *mut u8, k: R<1>, a0: R<2>, a1: R<1>, a2: R<1>, a3: R<1>) -> R<2> {
	let mut v1: R<1>;
	let mut v9: u64;
	let mut v10: u64;
	let mut v12: R<1>;
	let mut v13: R<1>;
	let mut v14: bool;
	let mut v19: R<1>;
	let mut v20: R<1>;
	let mut v23: R<1>;
	let mut v25: R<1>;
	let mut v27: R<1>;
	let mut v29: R<1>;
	let mut v31: R<1>;
	let mut v37: R<1>;
	let mut v38: R<1>;
	let mut v39: R<2>;
	let mut v33: R<2>;
	let mut v35: R<2>;
	let mut v40: bool;
	let mut v42: R<1>;
	let mut v43: u32;
	let mut v45: R<1>;
	let mut v46: R<1>;
	let mut v47: u64;
	let mut v48: u32;
	let mut v49: u32;
	let mut v50: u32;
	let mut v51: u64;
	let mut v52: R<2>;
	let mut v53: R<1>;
	'b4: {
		v1 = k;
		v9 = 0u64;
		v10 = (l64(a0)[first(&v1) & 15] as u64);
		v12 = eq64(a0, splat64(v10 as u64));
		v13 = bic_r(v1, v12);
		v14 = any(&v13);
		if v14 {
			v19 = lda_u32_o(add64(a0, cat_w(add_r(a1, splat(8u32 as u32)), R([vdupq_n_u32(0); 1]))), v1);
			v20 = add_r(a1, splat(24u32 as u32));
			v23 = lda_u32_o(add64(a0, cat_w(v20, R([vdupq_n_u32(0); 1]))), v1);
			v25 = v23;
			v27 = and_r(v20, splat(((18446744073709551608u64 as u32)) as u32));
			v29 = add_r(v27, mul_r(v25, splat(8u32 as u32)));
			v31 = add_r(v29, mul_r(a3, splat(776u32 as u32)));
			(v37, v38, v39) = (v1, v1, splat64(v9 as u64));
			'l3: loop {
				v40 = any(&v37);
				if v40 {
					v42 = iota(cx.lid0 % 32);
					v43 = (words1(v42)[first(&v37) & 15] as u32);
					v45 = ceq_r(v42, splat(v43 as u32));
					v46 = and_r(v37, v45);
					v47 = (l64(a0)[first(&v46) & 15] as u64);
					v48 = (words1(v31)[first(&v46) & 15] as u32);
					v49 = (words1(v19)[first(&v46) & 15] as u32);
					v50 = (words1(a2)[first(&v46) & 15] as u32);
					v51 = i0e10faa50cfc05b2(cx, fp.wrapping_add(3072), v46, v47, v48, v49, v50);
					v52 = bsl_w(v46, splat64(v51 as u64), v39);
					v53 = bic_r(v37, v46);
					(v37, v38, v39) = (v53, v46, v52);
					continue 'l3;
				} else {
					v35 = v39;
					break 'b4;
				}
			}
		} else {
			v33 = i0897d5631ca9f083(cx, fp.wrapping_add(0), v1, v10, a1, a2, a3);
			v35 = v33;
			break 'b4;
		}
	}
	return v35;
}

/// `clif_tape_number`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i1b94f674b5f67afa(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u32) -> u32 {
	let mut v0: R<1>;
	let mut v13: u32;
	let mut v16: u32;
	let mut v20: u32;
	let mut v18: u32;
	'b3: {
		v0 = k;
		v13 = (((a1.wrapping_add((((12u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
		if ((v13 == 17u32)) {
			v16 = iad30ee1e81ec83b8(cx, fp.wrapping_add(1536), v0, a0, a1, a2, a3);
			v20 = v16;
			break 'b3;
		} else {
			v18 = i72dfefae26ed1e91(cx, fp.wrapping_add(1536), v0, a0, a1, a2, a3);
			v20 = v18;
			break 'b3;
		}
	}
	return v20;
}

