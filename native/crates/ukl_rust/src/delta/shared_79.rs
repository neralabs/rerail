//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, improper_ctypes_definitions, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use core::arch::aarch64::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::neon::w8::*;
use super::shared::*;

/// `ch_lower`, called.
#[inline(never)]
pub(super) unsafe extern "C" fn if52598bda5e034dc(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0: u64, a1: u64, a2_0: uint32x4_t, a2_1: uint32x4_t, a3_0: uint32x4_t, a3_1: uint32x4_t, a4_0: uint32x4_t, a4_1: uint32x4_t, a5: u64, a6_0: uint32x4_t, a6_1: uint32x4_t, a7: bool) -> R<2> {
	let k = R([k_0, k_1]);
	let a2 = R([a2_0, a2_1]);
	let a3 = R([a3_0, a3_1]);
	let a4 = R([a4_0, a4_1]);
	let a6 = R([a6_0, a6_1]);
	let mut v25: R<2>;
	let mut v34: R<2>;
	let mut v36: u32;
	let mut v56: u32;
	let mut v57: R<4>;
	let mut v58: R<2>;
	let mut v60: R<2>;
	let mut v61: R<2>;
	let mut v62: R<2>;
	let mut v63: bool;
	let mut v65: R<4>;
	let mut v66: R<4>;
	let mut v67: R<4>;
	let mut v68: R<4>;
	let mut v69: R<2>;
	let mut v70: R<2>;
	let mut v71: R<4>;
	let mut v72: R<2>;
	let mut v73: R<2>;
	let mut v75: u32;
	let mut v76: i64;
	let mut v78: u32;
	let mut v79: i64;
	let mut v81: u32;
	let mut v82: i64;
	let mut v87: R<2>;
	let mut v88: u32;
	let mut v89: R<2>;
	let mut v90: R<2>;
	let mut v85: R<2>;
	let mut v91: bool;
	let mut v128: R<2>;
	let mut v129: R<2>;
	let mut v130: bool;
	let mut v93: R<2>;
	let mut v94: R<2>;
	let mut v133: R<2>;
	let mut v134: R<4>;
	let mut v135: R<2>;
	let mut v137: R<2>;
	let mut v138: R<2>;
	let mut v139: bool;
	let mut v95: R<4>;
	let mut v96: R<2>;
	let mut v97: R<2>;
	let mut v98: R<2>;
	let mut v99: R<2>;
	let mut v100: R<2>;
	let mut v101: R<2>;
	let mut v102: R<4>;
	let mut v103: R<2>;
	let mut v106: R<2>;
	let mut v107: R<2>;
	let mut v109: R<4>;
	let mut v112: R<2>;
	let mut v114: R<4>;
	let mut v117: R<2>;
	let mut v119: R<4>;
	let mut v120: R<2>;
	let mut v122: R<2>;
	let mut v124: R<4>;
	let mut v143: R<2>;
	let mut v144: R<4>;
	let mut v145: R<2>;
	let mut v146: R<2>;
	let mut v147: R<2>;
	let mut v148: R<2>;
	let mut v149: R<2>;
	let mut v152: R<2>;
	let mut v153: R<2>;
	let mut v154: R<2>;
	let mut v157: R<2>;
	let mut v158: R<2>;
	let mut v167: R<2>;
	let mut v159: R<2>;
	let mut v160: bool;
	let mut v169: R<2>;
	let mut v173: R<2>;
	let mut v174: R<2>;
	let mut v175: R<2>;
	let mut v176: R<2>;
	let mut v178: R<2>;
	let mut v179: R<2>;
	let mut v181: R<2>;
	let mut v182: R<2>;
	let mut v183: R<2>;
	let mut v185: R<2>;
	let mut v186: R<2>;
	let mut v188: R<2>;
	let mut v189: R<2>;
	let mut v190: R<2>;
	let mut v192: R<2>;
	let mut v193: R<2>;
	let mut v197: R<2>;
	let mut v199: R<4>;
	let mut v200: R<2>;
	let mut v204: R<2>;
	let mut v206: R<4>;
	let mut v208: R<2>;
	let mut v212: R<2>;
	let mut v216: R<2>;
	let mut v220: R<2>;
	let mut v224: R<4>;
	let mut v1492: u64;
	let mut v226: R<2>;
	let mut v227: bool;
	let mut v229: R<2>;
	let mut v231: R<2>;
	let mut v232: R<2>;
	let mut v233: bool;
	let mut v162: u32;
	let mut v241: R<2>;
	let mut v245: R<2>;
	let mut v249: R<2>;
	let mut v253: R<2>;
	let mut v257: R<2>;
	let mut v261: R<2>;
	let mut v265: R<2>;
	let mut v278: R<2>;
	let mut v279: u32;
	let mut v280: R<2>;
	let mut v281: R<2>;
	let mut v282: R<2>;
	let mut v271: R<2>;
	let mut v272: R<2>;
	let mut v273: R<2>;
	let mut v274: R<2>;
	let mut v236: R<4>;
	let mut v238: R<2>;
	let mut v283: bool;
	let mut v275: R<2>;
	let mut v276: bool;
	let mut v292: R<2>;
	let mut v293: R<2>;
	let mut v294: bool;
	let mut v285: R<2>;
	let mut v286: R<2>;
	let mut v287: R<2>;
	let mut v405: R<2>;
	let mut v406: u32;
	let mut v407: R<4>;
	let mut v408: R<2>;
	let mut v409: R<2>;
	let mut v410: R<2>;
	let mut v411: R<2>;
	let mut v412: R<2>;
	let mut v413: R<2>;
	let mut v297: R<4>;
	let mut v298: R<2>;
	let mut v300: u32;
	let mut v301: u32;
	let mut v302: R<2>;
	let mut v304: R<4>;
	let mut v307: R<2>;
	let mut v308: R<2>;
	let mut v309: R<2>;
	let mut v310: bool;
	let mut v288: R<2>;
	let mut v289: bool;
	let mut v414: bool;
	let mut v313: R<4>;
	let mut v314: R<2>;
	let mut v316: R<2>;
	let mut v317: R<2>;
	let mut v318: R<2>;
	let mut v319: R<2>;
	let mut v322: R<2>;
	let mut v325: R<2>;
	let mut v326: R<2>;
	let mut v327: bool;
	let mut v330: R<2>;
	let mut v331: R<2>;
	let mut v391: R<2>;
	let mut v398: R<2>;
	let mut v400: R<2>;
	let mut v423: R<2>;
	let mut v424: R<2>;
	let mut v425: bool;
	let mut v416: R<2>;
	let mut v417: R<2>;
	let mut v418: R<2>;
	let mut v348: R<2>;
	let mut v333: R<2>;
	let mut v334: R<2>;
	let mut v335: R<2>;
	let mut v336: R<2>;
	let mut v337: R<2>;
	let mut v339: R<2>;
	let mut v340: R<2>;
	let mut v341: R<2>;
	let mut v342: R<2>;
	let mut v343: R<2>;
	let mut v344: bool;
	let mut v428: bool;
	let mut v419: R<2>;
	let mut v420: bool;
	let mut v351: R<2>;
	let mut v354: R<2>;
	let mut v355: R<2>;
	let mut v358: R<2>;
	let mut v361: u32;
	let mut v362: R<2>;
	let mut v367: u32;
	let mut v368: R<2>;
	let mut v370: R<4>;
	let mut v371: R<4>;
	let mut v375: u32;
	let mut v376: R<2>;
	let mut v378: R<4>;
	let mut v379: R<4>;
	let mut v386: R<2>;
	let mut v432: R<2>;
	let mut v435: R<2>;
	let mut v1267: R<2>;
	let mut v1268: bool;
	let mut v436: R<2>;
	let mut v437: R<2>;
	let mut v438: R<2>;
	let mut v439: R<2>;
	let mut v440: bool;
	let mut v1272: R<2>;
	let mut v1278: R<2>;
	let mut v1284: R<2>;
	let mut v1290: R<2>;
	let mut v1296: R<2>;
	let mut v1302: R<2>;
	let mut v1308: R<2>;
	let mut v1314: R<2>;
	let mut v1318: R<2>;
	let mut v1320: R<2>;
	let mut v1321: R<2>;
	let mut v1324: R<2>;
	let mut v1325: R<2>;
	let mut v388: u32;
	let mut v442: bool;
	let mut v445: R<2>;
	let mut v1326: R<2>;
	let mut v1327: bool;
	let mut v466: R<2>;
	let mut v464: R<2>;
	let mut v449: R<4>;
	let mut v450: R<2>;
	let mut v451: R<4>;
	let mut v1490: u64;
	let mut v452: R<4>;
	let mut v1491: u64;
	let mut v454: R<4>;
	let mut v455: R<4>;
	let mut v456: R<2>;
	let mut v458: R<2>;
	let mut v459: R<2>;
	let mut v460: bool;
	let mut v1330: R<2>;
	let mut v1336: R<2>;
	let mut v1342: R<2>;
	let mut v1348: R<2>;
	let mut v1350: R<4>;
	let mut v1355: R<2>;
	let mut v1361: R<2>;
	let mut v1367: R<2>;
	let mut v1373: R<2>;
	let mut v1374: u32;
	let mut v1375: R<2>;
	let mut v1376: R<2>;
	let mut v1377: R<2>;
	let mut v467: R<2>;
	let mut v469: R<2>;
	let mut v470: u32;
	let mut v471: R<2>;
	let mut v659: R<4>;
	let mut v1493: u64;
	let mut v661: R<2>;
	let mut v663: R<2>;
	let mut v664: R<2>;
	let mut v665: R<2>;
	let mut v666: R<2>;
	let mut v667: R<2>;
	let mut v668: R<2>;
	let mut v669: R<2>;
	let mut v672: R<2>;
	let mut v673: R<2>;
	let mut v674: R<2>;
	let mut v675: R<2>;
	let mut v1378: bool;
	let mut v472: bool;
	let mut v676: R<2>;
	let mut v677: R<2>;
	let mut v678: bool;
	let mut v1387: R<2>;
	let mut v1388: R<2>;
	let mut v1389: bool;
	let mut v1380: R<2>;
	let mut v1381: R<2>;
	let mut v1382: R<2>;
	let mut v481: R<2>;
	let mut v485: R<2>;
	let mut v486: R<2>;
	let mut v487: bool;
	let mut v474: R<2>;
	let mut v682: R<2>;
	let mut v683: R<2>;
	let mut v684: R<2>;
	let mut v685: R<2>;
	let mut v686: R<2>;
	let mut v687: R<2>;
	let mut v1392: R<4>;
	let mut v1393: R<2>;
	let mut v1394: R<2>;
	let mut v1396: R<2>;
	let mut v1398: R<2>;
	let mut v1399: R<2>;
	let mut v1400: R<2>;
	let mut v1401: bool;
	let mut v1383: R<2>;
	let mut v1384: bool;
	let mut v490: u64;
	let mut v493: R<2>;
	let mut v494: R<2>;
	let mut v495: R<2>;
	let mut v496: bool;
	let mut v475: R<2>;
	let mut v477: R<2>;
	let mut v478: R<2>;
	let mut v479: bool;
	let mut v692: R<2>;
	let mut v695: R<2>;
	let mut v688: R<2>;
	let mut v689: bool;
	let mut v1404: R<4>;
	let mut v1405: R<2>;
	let mut v1407: R<2>;
	let mut v1408: R<2>;
	let mut v1409: R<2>;
	let mut v1410: R<2>;
	let mut v1411: R<2>;
	let mut v1412: R<2>;
	let mut v1415: R<2>;
	let mut v1418: R<2>;
	let mut v1419: R<2>;
	let mut v1422: R<2>;
	let mut v1423: R<2>;
	let mut v1424: R<2>;
	let mut v1425: R<2>;
	let mut v1481: R<2>;
	let mut v1485: R<2>;
	let mut v1487: R<2>;
	let mut v499: R<2>;
	let mut v500: R<2>;
	let mut v503: R<2>;
	let mut v515: R<2>;
	let mut v516: u32;
	let mut v517: R<2>;
	let mut v696: R<2>;
	let mut v697: R<2>;
	let mut v699: R<2>;
	let mut v700: R<2>;
	let mut v701: R<2>;
	let mut v702: R<2>;
	let mut v704: R<2>;
	let mut v705: R<2>;
	let mut v708: R<2>;
	let mut v710: R<2>;
	let mut v711: u32;
	let mut v712: R<2>;
	let mut v713: R<2>;
	let mut v714: R<2>;
	let mut v715: R<2>;
	let mut v716: R<2>;
	let mut v1264: u32;
	let mut v1427: R<2>;
	let mut v1428: R<2>;
	let mut v1429: R<2>;
	let mut v1430: R<2>;
	let mut v1431: R<2>;
	let mut v1433: R<2>;
	let mut v1434: R<2>;
	let mut v1435: R<2>;
	let mut v1436: R<2>;
	let mut v1437: R<2>;
	let mut v1438: bool;
	let mut v504: R<2>;
	let mut v505: R<2>;
	let mut v506: R<2>;
	let mut v507: R<2>;
	let mut v508: bool;
	let mut v518: bool;
	let mut v717: bool;
	let mut v1442: R<2>;
	let mut v1444: R<2>;
	let mut v1450: R<2>;
	let mut v1456: R<2>;
	let mut v1458: R<4>;
	let mut v1459: R<4>;
	let mut v1464: R<2>;
	let mut v1466: R<4>;
	let mut v1467: R<4>;
	let mut v1474: R<2>;
	let mut v510: u32;
	let mut v523: R<2>;
	let mut v526: R<2>;
	let mut v527: R<2>;
	let mut v528: bool;
	let mut v520: R<2>;
	let mut v728: R<2>;
	let mut v729: R<2>;
	let mut v730: bool;
	let mut v719: R<2>;
	let mut v720: R<2>;
	let mut v721: R<2>;
	let mut v722: R<2>;
	let mut v723: R<2>;
	let mut v531: u64;
	let mut v534: R<2>;
	let mut v535: R<2>;
	let mut v536: R<2>;
	let mut v537: bool;
	let mut v521: R<2>;
	let mut v555: R<2>;
	let mut v556: u32;
	let mut v557: R<2>;
	let mut v733: R<4>;
	let mut v734: R<2>;
	let mut v736: R<2>;
	let mut v737: R<2>;
	let mut v738: R<2>;
	let mut v739: R<2>;
	let mut v740: R<2>;
	let mut v741: bool;
	let mut v724: R<2>;
	let mut v725: bool;
	let mut v1476: u32;
	let mut v540: R<2>;
	let mut v542: R<2>;
	let mut v545: R<2>;
	let mut v558: bool;
	let mut v744: R<2>;
	let mut v745: R<2>;
	let mut v746: R<2>;
	let mut v747: bool;
	let mut v750: R<2>;
	let mut v751: R<2>;
	let mut v771: R<2>;
	let mut v772: R<2>;
	let mut v773: bool;
	let mut v546: R<2>;
	let mut v547: R<2>;
	let mut v548: R<2>;
	let mut v549: R<2>;
	let mut v550: bool;
	let mut v562: R<2>;
	let mut v565: R<2>;
	let mut v566: R<2>;
	let mut v567: bool;
	let mut v560: R<2>;
	let mut v753: R<4>;
	let mut v754: R<2>;
	let mut v756: R<2>;
	let mut v759: R<2>;
	let mut v776: R<2>;
	let mut v777: R<2>;
	let mut v780: R<2>;
	let mut v552: u32;
	let mut v570: u64;
	let mut v574: R<2>;
	let mut v575: R<2>;
	let mut v576: R<2>;
	let mut v577: R<2>;
	let mut v578: bool;
	let mut v760: R<2>;
	let mut v761: R<2>;
	let mut v762: R<2>;
	let mut v764: R<2>;
	let mut v765: R<2>;
	let mut v766: R<2>;
	let mut v768: u32;
	let mut v781: R<2>;
	let mut v782: bool;
	let mut v581: u32;
	let mut v584: R<2>;
	let mut v585: R<2>;
	let mut v588: R<2>;
	let mut v791: R<2>;
	let mut v792: u32;
	let mut v793: R<2>;
	let mut v786: R<2>;
	let mut v787: R<2>;
	let mut v788: R<2>;
	let mut v789: R<2>;
	let mut v589: R<2>;
	let mut v590: R<2>;
	let mut v591: bool;
	let mut v794: bool;
	let mut v595: R<2>;
	let mut v596: u32;
	let mut v597: R<2>;
	let mut v815: bool;
	let mut v796: R<2>;
	let mut v854: R<2>;
	let mut v855: R<2>;
	let mut v856: R<2>;
	let mut v859: R<2>;
	let mut v860: R<2>;
	let mut v861: R<2>;
	let mut v862: R<2>;
	let mut v863: R<2>;
	let mut v864: R<2>;
	let mut v865: R<2>;
	let mut v867: R<2>;
	let mut v869: R<2>;
	let mut v870: R<2>;
	let mut v872: R<2>;
	let mut v873: R<2>;
	let mut v874: bool;
	let mut v877: R<2>;
	let mut v878: R<2>;
	let mut v879: R<2>;
	let mut v880: R<2>;
	let mut v881: R<2>;
	let mut v598: bool;
	let mut v819: R<2>;
	let mut v822: R<2>;
	let mut v797: R<2>;
	let mut v799: R<2>;
	let mut v800: R<2>;
	let mut v801: R<2>;
	let mut v802: R<2>;
	let mut v803: R<2>;
	let mut v804: R<2>;
	let mut v806: R<2>;
	let mut v807: R<2>;
	let mut v808: R<2>;
	let mut v809: R<2>;
	let mut v810: R<2>;
	let mut v811: R<2>;
	let mut v812: R<2>;
	let mut v813: R<2>;
	let mut v886: R<2>;
	let mut v889: R<2>;
	let mut v890: R<2>;
	let mut v891: R<2>;
	let mut v892: bool;
	let mut v882: R<2>;
	let mut v883: R<2>;
	let mut v884: bool;
	let mut v607: bool;
	let mut v600: R<2>;
	let mut v823: R<2>;
	let mut v824: R<2>;
	let mut v825: bool;
	let mut v895: R<2>;
	let mut v896: R<2>;
	let mut v897: bool;
	let mut v900: R<2>;
	let mut v930: R<2>;
	let mut v933: R<2>;
	let mut v934: R<2>;
	let mut v935: bool;
	let mut v611: R<2>;
	let mut v614: R<2>;
	let mut v601: R<2>;
	let mut v603: R<2>;
	let mut v604: R<2>;
	let mut v605: R<2>;
	let mut v831: u64;
	let mut v832: u32;
	let mut v834: bool;
	let mut v914: R<2>;
	let mut v915: R<2>;
	let mut v916: R<2>;
	let mut v917: bool;
	let mut v920: R<2>;
	let mut v903: R<2>;
	let mut v904: R<2>;
	let mut v905: R<2>;
	let mut v906: R<2>;
	let mut v909: R<2>;
	let mut v910: R<2>;
	let mut v912: R<2>;
	let mut v939: R<2>;
	let mut v940: R<2>;
	let mut v941: bool;
	let mut v944: R<2>;
	let mut v945: R<2>;
	let mut v615: R<2>;
	let mut v616: R<2>;
	let mut v617: bool;
	let mut v837: u32;
	let mut v840: R<2>;
	let mut v843: R<2>;
	let mut v923: R<2>;
	let mut v924: R<2>;
	let mut v927: R<2>;
	let mut v921: R<2>;
	let mut v953: R<2>;
	let mut v954: R<2>;
	let mut v956: R<2>;
	let mut v957: R<2>;
	let mut v959: R<2>;
	let mut v960: R<2>;
	let mut v964: R<2>;
	let mut v967: R<2>;
	let mut v946: R<2>;
	let mut v948: R<2>;
	let mut v949: R<2>;
	let mut v950: bool;
	let mut v619: R<2>;
	let mut v622: R<2>;
	let mut v623: R<2>;
	let mut v624: R<2>;
	let mut v629: R<2>;
	let mut v630: R<2>;
	let mut v631: R<2>;
	let mut v632: bool;
	let mut v844: R<2>;
	let mut v845: R<2>;
	let mut v846: R<2>;
	let mut v847: R<2>;
	let mut v848: bool;
	let mut v928: R<2>;
	let mut v969: R<2>;
	let mut v970: R<2>;
	let mut v971: bool;
	let mut v1052: R<2>;
	let mut v1055: R<2>;
	let mut v1056: R<2>;
	let mut v1059: R<2>;
	let mut v635: R<2>;
	let mut v636: R<2>;
	let mut v639: R<2>;
	let mut v850: u32;
	let mut v973: R<4>;
	let mut v974: R<2>;
	let mut v976: R<2>;
	let mut v977: R<2>;
	let mut v978: bool;
	let mut v981: R<2>;
	let mut v1060: R<2>;
	let mut v1062: R<2>;
	let mut v1068: R<2>;
	let mut v1070: R<4>;
	let mut v1075: R<2>;
	let mut v1081: R<2>;
	let mut v1083: R<4>;
	let mut v1084: R<4>;
	let mut v1089: R<2>;
	let mut v1091: R<4>;
	let mut v1092: R<4>;
	let mut v1097: R<2>;
	let mut v1102: R<2>;
	let mut v1103: u32;
	let mut v1104: R<2>;
	let mut v640: R<2>;
	let mut v641: R<2>;
	let mut v642: bool;
	let mut v988: R<4>;
	let mut v989: R<2>;
	let mut v991: R<2>;
	let mut v992: R<2>;
	let mut v993: bool;
	let mut v983: R<2>;
	let mut v984: R<2>;
	let mut v985: R<2>;
	let mut v986: bool;
	let mut v1105: bool;
	let mut v644: R<2>;
	let mut v646: R<2>;
	let mut v649: R<2>;
	let mut v998: R<2>;
	let mut v1001: R<2>;
	let mut v1003: R<2>;
	let mut v1004: R<2>;
	let mut v1005: R<2>;
	let mut v1006: R<2>;
	let mut v1007: bool;
	let mut v1034: R<2>;
	let mut v1037: R<2>;
	let mut v1145: R<2>;
	let mut v1146: R<2>;
	let mut v1147: bool;
	let mut v1107: R<2>;
	let mut v650: R<2>;
	let mut v651: R<2>;
	let mut v652: R<2>;
	let mut v653: R<2>;
	let mut v654: bool;
	let mut v1011: R<2>;
	let mut v1013: R<2>;
	let mut v1014: R<2>;
	let mut v1016: R<2>;
	let mut v1017: R<2>;
	let mut v1019: R<2>;
	let mut v1020: R<2>;
	let mut v1025: R<2>;
	let mut v1028: R<2>;
	let mut v1042: R<2>;
	let mut v1043: R<2>;
	let mut v1044: R<2>;
	let mut v1045: R<2>;
	let mut v1046: R<2>;
	let mut v1047: R<2>;
	let mut v1048: R<2>;
	let mut v1150: R<4>;
	let mut v1151: R<2>;
	let mut v1152: R<2>;
	let mut v1154: R<2>;
	let mut v1156: R<2>;
	let mut v1158: R<4>;
	let mut v1161: R<2>;
	let mut v1162: R<2>;
	let mut v1163: bool;
	let mut v1109: R<2>;
	let mut v1112: R<2>;
	let mut v1114: R<4>;
	let mut v1116: R<2>;
	let mut v1118: R<2>;
	let mut v1120: R<2>;
	let mut v1124: R<2>;
	let mut v1125: R<2>;
	let mut v1131: R<2>;
	let mut v1138: R<2>;
	let mut v1140: R<2>;
	let mut v1141: R<2>;
	let mut v1142: R<2>;
	let mut v656: u32;
	let mut v1029: R<2>;
	let mut v1030: R<2>;
	let mut v1031: R<2>;
	let mut v1166: R<4>;
	let mut v1167: R<2>;
	let mut v1168: R<2>;
	let mut v1171: R<2>;
	let mut v1172: R<2>;
	let mut v1173: R<2>;
	let mut v1174: R<2>;
	let mut v1177: R<2>;
	let mut v1179: R<4>;
	let mut v1180: R<2>;
	let mut v1181: R<2>;
	let mut v1182: bool;
	let mut v1185: R<2>;
	let mut v1186: R<2>;
	let mut v1225: R<2>;
	let mut v1226: R<2>;
	let mut v1227: R<2>;
	let mut v1228: R<2>;
	let mut v1229: R<2>;
	let mut v1230: R<2>;
	let mut v1231: bool;
	let mut v1187: R<2>;
	let mut v1189: R<2>;
	let mut v1192: R<2>;
	let mut v1193: R<2>;
	let mut v1196: R<2>;
	let mut v1200: R<2>;
	let mut v1206: R<2>;
	let mut v1208: R<4>;
	let mut v1209: R<4>;
	let mut v1214: R<2>;
	let mut v1216: R<4>;
	let mut v1217: R<4>;
	let mut v1222: R<2>;
	let mut v1223: bool;
	let mut v1235: R<2>;
	let mut v1238: R<2>;
	let mut v1239: R<2>;
	let mut v1240: R<2>;
	let mut v1241: bool;
	let mut v1261: u32;
	let mut v1244: R<2>;
	let mut v1247: R<2>;
	let mut v1248: bool;
	let mut v1251: R<2>;
	let mut v1252: R<2>;
	let mut v1255: R<2>;
	let mut v1258: R<2>;
	'b4: {
		v25 = k;
		v34 = R([vdupq_n_u32(0); 2]);
		v36 = 0u32;
		v56 = (((a0.wrapping_add(204u64) as u64)) as *const u32).read_unaligned();
		v57 = fla((fp as u64).wrapping_add(8704), 56);
		v58 = { let c0: R<4> = splat64(a0 as u64); let c1: R<4> = splat64(a1 as u64); ia31690a255a33190(cx, fp.wrapping_add(23040), v25[0], v25[1], c0[0], c0[1], c0[2], c0[3], c1[0], c1[1], c1[2], c1[3], a2[0], a2[1], a3[0], a3[1], v57[0], v57[1], v57[2], v57[3]) };
		v60 = ceq_r(v58, R([vdupq_n_u32(0); 2]));
		v61 = and_r(v25, v60);
		v62 = bic_r(v25, v61);
		v63 = any(&v62);
		if v63 {
			v65 = ld_u64(((fp as u64).wrapping_add(8704)) as *const u8, iota(0), 56);
			v66 = fla((fp as u64).wrapping_add(8712), 56);
			v67 = ld_u64(((fp as u64).wrapping_add(8712)) as *const u8, iota(0), 56);
			v68 = fla((fp as u64).wrapping_add(8752), 56);
			v69 = ld_u32(((fp as u64).wrapping_add(8752)) as *const u8, iota(0), 56);
			v70 = i3a88d1e4cbc87c1d(cx, fp.wrapping_add(23040), v62[0], v62[1], a0, a1, v65[0], v65[1], v65[2], v65[3], v67[0], v67[1], v67[2], v67[3]);
			v71 = { let c0: R<4> = splat64(a1 as u64); i391081f260f00d8e(cx, fp.wrapping_add(23040), v62[0], v62[1], c0[0], c0[1], c0[2], c0[3], v57[0], v57[1], v57[2], v57[3]) };
			v72 = { let c0: R<4> = splat64(a0 as u64); let c1: R<4> = splat64(a1 as u64); ief4b5129d0c609b3(cx, fp.wrapping_add(23040), v62[0], v62[1], c0[0], c0[1], c0[2], c0[3], c1[0], c1[1], c1[2], c1[3], v57[0], v57[1], v57[2], v57[3]) };
			v73 = { let c0: R<4> = splat64(a1 as u64); i2d3e0fc48248c99e(cx, fp.wrapping_add(23040), v62[0], v62[1], c0[0], c0[1], c0[2], c0[3], v57[0], v57[1], v57[2], v57[3]) };
			v75 = (((a1.wrapping_add(424u64) as u64)) as *const u32).read_unaligned();
			v76 = (v75 as i64);
			v78 = (((a1.wrapping_add(420u64) as u64)) as *const u32).read_unaligned();
			v79 = (v78 as i64);
			v81 = (((a1.wrapping_add(428u64) as u64)) as *const u32).read_unaligned();
			v82 = (v81 as i64);
			(v87, v88, v89, v90) = (v62, 0u32, splat(0u32 as u32), splat(4294967295u32 as u32));
			'l3: loop {
				'b9: {
					v91 = any(&v87);
					if v91 {
						v128 = clt_r(splat(v88 as u32), v69);
						v129 = and_r(v87, v128);
						v130 = any(&v129);
						if v130 {
							'b14: {
								v133 = { let c0: R<4> = splat64(a0 as u64); let c1: R<4> = splat64(a1 as u64); let c2: R<2> = splat(v88 as u32); if96168648d74a46c(cx, fp.wrapping_add(23040), v129[0], v129[1], c0[0], c0[1], c0[2], c0[3], c1[0], c1[1], c1[2], c1[3], v57[0], v57[1], v57[2], v57[3], c2[0], c2[1]) };
								v134 = { let c0: R<4> = splat64(a0 as u64); let c1: R<4> = splat64(a1 as u64); ibb88a3ece673216d(cx, fp.wrapping_add(23040), v129[0], v129[1], c0[0], c0[1], c0[2], c0[3], c1[0], c1[1], c1[2], c1[3], v57[0], v57[1], v57[2], v57[3], v133[0], v133[1]) };
								v135 = id352736a5760e888(cx, fp.wrapping_add(23040), v129[0], v129[1], a1, v134[0], v134[1], v134[2], v134[3]);
								v137 = ceq_r(v135, R([vdupq_n_u32(0); 2]));
								v138 = and_r(v129, v137);
								v139 = any(&v138);
								if v139 {
									v143 = bsl_r(v138, add_r(v89, splat(1u32 as u32)), v89);
									v144 = fla((fp as u64).wrapping_add(8748), 56);
									v145 = ld_u32(((fp as u64).wrapping_add(8748)) as *const u8, iota(0), 56);
									v146 = cgt_r(v145, splat(0u32 as u32));
									v147 = v146;
									v148 = and_r(v138, v147);
									v149 = ld_u32(((fp as u64).wrapping_add(8748)) as *const u8, iota(0), 56);
									v152 = and_r(v146, ceq_r(v143, v149));
									v153 = and_r(v138, v152);
									v154 = bsl_r(v153, splat(v88 as u32), v90);
									(v157, v158) = (v143, v154);
									break 'b14;
								} else {
									(v157, v158) = (v89, v90);
									break 'b14;
								}
							}
							v159 = bic_r(v129, v61);
							v160 = any(&v159);
							if v160 {
								v162 = v88.wrapping_add(1u32);
								(v87, v88, v89, v90) = (v159, v162, v157, v158);
								continue 'l3;
							} else {
								(v93, v94) = (v157, v158);
								break 'b9;
							}
						} else {
							(v93, v94) = (v89, v90);
							break 'b9;
						}
					} else {
						(v93, v94) = (v89, v90);
						break 'b9;
					}
				}
				'b15: {
					v95 = fla((fp as u64).wrapping_add(8732), 56);
					v96 = ld_u32(((fp as u64).wrapping_add(8732)) as *const u8, iota(0), 56);
					v97 = ceq_r(v96, splat(0u32 as u32));
					v98 = ceq_r(v70, R([vdupq_n_u32(0); 2]));
					v99 = and_r(v97, v98);
					v100 = v99;
					v101 = and_r(v62, v100);
					v102 = fla((fp as u64).wrapping_add(8748), 56);
					v103 = ld_u32(((fp as u64).wrapping_add(8748)) as *const u8, iota(0), 56);
					v106 = and_r(v99, ceq_r(v103, add_r(v93, splat(1u32 as u32))));
					v107 = add_r(a4, splat(0u32 as u32));
					v109 = add64(splat64(a1 as u64), cat_w(v107, R([vdupq_n_u32(0); 2])));
					stg_u32_o((0u64.wrapping_add((a1 as u64))) as *mut u8, v107, 1, v62, (lo::<2, 4>(v65)));
					v112 = add_r(a4, splat(4u32 as u32));
					v114 = add64(splat64(a1 as u64), cat_w(v112, R([vdupq_n_u32(0); 2])));
					stg_u32_o((0u64.wrapping_add((a1 as u64))) as *mut u8, v112, 1, v62, (lo::<2, 4>(v67)));
					v117 = add_r(a4, splat(8u32 as u32));
					v119 = add64(splat64(a1 as u64), cat_w(v117, R([vdupq_n_u32(0); 2])));
					v120 = lo::<2, 4>(v71);
					stg_u32_o((0u64.wrapping_add((a1 as u64))) as *mut u8, v117, 1, v62, v120);
					v122 = add_r(a4, splat(12u32 as u32));
					v124 = add64(splat64(a1 as u64), cat_w(v122, R([vdupq_n_u32(0); 2])));
					if ((v56 == 4294967295u32)) {
						v167 = splat(4294967295u32 as u32);
						break 'b15;
					} else {
						if v63 {
							v229 = { let c0: R<4> = splat64(a0 as u64); i2451bde5b56a4ba3(cx, fp.wrapping_add(31232), v62[0], v62[1], c0[0], c0[1], c0[2], c0[3], v56, 0u32, v65[0], v65[1], v65[2], v65[3]) };
							v231 = ceq_r(v229, splat(4294967295u32 as u32));
							v232 = bic_r(v62, v231);
							v233 = any(&v232);
							if v233 {
								v236 = id85424c7ffd1f0f4(cx, fp.wrapping_add(31232), v232[0], v232[1], a0, v56, v229[0], v229[1], 1u32);
								v238 = bsl_r(v232, (lo::<2, 4>(v236)), splat(4294967295u32 as u32));
								v167 = v238;
								break 'b15;
							} else {
								v167 = splat(4294967295u32 as u32);
								break 'b15;
							}
						} else {
							v167 = splat(v36 as u32);
							break 'b15;
						}
					}
				}
				'b25: {
					stg_u32_o((0u64.wrapping_add((a1 as u64))) as *mut u8, v122, 1, v62, v167);
					v169 = add_r(a4, splat(16u32 as u32));
					stg_u32_o((0u64.wrapping_add((a1 as u64))) as *mut u8, v169, 1, v62, v94);
					v173 = v70;
					v174 = bic_r(v62, v173);
					v175 = v106;
					v176 = bic_r(v174, v175);
					v178 = bsl_r(v174, bsl_r(v176, splat(1u32 as u32), splat(2u32 as u32)), splat(0u32 as u32));
					v179 = ld_u32(((fp as u64).wrapping_add(8732)) as *const u8, iota(0), 56);
					v181 = ceq_r(v179, splat(1u32 as u32));
					v182 = and_r(v62, v181);
					v183 = bic_r(v182, v173);
					v185 = bsl_r(v182, bsl_r(v183, splat(3u32 as u32), splat(5u32 as u32)), v178);
					v186 = ld_u32(((fp as u64).wrapping_add(8732)) as *const u8, iota(0), 56);
					v188 = ceq_r(v186, splat(2u32 as u32));
					v189 = and_r(v62, v188);
					v190 = bic_r(v189, v173);
					v192 = bsl_r(v189, bsl_r(v190, splat(4u32 as u32), splat(6u32 as u32)), v185);
					v193 = add_r(a4, splat(20u32 as u32));
					stg_u32_o((0u64.wrapping_add((a1 as u64))) as *mut u8, v193, 1, v62, v192);
					v197 = add_r(a4, splat(24u32 as u32));
					v199 = add64(splat64(a1 as u64), cat_w(v197, R([vdupq_n_u32(0); 2])));
					v200 = bic_r(v62, v175);
					stg_u32_o((0u64.wrapping_add((a1 as u64))) as *mut u8, v197, 1, v62, add_r(v69, bsl_r(v200, splat(0u32 as u32), splat(1u32 as u32))));
					v204 = add_r(a4, splat(28u32 as u32));
					v206 = add64(splat64(a1 as u64), cat_w(v204, R([vdupq_n_u32(0); 2])));
					{ let i = words2(v204); stj_u32(v62, splat(0u32 as u32), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
					v208 = add_r(a4, splat(32u32 as u32));
					stg_u32_o((0u64.wrapping_add((a1 as u64))) as *mut u8, v208, 1, v62, v72);
					v212 = add_r(a4, splat(36u32 as u32));
					stg_u32_o((0u64.wrapping_add((a1 as u64))) as *mut u8, v212, 1, v62, a2);
					v216 = add_r(a4, splat(40u32 as u32));
					stg_u32_o((0u64.wrapping_add((a1 as u64))) as *mut u8, v216, 1, v62, a3);
					v220 = add_r(a4, splat(44u32 as u32));
					stg_u32_o((0u64.wrapping_add((a1 as u64))) as *mut u8, v220, 1, v62, splat(0u32 as u32));
					v224 = fla((fp as u64).wrapping_add(14336), 4);
					v1492 = (fp as u64).wrapping_add(14336);
					{ let v = splat(0u32 as u32); { let o: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(14336)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let w: R<2> = bsl_r(v62, v, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(14336)).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } }
					v226 = and_r(v62, v175);
					v227 = any(&v226);
					if v227 {
						v241 = add_r(a4, splat(48u32 as u32));
						stg_u32_o((0u64.wrapping_add((a1 as u64))) as *mut u8, v241, 1, v226, splat(7u32 as u32));
						v245 = add_r(a4, splat(52u32 as u32));
						stg_u32_o((0u64.wrapping_add((a1 as u64))) as *mut u8, v245, 1, v226, v120);
						v249 = add_r(a4, splat(56u32 as u32));
						stg_u32_o((0u64.wrapping_add((a1 as u64))) as *mut u8, v249, 1, v226, v72);
						v253 = add_r(a4, splat(60u32 as u32));
						stg_u32_o((0u64.wrapping_add((a1 as u64))) as *mut u8, v253, 1, v226, splat(511u32 as u32));
						v257 = add_r(a4, splat(64u32 as u32));
						stg_u32_o((0u64.wrapping_add((a1 as u64))) as *mut u8, v257, 1, v226, splat(4294967295u32 as u32));
						v261 = add_r(a4, splat(68u32 as u32));
						stg_u32_o((0u64.wrapping_add((a1 as u64))) as *mut u8, v261, 1, v226, splat(4294967295u32 as u32));
						v265 = add_r(a4, splat(72u32 as u32));
						stg_u32_o((0u64.wrapping_add((a1 as u64))) as *mut u8, v265, 1, v226, splat(0u32 as u32));
						(v278, v279, v280, v281, v282) = (v226, 0u32, splat(0u32 as u32), v61, splat(0u32 as u32));
						'l24: loop {
							'b32: {
								v283 = any(&v278);
								if v283 {
									v292 = clt_r(splat(v279 as u32), v72);
									v293 = and_r(v278, v292);
									v294 = any(&v293);
									if v294 {
										'b42: {
											v297 = fla((fp as u64).wrapping_add(15616), 8);
											v298 = { let c0: R<4> = splat64(a0 as u64); let c1: R<4> = splat64(a1 as u64); id0f6fa23a65f7f89(cx, fp.wrapping_add(23040), v293[0], v293[1], c0[0], c0[1], c0[2], c0[3], c1[0], c1[1], c1[2], c1[3], v57[0], v57[1], v57[2], v57[3], v279, v297[0], v297[1], v297[2], v297[3]) };
											v300 = 20u32.wrapping_add(4u32.wrapping_mul(v279));
											v301 = 4u32.wrapping_mul(v300);
											v302 = add_r(a4, splat(v301 as u32));
											v304 = add64(splat64(a1 as u64), cat_w(v302, R([vdupq_n_u32(0); 2])));
											{ let i = words2(v302); stj_u32(v293, splat(0u32 as u32), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
											v307 = ceq_r(v298, splat(1u32 as u32));
											v308 = and_r(v293, v307);
											v309 = bic_r(v293, v307);
											v310 = any(&v308);
											if v310 {
												v313 = ld64n((fp as u64).wrapping_add(15616) as u64);
												v314 = { let c0: R<2> = splat(v300 as u32); idaa9f43c95795574(cx, fp.wrapping_add(23040), v308[0], v308[1], a1, a4[0], a4[1], c0[0], c0[1], v313[0], v313[1], v313[2], v313[3]) };
												v316 = cne_r(v314, splat(4294967295u32 as u32));
												v317 = and_r(v308, v316);
												v318 = bic_r(v308, v316);
												v319 = bsl_r(v317, splat(3u32 as u32), v298);
												v322 = add_r(a4, mul_r(splat(4u32 as u32), add_r(v314, splat(1u32 as u32))));
												v325 = ld_u32(base_on(&v317, 0u64.wrapping_add((a1 as u64))), ix_on(v317, v322), 1);
												v326 = bsl_r(v317, v325, splat(0u32 as u32));
												v327 = any(&v318);
												if v327 {
													v348 = bsl_r(v318, splat(((65024u32 | v279.wrapping_shl(16u32 as u32))) as u32), v326);
													(v330, v331) = (v319, v348);
													break 'b42;
												} else {
													(v330, v331) = (v319, v326);
													break 'b42;
												}
											} else {
												(v330, v331) = (v298, splat(0u32 as u32));
												break 'b42;
											}
										}
										'b52: {
											v333 = ceq_r(v330, splat(6u32 as u32));
											v334 = and_r(v309, v333);
											v335 = bic_r(v309, v333);
											v336 = bsl_r(v334, splat(6u32 as u32), v280);
											v337 = orr_r(v281, v334);
											v339 = ceq_r(v330, splat(0u32 as u32));
											v340 = and_r(v335, v339);
											v341 = bsl_r(v340, splat(8u32 as u32), v336);
											v342 = orr_r(v337, v340);
											v343 = bic_r(v293, v342);
											v344 = any(&v343);
											if v344 {
												v351 = ceq_r(v330, splat(4u32 as u32));
												v354 = orr_r(v351, ceq_r(v330, splat(5u32 as u32)));
												v355 = and_r(v343, v354);
												v358 = bsl_r(v355, orr_r(v282, splat(1u32.wrapping_shl(v279 as u32) as u32)), v282);
												{ let i = words2(v302); stj_u32(v343, v330, |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
												v361 = 4u32.wrapping_mul(v300.wrapping_add(1u32));
												v362 = add_r(a4, splat(v361 as u32));
												{ let i = words2(v362); stj_u32(v343, v331, |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
												v367 = 4u32.wrapping_mul(v300.wrapping_add(2u32));
												v368 = add_r(a4, splat(v367 as u32));
												v370 = add64(splat64(a1 as u64), cat_w(v368, R([vdupq_n_u32(0); 2])));
												v371 = ld64n((fp as u64).wrapping_add(15616) as u64);
												{ let i = words2(v368); stj_u32(v343, (lo::<2, 4>(v371)), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
												v375 = 4u32.wrapping_mul(v300.wrapping_add(3u32));
												v376 = add_r(a4, splat(v375 as u32));
												v378 = add64(splat64(a1 as u64), cat_w(v376, R([vdupq_n_u32(0); 2])));
												v379 = ld64n((fp as u64).wrapping_add(15616) as u64);
												{ let i = words2(v376); stj_u32(v343, (lo::<2, 4>(shr64(v379, (32u64 as u32) % 64))), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
												v386 = v358;
												break 'b52;
											} else {
												v386 = v282;
												break 'b52;
											}
										}
										if v344 {
											v388 = v279.wrapping_add(1u32);
											(v278, v279, v280, v281, v282) = (v343, v388, v341, v342, v386);
											continue 'l24;
										} else {
											(v285, v286, v287) = (v342, v386, v341);
											break 'b32;
										}
									} else {
										(v285, v286, v287) = (v281, v282, v280);
										break 'b32;
									}
								} else {
									(v285, v286, v287) = (v281, v282, v280);
									break 'b32;
								}
							}
							v288 = bic_r(v226, v285);
							v289 = any(&v288);
							if v289 {
								v391 = add_r(a4, splat(76u32 as u32));
								stg_u32_o((0u64.wrapping_add((a1 as u64))) as *mut u8, v391, 1, v288, v286);
								v398 = bsl_r(v288, add_r(splat(12u32 as u32), add_r(splat(8u32 as u32), mul_r(splat(4u32 as u32), v72))), splat(12u32 as u32));
								{ let v = splat(1u32 as u32); { let o: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(14336)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let w: R<2> = bsl_r(v288, v, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(14336)).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } }
								v400 = bsl_r(v288, splat(if false { u32::MAX } else { 0 }), splat(if true { u32::MAX } else { 0 }));
								(v271, v272, v273, v274) = (v285, v398, v287, v400);
								break 'b25;
							} else {
								(v271, v272, v273, v274) = (v285, splat(12u32 as u32), v287, splat(if true { u32::MAX } else { 0 }));
								break 'b25;
							}
						}
					} else {
						(v271, v272, v273, v274) = (v61, splat(12u32 as u32), splat(0u32 as u32), splat(if true { u32::MAX } else { 0 }));
						break 'b25;
					}
				}
				v275 = bic_r(v62, v271);
				v276 = any(&v275);
				if v276 {
					(v405, v406, v407, v408, v409, v410, v411, v412, v413) = (v275, 0u32, splat64(0u64 as u64), v272, v271, v273, splat(v36 as u32), splat(v36 as u32), v274);
					'l33: loop {
						'b45: {
							v414 = any(&v405);
							if v414 {
								v423 = clt_r(splat(v406 as u32), v69);
								v424 = and_r(v405, v423);
								v425 = any(&v424);
								if v425 {
									'b53: {
										v428 = (v406 == 0u32);
										if v428 {
											v432 = bsl_r(v424, cne_r(v94, splat(4294967295u32 as u32)), splat(if v428 { u32::MAX } else { 0 }));
											v435 = v432;
											break 'b53;
										} else {
											v435 = splat(if v428 { u32::MAX } else { 0 });
											break 'b53;
										}
									}
									'b63: {
										v436 = v435;
										v437 = and_r(v424, v436);
										v438 = bic_r(v424, v436);
										v439 = bsl_r(v437, v94, splat(4294967295u32 as u32));
										v440 = any(&v438);
										if v440 {
											'b66: {
												v442 = (v406 > 0u32);
												if v442 {
													v466 = splat(if v442 { u32::MAX } else { 0 });
													break 'b66;
												} else {
													v464 = bsl_r(v438, cne_r(v94, splat(4294967295u32 as u32)), splat(if v442 { u32::MAX } else { 0 }));
													v466 = v464;
													break 'b66;
												}
											}
											v467 = orr_r(v466, v106);
											(v469, v470, v471) = (v438, 0u32, v439);
											'l70: loop {
												'b83: {
													v472 = any(&v469);
													if v472 {
														v481 = clt_r(splat(v470 as u32), v69);
														v485 = and_r(and_r(v481, ceq_r(v471, splat(4294967295u32 as u32))), v467);
														v486 = and_r(v469, v485);
														v487 = any(&v486);
														if v487 {
															'b99: {
																v490 = (v470 as u64);
																v493 = eq64(and_r(shr64(v407, (v490 as u32) % 64), splat64(1u64 as u64)), splat64(0u64 as u64));
																v494 = v493;
																v495 = and_r(v486, v494);
																v496 = any(&v495);
																if v496 {
																	v499 = { let c0: R<4> = splat64(a0 as u64); let c1: R<4> = splat64(a1 as u64); ifab49f9e7ccd46af(cx, fp.wrapping_add(23040), v495[0], v495[1], c0[0], c0[1], c0[2], c0[3], c1[0], c1[1], c1[2], c1[3], v57[0], v57[1], v57[2], v57[3], a4[0], a4[1], v408[0], v408[1], v470, v70[0], v70[1], v106[0], v106[1], v71[0], v71[1], v71[2], v71[3]) };
																	v500 = bsl_r(v495, v499, v493);
																	v503 = v500;
																	break 'b99;
																} else {
																	v503 = v493;
																	break 'b99;
																}
															}
															v504 = v503;
															v505 = and_r(v486, v504);
															v506 = bsl_r(v505, splat(v470 as u32), v471);
															v507 = bic_r(v486, v409);
															v508 = any(&v507);
															if v508 {
																v510 = v470.wrapping_add(1u32);
																(v469, v470, v471) = (v507, v510, v506);
																continue 'l70;
															} else {
																v474 = v506;
																break 'b83;
															}
														} else {
															v474 = v471;
															break 'b83;
														}
													} else {
														v474 = v471;
														break 'b83;
													}
												}
												v475 = bic_r(v438, v409);
												v477 = ceq_r(v474, splat(4294967295u32 as u32));
												v478 = and_r(v475, v477);
												v479 = any(&v478);
												if v479 {
													(v515, v516, v517) = (v478, 0u32, v474);
													'l100: loop {
														'b113: {
															v518 = any(&v515);
															if v518 {
																v523 = clt_r(splat(v516 as u32), v69);
																v526 = and_r(v523, ceq_r(v517, splat(4294967295u32 as u32)));
																v527 = and_r(v515, v526);
																v528 = any(&v527);
																if v528 {
																	'b126: {
																		v531 = (v516 as u64);
																		v534 = eq64(and_r(shr64(v407, (v531 as u32) % 64), splat64(1u64 as u64)), splat64(0u64 as u64));
																		v535 = v534;
																		v536 = and_r(v527, v535);
																		v537 = any(&v536);
																		if v537 {
																			v540 = { let c0: R<4> = splat64(a0 as u64); let c1: R<4> = splat64(a1 as u64); let c2: R<2> = splat(v516 as u32); i24e6b43a95e59d8e(cx, fp.wrapping_add(23040), v536[0], v536[1], c0[0], c0[1], c0[2], c0[3], c1[0], c1[1], c1[2], c1[3], v57[0], v57[1], v57[2], v57[3], c2[0], c2[1], v407[0], v407[1], v407[2], v407[3], a4[0], a4[1], v408[0], v408[1]) };
																			v542 = bsl_r(v536, ceq_r(v540, R([vdupq_n_u32(0); 2])), v534);
																			v545 = v542;
																			break 'b126;
																		} else {
																			v545 = v534;
																			break 'b126;
																		}
																	}
																	v546 = v545;
																	v547 = and_r(v527, v546);
																	v548 = bsl_r(v547, splat(v516 as u32), v517);
																	v549 = bic_r(v527, v409);
																	v550 = any(&v549);
																	if v550 {
																		v552 = v516.wrapping_add(1u32);
																		(v515, v516, v517) = (v549, v552, v548);
																		continue 'l100;
																	} else {
																		v520 = v548;
																		break 'b113;
																	}
																} else {
																	v520 = v517;
																	break 'b113;
																}
															} else {
																v520 = v517;
																break 'b113;
															}
														}
														v521 = bic_r(v478, v409);
														(v555, v556, v557) = (v521, 0u32, v520);
														'l121: loop {
															'b138: {
																v558 = any(&v555);
																if v558 {
																	v562 = clt_r(splat(v556 as u32), v69);
																	v565 = and_r(v562, ceq_r(v557, splat(4294967295u32 as u32)));
																	v566 = and_r(v555, v565);
																	v567 = any(&v566);
																	if v567 {
																		v570 = (v556 as u64);
																		v574 = eq64(and_r(shr64(v407, (v570 as u32) % 64), splat64(1u64 as u64)), splat64(0u64 as u64));
																		v575 = and_r(v566, v574);
																		v576 = bsl_r(v575, splat(v556 as u32), v557);
																		v577 = bic_r(v566, v409);
																		v578 = any(&v577);
																		if v578 {
																			v581 = v556.wrapping_add(1u32);
																			(v555, v556, v557) = (v577, v581, v576);
																			continue 'l121;
																		} else {
																			v560 = v576;
																			break 'b138;
																		}
																	} else {
																		v560 = v557;
																		break 'b138;
																	}
																} else {
																	v560 = v557;
																	break 'b138;
																}
															}
															'b149: {
																if a7 {
																	v584 = { let c0: R<4> = splat64(a0 as u64); let c1: R<4> = splat64(a1 as u64); i79ef28a0df9f6991(cx, fp.wrapping_add(23040), v521[0], v521[1], c0[0], c0[1], c0[2], c0[3], c1[0], c1[1], c1[2], c1[3], v57[0], v57[1], v57[2], v57[3], v560[0], v560[1]) };
																	v585 = bsl_r(v521, v584, splat(if a7 { u32::MAX } else { 0 }));
																	v588 = v585;
																	break 'b149;
																} else {
																	v588 = splat(if a7 { u32::MAX } else { 0 });
																	break 'b149;
																}
															}
															v589 = v588;
															v590 = and_r(v521, v589);
															v591 = any(&v590);
															if v591 {
																(v595, v596, v597) = (v590, 0u32, splat(4294967295u32 as u32));
																'l158: loop {
																	'b174: {
																		v598 = any(&v595);
																		if v598 {
																			'b182: {
																				v607 = (v596 < 64u32);
																				if v607 {
																					v611 = bsl_r(v595, ceq_r(v597, splat(4294967295u32 as u32)), splat(if v607 { u32::MAX } else { 0 }));
																					v614 = v611;
																					break 'b182;
																				} else {
																					v614 = splat(if v607 { u32::MAX } else { 0 });
																					break 'b182;
																				}
																			}
																			v615 = v614;
																			v616 = and_r(v595, v615);
																			v617 = any(&v616);
																			if v617 {
																				'b205: {
																					v619 = add_r(a6, splat(v596 as u32));
																					v622 = ld_u8((0u64.wrapping_add((a5 as u64))) as *const u8, ix_on(v616, v619), 1);
																					v623 = v622;
																					v624 = clt_r(v623, v69);
																					v629 = and_r(v624, eq64(and_r(shrv64(v407, and_r(lo::<2, 4>(cat_w(v622, R([vdupq_n_u32(0); 2]))), splat(63))), splat64(1u64 as u64)), splat64(0u64 as u64)));
																					v630 = v629;
																					v631 = and_r(v616, v630);
																					v632 = any(&v631);
																					if v632 {
																						v635 = { let c0: R<4> = splat64(a0 as u64); let c1: R<4> = splat64(a1 as u64); i79ef28a0df9f6991(cx, fp.wrapping_add(23040), v631[0], v631[1], c0[0], c0[1], c0[2], c0[3], c1[0], c1[1], c1[2], c1[3], v57[0], v57[1], v57[2], v57[3], v623[0], v623[1]) };
																						v636 = bsl_r(v631, v635, v629);
																						v639 = v636;
																						break 'b205;
																					} else {
																						v639 = v629;
																						break 'b205;
																					}
																				}
																				'b218: {
																					v640 = v639;
																					v641 = and_r(v616, v640);
																					v642 = any(&v641);
																					if v642 {
																						v644 = { let c0: R<4> = splat64(a0 as u64); let c1: R<4> = splat64(a1 as u64); i24e6b43a95e59d8e(cx, fp.wrapping_add(23040), v641[0], v641[1], c0[0], c0[1], c0[2], c0[3], c1[0], c1[1], c1[2], c1[3], v57[0], v57[1], v57[2], v57[3], v623[0], v623[1], v407[0], v407[1], v407[2], v407[3], a4[0], a4[1], v408[0], v408[1]) };
																						v646 = bsl_r(v641, ceq_r(v644, R([vdupq_n_u32(0); 2])), v639);
																						v649 = v646;
																						break 'b218;
																					} else {
																						v649 = v639;
																						break 'b218;
																					}
																				}
																				v650 = v649;
																				v651 = and_r(v616, v650);
																				v652 = bsl_r(v651, v623, v597);
																				v653 = bic_r(v616, v409);
																				v654 = any(&v653);
																				if v654 {
																					v656 = v596.wrapping_add(1u32);
																					(v595, v596, v597) = (v653, v656, v652);
																					continue 'l158;
																				} else {
																					v600 = v652;
																					break 'b174;
																				}
																			} else {
																				v600 = v597;
																				break 'b174;
																			}
																		} else {
																			v600 = v597;
																			break 'b174;
																		}
																	}
																	v601 = bic_r(v590, v409);
																	v603 = cne_r(v600, splat(4294967295u32 as u32));
																	v604 = and_r(v601, v603);
																	v605 = bsl_r(v604, v600, v560);
																	v445 = v605;
																	break 'b63;
																}
															} else {
																v445 = v560;
																break 'b63;
															}
														}
													}
												} else {
													v445 = v474;
													break 'b63;
												}
											}
										} else {
											v445 = v439;
											break 'b63;
										}
									}
									'b71: {
										v449 = bsl_w(v424, orr_r(v407, shlv64(splat64(1u64 as u64), and_r(lo::<2, 4>(cat_w(v445, R([vdupq_n_u32(0); 2]))), splat(63)))), v407);
										v450 = { let c0: R<4> = splat64(a0 as u64); let c1: R<4> = splat64(a1 as u64); if96168648d74a46c(cx, fp.wrapping_add(23040), v424[0], v424[1], c0[0], c0[1], c0[2], c0[3], c1[0], c1[1], c1[2], c1[3], v57[0], v57[1], v57[2], v57[3], v445[0], v445[1]) };
										v451 = fla((fp as u64).wrapping_add(15872), 4);
										v1490 = (fp as u64).wrapping_add(15872);
										v452 = fla((fp as u64).wrapping_add(16128), 4);
										v1491 = (fp as u64).wrapping_add(16128);
										{ let c0: R<4> = splat64(a0 as u64); let c1: R<4> = splat64(a1 as u64); ie16b19ba53ce9000(cx, fp.wrapping_add(23040), v424[0], v424[1], c0[0], c0[1], c0[2], c0[3], c1[0], c1[1], c1[2], c1[3], v57[0], v57[1], v57[2], v57[3], v450[0], v450[1], v1490, v1491) };
										v454 = { let c0: R<4> = splat64(a0 as u64); let c1: R<4> = splat64(a1 as u64); ibb88a3ece673216d(cx, fp.wrapping_add(23040), v424[0], v424[1], c0[0], c0[1], c0[2], c0[3], c1[0], c1[1], c1[2], c1[3], v57[0], v57[1], v57[2], v57[3], v450[0], v450[1]) };
										v455 = { let c0: R<4> = splat64(a0 as u64); let c1: R<4> = splat64(a1 as u64); ib2df9d7d56261027(cx, fp.wrapping_add(23040), v424[0], v424[1], c0[0], c0[1], c0[2], c0[3], c1[0], c1[1], c1[2], c1[3], v57[0], v57[1], v57[2], v57[3], v450[0], v450[1]) };
										v456 = { let c0: R<4> = splat64(a0 as u64); let c1: R<4> = splat64(a1 as u64); i6c0465326fbf54b6(cx, fp.wrapping_add(23040), v424[0], v424[1], c0[0], c0[1], c0[2], c0[3], c1[0], c1[1], c1[2], c1[3], v57[0], v57[1], v57[2], v57[3], v450[0], v450[1]) };
										v458 = eq64(v454, splat64(v82 as u64));
										v459 = and_r(v424, v458);
										v460 = any(&v459);
										if v460 {
											v659 = fla((fp as u64).wrapping_add(17152), 4);
											v1493 = (fp as u64).wrapping_add(17152);
											{ let v = v408; { let o: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(17152)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let w: R<2> = bsl_r(v459, v, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(17152)).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } }
											v661 = { let c0: R<4> = splat64(a0 as u64); let c1: R<4> = splat64(a1 as u64); ib7bb9cc532d0d8ba(cx, fp.wrapping_add(23040), v459[0], v459[1], c0[0], c0[1], c0[2], c0[3], c1[0], c1[1], c1[2], c1[3], a4[0], a4[1], v408[0], v408[1], v65[0], v65[1], v65[2], v65[3], v67[0], v67[1], v67[2], v67[3], v450[0], v450[1], v1492, v1493) };
											v663 = cne_r(v661, splat(0u32 as u32));
											v664 = and_r(v459, v663);
											v665 = bsl_r(v664, v661, v410);
											v666 = orr_r(v409, v664);
											v667 = bic_r(v459, v666);
											v668 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(17152)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) };
											v669 = bsl_r(v667, v668, v408);
											(v672, v673, v674, v675) = (v667, v666, v669, v665);
											break 'b71;
										} else {
											(v672, v673, v674, v675) = (v34, v409, v408, v410);
											break 'b71;
										}
									}
									'b86: {
										v676 = bic_r(v424, v672);
										v677 = bic_r(v676, v673);
										v678 = any(&v677);
										if v678 {
											'b95: {
												if v428 {
													v692 = bsl_r(v677, cne_r(v94, splat(4294967295u32 as u32)), splat(if v428 { u32::MAX } else { 0 }));
													v695 = v692;
													break 'b95;
												} else {
													v695 = splat(if v428 { u32::MAX } else { 0 });
													break 'b95;
												}
											}
											v696 = ceq_r(v94, splat(4294967295u32 as u32));
											v697 = eq64(v454, splat64(v76 as u64));
											v699 = orr_r(v696, v697);
											v700 = bic_r(v677, v699);
											v701 = v695;
											v702 = bic_r(v700, v701);
											v704 = clt_r(v445, v94);
											v705 = bic_r(v702, v704);
											v708 = bsl_r(v700, bsl_r(v702, bsl_r(v705, splat(3u32 as u32), splat(4u32 as u32)), splat(2u32 as u32)), splat(0u32 as u32));
											(v710, v711, v712, v713, v714, v715, v716) = (v677, 0u32, v675, v673, splat(if false { u32::MAX } else { 0 }), splat(if false { u32::MAX } else { 0 }), v412);
											'l101: loop {
												'b116: {
													v717 = any(&v710);
													if v717 {
														v728 = clt_r(splat(v711 as u32), v456);
														v729 = and_r(v710, v728);
														v730 = any(&v729);
														if v730 {
															'b131: {
																v733 = fla((fp as u64).wrapping_add(18432), 8);
																v734 = { let c0: R<4> = splat64(a0 as u64); let c1: R<4> = splat64(a1 as u64); let c2: R<2> = splat(v711 as u32); i1de3a50fd91a1db3(cx, fp.wrapping_add(23040), v729[0], v729[1], c0[0], c0[1], c0[2], c0[3], c1[0], c1[1], c1[2], c1[3], v57[0], v57[1], v57[2], v57[3], v450[0], v450[1], c2[0], c2[1], v733[0], v733[1], v733[2], v733[3]) };
																v736 = ceq_r(v734, splat(0u32 as u32));
																v737 = and_r(v729, v736);
																v738 = bsl_r(v737, splat(8u32 as u32), v712);
																v739 = orr_r(v713, v737);
																v740 = bic_r(v729, v739);
																v741 = any(&v740);
																if v741 {
																	'b139: {
																		v744 = ceq_r(v734, splat(1u32 as u32));
																		v745 = v744;
																		v746 = and_r(v740, v745);
																		v747 = any(&v746);
																		if v747 {
																			v753 = ld64n((fp as u64).wrapping_add(18432) as u64);
																			v754 = idaa9f43c95795574(cx, fp.wrapping_add(23040), v746[0], v746[1], a1, a4[0], a4[1], v674[0], v674[1], v753[0], v753[1], v753[2], v753[3]);
																			v756 = bsl_r(v746, ceq_r(v754, splat(4294967295u32 as u32)), v744);
																			v759 = v756;
																			break 'b139;
																		} else {
																			v759 = v744;
																			break 'b139;
																		}
																	}
																	v760 = v759;
																	v761 = and_r(v740, v760);
																	v762 = bsl_r(v761, splat(if true { u32::MAX } else { 0 }), v714);
																	v764 = ceq_r(v734, splat(6u32 as u32));
																	v765 = and_r(v740, v764);
																	v766 = bsl_r(v765, splat(if true { u32::MAX } else { 0 }), v715);
																	(v750, v751) = (v762, v766);
																	break 'b131;
																} else {
																	(v750, v751) = (v714, v715);
																	break 'b131;
																}
															}
															if v741 {
																v768 = v711.wrapping_add(1u32);
																(v710, v711, v712, v713, v714, v715, v716) = (v740, v768, v738, v739, v750, v751, v734);
																continue 'l101;
															} else {
																(v719, v720, v721, v722, v723) = (v739, v738, v750, v751, v734);
																break 'b116;
															}
														} else {
															(v719, v720, v721, v722, v723) = (v713, v712, v714, v715, v716);
															break 'b116;
														}
													} else {
														(v719, v720, v721, v722, v723) = (v713, v712, v714, v715, v716);
														break 'b116;
													}
												}
												v724 = bic_r(v677, v719);
												v725 = any(&v724);
												if v725 {
													'b142: {
														v771 = v697;
														v772 = bic_r(v724, v771);
														v773 = any(&v772);
														if v773 {
															v776 = i89c520f2b19b165a(cx, fp.wrapping_add(23040), v772[0], v772[1], a1, v455[0], v455[1], v455[2], v455[3], v456[0], v456[1]);
															v777 = bsl_r(v772, v776, splat(4294967295u32 as u32));
															v780 = v777;
															break 'b142;
														} else {
															v780 = splat(4294967295u32 as u32);
															break 'b142;
														}
													}
													'b151: {
														v781 = and_r(v724, v771);
														v782 = any(&v781);
														if v782 {
															(v791, v792, v793) = (v781, 0u32, splat(4294967295u32 as u32));
															'l150: loop {
																'b161: {
																	v794 = any(&v791);
																	if v794 {
																		'b167: {
																			v815 = (v792 < 6u32);
																			if v815 {
																				v819 = bsl_r(v791, ceq_r(v793, splat(4294967295u32 as u32)), splat(if v815 { u32::MAX } else { 0 }));
																				v822 = v819;
																				break 'b167;
																			} else {
																				v822 = splat(if v815 { u32::MAX } else { 0 });
																				break 'b167;
																			}
																		}
																		v823 = v822;
																		v824 = and_r(v791, v823);
																		v825 = any(&v824);
																		if v825 {
																			'b193: {
																				v831 = a1.wrapping_add(((320u32.wrapping_add(4u32.wrapping_mul(7u32.wrapping_add(v792))) as u64)));
																				v832 = (((v831 as u64)) as *const u32).read_unaligned();
																				v834 = (((v832 as i64)) != (0i64 as i64));
																				if v834 {
																					v837 = (((v831 as u64)) as *const u32).read_unaligned();
																					v840 = bsl_r(v824, eq64(splat64(((v837 as i64)) as u64), v455), splat(if v834 { u32::MAX } else { 0 }));
																					v843 = v840;
																					break 'b193;
																				} else {
																					v843 = splat(if v834 { u32::MAX } else { 0 });
																					break 'b193;
																				}
																			}
																			v844 = v843;
																			v845 = and_r(v824, v844);
																			v846 = bsl_r(v845, splat(v792 as u32), v793);
																			v847 = bic_r(v824, v719);
																			v848 = any(&v847);
																			if v848 {
																				v850 = v792.wrapping_add(1u32);
																				(v791, v792, v793) = (v847, v850, v846);
																				continue 'l150;
																			} else {
																				v796 = v846;
																				break 'b161;
																			}
																		} else {
																			v796 = v793;
																			break 'b161;
																		}
																	} else {
																		v796 = v793;
																		break 'b161;
																	}
																}
																v797 = bic_r(v781, v719);
																v799 = ceq_r(v796, splat(4294967295u32 as u32));
																v800 = and_r(v797, v799);
																v801 = bsl_r(v800, splat(7u32 as u32), v720);
																v802 = orr_r(v719, v800);
																v803 = bic_r(v797, v672);
																v804 = bic_r(v803, v802);
																v806 = orr_r(v721, v722);
																v807 = and_r(v804, v806);
																v808 = bsl_r(v807, splat(5u32 as u32), v801);
																v809 = orr_r(v802, v807);
																v810 = bic_r(v804, v672);
																v811 = bic_r(v810, v809);
																v812 = bsl_r(v811, splat(5u32 as u32), v411);
																v813 = bsl_r(v811, v796, v723);
																(v786, v787, v788, v789) = (v808, v809, v812, v813);
																break 'b151;
															}
														} else {
															(v786, v787, v788, v789) = (v720, v719, v411, v723);
															break 'b151;
														}
													}
													'b164: {
														if v773 {
															v854 = eq64(v454, splat64(v79 as u64));
															v855 = and_r(v772, v854);
															v856 = bic_r(v772, v854);
															v859 = and_r(ceq_r(v695, R([vdupq_n_u32(0); 2])), v721);
															v860 = and_r(v855, v859);
															v861 = bsl_r(v860, splat(4u32 as u32), v786);
															v862 = orr_r(v787, v860);
															v863 = bic_r(v855, v672);
															v864 = bic_r(v863, v862);
															v865 = bic_r(v864, v701);
															v867 = bsl_r(v864, bsl_r(v865, splat(4u32 as u32), splat(1u32 as u32)), v788);
															v869 = ceq_r(v780, splat(4294967295u32 as u32));
															v870 = bic_r(v864, v869);
															v872 = bsl_r(v864, bsl_r(v870, v780, splat(255u32 as u32)), v789);
															v873 = bsl_r(v864, splat(1u32 as u32), splat(0u32 as u32));
															v874 = any(&v856);
															if v874 {
																'b179: {
																	v886 = and_r(v722, v98);
																	v889 = orr_r(v721, and_r(v886, ceq_r(v106, R([vdupq_n_u32(0); 2]))));
																	v890 = v889;
																	v891 = bic_r(v856, v890);
																	v892 = any(&v891);
																	if v892 {
																		'b187: {
																			v895 = v98;
																			v896 = and_r(v891, v895);
																			v897 = any(&v896);
																			if v897 {
																				'b194: {
																					v914 = eq64(v455, v71);
																					v915 = v914;
																					v916 = bic_r(v896, v915);
																					v917 = any(&v916);
																					if v917 {
																						v923 = i3bf89b8491bc3054(cx, fp.wrapping_add(23040), v916[0], v916[1], a0, v455[0], v455[1], v455[2], v455[3]);
																						v924 = bsl_r(v916, v923, v914);
																						v927 = v924;
																						break 'b194;
																					} else {
																						v927 = v914;
																						break 'b194;
																					}
																				}
																				v928 = bsl_r(v896, v927, v98);
																				v920 = v928;
																				break 'b187;
																			} else {
																				v920 = v98;
																				break 'b187;
																			}
																		}
																		v921 = bsl_r(v891, v920, v889);
																		v900 = v921;
																		break 'b179;
																	} else {
																		v900 = v889;
																		break 'b179;
																	}
																}
																v903 = orr_r(v695, and_r(v900, v413));
																v904 = bic_r(v856, v903);
																v905 = v900;
																v906 = bic_r(v904, v905);
																v909 = bsl_r(v856, bsl_r(v904, bsl_r(v906, splat(3u32 as u32), splat(2u32 as u32)), splat(1u32 as u32)), v867);
																v910 = bic_r(v856, v869);
																v912 = bsl_r(v856, bsl_r(v910, v780, splat(255u32 as u32)), v872);
																(v877, v878, v879, v880, v881) = (v862, v909, v912, v873, v861);
																break 'b164;
															} else {
																(v877, v878, v879, v880, v881) = (v862, v867, v872, v873, v861);
																break 'b164;
															}
														} else {
															(v877, v878, v879, v880, v881) = (v787, v788, v789, splat(0u32 as u32), v786);
															break 'b164;
														}
													}
													v882 = bic_r(v724, v672);
													v883 = bic_r(v882, v877);
													v884 = any(&v883);
													if v884 {
														'b190: {
															v930 = ceq_r(v878, splat(1u32 as u32));
															v933 = orr_r(v930, ceq_r(v878, splat(2u32 as u32)));
															v934 = and_r(v883, v933);
															v935 = any(&v934);
															if v935 {
																'b195: {
																	v939 = ceq_r(v780, splat(4294967295u32 as u32));
																	v940 = bic_r(v934, v939);
																	v941 = any(&v940);
																	if v941 {
																		v953 = ceq_r(v780, splat(2u32 as u32));
																		v954 = bic_r(v940, v953);
																		v956 = ceq_r(v780, splat(3u32 as u32));
																		v957 = bic_r(v954, v956);
																		v959 = ceq_r(v780, splat(6u32 as u32));
																		v960 = bic_r(v957, v959);
																		v964 = bsl_r(v940, bsl_r(v954, bsl_r(v957, bsl_r(v960, splat(1u32 as u32), splat(4294967295u32 as u32)), splat(2u32 as u32)), splat(3u32 as u32)), splat(4294967295u32 as u32));
																		v967 = v964;
																		break 'b195;
																	} else {
																		v967 = splat(4294967295u32 as u32);
																		break 'b195;
																	}
																}
																'b208: {
																	v969 = cne_r(v967, splat(4294967295u32 as u32));
																	v970 = and_r(v934, v969);
																	v971 = any(&v970);
																	if v971 {
																		v973 = fla((fp as u64).wrapping_add(20224), 8);
																		v974 = { let c0: R<4> = splat64(a0 as u64); let c1: R<4> = splat64(a1 as u64); i1de3a50fd91a1db3(cx, fp.wrapping_add(23040), v970[0], v970[1], c0[0], c0[1], c0[2], c0[3], c1[0], c1[1], c1[2], c1[3], v57[0], v57[1], v57[2], v57[3], v450[0], v450[1], v967[0], v967[1], v973[0], v973[1], v973[2], v973[3]) };
																		v976 = ceq_r(v974, splat(1u32 as u32));
																		v977 = and_r(v970, v976);
																		v978 = any(&v977);
																		if v978 {
																			v988 = ld64n((fp as u64).wrapping_add(20224) as u64);
																			v989 = idaa9f43c95795574(cx, fp.wrapping_add(23040), v977[0], v977[1], a1, a4[0], a4[1], v674[0], v674[1], v988[0], v988[1], v988[2], v988[3]);
																			v991 = cne_r(v989, splat(4294967295u32 as u32));
																			v992 = and_r(v977, v991);
																			v993 = any(&v992);
																			if v993 {
																				'b227: {
																					v998 = add_r(a4, mul_r(splat(4u32 as u32), add_r(v989, splat(1u32 as u32))));
																					v1001 = ld_u32((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v992, v998), 1);
																					v1003 = and_r(({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(v1001.0[r], vdupq_n_s32(-(((8u32 as u32) % 32) as i32))); r += 1; } R(_o) }), splat(255u32 as u32));
																					v1004 = clt_r(v1003, splat(6u32 as u32));
																					v1005 = v1004;
																					v1006 = and_r(v992, v1005);
																					v1007 = any(&v1006);
																					if v1007 {
																						v1011 = and_r(({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(v1001.0[r], vdupq_n_s32(-(((16u32 as u32) % 32) as i32))); r += 1; } R(_o) }), splat(255u32 as u32));
																						v1013 = ceq_r(v1003, splat(2u32 as u32));
																						v1014 = bic_r(v1006, v1013);
																						v1016 = ceq_r(v1003, splat(3u32 as u32));
																						v1017 = bic_r(v1014, v1016);
																						v1019 = ceq_r(v1003, splat(6u32 as u32));
																						v1020 = bic_r(v1017, v1019);
																						v1025 = bsl_r(v1006, ceq_r(v1011, bsl_r(v1014, bsl_r(v1017, bsl_r(v1020, splat(1u32 as u32), splat(4294967295u32 as u32)), splat(2u32 as u32)), splat(3u32 as u32))), v1004);
																						v1028 = v1025;
																						break 'b227;
																					} else {
																						v1028 = v1004;
																						break 'b227;
																					}
																				}
																				v1029 = v1028;
																				v1030 = and_r(v992, v1029);
																				v1031 = bsl_r(v1030, v1001, splat(4294967295u32 as u32));
																				v981 = v1031;
																				break 'b208;
																			} else {
																				v981 = splat(4294967295u32 as u32);
																				break 'b208;
																			}
																		} else {
																			v981 = splat(4294967295u32 as u32);
																			break 'b208;
																		}
																	} else {
																		v981 = splat(4294967295u32 as u32);
																		break 'b208;
																	}
																}
																'b221: {
																	v983 = cne_r(v981, splat(4294967295u32 as u32));
																	v984 = and_r(v934, v983);
																	v985 = bic_r(v934, v983);
																	v986 = any(&v984);
																	if v986 {
																		v1034 = bsl_r(v984, and_r(v981, splat(255u32 as u32)), splat(255u32 as u32));
																		v1037 = v1034;
																		break 'b221;
																	} else {
																		v1037 = splat(255u32 as u32);
																		break 'b221;
																	}
																}
																v1042 = orr_r(ceq_r(and_r(v70, ceq_r(v780, splat(6u32 as u32))), R([vdupq_n_u32(0); 2])), v695);
																v1043 = and_r(v985, v1042);
																v1044 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(14336)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) };
																v1045 = bsl_r(v1043, v1044, splat(4294967295u32 as u32));
																v1046 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(14336)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) };
																v1047 = bsl_r(v1043, v1046, v1037);
																v1048 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(14336)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) };
																{ let v = add_r(v1048, splat(1u32 as u32)); { let o: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(14336)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let w: R<2> = bsl_r(v1043, v, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(14336)).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } }
																(v944, v945) = (v1045, v1047);
																break 'b190;
															} else {
																(v944, v945) = (splat(4294967295u32 as u32), splat(255u32 as u32));
																break 'b190;
															}
														}
														'b204: {
															v946 = { let c0: R<4> = splat64(a0 as u64); let c1: R<4> = splat64(a1 as u64); i4be522ee21fb967e(cx, fp.wrapping_add(23040), v883[0], v883[1], c0[0], c0[1], c0[2], c0[3], c1[0], c1[1], c1[2], c1[3], v57[0], v57[1], v57[2], v57[3], v450[0], v450[1]) };
															v948 = ceq_r(v946, splat(4294967295u32 as u32));
															v949 = bic_r(v883, v948);
															v950 = any(&v949);
															if v950 {
																v1052 = add_r(v946, splat(12u32 as u32));
																v1055 = ld_u32((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v949, v1052), 1);
																v1056 = bsl_r(v949, v1055, splat(0u32 as u32));
																v1059 = v1056;
																break 'b204;
															} else {
																v1059 = splat(0u32 as u32);
																break 'b204;
															}
														}
														v1060 = { let c0: R<4> = splat64(a0 as u64); let c1: R<4> = splat64(a1 as u64); i43804a4494385c3b(cx, fp.wrapping_add(23040), v883[0], v883[1], c0[0], c0[1], c0[2], c0[3], c1[0], c1[1], c1[2], c1[3], v57[0], v57[1], v57[2], v57[3], v450[0], v450[1]) };
														v1062 = add_r(a4, mul_r(splat(4u32 as u32), v674));
														{ let i = words2(v1062); stj_u32(v883, v878, |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
														v1068 = add_r(a4, mul_r(splat(4u32 as u32), add_r(v674, splat(1u32 as u32))));
														v1070 = add64(splat64(a1 as u64), cat_w(v1068, R([vdupq_n_u32(0); 2])));
														{ let i = words2(v1068); stj_u32(v883, (lo::<2, 4>(v455)), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
														v1075 = add_r(a4, mul_r(splat(4u32 as u32), add_r(v674, splat(2u32 as u32))));
														{ let i = words2(v1075); stj_u32(v883, v456, |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
														v1081 = add_r(a4, mul_r(splat(4u32 as u32), add_r(v674, splat(4u32 as u32))));
														v1083 = add64(splat64(a1 as u64), cat_w(v1081, R([vdupq_n_u32(0); 2])));
														v1084 = { let lo: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(15872)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let hi: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(15872)).wrapping_add(128) as *const u32).add(4 * r)); r += 1; } R(_o) }; { let mut _o = [Z; 4]; let mut r = 0usize; while r < 4 { _o[r] = if r < 2 { lo.0[r] } else { hi.0[r - 2] }; r += 1; } R(_o) } };
														{ let i = words2(v1081); stj_u32(v883, (lo::<2, 4>(v1084)), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
														v1089 = add_r(a4, mul_r(splat(4u32 as u32), add_r(v674, splat(5u32 as u32))));
														v1091 = add64(splat64(a1 as u64), cat_w(v1089, R([vdupq_n_u32(0); 2])));
														v1092 = { let lo: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(16128)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let hi: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(16128)).wrapping_add(128) as *const u32).add(4 * r)); r += 1; } R(_o) }; { let mut _o = [Z; 4]; let mut r = 0usize; while r < 4 { _o[r] = if r < 2 { lo.0[r] } else { hi.0[r - 2] }; r += 1; } R(_o) } };
														{ let i = words2(v1089); stj_u32(v883, (lo::<2, 4>(v1092)), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
														v1097 = add_r(a4, mul_r(splat(4u32 as u32), add_r(v674, splat(6u32 as u32))));
														{ let i = words2(v1097); stj_u32(v883, v944, |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
														(v1102, v1103, v1104) = (v883, 0u32, splat(0u32 as u32));
														'l209: loop {
															'b224: {
																v1105 = any(&v1102);
																if v1105 {
																	v1145 = clt_r(splat(v1103 as u32), v456);
																	v1146 = and_r(v1102, v1145);
																	v1147 = any(&v1146);
																	if v1147 {
																		'b232: {
																			v1150 = fla((fp as u64).wrapping_add(20992), 8);
																			v1151 = { let c0: R<4> = splat64(a0 as u64); let c1: R<4> = splat64(a1 as u64); let c2: R<2> = splat(v1103 as u32); i1de3a50fd91a1db3(cx, fp.wrapping_add(23040), v1146[0], v1146[1], c0[0], c0[1], c0[2], c0[3], c1[0], c1[1], c1[2], c1[3], v57[0], v57[1], v57[2], v57[3], v450[0], v450[1], c2[0], c2[1], v1150[0], v1150[1], v1150[2], v1150[3]) };
																			v1152 = add_r(v674, splat(8u32 as u32));
																			v1154 = add_r(v1152, splat(4u32.wrapping_mul(v1103) as u32));
																			v1156 = add_r(a4, mul_r(splat(4u32 as u32), v1154));
																			v1158 = add64(splat64(a1 as u64), cat_w(v1156, R([vdupq_n_u32(0); 2])));
																			{ let i = words2(v1156); stj_u32(v1146, splat(0u32 as u32), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																			v1161 = ceq_r(v1151, splat(1u32 as u32));
																			v1162 = and_r(v1146, v1161);
																			v1163 = any(&v1162);
																			if v1163 {
																				v1166 = ld64n((fp as u64).wrapping_add(20992) as u64);
																				v1167 = idaa9f43c95795574(cx, fp.wrapping_add(23040), v1162[0], v1162[1], a1, a4[0], a4[1], v1154[0], v1154[1], v1166[0], v1166[1], v1166[2], v1166[3]);
																				v1168 = cne_r(v1167, splat(4294967295u32 as u32));
																				v1171 = and_r(v1168, cge_r(v1167, v674));
																				v1172 = and_r(v1162, v1171);
																				v1173 = bic_r(v1162, v1171);
																				v1174 = bsl_r(v1172, splat(3u32 as u32), v1151);
																				v1177 = add_r(a4, mul_r(splat(4u32 as u32), add_r(v1167, splat(1u32 as u32))));
																				v1179 = add64(splat64(a1 as u64), cat_w(v1177, R([vdupq_n_u32(0); 2])));
																				v1180 = ld_u32(base_on(&v1172, 0u64.wrapping_add((a1 as u64))), ix_on(v1172, v1177), 1);
																				v1181 = bsl_r(v1172, v1180, splat(0u32 as u32));
																				v1182 = any(&v1173);
																				if v1182 {
																					v1225 = v1168;
																					v1226 = and_r(v1173, v1225);
																					v1227 = bic_r(v1173, v1225);
																					v1228 = bsl_r(v1226, splat(2u32 as u32), v1174);
																					v1229 = ld_u32(base_on(&v1226, 0u64.wrapping_add((a1 as u64))), ix_on(v1226, v1177), 1);
																					v1230 = bsl_r(v1226, v1229, v1181);
																					v1231 = any(&v1227);
																					if v1231 {
																						'b239: {
																							v1235 = and_r(v70, cne_r(v780, splat(4294967295u32 as u32)));
																							v1238 = and_r(v1235, splat(if ((v1103 == 0u32)) { u32::MAX } else { 0 }));
																							v1239 = and_r(v1227, v1238);
																							v1240 = bic_r(v1227, v1238);
																							v1241 = any(&v1239);
																							if v1241 {
																								v1244 = bsl_r(v1239, splat(65535u32 as u32), v1230);
																								v1247 = v1244;
																								break 'b239;
																							} else {
																								v1247 = v1230;
																								break 'b239;
																							}
																						}
																						v1248 = any(&v1240);
																						if v1248 {
																							v1251 = ceq_r(v780, splat(4294967295u32 as u32));
																							v1252 = bic_r(v1240, v1251);
																							v1255 = orr_r(v945, ({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(bsl_r(v1252, v780, splat(254u32 as u32)).0[r], vdupq_n_s32((((8u32 as u32) % 32) as i32))); r += 1; } R(_o) }));
																							v1258 = bsl_r(v1240, orr_r(v1255, splat(v1103.wrapping_shl(16u32 as u32) as u32)), v1247);
																							(v1185, v1186) = (v1228, v1258);
																							break 'b232;
																						} else {
																							(v1185, v1186) = (v1228, v1247);
																							break 'b232;
																						}
																					} else {
																						(v1185, v1186) = (v1228, v1230);
																						break 'b232;
																					}
																				} else {
																					(v1185, v1186) = (v1174, v1181);
																					break 'b232;
																				}
																			} else {
																				(v1185, v1186) = (v1151, splat(0u32 as u32));
																				break 'b232;
																			}
																		}
																		v1187 = ceq_r(v1185, splat(2u32 as u32));
																		v1189 = orr_r(v1187, ceq_r(v1185, splat(4u32 as u32)));
																		v1192 = orr_r(v1189, ceq_r(v1185, splat(5u32 as u32)));
																		v1193 = and_r(v1146, v1192);
																		v1196 = bsl_r(v1193, orr_r(v1104, splat(1u32.wrapping_shl(v1103 as u32) as u32)), v1104);
																		{ let i = words2(v1156); stj_u32(v1146, v1185, |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																		v1200 = add_r(a4, mul_r(splat(4u32 as u32), add_r(v1154, splat(1u32 as u32))));
																		{ let i = words2(v1200); stj_u32(v1146, v1186, |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																		v1206 = add_r(a4, mul_r(splat(4u32 as u32), add_r(v1154, splat(2u32 as u32))));
																		v1208 = add64(splat64(a1 as u64), cat_w(v1206, R([vdupq_n_u32(0); 2])));
																		v1209 = ld64n((fp as u64).wrapping_add(20992) as u64);
																		{ let i = words2(v1206); stj_u32(v1146, (lo::<2, 4>(v1209)), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																		v1214 = add_r(a4, mul_r(splat(4u32 as u32), add_r(v1154, splat(3u32 as u32))));
																		v1216 = add64(splat64(a1 as u64), cat_w(v1214, R([vdupq_n_u32(0); 2])));
																		v1217 = ld64n((fp as u64).wrapping_add(20992) as u64);
																		{ let i = words2(v1214); stj_u32(v1146, (lo::<2, 4>(shr64(v1217, (32u64 as u32) % 64))), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																		v1222 = bic_r(v1146, v877);
																		v1223 = any(&v1222);
																		if v1223 {
																			v1261 = v1103.wrapping_add(1u32);
																			(v1102, v1103, v1104) = (v1222, v1261, v1196);
																			continue 'l209;
																		} else {
																			v1107 = v1196;
																			break 'b224;
																		}
																	} else {
																		v1107 = v1104;
																		break 'b224;
																	}
																} else {
																	v1107 = v1104;
																	break 'b224;
																}
															}
															v1109 = sub_r(({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(splat(1u32 as u32).0[r], vreinterpretq_s32_u32(vandq_u32(v1059.0[r], vdupq_n_u32(31)))); r += 1; } R(_o) }), splat(1u32 as u32));
															v1112 = add_r(a4, mul_r(splat(4u32 as u32), add_r(v674, splat(3u32 as u32))));
															v1114 = add64(splat64(a1 as u64), cat_w(v1112, R([vdupq_n_u32(0); 2])));
															v1116 = orr_r(v879, ({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(v708.0[r], vdupq_n_s32((((8u32 as u32) % 32) as i32))); r += 1; } R(_o) }));
															v1118 = orr_r(v1116, ({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(v880.0[r], vdupq_n_s32((((16u32 as u32) % 32) as i32))); r += 1; } R(_o) }));
															v1120 = ceq_r(and_r(v1107, v1109), v1109);
															v1124 = and_r(v1060, orr_r(v1120, ceq_r(v708, splat(2u32 as u32))));
															v1125 = bic_r(v883, v1124);
															{ let i = words2(v1112); stj_u32(v883, orr_r(v1118, bsl_r(v1125, splat(0u32 as u32), splat(536870912u32 as u32))), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
															v1131 = add_r(a4, mul_r(splat(4u32 as u32), add_r(v674, splat(7u32 as u32))));
															{ let i = words2(v1131); stj_u32(v883, v1107, |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
															v1138 = bsl_r(v883, add_r(v674, add_r(splat(8u32 as u32), mul_r(splat(4u32 as u32), v456))), v674);
															v1140 = ne64(v454, splat64(v76 as u64));
															v1141 = and_r(v883, v1140);
															v1142 = bsl_r(v1141, splat(if false { u32::MAX } else { 0 }), v413);
															(v682, v683, v684, v685, v686, v687) = (v877, v1138, v881, v878, v879, v1142);
															break 'b86;
														}
													} else {
														(v682, v683, v684, v685, v686, v687) = (v877, v674, v881, v878, v879, v413);
														break 'b86;
													}
												} else {
													(v682, v683, v684, v685, v686, v687) = (v719, v674, v720, v411, v723, v413);
													break 'b86;
												}
											}
										} else {
											(v682, v683, v684, v685, v686, v687) = (v673, v674, v675, v411, v412, v413);
											break 'b86;
										}
									}
									v688 = bic_r(v424, v682);
									v689 = any(&v688);
									if v689 {
										v1264 = v406.wrapping_add(1u32);
										(v405, v406, v407, v408, v409, v410, v411, v412, v413) = (v688, v1264, v449, v683, v682, v684, v685, v686, v687);
										continue 'l33;
									} else {
										(v416, v417, v418) = (v682, v683, v684);
										break 'b45;
									}
								} else {
									(v416, v417, v418) = (v409, v408, v410);
									break 'b45;
								}
							} else {
								(v416, v417, v418) = (v409, v408, v410);
								break 'b45;
							}
						}
						v419 = bic_r(v275, v416);
						v420 = any(&v419);
						if v420 {
							'b60: {
								v1267 = and_r(v419, v175);
								v1268 = any(&v1267);
								if v1268 {
									v1272 = add_r(a4, mul_r(splat(4u32 as u32), v417));
									stg_u32_o((0u64.wrapping_add((a1 as u64))) as *mut u8, v1272, 1, v1267, splat(8u32 as u32));
									v1278 = add_r(a4, mul_r(splat(4u32 as u32), add_r(v417, splat(1u32 as u32))));
									stg_u32_o((0u64.wrapping_add((a1 as u64))) as *mut u8, v1278, 1, v1267, v120);
									v1284 = add_r(a4, mul_r(splat(4u32 as u32), add_r(v417, splat(2u32 as u32))));
									stg_u32_o((0u64.wrapping_add((a1 as u64))) as *mut u8, v1284, 1, v1267, splat(0u32 as u32));
									v1290 = add_r(a4, mul_r(splat(4u32 as u32), add_r(v417, splat(3u32 as u32))));
									stg_u32_o((0u64.wrapping_add((a1 as u64))) as *mut u8, v1290, 1, v1267, splat(255u32 as u32));
									v1296 = add_r(a4, mul_r(splat(4u32 as u32), add_r(v417, splat(4u32 as u32))));
									stg_u32_o((0u64.wrapping_add((a1 as u64))) as *mut u8, v1296, 1, v1267, splat(4294967295u32 as u32));
									v1302 = add_r(a4, mul_r(splat(4u32 as u32), add_r(v417, splat(5u32 as u32))));
									stg_u32_o((0u64.wrapping_add((a1 as u64))) as *mut u8, v1302, 1, v1267, splat(4294967295u32 as u32));
									v1308 = add_r(a4, mul_r(splat(4u32 as u32), add_r(v417, splat(6u32 as u32))));
									stg_u32_o((0u64.wrapping_add((a1 as u64))) as *mut u8, v1308, 1, v1267, splat(4294967295u32 as u32));
									v1314 = add_r(a4, mul_r(splat(4u32 as u32), add_r(v417, splat(7u32 as u32))));
									stg_u32_o((0u64.wrapping_add((a1 as u64))) as *mut u8, v1314, 1, v1267, splat(0u32 as u32));
									v1318 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(14336)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) };
									{ let i = words2(v204); stj_u32(v1267, v1318, |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
									v1320 = bsl_r(v1267, splat(0u32 as u32), v418);
									v1321 = orr_r(v416, v1267);
									(v1324, v1325) = (v1321, v1320);
									break 'b60;
								} else {
									(v1324, v1325) = (v416, v418);
									break 'b60;
								}
							}
							v1326 = bic_r(v419, v1324);
							v1327 = any(&v1326);
							if v1327 {
								v1330 = add_r(a4, mul_r(splat(4u32 as u32), v417));
								stg_u32_o((0u64.wrapping_add((a1 as u64))) as *mut u8, v1330, 1, v1326, splat(6u32 as u32));
								v1336 = add_r(a4, mul_r(splat(4u32 as u32), add_r(v417, splat(1u32 as u32))));
								stg_u32_o((0u64.wrapping_add((a1 as u64))) as *mut u8, v1336, 1, v1326, v120);
								v1342 = add_r(a4, mul_r(splat(4u32 as u32), add_r(v417, splat(2u32 as u32))));
								stg_u32_o((0u64.wrapping_add((a1 as u64))) as *mut u8, v1342, 1, v1326, v72);
								v1348 = add_r(a4, mul_r(splat(4u32 as u32), add_r(v417, splat(3u32 as u32))));
								v1350 = add64(splat64(a1 as u64), cat_w(v1348, R([vdupq_n_u32(0); 2])));
								stg_u32_o((0u64.wrapping_add((a1 as u64))) as *mut u8, v1348, 1, v1326, orr_r(splat(255u32 as u32), v73));
								v1355 = add_r(a4, mul_r(splat(4u32 as u32), add_r(v417, splat(4u32 as u32))));
								stg_u32_o((0u64.wrapping_add((a1 as u64))) as *mut u8, v1355, 1, v1326, splat(4294967295u32 as u32));
								v1361 = add_r(a4, mul_r(splat(4u32 as u32), add_r(v417, splat(5u32 as u32))));
								stg_u32_o((0u64.wrapping_add((a1 as u64))) as *mut u8, v1361, 1, v1326, splat(4294967295u32 as u32));
								v1367 = add_r(a4, mul_r(splat(4u32 as u32), add_r(v417, splat(6u32 as u32))));
								stg_u32_o((0u64.wrapping_add((a1 as u64))) as *mut u8, v1367, 1, v1326, splat(4294967295u32 as u32));
								(v1373, v1374, v1375, v1376, v1377) = (v1326, 0u32, v1325, v1324, splat(0u32 as u32));
								'l69: loop {
									'b80: {
										v1378 = any(&v1373);
										if v1378 {
											v1387 = clt_r(splat(v1374 as u32), v72);
											v1388 = and_r(v1373, v1387);
											v1389 = any(&v1388);
											if v1389 {
												'b98: {
													v1392 = fla((fp as u64).wrapping_add(15616), 8);
													v1393 = { let c0: R<4> = splat64(a0 as u64); let c1: R<4> = splat64(a1 as u64); id0f6fa23a65f7f89(cx, fp.wrapping_add(23040), v1388[0], v1388[1], c0[0], c0[1], c0[2], c0[3], c1[0], c1[1], c1[2], c1[3], v57[0], v57[1], v57[2], v57[3], v1374, v1392[0], v1392[1], v1392[2], v1392[3]) };
													v1394 = add_r(v417, splat(8u32 as u32));
													v1396 = add_r(v1394, splat(4u32.wrapping_mul(v1374) as u32));
													v1398 = ceq_r(v1393, splat(1u32 as u32));
													v1399 = and_r(v1388, v1398);
													v1400 = bic_r(v1388, v1398);
													v1401 = any(&v1399);
													if v1401 {
														v1404 = ld64n((fp as u64).wrapping_add(15616) as u64);
														v1405 = idaa9f43c95795574(cx, fp.wrapping_add(23040), v1399[0], v1399[1], a1, a4[0], a4[1], v417[0], v417[1], v1404[0], v1404[1], v1404[2], v1404[3]);
														v1407 = ceq_r(v1405, splat(4294967295u32 as u32));
														v1408 = and_r(v1399, v1407);
														v1409 = bsl_r(v1408, splat(6u32 as u32), v1375);
														v1410 = orr_r(v1376, v1408);
														v1411 = bic_r(v1399, v1410);
														v1412 = bsl_r(v1411, splat(2u32 as u32), v1393);
														v1415 = add_r(a4, mul_r(splat(4u32 as u32), add_r(v1405, splat(1u32 as u32))));
														v1418 = ld_u32(base_on(&v1411, 0u64.wrapping_add((a1 as u64))), ix_on(v1411, v1415), 1);
														v1419 = bsl_r(v1411, v1418, splat(0u32 as u32));
														(v1422, v1423, v1424, v1425) = (v1412, v1409, v1410, v1419);
														break 'b98;
													} else {
														(v1422, v1423, v1424, v1425) = (v1393, v1375, v1376, splat(0u32 as u32));
														break 'b98;
													}
												}
												'b110: {
													v1427 = ceq_r(v1422, splat(6u32 as u32));
													v1428 = and_r(v1400, v1427);
													v1429 = bic_r(v1400, v1427);
													v1430 = bsl_r(v1428, splat(6u32 as u32), v1423);
													v1431 = orr_r(v1424, v1428);
													v1433 = ceq_r(v1422, splat(0u32 as u32));
													v1434 = and_r(v1429, v1433);
													v1435 = bsl_r(v1434, splat(8u32 as u32), v1430);
													v1436 = orr_r(v1431, v1434);
													v1437 = bic_r(v1388, v1436);
													v1438 = any(&v1437);
													if v1438 {
														v1442 = bsl_r(v1437, orr_r(v1377, splat(1u32.wrapping_shl(v1374 as u32) as u32)), v1377);
														v1444 = add_r(a4, mul_r(splat(4u32 as u32), v1396));
														{ let i = words2(v1444); stj_u32(v1437, v1422, |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
														v1450 = add_r(a4, mul_r(splat(4u32 as u32), add_r(v1396, splat(1u32 as u32))));
														{ let i = words2(v1450); stj_u32(v1437, v1425, |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
														v1456 = add_r(a4, mul_r(splat(4u32 as u32), add_r(v1396, splat(2u32 as u32))));
														v1458 = add64(splat64(a1 as u64), cat_w(v1456, R([vdupq_n_u32(0); 2])));
														v1459 = ld64n((fp as u64).wrapping_add(15616) as u64);
														{ let i = words2(v1456); stj_u32(v1437, (lo::<2, 4>(v1459)), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
														v1464 = add_r(a4, mul_r(splat(4u32 as u32), add_r(v1396, splat(3u32 as u32))));
														v1466 = add64(splat64(a1 as u64), cat_w(v1464, R([vdupq_n_u32(0); 2])));
														v1467 = ld64n((fp as u64).wrapping_add(15616) as u64);
														{ let i = words2(v1464); stj_u32(v1437, (lo::<2, 4>(shr64(v1467, (32u64 as u32) % 64))), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
														v1474 = v1442;
														break 'b110;
													} else {
														v1474 = v1377;
														break 'b110;
													}
												}
												if v1438 {
													v1476 = v1374.wrapping_add(1u32);
													(v1373, v1374, v1375, v1376, v1377) = (v1437, v1476, v1435, v1436, v1474);
													continue 'l69;
												} else {
													(v1380, v1381, v1382) = (v1436, v1474, v1435);
													break 'b80;
												}
											} else {
												(v1380, v1381, v1382) = (v1376, v1377, v1375);
												break 'b80;
											}
										} else {
											(v1380, v1381, v1382) = (v1376, v1377, v1375);
											break 'b80;
										}
									}
									v1383 = bic_r(v1326, v1380);
									v1384 = any(&v1383);
									if v1384 {
										v1481 = add_r(a4, mul_r(splat(4u32 as u32), add_r(v417, splat(7u32 as u32))));
										stg_u32_o((0u64.wrapping_add((a1 as u64))) as *mut u8, v1481, 1, v1383, v1381);
										v1485 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(14336)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) };
										{ let i = words2(v204); stj_u32(v1383, v1485, |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
										v1487 = bsl_r(v1383, splat(0u32 as u32), v1382);
										v85 = v1487;
										break 'b4;
									} else {
										v85 = v1382;
										break 'b4;
									}
								}
							} else {
								v85 = v1325;
								break 'b4;
							}
						} else {
							v85 = v418;
							break 'b4;
						}
					}
				} else {
					v85 = v273;
					break 'b4;
				}
			}
		} else {
			v85 = splat(0u32 as u32);
			break 'b4;
		}
	}
	return v85;
}

/// `probe_of_key`, called.
pub(super) unsafe extern "C" fn if54527bf5c0cf973(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0_0: uint32x4_t, a0_1: uint32x4_t, a0_2: uint32x4_t, a0_3: uint32x4_t, a1_0: uint32x4_t, a1_1: uint32x4_t, a2_0: uint32x4_t, a2_1: uint32x4_t, a2_2: uint32x4_t, a2_3: uint32x4_t, a3_0: uint32x4_t, a3_1: uint32x4_t, a4_0: uint32x4_t, a4_1: uint32x4_t) {
	let k = R([k_0, k_1]);
	let a0 = R([a0_0, a0_1, a0_2, a0_3]);
	let a1 = R([a1_0, a1_1]);
	let a2 = R([a2_0, a2_1, a2_2, a2_3]);
	let a3 = R([a3_0, a3_1]);
	let a4 = R([a4_0, a4_1]);
	let mut v1: R<2>;
	let mut v11: R<2>;
	let mut v12: u32;
	let mut v13: R<4>;
	let mut v14: bool;
	let mut v26: R<2>;
	let mut v27: R<2>;
	let mut v28: bool;
	let mut v16: R<4>;
	let mut v31: u64;
	let mut v36: R<4>;
	let mut v17: R<4>;
	let mut v18: R<4>;
	let mut v19: u64;
	let mut v21: R<2>;
	let mut v22: R<2>;
	let mut v23: bool;
	let mut v39: u32;
	let mut v43: R<4>;
	let mut v47: R<4>;
	let mut v51: R<4>;
	let mut v53: R<4>;
	let mut v55: R<4>;
	let mut v57: R<4>;
	let mut v59: R<4>;
	let mut v61: R<4>;
	let mut v63: R<4>;
	let mut v65: R<4>;
	v1 = k;
	(v11, v12, v13) = (v1, 0u32, splat64(0u64 as u64));
	'l1: loop {
		'b6: {
			v14 = any(&v11);
			if v14 {
				v26 = clt_r(splat(v12 as u32), a4);
				v27 = and_r(v11, v26);
				v28 = any(&v27);
				if v28 {
					v31 = (v12 as u64);
					v36 = bsl_w(v27, orr_r(v13, splat64(v31.wrapping_shl(((4u32.wrapping_mul(v12) as u64)) as u32) as u64)), v13);
					if v28 {
						v39 = v12.wrapping_add(1u32);
						(v11, v12, v13) = (v27, v39, v36);
						continue 'l1;
					} else {
						v16 = v36;
						break 'b6;
					}
				} else {
					v16 = v13;
					break 'b6;
				}
			} else {
				v16 = v13;
				break 'b6;
			}
		}
		'b11: {
			v17 = fla((fp as u64).wrapping_add(38144), 376);
			v18 = fla((fp as u64).wrapping_add(50176), 376);
			v19 = (l64(a0)[first(&v1) & 7] as u64);
			v21 = eq64(a0, splat64(v19 as u64));
			v22 = bic_r(v1, v21);
			v23 = any(&v22);
			if v23 {
				i16b847ef2c7bed2c(cx, fp.wrapping_add(74752), v1[0], v1[1], a0[0], a0[1], a0[2], a0[3], a1[0], a1[1]);
				v43 = fla((fp as u64).wrapping_add(92672), 376);
				cpyb((fp as u64).wrapping_add(50176), (fp as u64).wrapping_add(92672), &v1, 376);
				break 'b11;
			} else {
				i907f945bd575aafa(cx, fp.wrapping_add(74752), v1[0], v1[1], v19, a1[0], a1[1]);
				v47 = fla((fp as u64).wrapping_add(92672), 376);
				cpyb((fp as u64).wrapping_add(50176), (fp as u64).wrapping_add(92672), &v1, 376);
				break 'b11;
			}
		}
		cpyb((fp as u64).wrapping_add(38144), (fp as u64).wrapping_add(50176), &v1, 376);
		v51 = fla((fp as u64).wrapping_add(38448), 376);
		stj_u32(v1, a4, |j| (((fp as u64).wrapping_add(38448)).wrapping_add(j as u64 * 376)) as *mut u8);
		v53 = fla((fp as u64).wrapping_add(38320), 376);
		stj_u64(v1, a2, |j| (((fp as u64).wrapping_add(38320)).wrapping_add(j as u64 * 376)) as *mut u8);
		v55 = fla((fp as u64).wrapping_add(38440), 376);
		stj_u32(v1, a3, |j| (((fp as u64).wrapping_add(38440)).wrapping_add(j as u64 * 376)) as *mut u8);
		v57 = fla((fp as u64).wrapping_add(38424), 376);
		stj_u64(v1, v16, |j| (((fp as u64).wrapping_add(38424)).wrapping_add(j as u64 * 376)) as *mut u8);
		v59 = fla((fp as u64).wrapping_add(38432), 376);
		stj_u64(v1, v16, |j| (((fp as u64).wrapping_add(38432)).wrapping_add(j as u64 * 376)) as *mut u8);
		v61 = fla((fp as u64).wrapping_add(62464), 376);
		cpyb((fp as u64).wrapping_add(62464), (fp as u64).wrapping_add(38144), &v1, 376);
		v63 = fla((fp as u64).wrapping_add(6912), 376);
		cpyb((fp as u64).wrapping_add(6912), (fp as u64).wrapping_add(62464), &v1, 376);
		v65 = fla((fp as u64).wrapping_add(18944), 376);
		cpyb((fp as u64).wrapping_add(18944), (fp as u64).wrapping_add(6912), &v1, 376);
		return ;
	}
}

/// `src_get`, called.
pub(super) unsafe extern "C" fn if54d61052200b98c(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0: u64, a1: u32, a2: u32) -> R<4> {
	let k = R([k_0, k_1]);
	let mut v1: R<2>;
	let mut v7: i64;
	let mut v9: u64;
	let mut v11: u32;
	let mut v14: i64;
	let mut v30: R<4>;
	let mut v16: R<4>;
	let mut v17: R<4>;
	let mut v44: u64;
	let mut v18: R<4>;
	let mut v19: R<4>;
	let mut v21: R<4>;
	let mut v24: R<2>;
	let mut v25: R<2>;
	let mut v26: R<2>;
	let mut v27: R<2>;
	let mut v28: bool;
	let mut v32: R<2>;
	let mut v33: R<4>;
	let mut v36: R<4>;
	let mut v37: bool;
	let mut v39: R<2>;
	let mut v40: R<4>;
	let mut v41: R<4>;
	'b3: {
		v1 = k;
		v7 = 0i64;
		v9 = (((a0.wrapping_add(176u64) as u64)) as *const u64).read_unaligned();
		v11 = (((a0.wrapping_add(200u64) as u64)) as *const u32).read_unaligned();
		if ((v9 != 0u64)) {
			v14 = i02046eb0ff24ad87(cx, fp.wrapping_add(13824), v1[0], v1[1], v9, a1, a2);
			v30 = splat64(v14 as u64);
			break 'b3;
		} else {
			'b6: {
				v16 = fla((fp as u64).wrapping_add(7936), 80);
				v17 = fla((fp as u64).wrapping_add(7424), 4);
				v44 = (fp as u64).wrapping_add(7424);
				v18 = fla((fp as u64).wrapping_add(7680), 1);
				v19 = fla((fp as u64).wrapping_add(10496), 80);
				{ let c0: R<4> = splat64(a0 as u64); let c1: R<2> = splat(a1 as u32); iee8250e72db24fba(cx, fp.wrapping_add(13824), v1[0], v1[1], c0[0], c0[1], c0[2], c0[3], c1[0], c1[1], v44, v18[0], v18[1], v18[2], v18[3]) };
				v21 = fla((fp as u64).wrapping_add(30208), 80);
				cpyb((fp as u64).wrapping_add(10496), (fp as u64).wrapping_add(30208), &v1, 80);
				cpyb((fp as u64).wrapping_add(7936), (fp as u64).wrapping_add(10496), &v1, 80);
				v24 = cne_r(ld_u8(((fp as u64).wrapping_add(7680)) as *const u8, iota(0), 1), R([vdupq_n_u32(0); 2]));
				v25 = v24;
				v26 = and_r(v1, v25);
				v27 = bic_r(v1, v25);
				v28 = any(&v26);
				if v28 {
					v32 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(7424)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) };
					v33 = id85424c7ffd1f0f4(cx, fp.wrapping_add(13824), v26[0], v26[1], a0, v11, v32[0], v32[1], a2);
					v36 = v33;
					break 'b6;
				} else {
					v36 = splat64(v7 as u64);
					break 'b6;
				}
			}
			v37 = any(&v27);
			if v37 {
				v39 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(7424)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) };
				v40 = { let c0: R<2> = splat(a2 as u32); i38fd34070b408a98(cx, fp.wrapping_add(13824), v27[0], v27[1], v16[0], v16[1], v16[2], v16[3], v39[0], v39[1], c0[0], c0[1]) };
				v41 = bsl_w(v27, v40, v36);
				v30 = v41;
				break 'b3;
			} else {
				v30 = v36;
				break 'b3;
			}
		}
	}
	return v30;
}

/// `wave_head_size`'s chunk of every lane.
pub(super) unsafe fn if57841a6f0bf59ea(cx: Cx) {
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
	iae31b3cee9330c0b(cx, fp.wrapping_add(8192), v1[0], v1[1], v64, v65[0], v65[1]);
	return;
}

/// `clif_col_get`, called.
#[inline(never)]
pub(super) unsafe extern "C" fn if5a479f45ff6f6ce(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0: u64, a1: u32, a2: u32, a3: u32) -> u64 {
	let k = R([k_0, k_1]);
	let mut v4: R<2>;
	let mut v21: u64;
	let mut v23: u64;
	let mut v26: u64;
	let mut v28: u32;
	let mut v34: u64;
	let mut v35: u32;
	let mut v36: u32;
	let mut v37: u32;
	let mut v38: u32;
	let mut v41: u32;
	let mut v43: u32;
	let mut v47: u32;
	let mut v50: u32;
	let mut v52: u32;
	let mut v54: u32;
	let mut v60: u64;
	let mut v69: u64;
	let mut v79: u64;
	let mut v73: u32;
	let mut v74: u32;
	let mut v83: u32;
	let mut v84: u64;
	let mut v88: u32;
	let mut v95: u64;
	let mut v104: u64;
	let mut v109: u32;
	let mut v112: u32;
	let mut v114: u32;
	let mut v115: u32;
	let mut v125: u32;
	let mut v131: u32;
	let mut v133: i32;
	let mut v134: u32;
	let mut v135: bool;
	let mut v120: u32;
	let mut v140: u32;
	let mut v121: bool;
	let mut v154: u32;
	let mut v157: u64;
	let mut v144: u32;
	let mut v145: bool;
	'b3: {
		v4 = k;
		v21 = (a3 as u64);
		v23 = (((a2 & 63u32)) as u64);
		v26 = (v21.wrapping_shr(v23 as u32).wrapping_add(1u64).leading_zeros() as u64);
		v28 = 63u32.wrapping_sub(((v26 as u32)));
		v34 = v21.wrapping_sub(1u64.wrapping_shl(((((v28 & 63u32)) as u64)) as u32).wrapping_add(18446744073709551615u64).wrapping_shl(v23 as u32));
		v35 = a2.wrapping_add(v28);
		v36 = (18446744073709551614u64 as u32);
		v37 = v35.wrapping_add(v36);
		v38 = (v37 & 63u32);
		v41 = (v34.wrapping_shr(((v38 as u64)) as u32) as u32);
		v43 = v28.wrapping_shl(2u32 as u32).wrapping_add(v41);
		if ((v38 < 32u32)) {
			v47 = 1u32.wrapping_shl(((v37 & 31u32)) as u32);
			v50 = v47;
			break 'b3;
		} else {
			v50 = 0u32;
			break 'b3;
		}
	}
	'b6: {
		v52 = v50.wrapping_add(((18446744073709551615u64 as u32)));
		v54 = (((v34 as u32)) & v52);
		v60 = (((a0.wrapping_add(((a1.wrapping_add(v43.wrapping_shl(3u32 as u32)).wrapping_add(8u32) as u64))) as u64)) as *const u64).read_unaligned();
		if ((((((((v60 & 1u64)) != 0u64)) as i32)) != (0i64 as i32))) {
			v69 = i4c87141c09795b8c(cx, fp.wrapping_add(17408), v4[0], v4[1], a0, a1.wrapping_add(((((v60 as u32)) & v36))), v54);
			v79 = v69;
			break 'b6;
		} else {
			v73 = (((a0.wrapping_add(((a1 as u64))) as u64)) as *const u32).read_unaligned();
			v74 = ic7afd4d64e4d10ba(cx, fp.wrapping_add(17408), v4[0], v4[1], a0, a1, a2, a3);
			if ((((((v73 == 4u32)) as i32)) != (0i64 as i32))) {
				v83 = (((a0.wrapping_add(((v74 as u64))) as u64)) as *const u32).read_unaligned();
				v84 = (v83 as u64);
				v88 = (((a0.wrapping_add(((a1.wrapping_add(4u32) as u64))) as u64)) as *const u32).read_unaligned();
				if ((((((v88 == 0u32)) as i32)) != (0i64 as i32))) {
					v79 = v84;
					break 'b6;
				} else {
					if ((((((v88 == ((18446744071562067968u64 as u32)))) as i32)) != (0i64 as i32))) {
						v104 = (((v83 as i32)) as u64);
						v79 = v104;
						break 'b6;
					} else {
						v109 = a1.wrapping_add((((((v88 as i32)) as u32)).wrapping_shl(3u32 as u32)));
						v112 = (((a0.wrapping_add(((v109 as u64))) as u64)) as *const u32).read_unaligned();
						(v114, v115) = (0u32, v112);
						'l13: loop {
							'b18: {
								if ((((((v114 < v115)) as i32)) != (0i64 as i32))) {
									'b19: {
										v125 = v114.wrapping_add(v115.wrapping_sub(v114).wrapping_shr(1u32 as u32));
										v131 = (((a0.wrapping_add(((v109.wrapping_add(v125.wrapping_shl(3u32 as u32)).wrapping_add(8u32) as u64))) as u64)) as *const u32).read_unaligned();
										v133 = (((v131 <= a3)) as i32);
										v134 = v125.wrapping_add(1u32);
										v135 = (v133 != (0i64 as i32));
										if v135 {
											v140 = v134;
											break 'b19;
										} else {
											v140 = v114;
											break 'b19;
										}
									}
									'b24: {
										if v135 {
											v144 = v115;
											break 'b24;
										} else {
											v144 = v125;
											break 'b24;
										}
									}
									v145 = any(&v4);
									if v145 {
										(v114, v115) = (v140, v144);
										continue 'l13;
									} else {
										v120 = 0u32;
										break 'b18;
									}
								} else {
									v120 = v114;
									break 'b18;
								}
							}
							v121 = any(&v4);
							if v121 {
								v154 = (((a0.wrapping_add(((v109.wrapping_add(v120.wrapping_shl(3u32 as u32)).wrapping_add(4u32) as u64))) as u64)) as *const u32).read_unaligned();
								v157 = ((((v154 as u64)).wrapping_shl(32u64 as u32)) | v84);
								v79 = v157;
								break 'b6;
							} else {
								v79 = 0u64;
								break 'b6;
							}
						}
					}
				}
			} else {
				v95 = (((a0.wrapping_add(((v74 as u64))) as u64)) as *const u64).read_unaligned();
				v79 = v95;
				break 'b6;
			}
		}
	}
	return v79;
}

/// `ch_list_of`, called.
pub(super) unsafe extern "C" fn if5d831aea176d8e6(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0: u64, a1: u32) -> u32 {
	let k = R([k_0, k_1]);
	let mut v0: R<2>;
	let mut v17: u32;
	let mut v23: u32;
	let mut v41: u32;
	'b3: {
		v0 = k;
		v17 = (((a0.wrapping_add(((a1.wrapping_add(20u32) as u64))) as u64)) as *const u32).read_unaligned();
		if ((v17 == 0u32)) {
			v23 = 0u32;
			break 'b3;
		} else {
			if ((v17 == 2u32)) {
				v23 = 3u32;
				break 'b3;
			} else {
				if ((v17 == 3u32)) {
					v23 = 4u32;
					break 'b3;
				} else {
					if ((v17 == 4u32)) {
						v23 = 5u32;
						break 'b3;
					} else {
						if ((v17 == 5u32)) {
							v23 = 6u32;
							break 'b3;
						} else {
							if ((v17 == 6u32)) {
								v23 = 7u32;
								break 'b3;
							} else {
								v41 = (((a0.wrapping_add(((a1.wrapping_add(16u32) as u64))) as u64)) as *const u32).read_unaligned();
								if ((v41 == 4294967295u32)) {
									v23 = 1u32;
									break 'b3;
								} else {
									v23 = 2u32;
									break 'b3;
								}
							}
						}
					}
				}
			}
		}
	}
	return v23;
}

/// `wave_source_scan_items_inner`, called.
pub(super) unsafe extern "C" fn if5f4d94ac671ac02(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a27_0: uint32x4_t, a27_1: uint32x4_t) {
	let k = R([k_0, k_1]);
	let a27 = R([a27_0, a27_1]);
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
	let mut v6: R<2>;
	let mut v39: u32;
	let mut v40: u32;
	let mut v42: u32;
	let mut v43: u64;
	let mut v44: u64;
	let mut v46: u64;
	let mut v50: R<2>;
	let mut v51: R<2>;
	let mut v52: R<2>;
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
	let mut v101: R<2>;
	let mut v112: R<2>;
	let mut v108: u32;
	let mut v110: R<2>;
	let mut v102: R<2>;
	let mut v103: R<2>;
	let mut v104: bool;
	let mut v114: R<2>;
	let mut v119: u64;
	let mut v120: u32;
	let mut v125: R<2>;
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
	id61a63ee2e419770(cx, fp.wrapping_add(20480), v6[0], v6[1]);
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
				v60 = i8de33ad058794304(cx, fp.wrapping_add(27136), v52[0], v52[1], v58);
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
								v114 = bsl_r(v52, ceq_r(v112, R([vdupq_n_u32(0); 2])), splat(if v87 { u32::MAX } else { 0 }));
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
						v133 = (words2(bsl_r(v125, splat(0u32 as u32), splat(v131 as u32)))[first(&v52) & 7] as u32);
						ib3e0811abc375680(cx, fp.wrapping_add(20480), v52[0], v52[1], v80, v133);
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
		i8c11cfb370a22b5b(cx, fp.wrapping_add(20480), v52[0], v52[1]);
		return ;
	} else {
		return ;
	}
}

/// `cache_open_open`'s chunk of every lane.
pub(super) unsafe fn if6886eba0881367e(cx: Cx) {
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
	id89638193b9124f1(cx, fp.wrapping_add(8192), v1[0], v1[1], v64, v65[0], v65[1]);
	return;
}

