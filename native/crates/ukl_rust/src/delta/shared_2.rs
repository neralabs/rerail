//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, improper_ctypes_definitions, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use core::arch::aarch64::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::neon::w8::*;
use super::shared::*;

/// `ch_lower`, called.
#[inline(never)]
pub(super) unsafe extern "C" fn i0335d1d39a2a4946(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0: u64, a1: u64, a2_0: uint32x4_t, a2_1: uint32x4_t, a3_0: uint32x4_t, a3_1: uint32x4_t, a4_0: uint32x4_t, a4_1: uint32x4_t, a5: u64, a6_0: uint32x4_t, a6_1: uint32x4_t, a7: bool) -> R<2> {
	let k = R([k_0, k_1]);
	let a2 = R([a2_0, a2_1]);
	let a3 = R([a3_0, a3_1]);
	let a4 = R([a4_0, a4_1]);
	let a6 = R([a6_0, a6_1]);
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
	let mut v1480: u64;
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
	let mut v153: R<2>;
	let mut v156: R<2>;
	let mut v157: R<2>;
	let mut v158: R<2>;
	let mut v159: R<2>;
	let mut v160: R<2>;
	let mut v162: R<2>;
	let mut v163: R<2>;
	let mut v164: bool;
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
	let mut v167: R<2>;
	let mut v173: R<2>;
	let mut v175: R<2>;
	let mut v179: R<2>;
	let mut v181: R<4>;
	let mut v182: R<2>;
	let mut v183: R<2>;
	let mut v184: R<2>;
	let mut v185: R<2>;
	let mut v189: R<2>;
	let mut v191: R<4>;
	let mut v192: R<2>;
	let mut v196: R<2>;
	let mut v198: R<4>;
	let mut v200: R<2>;
	let mut v204: R<2>;
	let mut v208: R<2>;
	let mut v212: R<2>;
	let mut v217: R<2>;
	let mut v218: bool;
	let mut v220: R<2>;
	let mut v222: R<2>;
	let mut v223: R<2>;
	let mut v224: bool;
	let mut v232: R<2>;
	let mut v236: R<2>;
	let mut v240: R<2>;
	let mut v244: R<2>;
	let mut v248: R<2>;
	let mut v252: R<2>;
	let mut v256: R<2>;
	let mut v269: R<2>;
	let mut v270: u32;
	let mut v271: R<2>;
	let mut v272: R<2>;
	let mut v273: R<2>;
	let mut v262: R<2>;
	let mut v263: R<2>;
	let mut v264: R<2>;
	let mut v265: R<2>;
	let mut v227: R<4>;
	let mut v229: R<2>;
	let mut v274: bool;
	let mut v266: R<2>;
	let mut v267: bool;
	let mut v283: R<2>;
	let mut v284: R<2>;
	let mut v285: bool;
	let mut v276: R<2>;
	let mut v277: R<2>;
	let mut v278: R<2>;
	let mut v412: R<2>;
	let mut v413: u32;
	let mut v414: R<4>;
	let mut v415: R<2>;
	let mut v416: R<2>;
	let mut v417: R<2>;
	let mut v418: R<2>;
	let mut v419: R<2>;
	let mut v420: R<2>;
	let mut v289: R<2>;
	let mut v291: R<2>;
	let mut v292: R<2>;
	let mut v293: R<2>;
	let mut v294: R<2>;
	let mut v295: R<2>;
	let mut v296: bool;
	let mut v279: R<2>;
	let mut v280: bool;
	let mut v421: bool;
	let mut v299: R<4>;
	let mut v300: R<4>;
	let mut v301: R<2>;
	let mut v303: u32;
	let mut v304: u32;
	let mut v305: R<2>;
	let mut v307: R<4>;
	let mut v310: R<2>;
	let mut v311: R<2>;
	let mut v312: R<2>;
	let mut v313: bool;
	let mut v316: R<2>;
	let mut v317: R<2>;
	let mut v318: R<2>;
	let mut v398: R<2>;
	let mut v405: R<2>;
	let mut v407: R<2>;
	let mut v430: R<2>;
	let mut v431: R<2>;
	let mut v432: bool;
	let mut v423: R<2>;
	let mut v424: R<2>;
	let mut v425: R<2>;
	let mut v322: R<4>;
	let mut v323: R<2>;
	let mut v325: R<2>;
	let mut v326: R<2>;
	let mut v327: R<2>;
	let mut v328: R<2>;
	let mut v331: R<2>;
	let mut v334: R<2>;
	let mut v335: R<2>;
	let mut v336: bool;
	let mut v339: R<2>;
	let mut v340: R<2>;
	let mut v319: R<2>;
	let mut v320: bool;
	let mut v435: bool;
	let mut v426: R<2>;
	let mut v427: bool;
	let mut v357: R<2>;
	let mut v342: R<2>;
	let mut v343: R<2>;
	let mut v344: R<2>;
	let mut v345: R<2>;
	let mut v346: R<2>;
	let mut v348: R<2>;
	let mut v349: R<2>;
	let mut v350: R<2>;
	let mut v351: R<2>;
	let mut v352: R<2>;
	let mut v353: bool;
	let mut v395: u32;
	let mut v439: R<2>;
	let mut v442: R<2>;
	let mut v1242: R<2>;
	let mut v1243: bool;
	let mut v360: R<2>;
	let mut v363: R<2>;
	let mut v364: R<2>;
	let mut v367: R<2>;
	let mut v370: u32;
	let mut v371: R<2>;
	let mut v376: u32;
	let mut v377: R<2>;
	let mut v379: R<4>;
	let mut v380: R<4>;
	let mut v384: u32;
	let mut v385: R<2>;
	let mut v387: R<4>;
	let mut v388: R<4>;
	let mut v443: R<2>;
	let mut v444: R<2>;
	let mut v445: R<2>;
	let mut v446: R<2>;
	let mut v447: bool;
	let mut v1247: R<2>;
	let mut v1253: R<2>;
	let mut v1259: R<2>;
	let mut v1265: R<2>;
	let mut v1271: R<2>;
	let mut v1277: R<2>;
	let mut v1283: R<2>;
	let mut v1289: R<2>;
	let mut v1293: R<2>;
	let mut v1295: R<2>;
	let mut v1296: R<2>;
	let mut v1299: R<2>;
	let mut v1300: R<2>;
	let mut v449: bool;
	let mut v452: R<2>;
	let mut v1301: R<2>;
	let mut v1302: bool;
	let mut v475: R<2>;
	let mut v473: R<2>;
	let mut v456: R<4>;
	let mut v457: R<2>;
	let mut v458: R<4>;
	let mut v459: R<4>;
	let mut v461: R<4>;
	let mut v462: R<4>;
	let mut v463: R<4>;
	let mut v464: R<4>;
	let mut v465: R<2>;
	let mut v467: R<2>;
	let mut v468: R<2>;
	let mut v469: bool;
	let mut v1305: R<2>;
	let mut v1311: R<2>;
	let mut v1317: R<2>;
	let mut v1323: R<2>;
	let mut v1329: R<2>;
	let mut v1335: R<2>;
	let mut v1341: R<2>;
	let mut v1347: R<2>;
	let mut v1348: u32;
	let mut v1349: R<2>;
	let mut v1350: R<2>;
	let mut v1351: R<2>;
	let mut v476: R<2>;
	let mut v478: R<2>;
	let mut v479: u32;
	let mut v480: R<2>;
	let mut v626: R<4>;
	let mut v1481: u64;
	let mut v628: R<2>;
	let mut v630: R<2>;
	let mut v631: R<2>;
	let mut v632: R<2>;
	let mut v633: R<2>;
	let mut v634: R<2>;
	let mut v635: R<2>;
	let mut v636: R<2>;
	let mut v639: R<2>;
	let mut v640: R<2>;
	let mut v641: R<2>;
	let mut v642: R<2>;
	let mut v1352: bool;
	let mut v481: bool;
	let mut v643: R<2>;
	let mut v644: R<2>;
	let mut v645: bool;
	let mut v1361: R<2>;
	let mut v1362: R<2>;
	let mut v1363: bool;
	let mut v1354: R<2>;
	let mut v1355: R<2>;
	let mut v1356: R<2>;
	let mut v487: R<2>;
	let mut v491: R<2>;
	let mut v492: R<2>;
	let mut v493: bool;
	let mut v483: R<2>;
	let mut v649: R<2>;
	let mut v650: R<2>;
	let mut v651: R<2>;
	let mut v652: R<2>;
	let mut v653: R<2>;
	let mut v654: R<2>;
	let mut v1367: R<2>;
	let mut v1369: R<2>;
	let mut v1370: R<2>;
	let mut v1371: R<2>;
	let mut v1372: R<2>;
	let mut v1373: R<2>;
	let mut v1374: bool;
	let mut v1357: R<2>;
	let mut v1358: bool;
	let mut v496: u64;
	let mut v499: R<2>;
	let mut v500: R<2>;
	let mut v501: R<2>;
	let mut v502: bool;
	let mut v484: R<2>;
	let mut v485: R<2>;
	let mut v520: R<2>;
	let mut v521: u32;
	let mut v522: R<2>;
	let mut v659: R<2>;
	let mut v662: R<2>;
	let mut v655: R<2>;
	let mut v656: bool;
	let mut v1377: R<4>;
	let mut v1378: R<4>;
	let mut v1379: R<2>;
	let mut v1380: R<2>;
	let mut v1382: R<2>;
	let mut v1384: R<2>;
	let mut v1385: R<2>;
	let mut v1386: R<2>;
	let mut v1387: bool;
	let mut v1390: R<2>;
	let mut v1391: R<2>;
	let mut v1392: R<2>;
	let mut v1471: R<2>;
	let mut v1475: R<2>;
	let mut v1477: R<2>;
	let mut v505: R<2>;
	let mut v506: R<2>;
	let mut v507: R<2>;
	let mut v510: R<2>;
	let mut v523: bool;
	let mut v663: R<2>;
	let mut v664: R<2>;
	let mut v666: R<2>;
	let mut v667: R<2>;
	let mut v668: R<2>;
	let mut v669: R<2>;
	let mut v671: R<2>;
	let mut v672: R<2>;
	let mut v675: R<2>;
	let mut v677: R<2>;
	let mut v678: u32;
	let mut v679: R<2>;
	let mut v680: R<2>;
	let mut v681: R<2>;
	let mut v682: R<2>;
	let mut v683: R<2>;
	let mut v1239: u32;
	let mut v1396: R<4>;
	let mut v1397: R<2>;
	let mut v1399: R<2>;
	let mut v1400: R<2>;
	let mut v1401: R<2>;
	let mut v1402: R<2>;
	let mut v1403: R<2>;
	let mut v1404: R<2>;
	let mut v1407: R<2>;
	let mut v1410: R<2>;
	let mut v1411: R<2>;
	let mut v1414: R<2>;
	let mut v1415: R<2>;
	let mut v1416: R<2>;
	let mut v1417: R<2>;
	let mut v1393: R<2>;
	let mut v1394: bool;
	let mut v511: R<2>;
	let mut v512: R<2>;
	let mut v513: R<2>;
	let mut v514: R<2>;
	let mut v515: bool;
	let mut v534: R<2>;
	let mut v537: R<2>;
	let mut v538: R<2>;
	let mut v539: bool;
	let mut v525: R<2>;
	let mut v684: bool;
	let mut v1419: R<2>;
	let mut v1420: R<2>;
	let mut v1421: R<2>;
	let mut v1422: R<2>;
	let mut v1423: R<2>;
	let mut v1425: R<2>;
	let mut v1426: R<2>;
	let mut v1427: R<2>;
	let mut v1428: R<2>;
	let mut v1429: R<2>;
	let mut v1430: bool;
	let mut v1466: u32;
	let mut v517: u32;
	let mut v542: u64;
	let mut v546: R<2>;
	let mut v547: R<2>;
	let mut v548: R<2>;
	let mut v549: R<2>;
	let mut v550: bool;
	let mut v527: R<2>;
	let mut v530: R<2>;
	let mut v531: R<2>;
	let mut v532: bool;
	let mut v695: R<2>;
	let mut v696: R<2>;
	let mut v697: bool;
	let mut v686: R<2>;
	let mut v687: R<2>;
	let mut v688: R<2>;
	let mut v689: R<2>;
	let mut v690: R<2>;
	let mut v1434: R<2>;
	let mut v1436: R<2>;
	let mut v1442: R<2>;
	let mut v1448: R<2>;
	let mut v1450: R<4>;
	let mut v1451: R<4>;
	let mut v1456: R<2>;
	let mut v1458: R<4>;
	let mut v1459: R<4>;
	let mut v553: u32;
	let mut v556: R<2>;
	let mut v557: R<4>;
	let mut v558: R<2>;
	let mut v560: R<2>;
	let mut v563: R<2>;
	let mut v564: R<2>;
	let mut v565: bool;
	let mut v700: R<4>;
	let mut v702: R<2>;
	let mut v704: R<2>;
	let mut v705: R<2>;
	let mut v706: R<2>;
	let mut v707: R<2>;
	let mut v708: R<2>;
	let mut v709: bool;
	let mut v691: R<2>;
	let mut v692: bool;
	let mut v568: R<2>;
	let mut v571: R<2>;
	let mut v572: u32;
	let mut v573: R<2>;
	let mut v712: R<4>;
	let mut v713: R<4>;
	let mut v714: R<2>;
	let mut v716: R<2>;
	let mut v717: R<2>;
	let mut v718: R<2>;
	let mut v719: R<2>;
	let mut v720: R<2>;
	let mut v721: bool;
	let mut v724: R<2>;
	let mut v725: R<2>;
	let mut v726: R<2>;
	let mut v727: R<2>;
	let mut v755: R<2>;
	let mut v756: R<2>;
	let mut v757: bool;
	let mut v574: bool;
	let mut v731: R<2>;
	let mut v732: R<2>;
	let mut v733: R<2>;
	let mut v734: bool;
	let mut v728: R<2>;
	let mut v729: bool;
	let mut v760: R<2>;
	let mut v761: R<2>;
	let mut v764: R<2>;
	let mut v576: bool;
	let mut v737: R<4>;
	let mut v738: R<2>;
	let mut v740: R<2>;
	let mut v743: R<2>;
	let mut v752: u32;
	let mut v765: R<2>;
	let mut v766: bool;
	let mut v580: R<2>;
	let mut v583: R<2>;
	let mut v744: R<2>;
	let mut v745: R<2>;
	let mut v746: R<2>;
	let mut v748: R<2>;
	let mut v749: R<2>;
	let mut v750: R<2>;
	let mut v775: R<2>;
	let mut v776: u32;
	let mut v777: R<2>;
	let mut v770: R<2>;
	let mut v771: R<2>;
	let mut v772: R<2>;
	let mut v773: R<2>;
	let mut v584: R<2>;
	let mut v585: R<2>;
	let mut v586: bool;
	let mut v778: bool;
	let mut v588: R<2>;
	let mut v591: R<2>;
	let mut v592: R<2>;
	let mut v593: R<2>;
	let mut v594: R<2>;
	let mut v595: R<2>;
	let mut v596: R<2>;
	let mut v597: bool;
	let mut v799: bool;
	let mut v780: R<2>;
	let mut v838: R<2>;
	let mut v839: R<2>;
	let mut v840: R<2>;
	let mut v843: R<2>;
	let mut v844: R<2>;
	let mut v845: R<2>;
	let mut v846: R<2>;
	let mut v847: R<2>;
	let mut v848: R<2>;
	let mut v849: R<2>;
	let mut v851: R<2>;
	let mut v853: R<2>;
	let mut v854: R<2>;
	let mut v856: R<2>;
	let mut v857: R<2>;
	let mut v858: bool;
	let mut v861: R<2>;
	let mut v862: R<2>;
	let mut v863: R<2>;
	let mut v864: R<2>;
	let mut v865: R<2>;
	let mut v600: R<2>;
	let mut v601: R<4>;
	let mut v604: R<4>;
	let mut v803: R<2>;
	let mut v806: R<2>;
	let mut v781: R<2>;
	let mut v783: R<2>;
	let mut v784: R<2>;
	let mut v785: R<2>;
	let mut v786: R<2>;
	let mut v787: R<2>;
	let mut v788: R<2>;
	let mut v790: R<2>;
	let mut v791: R<2>;
	let mut v792: R<2>;
	let mut v793: R<2>;
	let mut v794: R<2>;
	let mut v795: R<2>;
	let mut v796: R<2>;
	let mut v797: R<2>;
	let mut v870: R<2>;
	let mut v873: R<2>;
	let mut v874: R<2>;
	let mut v875: R<2>;
	let mut v876: bool;
	let mut v866: R<2>;
	let mut v867: R<2>;
	let mut v868: bool;
	let mut v605: R<4>;
	let mut v610: R<2>;
	let mut v612: R<2>;
	let mut v614: R<2>;
	let mut v617: R<2>;
	let mut v618: R<2>;
	let mut v619: R<2>;
	let mut v620: R<2>;
	let mut v621: bool;
	let mut v807: R<2>;
	let mut v808: R<2>;
	let mut v809: bool;
	let mut v879: R<2>;
	let mut v880: R<2>;
	let mut v881: bool;
	let mut v884: R<2>;
	let mut v914: R<2>;
	let mut v917: R<2>;
	let mut v918: R<2>;
	let mut v919: bool;
	let mut v623: u32;
	let mut v815: u64;
	let mut v816: u32;
	let mut v818: bool;
	let mut v898: R<2>;
	let mut v899: R<2>;
	let mut v900: R<2>;
	let mut v901: bool;
	let mut v904: R<2>;
	let mut v887: R<2>;
	let mut v888: R<2>;
	let mut v889: R<2>;
	let mut v890: R<2>;
	let mut v893: R<2>;
	let mut v894: R<2>;
	let mut v896: R<2>;
	let mut v923: R<2>;
	let mut v924: R<2>;
	let mut v925: bool;
	let mut v928: R<2>;
	let mut v929: R<2>;
	let mut v821: u32;
	let mut v824: R<2>;
	let mut v827: R<2>;
	let mut v907: R<2>;
	let mut v908: R<2>;
	let mut v911: R<2>;
	let mut v905: R<2>;
	let mut v981: R<2>;
	let mut v982: R<2>;
	let mut v984: R<2>;
	let mut v985: R<2>;
	let mut v987: R<2>;
	let mut v988: R<2>;
	let mut v992: R<2>;
	let mut v995: R<2>;
	let mut v931: R<2>;
	let mut v937: R<2>;
	let mut v939: R<4>;
	let mut v944: R<2>;
	let mut v950: R<2>;
	let mut v952: R<4>;
	let mut v954: R<2>;
	let mut v960: R<2>;
	let mut v962: R<4>;
	let mut v963: R<4>;
	let mut v968: R<2>;
	let mut v970: R<4>;
	let mut v975: R<2>;
	let mut v1094: R<2>;
	let mut v1095: u32;
	let mut v1096: R<2>;
	let mut v828: R<2>;
	let mut v829: R<2>;
	let mut v830: R<2>;
	let mut v831: R<2>;
	let mut v832: bool;
	let mut v912: R<2>;
	let mut v997: R<2>;
	let mut v998: R<2>;
	let mut v999: bool;
	let mut v1097: bool;
	let mut v834: u32;
	let mut v1001: R<4>;
	let mut v1003: R<2>;
	let mut v1004: R<2>;
	let mut v1005: R<2>;
	let mut v1006: R<2>;
	let mut v1007: bool;
	let mut v1010: R<2>;
	let mut v1116: R<2>;
	let mut v1117: R<2>;
	let mut v1118: bool;
	let mut v1099: R<2>;
	let mut v1017: R<4>;
	let mut v1018: R<4>;
	let mut v1019: R<2>;
	let mut v1021: R<2>;
	let mut v1024: R<2>;
	let mut v1012: R<2>;
	let mut v1013: R<2>;
	let mut v1014: R<2>;
	let mut v1015: bool;
	let mut v1121: R<4>;
	let mut v1123: R<2>;
	let mut v1124: R<4>;
	let mut v1125: R<4>;
	let mut v1126: R<2>;
	let mut v1127: R<2>;
	let mut v1129: R<2>;
	let mut v1131: R<2>;
	let mut v1133: R<4>;
	let mut v1136: R<2>;
	let mut v1137: R<2>;
	let mut v1138: bool;
	let mut v1102: R<2>;
	let mut v1109: R<2>;
	let mut v1111: R<2>;
	let mut v1112: R<2>;
	let mut v1113: R<2>;
	let mut v1025: R<2>;
	let mut v1026: R<2>;
	let mut v1027: bool;
	let mut v1076: R<2>;
	let mut v1079: R<2>;
	let mut v1141: R<4>;
	let mut v1142: R<2>;
	let mut v1143: R<2>;
	let mut v1146: R<2>;
	let mut v1147: R<2>;
	let mut v1148: R<2>;
	let mut v1149: R<2>;
	let mut v1152: R<2>;
	let mut v1154: R<4>;
	let mut v1155: R<2>;
	let mut v1156: R<2>;
	let mut v1157: bool;
	let mut v1160: R<2>;
	let mut v1161: R<2>;
	let mut v1029: R<4>;
	let mut v1030: R<4>;
	let mut v1031: R<2>;
	let mut v1033: R<2>;
	let mut v1034: R<2>;
	let mut v1035: bool;
	let mut v1084: R<2>;
	let mut v1085: R<2>;
	let mut v1086: R<2>;
	let mut v1087: R<2>;
	let mut v1088: R<2>;
	let mut v1089: R<2>;
	let mut v1090: R<2>;
	let mut v1200: R<2>;
	let mut v1201: R<2>;
	let mut v1202: R<2>;
	let mut v1203: R<2>;
	let mut v1204: R<2>;
	let mut v1205: R<2>;
	let mut v1206: bool;
	let mut v1162: R<2>;
	let mut v1164: R<2>;
	let mut v1167: R<2>;
	let mut v1168: R<2>;
	let mut v1171: R<2>;
	let mut v1175: R<2>;
	let mut v1181: R<2>;
	let mut v1183: R<4>;
	let mut v1184: R<4>;
	let mut v1189: R<2>;
	let mut v1191: R<4>;
	let mut v1192: R<4>;
	let mut v1197: R<2>;
	let mut v1198: bool;
	let mut v1040: R<2>;
	let mut v1043: R<2>;
	let mut v1045: R<2>;
	let mut v1046: R<2>;
	let mut v1047: R<2>;
	let mut v1048: R<2>;
	let mut v1049: bool;
	let mut v1210: R<2>;
	let mut v1213: R<2>;
	let mut v1214: R<2>;
	let mut v1215: R<2>;
	let mut v1216: bool;
	let mut v1236: u32;
	let mut v1053: R<2>;
	let mut v1055: R<2>;
	let mut v1056: R<2>;
	let mut v1058: R<2>;
	let mut v1059: R<2>;
	let mut v1061: R<2>;
	let mut v1062: R<2>;
	let mut v1067: R<2>;
	let mut v1070: R<2>;
	let mut v1219: R<2>;
	let mut v1222: R<2>;
	let mut v1071: R<2>;
	let mut v1072: R<2>;
	let mut v1073: R<2>;
	let mut v1223: bool;
	let mut v1226: R<2>;
	let mut v1227: R<2>;
	let mut v1230: R<2>;
	let mut v1233: R<2>;
	'b4: {
		v24 = k;
		v34 = R([vdupq_n_u32(0); 2]);
		v36 = 0u32;
		v42 = 0i64;
		v59 = (((a0.wrapping_add(176u64) as u64)) as *const u32).read_unaligned();
		v61 = (((a0.wrapping_add(180u64) as u64)) as *const u32).read_unaligned();
		v63 = (((a0.wrapping_add(204u64) as u64)) as *const u32).read_unaligned();
		v64 = i6ddbdbb6cc478d2b(cx, fp.wrapping_add(20480), v24[0], v24[1], a0, a2[0], a2[1]);
		v66 = ceq_r(v64, splat(4294967295u32 as u32));
		v67 = and_r(v24, v66);
		v68 = bic_r(v24, v67);
		v69 = any(&v68);
		if v69 {
			v71 = ia3bb94f268af5fdf(cx, fp.wrapping_add(20480), v68[0], v68[1], a0, v59, a2[0], a2[1], 0u32);
			v72 = ia3bb94f268af5fdf(cx, fp.wrapping_add(20480), v68[0], v68[1], a0, v59, a2[0], a2[1], 1u32);
			v73 = ia3bb94f268af5fdf(cx, fp.wrapping_add(20480), v68[0], v68[1], a0, v59, a2[0], a2[1], 2u32);
			v74 = i467df27d4668b03e(cx, fp.wrapping_add(20480), v68[0], v68[1], a0, a1, v71[0], v71[1], v71[2], v71[3], v72[0], v72[1], v72[2], v72[3]);
			v76 = (((a1.wrapping_add(436u64) as u64)) as *const u32).read_unaligned();
			v77 = (v76 as i64);
			v79 = (((a1.wrapping_add(432u64) as u64)) as *const u32).read_unaligned();
			v80 = (v79 as i64);
			v82 = (((a1.wrapping_add(440u64) as u64)) as *const u32).read_unaligned();
			v83 = (v82 as i64);
			v84 = fla((fp as u64).wrapping_add(12288), 4);
			v1480 = (fp as u64).wrapping_add(12288);
			v85 = i97fd944670afa874(cx, fp.wrapping_add(20480), v68[0], v68[1], a0, v71[0], v71[1], v71[2], v71[3], v72[0], v72[1], v72[2], v72[3], true, (0i64 as i64), (0i64 as i64));
			{ let v = v85; { let o: R<2> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(12288)).wrapping_add(0) as *const u32).add(4 * r)))); let w: R<2> = bsl_r(v68, v, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(12288)).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } }
			(v91, v92, v93, v94, v95, v96, v97, v98) = (v68, splat64((0i64 as i64) as u64), splat64((0i64 as i64) as u64), splat(if true { u32::MAX } else { 0 }), splat(0u32 as u32), splat(4294967295u32 as u32), splat(0u32 as u32), splat(4294967295u32 as u32));
			'l3: loop {
				'b9: {
					v99 = any(&v91);
					if v99 {
						v131 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((fp as u64).wrapping_add(12288)).wrapping_add(0) as *const u32).add(4 * r))));
						v133 = cne_r(v131, splat(4294967295u32 as u32));
						v134 = and_r(v91, v133);
						v135 = any(&v134);
						if v135 {
							v138 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((fp as u64).wrapping_add(12288)).wrapping_add(0) as *const u32).add(4 * r))));
							v139 = { let c0: R<2> = splat(v61 as u32); let c1: R<2> = splat(2u32 as u32); i25466ebc2c50bb89(cx, fp.wrapping_add(28160), v134[0], v134[1], a0, c0[0], c0[1], v138[0], v138[1], c1[0], c1[1]) };
							v140 = bsl_w(v134, v139, v92);
							v141 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((fp as u64).wrapping_add(12288)).wrapping_add(0) as *const u32).add(4 * r))));
							v142 = { let c0: R<2> = splat(v61 as u32); let c1: R<2> = splat(3u32 as u32); i25466ebc2c50bb89(cx, fp.wrapping_add(28160), v134[0], v134[1], a0, c0[0], c0[1], v141[0], v141[1], c1[0], c1[1]) };
							v143 = bsl_w(v134, v142, v93);
							v144 = bsl_r(v134, splat(if false { u32::MAX } else { 0 }), v94);
							v145 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((fp as u64).wrapping_add(12288)).wrapping_add(0) as *const u32).add(4 * r))));
							v146 = { let c0: R<2> = splat(v61 as u32); let c1: R<2> = splat(4u32 as u32); i25466ebc2c50bb89(cx, fp.wrapping_add(20480), v134[0], v134[1], a0, c0[0], c0[1], v145[0], v145[1], c1[0], c1[1]) };
							v147 = ic0a97857d6b3c425(cx, fp.wrapping_add(20480), v134[0], v134[1], a1, v146[0], v146[1], v146[2], v146[3]);
							v149 = ceq_r(v147, R([vdupq_n_u32(0); 2]));
							v150 = and_r(v134, v149);
							v152 = bsl_r(v150, add_r(v95, splat(1u32 as u32)), v95);
							v153 = cgt_r(a3, splat(0u32 as u32));
							v156 = and_r(v153, ceq_r(v152, a3));
							v157 = and_r(v150, v156);
							v158 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((fp as u64).wrapping_add(12288)).wrapping_add(0) as *const u32).add(4 * r))));
							v159 = bsl_r(v157, v158, v96);
							v160 = bsl_r(v157, v97, v98);
							v162 = bsl_r(v134, add_r(v97, splat(1u32 as u32)), v97);
							v163 = bic_r(v134, v67);
							v164 = any(&v163);
							if v164 {
								v167 = iaf2b264abee8a17e(cx, fp.wrapping_add(20480), v163[0], v163[1], a0, v71[0], v71[1], v71[2], v71[3], v72[0], v72[1], v72[2], v72[3], v144[0], v144[1], v140[0], v140[1], v140[2], v140[3], v143[0], v143[1], v143[2], v143[3]);
								{ let v = v167; { let o: R<2> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(12288)).wrapping_add(0) as *const u32).add(4 * r)))); let w: R<2> = bsl_r(v163, v, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(12288)).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } }
								(v91, v92, v93, v94, v95, v96, v97, v98) = (v163, v140, v143, v144, v152, v159, v162, v160);
								continue 'l3;
							} else {
								(v101, v102, v103, v104) = (v152, v160, v162, v159);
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
				'b14: {
					v105 = ceq_r(v74, R([vdupq_n_u32(0); 2]));
					v108 = and_r(v105, ceq_r(a3, add_r(v101, splat(1u32 as u32))));
					v109 = ((-1i64 as i32) as i64);
					v110 = i7606d608a6527e22(cx, fp.wrapping_add(20480), v68[0], v68[1], a0, v71[0], v71[1], v71[2], v71[3], v72[0], v72[1], v72[2], v72[3], v109, v109);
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
						v173 = splat(4294967295u32 as u32);
						break 'b14;
					} else {
						if v69 {
							v220 = i50e6503d01323237(cx, fp.wrapping_add(28672), v68[0], v68[1], a0, v63, 0u32, v71[0], v71[1], v71[2], v71[3]);
							v222 = ceq_r(v220, splat(4294967295u32 as u32));
							v223 = bic_r(v68, v222);
							v224 = any(&v223);
							if v224 {
								v227 = ia3bb94f268af5fdf(cx, fp.wrapping_add(28672), v223[0], v223[1], a0, v63, v220[0], v220[1], 1u32);
								v229 = bsl_r(v223, (lo::<2, 4>(v227)), splat(4294967295u32 as u32));
								v173 = v229;
								break 'b14;
							} else {
								v173 = splat(4294967295u32 as u32);
								break 'b14;
							}
						} else {
							v173 = splat(v36 as u32);
							break 'b14;
						}
					}
				}
				'b22: {
					stg_u32_o((0u64.wrapping_add((a1 as u64))) as *mut u8, v126, 1, v68, v173);
					v175 = add_r(a4, splat(16u32 as u32));
					stg_u32_o((0u64.wrapping_add((a1 as u64))) as *mut u8, v175, 1, v68, v102);
					v179 = add_r(a4, splat(20u32 as u32));
					v181 = add64(splat64(a1 as u64), cat_w(v179, R([vdupq_n_u32(0); 2])));
					v182 = v74;
					v183 = bic_r(v68, v182);
					v184 = v108;
					v185 = bic_r(v183, v184);
					stg_u32_o((0u64.wrapping_add((a1 as u64))) as *mut u8, v179, 1, v68, bsl_r(v183, bsl_r(v185, splat(1u32 as u32), splat(2u32 as u32)), splat(0u32 as u32)));
					v189 = add_r(a4, splat(24u32 as u32));
					v191 = add64(splat64(a1 as u64), cat_w(v189, R([vdupq_n_u32(0); 2])));
					v192 = bic_r(v68, v184);
					stg_u32_o((0u64.wrapping_add((a1 as u64))) as *mut u8, v189, 1, v68, add_r(v103, bsl_r(v192, splat(0u32 as u32), splat(1u32 as u32))));
					v196 = add_r(a4, splat(28u32 as u32));
					v198 = add64(splat64(a1 as u64), cat_w(v196, R([vdupq_n_u32(0); 2])));
					{ let i = words2(v196); stj_u32(v68, splat(0u32 as u32), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
					v200 = add_r(a4, splat(32u32 as u32));
					stg_u32_o((0u64.wrapping_add((a1 as u64))) as *mut u8, v200, 1, v68, v110);
					v204 = add_r(a4, splat(36u32 as u32));
					stg_u32_o((0u64.wrapping_add((a1 as u64))) as *mut u8, v204, 1, v68, a2);
					v208 = add_r(a4, splat(40u32 as u32));
					stg_u32_o((0u64.wrapping_add((a1 as u64))) as *mut u8, v208, 1, v68, a3);
					v212 = add_r(a4, splat(44u32 as u32));
					stg_u32_o((0u64.wrapping_add((a1 as u64))) as *mut u8, v212, 1, v68, splat(0u32 as u32));
					{ let v = splat(0u32 as u32); { let o: R<2> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(12288)).wrapping_add(0) as *const u32).add(4 * r)))); let w: R<2> = bsl_r(v68, v, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(12288)).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } }
					v217 = and_r(v68, v184);
					v218 = any(&v217);
					if v218 {
						v232 = add_r(a4, splat(48u32 as u32));
						stg_u32_o((0u64.wrapping_add((a1 as u64))) as *mut u8, v232, 1, v217, splat(7u32 as u32));
						v236 = add_r(a4, splat(52u32 as u32));
						stg_u32_o((0u64.wrapping_add((a1 as u64))) as *mut u8, v236, 1, v217, v124);
						v240 = add_r(a4, splat(56u32 as u32));
						stg_u32_o((0u64.wrapping_add((a1 as u64))) as *mut u8, v240, 1, v217, v110);
						v244 = add_r(a4, splat(60u32 as u32));
						stg_u32_o((0u64.wrapping_add((a1 as u64))) as *mut u8, v244, 1, v217, splat(511u32 as u32));
						v248 = add_r(a4, splat(64u32 as u32));
						stg_u32_o((0u64.wrapping_add((a1 as u64))) as *mut u8, v248, 1, v217, splat(4294967295u32 as u32));
						v252 = add_r(a4, splat(68u32 as u32));
						stg_u32_o((0u64.wrapping_add((a1 as u64))) as *mut u8, v252, 1, v217, splat(4294967295u32 as u32));
						v256 = add_r(a4, splat(72u32 as u32));
						stg_u32_o((0u64.wrapping_add((a1 as u64))) as *mut u8, v256, 1, v217, splat(0u32 as u32));
						(v269, v270, v271, v272, v273) = (v217, 0u32, splat(0u32 as u32), v67, splat(0u32 as u32));
						'l21: loop {
							'b29: {
								v274 = any(&v269);
								if v274 {
									v283 = clt_r(splat(v270 as u32), v110);
									v284 = and_r(v269, v283);
									v285 = any(&v284);
									if v285 {
										'b39: {
											v289 = i717b8641e8fd6193(cx, fp.wrapping_add(20480), v284[0], v284[1], a0, v71[0], v71[1], v71[2], v71[3], v72[0], v72[1], v72[2], v72[3], v109, v109, ((v270 as i64)));
											v291 = ceq_r(v289, splat(4294967295u32 as u32));
											v292 = and_r(v284, v291);
											v293 = bsl_r(v292, splat(8u32 as u32), v271);
											v294 = orr_r(v272, v292);
											v295 = bic_r(v284, v294);
											v296 = any(&v295);
											if v296 {
												'b45: {
													v299 = cat_w(v289, R([vdupq_n_u32(0); 2]));
													v300 = fla((fp as u64).wrapping_add(13824), 8);
													v301 = { let c0: R<4> = splat64(a0 as u64); i4c0b385e41f55e93(cx, fp.wrapping_add(20480), v295[0], v295[1], c0[0], c0[1], c0[2], c0[3], v71[0], v71[1], v71[2], v71[3], v299[0], v299[1], v299[2], v299[3], v300[0], v300[1], v300[2], v300[3]) };
													v303 = 20u32.wrapping_add(4u32.wrapping_mul(v270));
													v304 = 4u32.wrapping_mul(v303);
													v305 = add_r(a4, splat(v304 as u32));
													v307 = add64(splat64(a1 as u64), cat_w(v305, R([vdupq_n_u32(0); 2])));
													{ let i = words2(v305); stj_u32(v295, splat(0u32 as u32), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
													v310 = ceq_r(v301, splat(1u32 as u32));
													v311 = and_r(v295, v310);
													v312 = bic_r(v295, v310);
													v313 = any(&v311);
													if v313 {
														v322 = ld64n((fp as u64).wrapping_add(13824) as u64);
														v323 = { let c0: R<4> = splat64(a1 as u64); let c1: R<2> = splat(v303 as u32); ibbca0afe255ad777(cx, fp.wrapping_add(20480), v311[0], v311[1], c0[0], c0[1], c0[2], c0[3], a4[0], a4[1], c1[0], c1[1], v322[0], v322[1], v322[2], v322[3]) };
														v325 = cne_r(v323, splat(4294967295u32 as u32));
														v326 = and_r(v311, v325);
														v327 = bic_r(v311, v325);
														v328 = bsl_r(v326, splat(3u32 as u32), v301);
														v331 = add_r(a4, mul_r(splat(4u32 as u32), add_r(v323, splat(1u32 as u32))));
														v334 = ld_u32(base_on(&v326, 0u64.wrapping_add((a1 as u64))), ix_on(v326, v331), 1);
														v335 = bsl_r(v326, v334, splat(0u32 as u32));
														v336 = any(&v327);
														if v336 {
															v357 = bsl_r(v327, splat(((65024u32 | v270.wrapping_shl(16u32 as u32))) as u32), v335);
															(v339, v340) = (v328, v357);
															break 'b45;
														} else {
															(v339, v340) = (v328, v335);
															break 'b45;
														}
													} else {
														(v339, v340) = (v301, splat(0u32 as u32));
														break 'b45;
													}
												}
												v342 = ceq_r(v339, splat(6u32 as u32));
												v343 = and_r(v312, v342);
												v344 = bic_r(v312, v342);
												v345 = bsl_r(v343, splat(6u32 as u32), v293);
												v346 = orr_r(v294, v343);
												v348 = ceq_r(v339, splat(0u32 as u32));
												v349 = and_r(v344, v348);
												v350 = bsl_r(v349, splat(8u32 as u32), v345);
												v351 = orr_r(v346, v349);
												v352 = bic_r(v295, v351);
												v353 = any(&v352);
												if v353 {
													v360 = ceq_r(v339, splat(4u32 as u32));
													v363 = orr_r(v360, ceq_r(v339, splat(5u32 as u32)));
													v364 = and_r(v352, v363);
													v367 = bsl_r(v364, orr_r(v273, splat(1u32.wrapping_shl(v270 as u32) as u32)), v273);
													{ let i = words2(v305); stj_u32(v352, v339, |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
													v370 = 4u32.wrapping_mul(v303.wrapping_add(1u32));
													v371 = add_r(a4, splat(v370 as u32));
													{ let i = words2(v371); stj_u32(v352, v340, |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
													v376 = 4u32.wrapping_mul(v303.wrapping_add(2u32));
													v377 = add_r(a4, splat(v376 as u32));
													v379 = add64(splat64(a1 as u64), cat_w(v377, R([vdupq_n_u32(0); 2])));
													v380 = ld64n((fp as u64).wrapping_add(13824) as u64);
													{ let i = words2(v377); stj_u32(v352, (lo::<2, 4>(v380)), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
													v384 = 4u32.wrapping_mul(v303.wrapping_add(3u32));
													v385 = add_r(a4, splat(v384 as u32));
													v387 = add64(splat64(a1 as u64), cat_w(v385, R([vdupq_n_u32(0); 2])));
													v388 = ld64n((fp as u64).wrapping_add(13824) as u64);
													{ let i = words2(v385); stj_u32(v352, (lo::<2, 4>(shr64(v388, (32u64 as u32) % 64))), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
													(v316, v317, v318) = (v351, v350, v367);
													break 'b39;
												} else {
													(v316, v317, v318) = (v351, v350, v273);
													break 'b39;
												}
											} else {
												(v316, v317, v318) = (v294, v293, v273);
												break 'b39;
											}
										}
										v319 = bic_r(v284, v316);
										v320 = any(&v319);
										if v320 {
											v395 = v270.wrapping_add(1u32);
											(v269, v270, v271, v272, v273) = (v319, v395, v317, v316, v318);
											continue 'l21;
										} else {
											(v276, v277, v278) = (v316, v318, v317);
											break 'b29;
										}
									} else {
										(v276, v277, v278) = (v272, v273, v271);
										break 'b29;
									}
								} else {
									(v276, v277, v278) = (v272, v273, v271);
									break 'b29;
								}
							}
							v279 = bic_r(v217, v276);
							v280 = any(&v279);
							if v280 {
								v398 = add_r(a4, splat(76u32 as u32));
								stg_u32_o((0u64.wrapping_add((a1 as u64))) as *mut u8, v398, 1, v279, v277);
								v405 = bsl_r(v279, add_r(splat(12u32 as u32), add_r(splat(8u32 as u32), mul_r(splat(4u32 as u32), v110))), splat(12u32 as u32));
								{ let v = splat(1u32 as u32); { let o: R<2> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(12288)).wrapping_add(0) as *const u32).add(4 * r)))); let w: R<2> = bsl_r(v279, v, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(12288)).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } }
								v407 = bsl_r(v279, splat(if false { u32::MAX } else { 0 }), splat(if true { u32::MAX } else { 0 }));
								(v262, v263, v264, v265) = (v276, v405, v278, v407);
								break 'b22;
							} else {
								(v262, v263, v264, v265) = (v276, splat(12u32 as u32), v278, splat(if true { u32::MAX } else { 0 }));
								break 'b22;
							}
						}
					} else {
						(v262, v263, v264, v265) = (v67, splat(12u32 as u32), splat(0u32 as u32), splat(if true { u32::MAX } else { 0 }));
						break 'b22;
					}
				}
				v266 = bic_r(v68, v262);
				v267 = any(&v266);
				if v267 {
					(v412, v413, v414, v415, v416, v417, v418, v419, v420) = (v266, 0u32, splat64(0u64 as u64), v263, v262, v264, splat(v36 as u32), splat(v36 as u32), v265);
					'l30: loop {
						'b42: {
							v421 = any(&v412);
							if v421 {
								v430 = clt_r(splat(v413 as u32), v103);
								v431 = and_r(v412, v430);
								v432 = any(&v431);
								if v432 {
									'b54: {
										v435 = (v413 == 0u32);
										if v435 {
											v439 = bsl_r(v431, cne_r(v104, splat(4294967295u32 as u32)), splat(if v435 { u32::MAX } else { 0 }));
											v442 = v439;
											break 'b54;
										} else {
											v442 = splat(if v435 { u32::MAX } else { 0 });
											break 'b54;
										}
									}
									'b62: {
										v443 = v442;
										v444 = and_r(v431, v443);
										v445 = bic_r(v431, v443);
										v446 = bsl_r(v444, v102, splat(4294967295u32 as u32));
										v447 = any(&v445);
										if v447 {
											'b65: {
												v449 = (v413 > 0u32);
												if v449 {
													v475 = splat(if v449 { u32::MAX } else { 0 });
													break 'b65;
												} else {
													v473 = bsl_r(v445, cne_r(v104, splat(4294967295u32 as u32)), splat(if v449 { u32::MAX } else { 0 }));
													v475 = v473;
													break 'b65;
												}
											}
											v476 = orr_r(v475, v108);
											(v478, v479, v480) = (v445, 0u32, v446);
											'l69: loop {
												'b82: {
													v481 = any(&v478);
													if v481 {
														v487 = clt_r(splat(v479 as u32), v103);
														v491 = and_r(and_r(v487, ceq_r(v480, splat(4294967295u32 as u32))), v476);
														v492 = and_r(v478, v491);
														v493 = any(&v492);
														if v493 {
															'b99: {
																v496 = (v479 as u64);
																v499 = eq64(and_r(shr64(v414, (v496 as u32) % 64), splat64(1u64 as u64)), splat64(0u64 as u64));
																v500 = v499;
																v501 = and_r(v492, v500);
																v502 = any(&v501);
																if v502 {
																	v505 = i4378b9b39cf71e91(cx, fp.wrapping_add(20480), v501[0], v501[1], a0, v71[0], v71[1], v71[2], v71[3], v72[0], v72[1], v72[2], v72[3], v479);
																	v506 = { let c0: R<4> = splat64(a0 as u64); let c1: R<4> = splat64(a1 as u64); i7ac86d77139a99c4(cx, fp.wrapping_add(20480), v501[0], v501[1], c0[0], c0[1], c0[2], c0[3], c1[0], c1[1], c1[2], c1[3], a4[0], a4[1], v415[0], v415[1], v71[0], v71[1], v71[2], v71[3], v72[0], v72[1], v72[2], v72[3], v505[0], v505[1], v74[0], v74[1], v108[0], v108[1], v73[0], v73[1], v73[2], v73[3]) };
																	v507 = bsl_r(v501, v506, v499);
																	v510 = v507;
																	break 'b99;
																} else {
																	v510 = v499;
																	break 'b99;
																}
															}
															v511 = v510;
															v512 = and_r(v492, v511);
															v513 = bsl_r(v512, splat(v479 as u32), v480);
															v514 = bic_r(v492, v416);
															v515 = any(&v514);
															if v515 {
																v517 = v479.wrapping_add(1u32);
																(v478, v479, v480) = (v514, v517, v513);
																continue 'l69;
															} else {
																v483 = v513;
																break 'b82;
															}
														} else {
															v483 = v480;
															break 'b82;
														}
													} else {
														v483 = v480;
														break 'b82;
													}
												}
												v484 = bic_r(v445, v416);
												v485 = cne_r(v483, splat(4294967295u32 as u32));
												(v520, v521, v522) = (v484, 0u32, v483);
												'l92: loop {
													'b110: {
														v523 = any(&v520);
														if v523 {
															v534 = clt_r(splat(v521 as u32), v103);
															v537 = and_r(v534, ceq_r(v522, splat(4294967295u32 as u32)));
															v538 = and_r(v520, v537);
															v539 = any(&v538);
															if v539 {
																v542 = (v521 as u64);
																v546 = eq64(and_r(shr64(v414, (v542 as u32) % 64), splat64(1u64 as u64)), splat64(0u64 as u64));
																v547 = and_r(v538, v546);
																v548 = bsl_r(v547, splat(v521 as u32), v522);
																v549 = bic_r(v538, v416);
																v550 = any(&v549);
																if v550 {
																	v553 = v521.wrapping_add(1u32);
																	(v520, v521, v522) = (v549, v553, v548);
																	continue 'l92;
																} else {
																	v525 = v548;
																	break 'b110;
																}
															} else {
																v525 = v522;
																break 'b110;
															}
														} else {
															v525 = v522;
															break 'b110;
														}
													}
													v527 = and_r(cne_r(v525, splat(4294967295u32 as u32)), splat(if a7 { u32::MAX } else { 0 }));
													v530 = and_r(v527, ceq_r(v485, R([vdupq_n_u32(0); 2])));
													v531 = and_r(v484, v530);
													v532 = any(&v531);
													if v532 {
														v556 = i54eb22f8f2f28830(cx, fp.wrapping_add(20480), v531[0], v531[1], a0, v71[0], v71[1], v71[2], v71[3], v72[0], v72[1], v72[2], v72[3], v525[0], v525[1]);
														v557 = ia3bb94f268af5fdf(cx, fp.wrapping_add(20480), v531[0], v531[1], a0, v61, v556[0], v556[1], 4u32);
														v558 = ne64(v557, splat64(v77 as u64));
														v560 = and_r(v558, ne64(v557, splat64(v80 as u64)));
														v563 = and_r(v560, ne64(v557, splat64(v83 as u64)));
														v564 = and_r(v531, v563);
														v565 = any(&v564);
														if v565 {
															v568 = bsl_r(v564, splat(4294967295u32 as u32), v525);
															(v571, v572, v573) = (v564, 0u32, v568);
															'l128: loop {
																v574 = any(&v571);
																if v574 {
																	'b146: {
																		v576 = (v572 < 64u32);
																		if v576 {
																			v580 = bsl_r(v571, ceq_r(v573, splat(4294967295u32 as u32)), splat(if v576 { u32::MAX } else { 0 }));
																			v583 = v580;
																			break 'b146;
																		} else {
																			v583 = splat(if v576 { u32::MAX } else { 0 });
																			break 'b146;
																		}
																	}
																	v584 = v583;
																	v585 = and_r(v571, v584);
																	v586 = any(&v585);
																	if v586 {
																		'b163: {
																			v588 = add_r(a6, splat(v572 as u32));
																			v591 = ld_u8((0u64.wrapping_add((a5 as u64))) as *const u8, ix_on(v585, v588), 1);
																			v592 = v591;
																			v593 = clt_r(v592, v103);
																			v594 = v593;
																			v595 = and_r(v585, v594);
																			v596 = bic_r(v585, v594);
																			v597 = any(&v595);
																			if v597 {
																				v600 = i54eb22f8f2f28830(cx, fp.wrapping_add(20480), v595[0], v595[1], a0, v71[0], v71[1], v71[2], v71[3], v72[0], v72[1], v72[2], v72[3], v592[0], v592[1]);
																				v601 = ia3bb94f268af5fdf(cx, fp.wrapping_add(20480), v595[0], v595[1], a0, v61, v600[0], v600[1], 4u32);
																				v604 = v601;
																				break 'b163;
																			} else {
																				v604 = splat64(v42 as u64);
																				break 'b163;
																			}
																		}
																		v605 = bsl_w(v596, splat64(v77 as u64), v604);
																		v610 = and_r(v593, eq64(and_r(shrv64(v414, and_r(lo::<2, 4>(cat_w(v591, R([vdupq_n_u32(0); 2]))), splat(63))), splat64(1u64 as u64)), splat64(0u64 as u64)));
																		v612 = and_r(v610, ne64(v605, splat64(v77 as u64)));
																		v614 = and_r(v612, ne64(v605, splat64(v80 as u64)));
																		v617 = and_r(v614, ne64(v605, splat64(v83 as u64)));
																		v618 = and_r(v585, v617);
																		v619 = bsl_r(v618, v592, v573);
																		v620 = bic_r(v585, v416);
																		v621 = any(&v620);
																		if v621 {
																			v623 = v572.wrapping_add(1u32);
																			(v571, v572, v573) = (v620, v623, v619);
																			continue 'l128;
																		} else {
																			v452 = v619;
																			break 'b62;
																		}
																	} else {
																		v452 = v573;
																		break 'b62;
																	}
																} else {
																	v452 = v573;
																	break 'b62;
																}
															}
														} else {
															v452 = v525;
															break 'b62;
														}
													} else {
														v452 = v525;
														break 'b62;
													}
												}
											}
										} else {
											v452 = v446;
											break 'b62;
										}
									}
									'b70: {
										v456 = bsl_w(v431, orr_r(v414, shlv64(splat64(1u64 as u64), and_r(lo::<2, 4>(cat_w(v452, R([vdupq_n_u32(0); 2]))), splat(63)))), v414);
										v457 = i54eb22f8f2f28830(cx, fp.wrapping_add(20480), v431[0], v431[1], a0, v71[0], v71[1], v71[2], v71[3], v72[0], v72[1], v72[2], v72[3], v452[0], v452[1]);
										v458 = fla((fp as u64).wrapping_add(13824), 8);
										v459 = { let c0: R<2> = splat(v61 as u32); let c1: R<2> = splat(2u32 as u32); i25466ebc2c50bb89(cx, fp.wrapping_add(28160), v431[0], v431[1], a0, c0[0], c0[1], v457[0], v457[1], c1[0], c1[1]) };
										stj_u64(v431, v459, |j| (((fp as u64).wrapping_add(13824)).wrapping_add(j as u64 * 8)) as *mut u8);
										v461 = { let c0: R<2> = splat(v61 as u32); let c1: R<2> = splat(3u32 as u32); i25466ebc2c50bb89(cx, fp.wrapping_add(28160), v431[0], v431[1], a0, c0[0], c0[1], v457[0], v457[1], c1[0], c1[1]) };
										v462 = ia3bb94f268af5fdf(cx, fp.wrapping_add(20480), v431[0], v431[1], a0, v61, v457[0], v457[1], 4u32);
										v463 = ia3bb94f268af5fdf(cx, fp.wrapping_add(20480), v431[0], v431[1], a0, v61, v457[0], v457[1], 5u32);
										v464 = ld64n((fp as u64).wrapping_add(13824) as u64);
										v465 = if17e25b8f50d82e8(cx, fp.wrapping_add(20480), v431[0], v431[1], a0, v71[0], v71[1], v71[2], v71[3], v72[0], v72[1], v72[2], v72[3], v464[0], v464[1], v464[2], v464[3], v461[0], v461[1], v461[2], v461[3]);
										v467 = eq64(v462, splat64(v83 as u64));
										v468 = and_r(v431, v467);
										v469 = any(&v468);
										if v469 {
											v626 = fla((fp as u64).wrapping_add(15104), 4);
											v1481 = (fp as u64).wrapping_add(15104);
											{ let v = v415; { let o: R<2> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(15104)).wrapping_add(0) as *const u32).add(4 * r)))); let w: R<2> = bsl_r(v468, v, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(15104)).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } }
											v628 = { let c0: R<4> = splat64(a0 as u64); let c1: R<4> = splat64(a1 as u64); i3d6747c6e264b5ad(cx, fp.wrapping_add(20480), v468[0], v468[1], c0[0], c0[1], c0[2], c0[3], c1[0], c1[1], c1[2], c1[3], a4[0], a4[1], v415[0], v415[1], v71[0], v71[1], v71[2], v71[3], v72[0], v72[1], v72[2], v72[3], v457[0], v457[1], v1480, v1481) };
											v630 = cne_r(v628, splat(0u32 as u32));
											v631 = and_r(v468, v630);
											v632 = bsl_r(v631, v628, v417);
											v633 = orr_r(v416, v631);
											v634 = bic_r(v468, v633);
											v635 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((fp as u64).wrapping_add(15104)).wrapping_add(0) as *const u32).add(4 * r))));
											v636 = bsl_r(v634, v635, v415);
											(v639, v640, v641, v642) = (v634, v633, v636, v632);
											break 'b70;
										} else {
											(v639, v640, v641, v642) = (v34, v416, v415, v417);
											break 'b70;
										}
									}
									'b85: {
										v643 = bic_r(v431, v639);
										v644 = bic_r(v643, v640);
										v645 = any(&v644);
										if v645 {
											'b93: {
												if v435 {
													v659 = bsl_r(v644, cne_r(v104, splat(4294967295u32 as u32)), splat(if v435 { u32::MAX } else { 0 }));
													v662 = v659;
													break 'b93;
												} else {
													v662 = splat(if v435 { u32::MAX } else { 0 });
													break 'b93;
												}
											}
											v663 = ceq_r(v104, splat(4294967295u32 as u32));
											v664 = eq64(v462, splat64(v77 as u64));
											v666 = orr_r(v663, v664);
											v667 = bic_r(v644, v666);
											v668 = v662;
											v669 = bic_r(v667, v668);
											v671 = clt_r(v452, v102);
											v672 = bic_r(v669, v671);
											v675 = bsl_r(v667, bsl_r(v669, bsl_r(v672, splat(3u32 as u32), splat(4u32 as u32)), splat(2u32 as u32)), splat(0u32 as u32));
											(v677, v678, v679, v680, v681, v682, v683) = (v644, 0u32, v642, v640, splat(if false { u32::MAX } else { 0 }), splat(if false { u32::MAX } else { 0 }), v418);
											'l102: loop {
												'b121: {
													v684 = any(&v677);
													if v684 {
														v695 = clt_r(splat(v678 as u32), v465);
														v696 = and_r(v677, v695);
														v697 = any(&v696);
														if v697 {
															'b131: {
																v700 = ld64n((fp as u64).wrapping_add(13824) as u64);
																v702 = { let c0: R<4> = splat64(((v678 as i64)) as u64); i52be1098a233989d(cx, fp.wrapping_add(20480), v696[0], v696[1], a0, v71[0], v71[1], v71[2], v71[3], v72[0], v72[1], v72[2], v72[3], v700[0], v700[1], v700[2], v700[3], v461[0], v461[1], v461[2], v461[3], c0[0], c0[1], c0[2], c0[3]) };
																v704 = ceq_r(v702, splat(4294967295u32 as u32));
																v705 = and_r(v696, v704);
																v706 = bsl_r(v705, splat(8u32 as u32), v679);
																v707 = orr_r(v680, v705);
																v708 = bic_r(v696, v707);
																v709 = any(&v708);
																if v709 {
																	v712 = cat_w(v702, R([vdupq_n_u32(0); 2]));
																	v713 = fla((fp as u64).wrapping_add(16640), 8);
																	v714 = { let c0: R<4> = splat64(a0 as u64); i4c0b385e41f55e93(cx, fp.wrapping_add(20480), v708[0], v708[1], c0[0], c0[1], c0[2], c0[3], v71[0], v71[1], v71[2], v71[3], v712[0], v712[1], v712[2], v712[3], v713[0], v713[1], v713[2], v713[3]) };
																	v716 = ceq_r(v714, splat(0u32 as u32));
																	v717 = and_r(v708, v716);
																	v718 = bsl_r(v717, splat(8u32 as u32), v706);
																	v719 = orr_r(v707, v717);
																	v720 = bic_r(v708, v719);
																	v721 = any(&v720);
																	if v721 {
																		'b143: {
																			v731 = ceq_r(v714, splat(1u32 as u32));
																			v732 = v731;
																			v733 = and_r(v720, v732);
																			v734 = any(&v733);
																			if v734 {
																				v737 = ld64n((fp as u64).wrapping_add(16640) as u64);
																				v738 = { let c0: R<4> = splat64(a1 as u64); ibbca0afe255ad777(cx, fp.wrapping_add(20480), v733[0], v733[1], c0[0], c0[1], c0[2], c0[3], a4[0], a4[1], v641[0], v641[1], v737[0], v737[1], v737[2], v737[3]) };
																				v740 = bsl_r(v733, ceq_r(v738, splat(4294967295u32 as u32)), v731);
																				v743 = v740;
																				break 'b143;
																			} else {
																				v743 = v731;
																				break 'b143;
																			}
																		}
																		v744 = v743;
																		v745 = and_r(v720, v744);
																		v746 = bsl_r(v745, splat(if true { u32::MAX } else { 0 }), v681);
																		v748 = ceq_r(v714, splat(6u32 as u32));
																		v749 = and_r(v720, v748);
																		v750 = bsl_r(v749, splat(if true { u32::MAX } else { 0 }), v682);
																		(v724, v725, v726, v727) = (v719, v718, v746, v750);
																		break 'b131;
																	} else {
																		(v724, v725, v726, v727) = (v719, v718, v681, v682);
																		break 'b131;
																	}
																} else {
																	(v724, v725, v726, v727) = (v707, v706, v681, v682);
																	break 'b131;
																}
															}
															v728 = bic_r(v696, v724);
															v729 = any(&v728);
															if v729 {
																v752 = v678.wrapping_add(1u32);
																(v677, v678, v679, v680, v681, v682, v683) = (v728, v752, v725, v724, v726, v727, v702);
																continue 'l102;
															} else {
																(v686, v687, v688, v689, v690) = (v724, v725, v726, v727, v702);
																break 'b121;
															}
														} else {
															(v686, v687, v688, v689, v690) = (v680, v679, v681, v682, v683);
															break 'b121;
														}
													} else {
														(v686, v687, v688, v689, v690) = (v680, v679, v681, v682, v683);
														break 'b121;
													}
												}
												v691 = bic_r(v644, v686);
												v692 = any(&v691);
												if v692 {
													'b140: {
														v755 = v664;
														v756 = bic_r(v691, v755);
														v757 = any(&v756);
														if v757 {
															v760 = i89c520f2b19b165a(cx, fp.wrapping_add(20480), v756[0], v756[1], a1, v463[0], v463[1], v463[2], v463[3], v465[0], v465[1]);
															v761 = bsl_r(v756, v760, splat(4294967295u32 as u32));
															v764 = v761;
															break 'b140;
														} else {
															v764 = splat(4294967295u32 as u32);
															break 'b140;
														}
													}
													'b148: {
														v765 = and_r(v691, v755);
														v766 = any(&v765);
														if v766 {
															(v775, v776, v777) = (v765, 0u32, splat(4294967295u32 as u32));
															'l147: loop {
																'b159: {
																	v778 = any(&v775);
																	if v778 {
																		'b164: {
																			v799 = (v776 < 6u32);
																			if v799 {
																				v803 = bsl_r(v775, ceq_r(v777, splat(4294967295u32 as u32)), splat(if v799 { u32::MAX } else { 0 }));
																				v806 = v803;
																				break 'b164;
																			} else {
																				v806 = splat(if v799 { u32::MAX } else { 0 });
																				break 'b164;
																			}
																		}
																		v807 = v806;
																		v808 = and_r(v775, v807);
																		v809 = any(&v808);
																		if v809 {
																			'b186: {
																				v815 = a1.wrapping_add(((320u32.wrapping_add(4u32.wrapping_mul(7u32.wrapping_add(v776))) as u64)));
																				v816 = (((v815 as u64)) as *const u32).read_unaligned();
																				v818 = (((v816 as i64)) != (0i64 as i64));
																				if v818 {
																					v821 = (((v815 as u64)) as *const u32).read_unaligned();
																					v824 = bsl_r(v808, eq64(splat64(((v821 as i64)) as u64), v463), splat(if v818 { u32::MAX } else { 0 }));
																					v827 = v824;
																					break 'b186;
																				} else {
																					v827 = splat(if v818 { u32::MAX } else { 0 });
																					break 'b186;
																				}
																			}
																			v828 = v827;
																			v829 = and_r(v808, v828);
																			v830 = bsl_r(v829, splat(v776 as u32), v777);
																			v831 = bic_r(v808, v686);
																			v832 = any(&v831);
																			if v832 {
																				v834 = v776.wrapping_add(1u32);
																				(v775, v776, v777) = (v831, v834, v830);
																				continue 'l147;
																			} else {
																				v780 = v830;
																				break 'b159;
																			}
																		} else {
																			v780 = v777;
																			break 'b159;
																		}
																	} else {
																		v780 = v777;
																		break 'b159;
																	}
																}
																v781 = bic_r(v765, v686);
																v783 = ceq_r(v780, splat(4294967295u32 as u32));
																v784 = and_r(v781, v783);
																v785 = bsl_r(v784, splat(7u32 as u32), v687);
																v786 = orr_r(v686, v784);
																v787 = bic_r(v781, v639);
																v788 = bic_r(v787, v786);
																v790 = orr_r(v688, v689);
																v791 = and_r(v788, v790);
																v792 = bsl_r(v791, splat(5u32 as u32), v785);
																v793 = orr_r(v786, v791);
																v794 = bic_r(v788, v639);
																v795 = bic_r(v794, v793);
																v796 = bsl_r(v795, splat(5u32 as u32), v690);
																v797 = bsl_r(v795, v780, v419);
																(v770, v771, v772, v773) = (v792, v793, v796, v797);
																break 'b148;
															}
														} else {
															(v770, v771, v772, v773) = (v687, v686, v690, v419);
															break 'b148;
														}
													}
													'b162: {
														if v757 {
															v838 = eq64(v462, splat64(v80 as u64));
															v839 = and_r(v756, v838);
															v840 = bic_r(v756, v838);
															v843 = and_r(ceq_r(v662, R([vdupq_n_u32(0); 2])), v688);
															v844 = and_r(v839, v843);
															v845 = bsl_r(v844, splat(4u32 as u32), v770);
															v846 = orr_r(v771, v844);
															v847 = bic_r(v839, v639);
															v848 = bic_r(v847, v846);
															v849 = bic_r(v848, v668);
															v851 = bsl_r(v848, bsl_r(v849, splat(4u32 as u32), splat(1u32 as u32)), v772);
															v853 = ceq_r(v764, splat(4294967295u32 as u32));
															v854 = bic_r(v848, v853);
															v856 = bsl_r(v848, bsl_r(v854, v764, splat(255u32 as u32)), v773);
															v857 = bsl_r(v848, splat(1u32 as u32), splat(0u32 as u32));
															v858 = any(&v840);
															if v858 {
																'b175: {
																	v870 = and_r(v689, v105);
																	v873 = orr_r(v688, and_r(v870, ceq_r(v108, R([vdupq_n_u32(0); 2]))));
																	v874 = v873;
																	v875 = bic_r(v840, v874);
																	v876 = any(&v875);
																	if v876 {
																		'b182: {
																			v879 = v105;
																			v880 = and_r(v875, v879);
																			v881 = any(&v880);
																			if v881 {
																				'b187: {
																					v898 = eq64(v463, v73);
																					v899 = v898;
																					v900 = bic_r(v880, v899);
																					v901 = any(&v900);
																					if v901 {
																						v907 = { let c0: R<4> = splat64(a0 as u64); iace7c9274bf95fb7(cx, fp.wrapping_add(20480), v900[0], v900[1], c0[0], c0[1], c0[2], c0[3], v463[0], v463[1], v463[2], v463[3]) };
																						v908 = bsl_r(v900, v907, v898);
																						v911 = v908;
																						break 'b187;
																					} else {
																						v911 = v898;
																						break 'b187;
																					}
																				}
																				v912 = bsl_r(v880, v911, v105);
																				v904 = v912;
																				break 'b182;
																			} else {
																				v904 = v105;
																				break 'b182;
																			}
																		}
																		v905 = bsl_r(v875, v904, v873);
																		v884 = v905;
																		break 'b175;
																	} else {
																		v884 = v873;
																		break 'b175;
																	}
																}
																v887 = orr_r(v662, and_r(v884, v420));
																v888 = bic_r(v840, v887);
																v889 = v884;
																v890 = bic_r(v888, v889);
																v893 = bsl_r(v840, bsl_r(v888, bsl_r(v890, splat(3u32 as u32), splat(2u32 as u32)), splat(1u32 as u32)), v851);
																v894 = bic_r(v840, v853);
																v896 = bsl_r(v840, bsl_r(v894, v764, splat(255u32 as u32)), v856);
																(v861, v862, v863, v864, v865) = (v846, v893, v896, v857, v845);
																break 'b162;
															} else {
																(v861, v862, v863, v864, v865) = (v846, v851, v856, v857, v845);
																break 'b162;
															}
														} else {
															(v861, v862, v863, v864, v865) = (v771, v772, v773, splat(0u32 as u32), v770);
															break 'b162;
														}
													}
													v866 = bic_r(v691, v639);
													v867 = bic_r(v866, v861);
													v868 = any(&v867);
													if v868 {
														'b185: {
															v914 = ceq_r(v862, splat(1u32 as u32));
															v917 = orr_r(v914, ceq_r(v862, splat(2u32 as u32)));
															v918 = and_r(v867, v917);
															v919 = any(&v918);
															if v919 {
																'b188: {
																	v923 = ceq_r(v764, splat(4294967295u32 as u32));
																	v924 = bic_r(v918, v923);
																	v925 = any(&v924);
																	if v925 {
																		v981 = ceq_r(v764, splat(2u32 as u32));
																		v982 = bic_r(v924, v981);
																		v984 = ceq_r(v764, splat(3u32 as u32));
																		v985 = bic_r(v982, v984);
																		v987 = ceq_r(v764, splat(6u32 as u32));
																		v988 = bic_r(v985, v987);
																		v992 = bsl_r(v924, bsl_r(v982, bsl_r(v985, bsl_r(v988, splat(1u32 as u32), splat(4294967295u32 as u32)), splat(2u32 as u32)), splat(3u32 as u32)), splat(4294967295u32 as u32));
																		v995 = v992;
																		break 'b188;
																	} else {
																		v995 = splat(4294967295u32 as u32);
																		break 'b188;
																	}
																}
																'b198: {
																	v997 = cne_r(v995, splat(4294967295u32 as u32));
																	v998 = and_r(v918, v997);
																	v999 = any(&v998);
																	if v999 {
																		'b202: {
																			v1001 = ld64n((fp as u64).wrapping_add(13824) as u64);
																			v1003 = { let c0: R<4> = cat_w(v995, R([vdupq_n_u32(0); 2])); i52be1098a233989d(cx, fp.wrapping_add(20480), v998[0], v998[1], a0, v71[0], v71[1], v71[2], v71[3], v72[0], v72[1], v72[2], v72[3], v1001[0], v1001[1], v1001[2], v1001[3], v461[0], v461[1], v461[2], v461[3], c0[0], c0[1], c0[2], c0[3]) };
																			v1004 = cne_r(v1003, splat(4294967295u32 as u32));
																			v1005 = v1004;
																			v1006 = and_r(v998, v1005);
																			v1007 = any(&v1006);
																			if v1007 {
																				v1017 = cat_w(v1003, R([vdupq_n_u32(0); 2]));
																				v1018 = fla((fp as u64).wrapping_add(18432), 8);
																				v1019 = { let c0: R<4> = splat64(a0 as u64); i4c0b385e41f55e93(cx, fp.wrapping_add(20480), v1006[0], v1006[1], c0[0], c0[1], c0[2], c0[3], v71[0], v71[1], v71[2], v71[3], v1017[0], v1017[1], v1017[2], v1017[3], v1018[0], v1018[1], v1018[2], v1018[3]) };
																				v1021 = bsl_r(v1006, ceq_r(v1019, splat(1u32 as u32)), v1004);
																				v1024 = v1021;
																				break 'b202;
																			} else {
																				v1024 = v1004;
																				break 'b202;
																			}
																		}
																		v1025 = v1024;
																		v1026 = and_r(v998, v1025);
																		v1027 = any(&v1026);
																		if v1027 {
																			v1029 = fla((fp as u64).wrapping_add(18432), 8);
																			v1030 = ld64n((fp as u64).wrapping_add(18432) as u64);
																			v1031 = { let c0: R<4> = splat64(a1 as u64); ibbca0afe255ad777(cx, fp.wrapping_add(20480), v1026[0], v1026[1], c0[0], c0[1], c0[2], c0[3], a4[0], a4[1], v641[0], v641[1], v1030[0], v1030[1], v1030[2], v1030[3]) };
																			v1033 = cne_r(v1031, splat(4294967295u32 as u32));
																			v1034 = and_r(v1026, v1033);
																			v1035 = any(&v1034);
																			if v1035 {
																				'b223: {
																					v1040 = add_r(a4, mul_r(splat(4u32 as u32), add_r(v1031, splat(1u32 as u32))));
																					v1043 = ld_u32((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v1034, v1040), 1);
																					v1045 = and_r(R(core::array::from_fn(|r| vshlq_u32(v1043.0[r], vdupq_n_s32(-(((8u32 as u32) % 32) as i32))))), splat(255u32 as u32));
																					v1046 = clt_r(v1045, splat(6u32 as u32));
																					v1047 = v1046;
																					v1048 = and_r(v1034, v1047);
																					v1049 = any(&v1048);
																					if v1049 {
																						v1053 = and_r(R(core::array::from_fn(|r| vshlq_u32(v1043.0[r], vdupq_n_s32(-(((16u32 as u32) % 32) as i32))))), splat(255u32 as u32));
																						v1055 = ceq_r(v1045, splat(2u32 as u32));
																						v1056 = bic_r(v1048, v1055);
																						v1058 = ceq_r(v1045, splat(3u32 as u32));
																						v1059 = bic_r(v1056, v1058);
																						v1061 = ceq_r(v1045, splat(6u32 as u32));
																						v1062 = bic_r(v1059, v1061);
																						v1067 = bsl_r(v1048, ceq_r(v1053, bsl_r(v1056, bsl_r(v1059, bsl_r(v1062, splat(1u32 as u32), splat(4294967295u32 as u32)), splat(2u32 as u32)), splat(3u32 as u32))), v1046);
																						v1070 = v1067;
																						break 'b223;
																					} else {
																						v1070 = v1046;
																						break 'b223;
																					}
																				}
																				v1071 = v1070;
																				v1072 = and_r(v1034, v1071);
																				v1073 = bsl_r(v1072, v1043, splat(4294967295u32 as u32));
																				v1010 = v1073;
																				break 'b198;
																			} else {
																				v1010 = splat(4294967295u32 as u32);
																				break 'b198;
																			}
																		} else {
																			v1010 = splat(4294967295u32 as u32);
																			break 'b198;
																		}
																	} else {
																		v1010 = splat(4294967295u32 as u32);
																		break 'b198;
																	}
																}
																'b209: {
																	v1012 = cne_r(v1010, splat(4294967295u32 as u32));
																	v1013 = and_r(v918, v1012);
																	v1014 = bic_r(v918, v1012);
																	v1015 = any(&v1013);
																	if v1015 {
																		v1076 = bsl_r(v1013, and_r(v1010, splat(255u32 as u32)), splat(255u32 as u32));
																		v1079 = v1076;
																		break 'b209;
																	} else {
																		v1079 = splat(255u32 as u32);
																		break 'b209;
																	}
																}
																v1084 = orr_r(ceq_r(and_r(v74, ceq_r(v764, splat(6u32 as u32))), R([vdupq_n_u32(0); 2])), v662);
																v1085 = and_r(v1014, v1084);
																v1086 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((fp as u64).wrapping_add(12288)).wrapping_add(0) as *const u32).add(4 * r))));
																v1087 = bsl_r(v1085, v1086, splat(4294967295u32 as u32));
																v1088 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((fp as u64).wrapping_add(12288)).wrapping_add(0) as *const u32).add(4 * r))));
																v1089 = bsl_r(v1085, v1088, v1079);
																v1090 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((fp as u64).wrapping_add(12288)).wrapping_add(0) as *const u32).add(4 * r))));
																{ let v = add_r(v1090, splat(1u32 as u32)); { let o: R<2> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(12288)).wrapping_add(0) as *const u32).add(4 * r)))); let w: R<2> = bsl_r(v1085, v, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(12288)).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } }
																(v928, v929) = (v1087, v1089);
																break 'b185;
															} else {
																(v928, v929) = (splat(4294967295u32 as u32), splat(255u32 as u32));
																break 'b185;
															}
														}
														v931 = add_r(a4, mul_r(splat(4u32 as u32), v641));
														{ let i = words2(v931); stj_u32(v867, v862, |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
														v937 = add_r(a4, mul_r(splat(4u32 as u32), add_r(v641, splat(1u32 as u32))));
														v939 = add64(splat64(a1 as u64), cat_w(v937, R([vdupq_n_u32(0); 2])));
														{ let i = words2(v937); stj_u32(v867, (lo::<2, 4>(v463)), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
														v944 = add_r(a4, mul_r(splat(4u32 as u32), add_r(v641, splat(2u32 as u32))));
														{ let i = words2(v944); stj_u32(v867, v465, |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
														v950 = add_r(a4, mul_r(splat(4u32 as u32), add_r(v641, splat(3u32 as u32))));
														v952 = add64(splat64(a1 as u64), cat_w(v950, R([vdupq_n_u32(0); 2])));
														v954 = orr_r(v863, R(core::array::from_fn(|r| vshlq_u32(v675.0[r], vdupq_n_s32((((8u32 as u32) % 32) as i32))))));
														{ let i = words2(v950); stj_u32(v867, orr_r(v954, R(core::array::from_fn(|r| vshlq_u32(v864.0[r], vdupq_n_s32((((16u32 as u32) % 32) as i32)))))), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
														v960 = add_r(a4, mul_r(splat(4u32 as u32), add_r(v641, splat(4u32 as u32))));
														v962 = add64(splat64(a1 as u64), cat_w(v960, R([vdupq_n_u32(0); 2])));
														v963 = ld64n((fp as u64).wrapping_add(13824) as u64);
														{ let i = words2(v960); stj_u32(v867, (lo::<2, 4>(v963)), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
														v968 = add_r(a4, mul_r(splat(4u32 as u32), add_r(v641, splat(5u32 as u32))));
														v970 = add64(splat64(a1 as u64), cat_w(v968, R([vdupq_n_u32(0); 2])));
														{ let i = words2(v968); stj_u32(v867, (lo::<2, 4>(v461)), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
														v975 = add_r(a4, mul_r(splat(4u32 as u32), add_r(v641, splat(6u32 as u32))));
														{ let i = words2(v975); stj_u32(v867, v928, |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
														(v1094, v1095, v1096) = (v867, 0u32, splat(0u32 as u32));
														'l189: loop {
															'b201: {
																v1097 = any(&v1094);
																if v1097 {
																	v1116 = clt_r(splat(v1095 as u32), v465);
																	v1117 = and_r(v1094, v1116);
																	v1118 = any(&v1117);
																	if v1118 {
																		'b212: {
																			v1121 = ld64n((fp as u64).wrapping_add(13824) as u64);
																			v1123 = { let c0: R<4> = splat64(((v1095 as i64)) as u64); i52be1098a233989d(cx, fp.wrapping_add(20480), v1117[0], v1117[1], a0, v71[0], v71[1], v71[2], v71[3], v72[0], v72[1], v72[2], v72[3], v1121[0], v1121[1], v1121[2], v1121[3], v461[0], v461[1], v461[2], v461[3], c0[0], c0[1], c0[2], c0[3]) };
																			v1124 = cat_w(v1123, R([vdupq_n_u32(0); 2]));
																			v1125 = fla((fp as u64).wrapping_add(18432), 8);
																			v1126 = { let c0: R<4> = splat64(a0 as u64); i4c0b385e41f55e93(cx, fp.wrapping_add(20480), v1117[0], v1117[1], c0[0], c0[1], c0[2], c0[3], v71[0], v71[1], v71[2], v71[3], v1124[0], v1124[1], v1124[2], v1124[3], v1125[0], v1125[1], v1125[2], v1125[3]) };
																			v1127 = add_r(v641, splat(8u32 as u32));
																			v1129 = add_r(v1127, splat(4u32.wrapping_mul(v1095) as u32));
																			v1131 = add_r(a4, mul_r(splat(4u32 as u32), v1129));
																			v1133 = add64(splat64(a1 as u64), cat_w(v1131, R([vdupq_n_u32(0); 2])));
																			{ let i = words2(v1131); stj_u32(v1117, splat(0u32 as u32), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																			v1136 = ceq_r(v1126, splat(1u32 as u32));
																			v1137 = and_r(v1117, v1136);
																			v1138 = any(&v1137);
																			if v1138 {
																				v1141 = ld64n((fp as u64).wrapping_add(18432) as u64);
																				v1142 = { let c0: R<4> = splat64(a1 as u64); ibbca0afe255ad777(cx, fp.wrapping_add(20480), v1137[0], v1137[1], c0[0], c0[1], c0[2], c0[3], a4[0], a4[1], v1129[0], v1129[1], v1141[0], v1141[1], v1141[2], v1141[3]) };
																				v1143 = cne_r(v1142, splat(4294967295u32 as u32));
																				v1146 = and_r(v1143, cge_r(v1142, v641));
																				v1147 = and_r(v1137, v1146);
																				v1148 = bic_r(v1137, v1146);
																				v1149 = bsl_r(v1147, splat(3u32 as u32), v1126);
																				v1152 = add_r(a4, mul_r(splat(4u32 as u32), add_r(v1142, splat(1u32 as u32))));
																				v1154 = add64(splat64(a1 as u64), cat_w(v1152, R([vdupq_n_u32(0); 2])));
																				v1155 = ld_u32(base_on(&v1147, 0u64.wrapping_add((a1 as u64))), ix_on(v1147, v1152), 1);
																				v1156 = bsl_r(v1147, v1155, splat(0u32 as u32));
																				v1157 = any(&v1148);
																				if v1157 {
																					v1200 = v1143;
																					v1201 = and_r(v1148, v1200);
																					v1202 = bic_r(v1148, v1200);
																					v1203 = bsl_r(v1201, splat(2u32 as u32), v1149);
																					v1204 = ld_u32(base_on(&v1201, 0u64.wrapping_add((a1 as u64))), ix_on(v1201, v1152), 1);
																					v1205 = bsl_r(v1201, v1204, v1156);
																					v1206 = any(&v1202);
																					if v1206 {
																						'b224: {
																							v1210 = and_r(v74, cne_r(v764, splat(4294967295u32 as u32)));
																							v1213 = and_r(v1210, splat(if ((v1095 == 0u32)) { u32::MAX } else { 0 }));
																							v1214 = and_r(v1202, v1213);
																							v1215 = bic_r(v1202, v1213);
																							v1216 = any(&v1214);
																							if v1216 {
																								v1219 = bsl_r(v1214, splat(65535u32 as u32), v1205);
																								v1222 = v1219;
																								break 'b224;
																							} else {
																								v1222 = v1205;
																								break 'b224;
																							}
																						}
																						v1223 = any(&v1215);
																						if v1223 {
																							v1226 = ceq_r(v764, splat(4294967295u32 as u32));
																							v1227 = bic_r(v1215, v1226);
																							v1230 = orr_r(v929, R(core::array::from_fn(|r| vshlq_u32(bsl_r(v1227, v764, splat(254u32 as u32)).0[r], vdupq_n_s32((((8u32 as u32) % 32) as i32))))));
																							v1233 = bsl_r(v1215, orr_r(v1230, splat(v1095.wrapping_shl(16u32 as u32) as u32)), v1222);
																							(v1160, v1161) = (v1203, v1233);
																							break 'b212;
																						} else {
																							(v1160, v1161) = (v1203, v1222);
																							break 'b212;
																						}
																					} else {
																						(v1160, v1161) = (v1203, v1205);
																						break 'b212;
																					}
																				} else {
																					(v1160, v1161) = (v1149, v1156);
																					break 'b212;
																				}
																			} else {
																				(v1160, v1161) = (v1126, splat(0u32 as u32));
																				break 'b212;
																			}
																		}
																		v1162 = ceq_r(v1160, splat(2u32 as u32));
																		v1164 = orr_r(v1162, ceq_r(v1160, splat(4u32 as u32)));
																		v1167 = orr_r(v1164, ceq_r(v1160, splat(5u32 as u32)));
																		v1168 = and_r(v1117, v1167);
																		v1171 = bsl_r(v1168, orr_r(v1096, splat(1u32.wrapping_shl(v1095 as u32) as u32)), v1096);
																		{ let i = words2(v1131); stj_u32(v1117, v1160, |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																		v1175 = add_r(a4, mul_r(splat(4u32 as u32), add_r(v1129, splat(1u32 as u32))));
																		{ let i = words2(v1175); stj_u32(v1117, v1161, |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																		v1181 = add_r(a4, mul_r(splat(4u32 as u32), add_r(v1129, splat(2u32 as u32))));
																		v1183 = add64(splat64(a1 as u64), cat_w(v1181, R([vdupq_n_u32(0); 2])));
																		v1184 = ld64n((fp as u64).wrapping_add(18432) as u64);
																		{ let i = words2(v1181); stj_u32(v1117, (lo::<2, 4>(v1184)), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																		v1189 = add_r(a4, mul_r(splat(4u32 as u32), add_r(v1129, splat(3u32 as u32))));
																		v1191 = add64(splat64(a1 as u64), cat_w(v1189, R([vdupq_n_u32(0); 2])));
																		v1192 = ld64n((fp as u64).wrapping_add(18432) as u64);
																		{ let i = words2(v1189); stj_u32(v1117, (lo::<2, 4>(shr64(v1192, (32u64 as u32) % 64))), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																		v1197 = bic_r(v1117, v861);
																		v1198 = any(&v1197);
																		if v1198 {
																			v1236 = v1095.wrapping_add(1u32);
																			(v1094, v1095, v1096) = (v1197, v1236, v1171);
																			continue 'l189;
																		} else {
																			v1099 = v1171;
																			break 'b201;
																		}
																	} else {
																		v1099 = v1096;
																		break 'b201;
																	}
																} else {
																	v1099 = v1096;
																	break 'b201;
																}
															}
															v1102 = add_r(a4, mul_r(splat(4u32 as u32), add_r(v641, splat(7u32 as u32))));
															{ let i = words2(v1102); stj_u32(v867, v1099, |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
															v1109 = bsl_r(v867, add_r(v641, add_r(splat(8u32 as u32), mul_r(splat(4u32 as u32), v465))), v641);
															v1111 = ne64(v462, splat64(v77 as u64));
															v1112 = and_r(v867, v1111);
															v1113 = bsl_r(v1112, splat(if false { u32::MAX } else { 0 }), v420);
															(v649, v650, v651, v652, v653, v654) = (v861, v1109, v865, v862, v863, v1113);
															break 'b85;
														}
													} else {
														(v649, v650, v651, v652, v653, v654) = (v861, v641, v865, v862, v863, v420);
														break 'b85;
													}
												} else {
													(v649, v650, v651, v652, v653, v654) = (v686, v641, v687, v690, v419, v420);
													break 'b85;
												}
											}
										} else {
											(v649, v650, v651, v652, v653, v654) = (v640, v641, v642, v418, v419, v420);
											break 'b85;
										}
									}
									v655 = bic_r(v431, v649);
									v656 = any(&v655);
									if v656 {
										v1239 = v413.wrapping_add(1u32);
										(v412, v413, v414, v415, v416, v417, v418, v419, v420) = (v655, v1239, v456, v650, v649, v651, v652, v653, v654);
										continue 'l30;
									} else {
										(v423, v424, v425) = (v649, v650, v651);
										break 'b42;
									}
								} else {
									(v423, v424, v425) = (v416, v415, v417);
									break 'b42;
								}
							} else {
								(v423, v424, v425) = (v416, v415, v417);
								break 'b42;
							}
						}
						v426 = bic_r(v266, v423);
						v427 = any(&v426);
						if v427 {
							'b59: {
								v1242 = and_r(v426, v184);
								v1243 = any(&v1242);
								if v1243 {
									v1247 = add_r(a4, mul_r(splat(4u32 as u32), v424));
									stg_u32_o((0u64.wrapping_add((a1 as u64))) as *mut u8, v1247, 1, v1242, splat(8u32 as u32));
									v1253 = add_r(a4, mul_r(splat(4u32 as u32), add_r(v424, splat(1u32 as u32))));
									stg_u32_o((0u64.wrapping_add((a1 as u64))) as *mut u8, v1253, 1, v1242, v124);
									v1259 = add_r(a4, mul_r(splat(4u32 as u32), add_r(v424, splat(2u32 as u32))));
									stg_u32_o((0u64.wrapping_add((a1 as u64))) as *mut u8, v1259, 1, v1242, splat(0u32 as u32));
									v1265 = add_r(a4, mul_r(splat(4u32 as u32), add_r(v424, splat(3u32 as u32))));
									stg_u32_o((0u64.wrapping_add((a1 as u64))) as *mut u8, v1265, 1, v1242, splat(255u32 as u32));
									v1271 = add_r(a4, mul_r(splat(4u32 as u32), add_r(v424, splat(4u32 as u32))));
									stg_u32_o((0u64.wrapping_add((a1 as u64))) as *mut u8, v1271, 1, v1242, splat(4294967295u32 as u32));
									v1277 = add_r(a4, mul_r(splat(4u32 as u32), add_r(v424, splat(5u32 as u32))));
									stg_u32_o((0u64.wrapping_add((a1 as u64))) as *mut u8, v1277, 1, v1242, splat(4294967295u32 as u32));
									v1283 = add_r(a4, mul_r(splat(4u32 as u32), add_r(v424, splat(6u32 as u32))));
									stg_u32_o((0u64.wrapping_add((a1 as u64))) as *mut u8, v1283, 1, v1242, splat(4294967295u32 as u32));
									v1289 = add_r(a4, mul_r(splat(4u32 as u32), add_r(v424, splat(7u32 as u32))));
									stg_u32_o((0u64.wrapping_add((a1 as u64))) as *mut u8, v1289, 1, v1242, splat(0u32 as u32));
									v1293 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((fp as u64).wrapping_add(12288)).wrapping_add(0) as *const u32).add(4 * r))));
									{ let i = words2(v196); stj_u32(v1242, v1293, |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
									v1295 = bsl_r(v1242, splat(0u32 as u32), v425);
									v1296 = orr_r(v423, v1242);
									(v1299, v1300) = (v1296, v1295);
									break 'b59;
								} else {
									(v1299, v1300) = (v423, v425);
									break 'b59;
								}
							}
							v1301 = bic_r(v426, v1299);
							v1302 = any(&v1301);
							if v1302 {
								v1305 = add_r(a4, mul_r(splat(4u32 as u32), v424));
								stg_u32_o((0u64.wrapping_add((a1 as u64))) as *mut u8, v1305, 1, v1301, splat(6u32 as u32));
								v1311 = add_r(a4, mul_r(splat(4u32 as u32), add_r(v424, splat(1u32 as u32))));
								stg_u32_o((0u64.wrapping_add((a1 as u64))) as *mut u8, v1311, 1, v1301, v124);
								v1317 = add_r(a4, mul_r(splat(4u32 as u32), add_r(v424, splat(2u32 as u32))));
								stg_u32_o((0u64.wrapping_add((a1 as u64))) as *mut u8, v1317, 1, v1301, v110);
								v1323 = add_r(a4, mul_r(splat(4u32 as u32), add_r(v424, splat(3u32 as u32))));
								stg_u32_o((0u64.wrapping_add((a1 as u64))) as *mut u8, v1323, 1, v1301, splat(255u32 as u32));
								v1329 = add_r(a4, mul_r(splat(4u32 as u32), add_r(v424, splat(4u32 as u32))));
								stg_u32_o((0u64.wrapping_add((a1 as u64))) as *mut u8, v1329, 1, v1301, splat(4294967295u32 as u32));
								v1335 = add_r(a4, mul_r(splat(4u32 as u32), add_r(v424, splat(5u32 as u32))));
								stg_u32_o((0u64.wrapping_add((a1 as u64))) as *mut u8, v1335, 1, v1301, splat(4294967295u32 as u32));
								v1341 = add_r(a4, mul_r(splat(4u32 as u32), add_r(v424, splat(6u32 as u32))));
								stg_u32_o((0u64.wrapping_add((a1 as u64))) as *mut u8, v1341, 1, v1301, splat(4294967295u32 as u32));
								(v1347, v1348, v1349, v1350, v1351) = (v1301, 0u32, v1300, v1299, splat(0u32 as u32));
								'l68: loop {
									'b79: {
										v1352 = any(&v1347);
										if v1352 {
											v1361 = clt_r(splat(v1348 as u32), v110);
											v1362 = and_r(v1347, v1361);
											v1363 = any(&v1362);
											if v1363 {
												'b98: {
													v1367 = i717b8641e8fd6193(cx, fp.wrapping_add(20480), v1362[0], v1362[1], a0, v71[0], v71[1], v71[2], v71[3], v72[0], v72[1], v72[2], v72[3], v109, v109, ((v1348 as i64)));
													v1369 = ceq_r(v1367, splat(4294967295u32 as u32));
													v1370 = and_r(v1362, v1369);
													v1371 = bsl_r(v1370, splat(8u32 as u32), v1349);
													v1372 = orr_r(v1350, v1370);
													v1373 = bic_r(v1362, v1372);
													v1374 = any(&v1373);
													if v1374 {
														'b103: {
															v1377 = cat_w(v1367, R([vdupq_n_u32(0); 2]));
															v1378 = fla((fp as u64).wrapping_add(13824), 8);
															v1379 = { let c0: R<4> = splat64(a0 as u64); i4c0b385e41f55e93(cx, fp.wrapping_add(20480), v1373[0], v1373[1], c0[0], c0[1], c0[2], c0[3], v71[0], v71[1], v71[2], v71[3], v1377[0], v1377[1], v1377[2], v1377[3], v1378[0], v1378[1], v1378[2], v1378[3]) };
															v1380 = add_r(v424, splat(8u32 as u32));
															v1382 = add_r(v1380, splat(4u32.wrapping_mul(v1348) as u32));
															v1384 = ceq_r(v1379, splat(1u32 as u32));
															v1385 = and_r(v1373, v1384);
															v1386 = bic_r(v1373, v1384);
															v1387 = any(&v1385);
															if v1387 {
																v1396 = ld64n((fp as u64).wrapping_add(13824) as u64);
																v1397 = { let c0: R<4> = splat64(a1 as u64); ibbca0afe255ad777(cx, fp.wrapping_add(20480), v1385[0], v1385[1], c0[0], c0[1], c0[2], c0[3], a4[0], a4[1], v424[0], v424[1], v1396[0], v1396[1], v1396[2], v1396[3]) };
																v1399 = ceq_r(v1397, splat(4294967295u32 as u32));
																v1400 = and_r(v1385, v1399);
																v1401 = bsl_r(v1400, splat(6u32 as u32), v1371);
																v1402 = orr_r(v1372, v1400);
																v1403 = bic_r(v1385, v1402);
																v1404 = bsl_r(v1403, splat(2u32 as u32), v1379);
																v1407 = add_r(a4, mul_r(splat(4u32 as u32), add_r(v1397, splat(1u32 as u32))));
																v1410 = ld_u32(base_on(&v1403, 0u64.wrapping_add((a1 as u64))), ix_on(v1403, v1407), 1);
																v1411 = bsl_r(v1403, v1410, splat(0u32 as u32));
																(v1414, v1415, v1416, v1417) = (v1404, v1401, v1402, v1411);
																break 'b103;
															} else {
																(v1414, v1415, v1416, v1417) = (v1379, v1371, v1372, splat(0u32 as u32));
																break 'b103;
															}
														}
														v1419 = ceq_r(v1414, splat(6u32 as u32));
														v1420 = and_r(v1386, v1419);
														v1421 = bic_r(v1386, v1419);
														v1422 = bsl_r(v1420, splat(6u32 as u32), v1415);
														v1423 = orr_r(v1416, v1420);
														v1425 = ceq_r(v1414, splat(0u32 as u32));
														v1426 = and_r(v1421, v1425);
														v1427 = bsl_r(v1426, splat(8u32 as u32), v1422);
														v1428 = orr_r(v1423, v1426);
														v1429 = bic_r(v1373, v1428);
														v1430 = any(&v1429);
														if v1430 {
															v1434 = bsl_r(v1429, orr_r(v1351, splat(1u32.wrapping_shl(v1348 as u32) as u32)), v1351);
															v1436 = add_r(a4, mul_r(splat(4u32 as u32), v1382));
															{ let i = words2(v1436); stj_u32(v1429, v1414, |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
															v1442 = add_r(a4, mul_r(splat(4u32 as u32), add_r(v1382, splat(1u32 as u32))));
															{ let i = words2(v1442); stj_u32(v1429, v1417, |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
															v1448 = add_r(a4, mul_r(splat(4u32 as u32), add_r(v1382, splat(2u32 as u32))));
															v1450 = add64(splat64(a1 as u64), cat_w(v1448, R([vdupq_n_u32(0); 2])));
															v1451 = ld64n((fp as u64).wrapping_add(13824) as u64);
															{ let i = words2(v1448); stj_u32(v1429, (lo::<2, 4>(v1451)), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
															v1456 = add_r(a4, mul_r(splat(4u32 as u32), add_r(v1382, splat(3u32 as u32))));
															v1458 = add64(splat64(a1 as u64), cat_w(v1456, R([vdupq_n_u32(0); 2])));
															v1459 = ld64n((fp as u64).wrapping_add(13824) as u64);
															{ let i = words2(v1456); stj_u32(v1429, (lo::<2, 4>(shr64(v1459, (32u64 as u32) % 64))), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
															(v1390, v1391, v1392) = (v1428, v1427, v1434);
															break 'b98;
														} else {
															(v1390, v1391, v1392) = (v1428, v1427, v1351);
															break 'b98;
														}
													} else {
														(v1390, v1391, v1392) = (v1372, v1371, v1351);
														break 'b98;
													}
												}
												v1393 = bic_r(v1362, v1390);
												v1394 = any(&v1393);
												if v1394 {
													v1466 = v1348.wrapping_add(1u32);
													(v1347, v1348, v1349, v1350, v1351) = (v1393, v1466, v1391, v1390, v1392);
													continue 'l68;
												} else {
													(v1354, v1355, v1356) = (v1390, v1392, v1391);
													break 'b79;
												}
											} else {
												(v1354, v1355, v1356) = (v1350, v1351, v1349);
												break 'b79;
											}
										} else {
											(v1354, v1355, v1356) = (v1350, v1351, v1349);
											break 'b79;
										}
									}
									v1357 = bic_r(v1301, v1354);
									v1358 = any(&v1357);
									if v1358 {
										v1471 = add_r(a4, mul_r(splat(4u32 as u32), add_r(v424, splat(7u32 as u32))));
										stg_u32_o((0u64.wrapping_add((a1 as u64))) as *mut u8, v1471, 1, v1357, v1355);
										v1475 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((fp as u64).wrapping_add(12288)).wrapping_add(0) as *const u32).add(4 * r))));
										{ let i = words2(v196); stj_u32(v1357, v1475, |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
										v1477 = bsl_r(v1357, splat(0u32 as u32), v1356);
										v89 = v1477;
										break 'b4;
									} else {
										v89 = v1356;
										break 'b4;
									}
								}
							} else {
								v89 = v1300;
								break 'b4;
							}
						} else {
							v89 = v425;
							break 'b4;
						}
					}
				} else {
					v89 = v264;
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

/// `sk_remove`, called.
pub(super) unsafe extern "C" fn i0356dfaf65dad01c(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0: u64, a1_0: uint32x4_t, a1_1: uint32x4_t, a1_2: uint32x4_t, a1_3: uint32x4_t, a2: u64) {
	let k = R([k_0, k_1]);
	let a1 = R([a1_0, a1_1, a1_2, a1_3]);
	let mut v9: R<2>;
	let mut v24: u64;
	let mut v30: u64;
	let mut v28: u64;
	let mut v35: R<4>;
	let mut v37: R<4>;
	let mut v39: R<2>;
	let mut v41: R<4>;
	let mut v43: R<2>;
	let mut v44: R<4>;
	let mut v45: R<2>;
	let mut v46: bool;
	let mut v61: R<2>;
	let mut v62: R<2>;
	let mut v63: bool;
	let mut v67: R<4>;
	let mut v69: R<2>;
	let mut v48: R<2>;
	let mut v49: i64;
	let mut v52: u64;
	let mut v55: u64;
	let mut v56: u64;
	let mut v74: u64;
	let mut v79: u64;
	let mut v82: R<4>;
	let mut v84: R<2>;
	let mut v85: R<2>;
	let mut v86: R<2>;
	let mut v87: bool;
	let mut v89: R<2>;
	let mut v91: R<2>;
	let mut v92: R<2>;
	let mut v93: R<2>;
	let mut v95: R<2>;
	let mut v96: u64;
	let mut v99: R<4>;
	let mut v100: R<2>;
	let mut v101: u32;
	let mut v103: R<2>;
	let mut v104: R<2>;
	let mut v105: R<2>;
	let mut v106: R<2>;
	let mut v110: R<2>;
	let mut v111: R<2>;
	let mut v112: R<2>;
	let mut v113: R<2>;
	let mut v114: u64;
	let mut v116: R<4>;
	let mut v117: R<2>;
	let mut v121: R<2>;
	let mut v122: R<2>;
	let mut v123: bool;
	let mut v219: R<2>;
	let mut v127: u32;
	let mut v128: u64;
	let mut v136: u32;
	let mut v154: u64;
	let mut v155: u64;
	let mut v144: R<2>;
	let mut v145: u32;
	let mut v146: u64;
	let mut v149: u64;
	let mut v151: i64;
	let mut v165: bool;
	let mut v161: R<2>;
	let mut v162: bool;
	let mut v168: i64;
	let mut v170: u64;
	let mut v172: u64;
	let mut v174: u32;
	let mut v176: u64;
	let mut v209: u32;
	let mut v184: u32;
	let mut v212: u64;
	let mut v213: u64;
	let mut v179: u64;
	let mut v180: u32;
	let mut v185: u32;
	let mut v186: u64;
	let mut v188: u64;
	let mut v189: u8;
	let mut v181: u64;
	let mut v182: u32;
	'b3: {
		v9 = k;
		v24 = (((a0 as u64)) as *const u64).read_unaligned();
		if ((a2 < v24)) {
			v30 = a2;
			break 'b3;
		} else {
			v28 = (((a0 as u64)) as *const u64).read_unaligned();
			v30 = v28;
			break 'b3;
		}
	}
	if ((v30 == 0u64)) {
		return ;
	} else {
		v35 = ic61f5d11180932ec(cx, fp.wrapping_add(4096), v9[0], v9[1], 0u64, 0u32, a1[0], a1[1], a1[2], a1[3]);
		v37 = v35;
		v39 = lo::<2, 4>(shr64(v37, (56u64 as u32) % 64));
		v41 = orr_r(shl64(v37, (8u64 as u32) % 64), splat64(128u64 as u64));
		(v43, v44, v45) = (v9, v41, splat(0u32 as u32));
		'l6: loop {
			'b11: {
				v46 = any(&v43);
				if v46 {
					v61 = eq64(and_r(v44, splat64(9223372036854775808u64 as u64)), splat64(0u64 as u64));
					v62 = and_r(v43, v61);
					v63 = any(&v62);
					if v63 {
						v67 = bsl_w(v62, shl64(v44, (1u64 as u32) % 64), v44);
						v69 = bsl_r(v62, add_r(v45, splat(1u32 as u32)), v45);
						(v43, v44, v45) = (v62, v67, v69);
						continue 'l6;
					} else {
						break 'b11;
					}
				} else {
					break 'b11;
				}
			}
			v48 = add_r(v45, splat(1u32 as u32));
			v49 = (v30 as i64);
			i468f5dd7e5b0ab72(cx, fp.wrapping_add(3072), v9[0], v9[1], a0, v35[0], v35[1], v35[2], v35[3], v49.wrapping_neg());
			v52 = (((a0 as u64)) as *const u64).read_unaligned();
			(((a0 as u64)) as *mut u64).write_unaligned(v52.wrapping_sub(v30));
			v55 = a0.wrapping_add(8u64);
			v56 = (((v55 as u64)) as *const u64).read_unaligned();
			if ((v56 == 2u64)) {
				i43abde5c982b8021(cx, fp.wrapping_add(3072), v9[0], v9[1], a0, a1[0], a1[1], a1[2], a1[3], v30);
				return ;
			} else {
				v74 = (((v55 as u64)) as *const u64).read_unaligned();
				if ((v74 == 1u64)) {
					ia4a034bc49016cbe(cx, fp.wrapping_add(3072), v9[0], v9[1], a0, a1[0], a1[1], a1[2], a1[3], v30);
					return ;
				} else {
					v79 = (((v55 as u64)) as *const u64).read_unaligned();
					if ((v79 == 0u64)) {
						v82 = ie0cb7da97742e84e(cx, fp.wrapping_add(3072), v9[0], v9[1], a0, a1[0], a1[1], a1[2], a1[3], v49);
						v84 = ne64(v82, splat64((0i64 as i64) as u64));
						v85 = and_r(v9, v84);
						v86 = bic_r(v9, v85);
						v87 = any(&v86);
						if v87 {
							'b25: {
								if v87 {
									v127 = 0u32;
									'l24: loop {
										v128 = a0.wrapping_add(80u64);
										(((v128.wrapping_add(((v127 as u64))) as u64)) as *mut u8).write_unaligned(0u8);
										if v87 {
											v136 = v127.wrapping_add(1u32);
											if v87 {
												if ((v136 < 256u32)) {
													v127 = v136;
													continue 'l24;
												} else {
													break 'b25;
												}
											} else {
												break 'b25;
											}
										} else {
											break 'b25;
										}
									}
								} else {
									break 'b25;
								}
							}
							if v87 {
								v154 = a0.wrapping_add(16u64);
								v155 = (((v154 as u64)) as *const u64).read_unaligned();
								if ((0u64 < v155)) {
									(v144, v145) = (v86, 0u32);
									'l36: loop {
										'b39: {
											v146 = a0.wrapping_add(1360u64);
											v149 = v146.wrapping_add((((v145 as u64)).wrapping_mul(16u64)));
											v151 = (((base_on(&v144, (v149.wrapping_add(8u64) as u64)) as u64)) as *const i64).read_unaligned();
											if ((v151 <= (0i64 as i64))) {
												break 'b39;
											} else {
												v165 = any(&v144);
												if v165 {
													'b50: {
														v168 = (((v149.wrapping_add(0u64) as u64)) as *const i64).read_unaligned();
														v170 = if8af43e2f46016c2(cx, fp.wrapping_add(4096), v144[0], v144[1], 0u64, 0u32, ((v168 as u64)));
														v172 = (((v170 as i64)) as u64);
														v174 = (v172.wrapping_shr(56u64 as u32) as u32);
														v176 = (v172.wrapping_shl(8u64 as u32) | 128u64);
														if v165 {
															if ((((v176 & 9223372036854775808u64)) == 0u64)) {
																(v179, v180) = (v176, 0u32);
																'l53: loop {
																	v181 = v179.wrapping_shl(1u64 as u32);
																	v182 = v180.wrapping_add(1u32);
																	if v165 {
																		if ((((v181 & 9223372036854775808u64)) == 0u64)) {
																			(v179, v180) = (v181, v182);
																			continue 'l53;
																		} else {
																			v184 = v182;
																			break 'b50;
																		}
																	} else {
																		v184 = v182;
																		break 'b50;
																	}
																}
															} else {
																v184 = 0u32;
																break 'b50;
															}
														} else {
															v184 = 0u32;
															break 'b50;
														}
													}
													v185 = v184.wrapping_add(1u32);
													v186 = a0.wrapping_add(80u64);
													v188 = v186.wrapping_add(((v174 as u64)));
													v189 = (((v188 as u64)) as *const u8).read_unaligned();
													if ((v185 > ((v189 as u32)))) {
														(((v188 as u64)) as *mut u8).write_unaligned(((v185 as u8)));
														break 'b39;
													} else {
														break 'b39;
													}
												} else {
													break 'b39;
												}
											}
										}
										v161 = bic_r(v144, v85);
										v162 = any(&v161);
										if v162 {
											v209 = v145.wrapping_add(1u32);
											if v162 {
												v212 = (v209 as u64);
												v213 = (((v154 as u64)) as *const u64).read_unaligned();
												if ((v212 < v213)) {
													(v144, v145) = (v161, v209);
													continue 'l36;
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
						v89 = mul_r(v39, splat(32u32 as u32));
						v91 = clt_r(v48, splat(32u32 as u32));
						v92 = bic_r(v9, v91);
						v93 = bsl_r(v92, splat(32u32 as u32), v48);
						v95 = sub_r(add_r(v89, v93), splat(1u32 as u32));
						v96 = a0.wrapping_add(51536u64);
						v99 = add64(splat64(v96 as u64), mul64(cat_w(v95, R([vdupq_n_u32(0); 2])), splat64(4u64 as u64)));
						v100 = ld_u32((0u64.wrapping_add((v96 as u64))) as *const u8, ix_on(v9, v95), 4);
						v101 = (v30 as u32);
						v103 = cgt_r(v100, splat(v101 as u32));
						v104 = and_r(v9, v103);
						v105 = bic_r(v9, v103);
						v106 = ld_u32(base_on(&v104, 0u64.wrapping_add((v96 as u64))), ix_on(v104, v95), 4);
						{ let i = words2(v95); stj_u32(v9, bsl_r(v105, splat(0u32 as u32), sub_r(v106, splat(v101 as u32))), |j| ((0u64.wrapping_add((v96 as u64))).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
						v110 = ld_u32((0u64.wrapping_add((v96 as u64))) as *const u8, ix_on(v9, v95), 4);
						v111 = ceq_r(v110, splat(0u32 as u32));
						v112 = v111;
						v113 = and_r(v9, v112);
						v114 = a0.wrapping_add(80u64);
						v116 = add64(splat64(v114 as u64), cat_w(v39, R([vdupq_n_u32(0); 2])));
						v117 = ld_u8(base_on(&v113, 0u64.wrapping_add((v114 as u64))), ix_on(v113, v39), 1);
						v121 = and_r(v111, cge_r(v93, v117));
						v122 = and_r(v9, v121);
						v123 = any(&v122);
						if v123 {
							v219 = i0a3bf9d667bf2917(cx, fp.wrapping_add(3072), v122[0], v122[1], a0, v39[0], v39[1]);
							{ let i = words2(v39); stj_u8(v122, v219, |j| ((0u64.wrapping_add((v114 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
							return ;
						} else {
							return ;
						}
					}
				}
			}
		}
	}
}

/// `ord_a1`, called.
pub(super) unsafe extern "C" fn i0361df22892cfa2d(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0_0: uint32x4_t, a0_1: uint32x4_t, a0_2: uint32x4_t, a0_3: uint32x4_t) -> R<2> {
	let k = R([k_0, k_1]);
	let a0 = R([a0_0, a0_1, a0_2, a0_3]);
	let mut v2: R<2>;
	let mut v10: u64;
	let mut v12: R<2>;
	let mut v13: R<2>;
	let mut v14: bool;
	let mut v17: R<2>;
	let mut v23: R<2>;
	let mut v24: u64;
	let mut v25: R<2>;
	let mut v19: u32;
	let mut v21: R<2>;
	let mut v26: bool;
	let mut v42: R<2>;
	let mut v43: R<2>;
	let mut v44: bool;
	let mut v28: R<2>;
	let mut v48: R<2>;
	let mut v31: R<2>;
	let mut v32: R<2>;
	let mut v33: R<2>;
	let mut v35: R<2>;
	let mut v37: R<2>;
	let mut v38: R<2>;
	let mut v51: u64;
	'b4: {
		v2 = k;
		v10 = (l64(a0)[first(&v2) & 7] as u64);
		v12 = eq64(a0, splat64(v10 as u64));
		v13 = bic_r(v2, v12);
		v14 = any(&v13);
		if v14 {
			v17 = lda_u32(add64(a0, splat64(108u64 as u64)), v2);
			(v23, v24, v25) = (v2, 64u64, splat(0u32 as u32));
			'l3: loop {
				'b9: {
					v26 = any(&v23);
					if v26 {
						v42 = lt64(splat64(v24 as u64), cat_w(v17, R([vdupq_n_u32(0); 2])));
						v43 = and_r(v23, v42);
						v44 = any(&v43);
						if v44 {
							v48 = bsl_r(v43, add_r(v25, splat(1u32 as u32)), v25);
							if v44 {
								v51 = v24.wrapping_mul(16u64);
								(v23, v24, v25) = (v43, v51, v48);
								continue 'l3;
							} else {
								v28 = v48;
								break 'b9;
							}
						} else {
							v28 = v25;
							break 'b9;
						}
					} else {
						v28 = v25;
						break 'b9;
					}
				}
				v31 = ceq_r(and_r(v28, splat(1)), splat(0u32 as u32));
				v32 = and_r(v2, v31);
				v33 = bic_r(v2, v31);
				v35 = lda_u32(add64(a0, splat64(132u64 as u64)), v32);
				v37 = lda_u32(add64(a0, splat64(120u64 as u64)), v33);
				v38 = bsl_r(v33, v37, v35);
				v21 = v38;
				break 'b4;
			}
		} else {
			v19 = i29a55562084e16d3(cx, fp.wrapping_add(0), v2[0], v2[1], v10);
			v21 = splat(v19 as u32);
			break 'b4;
		}
	}
	return v21;
}

/// `src_place_pass`, called.
pub(super) unsafe extern "C" fn i036981916b3717ed(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0_0: uint32x4_t, a0_1: uint32x4_t, a0_2: uint32x4_t, a0_3: uint32x4_t, a1_0: uint32x4_t, a1_1: uint32x4_t, a1_2: uint32x4_t, a1_3: uint32x4_t, a2: u32, a3_0: uint32x4_t, a3_1: uint32x4_t, a3_2: uint32x4_t, a3_3: uint32x4_t, a4: u32, a5_0: uint32x4_t, a5_1: uint32x4_t, a6_0: uint32x4_t, a6_1: uint32x4_t, a7_0: uint32x4_t, a7_1: uint32x4_t) {
	let k = R([k_0, k_1]);
	let a0 = R([a0_0, a0_1, a0_2, a0_3]);
	let a1 = R([a1_0, a1_1, a1_2, a1_3]);
	let a3 = R([a3_0, a3_1, a3_2, a3_3]);
	let a5 = R([a5_0, a5_1]);
	let a6 = R([a6_0, a6_1]);
	let a7 = R([a7_0, a7_1]);
	let mut v0: R<2>;
	let mut v13: R<4>;
	let mut v14: R<2>;
	let mut v16: R<2>;
	let mut v17: R<2>;
	let mut v18: R<2>;
	let mut v19: R<2>;
	let mut v21: R<2>;
	let mut v22: R<2>;
	let mut v23: R<2>;
	let mut v26: R<2>;
	let mut v27: R<2>;
	let mut v31: R<4>;
	let mut v36: R<2>;
	v0 = k;
	v13 = add64(a1, splat64(((a2.wrapping_add(4u32) as u64)) as u64));
	v14 = lda_u32(v13, v0);
	v16 = cne_r(v14, splat(0u32 as u32));
	v17 = bic_r(v0, v16);
	v18 = bsl_r(v17, splat(a4 as u32), a5);
	v19 = lda_u32(v13, v0);
	v21 = cne_r(v19, splat(0u32 as u32));
	v22 = bic_r(v0, v21);
	v23 = bsl_r(v22, a5, splat(a4 as u32));
	v26 = lda_u32(add64(a1, splat64(((a2 as u64)) as u64)), v0);
	v27 = i074b4f8fd0da6001(cx, fp.wrapping_add(9728), v0[0], v0[1], a0[0], a0[1], a0[2], a0[3], a3[0], a3[1], a3[2], a3[3], v18[0], v18[1], a6[0], a6[1], v26[0], v26[1], a7[0], a7[1]);
	v31 = add64(a3, cat_w(add_r(v23, mul_r(splat(4u32 as u32), v27)), R([vdupq_n_u32(0); 2])));
	v36 = lda_u32_o(add64(a3, cat_w(add_r(v18, mul_r(splat(4u32 as u32), a7)), R([vdupq_n_u32(0); 2]))), v0);
	sta_u32_o(v31, v0, v36);
	return ;
}

/// `consolidate_encsum_inner`, called.
pub(super) unsafe extern "C" fn i0371e0e0074f328e(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a27: u32, a28_0: uint32x4_t, a28_1: uint32x4_t) {
	let k = R([k_0, k_1]);
	let a28 = R([a28_0, a28_1]);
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
	let mut v5: R<2>;
	let mut v44: u32;
	let mut v46: u32;
	let mut v47: u32;
	let mut v48: u64;
	let mut v49: u64;
	let mut v52: R<4>;
	let mut v53: u64;
	let mut v55: u32;
	let mut v59: u32;
	let mut v63: u64;
	let mut v66: u64;
	let mut v72: u64;
	let mut v73: u64;
	let mut v74: u64;
	let mut v76: u32;
	let mut v77: bool;
	let mut v84: bool;
	let mut v81: u32;
	let mut v82: bool;
	let mut v89: R<2>;
	let mut v94: u32;
	let mut v96: R<2>;
	let mut v97: R<2>;
	let mut v98: R<2>;
	let mut v99: bool;
	let mut v101: R<4>;
	let mut v102: u64;
	let mut v103: u64;
	let mut v107: R<2>;
	let mut v108: u64;
	let mut v109: u32;
	let mut v110: u64;
	let mut v111: u64;
	let mut v112: u64;
	let mut v115: u32;
	let mut v116: u64;
	let mut v118: u32;
	let mut v119: u64;
	let mut v120: R<4>;
	let mut v121: R<4>;
	let mut v123: R<4>;
	let mut v125: R<2>;
	let mut v126: u64;
	let mut v127: u64;
	let mut v130: R<4>;
	let mut v131: R<4>;
	let mut v132: u64;
	let mut v133: u64;
	v5 = k;
	v44 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v46 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v47 = (((a3 as u64)) as *const u32).read_unaligned();
	v48 = (fp as u64).wrapping_add(7936);
	v49 = (fp as u64).wrapping_add(73728);
	ibfefc74f5ae8ffd5(cx, fp.wrapping_add(56832), v5[0], v5[1], v48.wrapping_sub(v49));
	v52 = fla((fp as u64).wrapping_add(7936), 176);
	v53 = (l64(v52)[first(&v5) & 7] as u64);
	core::ptr::copy((v53 as u64) as *const u8, (v48 as u64) as *mut u8, 176);
	v55 = i21caf6f2fed31640(cx, fp.wrapping_add(56832), v5[0], v5[1], a27);
	if ((v55 == 4294967295u32)) {
		return ;
	} else {
		'b5: {
			v59 = i7ae4700ab417ae6a(cx, fp.wrapping_add(56832), v5[0], v5[1], v55);
			v63 = a1.wrapping_add((((v55.wrapping_mul(v44) as u64)).wrapping_mul(4u64)));
			v66 = a2.wrapping_add(((v55.wrapping_mul(v46) as u64)));
			v72 = ((v55.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v73 = a4.wrapping_add(v72);
			v74 = a5.wrapping_add(v72);
			v76 = (((v74.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
			v77 = (v76 != 0u32);
			if v77 {
				v84 = v77;
				break 'b5;
			} else {
				v81 = (((v74.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
				v82 = (v81 != 0u32);
				v84 = v82;
				break 'b5;
			}
		}
		if v84 {
			return ;
		} else {
			v89 = add_r(splat(a27.wrapping_sub(v59).wrapping_mul(8u32) as u32), a28);
			v94 = (((v73.wrapping_add((((0u32.wrapping_add(v47) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v96 = cge_r(v89, splat(v94 as u32));
			v97 = and_r(v5, v96);
			v98 = bic_r(v5, v97);
			v99 = any(&v98);
			if v99 {
				v101 = fla((fp as u64).wrapping_add(19968), 216);
				v102 = (fp as u64).wrapping_add(19968);
				v103 = (fp as u64).wrapping_add(76800);
				i16f2f9b1bb968194(cx, fp.wrapping_add(56832), v98[0], v98[1], v48, v63, v66, true, v102.wrapping_sub(v103));
				v107 = ld_u32(((fp as u64).wrapping_add(19968).wrapping_add(212u64)) as *const u8, iota(0), 216);
				v108 = v63.wrapping_add(4u64);
				v109 = (((v108 as u64)) as *const u32).read_unaligned();
				v110 = ifb64803d849ff25c(cx, fp.wrapping_add(56832), v98[0], v98[1], v48, v109);
				v111 = (fp as u64).wrapping_add(33792);
				v112 = (fp as u64).wrapping_add(59904);
				iee0448bf5190c878(cx, fp.wrapping_add(56832), v98[0], v98[1], v110, v107[0], v107[1], v111.wrapping_sub(v112));
				v115 = (((v108 as u64)) as *const u32).read_unaligned();
				v116 = ifb64803d849ff25c(cx, fp.wrapping_add(56832), v98[0], v98[1], v48, v115);
				v118 = (((v63.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
				v119 = ifb64803d849ff25c(cx, fp.wrapping_add(56832), v98[0], v98[1], v48, v118);
				v120 = fla((fp as u64).wrapping_add(33792), 64);
				v121 = fla((fp as u64).wrapping_add(56832), 64);
				cpyb((fp as u64).wrapping_add(56832), (fp as u64).wrapping_add(33792), &v98, 64);
				v123 = ld_u64(((fp as u64).wrapping_add(56832)) as *const u8, iota(0), 64);
				v125 = lda_u32_o(add64(v123, splat64(4u64 as u64)), v98);
				v126 = (fp as u64).wrapping_add(38144);
				v127 = (fp as u64).wrapping_add(82944);
				{ let c0: R<4> = splat64(v119 as u64); icaaadf0a52ad57b8(cx, fp.wrapping_add(56832), v98[0], v98[1], c0[0], c0[1], c0[2], c0[3], v101[0], v101[1], v101[2], v101[3], v125[0], v125[1], v126.wrapping_sub(v127)) };
				v130 = fla((fp as u64).wrapping_add(38144), 104);
				v131 = fla((fp as u64).wrapping_add(44800), 360);
				v132 = (fp as u64).wrapping_add(44800);
				v133 = (fp as u64).wrapping_add(89088);
				{ let c0: R<4> = splat64(v116 as u64); ic0c36d48e5389d8f(cx, fp.wrapping_add(56832), v98[0], v98[1], v101[0], v101[1], v101[2], v101[3], v120[0], v120[1], v120[2], v120[3], c0[0], c0[1], c0[2], c0[3], v130[0], v130[1], v130[2], v130[3], v132.wrapping_sub(v133)) };
				iebcb75874febaeb9(cx, fp.wrapping_add(56832), v98[0], v98[1], v131[0], v131[1], v131[2], v131[3], v89[0], v89[1]);
				return ;
			} else {
				return ;
			}
		}
	}
}

/// `clif_f17_cell`, called.
pub(super) unsafe extern "C" fn i0376993f80401f3b(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0: u64, a1: u64, a2: u64, a3_0: uint32x4_t, a3_1: uint32x4_t, a4: u32, a5: u32, a6: u32, a7_0: uint32x4_t, a7_1: uint32x4_t) -> R<2> {
	let k = R([k_0, k_1]);
	let a3 = R([a3_0, a3_1]);
	let a7 = R([a7_0, a7_1]);
	let mut v0: R<2>;
	let mut v14: u32;
	let mut v19: u32;
	let mut v23: R<4>;
	let mut v24: R<2>;
	let mut v26: R<2>;
	let mut v27: R<2>;
	let mut v28: bool;
	let mut v34: R<2>;
	let mut v35: R<2>;
	let mut v36: R<2>;
	let mut v32: R<2>;
	let mut v37: bool;
	let mut v39: R<2>;
	let mut v40: u32;
	let mut v42: R<2>;
	let mut v43: R<2>;
	let mut v44: u32;
	let mut v45: u32;
	let mut v46: R<2>;
	let mut v47: R<2>;
	let mut v49: R<2>;
	'b4: {
		v0 = k;
		v14 = 0u32;
		v19 = (((a1.wrapping_add((((40u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
		v23 = i45ec0de87a6a1376(cx, fp.wrapping_add(5120), v0[0], v0[1], a0, a3[0], a3[1], 4u32.wrapping_add(a5.wrapping_mul(v19)).wrapping_add(a4), 1u32);
		v24 = lo::<2, 4>(v23);
		v26 = cne_r(v24, splat(255u32 as u32));
		v27 = bic_r(v0, v26);
		v28 = any(&v27);
		if v28 {
			(v34, v35, v36) = (v27, v27, splat(v14 as u32));
			'l3: loop {
				v37 = any(&v34);
				if v37 {
					v39 = iota(cx.lid0 % 32);
					v40 = (words2(v39)[first(&v34) & 7] as u32);
					v42 = ceq_r(v39, splat(v40 as u32));
					v43 = and_r(v34, v42);
					v44 = (words2(a7)[first(&v43) & 7] as u32);
					v45 = ibdfec9902d14ba94(cx, fp.wrapping_add(3072), v43[0], v43[1], a0, a1, a2, a6, v44);
					v46 = bsl_r(v43, splat(v45 as u32), v36);
					v47 = bic_r(v34, v43);
					(v34, v35, v36) = (v47, v43, v46);
					continue 'l3;
				} else {
					v49 = bsl_r(v27, v36, v24);
					v32 = v49;
					break 'b4;
				}
			}
		} else {
			v32 = v24;
			break 'b4;
		}
	}
	return v32;
}

/// `wv_run_bound`, called.
pub(super) unsafe extern "C" fn i03bbf4c05f871c10(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0_0: uint32x4_t, a0_1: uint32x4_t, a0_2: uint32x4_t, a0_3: uint32x4_t, a1_0: uint32x4_t, a1_1: uint32x4_t, a2_0: uint32x4_t, a2_1: uint32x4_t, a3_0: uint32x4_t, a3_1: uint32x4_t) -> R<2> {
	let k = R([k_0, k_1]);
	let a0 = R([a0_0, a0_1, a0_2, a0_3]);
	let a1 = R([a1_0, a1_1]);
	let a2 = R([a2_0, a2_1]);
	let a3 = R([a3_0, a3_1]);
	let mut v0: R<2>;
	let mut v13: R<4>;
	let mut v14: R<4>;
	let mut v16: R<4>;
	let mut v17: R<2>;
	let mut v18: R<2>;
	let mut v19: R<2>;
	let mut v20: R<2>;
	let mut v21: R<4>;
	let mut v22: R<2>;
	let mut v24: R<2>;
	let mut v25: R<2>;
	let mut v26: R<2>;
	let mut v27: R<4>;
	let mut v28: R<2>;
	let mut v31: R<2>;
	let mut v32: R<2>;
	let mut v33: R<2>;
	let mut v34: bool;
	let mut v36: R<4>;
	let mut v100: u64;
	let mut v38: R<2>;
	let mut v40: R<2>;
	let mut v41: R<2>;
	let mut v42: R<2>;
	let mut v43: R<2>;
	let mut v44: bool;
	let mut v47: R<2>;
	let mut v49: R<4>;
	let mut v51: R<4>;
	let mut v52: R<4>;
	let mut v53: R<2>;
	let mut v58: R<2>;
	let mut v59: R<4>;
	let mut v60: R<4>;
	let mut v61: R<4>;
	let mut v64: R<2>;
	let mut v67: R<2>;
	let mut v68: R<2>;
	let mut v69: R<2>;
	let mut v70: bool;
	let mut v76: R<2>;
	let mut v77: R<2>;
	let mut v78: bool;
	let mut v72: R<2>;
	let mut v81: R<2>;
	let mut v82: R<2>;
	let mut v83: R<2>;
	let mut v84: R<2>;
	let mut v86: R<2>;
	let mut v87: R<2>;
	let mut v88: bool;
	let mut v73: R<2>;
	let mut v91: R<4>;
	let mut v92: R<2>;
	let mut v97: R<2>;
	'b5: {
		v0 = k;
		v13 = add64(a0, splat64(200u64 as u64));
		v14 = fla((fp as u64).wrapping_add(11776), 56);
		cpy(at((fp as u64).wrapping_add(11776), iota(0), 56), l64(v13), &v0, 56);
		v16 = fla((fp as u64).wrapping_add(11828), 56);
		v17 = ld_u32(((fp as u64).wrapping_add(11828)) as *const u8, iota(0), 56);
		v18 = ceq_r(v17, splat(2u32 as u32));
		v19 = v18;
		v20 = and_r(v0, v19);
		v21 = fla((fp as u64).wrapping_add(11820), 56);
		v22 = ld_u32(((fp as u64).wrapping_add(11820)) as *const u8, iota(0), 56);
		v24 = and_r(v18, ceq_r(v22, splat(1u32 as u32)));
		v25 = v24;
		v26 = and_r(v0, v25);
		v27 = fla((fp as u64).wrapping_add(11816), 56);
		v28 = ld_u32(((fp as u64).wrapping_add(11816)) as *const u8, iota(0), 56);
		v31 = and_r(v24, cne_r(v28, splat(0u32 as u32)));
		v32 = and_r(v0, v31);
		v33 = bic_r(v0, v32);
		v34 = any(&v33);
		if v34 {
			v36 = fla((fp as u64).wrapping_add(9728), 4);
			v100 = (fp as u64).wrapping_add(9728);
			{ let v = splat(0u32 as u32); { let o: R<2> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(9728)).wrapping_add(0) as *const u32).add(4 * r)))); let w: R<2> = bsl_r(v33, v, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(9728)).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } }
			v38 = i4fba95a2799315c4(cx, fp.wrapping_add(11776), v33[0], v33[1], a0[0], a0[1], a0[2], a0[3], a1[0], a1[1], a2[0], a2[1], a3[0], a3[1], v100);
			v40 = ceq_r(v38, splat(4294967295u32 as u32));
			v41 = and_r(v33, v40);
			v42 = orr_r(v32, v41);
			v43 = bic_r(v33, v42);
			v44 = any(&v43);
			if v44 {
				v49 = fla((fp as u64).wrapping_add(17408), 56);
				cpy(at((fp as u64).wrapping_add(17408), iota(0), 56), l64(v13), &v43, 56);
				v51 = ld_u64(((fp as u64).wrapping_add(17408)) as *const u8, iota(0), 56);
				v52 = fla((fp as u64).wrapping_add(17440), 56);
				v53 = ld_u32(((fp as u64).wrapping_add(17440)) as *const u8, iota(0), 56);
				v58 = lda_u32_o(add64(v51, mul64(cat_w(add_r(v53, a3), R([vdupq_n_u32(0); 2])), splat64(4u64 as u64))), v43);
				v59 = i7dded5eff5cf47b4(cx, fp.wrapping_add(19968), v43[0], v43[1], a0[0], a0[1], a0[2], a0[3], v58[0], v58[1]);
				v60 = add64(a0, splat64(216u64 as u64));
				v61 = lda_u64(v60, v43);
				v64 = lda_u32_o(add64(v61, cat_w(v38, R([vdupq_n_u32(0); 2]))), v43);
				(v67, v68, v69) = (v43, v64, splat(0u32 as u32));
				'l6: loop {
					'b11: {
						v70 = any(&v67);
						if v70 {
							v76 = cne_r(v68, splat(0u32 as u32));
							v77 = and_r(v67, v76);
							v78 = any(&v77);
							if v78 {
								v81 = sub_r(v68, splat(1u32 as u32));
								v82 = iad023ebc8c46a7a3(cx, fp.wrapping_add(11776), v77[0], v77[1], a0[0], a0[1], a0[2], a0[3], a1[0], a1[1], a2[0], a2[1], v59[0], v59[1], v59[2], v59[3], v81[0], v81[1]);
								v83 = v82;
								v84 = and_r(v77, v83);
								v86 = bsl_r(v84, add_r(v69, splat(1u32 as u32)), v69);
								v87 = bic_r(v77, v42);
								v88 = any(&v87);
								if v88 {
									v91 = lda_u64(v60, v87);
									v92 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((fp as u64).wrapping_add(9728)).wrapping_add(0) as *const u32).add(4 * r))));
									v97 = lda_u32(add64(v91, cat_w(add_r(v92, mul_r(splat(4u32 as u32), v81)), R([vdupq_n_u32(0); 2]))), v87);
									(v67, v68, v69) = (v87, v97, v86);
									continue 'l6;
								} else {
									v72 = v86;
									break 'b11;
								}
							} else {
								v72 = v69;
								break 'b11;
							}
						} else {
							v72 = v69;
							break 'b11;
						}
					}
					v73 = bsl_r(v43, v72, splat(0u32 as u32));
					v47 = v73;
					break 'b5;
				}
			} else {
				v47 = splat(0u32 as u32);
				break 'b5;
			}
		} else {
			v47 = splat(0u32 as u32);
			break 'b5;
		}
	}
	return v47;
}

/// `fx_of`, called.
pub(super) unsafe extern "C" fn i03e130c56ffe4eeb(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0: u64, a1: u64, a2: u64, a3: u32, a4: u32, a5: u32, a6: u64, a7: u64) {
	let k = R([k_0, k_1]);
	let mut v3: R<2>;
	let mut v23: u32;
	let mut v25: u32;
	let mut v27: u32;
	let mut v28: R<4>;
	let mut v29: R<4>;
	v3 = k;
	v23 = (((a1.wrapping_add(352u64) as u64)) as *const u32).read_unaligned();
	v25 = (((a1.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
	v27 = (((a1.wrapping_add(368u64) as u64)) as *const u32).read_unaligned();
	v28 = fla((fp as u64).wrapping_add(3584), 56);
	v29 = add64(splat64(a7 as u64), v28);
	stj_u64(v3, splat64(a0 as u64), |j| (((fp as u64).wrapping_add(3584).wrapping_add((a7 as u64)).wrapping_add(0u64)).wrapping_add(j as u64 * 56)) as *mut u8);
	stj_u64(v3, splat64(a1 as u64), |j| (((fp as u64).wrapping_add(3584).wrapping_add((a7 as u64)).wrapping_add(8u64)).wrapping_add(j as u64 * 56)) as *mut u8);
	stj_u64(v3, splat64(a2 as u64), |j| (((fp as u64).wrapping_add(3584).wrapping_add((a7 as u64)).wrapping_add(16u64)).wrapping_add(j as u64 * 56)) as *mut u8);
	stj_u64(v3, splat64(a6 as u64), |j| (((fp as u64).wrapping_add(3584).wrapping_add((a7 as u64)).wrapping_add(24u64)).wrapping_add(j as u64 * 56)) as *mut u8);
	stj_u32(v3, splat(a3 as u32), |j| (((fp as u64).wrapping_add(3584).wrapping_add((a7 as u64)).wrapping_add(32u64)).wrapping_add(j as u64 * 56)) as *mut u8);
	stj_u32(v3, splat(a4 as u32), |j| (((fp as u64).wrapping_add(3584).wrapping_add((a7 as u64)).wrapping_add(36u64)).wrapping_add(j as u64 * 56)) as *mut u8);
	stj_u32(v3, splat(v23 as u32), |j| (((fp as u64).wrapping_add(3584).wrapping_add((a7 as u64)).wrapping_add(40u64)).wrapping_add(j as u64 * 56)) as *mut u8);
	stj_u32(v3, splat(v25 as u32), |j| (((fp as u64).wrapping_add(3584).wrapping_add((a7 as u64)).wrapping_add(44u64)).wrapping_add(j as u64 * 56)) as *mut u8);
	stj_u32(v3, splat(v27 as u32), |j| (((fp as u64).wrapping_add(3584).wrapping_add((a7 as u64)).wrapping_add(48u64)).wrapping_add(j as u64 * 56)) as *mut u8);
	stj_u32(v3, splat(a5 as u32), |j| (((fp as u64).wrapping_add(3584).wrapping_add((a7 as u64)).wrapping_add(52u64)).wrapping_add(j as u64 * 56)) as *mut u8);
	return ;
}

