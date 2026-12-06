//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, improper_ctypes_definitions, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use rerail_ukl_lanes::wasm::simd128::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::wasm::w8::*;
use super::shared::*;

/// `ch_lower`, called.
#[inline(never)]
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i0a93ff692c45129c(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: u64, a2: R<2>, a3: R<2>, a4: R<2>, a5: u64, a6: R<2>, a7: bool) -> R<2> {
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
	let mut v70: R<4>;
	let mut v71: R<2>;
	let mut v72: R<2>;
	let mut v73: R<2>;
	let mut v74: R<2>;
	let mut v75: bool;
	let mut v78: R<2>;
	let mut v80: R<2>;
	let mut v81: R<2>;
	let mut v84: R<2>;
	let mut v85: R<4>;
	let mut v86: R<2>;
	let mut v87: R<2>;
	let mut v89: u32;
	let mut v90: i64;
	let mut v92: u32;
	let mut v93: i64;
	let mut v95: u32;
	let mut v96: i64;
	let mut v98: R<2>;
	let mut v99: u32;
	let mut v100: R<2>;
	let mut v101: R<2>;
	let mut v102: bool;
	let mut v138: R<2>;
	let mut v139: R<2>;
	let mut v140: bool;
	let mut v104: R<2>;
	let mut v105: R<2>;
	let mut v143: R<2>;
	let mut v144: R<4>;
	let mut v145: R<2>;
	let mut v147: R<2>;
	let mut v148: R<2>;
	let mut v149: bool;
	let mut v106: R<2>;
	let mut v107: R<2>;
	let mut v108: R<2>;
	let mut v109: R<2>;
	let mut v110: R<2>;
	let mut v111: R<2>;
	let mut v112: R<4>;
	let mut v113: R<2>;
	let mut v116: R<2>;
	let mut v117: R<2>;
	let mut v119: R<4>;
	let mut v122: R<2>;
	let mut v124: R<4>;
	let mut v127: R<2>;
	let mut v129: R<4>;
	let mut v130: R<2>;
	let mut v132: R<2>;
	let mut v134: R<4>;
	let mut v153: R<2>;
	let mut v154: R<4>;
	let mut v155: R<2>;
	let mut v156: R<2>;
	let mut v157: R<2>;
	let mut v158: R<2>;
	let mut v159: R<2>;
	let mut v162: R<2>;
	let mut v163: R<2>;
	let mut v164: R<2>;
	let mut v167: R<2>;
	let mut v168: R<2>;
	let mut v177: R<2>;
	let mut v169: R<2>;
	let mut v170: bool;
	let mut v179: R<2>;
	let mut v183: R<2>;
	let mut v185: R<4>;
	let mut v186: R<2>;
	let mut v188: R<2>;
	let mut v189: R<2>;
	let mut v190: R<2>;
	let mut v192: R<2>;
	let mut v193: R<2>;
	let mut v194: R<2>;
	let mut v195: R<2>;
	let mut v196: R<2>;
	let mut v197: R<2>;
	let mut v203: R<2>;
	let mut v205: R<4>;
	let mut v206: R<2>;
	let mut v210: R<2>;
	let mut v212: R<4>;
	let mut v214: R<2>;
	let mut v218: R<2>;
	let mut v222: R<2>;
	let mut v226: R<2>;
	let mut v230: R<4>;
	let mut v1496: u64;
	let mut v232: R<2>;
	let mut v233: bool;
	let mut v235: R<2>;
	let mut v237: R<2>;
	let mut v238: R<2>;
	let mut v239: bool;
	let mut v172: u32;
	let mut v247: R<2>;
	let mut v251: R<2>;
	let mut v255: R<2>;
	let mut v259: R<2>;
	let mut v263: R<2>;
	let mut v267: R<2>;
	let mut v271: R<2>;
	let mut v284: R<2>;
	let mut v285: u32;
	let mut v286: R<2>;
	let mut v287: R<2>;
	let mut v288: R<2>;
	let mut v277: R<2>;
	let mut v278: R<2>;
	let mut v279: R<2>;
	let mut v280: R<2>;
	let mut v242: R<4>;
	let mut v244: R<2>;
	let mut v289: bool;
	let mut v281: R<2>;
	let mut v282: bool;
	let mut v298: R<2>;
	let mut v299: R<2>;
	let mut v300: bool;
	let mut v291: R<2>;
	let mut v292: R<2>;
	let mut v293: R<2>;
	let mut v411: R<2>;
	let mut v412: u32;
	let mut v413: R<4>;
	let mut v414: R<2>;
	let mut v415: R<2>;
	let mut v416: R<2>;
	let mut v417: R<2>;
	let mut v418: R<2>;
	let mut v419: R<2>;
	let mut v303: R<4>;
	let mut v304: R<2>;
	let mut v306: u32;
	let mut v307: u32;
	let mut v308: R<2>;
	let mut v310: R<4>;
	let mut v313: R<2>;
	let mut v314: R<2>;
	let mut v315: R<2>;
	let mut v316: bool;
	let mut v294: R<2>;
	let mut v295: bool;
	let mut v420: bool;
	let mut v319: R<4>;
	let mut v320: R<2>;
	let mut v322: R<2>;
	let mut v323: R<2>;
	let mut v324: R<2>;
	let mut v325: R<2>;
	let mut v328: R<2>;
	let mut v331: R<2>;
	let mut v332: R<2>;
	let mut v333: bool;
	let mut v336: R<2>;
	let mut v337: R<2>;
	let mut v397: R<2>;
	let mut v404: R<2>;
	let mut v406: R<2>;
	let mut v429: R<2>;
	let mut v430: R<2>;
	let mut v431: bool;
	let mut v422: R<2>;
	let mut v423: R<2>;
	let mut v424: R<2>;
	let mut v354: R<2>;
	let mut v339: R<2>;
	let mut v340: R<2>;
	let mut v341: R<2>;
	let mut v342: R<2>;
	let mut v343: R<2>;
	let mut v345: R<2>;
	let mut v346: R<2>;
	let mut v347: R<2>;
	let mut v348: R<2>;
	let mut v349: R<2>;
	let mut v350: bool;
	let mut v434: bool;
	let mut v425: R<2>;
	let mut v426: bool;
	let mut v357: R<2>;
	let mut v360: R<2>;
	let mut v361: R<2>;
	let mut v364: R<2>;
	let mut v367: u32;
	let mut v368: R<2>;
	let mut v373: u32;
	let mut v374: R<2>;
	let mut v376: R<4>;
	let mut v377: R<4>;
	let mut v381: u32;
	let mut v382: R<2>;
	let mut v384: R<4>;
	let mut v385: R<4>;
	let mut v392: R<2>;
	let mut v438: R<2>;
	let mut v441: R<2>;
	let mut v1271: R<2>;
	let mut v1272: bool;
	let mut v442: R<2>;
	let mut v443: R<2>;
	let mut v444: R<2>;
	let mut v445: R<2>;
	let mut v446: bool;
	let mut v1276: R<2>;
	let mut v1282: R<2>;
	let mut v1288: R<2>;
	let mut v1294: R<2>;
	let mut v1300: R<2>;
	let mut v1306: R<2>;
	let mut v1312: R<2>;
	let mut v1318: R<2>;
	let mut v1322: R<2>;
	let mut v1324: R<2>;
	let mut v1325: R<2>;
	let mut v1328: R<2>;
	let mut v1329: R<2>;
	let mut v394: u32;
	let mut v448: bool;
	let mut v451: R<2>;
	let mut v1330: R<2>;
	let mut v1331: bool;
	let mut v472: R<2>;
	let mut v470: R<2>;
	let mut v455: R<4>;
	let mut v456: R<2>;
	let mut v457: R<4>;
	let mut v1494: u64;
	let mut v458: R<4>;
	let mut v1495: u64;
	let mut v460: R<4>;
	let mut v461: R<4>;
	let mut v462: R<2>;
	let mut v464: R<2>;
	let mut v465: R<2>;
	let mut v466: bool;
	let mut v1334: R<2>;
	let mut v1340: R<2>;
	let mut v1346: R<2>;
	let mut v1352: R<2>;
	let mut v1354: R<4>;
	let mut v1359: R<2>;
	let mut v1365: R<2>;
	let mut v1371: R<2>;
	let mut v1377: R<2>;
	let mut v1378: u32;
	let mut v1379: R<2>;
	let mut v1380: R<2>;
	let mut v1381: R<2>;
	let mut v473: R<2>;
	let mut v475: R<2>;
	let mut v476: u32;
	let mut v477: R<2>;
	let mut v665: R<4>;
	let mut v1497: u64;
	let mut v667: R<2>;
	let mut v669: R<2>;
	let mut v670: R<2>;
	let mut v671: R<2>;
	let mut v672: R<2>;
	let mut v673: R<2>;
	let mut v674: R<2>;
	let mut v675: R<2>;
	let mut v678: R<2>;
	let mut v679: R<2>;
	let mut v680: R<2>;
	let mut v681: R<2>;
	let mut v1382: bool;
	let mut v478: bool;
	let mut v682: R<2>;
	let mut v683: R<2>;
	let mut v684: bool;
	let mut v1391: R<2>;
	let mut v1392: R<2>;
	let mut v1393: bool;
	let mut v1384: R<2>;
	let mut v1385: R<2>;
	let mut v1386: R<2>;
	let mut v487: R<2>;
	let mut v491: R<2>;
	let mut v492: R<2>;
	let mut v493: bool;
	let mut v480: R<2>;
	let mut v688: R<2>;
	let mut v689: R<2>;
	let mut v690: R<2>;
	let mut v691: R<2>;
	let mut v692: R<2>;
	let mut v693: R<2>;
	let mut v1396: R<4>;
	let mut v1397: R<2>;
	let mut v1398: R<2>;
	let mut v1400: R<2>;
	let mut v1402: R<2>;
	let mut v1403: R<2>;
	let mut v1404: R<2>;
	let mut v1405: bool;
	let mut v1387: R<2>;
	let mut v1388: bool;
	let mut v496: u64;
	let mut v499: R<2>;
	let mut v500: R<2>;
	let mut v501: R<2>;
	let mut v502: bool;
	let mut v481: R<2>;
	let mut v483: R<2>;
	let mut v484: R<2>;
	let mut v485: bool;
	let mut v698: R<2>;
	let mut v701: R<2>;
	let mut v694: R<2>;
	let mut v695: bool;
	let mut v1408: R<4>;
	let mut v1409: R<2>;
	let mut v1411: R<2>;
	let mut v1412: R<2>;
	let mut v1413: R<2>;
	let mut v1414: R<2>;
	let mut v1415: R<2>;
	let mut v1416: R<2>;
	let mut v1419: R<2>;
	let mut v1422: R<2>;
	let mut v1423: R<2>;
	let mut v1426: R<2>;
	let mut v1427: R<2>;
	let mut v1428: R<2>;
	let mut v1429: R<2>;
	let mut v1485: R<2>;
	let mut v1489: R<2>;
	let mut v1491: R<2>;
	let mut v505: R<2>;
	let mut v506: R<2>;
	let mut v509: R<2>;
	let mut v521: R<2>;
	let mut v522: u32;
	let mut v523: R<2>;
	let mut v702: R<2>;
	let mut v703: R<2>;
	let mut v705: R<2>;
	let mut v706: R<2>;
	let mut v707: R<2>;
	let mut v708: R<2>;
	let mut v710: R<2>;
	let mut v711: R<2>;
	let mut v714: R<2>;
	let mut v716: R<2>;
	let mut v717: u32;
	let mut v718: R<2>;
	let mut v719: R<2>;
	let mut v720: R<2>;
	let mut v721: R<2>;
	let mut v722: R<2>;
	let mut v1268: u32;
	let mut v1431: R<2>;
	let mut v1432: R<2>;
	let mut v1433: R<2>;
	let mut v1434: R<2>;
	let mut v1435: R<2>;
	let mut v1437: R<2>;
	let mut v1438: R<2>;
	let mut v1439: R<2>;
	let mut v1440: R<2>;
	let mut v1441: R<2>;
	let mut v1442: bool;
	let mut v510: R<2>;
	let mut v511: R<2>;
	let mut v512: R<2>;
	let mut v513: R<2>;
	let mut v514: bool;
	let mut v524: bool;
	let mut v723: bool;
	let mut v1446: R<2>;
	let mut v1448: R<2>;
	let mut v1454: R<2>;
	let mut v1460: R<2>;
	let mut v1462: R<4>;
	let mut v1463: R<4>;
	let mut v1468: R<2>;
	let mut v1470: R<4>;
	let mut v1471: R<4>;
	let mut v1478: R<2>;
	let mut v516: u32;
	let mut v529: R<2>;
	let mut v532: R<2>;
	let mut v533: R<2>;
	let mut v534: bool;
	let mut v526: R<2>;
	let mut v734: R<2>;
	let mut v735: R<2>;
	let mut v736: bool;
	let mut v725: R<2>;
	let mut v726: R<2>;
	let mut v727: R<2>;
	let mut v728: R<2>;
	let mut v729: R<2>;
	let mut v537: u64;
	let mut v540: R<2>;
	let mut v541: R<2>;
	let mut v542: R<2>;
	let mut v543: bool;
	let mut v527: R<2>;
	let mut v561: R<2>;
	let mut v562: u32;
	let mut v563: R<2>;
	let mut v739: R<4>;
	let mut v740: R<2>;
	let mut v742: R<2>;
	let mut v743: R<2>;
	let mut v744: R<2>;
	let mut v745: R<2>;
	let mut v746: R<2>;
	let mut v747: bool;
	let mut v730: R<2>;
	let mut v731: bool;
	let mut v1480: u32;
	let mut v546: R<2>;
	let mut v548: R<2>;
	let mut v551: R<2>;
	let mut v564: bool;
	let mut v750: R<2>;
	let mut v751: R<2>;
	let mut v752: R<2>;
	let mut v753: bool;
	let mut v756: R<2>;
	let mut v757: R<2>;
	let mut v777: R<2>;
	let mut v778: R<2>;
	let mut v779: bool;
	let mut v552: R<2>;
	let mut v553: R<2>;
	let mut v554: R<2>;
	let mut v555: R<2>;
	let mut v556: bool;
	let mut v568: R<2>;
	let mut v571: R<2>;
	let mut v572: R<2>;
	let mut v573: bool;
	let mut v566: R<2>;
	let mut v759: R<4>;
	let mut v760: R<2>;
	let mut v762: R<2>;
	let mut v765: R<2>;
	let mut v782: R<2>;
	let mut v783: R<2>;
	let mut v786: R<2>;
	let mut v558: u32;
	let mut v576: u64;
	let mut v580: R<2>;
	let mut v581: R<2>;
	let mut v582: R<2>;
	let mut v583: R<2>;
	let mut v584: bool;
	let mut v766: R<2>;
	let mut v767: R<2>;
	let mut v768: R<2>;
	let mut v770: R<2>;
	let mut v771: R<2>;
	let mut v772: R<2>;
	let mut v774: u32;
	let mut v787: R<2>;
	let mut v788: bool;
	let mut v587: u32;
	let mut v590: R<2>;
	let mut v591: R<2>;
	let mut v594: R<2>;
	let mut v797: R<2>;
	let mut v798: u32;
	let mut v799: R<2>;
	let mut v792: R<2>;
	let mut v793: R<2>;
	let mut v794: R<2>;
	let mut v795: R<2>;
	let mut v595: R<2>;
	let mut v596: R<2>;
	let mut v597: bool;
	let mut v800: bool;
	let mut v601: R<2>;
	let mut v602: u32;
	let mut v603: R<2>;
	let mut v821: bool;
	let mut v802: R<2>;
	let mut v860: R<2>;
	let mut v861: R<2>;
	let mut v862: R<2>;
	let mut v865: R<2>;
	let mut v866: R<2>;
	let mut v867: R<2>;
	let mut v868: R<2>;
	let mut v869: R<2>;
	let mut v870: R<2>;
	let mut v871: R<2>;
	let mut v873: R<2>;
	let mut v875: R<2>;
	let mut v876: R<2>;
	let mut v878: R<2>;
	let mut v879: R<2>;
	let mut v880: bool;
	let mut v883: R<2>;
	let mut v884: R<2>;
	let mut v885: R<2>;
	let mut v886: R<2>;
	let mut v887: R<2>;
	let mut v604: bool;
	let mut v825: R<2>;
	let mut v828: R<2>;
	let mut v803: R<2>;
	let mut v805: R<2>;
	let mut v806: R<2>;
	let mut v807: R<2>;
	let mut v808: R<2>;
	let mut v809: R<2>;
	let mut v810: R<2>;
	let mut v812: R<2>;
	let mut v813: R<2>;
	let mut v814: R<2>;
	let mut v815: R<2>;
	let mut v816: R<2>;
	let mut v817: R<2>;
	let mut v818: R<2>;
	let mut v819: R<2>;
	let mut v892: R<2>;
	let mut v895: R<2>;
	let mut v896: R<2>;
	let mut v897: R<2>;
	let mut v898: bool;
	let mut v888: R<2>;
	let mut v889: R<2>;
	let mut v890: bool;
	let mut v613: bool;
	let mut v606: R<2>;
	let mut v829: R<2>;
	let mut v830: R<2>;
	let mut v831: bool;
	let mut v901: R<2>;
	let mut v902: R<2>;
	let mut v903: bool;
	let mut v906: R<2>;
	let mut v936: R<2>;
	let mut v939: R<2>;
	let mut v940: R<2>;
	let mut v941: bool;
	let mut v617: R<2>;
	let mut v620: R<2>;
	let mut v607: R<2>;
	let mut v609: R<2>;
	let mut v610: R<2>;
	let mut v611: R<2>;
	let mut v837: u64;
	let mut v838: u32;
	let mut v840: bool;
	let mut v920: R<2>;
	let mut v921: R<2>;
	let mut v922: R<2>;
	let mut v923: bool;
	let mut v926: R<2>;
	let mut v909: R<2>;
	let mut v910: R<2>;
	let mut v911: R<2>;
	let mut v912: R<2>;
	let mut v915: R<2>;
	let mut v916: R<2>;
	let mut v918: R<2>;
	let mut v945: R<2>;
	let mut v946: R<2>;
	let mut v947: bool;
	let mut v950: R<2>;
	let mut v951: R<2>;
	let mut v621: R<2>;
	let mut v622: R<2>;
	let mut v623: bool;
	let mut v843: u32;
	let mut v846: R<2>;
	let mut v849: R<2>;
	let mut v929: R<2>;
	let mut v930: R<2>;
	let mut v933: R<2>;
	let mut v927: R<2>;
	let mut v959: R<2>;
	let mut v960: R<2>;
	let mut v962: R<2>;
	let mut v963: R<2>;
	let mut v965: R<2>;
	let mut v966: R<2>;
	let mut v970: R<2>;
	let mut v973: R<2>;
	let mut v952: R<2>;
	let mut v954: R<2>;
	let mut v955: R<2>;
	let mut v956: bool;
	let mut v625: R<2>;
	let mut v628: R<2>;
	let mut v629: R<2>;
	let mut v630: R<2>;
	let mut v635: R<2>;
	let mut v636: R<2>;
	let mut v637: R<2>;
	let mut v638: bool;
	let mut v850: R<2>;
	let mut v851: R<2>;
	let mut v852: R<2>;
	let mut v853: R<2>;
	let mut v854: bool;
	let mut v934: R<2>;
	let mut v975: R<2>;
	let mut v976: R<2>;
	let mut v977: bool;
	let mut v1058: R<2>;
	let mut v1061: R<2>;
	let mut v1062: R<2>;
	let mut v1065: R<2>;
	let mut v641: R<2>;
	let mut v642: R<2>;
	let mut v645: R<2>;
	let mut v856: u32;
	let mut v979: R<4>;
	let mut v980: R<2>;
	let mut v982: R<2>;
	let mut v983: R<2>;
	let mut v984: bool;
	let mut v987: R<2>;
	let mut v1066: R<2>;
	let mut v1068: R<2>;
	let mut v1074: R<2>;
	let mut v1076: R<4>;
	let mut v1081: R<2>;
	let mut v1087: R<2>;
	let mut v1089: R<4>;
	let mut v1090: R<4>;
	let mut v1095: R<2>;
	let mut v1097: R<4>;
	let mut v1098: R<4>;
	let mut v1103: R<2>;
	let mut v1108: R<2>;
	let mut v1109: u32;
	let mut v1110: R<2>;
	let mut v646: R<2>;
	let mut v647: R<2>;
	let mut v648: bool;
	let mut v994: R<4>;
	let mut v995: R<2>;
	let mut v997: R<2>;
	let mut v998: R<2>;
	let mut v999: bool;
	let mut v989: R<2>;
	let mut v990: R<2>;
	let mut v991: R<2>;
	let mut v992: bool;
	let mut v1111: bool;
	let mut v650: R<2>;
	let mut v652: R<2>;
	let mut v655: R<2>;
	let mut v1004: R<2>;
	let mut v1007: R<2>;
	let mut v1009: R<2>;
	let mut v1010: R<2>;
	let mut v1011: R<2>;
	let mut v1012: R<2>;
	let mut v1013: bool;
	let mut v1040: R<2>;
	let mut v1043: R<2>;
	let mut v1149: R<2>;
	let mut v1150: R<2>;
	let mut v1151: bool;
	let mut v1113: R<2>;
	let mut v656: R<2>;
	let mut v657: R<2>;
	let mut v658: R<2>;
	let mut v659: R<2>;
	let mut v660: bool;
	let mut v1017: R<2>;
	let mut v1019: R<2>;
	let mut v1020: R<2>;
	let mut v1022: R<2>;
	let mut v1023: R<2>;
	let mut v1025: R<2>;
	let mut v1026: R<2>;
	let mut v1031: R<2>;
	let mut v1034: R<2>;
	let mut v1048: R<2>;
	let mut v1049: R<2>;
	let mut v1050: R<2>;
	let mut v1051: R<2>;
	let mut v1052: R<2>;
	let mut v1053: R<2>;
	let mut v1054: R<2>;
	let mut v1154: R<4>;
	let mut v1155: R<2>;
	let mut v1156: R<2>;
	let mut v1158: R<2>;
	let mut v1160: R<2>;
	let mut v1162: R<4>;
	let mut v1165: R<2>;
	let mut v1166: R<2>;
	let mut v1167: bool;
	let mut v1115: R<2>;
	let mut v1118: R<2>;
	let mut v1120: R<4>;
	let mut v1122: R<2>;
	let mut v1124: R<2>;
	let mut v1128: R<2>;
	let mut v1129: R<2>;
	let mut v1135: R<2>;
	let mut v1142: R<2>;
	let mut v1144: R<2>;
	let mut v1145: R<2>;
	let mut v1146: R<2>;
	let mut v662: u32;
	let mut v1035: R<2>;
	let mut v1036: R<2>;
	let mut v1037: R<2>;
	let mut v1170: R<4>;
	let mut v1171: R<2>;
	let mut v1172: R<2>;
	let mut v1175: R<2>;
	let mut v1176: R<2>;
	let mut v1177: R<2>;
	let mut v1178: R<2>;
	let mut v1181: R<2>;
	let mut v1183: R<4>;
	let mut v1184: R<2>;
	let mut v1185: R<2>;
	let mut v1186: bool;
	let mut v1189: R<2>;
	let mut v1190: R<2>;
	let mut v1229: R<2>;
	let mut v1230: R<2>;
	let mut v1231: R<2>;
	let mut v1232: R<2>;
	let mut v1233: R<2>;
	let mut v1234: R<2>;
	let mut v1235: bool;
	let mut v1191: R<2>;
	let mut v1193: R<2>;
	let mut v1196: R<2>;
	let mut v1197: R<2>;
	let mut v1200: R<2>;
	let mut v1204: R<2>;
	let mut v1210: R<2>;
	let mut v1212: R<4>;
	let mut v1213: R<4>;
	let mut v1218: R<2>;
	let mut v1220: R<4>;
	let mut v1221: R<4>;
	let mut v1226: R<2>;
	let mut v1227: bool;
	let mut v1239: R<2>;
	let mut v1242: R<2>;
	let mut v1243: R<2>;
	let mut v1244: R<2>;
	let mut v1245: bool;
	let mut v1265: u32;
	let mut v1248: R<2>;
	let mut v1251: R<2>;
	let mut v1252: bool;
	let mut v1255: R<2>;
	let mut v1256: R<2>;
	let mut v1259: R<2>;
	let mut v1262: R<2>;
	'b5: {
		v25 = k;
		v34 = R([vdupq_n_u32(0); 2]);
		v36 = 0u32;
		v56 = (((a0.wrapping_add(204u64) as u64)) as *const u32).read_unaligned();
		v57 = fla((fp as u64).wrapping_add(8704), 56);
		v58 = i9a521342591e4e8d(cx, fp.wrapping_add(22528), v25, splat64(a0 as u64), splat64(a1 as u64), a2, a3, v57);
		v60 = ceq_r(v58, R([vdupq_n_u32(0); 2]));
		v61 = and_r(v25, v60);
		v62 = bic_r(v25, v61);
		v63 = any(&v62);
		if v63 {
			'b6: {
				v65 = ld_u64(((fp as u64).wrapping_add(8704)) as *const u8, iota(0), 56);
				v66 = fla((fp as u64).wrapping_add(8712), 56);
				v67 = ld_u64(((fp as u64).wrapping_add(8712)) as *const u8, iota(0), 56);
				v68 = fla((fp as u64).wrapping_add(8752), 56);
				v69 = ld_u32(((fp as u64).wrapping_add(8752)) as *const u8, iota(0), 56);
				v70 = fla((fp as u64).wrapping_add(8732), 56);
				v71 = ld_u32(((fp as u64).wrapping_add(8732)) as *const u8, iota(0), 56);
				v72 = ceq_r(v71, splat(0u32 as u32));
				v73 = v72;
				v74 = and_r(v62, v73);
				v75 = any(&v74);
				if v75 {
					v80 = i38a56d3039c40ae1(cx, fp.wrapping_add(22528), v74, a0, a1, v65, v67);
					v81 = bsl_r(v74, v80, v72);
					v84 = v81;
					break 'b6;
				} else {
					v84 = v72;
					break 'b6;
				}
			}
			v85 = i27b9e5e696368afa(cx, fp.wrapping_add(22528), v62, splat64(a1 as u64), v57);
			v86 = i9b62774b90366c3f(cx, fp.wrapping_add(22528), v62, splat64(a0 as u64), splat64(a1 as u64), v57);
			v87 = i5332ff08546728ce(cx, fp.wrapping_add(22528), v62, splat64(a1 as u64), v57);
			v89 = (((a1.wrapping_add(424u64) as u64)) as *const u32).read_unaligned();
			v90 = (v89 as i64);
			v92 = (((a1.wrapping_add(420u64) as u64)) as *const u32).read_unaligned();
			v93 = (v92 as i64);
			v95 = (((a1.wrapping_add(428u64) as u64)) as *const u32).read_unaligned();
			v96 = (v95 as i64);
			(v98, v99, v100, v101) = (v62, 0u32, splat(0u32 as u32), splat(4294967295u32 as u32));
			'l7: loop {
				'b12: {
					v102 = any(&v98);
					if v102 {
						v138 = clt_r(splat(v99 as u32), v69);
						v139 = and_r(v98, v138);
						v140 = any(&v139);
						if v140 {
							'b17: {
								v143 = i0e636de471a0619c(cx, fp.wrapping_add(22528), v139, splat64(a0 as u64), splat64(a1 as u64), v57, splat(v99 as u32));
								v144 = i4600637c43862907(cx, fp.wrapping_add(22528), v139, splat64(a0 as u64), splat64(a1 as u64), v57, v143);
								v145 = ic23b52e6a1337d0b(cx, fp.wrapping_add(22528), v139, a1, v144);
								v147 = ceq_r(v145, R([vdupq_n_u32(0); 2]));
								v148 = and_r(v139, v147);
								v149 = any(&v148);
								if v149 {
									v153 = bsl_r(v148, add_r(v100, splat(1u32 as u32)), v100);
									v154 = fla((fp as u64).wrapping_add(8748), 56);
									v155 = ld_u32(((fp as u64).wrapping_add(8748)) as *const u8, iota(0), 56);
									v156 = cgt_r(v155, splat(0u32 as u32));
									v157 = v156;
									v158 = and_r(v148, v157);
									v159 = ld_u32(((fp as u64).wrapping_add(8748)) as *const u8, iota(0), 56);
									v162 = and_r(v156, ceq_r(v153, v159));
									v163 = and_r(v148, v162);
									v164 = bsl_r(v163, splat(v99 as u32), v101);
									(v167, v168) = (v153, v164);
									break 'b17;
								} else {
									(v167, v168) = (v100, v101);
									break 'b17;
								}
							}
							v169 = bic_r(v139, v61);
							v170 = any(&v169);
							if v170 {
								v172 = v99.wrapping_add(1u32);
								(v98, v99, v100, v101) = (v169, v172, v167, v168);
								continue 'l7;
							} else {
								(v104, v105) = (v167, v168);
								break 'b12;
							}
						} else {
							(v104, v105) = (v100, v101);
							break 'b12;
						}
					} else {
						(v104, v105) = (v100, v101);
						break 'b12;
					}
				}
				'b18: {
					v106 = ld_u32(((fp as u64).wrapping_add(8732)) as *const u8, iota(0), 56);
					v107 = ceq_r(v106, splat(0u32 as u32));
					v108 = ceq_r(v84, R([vdupq_n_u32(0); 2]));
					v109 = and_r(v107, v108);
					v110 = v109;
					v111 = and_r(v62, v110);
					v112 = fla((fp as u64).wrapping_add(8748), 56);
					v113 = ld_u32(((fp as u64).wrapping_add(8748)) as *const u8, iota(0), 56);
					v116 = and_r(v109, ceq_r(v113, add_r(v104, splat(1u32 as u32))));
					v117 = add_r(a4, splat(0u32 as u32));
					v119 = add64(splat64(a1 as u64), cat_w(v117, R([vdupq_n_u32(0); 2])));
					stg_u32_o((0u64.wrapping_add((a1 as u64))) as *mut u8, v117, 1, v62, (lo::<2, 4>(v65)));
					v122 = add_r(a4, splat(4u32 as u32));
					v124 = add64(splat64(a1 as u64), cat_w(v122, R([vdupq_n_u32(0); 2])));
					stg_u32_o((0u64.wrapping_add((a1 as u64))) as *mut u8, v122, 1, v62, (lo::<2, 4>(v67)));
					v127 = add_r(a4, splat(8u32 as u32));
					v129 = add64(splat64(a1 as u64), cat_w(v127, R([vdupq_n_u32(0); 2])));
					v130 = lo::<2, 4>(v85);
					stg_u32_o((0u64.wrapping_add((a1 as u64))) as *mut u8, v127, 1, v62, v130);
					v132 = add_r(a4, splat(12u32 as u32));
					v134 = add64(splat64(a1 as u64), cat_w(v132, R([vdupq_n_u32(0); 2])));
					if ((v56 == 4294967295u32)) {
						v177 = splat(4294967295u32 as u32);
						break 'b18;
					} else {
						if v63 {
							v235 = ibc0b3672d10f84a0(cx, fp.wrapping_add(30720), v62, splat64(a0 as u64), v56, 0u32, v65);
							v237 = ceq_r(v235, splat(4294967295u32 as u32));
							v238 = bic_r(v62, v237);
							v239 = any(&v238);
							if v239 {
								v242 = ie86b9a480c4ed17b(cx, fp.wrapping_add(30720), v238, a0, v56, v235, 1u32);
								v244 = bsl_r(v238, (lo::<2, 4>(v242)), splat(4294967295u32 as u32));
								v177 = v244;
								break 'b18;
							} else {
								v177 = splat(4294967295u32 as u32);
								break 'b18;
							}
						} else {
							v177 = splat(v36 as u32);
							break 'b18;
						}
					}
				}
				'b28: {
					stg_u32_o((0u64.wrapping_add((a1 as u64))) as *mut u8, v132, 1, v62, v177);
					v179 = add_r(a4, splat(16u32 as u32));
					stg_u32_o((0u64.wrapping_add((a1 as u64))) as *mut u8, v179, 1, v62, v105);
					v183 = add_r(a4, splat(20u32 as u32));
					v185 = add64(splat64(a1 as u64), cat_w(v183, R([vdupq_n_u32(0); 2])));
					v186 = ld_u32(((fp as u64).wrapping_add(8732)) as *const u8, iota(0), 56);
					v188 = ceq_r(v186, splat(1u32 as u32));
					v189 = bic_r(v62, v188);
					v190 = ld_u32(((fp as u64).wrapping_add(8732)) as *const u8, iota(0), 56);
					v192 = ceq_r(v190, splat(2u32 as u32));
					v193 = bic_r(v189, v192);
					v194 = v84;
					v195 = bic_r(v193, v194);
					v196 = v116;
					v197 = bic_r(v195, v196);
					stg_u32_o((0u64.wrapping_add((a1 as u64))) as *mut u8, v183, 1, v62, bsl_r(v189, bsl_r(v193, bsl_r(v195, bsl_r(v197, splat(1u32 as u32), splat(2u32 as u32)), splat(0u32 as u32)), splat(4u32 as u32)), splat(3u32 as u32)));
					v203 = add_r(a4, splat(24u32 as u32));
					v205 = add64(splat64(a1 as u64), cat_w(v203, R([vdupq_n_u32(0); 2])));
					v206 = bic_r(v62, v196);
					stg_u32_o((0u64.wrapping_add((a1 as u64))) as *mut u8, v203, 1, v62, add_r(v69, bsl_r(v206, splat(0u32 as u32), splat(1u32 as u32))));
					v210 = add_r(a4, splat(28u32 as u32));
					v212 = add64(splat64(a1 as u64), cat_w(v210, R([vdupq_n_u32(0); 2])));
					{ let i = words2(v210); stj_u32(v62, splat(0u32 as u32), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
					v214 = add_r(a4, splat(32u32 as u32));
					stg_u32_o((0u64.wrapping_add((a1 as u64))) as *mut u8, v214, 1, v62, v86);
					v218 = add_r(a4, splat(36u32 as u32));
					stg_u32_o((0u64.wrapping_add((a1 as u64))) as *mut u8, v218, 1, v62, a2);
					v222 = add_r(a4, splat(40u32 as u32));
					stg_u32_o((0u64.wrapping_add((a1 as u64))) as *mut u8, v222, 1, v62, a3);
					v226 = add_r(a4, splat(44u32 as u32));
					stg_u32_o((0u64.wrapping_add((a1 as u64))) as *mut u8, v226, 1, v62, splat(0u32 as u32));
					v230 = fla((fp as u64).wrapping_add(14080), 4);
					v1496 = (fp as u64).wrapping_add(14080);
					{ let v = splat(0u32 as u32); { let o: R<2> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(14080)).wrapping_add(0) as *const u32).add(4 * r)))); let w: R<2> = bsl_r(v62, v, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(14080)).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } }
					v232 = and_r(v62, v196);
					v233 = any(&v232);
					if v233 {
						v247 = add_r(a4, splat(48u32 as u32));
						stg_u32_o((0u64.wrapping_add((a1 as u64))) as *mut u8, v247, 1, v232, splat(7u32 as u32));
						v251 = add_r(a4, splat(52u32 as u32));
						stg_u32_o((0u64.wrapping_add((a1 as u64))) as *mut u8, v251, 1, v232, v130);
						v255 = add_r(a4, splat(56u32 as u32));
						stg_u32_o((0u64.wrapping_add((a1 as u64))) as *mut u8, v255, 1, v232, v86);
						v259 = add_r(a4, splat(60u32 as u32));
						stg_u32_o((0u64.wrapping_add((a1 as u64))) as *mut u8, v259, 1, v232, splat(511u32 as u32));
						v263 = add_r(a4, splat(64u32 as u32));
						stg_u32_o((0u64.wrapping_add((a1 as u64))) as *mut u8, v263, 1, v232, splat(4294967295u32 as u32));
						v267 = add_r(a4, splat(68u32 as u32));
						stg_u32_o((0u64.wrapping_add((a1 as u64))) as *mut u8, v267, 1, v232, splat(4294967295u32 as u32));
						v271 = add_r(a4, splat(72u32 as u32));
						stg_u32_o((0u64.wrapping_add((a1 as u64))) as *mut u8, v271, 1, v232, splat(0u32 as u32));
						(v284, v285, v286, v287, v288) = (v232, 0u32, splat(0u32 as u32), v61, splat(0u32 as u32));
						'l27: loop {
							'b35: {
								v289 = any(&v284);
								if v289 {
									v298 = clt_r(splat(v285 as u32), v86);
									v299 = and_r(v284, v298);
									v300 = any(&v299);
									if v300 {
										'b45: {
											v303 = fla((fp as u64).wrapping_add(15360), 8);
											v304 = i1da8c276351c8d02(cx, fp.wrapping_add(22528), v299, splat64(a0 as u64), splat64(a1 as u64), v57, v285, v303);
											v306 = 20u32.wrapping_add(4u32.wrapping_mul(v285));
											v307 = 4u32.wrapping_mul(v306);
											v308 = add_r(a4, splat(v307 as u32));
											v310 = add64(splat64(a1 as u64), cat_w(v308, R([vdupq_n_u32(0); 2])));
											{ let i = words2(v308); stj_u32(v299, splat(0u32 as u32), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
											v313 = ceq_r(v304, splat(1u32 as u32));
											v314 = and_r(v299, v313);
											v315 = bic_r(v299, v313);
											v316 = any(&v314);
											if v316 {
												v319 = ld64n((fp as u64).wrapping_add(15360) as u64);
												v320 = ibf9ea962ff9eab33(cx, fp.wrapping_add(22528), v314, a1, a4, splat(v306 as u32), v319);
												v322 = cne_r(v320, splat(4294967295u32 as u32));
												v323 = and_r(v314, v322);
												v324 = bic_r(v314, v322);
												v325 = bsl_r(v323, splat(3u32 as u32), v304);
												v328 = add_r(a4, mul_r(splat(4u32 as u32), add_r(v320, splat(1u32 as u32))));
												v331 = ld_u32(base_on(&v323, 0u64.wrapping_add((a1 as u64))), ix_on(v323, v328), 1);
												v332 = bsl_r(v323, v331, splat(0u32 as u32));
												v333 = any(&v324);
												if v333 {
													v354 = bsl_r(v324, splat(((65024u32 | v285.wrapping_shl(16u32 as u32))) as u32), v332);
													(v336, v337) = (v325, v354);
													break 'b45;
												} else {
													(v336, v337) = (v325, v332);
													break 'b45;
												}
											} else {
												(v336, v337) = (v304, splat(0u32 as u32));
												break 'b45;
											}
										}
										'b55: {
											v339 = ceq_r(v336, splat(6u32 as u32));
											v340 = and_r(v315, v339);
											v341 = bic_r(v315, v339);
											v342 = bsl_r(v340, splat(6u32 as u32), v286);
											v343 = orr_r(v287, v340);
											v345 = ceq_r(v336, splat(0u32 as u32));
											v346 = and_r(v341, v345);
											v347 = bsl_r(v346, splat(8u32 as u32), v342);
											v348 = orr_r(v343, v346);
											v349 = bic_r(v299, v348);
											v350 = any(&v349);
											if v350 {
												v357 = ceq_r(v336, splat(4u32 as u32));
												v360 = orr_r(v357, ceq_r(v336, splat(5u32 as u32)));
												v361 = and_r(v349, v360);
												v364 = bsl_r(v361, orr_r(v288, splat(1u32.wrapping_shl(v285 as u32) as u32)), v288);
												{ let i = words2(v308); stj_u32(v349, v336, |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
												v367 = 4u32.wrapping_mul(v306.wrapping_add(1u32));
												v368 = add_r(a4, splat(v367 as u32));
												{ let i = words2(v368); stj_u32(v349, v337, |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
												v373 = 4u32.wrapping_mul(v306.wrapping_add(2u32));
												v374 = add_r(a4, splat(v373 as u32));
												v376 = add64(splat64(a1 as u64), cat_w(v374, R([vdupq_n_u32(0); 2])));
												v377 = ld64n((fp as u64).wrapping_add(15360) as u64);
												{ let i = words2(v374); stj_u32(v349, (lo::<2, 4>(v377)), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
												v381 = 4u32.wrapping_mul(v306.wrapping_add(3u32));
												v382 = add_r(a4, splat(v381 as u32));
												v384 = add64(splat64(a1 as u64), cat_w(v382, R([vdupq_n_u32(0); 2])));
												v385 = ld64n((fp as u64).wrapping_add(15360) as u64);
												{ let i = words2(v382); stj_u32(v349, (lo::<2, 4>(shr64(v385, (32u64 as u32) % 64))), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
												v392 = v364;
												break 'b55;
											} else {
												v392 = v288;
												break 'b55;
											}
										}
										if v350 {
											v394 = v285.wrapping_add(1u32);
											(v284, v285, v286, v287, v288) = (v349, v394, v347, v348, v392);
											continue 'l27;
										} else {
											(v291, v292, v293) = (v348, v392, v347);
											break 'b35;
										}
									} else {
										(v291, v292, v293) = (v287, v288, v286);
										break 'b35;
									}
								} else {
									(v291, v292, v293) = (v287, v288, v286);
									break 'b35;
								}
							}
							v294 = bic_r(v232, v291);
							v295 = any(&v294);
							if v295 {
								v397 = add_r(a4, splat(76u32 as u32));
								stg_u32_o((0u64.wrapping_add((a1 as u64))) as *mut u8, v397, 1, v294, v292);
								v404 = bsl_r(v294, add_r(splat(12u32 as u32), add_r(splat(8u32 as u32), mul_r(splat(4u32 as u32), v86))), splat(12u32 as u32));
								{ let v = splat(1u32 as u32); { let o: R<2> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(14080)).wrapping_add(0) as *const u32).add(4 * r)))); let w: R<2> = bsl_r(v294, v, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(14080)).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } }
								v406 = bsl_r(v294, splat(if false { u32::MAX } else { 0 }), splat(if true { u32::MAX } else { 0 }));
								(v277, v278, v279, v280) = (v291, v404, v293, v406);
								break 'b28;
							} else {
								(v277, v278, v279, v280) = (v291, splat(12u32 as u32), v293, splat(if true { u32::MAX } else { 0 }));
								break 'b28;
							}
						}
					} else {
						(v277, v278, v279, v280) = (v61, splat(12u32 as u32), splat(0u32 as u32), splat(if true { u32::MAX } else { 0 }));
						break 'b28;
					}
				}
				v281 = bic_r(v62, v277);
				v282 = any(&v281);
				if v282 {
					(v411, v412, v413, v414, v415, v416, v417, v418, v419) = (v281, 0u32, splat64(0u64 as u64), v278, v277, v279, splat(v36 as u32), splat(v36 as u32), v280);
					'l36: loop {
						'b48: {
							v420 = any(&v411);
							if v420 {
								v429 = clt_r(splat(v412 as u32), v69);
								v430 = and_r(v411, v429);
								v431 = any(&v430);
								if v431 {
									'b56: {
										v434 = (v412 == 0u32);
										if v434 {
											v438 = bsl_r(v430, cne_r(v105, splat(4294967295u32 as u32)), splat(if v434 { u32::MAX } else { 0 }));
											v441 = v438;
											break 'b56;
										} else {
											v441 = splat(if v434 { u32::MAX } else { 0 });
											break 'b56;
										}
									}
									'b66: {
										v442 = v441;
										v443 = and_r(v430, v442);
										v444 = bic_r(v430, v442);
										v445 = bsl_r(v443, v105, splat(4294967295u32 as u32));
										v446 = any(&v444);
										if v446 {
											'b69: {
												v448 = (v412 > 0u32);
												if v448 {
													v472 = splat(if v448 { u32::MAX } else { 0 });
													break 'b69;
												} else {
													v470 = bsl_r(v444, cne_r(v105, splat(4294967295u32 as u32)), splat(if v448 { u32::MAX } else { 0 }));
													v472 = v470;
													break 'b69;
												}
											}
											v473 = orr_r(v472, v116);
											(v475, v476, v477) = (v444, 0u32, v445);
											'l73: loop {
												'b86: {
													v478 = any(&v475);
													if v478 {
														v487 = clt_r(splat(v476 as u32), v69);
														v491 = and_r(and_r(v487, ceq_r(v477, splat(4294967295u32 as u32))), v473);
														v492 = and_r(v475, v491);
														v493 = any(&v492);
														if v493 {
															'b102: {
																v496 = (v476 as u64);
																v499 = eq64(and_r(shr64(v413, (v496 as u32) % 64), splat64(1u64 as u64)), splat64(0u64 as u64));
																v500 = v499;
																v501 = and_r(v492, v500);
																v502 = any(&v501);
																if v502 {
																	v505 = i70c0029ba64183a2(cx, fp.wrapping_add(22528), v501, splat64(a0 as u64), splat64(a1 as u64), v57, a4, v414, v476, v84, v116, v85);
																	v506 = bsl_r(v501, v505, v499);
																	v509 = v506;
																	break 'b102;
																} else {
																	v509 = v499;
																	break 'b102;
																}
															}
															v510 = v509;
															v511 = and_r(v492, v510);
															v512 = bsl_r(v511, splat(v476 as u32), v477);
															v513 = bic_r(v492, v415);
															v514 = any(&v513);
															if v514 {
																v516 = v476.wrapping_add(1u32);
																(v475, v476, v477) = (v513, v516, v512);
																continue 'l73;
															} else {
																v480 = v512;
																break 'b86;
															}
														} else {
															v480 = v477;
															break 'b86;
														}
													} else {
														v480 = v477;
														break 'b86;
													}
												}
												v481 = bic_r(v444, v415);
												v483 = ceq_r(v480, splat(4294967295u32 as u32));
												v484 = and_r(v481, v483);
												v485 = any(&v484);
												if v485 {
													(v521, v522, v523) = (v484, 0u32, v480);
													'l103: loop {
														'b116: {
															v524 = any(&v521);
															if v524 {
																v529 = clt_r(splat(v522 as u32), v69);
																v532 = and_r(v529, ceq_r(v523, splat(4294967295u32 as u32)));
																v533 = and_r(v521, v532);
																v534 = any(&v533);
																if v534 {
																	'b129: {
																		v537 = (v522 as u64);
																		v540 = eq64(and_r(shr64(v413, (v537 as u32) % 64), splat64(1u64 as u64)), splat64(0u64 as u64));
																		v541 = v540;
																		v542 = and_r(v533, v541);
																		v543 = any(&v542);
																		if v543 {
																			v546 = iedba6692b499f0b8(cx, fp.wrapping_add(22528), v542, splat64(a0 as u64), splat64(a1 as u64), v57, splat(v522 as u32), v413, a4, v414);
																			v548 = bsl_r(v542, ceq_r(v546, R([vdupq_n_u32(0); 2])), v540);
																			v551 = v548;
																			break 'b129;
																		} else {
																			v551 = v540;
																			break 'b129;
																		}
																	}
																	v552 = v551;
																	v553 = and_r(v533, v552);
																	v554 = bsl_r(v553, splat(v522 as u32), v523);
																	v555 = bic_r(v533, v415);
																	v556 = any(&v555);
																	if v556 {
																		v558 = v522.wrapping_add(1u32);
																		(v521, v522, v523) = (v555, v558, v554);
																		continue 'l103;
																	} else {
																		v526 = v554;
																		break 'b116;
																	}
																} else {
																	v526 = v523;
																	break 'b116;
																}
															} else {
																v526 = v523;
																break 'b116;
															}
														}
														v527 = bic_r(v484, v415);
														(v561, v562, v563) = (v527, 0u32, v526);
														'l124: loop {
															'b141: {
																v564 = any(&v561);
																if v564 {
																	v568 = clt_r(splat(v562 as u32), v69);
																	v571 = and_r(v568, ceq_r(v563, splat(4294967295u32 as u32)));
																	v572 = and_r(v561, v571);
																	v573 = any(&v572);
																	if v573 {
																		v576 = (v562 as u64);
																		v580 = eq64(and_r(shr64(v413, (v576 as u32) % 64), splat64(1u64 as u64)), splat64(0u64 as u64));
																		v581 = and_r(v572, v580);
																		v582 = bsl_r(v581, splat(v562 as u32), v563);
																		v583 = bic_r(v572, v415);
																		v584 = any(&v583);
																		if v584 {
																			v587 = v562.wrapping_add(1u32);
																			(v561, v562, v563) = (v583, v587, v582);
																			continue 'l124;
																		} else {
																			v566 = v582;
																			break 'b141;
																		}
																	} else {
																		v566 = v563;
																		break 'b141;
																	}
																} else {
																	v566 = v563;
																	break 'b141;
																}
															}
															'b152: {
																if a7 {
																	v590 = i55acd0c7eae5d5e3(cx, fp.wrapping_add(22528), v527, splat64(a0 as u64), splat64(a1 as u64), v57, v566);
																	v591 = bsl_r(v527, v590, splat(if a7 { u32::MAX } else { 0 }));
																	v594 = v591;
																	break 'b152;
																} else {
																	v594 = splat(if a7 { u32::MAX } else { 0 });
																	break 'b152;
																}
															}
															v595 = v594;
															v596 = and_r(v527, v595);
															v597 = any(&v596);
															if v597 {
																(v601, v602, v603) = (v596, 0u32, splat(4294967295u32 as u32));
																'l161: loop {
																	'b177: {
																		v604 = any(&v601);
																		if v604 {
																			'b185: {
																				v613 = (v602 < 64u32);
																				if v613 {
																					v617 = bsl_r(v601, ceq_r(v603, splat(4294967295u32 as u32)), splat(if v613 { u32::MAX } else { 0 }));
																					v620 = v617;
																					break 'b185;
																				} else {
																					v620 = splat(if v613 { u32::MAX } else { 0 });
																					break 'b185;
																				}
																			}
																			v621 = v620;
																			v622 = and_r(v601, v621);
																			v623 = any(&v622);
																			if v623 {
																				'b208: {
																					v625 = add_r(a6, splat(v602 as u32));
																					v628 = ld_u8((0u64.wrapping_add((a5 as u64))) as *const u8, ix_on(v622, v625), 1);
																					v629 = v628;
																					v630 = clt_r(v629, v69);
																					v635 = and_r(v630, eq64(and_r(shrv64(v413, and_r(lo::<2, 4>(cat_w(v628, R([vdupq_n_u32(0); 2]))), splat(63))), splat64(1u64 as u64)), splat64(0u64 as u64)));
																					v636 = v635;
																					v637 = and_r(v622, v636);
																					v638 = any(&v637);
																					if v638 {
																						v641 = i55acd0c7eae5d5e3(cx, fp.wrapping_add(22528), v637, splat64(a0 as u64), splat64(a1 as u64), v57, v629);
																						v642 = bsl_r(v637, v641, v635);
																						v645 = v642;
																						break 'b208;
																					} else {
																						v645 = v635;
																						break 'b208;
																					}
																				}
																				'b221: {
																					v646 = v645;
																					v647 = and_r(v622, v646);
																					v648 = any(&v647);
																					if v648 {
																						v650 = iedba6692b499f0b8(cx, fp.wrapping_add(22528), v647, splat64(a0 as u64), splat64(a1 as u64), v57, v629, v413, a4, v414);
																						v652 = bsl_r(v647, ceq_r(v650, R([vdupq_n_u32(0); 2])), v645);
																						v655 = v652;
																						break 'b221;
																					} else {
																						v655 = v645;
																						break 'b221;
																					}
																				}
																				v656 = v655;
																				v657 = and_r(v622, v656);
																				v658 = bsl_r(v657, v629, v603);
																				v659 = bic_r(v622, v415);
																				v660 = any(&v659);
																				if v660 {
																					v662 = v602.wrapping_add(1u32);
																					(v601, v602, v603) = (v659, v662, v658);
																					continue 'l161;
																				} else {
																					v606 = v658;
																					break 'b177;
																				}
																			} else {
																				v606 = v603;
																				break 'b177;
																			}
																		} else {
																			v606 = v603;
																			break 'b177;
																		}
																	}
																	v607 = bic_r(v596, v415);
																	v609 = cne_r(v606, splat(4294967295u32 as u32));
																	v610 = and_r(v607, v609);
																	v611 = bsl_r(v610, v606, v566);
																	v451 = v611;
																	break 'b66;
																}
															} else {
																v451 = v566;
																break 'b66;
															}
														}
													}
												} else {
													v451 = v480;
													break 'b66;
												}
											}
										} else {
											v451 = v445;
											break 'b66;
										}
									}
									'b74: {
										v455 = bsl_w(v430, orr_r(v413, shlv64(splat64(1u64 as u64), and_r(lo::<2, 4>(cat_w(v451, R([vdupq_n_u32(0); 2]))), splat(63)))), v413);
										v456 = i0e636de471a0619c(cx, fp.wrapping_add(22528), v430, splat64(a0 as u64), splat64(a1 as u64), v57, v451);
										v457 = fla((fp as u64).wrapping_add(15616), 4);
										v1494 = (fp as u64).wrapping_add(15616);
										v458 = fla((fp as u64).wrapping_add(15872), 4);
										v1495 = (fp as u64).wrapping_add(15872);
										i08a894e2a38de81c(cx, fp.wrapping_add(22528), v430, splat64(a0 as u64), splat64(a1 as u64), v57, v456, v1494, v1495);
										v460 = i4600637c43862907(cx, fp.wrapping_add(22528), v430, splat64(a0 as u64), splat64(a1 as u64), v57, v456);
										v461 = ia9d0e4907900e562(cx, fp.wrapping_add(22528), v430, splat64(a0 as u64), splat64(a1 as u64), v57, v456);
										v462 = i61a85e0e95d12466(cx, fp.wrapping_add(22528), v430, splat64(a0 as u64), splat64(a1 as u64), v57, v456);
										v464 = eq64(v460, splat64(v96 as u64));
										v465 = and_r(v430, v464);
										v466 = any(&v465);
										if v466 {
											v665 = fla((fp as u64).wrapping_add(16896), 4);
											v1497 = (fp as u64).wrapping_add(16896);
											{ let v = v414; { let o: R<2> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(16896)).wrapping_add(0) as *const u32).add(4 * r)))); let w: R<2> = bsl_r(v465, v, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(16896)).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } }
											v667 = i533ae9c83636aaca(cx, fp.wrapping_add(22528), v465, splat64(a0 as u64), splat64(a1 as u64), a4, v414, v65, v67, v456, v1496, v1497);
											v669 = cne_r(v667, splat(0u32 as u32));
											v670 = and_r(v465, v669);
											v671 = bsl_r(v670, v667, v416);
											v672 = orr_r(v415, v670);
											v673 = bic_r(v465, v672);
											v674 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((fp as u64).wrapping_add(16896)).wrapping_add(0) as *const u32).add(4 * r))));
											v675 = bsl_r(v673, v674, v414);
											(v678, v679, v680, v681) = (v673, v672, v675, v671);
											break 'b74;
										} else {
											(v678, v679, v680, v681) = (v34, v415, v414, v416);
											break 'b74;
										}
									}
									'b89: {
										v682 = bic_r(v430, v678);
										v683 = bic_r(v682, v679);
										v684 = any(&v683);
										if v684 {
											'b98: {
												if v434 {
													v698 = bsl_r(v683, cne_r(v105, splat(4294967295u32 as u32)), splat(if v434 { u32::MAX } else { 0 }));
													v701 = v698;
													break 'b98;
												} else {
													v701 = splat(if v434 { u32::MAX } else { 0 });
													break 'b98;
												}
											}
											v702 = ceq_r(v105, splat(4294967295u32 as u32));
											v703 = eq64(v460, splat64(v90 as u64));
											v705 = orr_r(v702, v703);
											v706 = bic_r(v683, v705);
											v707 = v701;
											v708 = bic_r(v706, v707);
											v710 = clt_r(v451, v105);
											v711 = bic_r(v708, v710);
											v714 = bsl_r(v706, bsl_r(v708, bsl_r(v711, splat(3u32 as u32), splat(4u32 as u32)), splat(2u32 as u32)), splat(0u32 as u32));
											(v716, v717, v718, v719, v720, v721, v722) = (v683, 0u32, v681, v679, splat(if false { u32::MAX } else { 0 }), splat(if false { u32::MAX } else { 0 }), v418);
											'l104: loop {
												'b119: {
													v723 = any(&v716);
													if v723 {
														v734 = clt_r(splat(v717 as u32), v462);
														v735 = and_r(v716, v734);
														v736 = any(&v735);
														if v736 {
															'b134: {
																v739 = fla((fp as u64).wrapping_add(18176), 8);
																v740 = i68f82875b04be4f6(cx, fp.wrapping_add(22528), v735, splat64(a0 as u64), splat64(a1 as u64), v57, v456, splat(v717 as u32), v739);
																v742 = ceq_r(v740, splat(0u32 as u32));
																v743 = and_r(v735, v742);
																v744 = bsl_r(v743, splat(8u32 as u32), v718);
																v745 = orr_r(v719, v743);
																v746 = bic_r(v735, v745);
																v747 = any(&v746);
																if v747 {
																	'b142: {
																		v750 = ceq_r(v740, splat(1u32 as u32));
																		v751 = v750;
																		v752 = and_r(v746, v751);
																		v753 = any(&v752);
																		if v753 {
																			v759 = ld64n((fp as u64).wrapping_add(18176) as u64);
																			v760 = ibf9ea962ff9eab33(cx, fp.wrapping_add(22528), v752, a1, a4, v680, v759);
																			v762 = bsl_r(v752, ceq_r(v760, splat(4294967295u32 as u32)), v750);
																			v765 = v762;
																			break 'b142;
																		} else {
																			v765 = v750;
																			break 'b142;
																		}
																	}
																	v766 = v765;
																	v767 = and_r(v746, v766);
																	v768 = bsl_r(v767, splat(if true { u32::MAX } else { 0 }), v720);
																	v770 = ceq_r(v740, splat(6u32 as u32));
																	v771 = and_r(v746, v770);
																	v772 = bsl_r(v771, splat(if true { u32::MAX } else { 0 }), v721);
																	(v756, v757) = (v768, v772);
																	break 'b134;
																} else {
																	(v756, v757) = (v720, v721);
																	break 'b134;
																}
															}
															if v747 {
																v774 = v717.wrapping_add(1u32);
																(v716, v717, v718, v719, v720, v721, v722) = (v746, v774, v744, v745, v756, v757, v740);
																continue 'l104;
															} else {
																(v725, v726, v727, v728, v729) = (v745, v744, v756, v757, v740);
																break 'b119;
															}
														} else {
															(v725, v726, v727, v728, v729) = (v719, v718, v720, v721, v722);
															break 'b119;
														}
													} else {
														(v725, v726, v727, v728, v729) = (v719, v718, v720, v721, v722);
														break 'b119;
													}
												}
												v730 = bic_r(v683, v725);
												v731 = any(&v730);
												if v731 {
													'b145: {
														v777 = v703;
														v778 = bic_r(v730, v777);
														v779 = any(&v778);
														if v779 {
															v782 = i6cff221b3d515d62(cx, fp.wrapping_add(22528), v778, a1, v461, v462);
															v783 = bsl_r(v778, v782, splat(4294967295u32 as u32));
															v786 = v783;
															break 'b145;
														} else {
															v786 = splat(4294967295u32 as u32);
															break 'b145;
														}
													}
													'b154: {
														v787 = and_r(v730, v777);
														v788 = any(&v787);
														if v788 {
															(v797, v798, v799) = (v787, 0u32, splat(4294967295u32 as u32));
															'l153: loop {
																'b164: {
																	v800 = any(&v797);
																	if v800 {
																		'b170: {
																			v821 = (v798 < 6u32);
																			if v821 {
																				v825 = bsl_r(v797, ceq_r(v799, splat(4294967295u32 as u32)), splat(if v821 { u32::MAX } else { 0 }));
																				v828 = v825;
																				break 'b170;
																			} else {
																				v828 = splat(if v821 { u32::MAX } else { 0 });
																				break 'b170;
																			}
																		}
																		v829 = v828;
																		v830 = and_r(v797, v829);
																		v831 = any(&v830);
																		if v831 {
																			'b196: {
																				v837 = a1.wrapping_add(((320u32.wrapping_add(4u32.wrapping_mul(7u32.wrapping_add(v798))) as u64)));
																				v838 = (((v837 as u64)) as *const u32).read_unaligned();
																				v840 = (((v838 as i64)) != (0i64 as i64));
																				if v840 {
																					v843 = (((v837 as u64)) as *const u32).read_unaligned();
																					v846 = bsl_r(v830, eq64(splat64(((v843 as i64)) as u64), v461), splat(if v840 { u32::MAX } else { 0 }));
																					v849 = v846;
																					break 'b196;
																				} else {
																					v849 = splat(if v840 { u32::MAX } else { 0 });
																					break 'b196;
																				}
																			}
																			v850 = v849;
																			v851 = and_r(v830, v850);
																			v852 = bsl_r(v851, splat(v798 as u32), v799);
																			v853 = bic_r(v830, v725);
																			v854 = any(&v853);
																			if v854 {
																				v856 = v798.wrapping_add(1u32);
																				(v797, v798, v799) = (v853, v856, v852);
																				continue 'l153;
																			} else {
																				v802 = v852;
																				break 'b164;
																			}
																		} else {
																			v802 = v799;
																			break 'b164;
																		}
																	} else {
																		v802 = v799;
																		break 'b164;
																	}
																}
																v803 = bic_r(v787, v725);
																v805 = ceq_r(v802, splat(4294967295u32 as u32));
																v806 = and_r(v803, v805);
																v807 = bsl_r(v806, splat(7u32 as u32), v726);
																v808 = orr_r(v725, v806);
																v809 = bic_r(v803, v678);
																v810 = bic_r(v809, v808);
																v812 = orr_r(v727, v728);
																v813 = and_r(v810, v812);
																v814 = bsl_r(v813, splat(5u32 as u32), v807);
																v815 = orr_r(v808, v813);
																v816 = bic_r(v810, v678);
																v817 = bic_r(v816, v815);
																v818 = bsl_r(v817, splat(5u32 as u32), v417);
																v819 = bsl_r(v817, v802, v729);
																(v792, v793, v794, v795) = (v814, v815, v818, v819);
																break 'b154;
															}
														} else {
															(v792, v793, v794, v795) = (v726, v725, v417, v729);
															break 'b154;
														}
													}
													'b167: {
														if v779 {
															v860 = eq64(v460, splat64(v93 as u64));
															v861 = and_r(v778, v860);
															v862 = bic_r(v778, v860);
															v865 = and_r(ceq_r(v701, R([vdupq_n_u32(0); 2])), v727);
															v866 = and_r(v861, v865);
															v867 = bsl_r(v866, splat(4u32 as u32), v792);
															v868 = orr_r(v793, v866);
															v869 = bic_r(v861, v678);
															v870 = bic_r(v869, v868);
															v871 = bic_r(v870, v707);
															v873 = bsl_r(v870, bsl_r(v871, splat(4u32 as u32), splat(1u32 as u32)), v794);
															v875 = ceq_r(v786, splat(4294967295u32 as u32));
															v876 = bic_r(v870, v875);
															v878 = bsl_r(v870, bsl_r(v876, v786, splat(255u32 as u32)), v795);
															v879 = bsl_r(v870, splat(1u32 as u32), splat(0u32 as u32));
															v880 = any(&v862);
															if v880 {
																'b182: {
																	v892 = and_r(v728, v108);
																	v895 = orr_r(v727, and_r(v892, ceq_r(v116, R([vdupq_n_u32(0); 2]))));
																	v896 = v895;
																	v897 = bic_r(v862, v896);
																	v898 = any(&v897);
																	if v898 {
																		'b190: {
																			v901 = v108;
																			v902 = and_r(v897, v901);
																			v903 = any(&v902);
																			if v903 {
																				'b197: {
																					v920 = eq64(v461, v85);
																					v921 = v920;
																					v922 = bic_r(v902, v921);
																					v923 = any(&v922);
																					if v923 {
																						v929 = iff1c93a274ca84f5(cx, fp.wrapping_add(22528), v922, a0, v461);
																						v930 = bsl_r(v922, v929, v920);
																						v933 = v930;
																						break 'b197;
																					} else {
																						v933 = v920;
																						break 'b197;
																					}
																				}
																				v934 = bsl_r(v902, v933, v108);
																				v926 = v934;
																				break 'b190;
																			} else {
																				v926 = v108;
																				break 'b190;
																			}
																		}
																		v927 = bsl_r(v897, v926, v895);
																		v906 = v927;
																		break 'b182;
																	} else {
																		v906 = v895;
																		break 'b182;
																	}
																}
																v909 = orr_r(v701, and_r(v906, v419));
																v910 = bic_r(v862, v909);
																v911 = v906;
																v912 = bic_r(v910, v911);
																v915 = bsl_r(v862, bsl_r(v910, bsl_r(v912, splat(3u32 as u32), splat(2u32 as u32)), splat(1u32 as u32)), v873);
																v916 = bic_r(v862, v875);
																v918 = bsl_r(v862, bsl_r(v916, v786, splat(255u32 as u32)), v878);
																(v883, v884, v885, v886, v887) = (v868, v915, v918, v879, v867);
																break 'b167;
															} else {
																(v883, v884, v885, v886, v887) = (v868, v873, v878, v879, v867);
																break 'b167;
															}
														} else {
															(v883, v884, v885, v886, v887) = (v793, v794, v795, splat(0u32 as u32), v792);
															break 'b167;
														}
													}
													v888 = bic_r(v730, v678);
													v889 = bic_r(v888, v883);
													v890 = any(&v889);
													if v890 {
														'b193: {
															v936 = ceq_r(v884, splat(1u32 as u32));
															v939 = orr_r(v936, ceq_r(v884, splat(2u32 as u32)));
															v940 = and_r(v889, v939);
															v941 = any(&v940);
															if v941 {
																'b198: {
																	v945 = ceq_r(v786, splat(4294967295u32 as u32));
																	v946 = bic_r(v940, v945);
																	v947 = any(&v946);
																	if v947 {
																		v959 = ceq_r(v786, splat(2u32 as u32));
																		v960 = bic_r(v946, v959);
																		v962 = ceq_r(v786, splat(3u32 as u32));
																		v963 = bic_r(v960, v962);
																		v965 = ceq_r(v786, splat(6u32 as u32));
																		v966 = bic_r(v963, v965);
																		v970 = bsl_r(v946, bsl_r(v960, bsl_r(v963, bsl_r(v966, splat(1u32 as u32), splat(4294967295u32 as u32)), splat(2u32 as u32)), splat(3u32 as u32)), splat(4294967295u32 as u32));
																		v973 = v970;
																		break 'b198;
																	} else {
																		v973 = splat(4294967295u32 as u32);
																		break 'b198;
																	}
																}
																'b211: {
																	v975 = cne_r(v973, splat(4294967295u32 as u32));
																	v976 = and_r(v940, v975);
																	v977 = any(&v976);
																	if v977 {
																		v979 = fla((fp as u64).wrapping_add(19968), 8);
																		v980 = i68f82875b04be4f6(cx, fp.wrapping_add(22528), v976, splat64(a0 as u64), splat64(a1 as u64), v57, v456, v973, v979);
																		v982 = ceq_r(v980, splat(1u32 as u32));
																		v983 = and_r(v976, v982);
																		v984 = any(&v983);
																		if v984 {
																			v994 = ld64n((fp as u64).wrapping_add(19968) as u64);
																			v995 = ibf9ea962ff9eab33(cx, fp.wrapping_add(22528), v983, a1, a4, v680, v994);
																			v997 = cne_r(v995, splat(4294967295u32 as u32));
																			v998 = and_r(v983, v997);
																			v999 = any(&v998);
																			if v999 {
																				'b230: {
																					v1004 = add_r(a4, mul_r(splat(4u32 as u32), add_r(v995, splat(1u32 as u32))));
																					v1007 = ld_u32((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v998, v1004), 1);
																					v1009 = and_r(R(core::array::from_fn(|r| vshlq_u32(v1007.0[r], vdupq_n_s32(-(((8u32 as u32) % 32) as i32))))), splat(255u32 as u32));
																					v1010 = clt_r(v1009, splat(6u32 as u32));
																					v1011 = v1010;
																					v1012 = and_r(v998, v1011);
																					v1013 = any(&v1012);
																					if v1013 {
																						v1017 = and_r(R(core::array::from_fn(|r| vshlq_u32(v1007.0[r], vdupq_n_s32(-(((16u32 as u32) % 32) as i32))))), splat(255u32 as u32));
																						v1019 = ceq_r(v1009, splat(2u32 as u32));
																						v1020 = bic_r(v1012, v1019);
																						v1022 = ceq_r(v1009, splat(3u32 as u32));
																						v1023 = bic_r(v1020, v1022);
																						v1025 = ceq_r(v1009, splat(6u32 as u32));
																						v1026 = bic_r(v1023, v1025);
																						v1031 = bsl_r(v1012, ceq_r(v1017, bsl_r(v1020, bsl_r(v1023, bsl_r(v1026, splat(1u32 as u32), splat(4294967295u32 as u32)), splat(2u32 as u32)), splat(3u32 as u32))), v1010);
																						v1034 = v1031;
																						break 'b230;
																					} else {
																						v1034 = v1010;
																						break 'b230;
																					}
																				}
																				v1035 = v1034;
																				v1036 = and_r(v998, v1035);
																				v1037 = bsl_r(v1036, v1007, splat(4294967295u32 as u32));
																				v987 = v1037;
																				break 'b211;
																			} else {
																				v987 = splat(4294967295u32 as u32);
																				break 'b211;
																			}
																		} else {
																			v987 = splat(4294967295u32 as u32);
																			break 'b211;
																		}
																	} else {
																		v987 = splat(4294967295u32 as u32);
																		break 'b211;
																	}
																}
																'b224: {
																	v989 = cne_r(v987, splat(4294967295u32 as u32));
																	v990 = and_r(v940, v989);
																	v991 = bic_r(v940, v989);
																	v992 = any(&v990);
																	if v992 {
																		v1040 = bsl_r(v990, and_r(v987, splat(255u32 as u32)), splat(255u32 as u32));
																		v1043 = v1040;
																		break 'b224;
																	} else {
																		v1043 = splat(255u32 as u32);
																		break 'b224;
																	}
																}
																v1048 = orr_r(ceq_r(and_r(v84, ceq_r(v786, splat(6u32 as u32))), R([vdupq_n_u32(0); 2])), v701);
																v1049 = and_r(v991, v1048);
																v1050 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((fp as u64).wrapping_add(14080)).wrapping_add(0) as *const u32).add(4 * r))));
																v1051 = bsl_r(v1049, v1050, splat(4294967295u32 as u32));
																v1052 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((fp as u64).wrapping_add(14080)).wrapping_add(0) as *const u32).add(4 * r))));
																v1053 = bsl_r(v1049, v1052, v1043);
																v1054 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((fp as u64).wrapping_add(14080)).wrapping_add(0) as *const u32).add(4 * r))));
																{ let v = add_r(v1054, splat(1u32 as u32)); { let o: R<2> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(14080)).wrapping_add(0) as *const u32).add(4 * r)))); let w: R<2> = bsl_r(v1049, v, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(14080)).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } }
																(v950, v951) = (v1051, v1053);
																break 'b193;
															} else {
																(v950, v951) = (splat(4294967295u32 as u32), splat(255u32 as u32));
																break 'b193;
															}
														}
														'b207: {
															v952 = ifcc654aa81e33eb1(cx, fp.wrapping_add(22528), v889, splat64(a0 as u64), splat64(a1 as u64), v57, v456);
															v954 = ceq_r(v952, splat(4294967295u32 as u32));
															v955 = bic_r(v889, v954);
															v956 = any(&v955);
															if v956 {
																v1058 = add_r(v952, splat(12u32 as u32));
																v1061 = ld_u32((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v955, v1058), 1);
																v1062 = bsl_r(v955, v1061, splat(0u32 as u32));
																v1065 = v1062;
																break 'b207;
															} else {
																v1065 = splat(0u32 as u32);
																break 'b207;
															}
														}
														v1066 = i80003ba0322f52fc(cx, fp.wrapping_add(22528), v889, splat64(a0 as u64), splat64(a1 as u64), v57, v456);
														v1068 = add_r(a4, mul_r(splat(4u32 as u32), v680));
														{ let i = words2(v1068); stj_u32(v889, v884, |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
														v1074 = add_r(a4, mul_r(splat(4u32 as u32), add_r(v680, splat(1u32 as u32))));
														v1076 = add64(splat64(a1 as u64), cat_w(v1074, R([vdupq_n_u32(0); 2])));
														{ let i = words2(v1074); stj_u32(v889, (lo::<2, 4>(v461)), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
														v1081 = add_r(a4, mul_r(splat(4u32 as u32), add_r(v680, splat(2u32 as u32))));
														{ let i = words2(v1081); stj_u32(v889, v462, |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
														v1087 = add_r(a4, mul_r(splat(4u32 as u32), add_r(v680, splat(4u32 as u32))));
														v1089 = add64(splat64(a1 as u64), cat_w(v1087, R([vdupq_n_u32(0); 2])));
														v1090 = { let lo: R<2> = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((fp as u64).wrapping_add(15616)).wrapping_add(0) as *const u32).add(4 * r)))); let hi: R<2> = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((fp as u64).wrapping_add(15616)).wrapping_add(128) as *const u32).add(4 * r)))); R::<4>(core::array::from_fn(|r| if r < 2 { lo.0[r] } else { hi.0[r - 2] })) };
														{ let i = words2(v1087); stj_u32(v889, (lo::<2, 4>(v1090)), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
														v1095 = add_r(a4, mul_r(splat(4u32 as u32), add_r(v680, splat(5u32 as u32))));
														v1097 = add64(splat64(a1 as u64), cat_w(v1095, R([vdupq_n_u32(0); 2])));
														v1098 = { let lo: R<2> = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((fp as u64).wrapping_add(15872)).wrapping_add(0) as *const u32).add(4 * r)))); let hi: R<2> = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((fp as u64).wrapping_add(15872)).wrapping_add(128) as *const u32).add(4 * r)))); R::<4>(core::array::from_fn(|r| if r < 2 { lo.0[r] } else { hi.0[r - 2] })) };
														{ let i = words2(v1095); stj_u32(v889, (lo::<2, 4>(v1098)), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
														v1103 = add_r(a4, mul_r(splat(4u32 as u32), add_r(v680, splat(6u32 as u32))));
														{ let i = words2(v1103); stj_u32(v889, v950, |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
														(v1108, v1109, v1110) = (v889, 0u32, splat(0u32 as u32));
														'l212: loop {
															'b227: {
																v1111 = any(&v1108);
																if v1111 {
																	v1149 = clt_r(splat(v1109 as u32), v462);
																	v1150 = and_r(v1108, v1149);
																	v1151 = any(&v1150);
																	if v1151 {
																		'b235: {
																			v1154 = fla((fp as u64).wrapping_add(20736), 8);
																			v1155 = i68f82875b04be4f6(cx, fp.wrapping_add(22528), v1150, splat64(a0 as u64), splat64(a1 as u64), v57, v456, splat(v1109 as u32), v1154);
																			v1156 = add_r(v680, splat(8u32 as u32));
																			v1158 = add_r(v1156, splat(4u32.wrapping_mul(v1109) as u32));
																			v1160 = add_r(a4, mul_r(splat(4u32 as u32), v1158));
																			v1162 = add64(splat64(a1 as u64), cat_w(v1160, R([vdupq_n_u32(0); 2])));
																			{ let i = words2(v1160); stj_u32(v1150, splat(0u32 as u32), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																			v1165 = ceq_r(v1155, splat(1u32 as u32));
																			v1166 = and_r(v1150, v1165);
																			v1167 = any(&v1166);
																			if v1167 {
																				v1170 = ld64n((fp as u64).wrapping_add(20736) as u64);
																				v1171 = ibf9ea962ff9eab33(cx, fp.wrapping_add(22528), v1166, a1, a4, v1158, v1170);
																				v1172 = cne_r(v1171, splat(4294967295u32 as u32));
																				v1175 = and_r(v1172, cge_r(v1171, v680));
																				v1176 = and_r(v1166, v1175);
																				v1177 = bic_r(v1166, v1175);
																				v1178 = bsl_r(v1176, splat(3u32 as u32), v1155);
																				v1181 = add_r(a4, mul_r(splat(4u32 as u32), add_r(v1171, splat(1u32 as u32))));
																				v1183 = add64(splat64(a1 as u64), cat_w(v1181, R([vdupq_n_u32(0); 2])));
																				v1184 = ld_u32(base_on(&v1176, 0u64.wrapping_add((a1 as u64))), ix_on(v1176, v1181), 1);
																				v1185 = bsl_r(v1176, v1184, splat(0u32 as u32));
																				v1186 = any(&v1177);
																				if v1186 {
																					v1229 = v1172;
																					v1230 = and_r(v1177, v1229);
																					v1231 = bic_r(v1177, v1229);
																					v1232 = bsl_r(v1230, splat(2u32 as u32), v1178);
																					v1233 = ld_u32(base_on(&v1230, 0u64.wrapping_add((a1 as u64))), ix_on(v1230, v1181), 1);
																					v1234 = bsl_r(v1230, v1233, v1185);
																					v1235 = any(&v1231);
																					if v1235 {
																						'b242: {
																							v1239 = and_r(v84, cne_r(v786, splat(4294967295u32 as u32)));
																							v1242 = and_r(v1239, splat(if ((v1109 == 0u32)) { u32::MAX } else { 0 }));
																							v1243 = and_r(v1231, v1242);
																							v1244 = bic_r(v1231, v1242);
																							v1245 = any(&v1243);
																							if v1245 {
																								v1248 = bsl_r(v1243, splat(65535u32 as u32), v1234);
																								v1251 = v1248;
																								break 'b242;
																							} else {
																								v1251 = v1234;
																								break 'b242;
																							}
																						}
																						v1252 = any(&v1244);
																						if v1252 {
																							v1255 = ceq_r(v786, splat(4294967295u32 as u32));
																							v1256 = bic_r(v1244, v1255);
																							v1259 = orr_r(v951, R(core::array::from_fn(|r| vshlq_u32(bsl_r(v1256, v786, splat(254u32 as u32)).0[r], vdupq_n_s32((((8u32 as u32) % 32) as i32))))));
																							v1262 = bsl_r(v1244, orr_r(v1259, splat(v1109.wrapping_shl(16u32 as u32) as u32)), v1251);
																							(v1189, v1190) = (v1232, v1262);
																							break 'b235;
																						} else {
																							(v1189, v1190) = (v1232, v1251);
																							break 'b235;
																						}
																					} else {
																						(v1189, v1190) = (v1232, v1234);
																						break 'b235;
																					}
																				} else {
																					(v1189, v1190) = (v1178, v1185);
																					break 'b235;
																				}
																			} else {
																				(v1189, v1190) = (v1155, splat(0u32 as u32));
																				break 'b235;
																			}
																		}
																		v1191 = ceq_r(v1189, splat(2u32 as u32));
																		v1193 = orr_r(v1191, ceq_r(v1189, splat(4u32 as u32)));
																		v1196 = orr_r(v1193, ceq_r(v1189, splat(5u32 as u32)));
																		v1197 = and_r(v1150, v1196);
																		v1200 = bsl_r(v1197, orr_r(v1110, splat(1u32.wrapping_shl(v1109 as u32) as u32)), v1110);
																		{ let i = words2(v1160); stj_u32(v1150, v1189, |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																		v1204 = add_r(a4, mul_r(splat(4u32 as u32), add_r(v1158, splat(1u32 as u32))));
																		{ let i = words2(v1204); stj_u32(v1150, v1190, |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																		v1210 = add_r(a4, mul_r(splat(4u32 as u32), add_r(v1158, splat(2u32 as u32))));
																		v1212 = add64(splat64(a1 as u64), cat_w(v1210, R([vdupq_n_u32(0); 2])));
																		v1213 = ld64n((fp as u64).wrapping_add(20736) as u64);
																		{ let i = words2(v1210); stj_u32(v1150, (lo::<2, 4>(v1213)), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																		v1218 = add_r(a4, mul_r(splat(4u32 as u32), add_r(v1158, splat(3u32 as u32))));
																		v1220 = add64(splat64(a1 as u64), cat_w(v1218, R([vdupq_n_u32(0); 2])));
																		v1221 = ld64n((fp as u64).wrapping_add(20736) as u64);
																		{ let i = words2(v1218); stj_u32(v1150, (lo::<2, 4>(shr64(v1221, (32u64 as u32) % 64))), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																		v1226 = bic_r(v1150, v883);
																		v1227 = any(&v1226);
																		if v1227 {
																			v1265 = v1109.wrapping_add(1u32);
																			(v1108, v1109, v1110) = (v1226, v1265, v1200);
																			continue 'l212;
																		} else {
																			v1113 = v1200;
																			break 'b227;
																		}
																	} else {
																		v1113 = v1110;
																		break 'b227;
																	}
																} else {
																	v1113 = v1110;
																	break 'b227;
																}
															}
															v1115 = sub_r(R(core::array::from_fn(|r| vshlq_u32(splat(1u32 as u32).0[r], vreinterpretq_s32_u32(vandq_u32(v1065.0[r], vdupq_n_u32(31)))))), splat(1u32 as u32));
															v1118 = add_r(a4, mul_r(splat(4u32 as u32), add_r(v680, splat(3u32 as u32))));
															v1120 = add64(splat64(a1 as u64), cat_w(v1118, R([vdupq_n_u32(0); 2])));
															v1122 = orr_r(v885, R(core::array::from_fn(|r| vshlq_u32(v714.0[r], vdupq_n_s32((((8u32 as u32) % 32) as i32))))));
															v1124 = orr_r(v1122, R(core::array::from_fn(|r| vshlq_u32(v886.0[r], vdupq_n_s32((((16u32 as u32) % 32) as i32))))));
															v1128 = and_r(v1066, ceq_r(and_r(v1113, v1115), v1115));
															v1129 = bic_r(v889, v1128);
															{ let i = words2(v1118); stj_u32(v889, orr_r(v1124, bsl_r(v1129, splat(0u32 as u32), splat(536870912u32 as u32))), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
															v1135 = add_r(a4, mul_r(splat(4u32 as u32), add_r(v680, splat(7u32 as u32))));
															{ let i = words2(v1135); stj_u32(v889, v1113, |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
															v1142 = bsl_r(v889, add_r(v680, add_r(splat(8u32 as u32), mul_r(splat(4u32 as u32), v462))), v680);
															v1144 = ne64(v460, splat64(v90 as u64));
															v1145 = and_r(v889, v1144);
															v1146 = bsl_r(v1145, splat(if false { u32::MAX } else { 0 }), v419);
															(v688, v689, v690, v691, v692, v693) = (v883, v1142, v887, v884, v885, v1146);
															break 'b89;
														}
													} else {
														(v688, v689, v690, v691, v692, v693) = (v883, v680, v887, v884, v885, v419);
														break 'b89;
													}
												} else {
													(v688, v689, v690, v691, v692, v693) = (v725, v680, v726, v417, v729, v419);
													break 'b89;
												}
											}
										} else {
											(v688, v689, v690, v691, v692, v693) = (v679, v680, v681, v417, v418, v419);
											break 'b89;
										}
									}
									v694 = bic_r(v430, v688);
									v695 = any(&v694);
									if v695 {
										v1268 = v412.wrapping_add(1u32);
										(v411, v412, v413, v414, v415, v416, v417, v418, v419) = (v694, v1268, v455, v689, v688, v690, v691, v692, v693);
										continue 'l36;
									} else {
										(v422, v423, v424) = (v688, v689, v690);
										break 'b48;
									}
								} else {
									(v422, v423, v424) = (v415, v414, v416);
									break 'b48;
								}
							} else {
								(v422, v423, v424) = (v415, v414, v416);
								break 'b48;
							}
						}
						v425 = bic_r(v281, v422);
						v426 = any(&v425);
						if v426 {
							'b63: {
								v1271 = and_r(v425, v196);
								v1272 = any(&v1271);
								if v1272 {
									v1276 = add_r(a4, mul_r(splat(4u32 as u32), v423));
									stg_u32_o((0u64.wrapping_add((a1 as u64))) as *mut u8, v1276, 1, v1271, splat(8u32 as u32));
									v1282 = add_r(a4, mul_r(splat(4u32 as u32), add_r(v423, splat(1u32 as u32))));
									stg_u32_o((0u64.wrapping_add((a1 as u64))) as *mut u8, v1282, 1, v1271, v130);
									v1288 = add_r(a4, mul_r(splat(4u32 as u32), add_r(v423, splat(2u32 as u32))));
									stg_u32_o((0u64.wrapping_add((a1 as u64))) as *mut u8, v1288, 1, v1271, splat(0u32 as u32));
									v1294 = add_r(a4, mul_r(splat(4u32 as u32), add_r(v423, splat(3u32 as u32))));
									stg_u32_o((0u64.wrapping_add((a1 as u64))) as *mut u8, v1294, 1, v1271, splat(255u32 as u32));
									v1300 = add_r(a4, mul_r(splat(4u32 as u32), add_r(v423, splat(4u32 as u32))));
									stg_u32_o((0u64.wrapping_add((a1 as u64))) as *mut u8, v1300, 1, v1271, splat(4294967295u32 as u32));
									v1306 = add_r(a4, mul_r(splat(4u32 as u32), add_r(v423, splat(5u32 as u32))));
									stg_u32_o((0u64.wrapping_add((a1 as u64))) as *mut u8, v1306, 1, v1271, splat(4294967295u32 as u32));
									v1312 = add_r(a4, mul_r(splat(4u32 as u32), add_r(v423, splat(6u32 as u32))));
									stg_u32_o((0u64.wrapping_add((a1 as u64))) as *mut u8, v1312, 1, v1271, splat(4294967295u32 as u32));
									v1318 = add_r(a4, mul_r(splat(4u32 as u32), add_r(v423, splat(7u32 as u32))));
									stg_u32_o((0u64.wrapping_add((a1 as u64))) as *mut u8, v1318, 1, v1271, splat(0u32 as u32));
									v1322 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((fp as u64).wrapping_add(14080)).wrapping_add(0) as *const u32).add(4 * r))));
									{ let i = words2(v210); stj_u32(v1271, v1322, |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
									v1324 = bsl_r(v1271, splat(0u32 as u32), v424);
									v1325 = orr_r(v422, v1271);
									(v1328, v1329) = (v1325, v1324);
									break 'b63;
								} else {
									(v1328, v1329) = (v422, v424);
									break 'b63;
								}
							}
							v1330 = bic_r(v425, v1328);
							v1331 = any(&v1330);
							if v1331 {
								v1334 = add_r(a4, mul_r(splat(4u32 as u32), v423));
								stg_u32_o((0u64.wrapping_add((a1 as u64))) as *mut u8, v1334, 1, v1330, splat(6u32 as u32));
								v1340 = add_r(a4, mul_r(splat(4u32 as u32), add_r(v423, splat(1u32 as u32))));
								stg_u32_o((0u64.wrapping_add((a1 as u64))) as *mut u8, v1340, 1, v1330, v130);
								v1346 = add_r(a4, mul_r(splat(4u32 as u32), add_r(v423, splat(2u32 as u32))));
								stg_u32_o((0u64.wrapping_add((a1 as u64))) as *mut u8, v1346, 1, v1330, v86);
								v1352 = add_r(a4, mul_r(splat(4u32 as u32), add_r(v423, splat(3u32 as u32))));
								v1354 = add64(splat64(a1 as u64), cat_w(v1352, R([vdupq_n_u32(0); 2])));
								stg_u32_o((0u64.wrapping_add((a1 as u64))) as *mut u8, v1352, 1, v1330, orr_r(splat(255u32 as u32), v87));
								v1359 = add_r(a4, mul_r(splat(4u32 as u32), add_r(v423, splat(4u32 as u32))));
								stg_u32_o((0u64.wrapping_add((a1 as u64))) as *mut u8, v1359, 1, v1330, splat(4294967295u32 as u32));
								v1365 = add_r(a4, mul_r(splat(4u32 as u32), add_r(v423, splat(5u32 as u32))));
								stg_u32_o((0u64.wrapping_add((a1 as u64))) as *mut u8, v1365, 1, v1330, splat(4294967295u32 as u32));
								v1371 = add_r(a4, mul_r(splat(4u32 as u32), add_r(v423, splat(6u32 as u32))));
								stg_u32_o((0u64.wrapping_add((a1 as u64))) as *mut u8, v1371, 1, v1330, splat(4294967295u32 as u32));
								(v1377, v1378, v1379, v1380, v1381) = (v1330, 0u32, v1329, v1328, splat(0u32 as u32));
								'l72: loop {
									'b83: {
										v1382 = any(&v1377);
										if v1382 {
											v1391 = clt_r(splat(v1378 as u32), v86);
											v1392 = and_r(v1377, v1391);
											v1393 = any(&v1392);
											if v1393 {
												'b101: {
													v1396 = fla((fp as u64).wrapping_add(15360), 8);
													v1397 = i1da8c276351c8d02(cx, fp.wrapping_add(22528), v1392, splat64(a0 as u64), splat64(a1 as u64), v57, v1378, v1396);
													v1398 = add_r(v423, splat(8u32 as u32));
													v1400 = add_r(v1398, splat(4u32.wrapping_mul(v1378) as u32));
													v1402 = ceq_r(v1397, splat(1u32 as u32));
													v1403 = and_r(v1392, v1402);
													v1404 = bic_r(v1392, v1402);
													v1405 = any(&v1403);
													if v1405 {
														v1408 = ld64n((fp as u64).wrapping_add(15360) as u64);
														v1409 = ibf9ea962ff9eab33(cx, fp.wrapping_add(22528), v1403, a1, a4, v423, v1408);
														v1411 = ceq_r(v1409, splat(4294967295u32 as u32));
														v1412 = and_r(v1403, v1411);
														v1413 = bsl_r(v1412, splat(6u32 as u32), v1379);
														v1414 = orr_r(v1380, v1412);
														v1415 = bic_r(v1403, v1414);
														v1416 = bsl_r(v1415, splat(2u32 as u32), v1397);
														v1419 = add_r(a4, mul_r(splat(4u32 as u32), add_r(v1409, splat(1u32 as u32))));
														v1422 = ld_u32(base_on(&v1415, 0u64.wrapping_add((a1 as u64))), ix_on(v1415, v1419), 1);
														v1423 = bsl_r(v1415, v1422, splat(0u32 as u32));
														(v1426, v1427, v1428, v1429) = (v1416, v1413, v1414, v1423);
														break 'b101;
													} else {
														(v1426, v1427, v1428, v1429) = (v1397, v1379, v1380, splat(0u32 as u32));
														break 'b101;
													}
												}
												'b113: {
													v1431 = ceq_r(v1426, splat(6u32 as u32));
													v1432 = and_r(v1404, v1431);
													v1433 = bic_r(v1404, v1431);
													v1434 = bsl_r(v1432, splat(6u32 as u32), v1427);
													v1435 = orr_r(v1428, v1432);
													v1437 = ceq_r(v1426, splat(0u32 as u32));
													v1438 = and_r(v1433, v1437);
													v1439 = bsl_r(v1438, splat(8u32 as u32), v1434);
													v1440 = orr_r(v1435, v1438);
													v1441 = bic_r(v1392, v1440);
													v1442 = any(&v1441);
													if v1442 {
														v1446 = bsl_r(v1441, orr_r(v1381, splat(1u32.wrapping_shl(v1378 as u32) as u32)), v1381);
														v1448 = add_r(a4, mul_r(splat(4u32 as u32), v1400));
														{ let i = words2(v1448); stj_u32(v1441, v1426, |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
														v1454 = add_r(a4, mul_r(splat(4u32 as u32), add_r(v1400, splat(1u32 as u32))));
														{ let i = words2(v1454); stj_u32(v1441, v1429, |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
														v1460 = add_r(a4, mul_r(splat(4u32 as u32), add_r(v1400, splat(2u32 as u32))));
														v1462 = add64(splat64(a1 as u64), cat_w(v1460, R([vdupq_n_u32(0); 2])));
														v1463 = ld64n((fp as u64).wrapping_add(15360) as u64);
														{ let i = words2(v1460); stj_u32(v1441, (lo::<2, 4>(v1463)), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
														v1468 = add_r(a4, mul_r(splat(4u32 as u32), add_r(v1400, splat(3u32 as u32))));
														v1470 = add64(splat64(a1 as u64), cat_w(v1468, R([vdupq_n_u32(0); 2])));
														v1471 = ld64n((fp as u64).wrapping_add(15360) as u64);
														{ let i = words2(v1468); stj_u32(v1441, (lo::<2, 4>(shr64(v1471, (32u64 as u32) % 64))), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
														v1478 = v1446;
														break 'b113;
													} else {
														v1478 = v1381;
														break 'b113;
													}
												}
												if v1442 {
													v1480 = v1378.wrapping_add(1u32);
													(v1377, v1378, v1379, v1380, v1381) = (v1441, v1480, v1439, v1440, v1478);
													continue 'l72;
												} else {
													(v1384, v1385, v1386) = (v1440, v1478, v1439);
													break 'b83;
												}
											} else {
												(v1384, v1385, v1386) = (v1380, v1381, v1379);
												break 'b83;
											}
										} else {
											(v1384, v1385, v1386) = (v1380, v1381, v1379);
											break 'b83;
										}
									}
									v1387 = bic_r(v1330, v1384);
									v1388 = any(&v1387);
									if v1388 {
										v1485 = add_r(a4, mul_r(splat(4u32 as u32), add_r(v423, splat(7u32 as u32))));
										stg_u32_o((0u64.wrapping_add((a1 as u64))) as *mut u8, v1485, 1, v1387, v1385);
										v1489 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((fp as u64).wrapping_add(14080)).wrapping_add(0) as *const u32).add(4 * r))));
										{ let i = words2(v210); stj_u32(v1387, v1489, |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
										v1491 = bsl_r(v1387, splat(0u32 as u32), v1386);
										v78 = v1491;
										break 'b5;
									} else {
										v78 = v1386;
										break 'b5;
									}
								}
							} else {
								v78 = v1329;
								break 'b5;
							}
						} else {
							v78 = v424;
							break 'b5;
						}
					}
				} else {
					v78 = v279;
					break 'b5;
				}
			}
		} else {
			v78 = splat(0u32 as u32);
			break 'b5;
		}
	}
	return v78;
}

/// `ch_reaches`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i0aedd1bc37e30457(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: u32, a2: u32, a3: u32, a4: u32) -> bool {
	let mut v2: R<2>;
	let mut v15: bool;
	let mut v16: bool;
	let mut v18: u32;
	let mut v23: u64;
	let mut v24: u32;
	let mut v28: bool;
	let mut v32: u32;
	let mut v42: u32;
	let mut v43: bool;
	let mut v52: bool;
	let mut v45: u32;
	let mut v49: u32;
	let mut v50: bool;
	let mut v53: bool;
	let mut v63: u32;
	let mut v64: bool;
	let mut v67: bool;
	let mut v57: bool;
	let mut v73: u64;
	let mut v74: u32;
	let mut v170: bool;
	let mut v58: bool;
	let mut v81: u32;
	let mut v86: u32;
	let mut v90: u32;
	let mut v156: u32;
	let mut v92: u32;
	let mut v172: u32;
	let mut v173: bool;
	let mut v94: u32;
	let mut v98: u32;
	let mut v99: bool;
	let mut v175: u32;
	let mut v178: u64;
	let mut v179: u32;
	let mut v111: u32;
	let mut v112: bool;
	let mut v115: bool;
	let mut v189: u32;
	let mut v194: u32;
	let mut v198: u32;
	let mut v204: bool;
	let mut v205: u32;
	let mut v121: u32;
	let mut v126: u32;
	let mut v130: u32;
	let mut v210: u32;
	let mut v103: bool;
	let mut v136: u32;
	let mut v148: u32;
	let mut v105: bool;
	let mut v144: u32;
	'b4: {
		v2 = k;
		v15 = false;
		v16 = (0u32 < a1);
		if v16 {
			v18 = 0u32;
			'l3: loop {
				v23 = a0.wrapping_add(((2560u32.wrapping_add(24u32.wrapping_mul(v18)).wrapping_add(8u32) as u64)));
				v24 = (((v23 as u64)) as *const u32).read_unaligned();
				(((v23 as u64)) as *mut u32).write_unaligned(((v24 & ((!4u32)))));
				v28 = any(&v2);
				if v28 {
					v32 = v18.wrapping_add(1u32);
					if v28 {
						if ((v32 < a1)) {
							v18 = v32;
							continue 'l3;
						} else {
							break 'b4;
						}
					} else {
						break 'b4;
					}
				} else {
					break 'b4;
				}
			}
		} else {
			break 'b4;
		}
	}
	'l4: loop {
		'b12: {
			if v16 {
				(v42, v43) = (0u32, false);
				'l11: loop {
					'b19: {
						v45 = 2560u32.wrapping_add(24u32.wrapping_mul(v42));
						v49 = (((a0.wrapping_add(((v45.wrapping_add(12u32) as u64))) as u64)) as *const u32).read_unaligned();
						v50 = (v49 == 0u32);
						if v50 {
							v63 = (((a0.wrapping_add(((v45.wrapping_add(4u32) as u64))) as u64)) as *const u32).read_unaligned();
							v64 = (v63 > 0u32);
							v67 = v64;
							break 'b19;
						} else {
							v67 = v50;
							break 'b19;
						}
					}
					'b27: {
						if ((!v67)) {
							v57 = v43;
							break 'b27;
						} else {
							v73 = a0.wrapping_add(((v45.wrapping_add(8u32) as u64)));
							v74 = (((v73 as u64)) as *const u32).read_unaligned();
							if ((((v74 & 4u32)) != 0u32)) {
								v57 = v43;
								break 'b27;
							} else {
								v81 = (((a0.wrapping_add(((v45 as u64))) as u64)) as *const u32).read_unaligned();
								v86 = (((a0.wrapping_add(((a2.wrapping_add(4u32.wrapping_mul(v81)) as u64))) as u64)) as *const u32).read_unaligned();
								v90 = (((a0.wrapping_add(((v86.wrapping_add(8u32) as u64))) as u64)) as *const u32).read_unaligned();
								if v16 {
									v92 = 0u32;
									'l41: loop {
										'b49: {
											v94 = 2560u32.wrapping_add(24u32.wrapping_mul(v92));
											v98 = (((a0.wrapping_add(((v94.wrapping_add(12u32) as u64))) as u64)) as *const u32).read_unaligned();
											v99 = (v98 == 0u32);
											if v99 {
												v111 = (((a0.wrapping_add(((v94.wrapping_add(4u32) as u64))) as u64)) as *const u32).read_unaligned();
												v112 = (v111 > 0u32);
												v115 = v112;
												break 'b49;
											} else {
												v115 = v99;
												break 'b49;
											}
										}
										'b57: {
											if ((!v115)) {
												break 'b57;
											} else {
												'b66: {
													v121 = (((a0.wrapping_add(((v94 as u64))) as u64)) as *const u32).read_unaligned();
													v126 = (((a0.wrapping_add(((a2.wrapping_add(4u32.wrapping_mul(v121)) as u64))) as u64)) as *const u32).read_unaligned();
													v130 = (((a0.wrapping_add(((v126.wrapping_add(8u32) as u64))) as u64)) as *const u32).read_unaligned();
													if ((v130 != a3)) {
														v136 = (((a0.wrapping_add(((v94.wrapping_add(8u32) as u64))) as u64)) as *const u32).read_unaligned();
														if ((((v136 & 4u32)) == 0u32)) {
															break 'b57;
														} else {
															break 'b66;
														}
													} else {
														break 'b66;
													}
												}
												v105 = i5048947d553de0e5(cx, fp.wrapping_add(3072), v2, a0, a2, v92, v90);
												if ((!v105)) {
													break 'b57;
												} else {
													v144 = (((v73 as u64)) as *const u32).read_unaligned();
													(((v73 as u64)) as *mut u32).write_unaligned(((v144 | 4u32)));
													v57 = true;
													break 'b27;
												}
											}
										}
										v103 = any(&v2);
										if v103 {
											v148 = v92.wrapping_add(1u32);
											if v103 {
												if ((v148 < a1)) {
													v92 = v148;
													continue 'l41;
												} else {
													v57 = v43;
													break 'b27;
												}
											} else {
												v57 = v43;
												break 'b27;
											}
										} else {
											v57 = v43;
											break 'b27;
										}
									}
								} else {
									v57 = v43;
									break 'b27;
								}
							}
						}
					}
					v58 = any(&v2);
					if v58 {
						v156 = v42.wrapping_add(1u32);
						if v58 {
							if ((v156 < a1)) {
								(v42, v43) = (v156, v57);
								continue 'l11;
							} else {
								v52 = v57;
								break 'b12;
							}
						} else {
							v52 = v57;
							break 'b12;
						}
					} else {
						v52 = v57;
						break 'b12;
					}
				}
			} else {
				v52 = false;
				break 'b12;
			}
		}
		'b22: {
			v53 = any(&v2);
			if v53 {
				if v52 {
					continue 'l4;
				} else {
					break 'b22;
				}
			} else {
				break 'b22;
			}
		}
		'b32: {
			if v53 {
				if v53 {
					if v16 {
						(v172, v173) = (0u32, false);
						'l42: loop {
							'b52: {
								v175 = 2560u32.wrapping_add(24u32.wrapping_mul(v172));
								v178 = a0.wrapping_add(((v175.wrapping_add(8u32) as u64)));
								v179 = (((v178 as u64)) as *const u32).read_unaligned();
								if ((((v179 & 4u32)) != 0u32)) {
									v189 = (((a0.wrapping_add(((v175 as u64))) as u64)) as *const u32).read_unaligned();
									v194 = (((a0.wrapping_add(((a2.wrapping_add(4u32.wrapping_mul(v189)) as u64))) as u64)) as *const u32).read_unaligned();
									v198 = (((a0.wrapping_add(((v194.wrapping_add(8u32) as u64))) as u64)) as *const u32).read_unaligned();
									if ((v198 == a4)) {
										v204 = true;
										break 'b52;
									} else {
										v204 = v173;
										break 'b52;
									}
								} else {
									v204 = v173;
									break 'b52;
								}
							}
							v205 = (((v178 as u64)) as *const u32).read_unaligned();
							(((v178 as u64)) as *mut u32).write_unaligned(((v205 & ((!4u32)))));
							if v53 {
								v210 = v172.wrapping_add(1u32);
								if v53 {
									if ((v210 < a1)) {
										(v172, v173) = (v210, v204);
										continue 'l42;
									} else {
										v170 = v204;
										break 'b32;
									}
								} else {
									v170 = v204;
									break 'b32;
								}
							} else {
								v170 = v204;
								break 'b32;
							}
						}
					} else {
						v170 = false;
						break 'b32;
					}
				} else {
					v170 = false;
					break 'b32;
				}
			} else {
				v170 = v15;
				break 'b32;
			}
		}
		return v170;
	}
}

/// `k0_pass_docs`'s chunk of every lane.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i0af58566cdec13a2(cx: Cx) {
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
	let mut v34: u64;
	let mut v35: u64;
	let mut v38: u32;
	let mut v42: u32;
	let mut v47: u32;
	let mut v52: u32;
	let mut v66: u32;
	let mut v67: R<2>;
	let mut v68: u32;
	let mut v56: u32;
	let mut v61: u32;
	'b5: {
		v1 = R([vdupq_n_u32(u32::MAX); 2]);
		v2 = ((*cx.argv.add(0) as *const usize).read_unaligned() as u64);
		v3 = ((*cx.argv.add(1) as *const usize).read_unaligned() as u64);
		v4 = ((*cx.argv.add(2) as *const usize).read_unaligned() as u64);
		v5 = (*cx.argv.add(3) as u64);
		v6 = ((*cx.argv.add(4) as *const usize).read_unaligned() as u64);
		v7 = ((*cx.argv.add(5) as *const usize).read_unaligned() as u64);
		v8 = ((*cx.argv.add(6) as *const usize).read_unaligned() as u64);
		v9 = ((*cx.argv.add(7) as *const usize).read_unaligned() as u64);
		v10 = ((*cx.argv.add(8) as *const usize).read_unaligned() as u64);
		v11 = ((*cx.argv.add(9) as *const usize).read_unaligned() as u64);
		v12 = ((*cx.argv.add(10) as *const usize).read_unaligned() as u64);
		v13 = ((*cx.argv.add(11) as *const usize).read_unaligned() as u64);
		v14 = ((*cx.argv.add(12) as *const usize).read_unaligned() as u64);
		v15 = ((*cx.argv.add(13) as *const usize).read_unaligned() as u64);
		v16 = ((*cx.argv.add(14) as *const usize).read_unaligned() as u64);
		v17 = ((*cx.argv.add(15) as *const usize).read_unaligned() as u64);
		v18 = ((*cx.argv.add(16) as *const usize).read_unaligned() as u64);
		v19 = ((*cx.argv.add(17) as *const usize).read_unaligned() as u64);
		v20 = ((*cx.argv.add(18) as *const usize).read_unaligned() as u64);
		v21 = ((*cx.argv.add(19) as *const usize).read_unaligned() as u64);
		v22 = ((*cx.argv.add(20) as *const usize).read_unaligned() as u64);
		v23 = ((*cx.argv.add(21) as *const usize).read_unaligned() as u64);
		v24 = ((*cx.argv.add(22) as *const usize).read_unaligned() as u64);
		v25 = ((*cx.argv.add(23) as *const usize).read_unaligned() as u64);
		v26 = ((*cx.argv.add(24) as *const usize).read_unaligned() as u64);
		v27 = ((*cx.argv.add(25) as *const usize).read_unaligned() as u64);
		v28 = ((*cx.argv.add(26) as *const usize).read_unaligned() as u64);
		v29 = ((*cx.argv.add(27) as *const usize).read_unaligned() as u64);
		v30 = (*cx.argv.add(28) as *const u32).read_unaligned();
		v34 = (cx.tg as u64).wrapping_add(0);
		v35 = (cx.tg as u64).wrapping_add(528);
		if ((v29 != 0)) {
			v38 = (if (0u32 as usize) < 3 { cx.l.group[(0u32 as usize)] } else { 0 }) as u32;
			v42 = (((v29.wrapping_add((((v30 as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			if ((v38 >= v42)) {
				return;
			} else {
				v47 = (if (1u32 as usize) < 3 { cx.l.group[(1u32 as usize)] } else { 0 }) as u32;
				v52 = (((v29.wrapping_add((((v30.wrapping_add(1u32) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
				if ((v47 >= v52)) {
					return;
				} else {
					v56 = (if (2u32 as usize) < 3 { cx.l.group[(2u32 as usize)] } else { 0 }) as u32;
					v61 = (((v29.wrapping_add((((v30.wrapping_add(2u32) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
					if ((v56 >= v61)) {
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
	v66 = (if (0u32 as usize) < 3 { cx.l.group[(0u32 as usize)] } else { 0 }) as u32;
	v67 = iota(cx.lid0);
	v68 = (if (0u32 as usize) < 3 { cx.l.block[(0u32 as usize)] } else { 1 }) as u32;
	i2fed6c3da97d36eb(cx, fp.wrapping_add(8192), v1, v34, v35, v66, v67, v68);
	return;
}

/// `k0_pass_stmts_inner`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i0b1cac6d1c543b9a(cx: &Cx, fp: *mut u8, k: R<2>, a27: u64, a28: u64, a29: u32, a30: R<2>, a31: u32) {
	let a0: u64 = ((*cx.argv.add(0) as *const usize).read_unaligned() as u64);
	let a1: u64 = ((*cx.argv.add(1) as *const usize).read_unaligned() as u64);
	let a2: u64 = ((*cx.argv.add(2) as *const usize).read_unaligned() as u64);
	let a3: u64 = (*cx.argv.add(3) as u64);
	let a4: u64 = ((*cx.argv.add(4) as *const usize).read_unaligned() as u64);
	let a5: u64 = ((*cx.argv.add(5) as *const usize).read_unaligned() as u64);
	let a6: u64 = ((*cx.argv.add(6) as *const usize).read_unaligned() as u64);
	let a7: u64 = ((*cx.argv.add(7) as *const usize).read_unaligned() as u64);
	let a8: u64 = ((*cx.argv.add(8) as *const usize).read_unaligned() as u64);
	let a9: u64 = ((*cx.argv.add(9) as *const usize).read_unaligned() as u64);
	let a10: u64 = ((*cx.argv.add(10) as *const usize).read_unaligned() as u64);
	let a11: u64 = ((*cx.argv.add(11) as *const usize).read_unaligned() as u64);
	let a12: u64 = ((*cx.argv.add(12) as *const usize).read_unaligned() as u64);
	let a13: u64 = ((*cx.argv.add(13) as *const usize).read_unaligned() as u64);
	let a14: u64 = ((*cx.argv.add(14) as *const usize).read_unaligned() as u64);
	let a15: u64 = ((*cx.argv.add(15) as *const usize).read_unaligned() as u64);
	let a16: u64 = ((*cx.argv.add(16) as *const usize).read_unaligned() as u64);
	let a17: u64 = ((*cx.argv.add(17) as *const usize).read_unaligned() as u64);
	let a18: u64 = ((*cx.argv.add(18) as *const usize).read_unaligned() as u64);
	let a19: u64 = ((*cx.argv.add(19) as *const usize).read_unaligned() as u64);
	let a20: u64 = ((*cx.argv.add(20) as *const usize).read_unaligned() as u64);
	let a21: u64 = ((*cx.argv.add(21) as *const usize).read_unaligned() as u64);
	let a22: u64 = ((*cx.argv.add(22) as *const usize).read_unaligned() as u64);
	let a23: u64 = ((*cx.argv.add(23) as *const usize).read_unaligned() as u64);
	let a24: u64 = ((*cx.argv.add(24) as *const usize).read_unaligned() as u64);
	let a25: u64 = ((*cx.argv.add(25) as *const usize).read_unaligned() as u64);
	let a26: u64 = ((*cx.argv.add(26) as *const usize).read_unaligned() as u64);
	let mut v10: R<2>;
	let mut v54: u32;
	let mut v56: u32;
	let mut v57: u32;
	let mut v58: u64;
	let mut v59: u64;
	let mut v61: u64;
	let mut v64: u32;
	let mut v68: u32;
	let mut v72: u64;
	let mut v75: u64;
	let mut v81: u64;
	let mut v82: u64;
	let mut v83: u64;
	let mut v84: u32;
	let mut v86: R<2>;
	let mut v87: R<2>;
	let mut v88: bool;
	let mut v90: u64;
	let mut v95: u32;
	let mut v96: bool;
	let mut v110: R<2>;
	let mut v107: u32;
	let mut v108: bool;
	let mut v101: u32;
	let mut v102: bool;
	let mut v111: R<2>;
	let mut v112: R<2>;
	let mut v114: u32;
	let mut v123: R<2>;
	let mut v119: u32;
	let mut v121: R<2>;
	let mut v128: u32;
	let mut v129: u64;
	let mut v130: u64;
	let mut v132: u64;
	let mut v134: u64;
	let mut v136: u32;
	let mut v137: u64;
	let mut v139: u64;
	let mut v140: u32;
	let mut v144: u64;
	let mut v145: u32;
	let mut v148: u32;
	let mut v124: R<2>;
	let mut v153: u32;
	let mut v157: bool;
	let mut v163: u32;
	let mut v164: u32;
	let mut v173: u32;
	let mut v169: u32;
	let mut v170: u32;
	let mut v171: bool;
	let mut v174: R<4>;
	let mut v175: R<4>;
	let mut v177: R<4>;
	let mut v180: u32;
	let mut v185: u32;
	let mut v193: u32;
	let mut v194: R<2>;
	let mut v195: R<2>;
	let mut v196: R<2>;
	let mut v197: R<2>;
	let mut v198: R<2>;
	let mut v199: bool;
	let mut v203: R<2>;
	let mut v204: R<2>;
	let mut v205: R<2>;
	let mut v206: bool;
	let mut v209: R<2>;
	let mut v222: R<4>;
	let mut v223: R<4>;
	let mut v224: R<4>;
	let mut v225: R<4>;
	let mut v226: R<2>;
	let mut v228: R<2>;
	let mut v231: R<2>;
	let mut v210: R<4>;
	let mut v211: R<2>;
	let mut v212: R<2>;
	let mut v213: R<2>;
	let mut v214: R<4>;
	let mut v216: R<4>;
	let mut v219: R<2>;
	let mut v220: bool;
	let mut v232: R<2>;
	let mut v233: R<2>;
	let mut v234: bool;
	let mut v243: u32;
	let mut v245: u32;
	let mut v246: R<2>;
	let mut v251: R<2>;
	let mut v255: u32;
	let mut v257: u32;
	let mut v258: R<2>;
	let mut v263: R<2>;
	let mut v236: R<2>;
	let mut v237: R<2>;
	let mut v240: R<2>;
	let mut v269: R<4>;
	let mut v270: R<2>;
	let mut v271: R<2>;
	let mut v272: bool;
	let mut v241: R<2>;
	let mut v274: u32;
	v10 = k;
	v54 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v56 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v57 = (((a3 as u64)) as *const u32).read_unaligned();
	v58 = (fp as u64).wrapping_add(8704);
	v59 = (fp as u64).wrapping_add(14336);
	i37f034e2b89f9f23(cx, fp.wrapping_add(35840), v10);
	v61 = (fp as u64).wrapping_add(52736);
	core::ptr::copy((v61 as u64) as *const u8, (v59 as u64) as *mut u8, 176);
	core::ptr::copy((v59 as u64) as *const u8, (v58 as u64) as *mut u8, 176);
	v64 = ic2c17aa8155b9af3(cx, fp.wrapping_add(35840), v10, a29);
	if ((v64 == 4294967295u32)) {
		return ;
	} else {
		'b7: {
			v68 = ib9bd12cf59c960a7(cx, fp.wrapping_add(35840), v10, v64);
			v72 = a1.wrapping_add((((v64.wrapping_mul(v54) as u64)).wrapping_mul(4u64)));
			v75 = a2.wrapping_add(((v64.wrapping_mul(v56) as u64)));
			v81 = ((v64.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v82 = a4.wrapping_add(v81);
			v83 = a5.wrapping_add(v81);
			v84 = a29.wrapping_sub(v68);
			v86 = ceq_r(a30, splat(0u32 as u32));
			v87 = and_r(v10, v86);
			v88 = any(&v87);
			if v88 {
				'b8: {
					v90 = a27.wrapping_add(0u64);
					v95 = (((v82.wrapping_add((((0u32.wrapping_add(v57) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
					v96 = (v84 >= v95);
					if v96 {
						v110 = splat(if v96 { u32::MAX } else { 0 });
						break 'b8;
					} else {
						'b13: {
							v107 = (((v83.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
							v108 = (v107 != 0u32);
							if v108 {
								v123 = splat(if v108 { u32::MAX } else { 0 });
								break 'b13;
							} else {
								v119 = (((v83.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
								v121 = bsl_r(v87, splat(if ((v119 != 0u32)) { u32::MAX } else { 0 }), splat(if v108 { u32::MAX } else { 0 }));
								v123 = v121;
								break 'b13;
							}
						}
						v124 = bsl_r(v87, v123, splat(if v96 { u32::MAX } else { 0 }));
						v110 = v124;
						break 'b8;
					}
				}
				v111 = v110;
				v112 = bic_r(v87, v111);
				v114 = (words2(bsl_r(v112, splat(0u32 as u32), splat(1u32 as u32)))[first(&v87) & 7] as u32);
				(((v90 as u64)) as *mut u32).write_unaligned(v114);
				break 'b7;
			} else {
				break 'b7;
			}
		}
		v101 = (((a27.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
		v102 = (v101 != 0u32);
		if v102 {
			return ;
		} else {
			'b16: {
				v128 = (((v72.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
				v129 = if4efe24dd03617c6(cx, fp.wrapping_add(35840), v10, v58, v128);
				v130 = (fp as u64).wrapping_add(35840);
				core::ptr::copy((v58 as u64) as *const u8, (v130 as u64) as *mut u8, 176);
				v132 = (((v75 as u64)) as *const u64).read_unaligned();
				v134 = if4efe24dd03617c6(cx, fp.wrapping_add(42496), v10, v130, ((v132 as u32)));
				v136 = (((v72.wrapping_add(56u64) as u64)) as *const u32).read_unaligned();
				v137 = if4efe24dd03617c6(cx, fp.wrapping_add(35840), v10, v58, v136);
				v139 = (((v134.wrapping_add(328u64) as u64)) as *const u64).read_unaligned();
				v140 = (v139 as u32);
				v144 = v129.wrapping_add(((428u32.wrapping_add(4u32.wrapping_mul(v140)) as u64)));
				v145 = (((v144 as u64)) as *const u32).read_unaligned();
				v148 = 428u32.wrapping_add(4u32.wrapping_mul(v140.wrapping_add(1u32)));
				if ((v145 > 0u32)) {
					v153 = v145;
					break 'b16;
				} else {
					v153 = 1u32;
					break 'b16;
				}
			}
			v157 = i65f176a58fd6c97a(cx, fp.wrapping_add(35840), v10, v83, 2u32, ((v148.wrapping_add(44u32.wrapping_mul(v153)) as u64)));
			if ((!v157)) {
				return ;
			} else {
				'b22: {
					if ((0u32 < v84)) {
						(v163, v164) = (0u32, 0u32);
						'l21: loop {
							v169 = (((v129.wrapping_add(((428u32.wrapping_add(4u32.wrapping_mul(v163)) as u64))) as u64)) as *const u32).read_unaligned();
							v170 = v164.wrapping_add(v169);
							v171 = any(&v10);
							if v171 {
								v185 = v163.wrapping_add(1u32);
								if v171 {
									if ((v185 < v84)) {
										(v163, v164) = (v185, v170);
										continue 'l21;
									} else {
										v173 = v170;
										break 'b22;
									}
								} else {
									v173 = v170;
									break 'b22;
								}
							} else {
								v173 = v170;
								break 'b22;
							}
						}
					} else {
						v173 = 0u32;
						break 'b22;
					}
				}
				v174 = fla((fp as u64).wrapping_add(22528), 176);
				v175 = fla((fp as u64).wrapping_add(28160), 176);
				i252c85bb397e126d(cx, fp.wrapping_add(35840), v10, v58, v134, v137, v84);
				v177 = fla((fp as u64).wrapping_add(48128), 176);
				cpyb((fp as u64).wrapping_add(28160), (fp as u64).wrapping_add(48128), &v10, 176);
				cpyb((fp as u64).wrapping_add(22528), (fp as u64).wrapping_add(28160), &v10, 176);
				v180 = i5e3d2e655c609172(cx, fp.wrapping_add(35840), v10, v58, v134, v84);
				if ((0u32 < v180)) {
					(v193, v194) = (0u32, splat(v173 as u32));
					'l29: loop {
						'b36: {
							v195 = add_r(splat(v193 as u32), a30);
							v196 = clt_r(v195, splat(v180 as u32));
							v197 = v196;
							v198 = and_r(v10, v197);
							v199 = any(&v198);
							if v199 {
								'b37: {
									v203 = cne_r(v195, splat(0u32 as u32));
									v204 = v203;
									v205 = and_r(v198, v204);
									v206 = any(&v205);
									if v206 {
										v222 = add64(v174, splat64(8u64 as u64));
										v223 = ld_u64(((fp as u64).wrapping_add(22528).wrapping_add(8u64)) as *const u8, iota(0), 176);
										v224 = add64(v174, splat64(40u64 as u64));
										v225 = ld_u64(((fp as u64).wrapping_add(22528).wrapping_add(8u64)) as *const u8, iota(0), 176);
										v226 = i162d2c7e0974e5c0(cx, fp.wrapping_add(36864), v205, v223, v224, v225, v195);
										v228 = bsl_r(v205, ceq_r(v226, splat(0u32 as u32)), v203);
										v231 = v228;
										break 'b37;
									} else {
										v231 = v203;
										break 'b37;
									}
								}
								'b43: {
									v232 = v231;
									v233 = and_r(v198, v232);
									v234 = any(&v233);
									if v234 {
										v236 = ifc06e1ae9b5982a0(cx, fp.wrapping_add(36864), v233, v174, v195);
										v237 = bsl_r(v233, v236, v231);
										v240 = v237;
										break 'b43;
									} else {
										v240 = v231;
										break 'b43;
									}
								}
								v241 = bsl_r(v198, v240, v196);
								v209 = v241;
								break 'b36;
							} else {
								v209 = v196;
								break 'b36;
							}
						}
						'b42: {
							v210 = fla((fp as u64).wrapping_add(34816), 8);
							v211 = v209;
							v212 = bic_r(v10, v211);
							v213 = bsl_r(v212, splat(0u32 as u32), splat(1u32 as u32));
							v214 = fla((fp as u64).wrapping_add(35072), 8);
							ib9044d1bbeaeff39(cx, fp.wrapping_add(35840), v10, v213, a30, a31, a27);
							v216 = fla((fp as u64).wrapping_add(38912), 8);
							cpyb((fp as u64).wrapping_add(35072), (fp as u64).wrapping_add(38912), &v10, 8);
							cpyb((fp as u64).wrapping_add(34816), (fp as u64).wrapping_add(35072), &v10, 8);
							v219 = and_r(v10, v211);
							v220 = any(&v219);
							if v220 {
								v243 = (((v144 as u64)) as *const u32).read_unaligned();
								v245 = v148.wrapping_add(36u32.wrapping_mul(v243));
								v246 = ld_u32(((fp as u64).wrapping_add(34816)) as *const u8, iota(0), 8);
								v251 = add_r(splat(v245 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(2u32 as u32), add_r(v194, v246)), splat(0u32 as u32))));
								{ let i = words2(v251); stj_u32(v219, splat(v84 as u32), |j| ((0u64.wrapping_add((v129 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
								v255 = (((v144 as u64)) as *const u32).read_unaligned();
								v257 = v148.wrapping_add(36u32.wrapping_mul(v255));
								v258 = ld_u32(((fp as u64).wrapping_add(34816)) as *const u8, iota(0), 8);
								v263 = add_r(splat(v257 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(2u32 as u32), add_r(v194, v258)), splat(1u32 as u32))));
								{ let i = words2(v263); stj_u32(v219, v195, |j| ((0u64.wrapping_add((v129 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
								break 'b42;
							} else {
								break 'b42;
							}
						}
						v269 = fla((fp as u64).wrapping_add(34820), 8);
						v270 = ld_u32(((fp as u64).wrapping_add(34820)) as *const u8, iota(0), 8);
						v271 = add_r(v194, v270);
						v272 = any(&v10);
						if v272 {
							v274 = v193.wrapping_add(a31);
							if v272 {
								if ((v274 < v180)) {
									(v193, v194) = (v274, v271);
									continue 'l29;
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
			}
		}
	}
}

/// `clif_rel_group_row`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i0b2de4ef114f6caa(cx: &Cx, fp: *mut u8, k: R<2>, a0: R<4>, a1: u32, a2: R<2>, a3: R<2>) -> R<2> {
	let mut v3: R<2>;
	let mut v12: u64;
	let mut v14: R<2>;
	let mut v15: R<2>;
	let mut v16: bool;
	let mut v18: u32;
	let mut v21: R<2>;
	let mut v23: R<2>;
	let mut v25: u32;
	let mut v27: R<2>;
	let mut v30: R<2>;
	let mut v33: R<2>;
	let mut v35: R<2>;
	let mut v37: R<2>;
	let mut v39: R<2>;
	let mut v44: R<2>;
	let mut v48: R<2>;
	let mut v46: R<2>;
	'b3: {
		v3 = k;
		v12 = (l64(a0)[first(&v3) & 7] as u64);
		v14 = eq64(a0, splat64(v12 as u64));
		v15 = bic_r(v3, v14);
		v16 = any(&v15);
		if v16 {
			v18 = a1.wrapping_add(112u32);
			v21 = lda_u32_o(add64(a0, splat64(((v18 as u64)) as u64)), v3);
			v23 = v21;
			v25 = (v18 & ((18446744073709551608u64 as u32)));
			v27 = add_r(splat(v25 as u32), mul_r(v23, splat(8u32 as u32)));
			v30 = add_r(add_r(v27, mul_r(a2, splat(120u32 as u32))), splat(40u32 as u32));
			v33 = lda_u32_o(add64(a0, cat_w(v30, R([vdupq_n_u32(0); 2]))), v3);
			v35 = v33;
			v37 = and_r(v30, splat(((18446744073709551612u64 as u32)) as u32));
			v39 = add_r(v37, mul_r(v35, splat(4u32 as u32)));
			v44 = lda_u32_o(add64(a0, cat_w(add_r(v39, mul_r(a3, splat(4u32 as u32))), R([vdupq_n_u32(0); 2]))), v3);
			v48 = v44;
			break 'b3;
		} else {
			v46 = i619b592873e28e85(cx, fp.wrapping_add(0), v3, v12, a1, a2, a3);
			v48 = v46;
			break 'b3;
		}
	}
	return v48;
}

/// `doc_of`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i0b790e00e160bafd(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: u64, a2: u64) {
	let mut v3: R<2>;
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
	let mut v28: R<4>;
	let mut v32: R<4>;
	let mut v36: R<4>;
	let mut v38: R<4>;
	let mut v40: R<4>;
	let mut v42: R<4>;
	let mut v45: R<4>;
	let mut v47: R<4>;
	let mut v49: R<4>;
	v3 = k;
	v9 = (fp as u64).wrapping_add(6144);
	core::ptr::copy((a2 as u64) as *const u8, (v9 as u64) as *mut u8, 32);
	v12 = (((a1.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
	v13 = if4efe24dd03617c6(cx, fp.wrapping_add(18432), v3, a0, v12);
	v14 = (((v9 as u64)) as *const u64).read_unaligned();
	v16 = (((a1.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
	v17 = if4efe24dd03617c6(cx, fp.wrapping_add(18432), v3, a0, v16);
	v18 = (fp as u64).wrapping_add(6160);
	v19 = (((v18 as u64)) as *const u64).read_unaligned();
	v20 = (fp as u64).wrapping_add(6168);
	v21 = (((v20 as u64)) as *const u64).read_unaligned();
	v23 = (((a1.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v24 = if4efe24dd03617c6(cx, fp.wrapping_add(18432), v3, a0, v23);
	v26 = (((a1.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v27 = if4efe24dd03617c6(cx, fp.wrapping_add(18432), v3, a0, v26);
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
	ied7466f60d0163a5(cx, fp.wrapping_add(31744), v3, v42, splat64(v21 as u64), add64(v28, splat64(40u64 as u64)));
	v45 = fla((fp as u64).wrapping_add(26112), 176);
	cpyb((fp as u64).wrapping_add(26112), (fp as u64).wrapping_add(20224), &v3, 176);
	v47 = fla((fp as u64).wrapping_add(7168), 176);
	cpyb((fp as u64).wrapping_add(7168), (fp as u64).wrapping_add(26112), &v3, 176);
	v49 = fla((fp as u64).wrapping_add(12800), 176);
	cpyb((fp as u64).wrapping_add(12800), (fp as u64).wrapping_add(7168), &v3, 176);
	return ;
}

