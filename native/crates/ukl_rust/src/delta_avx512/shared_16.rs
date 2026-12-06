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
pub(super) unsafe fn i2f9674bd9769193a(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: u64, a2: R<1>, a3: R<1>, a4: R<1>, a5: u64, a6: R<1>, a7: bool) -> R<1> {
	let mut v25: R<1>;
	let mut v34: R<1>;
	let mut v36: u32;
	let mut v56: u32;
	let mut v57: R<2>;
	let mut v58: R<1>;
	let mut v60: R<1>;
	let mut v61: R<1>;
	let mut v62: R<1>;
	let mut v63: bool;
	let mut v65: R<2>;
	let mut v66: R<2>;
	let mut v67: R<2>;
	let mut v68: R<2>;
	let mut v69: R<1>;
	let mut v70: R<2>;
	let mut v71: R<1>;
	let mut v72: R<1>;
	let mut v73: R<1>;
	let mut v74: R<1>;
	let mut v75: bool;
	let mut v78: R<1>;
	let mut v80: R<1>;
	let mut v81: R<1>;
	let mut v84: R<1>;
	let mut v85: R<2>;
	let mut v86: R<1>;
	let mut v87: R<1>;
	let mut v89: u32;
	let mut v90: i64;
	let mut v92: u32;
	let mut v93: i64;
	let mut v95: u32;
	let mut v96: i64;
	let mut v98: R<1>;
	let mut v99: u32;
	let mut v100: R<1>;
	let mut v101: R<1>;
	let mut v102: bool;
	let mut v138: R<1>;
	let mut v139: R<1>;
	let mut v140: bool;
	let mut v104: R<1>;
	let mut v105: R<1>;
	let mut v143: R<1>;
	let mut v144: R<2>;
	let mut v145: R<1>;
	let mut v147: R<1>;
	let mut v148: R<1>;
	let mut v149: bool;
	let mut v106: R<1>;
	let mut v107: R<1>;
	let mut v108: R<1>;
	let mut v109: R<1>;
	let mut v110: R<1>;
	let mut v111: R<1>;
	let mut v112: R<2>;
	let mut v113: R<1>;
	let mut v116: R<1>;
	let mut v117: R<1>;
	let mut v119: R<2>;
	let mut v122: R<1>;
	let mut v124: R<2>;
	let mut v127: R<1>;
	let mut v129: R<2>;
	let mut v130: R<1>;
	let mut v132: R<1>;
	let mut v134: R<2>;
	let mut v153: R<1>;
	let mut v154: R<2>;
	let mut v155: R<1>;
	let mut v156: R<1>;
	let mut v157: R<1>;
	let mut v158: R<1>;
	let mut v159: R<1>;
	let mut v162: R<1>;
	let mut v163: R<1>;
	let mut v164: R<1>;
	let mut v167: R<1>;
	let mut v168: R<1>;
	let mut v177: R<1>;
	let mut v169: R<1>;
	let mut v170: bool;
	let mut v179: R<1>;
	let mut v183: R<1>;
	let mut v185: R<2>;
	let mut v186: R<1>;
	let mut v188: R<1>;
	let mut v189: R<1>;
	let mut v190: R<1>;
	let mut v192: R<1>;
	let mut v193: R<1>;
	let mut v194: R<1>;
	let mut v195: R<1>;
	let mut v196: R<1>;
	let mut v197: R<1>;
	let mut v203: R<1>;
	let mut v205: R<2>;
	let mut v206: R<1>;
	let mut v210: R<1>;
	let mut v212: R<2>;
	let mut v214: R<1>;
	let mut v218: R<1>;
	let mut v222: R<1>;
	let mut v226: R<1>;
	let mut v230: R<2>;
	let mut v1496: u64;
	let mut v232: R<1>;
	let mut v233: bool;
	let mut v235: R<1>;
	let mut v237: R<1>;
	let mut v238: R<1>;
	let mut v239: bool;
	let mut v172: u32;
	let mut v247: R<1>;
	let mut v251: R<1>;
	let mut v255: R<1>;
	let mut v259: R<1>;
	let mut v263: R<1>;
	let mut v267: R<1>;
	let mut v271: R<1>;
	let mut v284: R<1>;
	let mut v285: u32;
	let mut v286: R<1>;
	let mut v287: R<1>;
	let mut v288: R<1>;
	let mut v277: R<1>;
	let mut v278: R<1>;
	let mut v279: R<1>;
	let mut v280: R<1>;
	let mut v242: R<2>;
	let mut v244: R<1>;
	let mut v289: bool;
	let mut v281: R<1>;
	let mut v282: bool;
	let mut v298: R<1>;
	let mut v299: R<1>;
	let mut v300: bool;
	let mut v291: R<1>;
	let mut v292: R<1>;
	let mut v293: R<1>;
	let mut v411: R<1>;
	let mut v412: u32;
	let mut v413: R<2>;
	let mut v414: R<1>;
	let mut v415: R<1>;
	let mut v416: R<1>;
	let mut v417: R<1>;
	let mut v418: R<1>;
	let mut v419: R<1>;
	let mut v303: R<2>;
	let mut v304: R<1>;
	let mut v306: u32;
	let mut v307: u32;
	let mut v308: R<1>;
	let mut v310: R<2>;
	let mut v313: R<1>;
	let mut v314: R<1>;
	let mut v315: R<1>;
	let mut v316: bool;
	let mut v294: R<1>;
	let mut v295: bool;
	let mut v420: bool;
	let mut v319: R<2>;
	let mut v320: R<1>;
	let mut v322: R<1>;
	let mut v323: R<1>;
	let mut v324: R<1>;
	let mut v325: R<1>;
	let mut v328: R<1>;
	let mut v331: R<1>;
	let mut v332: R<1>;
	let mut v333: bool;
	let mut v336: R<1>;
	let mut v337: R<1>;
	let mut v397: R<1>;
	let mut v404: R<1>;
	let mut v406: R<1>;
	let mut v429: R<1>;
	let mut v430: R<1>;
	let mut v431: bool;
	let mut v422: R<1>;
	let mut v423: R<1>;
	let mut v424: R<1>;
	let mut v354: R<1>;
	let mut v339: R<1>;
	let mut v340: R<1>;
	let mut v341: R<1>;
	let mut v342: R<1>;
	let mut v343: R<1>;
	let mut v345: R<1>;
	let mut v346: R<1>;
	let mut v347: R<1>;
	let mut v348: R<1>;
	let mut v349: R<1>;
	let mut v350: bool;
	let mut v434: bool;
	let mut v425: R<1>;
	let mut v426: bool;
	let mut v357: R<1>;
	let mut v360: R<1>;
	let mut v361: R<1>;
	let mut v364: R<1>;
	let mut v367: u32;
	let mut v368: R<1>;
	let mut v373: u32;
	let mut v374: R<1>;
	let mut v376: R<2>;
	let mut v377: R<2>;
	let mut v381: u32;
	let mut v382: R<1>;
	let mut v384: R<2>;
	let mut v385: R<2>;
	let mut v392: R<1>;
	let mut v438: R<1>;
	let mut v441: R<1>;
	let mut v1271: R<1>;
	let mut v1272: bool;
	let mut v442: R<1>;
	let mut v443: R<1>;
	let mut v444: R<1>;
	let mut v445: R<1>;
	let mut v446: bool;
	let mut v1276: R<1>;
	let mut v1282: R<1>;
	let mut v1288: R<1>;
	let mut v1294: R<1>;
	let mut v1300: R<1>;
	let mut v1306: R<1>;
	let mut v1312: R<1>;
	let mut v1318: R<1>;
	let mut v1322: R<1>;
	let mut v1324: R<1>;
	let mut v1325: R<1>;
	let mut v1328: R<1>;
	let mut v1329: R<1>;
	let mut v394: u32;
	let mut v448: bool;
	let mut v451: R<1>;
	let mut v1330: R<1>;
	let mut v1331: bool;
	let mut v472: R<1>;
	let mut v470: R<1>;
	let mut v455: R<2>;
	let mut v456: R<1>;
	let mut v457: R<2>;
	let mut v1494: u64;
	let mut v458: R<2>;
	let mut v1495: u64;
	let mut v460: R<2>;
	let mut v461: R<2>;
	let mut v462: R<1>;
	let mut v464: R<1>;
	let mut v465: R<1>;
	let mut v466: bool;
	let mut v1334: R<1>;
	let mut v1340: R<1>;
	let mut v1346: R<1>;
	let mut v1352: R<1>;
	let mut v1354: R<2>;
	let mut v1359: R<1>;
	let mut v1365: R<1>;
	let mut v1371: R<1>;
	let mut v1377: R<1>;
	let mut v1378: u32;
	let mut v1379: R<1>;
	let mut v1380: R<1>;
	let mut v1381: R<1>;
	let mut v473: R<1>;
	let mut v475: R<1>;
	let mut v476: u32;
	let mut v477: R<1>;
	let mut v665: R<2>;
	let mut v1497: u64;
	let mut v667: R<1>;
	let mut v669: R<1>;
	let mut v670: R<1>;
	let mut v671: R<1>;
	let mut v672: R<1>;
	let mut v673: R<1>;
	let mut v674: R<1>;
	let mut v675: R<1>;
	let mut v678: R<1>;
	let mut v679: R<1>;
	let mut v680: R<1>;
	let mut v681: R<1>;
	let mut v1382: bool;
	let mut v478: bool;
	let mut v682: R<1>;
	let mut v683: R<1>;
	let mut v684: bool;
	let mut v1391: R<1>;
	let mut v1392: R<1>;
	let mut v1393: bool;
	let mut v1384: R<1>;
	let mut v1385: R<1>;
	let mut v1386: R<1>;
	let mut v487: R<1>;
	let mut v491: R<1>;
	let mut v492: R<1>;
	let mut v493: bool;
	let mut v480: R<1>;
	let mut v688: R<1>;
	let mut v689: R<1>;
	let mut v690: R<1>;
	let mut v691: R<1>;
	let mut v692: R<1>;
	let mut v693: R<1>;
	let mut v1396: R<2>;
	let mut v1397: R<1>;
	let mut v1398: R<1>;
	let mut v1400: R<1>;
	let mut v1402: R<1>;
	let mut v1403: R<1>;
	let mut v1404: R<1>;
	let mut v1405: bool;
	let mut v1387: R<1>;
	let mut v1388: bool;
	let mut v496: u64;
	let mut v499: R<1>;
	let mut v500: R<1>;
	let mut v501: R<1>;
	let mut v502: bool;
	let mut v481: R<1>;
	let mut v483: R<1>;
	let mut v484: R<1>;
	let mut v485: bool;
	let mut v698: R<1>;
	let mut v701: R<1>;
	let mut v694: R<1>;
	let mut v695: bool;
	let mut v1408: R<2>;
	let mut v1409: R<1>;
	let mut v1411: R<1>;
	let mut v1412: R<1>;
	let mut v1413: R<1>;
	let mut v1414: R<1>;
	let mut v1415: R<1>;
	let mut v1416: R<1>;
	let mut v1419: R<1>;
	let mut v1422: R<1>;
	let mut v1423: R<1>;
	let mut v1426: R<1>;
	let mut v1427: R<1>;
	let mut v1428: R<1>;
	let mut v1429: R<1>;
	let mut v1485: R<1>;
	let mut v1489: R<1>;
	let mut v1491: R<1>;
	let mut v505: R<1>;
	let mut v506: R<1>;
	let mut v509: R<1>;
	let mut v521: R<1>;
	let mut v522: u32;
	let mut v523: R<1>;
	let mut v702: R<1>;
	let mut v703: R<1>;
	let mut v705: R<1>;
	let mut v706: R<1>;
	let mut v707: R<1>;
	let mut v708: R<1>;
	let mut v710: R<1>;
	let mut v711: R<1>;
	let mut v714: R<1>;
	let mut v716: R<1>;
	let mut v717: u32;
	let mut v718: R<1>;
	let mut v719: R<1>;
	let mut v720: R<1>;
	let mut v721: R<1>;
	let mut v722: R<1>;
	let mut v1268: u32;
	let mut v1431: R<1>;
	let mut v1432: R<1>;
	let mut v1433: R<1>;
	let mut v1434: R<1>;
	let mut v1435: R<1>;
	let mut v1437: R<1>;
	let mut v1438: R<1>;
	let mut v1439: R<1>;
	let mut v1440: R<1>;
	let mut v1441: R<1>;
	let mut v1442: bool;
	let mut v510: R<1>;
	let mut v511: R<1>;
	let mut v512: R<1>;
	let mut v513: R<1>;
	let mut v514: bool;
	let mut v524: bool;
	let mut v723: bool;
	let mut v1446: R<1>;
	let mut v1448: R<1>;
	let mut v1454: R<1>;
	let mut v1460: R<1>;
	let mut v1462: R<2>;
	let mut v1463: R<2>;
	let mut v1468: R<1>;
	let mut v1470: R<2>;
	let mut v1471: R<2>;
	let mut v1478: R<1>;
	let mut v516: u32;
	let mut v529: R<1>;
	let mut v532: R<1>;
	let mut v533: R<1>;
	let mut v534: bool;
	let mut v526: R<1>;
	let mut v734: R<1>;
	let mut v735: R<1>;
	let mut v736: bool;
	let mut v725: R<1>;
	let mut v726: R<1>;
	let mut v727: R<1>;
	let mut v728: R<1>;
	let mut v729: R<1>;
	let mut v537: u64;
	let mut v540: R<1>;
	let mut v541: R<1>;
	let mut v542: R<1>;
	let mut v543: bool;
	let mut v527: R<1>;
	let mut v561: R<1>;
	let mut v562: u32;
	let mut v563: R<1>;
	let mut v739: R<2>;
	let mut v740: R<1>;
	let mut v742: R<1>;
	let mut v743: R<1>;
	let mut v744: R<1>;
	let mut v745: R<1>;
	let mut v746: R<1>;
	let mut v747: bool;
	let mut v730: R<1>;
	let mut v731: bool;
	let mut v1480: u32;
	let mut v546: R<1>;
	let mut v548: R<1>;
	let mut v551: R<1>;
	let mut v564: bool;
	let mut v750: R<1>;
	let mut v751: R<1>;
	let mut v752: R<1>;
	let mut v753: bool;
	let mut v756: R<1>;
	let mut v757: R<1>;
	let mut v777: R<1>;
	let mut v778: R<1>;
	let mut v779: bool;
	let mut v552: R<1>;
	let mut v553: R<1>;
	let mut v554: R<1>;
	let mut v555: R<1>;
	let mut v556: bool;
	let mut v568: R<1>;
	let mut v571: R<1>;
	let mut v572: R<1>;
	let mut v573: bool;
	let mut v566: R<1>;
	let mut v759: R<2>;
	let mut v760: R<1>;
	let mut v762: R<1>;
	let mut v765: R<1>;
	let mut v782: R<1>;
	let mut v783: R<1>;
	let mut v786: R<1>;
	let mut v558: u32;
	let mut v576: u64;
	let mut v580: R<1>;
	let mut v581: R<1>;
	let mut v582: R<1>;
	let mut v583: R<1>;
	let mut v584: bool;
	let mut v766: R<1>;
	let mut v767: R<1>;
	let mut v768: R<1>;
	let mut v770: R<1>;
	let mut v771: R<1>;
	let mut v772: R<1>;
	let mut v774: u32;
	let mut v787: R<1>;
	let mut v788: bool;
	let mut v587: u32;
	let mut v590: R<1>;
	let mut v591: R<1>;
	let mut v594: R<1>;
	let mut v797: R<1>;
	let mut v798: u32;
	let mut v799: R<1>;
	let mut v792: R<1>;
	let mut v793: R<1>;
	let mut v794: R<1>;
	let mut v795: R<1>;
	let mut v595: R<1>;
	let mut v596: R<1>;
	let mut v597: bool;
	let mut v800: bool;
	let mut v601: R<1>;
	let mut v602: u32;
	let mut v603: R<1>;
	let mut v821: bool;
	let mut v802: R<1>;
	let mut v860: R<1>;
	let mut v861: R<1>;
	let mut v862: R<1>;
	let mut v865: R<1>;
	let mut v866: R<1>;
	let mut v867: R<1>;
	let mut v868: R<1>;
	let mut v869: R<1>;
	let mut v870: R<1>;
	let mut v871: R<1>;
	let mut v873: R<1>;
	let mut v875: R<1>;
	let mut v876: R<1>;
	let mut v878: R<1>;
	let mut v879: R<1>;
	let mut v880: bool;
	let mut v883: R<1>;
	let mut v884: R<1>;
	let mut v885: R<1>;
	let mut v886: R<1>;
	let mut v887: R<1>;
	let mut v604: bool;
	let mut v825: R<1>;
	let mut v828: R<1>;
	let mut v803: R<1>;
	let mut v805: R<1>;
	let mut v806: R<1>;
	let mut v807: R<1>;
	let mut v808: R<1>;
	let mut v809: R<1>;
	let mut v810: R<1>;
	let mut v812: R<1>;
	let mut v813: R<1>;
	let mut v814: R<1>;
	let mut v815: R<1>;
	let mut v816: R<1>;
	let mut v817: R<1>;
	let mut v818: R<1>;
	let mut v819: R<1>;
	let mut v892: R<1>;
	let mut v895: R<1>;
	let mut v896: R<1>;
	let mut v897: R<1>;
	let mut v898: bool;
	let mut v888: R<1>;
	let mut v889: R<1>;
	let mut v890: bool;
	let mut v613: bool;
	let mut v606: R<1>;
	let mut v829: R<1>;
	let mut v830: R<1>;
	let mut v831: bool;
	let mut v901: R<1>;
	let mut v902: R<1>;
	let mut v903: bool;
	let mut v906: R<1>;
	let mut v936: R<1>;
	let mut v939: R<1>;
	let mut v940: R<1>;
	let mut v941: bool;
	let mut v617: R<1>;
	let mut v620: R<1>;
	let mut v607: R<1>;
	let mut v609: R<1>;
	let mut v610: R<1>;
	let mut v611: R<1>;
	let mut v837: u64;
	let mut v838: u32;
	let mut v840: bool;
	let mut v920: R<1>;
	let mut v921: R<1>;
	let mut v922: R<1>;
	let mut v923: bool;
	let mut v926: R<1>;
	let mut v909: R<1>;
	let mut v910: R<1>;
	let mut v911: R<1>;
	let mut v912: R<1>;
	let mut v915: R<1>;
	let mut v916: R<1>;
	let mut v918: R<1>;
	let mut v945: R<1>;
	let mut v946: R<1>;
	let mut v947: bool;
	let mut v950: R<1>;
	let mut v951: R<1>;
	let mut v621: R<1>;
	let mut v622: R<1>;
	let mut v623: bool;
	let mut v843: u32;
	let mut v846: R<1>;
	let mut v849: R<1>;
	let mut v929: R<1>;
	let mut v930: R<1>;
	let mut v933: R<1>;
	let mut v927: R<1>;
	let mut v959: R<1>;
	let mut v960: R<1>;
	let mut v962: R<1>;
	let mut v963: R<1>;
	let mut v965: R<1>;
	let mut v966: R<1>;
	let mut v970: R<1>;
	let mut v973: R<1>;
	let mut v952: R<1>;
	let mut v954: R<1>;
	let mut v955: R<1>;
	let mut v956: bool;
	let mut v625: R<1>;
	let mut v628: R<1>;
	let mut v629: R<1>;
	let mut v630: R<1>;
	let mut v635: R<1>;
	let mut v636: R<1>;
	let mut v637: R<1>;
	let mut v638: bool;
	let mut v850: R<1>;
	let mut v851: R<1>;
	let mut v852: R<1>;
	let mut v853: R<1>;
	let mut v854: bool;
	let mut v934: R<1>;
	let mut v975: R<1>;
	let mut v976: R<1>;
	let mut v977: bool;
	let mut v1058: R<1>;
	let mut v1061: R<1>;
	let mut v1062: R<1>;
	let mut v1065: R<1>;
	let mut v641: R<1>;
	let mut v642: R<1>;
	let mut v645: R<1>;
	let mut v856: u32;
	let mut v979: R<2>;
	let mut v980: R<1>;
	let mut v982: R<1>;
	let mut v983: R<1>;
	let mut v984: bool;
	let mut v987: R<1>;
	let mut v1066: R<1>;
	let mut v1068: R<1>;
	let mut v1074: R<1>;
	let mut v1076: R<2>;
	let mut v1081: R<1>;
	let mut v1087: R<1>;
	let mut v1089: R<2>;
	let mut v1090: R<2>;
	let mut v1095: R<1>;
	let mut v1097: R<2>;
	let mut v1098: R<2>;
	let mut v1103: R<1>;
	let mut v1108: R<1>;
	let mut v1109: u32;
	let mut v1110: R<1>;
	let mut v646: R<1>;
	let mut v647: R<1>;
	let mut v648: bool;
	let mut v994: R<2>;
	let mut v995: R<1>;
	let mut v997: R<1>;
	let mut v998: R<1>;
	let mut v999: bool;
	let mut v989: R<1>;
	let mut v990: R<1>;
	let mut v991: R<1>;
	let mut v992: bool;
	let mut v1111: bool;
	let mut v650: R<1>;
	let mut v652: R<1>;
	let mut v655: R<1>;
	let mut v1004: R<1>;
	let mut v1007: R<1>;
	let mut v1009: R<1>;
	let mut v1010: R<1>;
	let mut v1011: R<1>;
	let mut v1012: R<1>;
	let mut v1013: bool;
	let mut v1040: R<1>;
	let mut v1043: R<1>;
	let mut v1149: R<1>;
	let mut v1150: R<1>;
	let mut v1151: bool;
	let mut v1113: R<1>;
	let mut v656: R<1>;
	let mut v657: R<1>;
	let mut v658: R<1>;
	let mut v659: R<1>;
	let mut v660: bool;
	let mut v1017: R<1>;
	let mut v1019: R<1>;
	let mut v1020: R<1>;
	let mut v1022: R<1>;
	let mut v1023: R<1>;
	let mut v1025: R<1>;
	let mut v1026: R<1>;
	let mut v1031: R<1>;
	let mut v1034: R<1>;
	let mut v1048: R<1>;
	let mut v1049: R<1>;
	let mut v1050: R<1>;
	let mut v1051: R<1>;
	let mut v1052: R<1>;
	let mut v1053: R<1>;
	let mut v1054: R<1>;
	let mut v1154: R<2>;
	let mut v1155: R<1>;
	let mut v1156: R<1>;
	let mut v1158: R<1>;
	let mut v1160: R<1>;
	let mut v1162: R<2>;
	let mut v1165: R<1>;
	let mut v1166: R<1>;
	let mut v1167: bool;
	let mut v1115: R<1>;
	let mut v1118: R<1>;
	let mut v1120: R<2>;
	let mut v1122: R<1>;
	let mut v1124: R<1>;
	let mut v1128: R<1>;
	let mut v1129: R<1>;
	let mut v1135: R<1>;
	let mut v1142: R<1>;
	let mut v1144: R<1>;
	let mut v1145: R<1>;
	let mut v1146: R<1>;
	let mut v662: u32;
	let mut v1035: R<1>;
	let mut v1036: R<1>;
	let mut v1037: R<1>;
	let mut v1170: R<2>;
	let mut v1171: R<1>;
	let mut v1172: R<1>;
	let mut v1175: R<1>;
	let mut v1176: R<1>;
	let mut v1177: R<1>;
	let mut v1178: R<1>;
	let mut v1181: R<1>;
	let mut v1183: R<2>;
	let mut v1184: R<1>;
	let mut v1185: R<1>;
	let mut v1186: bool;
	let mut v1189: R<1>;
	let mut v1190: R<1>;
	let mut v1229: R<1>;
	let mut v1230: R<1>;
	let mut v1231: R<1>;
	let mut v1232: R<1>;
	let mut v1233: R<1>;
	let mut v1234: R<1>;
	let mut v1235: bool;
	let mut v1191: R<1>;
	let mut v1193: R<1>;
	let mut v1196: R<1>;
	let mut v1197: R<1>;
	let mut v1200: R<1>;
	let mut v1204: R<1>;
	let mut v1210: R<1>;
	let mut v1212: R<2>;
	let mut v1213: R<2>;
	let mut v1218: R<1>;
	let mut v1220: R<2>;
	let mut v1221: R<2>;
	let mut v1226: R<1>;
	let mut v1227: bool;
	let mut v1239: R<1>;
	let mut v1242: R<1>;
	let mut v1243: R<1>;
	let mut v1244: R<1>;
	let mut v1245: bool;
	let mut v1265: u32;
	let mut v1248: R<1>;
	let mut v1251: R<1>;
	let mut v1252: bool;
	let mut v1255: R<1>;
	let mut v1256: R<1>;
	let mut v1259: R<1>;
	let mut v1262: R<1>;
	'b5: {
		v25 = k;
		v34 = R([vdupq_n_u32(0); 1]);
		v36 = 0u32;
		v56 = (((a0.wrapping_add(204u64) as u64)) as *const u32).read_unaligned();
		v57 = fla((fp as u64).wrapping_add(8704), 56);
		v58 = i265d7a69b2d8fa94(cx, fp.wrapping_add(22528), v25, splat64(a0 as u64), splat64(a1 as u64), a2, a3, v57);
		v60 = ceq_r(v58, R([vdupq_n_u32(0); 1]));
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
					v80 = i39f9702b172844b4(cx, fp.wrapping_add(22528), v74, a0, a1, v65, v67);
					v81 = bsl_r(v74, v80, v72);
					v84 = v81;
					break 'b6;
				} else {
					v84 = v72;
					break 'b6;
				}
			}
			v85 = ie7b5edcdd736a5bd(cx, fp.wrapping_add(22528), v62, splat64(a1 as u64), v57);
			v86 = i58515aae9c5ff8bf(cx, fp.wrapping_add(22528), v62, splat64(a0 as u64), splat64(a1 as u64), v57);
			v87 = i400d9b9c38a261d5(cx, fp.wrapping_add(22528), v62, splat64(a1 as u64), v57);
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
								v143 = i8e0890a328a43d23(cx, fp.wrapping_add(22528), v139, splat64(a0 as u64), splat64(a1 as u64), v57, splat(v99 as u32));
								v144 = icab294ca6795660f(cx, fp.wrapping_add(22528), v139, splat64(a0 as u64), splat64(a1 as u64), v57, v143);
								v145 = i3e2acf600683c08c(cx, fp.wrapping_add(22528), v139, a1, v144);
								v147 = ceq_r(v145, R([vdupq_n_u32(0); 1]));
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
					v108 = ceq_r(v84, R([vdupq_n_u32(0); 1]));
					v109 = and_r(v107, v108);
					v110 = v109;
					v111 = and_r(v62, v110);
					v112 = fla((fp as u64).wrapping_add(8748), 56);
					v113 = ld_u32(((fp as u64).wrapping_add(8748)) as *const u8, iota(0), 56);
					v116 = and_r(v109, ceq_r(v113, add_r(v104, splat(1u32 as u32))));
					v117 = add_r(a4, splat(0u32 as u32));
					v119 = add64(splat64(a1 as u64), cat_w(v117, R([vdupq_n_u32(0); 1])));
					stg_u32_o((0u64.wrapping_add((a1 as u64))) as *mut u8, v117, 1, v62, (lo::<1, 2>(v65)));
					v122 = add_r(a4, splat(4u32 as u32));
					v124 = add64(splat64(a1 as u64), cat_w(v122, R([vdupq_n_u32(0); 1])));
					stg_u32_o((0u64.wrapping_add((a1 as u64))) as *mut u8, v122, 1, v62, (lo::<1, 2>(v67)));
					v127 = add_r(a4, splat(8u32 as u32));
					v129 = add64(splat64(a1 as u64), cat_w(v127, R([vdupq_n_u32(0); 1])));
					v130 = lo::<1, 2>(v85);
					stg_u32_o((0u64.wrapping_add((a1 as u64))) as *mut u8, v127, 1, v62, v130);
					v132 = add_r(a4, splat(12u32 as u32));
					v134 = add64(splat64(a1 as u64), cat_w(v132, R([vdupq_n_u32(0); 1])));
					if ((v56 == 4294967295u32)) {
						v177 = splat(4294967295u32 as u32);
						break 'b18;
					} else {
						if v63 {
							v235 = i1521c73a666c3b45(cx, fp.wrapping_add(30720), v62, splat64(a0 as u64), v56, 0u32, v65);
							v237 = ceq_r(v235, splat(4294967295u32 as u32));
							v238 = bic_r(v62, v237);
							v239 = any(&v238);
							if v239 {
								v242 = i13b7b439943db71b(cx, fp.wrapping_add(30720), v238, a0, v56, v235, 1u32);
								v244 = bsl_r(v238, (lo::<1, 2>(v242)), splat(4294967295u32 as u32));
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
					v185 = add64(splat64(a1 as u64), cat_w(v183, R([vdupq_n_u32(0); 1])));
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
					v205 = add64(splat64(a1 as u64), cat_w(v203, R([vdupq_n_u32(0); 1])));
					v206 = bic_r(v62, v196);
					stg_u32_o((0u64.wrapping_add((a1 as u64))) as *mut u8, v203, 1, v62, add_r(v69, bsl_r(v206, splat(0u32 as u32), splat(1u32 as u32))));
					v210 = add_r(a4, splat(28u32 as u32));
					v212 = add64(splat64(a1 as u64), cat_w(v210, R([vdupq_n_u32(0); 1])));
					{ let i = words1(v210); stj_u32(v62, splat(0u32 as u32), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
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
					{ let v = splat(0u32 as u32); { let o: R<1> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(14080)).wrapping_add(0) as *const u32).add(16 * r)))); let w: R<1> = bsl_r(v62, v, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(14080)).wrapping_add(0) as *mut u32).add(16 * r), w.0[r]); } } }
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
											v304 = i0dce41be211c8536(cx, fp.wrapping_add(22528), v299, splat64(a0 as u64), splat64(a1 as u64), v57, v285, v303);
											v306 = 20u32.wrapping_add(4u32.wrapping_mul(v285));
											v307 = 4u32.wrapping_mul(v306);
											v308 = add_r(a4, splat(v307 as u32));
											v310 = add64(splat64(a1 as u64), cat_w(v308, R([vdupq_n_u32(0); 1])));
											{ let i = words1(v308); stj_u32(v299, splat(0u32 as u32), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
											v313 = ceq_r(v304, splat(1u32 as u32));
											v314 = and_r(v299, v313);
											v315 = bic_r(v299, v313);
											v316 = any(&v314);
											if v316 {
												v319 = ld64n((fp as u64).wrapping_add(15360) as u64);
												v320 = i063c1a788acef3ac(cx, fp.wrapping_add(22528), v314, a1, a4, splat(v306 as u32), v319);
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
												{ let i = words1(v308); stj_u32(v349, v336, |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
												v367 = 4u32.wrapping_mul(v306.wrapping_add(1u32));
												v368 = add_r(a4, splat(v367 as u32));
												{ let i = words1(v368); stj_u32(v349, v337, |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
												v373 = 4u32.wrapping_mul(v306.wrapping_add(2u32));
												v374 = add_r(a4, splat(v373 as u32));
												v376 = add64(splat64(a1 as u64), cat_w(v374, R([vdupq_n_u32(0); 1])));
												v377 = ld64n((fp as u64).wrapping_add(15360) as u64);
												{ let i = words1(v374); stj_u32(v349, (lo::<1, 2>(v377)), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
												v381 = 4u32.wrapping_mul(v306.wrapping_add(3u32));
												v382 = add_r(a4, splat(v381 as u32));
												v384 = add64(splat64(a1 as u64), cat_w(v382, R([vdupq_n_u32(0); 1])));
												v385 = ld64n((fp as u64).wrapping_add(15360) as u64);
												{ let i = words1(v382); stj_u32(v349, (lo::<1, 2>(shr64(v385, (32u64 as u32) % 64))), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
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
								{ let v = splat(1u32 as u32); { let o: R<1> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(14080)).wrapping_add(0) as *const u32).add(16 * r)))); let w: R<1> = bsl_r(v294, v, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(14080)).wrapping_add(0) as *mut u32).add(16 * r), w.0[r]); } } }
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
																	v505 = i89579f795dacece5(cx, fp.wrapping_add(22528), v501, splat64(a0 as u64), splat64(a1 as u64), v57, a4, v414, v476, v84, v116, v85);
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
																			v546 = ia73e04c2d0576548(cx, fp.wrapping_add(22528), v542, splat64(a0 as u64), splat64(a1 as u64), v57, splat(v522 as u32), v413, a4, v414);
																			v548 = bsl_r(v542, ceq_r(v546, R([vdupq_n_u32(0); 1])), v540);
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
																	v590 = ic09cd811529a8096(cx, fp.wrapping_add(22528), v527, splat64(a0 as u64), splat64(a1 as u64), v57, v566);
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
																					v635 = and_r(v630, eq64(and_r(shrv64(v413, and_r(lo::<1, 2>(cat_w(v628, R([vdupq_n_u32(0); 1]))), splat(63))), splat64(1u64 as u64)), splat64(0u64 as u64)));
																					v636 = v635;
																					v637 = and_r(v622, v636);
																					v638 = any(&v637);
																					if v638 {
																						v641 = ic09cd811529a8096(cx, fp.wrapping_add(22528), v637, splat64(a0 as u64), splat64(a1 as u64), v57, v629);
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
																						v650 = ia73e04c2d0576548(cx, fp.wrapping_add(22528), v647, splat64(a0 as u64), splat64(a1 as u64), v57, v629, v413, a4, v414);
																						v652 = bsl_r(v647, ceq_r(v650, R([vdupq_n_u32(0); 1])), v645);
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
										v455 = bsl_w(v430, orr_r(v413, shlv64(splat64(1u64 as u64), and_r(lo::<1, 2>(cat_w(v451, R([vdupq_n_u32(0); 1]))), splat(63)))), v413);
										v456 = i8e0890a328a43d23(cx, fp.wrapping_add(22528), v430, splat64(a0 as u64), splat64(a1 as u64), v57, v451);
										v457 = fla((fp as u64).wrapping_add(15616), 4);
										v1494 = (fp as u64).wrapping_add(15616);
										v458 = fla((fp as u64).wrapping_add(15872), 4);
										v1495 = (fp as u64).wrapping_add(15872);
										i5521d0af6603e131(cx, fp.wrapping_add(22528), v430, splat64(a0 as u64), splat64(a1 as u64), v57, v456, v1494, v1495);
										v460 = icab294ca6795660f(cx, fp.wrapping_add(22528), v430, splat64(a0 as u64), splat64(a1 as u64), v57, v456);
										v461 = ica707bd844b2bb98(cx, fp.wrapping_add(22528), v430, splat64(a0 as u64), splat64(a1 as u64), v57, v456);
										v462 = icade9bfe02ae942b(cx, fp.wrapping_add(22528), v430, splat64(a0 as u64), splat64(a1 as u64), v57, v456);
										v464 = eq64(v460, splat64(v96 as u64));
										v465 = and_r(v430, v464);
										v466 = any(&v465);
										if v466 {
											v665 = fla((fp as u64).wrapping_add(16896), 4);
											v1497 = (fp as u64).wrapping_add(16896);
											{ let v = v414; { let o: R<1> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(16896)).wrapping_add(0) as *const u32).add(16 * r)))); let w: R<1> = bsl_r(v465, v, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(16896)).wrapping_add(0) as *mut u32).add(16 * r), w.0[r]); } } }
											v667 = i8e3adf1bd7352a2b(cx, fp.wrapping_add(22528), v465, splat64(a0 as u64), splat64(a1 as u64), a4, v414, v65, v67, v456, v1496, v1497);
											v669 = cne_r(v667, splat(0u32 as u32));
											v670 = and_r(v465, v669);
											v671 = bsl_r(v670, v667, v416);
											v672 = orr_r(v415, v670);
											v673 = bic_r(v465, v672);
											v674 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((fp as u64).wrapping_add(16896)).wrapping_add(0) as *const u32).add(16 * r))));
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
																v740 = i034fb377ff61d5d8(cx, fp.wrapping_add(22528), v735, splat64(a0 as u64), splat64(a1 as u64), v57, v456, splat(v717 as u32), v739);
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
																			v760 = i063c1a788acef3ac(cx, fp.wrapping_add(22528), v752, a1, a4, v680, v759);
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
															v782 = i739bcc51bf7f2e50(cx, fp.wrapping_add(22528), v778, a1, v461, v462);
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
															v865 = and_r(ceq_r(v701, R([vdupq_n_u32(0); 1])), v727);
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
																	v895 = orr_r(v727, and_r(v892, ceq_r(v116, R([vdupq_n_u32(0); 1]))));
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
																						v929 = i7ca49db46b4d2cc2(cx, fp.wrapping_add(22528), v922, a0, v461);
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
																		v980 = i034fb377ff61d5d8(cx, fp.wrapping_add(22528), v976, splat64(a0 as u64), splat64(a1 as u64), v57, v456, v973, v979);
																		v982 = ceq_r(v980, splat(1u32 as u32));
																		v983 = and_r(v976, v982);
																		v984 = any(&v983);
																		if v984 {
																			v994 = ld64n((fp as u64).wrapping_add(19968) as u64);
																			v995 = i063c1a788acef3ac(cx, fp.wrapping_add(22528), v983, a1, a4, v680, v994);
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
																v1048 = orr_r(ceq_r(and_r(v84, ceq_r(v786, splat(6u32 as u32))), R([vdupq_n_u32(0); 1])), v701);
																v1049 = and_r(v991, v1048);
																v1050 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((fp as u64).wrapping_add(14080)).wrapping_add(0) as *const u32).add(16 * r))));
																v1051 = bsl_r(v1049, v1050, splat(4294967295u32 as u32));
																v1052 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((fp as u64).wrapping_add(14080)).wrapping_add(0) as *const u32).add(16 * r))));
																v1053 = bsl_r(v1049, v1052, v1043);
																v1054 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((fp as u64).wrapping_add(14080)).wrapping_add(0) as *const u32).add(16 * r))));
																{ let v = add_r(v1054, splat(1u32 as u32)); { let o: R<1> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(14080)).wrapping_add(0) as *const u32).add(16 * r)))); let w: R<1> = bsl_r(v1049, v, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(14080)).wrapping_add(0) as *mut u32).add(16 * r), w.0[r]); } } }
																(v950, v951) = (v1051, v1053);
																break 'b193;
															} else {
																(v950, v951) = (splat(4294967295u32 as u32), splat(255u32 as u32));
																break 'b193;
															}
														}
														'b207: {
															v952 = i4752b7dc72e004f5(cx, fp.wrapping_add(22528), v889, splat64(a0 as u64), splat64(a1 as u64), v57, v456);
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
														v1066 = i72e448c3a97d9295(cx, fp.wrapping_add(22528), v889, splat64(a0 as u64), splat64(a1 as u64), v57, v456);
														v1068 = add_r(a4, mul_r(splat(4u32 as u32), v680));
														{ let i = words1(v1068); stj_u32(v889, v884, |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
														v1074 = add_r(a4, mul_r(splat(4u32 as u32), add_r(v680, splat(1u32 as u32))));
														v1076 = add64(splat64(a1 as u64), cat_w(v1074, R([vdupq_n_u32(0); 1])));
														{ let i = words1(v1074); stj_u32(v889, (lo::<1, 2>(v461)), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
														v1081 = add_r(a4, mul_r(splat(4u32 as u32), add_r(v680, splat(2u32 as u32))));
														{ let i = words1(v1081); stj_u32(v889, v462, |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
														v1087 = add_r(a4, mul_r(splat(4u32 as u32), add_r(v680, splat(4u32 as u32))));
														v1089 = add64(splat64(a1 as u64), cat_w(v1087, R([vdupq_n_u32(0); 1])));
														v1090 = { let lo: R<1> = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((fp as u64).wrapping_add(15616)).wrapping_add(0) as *const u32).add(16 * r)))); let hi: R<1> = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((fp as u64).wrapping_add(15616)).wrapping_add(128) as *const u32).add(16 * r)))); R::<2>(core::array::from_fn(|r| if r < 1 { lo.0[r] } else { hi.0[r - 1] })) };
														{ let i = words1(v1087); stj_u32(v889, (lo::<1, 2>(v1090)), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
														v1095 = add_r(a4, mul_r(splat(4u32 as u32), add_r(v680, splat(5u32 as u32))));
														v1097 = add64(splat64(a1 as u64), cat_w(v1095, R([vdupq_n_u32(0); 1])));
														v1098 = { let lo: R<1> = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((fp as u64).wrapping_add(15872)).wrapping_add(0) as *const u32).add(16 * r)))); let hi: R<1> = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((fp as u64).wrapping_add(15872)).wrapping_add(128) as *const u32).add(16 * r)))); R::<2>(core::array::from_fn(|r| if r < 1 { lo.0[r] } else { hi.0[r - 1] })) };
														{ let i = words1(v1095); stj_u32(v889, (lo::<1, 2>(v1098)), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
														v1103 = add_r(a4, mul_r(splat(4u32 as u32), add_r(v680, splat(6u32 as u32))));
														{ let i = words1(v1103); stj_u32(v889, v950, |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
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
																			v1155 = i034fb377ff61d5d8(cx, fp.wrapping_add(22528), v1150, splat64(a0 as u64), splat64(a1 as u64), v57, v456, splat(v1109 as u32), v1154);
																			v1156 = add_r(v680, splat(8u32 as u32));
																			v1158 = add_r(v1156, splat(4u32.wrapping_mul(v1109) as u32));
																			v1160 = add_r(a4, mul_r(splat(4u32 as u32), v1158));
																			v1162 = add64(splat64(a1 as u64), cat_w(v1160, R([vdupq_n_u32(0); 1])));
																			{ let i = words1(v1160); stj_u32(v1150, splat(0u32 as u32), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																			v1165 = ceq_r(v1155, splat(1u32 as u32));
																			v1166 = and_r(v1150, v1165);
																			v1167 = any(&v1166);
																			if v1167 {
																				v1170 = ld64n((fp as u64).wrapping_add(20736) as u64);
																				v1171 = i063c1a788acef3ac(cx, fp.wrapping_add(22528), v1166, a1, a4, v1158, v1170);
																				v1172 = cne_r(v1171, splat(4294967295u32 as u32));
																				v1175 = and_r(v1172, cge_r(v1171, v680));
																				v1176 = and_r(v1166, v1175);
																				v1177 = bic_r(v1166, v1175);
																				v1178 = bsl_r(v1176, splat(3u32 as u32), v1155);
																				v1181 = add_r(a4, mul_r(splat(4u32 as u32), add_r(v1171, splat(1u32 as u32))));
																				v1183 = add64(splat64(a1 as u64), cat_w(v1181, R([vdupq_n_u32(0); 1])));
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
																		{ let i = words1(v1160); stj_u32(v1150, v1189, |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																		v1204 = add_r(a4, mul_r(splat(4u32 as u32), add_r(v1158, splat(1u32 as u32))));
																		{ let i = words1(v1204); stj_u32(v1150, v1190, |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																		v1210 = add_r(a4, mul_r(splat(4u32 as u32), add_r(v1158, splat(2u32 as u32))));
																		v1212 = add64(splat64(a1 as u64), cat_w(v1210, R([vdupq_n_u32(0); 1])));
																		v1213 = ld64n((fp as u64).wrapping_add(20736) as u64);
																		{ let i = words1(v1210); stj_u32(v1150, (lo::<1, 2>(v1213)), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																		v1218 = add_r(a4, mul_r(splat(4u32 as u32), add_r(v1158, splat(3u32 as u32))));
																		v1220 = add64(splat64(a1 as u64), cat_w(v1218, R([vdupq_n_u32(0); 1])));
																		v1221 = ld64n((fp as u64).wrapping_add(20736) as u64);
																		{ let i = words1(v1218); stj_u32(v1150, (lo::<1, 2>(shr64(v1221, (32u64 as u32) % 64))), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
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
															v1120 = add64(splat64(a1 as u64), cat_w(v1118, R([vdupq_n_u32(0); 1])));
															v1122 = orr_r(v885, R(core::array::from_fn(|r| vshlq_u32(v714.0[r], vdupq_n_s32((((8u32 as u32) % 32) as i32))))));
															v1124 = orr_r(v1122, R(core::array::from_fn(|r| vshlq_u32(v886.0[r], vdupq_n_s32((((16u32 as u32) % 32) as i32))))));
															v1128 = and_r(v1066, ceq_r(and_r(v1113, v1115), v1115));
															v1129 = bic_r(v889, v1128);
															{ let i = words1(v1118); stj_u32(v889, orr_r(v1124, bsl_r(v1129, splat(0u32 as u32), splat(536870912u32 as u32))), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
															v1135 = add_r(a4, mul_r(splat(4u32 as u32), add_r(v680, splat(7u32 as u32))));
															{ let i = words1(v1135); stj_u32(v889, v1113, |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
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
									v1322 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((fp as u64).wrapping_add(14080)).wrapping_add(0) as *const u32).add(16 * r))));
									{ let i = words1(v210); stj_u32(v1271, v1322, |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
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
								v1354 = add64(splat64(a1 as u64), cat_w(v1352, R([vdupq_n_u32(0); 1])));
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
													v1397 = i0dce41be211c8536(cx, fp.wrapping_add(22528), v1392, splat64(a0 as u64), splat64(a1 as u64), v57, v1378, v1396);
													v1398 = add_r(v423, splat(8u32 as u32));
													v1400 = add_r(v1398, splat(4u32.wrapping_mul(v1378) as u32));
													v1402 = ceq_r(v1397, splat(1u32 as u32));
													v1403 = and_r(v1392, v1402);
													v1404 = bic_r(v1392, v1402);
													v1405 = any(&v1403);
													if v1405 {
														v1408 = ld64n((fp as u64).wrapping_add(15360) as u64);
														v1409 = i063c1a788acef3ac(cx, fp.wrapping_add(22528), v1403, a1, a4, v423, v1408);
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
														{ let i = words1(v1448); stj_u32(v1441, v1426, |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
														v1454 = add_r(a4, mul_r(splat(4u32 as u32), add_r(v1400, splat(1u32 as u32))));
														{ let i = words1(v1454); stj_u32(v1441, v1429, |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
														v1460 = add_r(a4, mul_r(splat(4u32 as u32), add_r(v1400, splat(2u32 as u32))));
														v1462 = add64(splat64(a1 as u64), cat_w(v1460, R([vdupq_n_u32(0); 1])));
														v1463 = ld64n((fp as u64).wrapping_add(15360) as u64);
														{ let i = words1(v1460); stj_u32(v1441, (lo::<1, 2>(v1463)), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
														v1468 = add_r(a4, mul_r(splat(4u32 as u32), add_r(v1400, splat(3u32 as u32))));
														v1470 = add64(splat64(a1 as u64), cat_w(v1468, R([vdupq_n_u32(0); 1])));
														v1471 = ld64n((fp as u64).wrapping_add(15360) as u64);
														{ let i = words1(v1468); stj_u32(v1441, (lo::<1, 2>(shr64(v1471, (32u64 as u32) % 64))), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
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
										v1489 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((fp as u64).wrapping_add(14080)).wrapping_add(0) as *const u32).add(16 * r))));
										{ let i = words1(v210); stj_u32(v1387, v1489, |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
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

/// `k0_pass_clear_items_n`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i2fc654c3059c3f23(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: u64, a2: u64, a4: u64, a5: u64) -> u32 {
	let a3: u64 = (*cx.argv.add(3) as u64);
	let mut v11: R<1>;
	let mut v25: u64;
	let mut v26: u32;
	let mut v32: u32;
	let mut v33: u64;
	let mut v35: u32;
	let mut v36: u32;
	let mut v38: u32;
	let mut v40: u32;
	let mut v43: u32;
	let mut v48: u32;
	let mut v49: u32;
	let mut v55: u32;
	let mut v56: u64;
	let mut v58: u32;
	let mut v59: u32;
	let mut v61: u32;
	let mut v63: u32;
	let mut v66: u32;
	let mut v71: u32;
	let mut v72: u32;
	let mut v78: u32;
	let mut v79: u64;
	let mut v81: u32;
	let mut v82: u32;
	let mut v84: u32;
	let mut v86: u32;
	let mut v89: u32;
	let mut v94: u32;
	let mut v95: u32;
	let mut v101: u32;
	let mut v102: u64;
	let mut v104: u32;
	let mut v105: u32;
	let mut v107: u32;
	let mut v109: u32;
	let mut v112: u32;
	let mut v117: u32;
	let mut v118: u32;
	let mut v124: u32;
	let mut v125: u64;
	let mut v127: u32;
	let mut v128: u32;
	let mut v130: u32;
	let mut v132: u32;
	let mut v135: u32;
	let mut v140: u32;
	let mut v141: u32;
	let mut v147: u32;
	let mut v148: u64;
	let mut v150: u32;
	let mut v151: u32;
	let mut v153: u32;
	let mut v155: u32;
	let mut v158: u32;
	let mut v163: u32;
	let mut v164: u32;
	let mut v170: u32;
	let mut v171: u64;
	let mut v173: u32;
	let mut v174: u32;
	let mut v176: u32;
	let mut v178: u32;
	let mut v181: u32;
	let mut v186: u32;
	let mut v187: u32;
	let mut v193: u32;
	let mut v194: u64;
	let mut v196: u32;
	let mut v197: u32;
	let mut v199: u32;
	let mut v201: u32;
	let mut v204: u32;
	let mut v209: u32;
	let mut v210: u32;
	let mut v216: u32;
	let mut v217: u64;
	let mut v219: u32;
	let mut v220: u32;
	let mut v222: u32;
	let mut v224: u32;
	let mut v227: u32;
	let mut v232: u32;
	'b3: {
		v11 = k;
		v25 = a2.wrapping_add(20u64);
		v26 = (((v25 as u64)) as *const u32).read_unaligned();
		if ((((v26.wrapping_shr(0u32 as u32) & 1u32)) != 0u32)) {
			v32 = (((a1.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
			v33 = icf4e1a1928d3c175(cx, fp.wrapping_add(10752), v11, a0, v32);
			v35 = (((v33.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
			v36 = 320u32.wrapping_add(v35);
			v38 = (((v33.wrapping_add(616u64) as u64)) as *const u32).read_unaligned();
			v40 = v36.wrapping_sub(v38).checked_div(4u32).unwrap_or(0);
			v43 = v40;
			break 'b3;
		} else {
			v43 = 0u32;
			break 'b3;
		}
	}
	'b6: {
		if ((v43 > 0u32)) {
			v48 = v43;
			break 'b6;
		} else {
			v48 = 0u32;
			break 'b6;
		}
	}
	'b9: {
		v49 = (((v25 as u64)) as *const u32).read_unaligned();
		if ((((v49.wrapping_shr(1u32 as u32) & 1u32)) != 0u32)) {
			v55 = (((a1.wrapping_add(20u64) as u64)) as *const u32).read_unaligned();
			v56 = icf4e1a1928d3c175(cx, fp.wrapping_add(10752), v11, a0, v55);
			v58 = (((v56.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
			v59 = 320u32.wrapping_add(v58);
			v61 = (((v56.wrapping_add(616u64) as u64)) as *const u32).read_unaligned();
			v63 = v59.wrapping_sub(v61).checked_div(4u32).unwrap_or(0);
			v66 = v63;
			break 'b9;
		} else {
			v66 = 0u32;
			break 'b9;
		}
	}
	'b12: {
		if ((v66 > v48)) {
			v71 = v66;
			break 'b12;
		} else {
			v71 = v48;
			break 'b12;
		}
	}
	'b15: {
		v72 = (((v25 as u64)) as *const u32).read_unaligned();
		if ((((v72.wrapping_shr(2u32 as u32) & 1u32)) != 0u32)) {
			v78 = (((a1.wrapping_add(24u64) as u64)) as *const u32).read_unaligned();
			v79 = icf4e1a1928d3c175(cx, fp.wrapping_add(10752), v11, a0, v78);
			v81 = (((v79.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
			v82 = 320u32.wrapping_add(v81);
			v84 = (((v79.wrapping_add(616u64) as u64)) as *const u32).read_unaligned();
			v86 = v82.wrapping_sub(v84).checked_div(4u32).unwrap_or(0);
			v89 = v86;
			break 'b15;
		} else {
			v89 = 0u32;
			break 'b15;
		}
	}
	'b18: {
		if ((v89 > v71)) {
			v94 = v89;
			break 'b18;
		} else {
			v94 = v71;
			break 'b18;
		}
	}
	'b21: {
		v95 = (((v25 as u64)) as *const u32).read_unaligned();
		if ((((v95.wrapping_shr(3u32 as u32) & 1u32)) != 0u32)) {
			v101 = (((a1.wrapping_add(28u64) as u64)) as *const u32).read_unaligned();
			v102 = icf4e1a1928d3c175(cx, fp.wrapping_add(10752), v11, a0, v101);
			v104 = (((v102.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
			v105 = 320u32.wrapping_add(v104);
			v107 = (((v102.wrapping_add(616u64) as u64)) as *const u32).read_unaligned();
			v109 = v105.wrapping_sub(v107).checked_div(4u32).unwrap_or(0);
			v112 = v109;
			break 'b21;
		} else {
			v112 = 0u32;
			break 'b21;
		}
	}
	'b24: {
		if ((v112 > v94)) {
			v117 = v112;
			break 'b24;
		} else {
			v117 = v94;
			break 'b24;
		}
	}
	'b27: {
		v118 = (((v25 as u64)) as *const u32).read_unaligned();
		if ((((v118.wrapping_shr(4u32 as u32) & 1u32)) != 0u32)) {
			v124 = (((a1.wrapping_add(32u64) as u64)) as *const u32).read_unaligned();
			v125 = icf4e1a1928d3c175(cx, fp.wrapping_add(10752), v11, a0, v124);
			v127 = (((v125.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
			v128 = 320u32.wrapping_add(v127);
			v130 = (((v125.wrapping_add(616u64) as u64)) as *const u32).read_unaligned();
			v132 = v128.wrapping_sub(v130).checked_div(4u32).unwrap_or(0);
			v135 = v132;
			break 'b27;
		} else {
			v135 = 0u32;
			break 'b27;
		}
	}
	'b30: {
		if ((v135 > v117)) {
			v140 = v135;
			break 'b30;
		} else {
			v140 = v117;
			break 'b30;
		}
	}
	'b33: {
		v141 = (((v25 as u64)) as *const u32).read_unaligned();
		if ((((v141.wrapping_shr(5u32 as u32) & 1u32)) != 0u32)) {
			v147 = (((a1.wrapping_add(36u64) as u64)) as *const u32).read_unaligned();
			v148 = icf4e1a1928d3c175(cx, fp.wrapping_add(10752), v11, a0, v147);
			v150 = (((v148.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
			v151 = 320u32.wrapping_add(v150);
			v153 = (((v148.wrapping_add(616u64) as u64)) as *const u32).read_unaligned();
			v155 = v151.wrapping_sub(v153).checked_div(4u32).unwrap_or(0);
			v158 = v155;
			break 'b33;
		} else {
			v158 = 0u32;
			break 'b33;
		}
	}
	'b36: {
		if ((v158 > v140)) {
			v163 = v158;
			break 'b36;
		} else {
			v163 = v140;
			break 'b36;
		}
	}
	'b39: {
		v164 = (((v25 as u64)) as *const u32).read_unaligned();
		if ((((v164.wrapping_shr(6u32 as u32) & 1u32)) != 0u32)) {
			v170 = (((a1.wrapping_add(40u64) as u64)) as *const u32).read_unaligned();
			v171 = icf4e1a1928d3c175(cx, fp.wrapping_add(10752), v11, a0, v170);
			v173 = (((v171.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
			v174 = 320u32.wrapping_add(v173);
			v176 = (((v171.wrapping_add(616u64) as u64)) as *const u32).read_unaligned();
			v178 = v174.wrapping_sub(v176).checked_div(4u32).unwrap_or(0);
			v181 = v178;
			break 'b39;
		} else {
			v181 = 0u32;
			break 'b39;
		}
	}
	'b42: {
		if ((v181 > v163)) {
			v186 = v181;
			break 'b42;
		} else {
			v186 = v163;
			break 'b42;
		}
	}
	'b45: {
		v187 = (((v25 as u64)) as *const u32).read_unaligned();
		if ((((v187.wrapping_shr(7u32 as u32) & 1u32)) != 0u32)) {
			v193 = (((a1.wrapping_add(44u64) as u64)) as *const u32).read_unaligned();
			v194 = icf4e1a1928d3c175(cx, fp.wrapping_add(10752), v11, a0, v193);
			v196 = (((v194.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
			v197 = 320u32.wrapping_add(v196);
			v199 = (((v194.wrapping_add(616u64) as u64)) as *const u32).read_unaligned();
			v201 = v197.wrapping_sub(v199).checked_div(4u32).unwrap_or(0);
			v204 = v201;
			break 'b45;
		} else {
			v204 = 0u32;
			break 'b45;
		}
	}
	'b48: {
		if ((v204 > v186)) {
			v209 = v204;
			break 'b48;
		} else {
			v209 = v186;
			break 'b48;
		}
	}
	'b51: {
		v210 = (((v25 as u64)) as *const u32).read_unaligned();
		if ((((v210.wrapping_shr(8u32 as u32) & 1u32)) != 0u32)) {
			v216 = (((a1.wrapping_add(48u64) as u64)) as *const u32).read_unaligned();
			v217 = icf4e1a1928d3c175(cx, fp.wrapping_add(10752), v11, a0, v216);
			v219 = (((v217.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
			v220 = 320u32.wrapping_add(v219);
			v222 = (((v217.wrapping_add(616u64) as u64)) as *const u32).read_unaligned();
			v224 = v220.wrapping_sub(v222).checked_div(4u32).unwrap_or(0);
			v227 = v224;
			break 'b51;
		} else {
			v227 = 0u32;
			break 'b51;
		}
	}
	'b54: {
		if ((v227 > v209)) {
			v232 = v227;
			break 'b54;
		} else {
			v232 = v209;
			break 'b54;
		}
	}
	return v232;
}

/// `replace_rows_replace`'s chunk of every lane.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i3001173ed1c0a47d(cx: Cx) {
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
	let mut v34: u64;
	let mut v35: u64;
	let mut v38: u32;
	let mut v42: u32;
	let mut v47: u32;
	let mut v52: u32;
	let mut v66: u32;
	let mut v67: R<1>;
	let mut v68: u32;
	let mut v56: u32;
	let mut v61: u32;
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
		v34 = (cx.tg as u64).wrapping_add(0);
		v35 = (cx.tg as u64).wrapping_add(272);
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
	i76cda31b98ffdf2d(cx, fp.wrapping_add(8192), v1, v34, v35, v66, v67, v68);
	return;
}

/// `phase_ixoffs`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i300c6e934f64b055(cx: &Cx, fp: *mut u8, k: R<1>, a0: R<2>, a1: R<2>, a2: R<2>, a3: R<1>, a4: R<1>) {
	let mut v2: R<1>;
	let mut v17: R<2>;
	let mut v18: R<1>;
	let mut v19: R<1>;
	let mut v20: R<1>;
	let mut v21: R<1>;
	let mut v22: R<1>;
	let mut v23: R<1>;
	let mut v24: R<1>;
	let mut v25: R<1>;
	let mut v29: R<1>;
	let mut v31: R<1>;
	let mut v32: R<1>;
	let mut v33: R<1>;
	let mut v34: bool;
	let mut v36: R<2>;
	let mut v37: R<1>;
	let mut v40: R<1>;
	let mut v41: R<1>;
	let mut v42: R<1>;
	let mut v43: bool;
	let mut v63: R<1>;
	let mut v64: R<1>;
	let mut v65: bool;
	let mut v69: R<1>;
	let mut v70: R<2>;
	let mut v71: R<1>;
	let mut v78: R<1>;
	let mut v79: R<2>;
	let mut v81: R<1>;
	let mut v86: R<2>;
	let mut v87: R<1>;
	let mut v88: R<1>;
	let mut v92: R<1>;
	let mut v93: R<1>;
	let mut v94: R<1>;
	let mut v96: R<1>;
	let mut v97: R<1>;
	let mut v98: R<1>;
	let mut v45: R<1>;
	let mut v48: R<2>;
	let mut v51: R<1>;
	let mut v55: R<1>;
	v2 = k;
	v17 = add64(a2, splat64(228u64 as u64));
	v18 = lda_u32(v17, v2);
	v19 = add_r(v18, splat(1u32 as u32));
	v20 = bsl_r(v2, { let w0 = words1(a4); let w1 = words1(v19); regs1(core::array::from_fn(|j| ((((w0[j] as u32)).checked_div(((w1[j] as u32))).unwrap_or(0)) as u32))) }, R([vdupq_n_u32(0); 1]));
	v21 = lda_u32(v17, v2);
	v22 = add_r(v21, splat(1u32 as u32));
	v23 = bsl_r(v2, { let w0 = words1(a4); let w1 = words1(v22); regs1(core::array::from_fn(|j| ((((w0[j] as u32)).checked_rem(((w1[j] as u32))).unwrap_or(0)) as u32))) }, R([vdupq_n_u32(0); 1]));
	v24 = i0d4daac7b98816d6(cx, fp.wrapping_add(22016), v2, a0, a2, v20);
	v25 = i0d4daac7b98816d6(cx, fp.wrapping_add(38400), v2, a0, a2, v20);
	v29 = lda_u32_o(add64(a0, cat_w(add_r(v25, splat(4u32 as u32)), R([vdupq_n_u32(0); 1]))), v2);
	v31 = cne_r(v29, splat(0u32 as u32));
	v32 = and_r(v2, v31);
	v33 = bic_r(v2, v32);
	v34 = any(&v33);
	if v34 {
		v36 = add64(a2, splat64(220u64 as u64));
		v37 = lda_u32(v36, v33);
		(v40, v41, v42) = (v33, splat(0u32 as u32), v37);
		'l3: loop {
			'b8: {
				v43 = any(&v40);
				if v43 {
					v63 = clt_r(v41, v42);
					v64 = and_r(v40, v63);
					v65 = any(&v64);
					if v65 {
						v69 = R(core::array::from_fn(|r| vshlq_u32(add_r(v41, v42).0[r], vdupq_n_s32(-1))));
						v70 = lda_u64(a1, v64);
						v71 = lda_u32(v36, v64);
						v78 = lda_u32(add64(v70, cat_w(add_r(a3, mul_r(splat(4u32 as u32), add_r(mul_r(v20, v71), v69))), R([vdupq_n_u32(0); 1]))), v64);
						v79 = lda_u64(a1, v64);
						v81 = lda_u32(add64(a1, splat64(20u64 as u64)), v64);
						v86 = lda_u64(add64(v79, cat_w(add_r(v81, mul_r(splat(8u32 as u32), v78)), R([vdupq_n_u32(0); 1]))), v64);
						v87 = lo::<1, 2>(v86);
						v88 = lda_u32(v17, v64);
						v92 = clt_r(and_r(v87, sub_r(v88, splat(1u32 as u32))), v23);
						v93 = and_r(v64, v92);
						v94 = bic_r(v64, v92);
						v96 = bsl_r(v93, add_r(v69, splat(1u32 as u32)), v41);
						v97 = bsl_r(v94, v69, v42);
						v98 = bic_r(v64, v32);
						(v40, v41, v42) = (v98, v96, v97);
						continue 'l3;
					} else {
						break 'b8;
					}
				} else {
					break 'b8;
				}
			}
			v45 = add_r(v24, splat(32u32 as u32));
			v48 = cat_w(and_r(v45, splat(((!3u32)) as u32)), R([vdupq_n_u32(0); 1]));
			v51 = lda_u32_o(add64(a0, cat_w(v45, R([vdupq_n_u32(0); 1]))), v33);
			v55 = lo::<1, 2>(add64(v48, mul64(sx64(v51), splat64((4i64 as i64) as u64))));
			sta_u32_o(add64(a0, cat_w(add_r(v55, mul_r(splat(4u32 as u32), v23)), R([vdupq_n_u32(0); 1]))), v33, v41);
			return ;
		}
	} else {
		return ;
	}
}

/// `clif_rows_get`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i3053954c32bd7923(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: u32, a2: R<1>, a3: u32) -> R<2> {
	let mut v1: R<1>;
	let mut v9: u64;
	let mut v13: u32;
	let mut v14: u32;
	let mut v17: u32;
	let mut v19: u32;
	let mut v21: u32;
	let mut v23: u32;
	let mut v25: u32;
	let mut v27: R<1>;
	let mut v28: R<1>;
	let mut v29: R<2>;
	let mut v30: bool;
	let mut v32: R<1>;
	let mut v33: u32;
	let mut v35: R<1>;
	let mut v36: R<1>;
	let mut v37: u32;
	let mut v38: u64;
	let mut v39: R<2>;
	let mut v40: R<1>;
	v1 = k;
	v9 = 0u64;
	v13 = (((a0.wrapping_add(((a1.wrapping_add(8u32) as u64))) as u64)) as *const u32).read_unaligned();
	v14 = a1.wrapping_add(24u32);
	v17 = (((a0.wrapping_add(((v14 as u64))) as u64)) as *const u32).read_unaligned();
	v19 = (((v17 as i32)) as u32);
	v21 = (v14 & ((18446744073709551608u64 as u32)));
	v23 = v21.wrapping_add(v19.wrapping_mul(8u32));
	v25 = v23.wrapping_add(a3.wrapping_mul(776u32));
	(v27, v28, v29) = (v1, v1, splat64(v9 as u64));
	'l1: loop {
		v30 = any(&v27);
		if v30 {
			v32 = iota(cx.lid0 % 32);
			v33 = (words1(v32)[first(&v27) & 15] as u32);
			v35 = ceq_r(v32, splat(v33 as u32));
			v36 = and_r(v27, v35);
			v37 = (words1(a2)[first(&v36) & 15] as u32);
			v38 = i0e10faa50cfc05b2(cx, fp.wrapping_add(3072), v36, a0, v25, v13, v37);
			v39 = bsl_w(v36, splat64(v38 as u64), v29);
			v40 = bic_r(v27, v36);
			(v27, v28, v29) = (v40, v36, v39);
			continue 'l1;
		} else {
			return v29;
		}
	}
}

/// `change_rows_change_items_inner`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i305b993d6d1656a1(cx: &Cx, fp: *mut u8, k: R<1>, a27: R<1>) {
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

/// `src_cmp`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i30941169270932e7(cx: &Cx, fp: *mut u8, k: R<1>, a0: R<2>, a1: R<1>, a2: R<1>) -> R<1> {
	let mut v1: R<1>;
	let mut v6: R<1>;
	let mut v10: i32;
	let mut v14: R<2>;
	let mut v15: R<2>;
	let mut v17: R<1>;
	let mut v19: R<1>;
	let mut v20: u32;
	let mut v21: R<1>;
	let mut v22: R<1>;
	let mut v23: bool;
	let mut v31: R<1>;
	let mut v32: R<1>;
	let mut v33: bool;
	let mut v25: R<1>;
	let mut v26: R<1>;
	let mut v36: R<2>;
	let mut v40: R<1>;
	let mut v41: R<1>;
	let mut v42: R<2>;
	let mut v43: R<2>;
	let mut v45: R<1>;
	let mut v46: R<1>;
	let mut v48: R<1>;
	let mut v49: R<1>;
	let mut v51: R<1>;
	let mut v52: R<1>;
	let mut v53: R<1>;
	let mut v54: bool;
	let mut v27: R<1>;
	let mut v57: u32;
	v1 = k;
	v6 = R([vdupq_n_u32(0); 1]);
	v10 = 0i32;
	v14 = add64(a0, splat64(184u64 as u64));
	v15 = lda_u64(v14, v1);
	v17 = lda_u32_o(add64(v15, splat64(0u64 as u64)), v1);
	(v19, v20, v21, v22) = (v1, 0u32, splat(v10 as u32), v6);
	'l1: loop {
		'b6: {
			v23 = any(&v19);
			if v23 {
				v31 = clt_r(splat(v20 as u32), v17);
				v32 = and_r(v19, v31);
				v33 = any(&v32);
				if v33 {
					v36 = lda_u64(v14, v32);
					v40 = lda_u8(add64(v36, splat64(((48u32.wrapping_add(v20) as u64)) as u64)), v32);
					v41 = v40;
					v42 = i242ed5b1632b4d14(cx, fp.wrapping_add(9216), v32, a0, a1, v41);
					v43 = i242ed5b1632b4d14(cx, fp.wrapping_add(9216), v32, a0, a2, v41);
					v45 = ne64(v42, v43);
					v46 = and_r(v32, v45);
					v48 = lt64s(v42, v43);
					v49 = bic_r(v46, v48);
					v51 = bsl_r(v46, bsl_r(v49, splat((1i64 as i32) as u32), splat((-1i64 as i32) as u32)), v21);
					v52 = orr_r(v22, v46);
					v53 = bic_r(v32, v52);
					v54 = any(&v53);
					if v54 {
						v57 = v20.wrapping_add(1u32);
						(v19, v20, v21, v22) = (v53, v57, v51, v52);
						continue 'l1;
					} else {
						(v25, v26) = (v52, v51);
						break 'b6;
					}
				} else {
					(v25, v26) = (v22, v21);
					break 'b6;
				}
			} else {
				(v25, v26) = (v22, v21);
				break 'b6;
			}
		}
		v27 = bic_r(v1, v25);
		return bsl_r(v27, splat((0i64 as i32) as u32), v26);
	}
}

