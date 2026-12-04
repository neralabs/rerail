//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use rerail_ukl_lanes::x86::avx512::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::x86::avx512_w16::*;
use super::shared::*;

/// `ch_lower`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn idb03d8d368f625cf(cx: Cx, k: R<1>, a0: R<2>, a1: R<2>, a2: R<1>, a3: R<1>, a4: R<1>, a5: R<2>, a6: R<1>, a7: bool) -> R<1> {
	let mut v24: R<1>;
	let mut v35: u32;
	let mut v41: i64;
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
	let mut v71: R<1>;
	let mut v73: R<1>;
	let mut v74: R<1>;
	let mut v75: R<1>;
	let mut v76: bool;
	let mut v78: R<1>;
	let mut v80: R<1>;
	let mut v82: R<2>;
	let mut v83: R<1>;
	let mut v84: R<2>;
	let mut v85: R<1>;
	let mut v86: R<2>;
	let mut v87: R<1>;
	let mut v88: R<2>;
	let mut v89: R<1>;
	let mut v91: R<1>;
	let mut v92: R<2>;
	let mut v94: R<1>;
	let mut v95: R<2>;
	let mut v96: R<1>;
	let mut v99: R<1>;
	let mut v100: R<1>;
	let mut v101: R<2>;
	let mut v102: R<2>;
	let mut v103: R<1>;
	let mut v104: R<1>;
	let mut v105: R<1>;
	let mut v106: R<1>;
	let mut v107: R<1>;
	let mut v108: bool;
	let mut v185: R<1>;
	let mut v186: R<1>;
	let mut v187: bool;
	let mut v110: R<1>;
	let mut v111: R<1>;
	let mut v112: R<1>;
	let mut v113: R<1>;
	let mut v190: R<2>;
	let mut v191: R<1>;
	let mut v192: R<2>;
	let mut v193: R<2>;
	let mut v194: R<1>;
	let mut v195: R<2>;
	let mut v196: R<2>;
	let mut v197: R<1>;
	let mut v198: R<1>;
	let mut v199: R<2>;
	let mut v201: R<1>;
	let mut v202: R<1>;
	let mut v204: R<1>;
	let mut v205: R<1>;
	let mut v208: R<1>;
	let mut v209: R<1>;
	let mut v210: R<1>;
	let mut v211: R<1>;
	let mut v213: R<1>;
	let mut v214: R<1>;
	let mut v215: bool;
	let mut v114: R<1>;
	let mut v117: R<1>;
	let mut v118: i64;
	let mut v119: R<1>;
	let mut v122: R<2>;
	let mut v127: R<2>;
	let mut v132: R<2>;
	let mut v133: R<1>;
	let mut v137: R<2>;
	let mut v138: R<1>;
	let mut v146: R<2>;
	let mut v147: R<1>;
	let mut v148: R<1>;
	let mut v149: R<1>;
	let mut v150: R<1>;
	let mut v156: R<2>;
	let mut v157: R<1>;
	let mut v163: R<2>;
	let mut v181: R<1>;
	let mut v182: bool;
	let mut v218: R<1>;
	let mut v219: R<1>;
	let mut v260: R<1>;
	let mut v261: R<1>;
	let mut v262: R<1>;
	let mut v263: R<1>;
	let mut v264: R<1>;
	let mut v252: R<1>;
	let mut v253: R<1>;
	let mut v254: R<1>;
	let mut v255: R<1>;
	let mut v256: R<1>;
	let mut v265: bool;
	let mut v257: R<1>;
	let mut v258: bool;
	let mut v274: R<1>;
	let mut v275: R<1>;
	let mut v276: bool;
	let mut v267: R<1>;
	let mut v268: R<1>;
	let mut v269: R<1>;
	let mut v403: R<1>;
	let mut v404: R<1>;
	let mut v405: R<2>;
	let mut v406: R<1>;
	let mut v407: R<1>;
	let mut v408: R<1>;
	let mut v409: R<1>;
	let mut v410: R<1>;
	let mut v411: R<1>;
	let mut v412: R<1>;
	let mut v279: R<1>;
	let mut v281: R<1>;
	let mut v282: R<1>;
	let mut v283: R<1>;
	let mut v284: R<1>;
	let mut v285: R<1>;
	let mut v286: bool;
	let mut v270: R<1>;
	let mut v271: bool;
	let mut v413: bool;
	let mut v289: R<2>;
	let mut v290: R<2>;
	let mut v291: R<1>;
	let mut v293: R<1>;
	let mut v297: R<2>;
	let mut v300: R<1>;
	let mut v301: R<1>;
	let mut v302: R<1>;
	let mut v303: bool;
	let mut v306: R<1>;
	let mut v307: R<1>;
	let mut v308: R<1>;
	let mut v396: R<1>;
	let mut v397: R<1>;
	let mut v398: R<1>;
	let mut v423: R<1>;
	let mut v424: R<1>;
	let mut v425: bool;
	let mut v415: R<1>;
	let mut v416: R<1>;
	let mut v417: R<1>;
	let mut v418: R<1>;
	let mut v312: R<2>;
	let mut v313: R<1>;
	let mut v315: R<1>;
	let mut v316: R<1>;
	let mut v317: R<1>;
	let mut v318: R<1>;
	let mut v324: R<1>;
	let mut v325: R<1>;
	let mut v326: bool;
	let mut v329: R<1>;
	let mut v330: R<1>;
	let mut v309: R<1>;
	let mut v310: bool;
	let mut v428: R<1>;
	let mut v429: R<1>;
	let mut v430: R<1>;
	let mut v431: R<1>;
	let mut v432: R<1>;
	let mut v433: R<1>;
	let mut v434: R<1>;
	let mut v435: bool;
	let mut v419: R<1>;
	let mut v420: bool;
	let mut v347: R<1>;
	let mut v332: R<1>;
	let mut v333: R<1>;
	let mut v334: R<1>;
	let mut v335: R<1>;
	let mut v336: R<1>;
	let mut v338: R<1>;
	let mut v339: R<1>;
	let mut v340: R<1>;
	let mut v341: R<1>;
	let mut v342: R<1>;
	let mut v343: bool;
	let mut v386: R<1>;
	let mut v440: R<1>;
	let mut v475: R<1>;
	let mut v476: R<1>;
	let mut v477: R<1>;
	let mut v443: R<1>;
	let mut v1190: R<1>;
	let mut v1191: bool;
	let mut v350: R<1>;
	let mut v353: R<1>;
	let mut v354: R<1>;
	let mut v357: R<1>;
	let mut v369: R<2>;
	let mut v370: R<2>;
	let mut v377: R<2>;
	let mut v378: R<2>;
	let mut v478: bool;
	let mut v447: R<2>;
	let mut v448: R<1>;
	let mut v449: R<2>;
	let mut v450: R<2>;
	let mut v451: R<1>;
	let mut v452: R<2>;
	let mut v454: R<1>;
	let mut v455: R<2>;
	let mut v456: R<1>;
	let mut v457: R<2>;
	let mut v458: R<1>;
	let mut v459: R<2>;
	let mut v460: R<2>;
	let mut v461: R<1>;
	let mut v462: R<1>;
	let mut v463: R<1>;
	let mut v465: R<1>;
	let mut v466: R<1>;
	let mut v467: R<1>;
	let mut v469: R<1>;
	let mut v470: R<1>;
	let mut v473: R<1>;
	let mut v621: R<1>;
	let mut v622: R<1>;
	let mut v623: R<1>;
	let mut v624: R<1>;
	let mut v625: R<1>;
	let mut v626: R<1>;
	let mut v627: R<1>;
	let mut v1242: R<1>;
	let mut v1243: R<1>;
	let mut v1246: R<1>;
	let mut v1247: R<1>;
	let mut v484: R<1>;
	let mut v488: R<1>;
	let mut v489: R<1>;
	let mut v490: bool;
	let mut v480: R<1>;
	let mut v628: bool;
	let mut v1248: R<1>;
	let mut v1249: bool;
	let mut v496: R<1>;
	let mut v497: R<1>;
	let mut v498: R<1>;
	let mut v499: bool;
	let mut v481: R<1>;
	let mut v482: R<1>;
	let mut v518: R<1>;
	let mut v519: R<1>;
	let mut v520: R<1>;
	let mut v639: R<1>;
	let mut v640: R<1>;
	let mut v641: bool;
	let mut v630: R<1>;
	let mut v631: R<1>;
	let mut v632: R<1>;
	let mut v633: R<1>;
	let mut v634: R<1>;
	let mut v1294: R<1>;
	let mut v1295: R<1>;
	let mut v1296: R<1>;
	let mut v1297: R<1>;
	let mut v1298: R<1>;
	let mut v502: R<1>;
	let mut v503: R<1>;
	let mut v504: R<1>;
	let mut v507: R<1>;
	let mut v521: bool;
	let mut v644: R<2>;
	let mut v645: R<1>;
	let mut v647: R<1>;
	let mut v648: R<1>;
	let mut v649: R<1>;
	let mut v650: R<1>;
	let mut v651: R<1>;
	let mut v652: bool;
	let mut v635: R<1>;
	let mut v636: bool;
	let mut v1299: bool;
	let mut v508: R<1>;
	let mut v509: R<1>;
	let mut v510: R<1>;
	let mut v511: R<1>;
	let mut v512: bool;
	let mut v532: R<1>;
	let mut v535: R<1>;
	let mut v536: R<1>;
	let mut v537: bool;
	let mut v523: R<1>;
	let mut v655: R<2>;
	let mut v656: R<2>;
	let mut v657: R<1>;
	let mut v659: R<1>;
	let mut v660: R<1>;
	let mut v661: R<1>;
	let mut v662: R<1>;
	let mut v663: R<1>;
	let mut v664: bool;
	let mut v667: R<1>;
	let mut v668: R<1>;
	let mut v669: R<1>;
	let mut v670: R<1>;
	let mut v699: R<1>;
	let mut v700: R<1>;
	let mut v701: bool;
	let mut v704: R<1>;
	let mut v705: R<1>;
	let mut v706: R<1>;
	let mut v707: R<1>;
	let mut v708: R<1>;
	let mut v709: R<1>;
	let mut v710: R<1>;
	let mut v1308: R<1>;
	let mut v1309: R<1>;
	let mut v1310: bool;
	let mut v1301: R<1>;
	let mut v1302: R<1>;
	let mut v1303: R<1>;
	let mut v515: R<1>;
	let mut v544: R<1>;
	let mut v545: R<1>;
	let mut v546: R<1>;
	let mut v547: R<1>;
	let mut v548: bool;
	let mut v525: R<1>;
	let mut v528: R<1>;
	let mut v529: R<1>;
	let mut v530: bool;
	let mut v674: R<1>;
	let mut v675: R<1>;
	let mut v676: R<1>;
	let mut v677: bool;
	let mut v671: R<1>;
	let mut v672: bool;
	let mut v714: R<1>;
	let mut v715: R<1>;
	let mut v718: R<1>;
	let mut v711: R<1>;
	let mut v712: bool;
	let mut v1313: R<1>;
	let mut v1315: R<1>;
	let mut v1316: R<1>;
	let mut v1317: R<1>;
	let mut v1318: R<1>;
	let mut v1319: R<1>;
	let mut v1320: bool;
	let mut v1304: R<1>;
	let mut v1305: bool;
	let mut v552: R<1>;
	let mut v555: R<2>;
	let mut v556: R<1>;
	let mut v557: R<1>;
	let mut v558: R<2>;
	let mut v559: R<1>;
	let mut v562: R<1>;
	let mut v563: R<1>;
	let mut v564: bool;
	let mut v680: R<2>;
	let mut v681: R<1>;
	let mut v683: R<1>;
	let mut v686: R<1>;
	let mut v696: R<1>;
	let mut v719: R<1>;
	let mut v720: bool;
	let mut v1187: R<1>;
	let mut v1323: R<2>;
	let mut v1324: R<2>;
	let mut v1325: R<1>;
	let mut v1326: R<1>;
	let mut v1328: R<1>;
	let mut v1330: R<1>;
	let mut v1331: R<1>;
	let mut v1332: R<1>;
	let mut v1333: bool;
	let mut v1336: R<1>;
	let mut v1337: R<1>;
	let mut v1338: R<1>;
	let mut v1423: R<1>;
	let mut v567: R<1>;
	let mut v570: R<1>;
	let mut v571: R<1>;
	let mut v572: R<1>;
	let mut v687: R<1>;
	let mut v688: R<1>;
	let mut v689: R<1>;
	let mut v691: R<1>;
	let mut v692: R<1>;
	let mut v693: R<1>;
	let mut v729: R<1>;
	let mut v730: R<1>;
	let mut v731: R<1>;
	let mut v724: R<1>;
	let mut v725: R<1>;
	let mut v726: R<1>;
	let mut v727: R<1>;
	let mut v1342: R<2>;
	let mut v1343: R<1>;
	let mut v1345: R<1>;
	let mut v1346: R<1>;
	let mut v1347: R<1>;
	let mut v1348: R<1>;
	let mut v1349: R<1>;
	let mut v1350: R<1>;
	let mut v1356: R<1>;
	let mut v1357: R<1>;
	let mut v1360: R<1>;
	let mut v1361: R<1>;
	let mut v1362: R<1>;
	let mut v1363: R<1>;
	let mut v1339: R<1>;
	let mut v1340: bool;
	let mut v573: bool;
	let mut v732: bool;
	let mut v1365: R<1>;
	let mut v1366: R<1>;
	let mut v1367: R<1>;
	let mut v1368: R<1>;
	let mut v1369: R<1>;
	let mut v1371: R<1>;
	let mut v1372: R<1>;
	let mut v1373: R<1>;
	let mut v1374: R<1>;
	let mut v1375: R<1>;
	let mut v1376: bool;
	let mut v1413: R<1>;
	let mut v575: R<1>;
	let mut v578: R<1>;
	let mut v579: R<1>;
	let mut v580: bool;
	let mut v751: R<1>;
	let mut v754: R<1>;
	let mut v755: R<1>;
	let mut v756: bool;
	let mut v734: R<1>;
	let mut v790: R<1>;
	let mut v791: R<1>;
	let mut v792: R<1>;
	let mut v795: R<1>;
	let mut v796: R<1>;
	let mut v797: R<1>;
	let mut v798: R<1>;
	let mut v799: R<1>;
	let mut v800: R<1>;
	let mut v802: R<1>;
	let mut v804: R<1>;
	let mut v805: R<1>;
	let mut v807: R<1>;
	let mut v808: R<1>;
	let mut v809: bool;
	let mut v812: R<1>;
	let mut v813: R<1>;
	let mut v814: R<1>;
	let mut v815: R<1>;
	let mut v816: R<1>;
	let mut v1380: R<1>;
	let mut v1396: R<2>;
	let mut v1397: R<2>;
	let mut v1404: R<2>;
	let mut v1405: R<2>;
	let mut v586: R<1>;
	let mut v587: R<1>;
	let mut v588: R<1>;
	let mut v589: R<1>;
	let mut v590: R<1>;
	let mut v591: R<1>;
	let mut v592: bool;
	let mut v763: R<2>;
	let mut v764: R<1>;
	let mut v766: R<1>;
	let mut v767: R<1>;
	let mut v768: R<1>;
	let mut v769: bool;
	let mut v735: R<1>;
	let mut v737: R<1>;
	let mut v738: R<1>;
	let mut v739: R<1>;
	let mut v740: R<1>;
	let mut v741: R<1>;
	let mut v743: R<1>;
	let mut v744: R<1>;
	let mut v745: R<1>;
	let mut v746: R<1>;
	let mut v747: R<1>;
	let mut v748: R<1>;
	let mut v749: R<1>;
	let mut v820: R<1>;
	let mut v823: R<1>;
	let mut v824: R<1>;
	let mut v825: R<1>;
	let mut v826: bool;
	let mut v817: R<1>;
	let mut v818: bool;
	let mut v595: R<1>;
	let mut v596: R<1>;
	let mut v597: R<2>;
	let mut v600: R<2>;
	let mut v772: R<1>;
	let mut v775: R<1>;
	let mut v778: R<1>;
	let mut v829: R<1>;
	let mut v830: R<1>;
	let mut v831: bool;
	let mut v834: R<1>;
	let mut v864: R<1>;
	let mut v867: R<1>;
	let mut v868: R<1>;
	let mut v869: bool;
	let mut v601: R<2>;
	let mut v606: R<1>;
	let mut v608: R<1>;
	let mut v611: R<1>;
	let mut v612: R<1>;
	let mut v613: R<1>;
	let mut v614: R<1>;
	let mut v615: bool;
	let mut v779: R<1>;
	let mut v780: R<1>;
	let mut v781: R<1>;
	let mut v782: R<1>;
	let mut v783: bool;
	let mut v848: R<1>;
	let mut v849: R<1>;
	let mut v850: R<1>;
	let mut v851: bool;
	let mut v854: R<1>;
	let mut v837: R<1>;
	let mut v838: R<1>;
	let mut v839: R<1>;
	let mut v840: R<1>;
	let mut v843: R<1>;
	let mut v844: R<1>;
	let mut v846: R<1>;
	let mut v873: R<1>;
	let mut v874: R<1>;
	let mut v875: bool;
	let mut v878: R<1>;
	let mut v879: R<1>;
	let mut v880: R<1>;
	let mut v618: R<1>;
	let mut v786: R<1>;
	let mut v857: R<1>;
	let mut v858: R<1>;
	let mut v861: R<1>;
	let mut v855: R<1>;
	let mut v932: R<1>;
	let mut v933: R<1>;
	let mut v935: R<1>;
	let mut v936: R<1>;
	let mut v938: R<1>;
	let mut v939: R<1>;
	let mut v943: R<1>;
	let mut v946: R<1>;
	let mut v890: R<2>;
	let mut v903: R<2>;
	let mut v905: R<1>;
	let mut v913: R<2>;
	let mut v914: R<2>;
	let mut v921: R<2>;
	let mut v1041: R<1>;
	let mut v1042: R<1>;
	let mut v1043: R<1>;
	let mut v862: R<1>;
	let mut v948: R<1>;
	let mut v949: R<1>;
	let mut v950: bool;
	let mut v1044: bool;
	let mut v952: R<2>;
	let mut v953: R<1>;
	let mut v954: R<1>;
	let mut v955: R<1>;
	let mut v956: R<1>;
	let mut v957: bool;
	let mut v960: R<1>;
	let mut v1063: R<1>;
	let mut v1064: R<1>;
	let mut v1065: bool;
	let mut v1046: R<1>;
	let mut v967: R<2>;
	let mut v968: R<2>;
	let mut v969: R<1>;
	let mut v971: R<1>;
	let mut v974: R<1>;
	let mut v962: R<1>;
	let mut v963: R<1>;
	let mut v964: R<1>;
	let mut v965: bool;
	let mut v1068: R<2>;
	let mut v1069: R<1>;
	let mut v1070: R<2>;
	let mut v1071: R<2>;
	let mut v1072: R<1>;
	let mut v1073: R<1>;
	let mut v1075: R<1>;
	let mut v1079: R<2>;
	let mut v1082: R<1>;
	let mut v1083: R<1>;
	let mut v1084: bool;
	let mut v1056: R<1>;
	let mut v1058: R<1>;
	let mut v1059: R<1>;
	let mut v1060: R<1>;
	let mut v975: R<1>;
	let mut v976: R<1>;
	let mut v977: bool;
	let mut v1026: R<1>;
	let mut v1029: R<1>;
	let mut v1087: R<2>;
	let mut v1088: R<1>;
	let mut v1089: R<1>;
	let mut v1092: R<1>;
	let mut v1093: R<1>;
	let mut v1094: R<1>;
	let mut v1095: R<1>;
	let mut v1100: R<2>;
	let mut v1101: R<1>;
	let mut v1102: R<1>;
	let mut v1103: bool;
	let mut v1106: R<1>;
	let mut v1107: R<1>;
	let mut v979: R<2>;
	let mut v980: R<2>;
	let mut v981: R<1>;
	let mut v983: R<1>;
	let mut v984: R<1>;
	let mut v985: bool;
	let mut v1034: R<1>;
	let mut v1035: R<1>;
	let mut v1036: R<1>;
	let mut v1037: R<1>;
	let mut v1039: R<1>;
	let mut v1146: R<1>;
	let mut v1147: R<1>;
	let mut v1148: R<1>;
	let mut v1149: R<1>;
	let mut v1150: R<1>;
	let mut v1151: R<1>;
	let mut v1152: bool;
	let mut v1108: R<1>;
	let mut v1110: R<1>;
	let mut v1113: R<1>;
	let mut v1114: R<1>;
	let mut v1117: R<1>;
	let mut v1129: R<2>;
	let mut v1130: R<2>;
	let mut v1137: R<2>;
	let mut v1138: R<2>;
	let mut v1143: R<1>;
	let mut v1144: bool;
	let mut v993: R<1>;
	let mut v995: R<1>;
	let mut v996: R<1>;
	let mut v997: R<1>;
	let mut v998: R<1>;
	let mut v999: bool;
	let mut v1156: R<1>;
	let mut v1159: R<1>;
	let mut v1160: R<1>;
	let mut v1161: R<1>;
	let mut v1162: bool;
	let mut v1183: R<1>;
	let mut v1003: R<1>;
	let mut v1005: R<1>;
	let mut v1006: R<1>;
	let mut v1008: R<1>;
	let mut v1009: R<1>;
	let mut v1011: R<1>;
	let mut v1012: R<1>;
	let mut v1017: R<1>;
	let mut v1020: R<1>;
	let mut v1165: R<1>;
	let mut v1168: R<1>;
	let mut v1021: R<1>;
	let mut v1022: R<1>;
	let mut v1023: R<1>;
	let mut v1169: bool;
	let mut v1172: R<1>;
	let mut v1173: R<1>;
	let mut v1176: R<1>;
	let mut v1179: R<1>;
	'b5: {
		v24 = k;
		v35 = 0u32;
		v41 = 0i64;
		v55 = (l64(a0)[first(&v24)] as u64);
		v57 = eq64(a0, splat64(v55 as u64));
		v58 = bic_r(v24, v57);
		v59 = (l64(a1)[first(&v24)] as u64);
		v61 = eq64(a1, splat64(v59 as u64));
		v62 = bic_r(v24, v61);
		v63 = orr_r(v58, v62);
		v64 = (l64(a5)[first(&v24)] as u64);
		v66 = eq64(a5, splat64(v64 as u64));
		v67 = bic_r(v24, v66);
		v68 = orr_r(v63, v67);
		v69 = any(&v68);
		if v69 {
			v71 = i7067fa625be6e3c8(Cx { fp: cx.fp.wrapping_add(19968), ..cx }, v24, a0, a2);
			v73 = ceq_r(v71, splat(4294967295u32 as u32));
			v74 = and_r(v24, v73);
			v75 = bic_r(v24, v74);
			v76 = any(&v75);
			if v76 {
				v82 = add64(a0, splat64(176u64 as u64));
				v83 = lda_u32(v82, v75);
				v84 = i6481f0ce2e8791e9(Cx { fp: cx.fp.wrapping_add(19968), ..cx }, v75, a0, v83, a2, splat(0u32 as u32));
				v85 = lda_u32(v82, v75);
				v86 = i6481f0ce2e8791e9(Cx { fp: cx.fp.wrapping_add(19968), ..cx }, v75, a0, v85, a2, splat(1u32 as u32));
				v87 = lda_u32(v82, v75);
				v88 = i6481f0ce2e8791e9(Cx { fp: cx.fp.wrapping_add(19968), ..cx }, v75, a0, v87, a2, splat(2u32 as u32));
				v89 = ic3625f25744d4c69(Cx { fp: cx.fp.wrapping_add(19968), ..cx }, v75, a0, a1, v84, v86);
				v91 = lda_u32(add64(a1, splat64(424u64 as u64)), v75);
				v92 = cat_w(v91, R([vdupq_n_u32(0); 1]));
				v94 = lda_u32(add64(a1, splat64(420u64 as u64)), v75);
				v95 = cat_w(v94, R([vdupq_n_u32(0); 1]));
				v96 = ieb93a7cf9d418c1e(Cx { fp: cx.fp.wrapping_add(19968), ..cx }, v75, a0, v84, v86, splat(if true { u32::MAX } else { 0 }), splat64((0i64 as i64) as u64), splat64((0i64 as i64) as u64));
				(v99, v100, v101, v102, v103, v104, v105, v106, v107) = (v75, v96, splat64((0i64 as i64) as u64), splat64((0i64 as i64) as u64), splat(if true { u32::MAX } else { 0 }), splat(0u32 as u32), splat(4294967295u32 as u32), splat(0u32 as u32), splat(4294967295u32 as u32));
				'l6: loop {
					'b11: {
						v108 = any(&v99);
						if v108 {
							v185 = cne_r(v100, splat(4294967295u32 as u32));
							v186 = and_r(v99, v185);
							v187 = any(&v186);
							if v187 {
								v190 = add64(a0, splat64(180u64 as u64));
								v191 = lda_u32(v190, v186);
								v192 = i6481f0ce2e8791e9(Cx { fp: cx.fp.wrapping_add(27648), ..cx }, v186, a0, v191, v100, splat(2u32 as u32));
								v193 = bsl_w(v186, v192, v101);
								v194 = lda_u32(v190, v186);
								v195 = i6481f0ce2e8791e9(Cx { fp: cx.fp.wrapping_add(27648), ..cx }, v186, a0, v194, v100, splat(3u32 as u32));
								v196 = bsl_w(v186, v195, v102);
								v197 = bsl_r(v186, splat(if false { u32::MAX } else { 0 }), v103);
								v198 = lda_u32(v190, v186);
								v199 = i6481f0ce2e8791e9(Cx { fp: cx.fp.wrapping_add(19968), ..cx }, v186, a0, v198, v100, splat(4u32 as u32));
								v201 = ne64(v199, v92);
								v202 = and_r(v186, v201);
								v204 = bsl_r(v202, add_r(v104, splat(1u32 as u32)), v104);
								v205 = cgt_r(a3, splat(0u32 as u32));
								v208 = and_r(v205, ceq_r(v204, a3));
								v209 = and_r(v202, v208);
								v210 = bsl_r(v209, v100, v105);
								v211 = bsl_r(v209, v106, v107);
								v213 = bsl_r(v186, add_r(v106, splat(1u32 as u32)), v106);
								v214 = bic_r(v186, v74);
								v215 = any(&v214);
								if v215 {
									v218 = ieb93a7cf9d418c1e(Cx { fp: cx.fp.wrapping_add(19968), ..cx }, v214, a0, v84, v86, v197, v193, v196);
									v219 = bsl_r(v214, v218, v100);
									(v99, v100, v101, v102, v103, v104, v105, v106, v107) = (v214, v219, v193, v196, v197, v204, v210, v213, v211);
									continue 'l6;
								} else {
									(v110, v111, v112, v113) = (v204, v211, v213, v210);
									break 'b11;
								}
							} else {
								(v110, v111, v112, v113) = (v104, v107, v106, v105);
								break 'b11;
							}
						} else {
							(v110, v111, v112, v113) = (v104, v107, v106, v105);
							break 'b11;
						}
					}
					'b17: {
						v114 = ceq_r(v89, R([vdupq_n_u32(0); 1]));
						v117 = and_r(v114, ceq_r(a3, add_r(v110, splat(1u32 as u32))));
						v118 = ((-1i64 as i32) as i64);
						v119 = i6ca6a2b2987d38ce(Cx { fp: cx.fp.wrapping_add(19968), ..cx }, v75, a0, v84, v86, splat64(v118 as u64), splat64(v118 as u64));
						v122 = add64(a1, cat_w(add_r(a4, splat(0u32 as u32)), R([vdupq_n_u32(0); 1])));
						sta_u32(v122, v75, (lo::<1, 2>(v84)));
						v127 = add64(a1, cat_w(add_r(a4, splat(4u32 as u32)), R([vdupq_n_u32(0); 1])));
						sta_u32(v127, v75, (lo::<1, 2>(v86)));
						v132 = add64(a1, cat_w(add_r(a4, splat(8u32 as u32)), R([vdupq_n_u32(0); 1])));
						v133 = lo::<1, 2>(v88);
						sta_u32(v132, v75, v133);
						v137 = add64(a1, cat_w(add_r(a4, splat(12u32 as u32)), R([vdupq_n_u32(0); 1])));
						v138 = if008324c0ad4be65(Cx { fp: cx.fp.wrapping_add(19968), ..cx }, v75, a0, v84);
						sta_u32(v137, v75, v138);
						sta_u32(add64(a1, cat_w(add_r(a4, splat(16u32 as u32)), R([vdupq_n_u32(0); 1]))), v75, v111);
						v146 = add64(a1, cat_w(add_r(a4, splat(20u32 as u32)), R([vdupq_n_u32(0); 1])));
						v147 = v89;
						v148 = bic_r(v75, v147);
						v149 = v117;
						v150 = bic_r(v148, v149);
						sta_u32(v146, v75, bsl_r(v148, bsl_r(v150, splat(1u32 as u32), splat(2u32 as u32)), splat(0u32 as u32)));
						v156 = add64(a1, cat_w(add_r(a4, splat(24u32 as u32)), R([vdupq_n_u32(0); 1])));
						v157 = bic_r(v75, v149);
						sta_u32(v156, v75, add_r(v112, bsl_r(v157, splat(0u32 as u32), splat(1u32 as u32))));
						v163 = add64(a1, cat_w(add_r(a4, splat(28u32 as u32)), R([vdupq_n_u32(0); 1])));
						sta_u32(v163, v75, splat(0u32 as u32));
						sta_u32(add64(a1, cat_w(add_r(a4, splat(32u32 as u32)), R([vdupq_n_u32(0); 1]))), v75, v119);
						sta_u32(add64(a1, cat_w(add_r(a4, splat(36u32 as u32)), R([vdupq_n_u32(0); 1]))), v75, a2);
						sta_u32(add64(a1, cat_w(add_r(a4, splat(40u32 as u32)), R([vdupq_n_u32(0); 1]))), v75, a3);
						sta_u32(add64(a1, cat_w(add_r(a4, splat(44u32 as u32)), R([vdupq_n_u32(0); 1]))), v75, splat(0u32 as u32));
						v181 = and_r(v75, v149);
						v182 = any(&v181);
						if v182 {
							sta_u32(add64(a1, cat_w(add_r(a4, splat(48u32 as u32)), R([vdupq_n_u32(0); 1]))), v181, splat(7u32 as u32));
							sta_u32(add64(a1, cat_w(add_r(a4, splat(52u32 as u32)), R([vdupq_n_u32(0); 1]))), v181, v133);
							sta_u32(add64(a1, cat_w(add_r(a4, splat(56u32 as u32)), R([vdupq_n_u32(0); 1]))), v181, v119);
							sta_u32(add64(a1, cat_w(add_r(a4, splat(60u32 as u32)), R([vdupq_n_u32(0); 1]))), v181, splat(511u32 as u32));
							sta_u32(add64(a1, cat_w(add_r(a4, splat(64u32 as u32)), R([vdupq_n_u32(0); 1]))), v181, splat(4294967295u32 as u32));
							sta_u32(add64(a1, cat_w(add_r(a4, splat(68u32 as u32)), R([vdupq_n_u32(0); 1]))), v181, splat(4294967295u32 as u32));
							sta_u32(add64(a1, cat_w(add_r(a4, splat(72u32 as u32)), R([vdupq_n_u32(0); 1]))), v181, splat(0u32 as u32));
							(v260, v261, v262, v263, v264) = (v181, splat(0u32 as u32), splat(0u32 as u32), v74, splat(0u32 as u32));
							'l16: loop {
								'b24: {
									v265 = any(&v260);
									if v265 {
										v274 = clt_r(v261, v119);
										v275 = and_r(v260, v274);
										v276 = any(&v275);
										if v276 {
											'b34: {
												v279 = i2aadf2710f245eab(Cx { fp: cx.fp.wrapping_add(19968), ..cx }, v275, a0, v84, v86, splat64(v118 as u64), splat64(v118 as u64), v261);
												v281 = ceq_r(v279, splat(4294967295u32 as u32));
												v282 = and_r(v275, v281);
												v283 = bsl_r(v282, splat(8u32 as u32), v262);
												v284 = orr_r(v263, v282);
												v285 = bic_r(v275, v284);
												v286 = any(&v285);
												if v286 {
													'b40: {
														v289 = cat_w(v279, R([vdupq_n_u32(0); 1]));
														v290 = fla(cx.fp as u64 + 13568, 8);
														v291 = i1491ebf692042eaf(Cx { fp: cx.fp.wrapping_add(19968), ..cx }, v285, a0, v84, v289, v290);
														v293 = add_r(splat(20u32 as u32), mul_r(splat(4u32 as u32), v261));
														v297 = add64(a1, cat_w(add_r(a4, mul_r(splat(4u32 as u32), v293)), R([vdupq_n_u32(0); 1])));
														sta_u32(v297, v285, splat(0u32 as u32));
														v300 = ceq_r(v291, splat(1u32 as u32));
														v301 = and_r(v285, v300);
														v302 = bic_r(v285, v300);
														v303 = any(&v301);
														if v303 {
															v312 = ld64n((cx.fp as u64 + 13568) as u64);
															v313 = i4856b84a68283f3b(Cx { fp: cx.fp.wrapping_add(19968), ..cx }, v301, a1, a4, v293, v312);
															v315 = cne_r(v313, splat(4294967295u32 as u32));
															v316 = and_r(v301, v315);
															v317 = bic_r(v301, v315);
															v318 = bsl_r(v316, splat(3u32 as u32), v291);
															v324 = lda_u32(add64(a1, cat_w(add_r(a4, mul_r(splat(4u32 as u32), add_r(v313, splat(1u32 as u32)))), R([vdupq_n_u32(0); 1]))), v316);
															v325 = bsl_r(v316, v324, splat(0u32 as u32));
															v326 = any(&v317);
															if v326 {
																v347 = bsl_r(v317, orr_r(splat(65024u32 as u32), R(core::array::from_fn(|r| vshlq_u32(v261.0[r], vdupq_n_s32((((16u32 as u32) % 32) as i32)))))), v325);
																(v329, v330) = (v318, v347);
																break 'b40;
															} else {
																(v329, v330) = (v318, v325);
																break 'b40;
															}
														} else {
															(v329, v330) = (v291, splat(0u32 as u32));
															break 'b40;
														}
													}
													v332 = ceq_r(v329, splat(6u32 as u32));
													v333 = and_r(v302, v332);
													v334 = bic_r(v302, v332);
													v335 = bsl_r(v333, splat(6u32 as u32), v283);
													v336 = orr_r(v284, v333);
													v338 = ceq_r(v329, splat(0u32 as u32));
													v339 = and_r(v334, v338);
													v340 = bsl_r(v339, splat(8u32 as u32), v335);
													v341 = orr_r(v336, v339);
													v342 = bic_r(v285, v341);
													v343 = any(&v342);
													if v343 {
														v350 = ceq_r(v329, splat(4u32 as u32));
														v353 = orr_r(v350, ceq_r(v329, splat(5u32 as u32)));
														v354 = and_r(v342, v353);
														v357 = bsl_r(v354, orr_r(v264, R(core::array::from_fn(|r| vshlq_u32(splat(1u32 as u32).0[r], vreinterpretq_s32_u32(vandq_u32(v261.0[r], vdupq_n_u32(31))))))), v264);
														sta_u32(v297, v342, v329);
														sta_u32(add64(a1, cat_w(add_r(a4, mul_r(splat(4u32 as u32), add_r(v293, splat(1u32 as u32)))), R([vdupq_n_u32(0); 1]))), v342, v330);
														v369 = add64(a1, cat_w(add_r(a4, mul_r(splat(4u32 as u32), add_r(v293, splat(2u32 as u32)))), R([vdupq_n_u32(0); 1])));
														v370 = ld64n((cx.fp as u64 + 13568) as u64);
														sta_u32(v369, v342, (lo::<1, 2>(v370)));
														v377 = add64(a1, cat_w(add_r(a4, mul_r(splat(4u32 as u32), add_r(v293, splat(3u32 as u32)))), R([vdupq_n_u32(0); 1])));
														v378 = ld64n((cx.fp as u64 + 13568) as u64);
														sta_u32(v377, v342, (lo::<1, 2>(shr64(v378, (32u64 as u32) % 64))));
														(v306, v307, v308) = (v341, v340, v357);
														break 'b34;
													} else {
														(v306, v307, v308) = (v341, v340, v264);
														break 'b34;
													}
												} else {
													(v306, v307, v308) = (v284, v283, v264);
													break 'b34;
												}
											}
											v309 = bic_r(v275, v306);
											v310 = any(&v309);
											if v310 {
												v386 = bsl_r(v309, add_r(v261, splat(1u32 as u32)), v261);
												(v260, v261, v262, v263, v264) = (v309, v386, v307, v306, v308);
												continue 'l16;
											} else {
												(v267, v268, v269) = (v306, v308, v307);
												break 'b24;
											}
										} else {
											(v267, v268, v269) = (v263, v264, v262);
											break 'b24;
										}
									} else {
										(v267, v268, v269) = (v263, v264, v262);
										break 'b24;
									}
								}
								v270 = bic_r(v181, v267);
								v271 = any(&v270);
								if v271 {
									sta_u32(add64(a1, cat_w(add_r(a4, splat(76u32 as u32)), R([vdupq_n_u32(0); 1]))), v270, v268);
									v396 = bsl_r(v270, add_r(splat(12u32 as u32), add_r(splat(8u32 as u32), mul_r(splat(4u32 as u32), v119))), splat(12u32 as u32));
									v397 = bsl_r(v270, splat(1u32 as u32), splat(0u32 as u32));
									v398 = bsl_r(v270, splat(if false { u32::MAX } else { 0 }), splat(if true { u32::MAX } else { 0 }));
									(v252, v253, v254, v255, v256) = (v267, v396, v269, v398, v397);
									break 'b17;
								} else {
									(v252, v253, v254, v255, v256) = (v267, splat(12u32 as u32), v269, splat(if true { u32::MAX } else { 0 }), splat(0u32 as u32));
									break 'b17;
								}
							}
						} else {
							(v252, v253, v254, v255, v256) = (v74, splat(12u32 as u32), splat(0u32 as u32), splat(if true { u32::MAX } else { 0 }), splat(0u32 as u32));
							break 'b17;
						}
					}
					v257 = bic_r(v75, v252);
					v258 = any(&v257);
					if v258 {
						(v403, v404, v405, v406, v407, v408, v409, v410, v411, v412) = (v257, splat(0u32 as u32), splat64(0u64 as u64), v253, v252, v254, splat(v35 as u32), splat(v35 as u32), v255, v256);
						'l25: loop {
							'b37: {
								v413 = any(&v403);
								if v413 {
									v423 = clt_r(v404, v112);
									v424 = and_r(v403, v423);
									v425 = any(&v424);
									if v425 {
										'b50: {
											v428 = ceq_r(v404, splat(0u32 as u32));
											v429 = cne_r(v113, splat(4294967295u32 as u32));
											v430 = and_r(v428, v429);
											v431 = v430;
											v432 = and_r(v424, v431);
											v433 = bic_r(v424, v431);
											v434 = bsl_r(v432, v111, splat(4294967295u32 as u32));
											v435 = any(&v433);
											if v435 {
												v440 = orr_r(orr_r(cgt_r(v404, splat(0u32 as u32)), v429), v117);
												(v475, v476, v477) = (v433, splat(0u32 as u32), v434);
												'l49: loop {
													'b59: {
														v478 = any(&v475);
														if v478 {
															v484 = clt_r(v476, v112);
															v488 = and_r(and_r(v484, ceq_r(v477, splat(4294967295u32 as u32))), v440);
															v489 = and_r(v475, v488);
															v490 = any(&v489);
															if v490 {
																'b71: {
																	v496 = eq64(and_r(shrv64(v405, and_r(lo::<1, 2>(cat_w(v476, R([vdupq_n_u32(0); 1]))), splat(63))), splat64(1u64 as u64)), splat64(0u64 as u64));
																	v497 = v496;
																	v498 = and_r(v489, v497);
																	v499 = any(&v498);
																	if v499 {
																		v502 = iadac063d3d1f303e(Cx { fp: cx.fp.wrapping_add(19968), ..cx }, v498, a0, v84, v86, v476);
																		v503 = ibab427296a67e710(Cx { fp: cx.fp.wrapping_add(19968), ..cx }, v498, a0, a1, a4, v406, v84, v86, v502, v89, v117, v88);
																		v504 = bsl_r(v498, v503, v496);
																		v507 = v504;
																		break 'b71;
																	} else {
																		v507 = v496;
																		break 'b71;
																	}
																}
																v508 = v507;
																v509 = and_r(v489, v508);
																v510 = bsl_r(v509, v476, v477);
																v511 = bic_r(v489, v407);
																v512 = any(&v511);
																if v512 {
																	v515 = bsl_r(v511, add_r(v476, splat(1u32 as u32)), v476);
																	(v475, v476, v477) = (v511, v515, v510);
																	continue 'l49;
																} else {
																	v480 = v510;
																	break 'b59;
																}
															} else {
																v480 = v477;
																break 'b59;
															}
														} else {
															v480 = v477;
															break 'b59;
														}
													}
													v481 = bic_r(v433, v407);
													v482 = cne_r(v480, splat(4294967295u32 as u32));
													(v518, v519, v520) = (v481, splat(0u32 as u32), v480);
													'l66: loop {
														'b84: {
															v521 = any(&v518);
															if v521 {
																v532 = clt_r(v519, v112);
																v535 = and_r(v532, ceq_r(v520, splat(4294967295u32 as u32)));
																v536 = and_r(v518, v535);
																v537 = any(&v536);
																if v537 {
																	v544 = eq64(and_r(shrv64(v405, and_r(lo::<1, 2>(cat_w(v519, R([vdupq_n_u32(0); 1]))), splat(63))), splat64(1u64 as u64)), splat64(0u64 as u64));
																	v545 = and_r(v536, v544);
																	v546 = bsl_r(v545, v519, v520);
																	v547 = bic_r(v536, v407);
																	v548 = any(&v547);
																	if v548 {
																		v552 = bsl_r(v547, add_r(v519, splat(1u32 as u32)), v519);
																		(v518, v519, v520) = (v547, v552, v546);
																		continue 'l66;
																	} else {
																		v523 = v546;
																		break 'b84;
																	}
																} else {
																	v523 = v520;
																	break 'b84;
																}
															} else {
																v523 = v520;
																break 'b84;
															}
														}
														v525 = and_r(cne_r(v523, splat(4294967295u32 as u32)), splat(if a7 { u32::MAX } else { 0 }));
														v528 = and_r(v525, ceq_r(v482, R([vdupq_n_u32(0); 1])));
														v529 = and_r(v481, v528);
														v530 = any(&v529);
														if v530 {
															v555 = add64(a0, splat64(180u64 as u64));
															v556 = lda_u32(v555, v529);
															v557 = iadac063d3d1f303e(Cx { fp: cx.fp.wrapping_add(19968), ..cx }, v529, a0, v84, v86, v523);
															v558 = i6481f0ce2e8791e9(Cx { fp: cx.fp.wrapping_add(19968), ..cx }, v529, a0, v556, v557, splat(4u32 as u32));
															v559 = ne64(v558, v92);
															v562 = and_r(v559, ne64(v558, v95));
															v563 = and_r(v529, v562);
															v564 = any(&v563);
															if v564 {
																v567 = bsl_r(v563, splat(4294967295u32 as u32), v523);
																(v570, v571, v572) = (v563, splat(0u32 as u32), v567);
																'l117: loop {
																	v573 = any(&v570);
																	if v573 {
																		v575 = clt_r(v571, splat(64u32 as u32));
																		v578 = and_r(v575, ceq_r(v572, splat(4294967295u32 as u32)));
																		v579 = and_r(v570, v578);
																		v580 = any(&v579);
																		if v580 {
																			'b147: {
																				v586 = lda_u8(add64(a5, cat_w(add_r(a6, v571), R([vdupq_n_u32(0); 1]))), v579);
																				v587 = v586;
																				v588 = clt_r(v587, v112);
																				v589 = v588;
																				v590 = and_r(v579, v589);
																				v591 = bic_r(v579, v589);
																				v592 = any(&v590);
																				if v592 {
																					v595 = lda_u32(v555, v590);
																					v596 = iadac063d3d1f303e(Cx { fp: cx.fp.wrapping_add(19968), ..cx }, v590, a0, v84, v86, v587);
																					v597 = i6481f0ce2e8791e9(Cx { fp: cx.fp.wrapping_add(19968), ..cx }, v590, a0, v595, v596, splat(4u32 as u32));
																					v600 = v597;
																					break 'b147;
																				} else {
																					v600 = splat64(v41 as u64);
																					break 'b147;
																				}
																			}
																			v601 = bsl_w(v591, v92, v600);
																			v606 = and_r(v588, eq64(and_r(shrv64(v405, and_r(lo::<1, 2>(cat_w(v586, R([vdupq_n_u32(0); 1]))), splat(63))), splat64(1u64 as u64)), splat64(0u64 as u64)));
																			v608 = and_r(v606, ne64(v601, v92));
																			v611 = and_r(v608, ne64(v601, v95));
																			v612 = and_r(v579, v611);
																			v613 = bsl_r(v612, v587, v572);
																			v614 = bic_r(v579, v407);
																			v615 = any(&v614);
																			if v615 {
																				v618 = bsl_r(v614, add_r(v571, splat(1u32 as u32)), v571);
																				(v570, v571, v572) = (v614, v618, v613);
																				continue 'l117;
																			} else {
																				v443 = v613;
																				break 'b50;
																			}
																		} else {
																			v443 = v572;
																			break 'b50;
																		}
																	} else {
																		v443 = v572;
																		break 'b50;
																	}
																}
															} else {
																v443 = v523;
																break 'b50;
															}
														} else {
															v443 = v523;
															break 'b50;
														}
													}
												}
											} else {
												v443 = v434;
												break 'b50;
											}
										}
										v447 = bsl_w(v424, orr_r(v405, shlv64(splat64(1u64 as u64), and_r(lo::<1, 2>(cat_w(v443, R([vdupq_n_u32(0); 1]))), splat(63)))), v405);
										v448 = iadac063d3d1f303e(Cx { fp: cx.fp.wrapping_add(19968), ..cx }, v424, a0, v84, v86, v443);
										v449 = fla(cx.fp as u64 + 13568, 8);
										v450 = add64(a0, splat64(180u64 as u64));
										v451 = lda_u32(v450, v424);
										v452 = i6481f0ce2e8791e9(Cx { fp: cx.fp.wrapping_add(27648), ..cx }, v424, a0, v451, v448, splat(2u32 as u32));
										{ let i = words1(iota(0)); stj_u64(v424, v452, |j| (((cx.fp as u64 + 13568)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
										v454 = lda_u32(v450, v424);
										v455 = i6481f0ce2e8791e9(Cx { fp: cx.fp.wrapping_add(27648), ..cx }, v424, a0, v454, v448, splat(3u32 as u32));
										v456 = lda_u32(v450, v424);
										v457 = i6481f0ce2e8791e9(Cx { fp: cx.fp.wrapping_add(19968), ..cx }, v424, a0, v456, v448, splat(4u32 as u32));
										v458 = lda_u32(v450, v424);
										v459 = i6481f0ce2e8791e9(Cx { fp: cx.fp.wrapping_add(19968), ..cx }, v424, a0, v458, v448, splat(5u32 as u32));
										v460 = ld64n((cx.fp as u64 + 13568) as u64);
										v461 = i6ca6a2b2987d38ce(Cx { fp: cx.fp.wrapping_add(19968), ..cx }, v424, a0, v84, v86, v460, v455);
										v462 = ceq_r(v113, splat(4294967295u32 as u32));
										v463 = eq64(v457, v92);
										v465 = orr_r(v462, v463);
										v466 = bic_r(v424, v465);
										v467 = bic_r(v466, v431);
										v469 = clt_r(v443, v111);
										v470 = bic_r(v467, v469);
										v473 = bsl_r(v466, bsl_r(v467, bsl_r(v470, splat(3u32 as u32), splat(4u32 as u32)), splat(2u32 as u32)), splat(0u32 as u32));
										(v621, v622, v623, v624, v625, v626, v627) = (v424, splat(0u32 as u32), v408, v407, splat(if false { u32::MAX } else { 0 }), splat(if false { u32::MAX } else { 0 }), v409);
										'l55: loop {
											'b69: {
												v628 = any(&v621);
												if v628 {
													v639 = clt_r(v622, v461);
													v640 = and_r(v621, v639);
													v641 = any(&v640);
													if v641 {
														'b87: {
															v644 = ld64n((cx.fp as u64 + 13568) as u64);
															v645 = i2aadf2710f245eab(Cx { fp: cx.fp.wrapping_add(19968), ..cx }, v640, a0, v84, v86, v644, v455, v622);
															v647 = ceq_r(v645, splat(4294967295u32 as u32));
															v648 = and_r(v640, v647);
															v649 = bsl_r(v648, splat(8u32 as u32), v623);
															v650 = orr_r(v624, v648);
															v651 = bic_r(v640, v650);
															v652 = any(&v651);
															if v652 {
																v655 = cat_w(v645, R([vdupq_n_u32(0); 1]));
																v656 = fla(cx.fp as u64 + 16384, 8);
																v657 = i1491ebf692042eaf(Cx { fp: cx.fp.wrapping_add(19968), ..cx }, v651, a0, v84, v655, v656);
																v659 = ceq_r(v657, splat(0u32 as u32));
																v660 = and_r(v651, v659);
																v661 = bsl_r(v660, splat(8u32 as u32), v649);
																v662 = orr_r(v650, v660);
																v663 = bic_r(v651, v662);
																v664 = any(&v663);
																if v664 {
																	'b111: {
																		v674 = ceq_r(v657, splat(1u32 as u32));
																		v675 = v674;
																		v676 = and_r(v663, v675);
																		v677 = any(&v676);
																		if v677 {
																			v680 = ld64n((cx.fp as u64 + 16384) as u64);
																			v681 = i4856b84a68283f3b(Cx { fp: cx.fp.wrapping_add(19968), ..cx }, v676, a1, a4, v406, v680);
																			v683 = bsl_r(v676, ceq_r(v681, splat(4294967295u32 as u32)), v674);
																			v686 = v683;
																			break 'b111;
																		} else {
																			v686 = v674;
																			break 'b111;
																		}
																	}
																	v687 = v686;
																	v688 = and_r(v663, v687);
																	v689 = bsl_r(v688, splat(if true { u32::MAX } else { 0 }), v625);
																	v691 = ceq_r(v657, splat(6u32 as u32));
																	v692 = and_r(v663, v691);
																	v693 = bsl_r(v692, splat(if true { u32::MAX } else { 0 }), v626);
																	(v667, v668, v669, v670) = (v662, v661, v689, v693);
																	break 'b87;
																} else {
																	(v667, v668, v669, v670) = (v662, v661, v625, v626);
																	break 'b87;
																}
															} else {
																(v667, v668, v669, v670) = (v650, v649, v625, v626);
																break 'b87;
															}
														}
														v671 = bic_r(v640, v667);
														v672 = any(&v671);
														if v672 {
															v696 = bsl_r(v671, add_r(v622, splat(1u32 as u32)), v622);
															(v621, v622, v623, v624, v625, v626, v627) = (v671, v696, v668, v667, v669, v670, v645);
															continue 'l55;
														} else {
															(v630, v631, v632, v633, v634) = (v667, v668, v669, v670, v645);
															break 'b69;
														}
													} else {
														(v630, v631, v632, v633, v634) = (v624, v623, v625, v626, v627);
														break 'b69;
													}
												} else {
													(v630, v631, v632, v633, v634) = (v624, v623, v625, v626, v627);
													break 'b69;
												}
											}
											'b90: {
												v635 = bic_r(v424, v630);
												v636 = any(&v635);
												if v636 {
													'b102: {
														v699 = v463;
														v700 = bic_r(v635, v699);
														v701 = any(&v700);
														if v701 {
															v714 = if8e659a83e534253(Cx { fp: cx.fp.wrapping_add(19968), ..cx }, v700, a1, v459, v461);
															v715 = bsl_r(v700, v714, splat(4294967295u32 as u32));
															v718 = v715;
															break 'b102;
														} else {
															v718 = splat(4294967295u32 as u32);
															break 'b102;
														}
													}
													'b119: {
														v719 = and_r(v635, v699);
														v720 = any(&v719);
														if v720 {
															(v729, v730, v731) = (v719, splat(0u32 as u32), splat(4294967295u32 as u32));
															'l118: loop {
																'b135: {
																	v732 = any(&v729);
																	if v732 {
																		v751 = clt_r(v730, splat(6u32 as u32));
																		v754 = and_r(v751, ceq_r(v731, splat(4294967295u32 as u32)));
																		v755 = and_r(v729, v754);
																		v756 = any(&v755);
																		if v756 {
																			'b148: {
																				v763 = add64(a1, cat_w(add_r(splat(320u32 as u32), mul_r(splat(4u32 as u32), add_r(splat(7u32 as u32), v730))), R([vdupq_n_u32(0); 1])));
																				v764 = lda_u32(v763, v755);
																				v766 = ne64(cat_w(v764, R([vdupq_n_u32(0); 1])), splat64((0i64 as i64) as u64));
																				v767 = v766;
																				v768 = and_r(v755, v767);
																				v769 = any(&v768);
																				if v769 {
																					v772 = lda_u32(v763, v768);
																					v775 = bsl_r(v768, eq64(cat_w(v772, R([vdupq_n_u32(0); 1])), v459), v766);
																					v778 = v775;
																					break 'b148;
																				} else {
																					v778 = v766;
																					break 'b148;
																				}
																			}
																			v779 = v778;
																			v780 = and_r(v755, v779);
																			v781 = bsl_r(v780, v730, v731);
																			v782 = bic_r(v755, v630);
																			v783 = any(&v782);
																			if v783 {
																				v786 = bsl_r(v782, add_r(v730, splat(1u32 as u32)), v730);
																				(v729, v730, v731) = (v782, v786, v781);
																				continue 'l118;
																			} else {
																				v734 = v781;
																				break 'b135;
																			}
																		} else {
																			v734 = v731;
																			break 'b135;
																		}
																	} else {
																		v734 = v731;
																		break 'b135;
																	}
																}
																v735 = bic_r(v719, v630);
																v737 = ceq_r(v734, splat(4294967295u32 as u32));
																v738 = and_r(v735, v737);
																v739 = bsl_r(v738, splat(7u32 as u32), v631);
																v740 = orr_r(v630, v738);
																v741 = bic_r(v735, v740);
																v743 = orr_r(v632, v633);
																v744 = and_r(v741, v743);
																v745 = bsl_r(v744, splat(5u32 as u32), v739);
																v746 = orr_r(v740, v744);
																v747 = bic_r(v741, v746);
																v748 = bsl_r(v747, splat(5u32 as u32), v634);
																v749 = bsl_r(v747, v734, v410);
																(v724, v725, v726, v727) = (v745, v746, v748, v749);
																break 'b119;
															}
														} else {
															(v724, v725, v726, v727) = (v631, v630, v634, v410);
															break 'b119;
														}
													}
													'b138: {
														if v701 {
															v790 = eq64(v457, v95);
															v791 = and_r(v700, v790);
															v792 = bic_r(v700, v790);
															v795 = and_r(ceq_r(v430, R([vdupq_n_u32(0); 1])), v632);
															v796 = and_r(v791, v795);
															v797 = bsl_r(v796, splat(4u32 as u32), v724);
															v798 = orr_r(v725, v796);
															v799 = bic_r(v791, v798);
															v800 = bic_r(v799, v431);
															v802 = bsl_r(v799, bsl_r(v800, splat(4u32 as u32), splat(1u32 as u32)), v726);
															v804 = ceq_r(v718, splat(4294967295u32 as u32));
															v805 = bic_r(v799, v804);
															v807 = bsl_r(v799, bsl_r(v805, v718, splat(255u32 as u32)), v727);
															v808 = bsl_r(v799, splat(1u32 as u32), splat(0u32 as u32));
															v809 = any(&v792);
															if v809 {
																'b151: {
																	v820 = and_r(v633, v114);
																	v823 = orr_r(v632, and_r(v820, ceq_r(v117, R([vdupq_n_u32(0); 1]))));
																	v824 = v823;
																	v825 = bic_r(v792, v824);
																	v826 = any(&v825);
																	if v826 {
																		'b160: {
																			v829 = v114;
																			v830 = and_r(v825, v829);
																			v831 = any(&v830);
																			if v831 {
																				'b164: {
																					v848 = eq64(v459, v88);
																					v849 = v848;
																					v850 = bic_r(v830, v849);
																					v851 = any(&v850);
																					if v851 {
																						v857 = ic6748eb1cfb67b5e(Cx { fp: cx.fp.wrapping_add(19968), ..cx }, v850, a0, v459);
																						v858 = bsl_r(v850, v857, v848);
																						v861 = v858;
																						break 'b164;
																					} else {
																						v861 = v848;
																						break 'b164;
																					}
																				}
																				v862 = bsl_r(v830, v861, v114);
																				v854 = v862;
																				break 'b160;
																			} else {
																				v854 = v114;
																				break 'b160;
																			}
																		}
																		v855 = bsl_r(v825, v854, v823);
																		v834 = v855;
																		break 'b151;
																	} else {
																		v834 = v823;
																		break 'b151;
																	}
																}
																v837 = orr_r(v430, and_r(v834, v411));
																v838 = bic_r(v792, v837);
																v839 = v834;
																v840 = bic_r(v838, v839);
																v843 = bsl_r(v792, bsl_r(v838, bsl_r(v840, splat(3u32 as u32), splat(2u32 as u32)), splat(1u32 as u32)), v802);
																v844 = bic_r(v792, v804);
																v846 = bsl_r(v792, bsl_r(v844, v718, splat(255u32 as u32)), v807);
																(v812, v813, v814, v815, v816) = (v798, v843, v846, v808, v797);
																break 'b138;
															} else {
																(v812, v813, v814, v815, v816) = (v798, v802, v807, v808, v797);
																break 'b138;
															}
														} else {
															(v812, v813, v814, v815, v816) = (v725, v726, v727, splat(0u32 as u32), v724);
															break 'b138;
														}
													}
													v817 = bic_r(v635, v812);
													v818 = any(&v817);
													if v818 {
														'b163: {
															v864 = ceq_r(v813, splat(1u32 as u32));
															v867 = orr_r(v864, ceq_r(v813, splat(2u32 as u32)));
															v868 = and_r(v817, v867);
															v869 = any(&v868);
															if v869 {
																'b165: {
																	v873 = ceq_r(v718, splat(4294967295u32 as u32));
																	v874 = bic_r(v868, v873);
																	v875 = any(&v874);
																	if v875 {
																		v932 = ceq_r(v718, splat(2u32 as u32));
																		v933 = bic_r(v874, v932);
																		v935 = ceq_r(v718, splat(3u32 as u32));
																		v936 = bic_r(v933, v935);
																		v938 = ceq_r(v718, splat(6u32 as u32));
																		v939 = bic_r(v936, v938);
																		v943 = bsl_r(v874, bsl_r(v933, bsl_r(v936, bsl_r(v939, splat(1u32 as u32), splat(4294967295u32 as u32)), splat(2u32 as u32)), splat(3u32 as u32)), splat(4294967295u32 as u32));
																		v946 = v943;
																		break 'b165;
																	} else {
																		v946 = splat(4294967295u32 as u32);
																		break 'b165;
																	}
																}
																'b173: {
																	v948 = cne_r(v946, splat(4294967295u32 as u32));
																	v949 = and_r(v868, v948);
																	v950 = any(&v949);
																	if v950 {
																		'b177: {
																			v952 = ld64n((cx.fp as u64 + 13568) as u64);
																			v953 = i2aadf2710f245eab(Cx { fp: cx.fp.wrapping_add(19968), ..cx }, v949, a0, v84, v86, v952, v455, v946);
																			v954 = cne_r(v953, splat(4294967295u32 as u32));
																			v955 = v954;
																			v956 = and_r(v949, v955);
																			v957 = any(&v956);
																			if v957 {
																				v967 = cat_w(v953, R([vdupq_n_u32(0); 1]));
																				v968 = fla(cx.fp as u64 + 18176, 8);
																				v969 = i1491ebf692042eaf(Cx { fp: cx.fp.wrapping_add(19968), ..cx }, v956, a0, v84, v967, v968);
																				v971 = bsl_r(v956, ceq_r(v969, splat(1u32 as u32)), v954);
																				v974 = v971;
																				break 'b177;
																			} else {
																				v974 = v954;
																				break 'b177;
																			}
																		}
																		v975 = v974;
																		v976 = and_r(v949, v975);
																		v977 = any(&v976);
																		if v977 {
																			v979 = fla(cx.fp as u64 + 18176, 8);
																			v980 = ld64n((cx.fp as u64 + 18176) as u64);
																			v981 = i4856b84a68283f3b(Cx { fp: cx.fp.wrapping_add(19968), ..cx }, v976, a1, a4, v406, v980);
																			v983 = cne_r(v981, splat(4294967295u32 as u32));
																			v984 = and_r(v976, v983);
																			v985 = any(&v984);
																			if v985 {
																				'b198: {
																					v993 = lda_u32(add64(a1, cat_w(add_r(a4, mul_r(splat(4u32 as u32), add_r(v981, splat(1u32 as u32)))), R([vdupq_n_u32(0); 1]))), v984);
																					v995 = and_r(R(core::array::from_fn(|r| vshlq_u32(v993.0[r], vdupq_n_s32(-(((8u32 as u32) % 32) as i32))))), splat(255u32 as u32));
																					v996 = clt_r(v995, splat(6u32 as u32));
																					v997 = v996;
																					v998 = and_r(v984, v997);
																					v999 = any(&v998);
																					if v999 {
																						v1003 = and_r(R(core::array::from_fn(|r| vshlq_u32(v993.0[r], vdupq_n_s32(-(((16u32 as u32) % 32) as i32))))), splat(255u32 as u32));
																						v1005 = ceq_r(v995, splat(2u32 as u32));
																						v1006 = bic_r(v998, v1005);
																						v1008 = ceq_r(v995, splat(3u32 as u32));
																						v1009 = bic_r(v1006, v1008);
																						v1011 = ceq_r(v995, splat(6u32 as u32));
																						v1012 = bic_r(v1009, v1011);
																						v1017 = bsl_r(v998, ceq_r(v1003, bsl_r(v1006, bsl_r(v1009, bsl_r(v1012, splat(1u32 as u32), splat(4294967295u32 as u32)), splat(2u32 as u32)), splat(3u32 as u32))), v996);
																						v1020 = v1017;
																						break 'b198;
																					} else {
																						v1020 = v996;
																						break 'b198;
																					}
																				}
																				v1021 = v1020;
																				v1022 = and_r(v984, v1021);
																				v1023 = bsl_r(v1022, v993, splat(4294967295u32 as u32));
																				v960 = v1023;
																				break 'b173;
																			} else {
																				v960 = splat(4294967295u32 as u32);
																				break 'b173;
																			}
																		} else {
																			v960 = splat(4294967295u32 as u32);
																			break 'b173;
																		}
																	} else {
																		v960 = splat(4294967295u32 as u32);
																		break 'b173;
																	}
																}
																'b184: {
																	v962 = cne_r(v960, splat(4294967295u32 as u32));
																	v963 = and_r(v868, v962);
																	v964 = bic_r(v868, v962);
																	v965 = any(&v963);
																	if v965 {
																		v1026 = bsl_r(v963, and_r(v960, splat(255u32 as u32)), splat(255u32 as u32));
																		v1029 = v1026;
																		break 'b184;
																	} else {
																		v1029 = splat(255u32 as u32);
																		break 'b184;
																	}
																}
																v1034 = orr_r(ceq_r(and_r(v89, ceq_r(v718, splat(6u32 as u32))), R([vdupq_n_u32(0); 1])), v430);
																v1035 = and_r(v964, v1034);
																v1036 = bsl_r(v1035, v412, splat(4294967295u32 as u32));
																v1037 = bsl_r(v1035, v412, v1029);
																v1039 = bsl_r(v1035, add_r(v412, splat(1u32 as u32)), v412);
																(v878, v879, v880) = (v1036, v1037, v1039);
																break 'b163;
															} else {
																(v878, v879, v880) = (splat(4294967295u32 as u32), splat(255u32 as u32), v412);
																break 'b163;
															}
														}
														sta_u32(add64(a1, cat_w(add_r(a4, mul_r(splat(4u32 as u32), v406)), R([vdupq_n_u32(0); 1]))), v817, v813);
														v890 = add64(a1, cat_w(add_r(a4, mul_r(splat(4u32 as u32), add_r(v406, splat(1u32 as u32)))), R([vdupq_n_u32(0); 1])));
														sta_u32(v890, v817, (lo::<1, 2>(v459)));
														sta_u32(add64(a1, cat_w(add_r(a4, mul_r(splat(4u32 as u32), add_r(v406, splat(2u32 as u32)))), R([vdupq_n_u32(0); 1]))), v817, v461);
														v903 = add64(a1, cat_w(add_r(a4, mul_r(splat(4u32 as u32), add_r(v406, splat(3u32 as u32)))), R([vdupq_n_u32(0); 1])));
														v905 = orr_r(v814, R(core::array::from_fn(|r| vshlq_u32(v473.0[r], vdupq_n_s32((((8u32 as u32) % 32) as i32))))));
														sta_u32(v903, v817, orr_r(v905, R(core::array::from_fn(|r| vshlq_u32(v815.0[r], vdupq_n_s32((((16u32 as u32) % 32) as i32)))))));
														v913 = add64(a1, cat_w(add_r(a4, mul_r(splat(4u32 as u32), add_r(v406, splat(4u32 as u32)))), R([vdupq_n_u32(0); 1])));
														v914 = ld64n((cx.fp as u64 + 13568) as u64);
														sta_u32(v913, v817, (lo::<1, 2>(v914)));
														v921 = add64(a1, cat_w(add_r(a4, mul_r(splat(4u32 as u32), add_r(v406, splat(5u32 as u32)))), R([vdupq_n_u32(0); 1])));
														sta_u32(v921, v817, (lo::<1, 2>(v455)));
														sta_u32(add64(a1, cat_w(add_r(a4, mul_r(splat(4u32 as u32), add_r(v406, splat(6u32 as u32)))), R([vdupq_n_u32(0); 1]))), v817, v878);
														(v1041, v1042, v1043) = (v817, splat(0u32 as u32), splat(0u32 as u32));
														'l166: loop {
															'b176: {
																v1044 = any(&v1041);
																if v1044 {
																	v1063 = clt_r(v1042, v461);
																	v1064 = and_r(v1041, v1063);
																	v1065 = any(&v1064);
																	if v1065 {
																		'b187: {
																			v1068 = ld64n((cx.fp as u64 + 13568) as u64);
																			v1069 = i2aadf2710f245eab(Cx { fp: cx.fp.wrapping_add(19968), ..cx }, v1064, a0, v84, v86, v1068, v455, v1042);
																			v1070 = cat_w(v1069, R([vdupq_n_u32(0); 1]));
																			v1071 = fla(cx.fp as u64 + 18176, 8);
																			v1072 = i1491ebf692042eaf(Cx { fp: cx.fp.wrapping_add(19968), ..cx }, v1064, a0, v84, v1070, v1071);
																			v1073 = add_r(v406, splat(8u32 as u32));
																			v1075 = add_r(v1073, mul_r(splat(4u32 as u32), v1042));
																			v1079 = add64(a1, cat_w(add_r(a4, mul_r(splat(4u32 as u32), v1075)), R([vdupq_n_u32(0); 1])));
																			sta_u32(v1079, v1064, splat(0u32 as u32));
																			v1082 = ceq_r(v1072, splat(1u32 as u32));
																			v1083 = and_r(v1064, v1082);
																			v1084 = any(&v1083);
																			if v1084 {
																				v1087 = ld64n((cx.fp as u64 + 18176) as u64);
																				v1088 = i4856b84a68283f3b(Cx { fp: cx.fp.wrapping_add(19968), ..cx }, v1083, a1, a4, v1075, v1087);
																				v1089 = cne_r(v1088, splat(4294967295u32 as u32));
																				v1092 = and_r(v1089, cge_r(v1088, v406));
																				v1093 = and_r(v1083, v1092);
																				v1094 = bic_r(v1083, v1092);
																				v1095 = bsl_r(v1093, splat(3u32 as u32), v1072);
																				v1100 = add64(a1, cat_w(add_r(a4, mul_r(splat(4u32 as u32), add_r(v1088, splat(1u32 as u32)))), R([vdupq_n_u32(0); 1])));
																				v1101 = lda_u32(v1100, v1093);
																				v1102 = bsl_r(v1093, v1101, splat(0u32 as u32));
																				v1103 = any(&v1094);
																				if v1103 {
																					v1146 = v1089;
																					v1147 = and_r(v1094, v1146);
																					v1148 = bic_r(v1094, v1146);
																					v1149 = bsl_r(v1147, splat(2u32 as u32), v1095);
																					v1150 = lda_u32(v1100, v1147);
																					v1151 = bsl_r(v1147, v1150, v1102);
																					v1152 = any(&v1148);
																					if v1152 {
																						'b199: {
																							v1156 = and_r(v89, cne_r(v718, splat(4294967295u32 as u32)));
																							v1159 = and_r(v1156, ceq_r(v1042, splat(0u32 as u32)));
																							v1160 = and_r(v1148, v1159);
																							v1161 = bic_r(v1148, v1159);
																							v1162 = any(&v1160);
																							if v1162 {
																								v1165 = bsl_r(v1160, splat(65535u32 as u32), v1151);
																								v1168 = v1165;
																								break 'b199;
																							} else {
																								v1168 = v1151;
																								break 'b199;
																							}
																						}
																						v1169 = any(&v1161);
																						if v1169 {
																							v1172 = ceq_r(v718, splat(4294967295u32 as u32));
																							v1173 = bic_r(v1161, v1172);
																							v1176 = orr_r(v879, R(core::array::from_fn(|r| vshlq_u32(bsl_r(v1173, v718, splat(254u32 as u32)).0[r], vdupq_n_s32((((8u32 as u32) % 32) as i32))))));
																							v1179 = bsl_r(v1161, orr_r(v1176, R(core::array::from_fn(|r| vshlq_u32(v1042.0[r], vdupq_n_s32((((16u32 as u32) % 32) as i32)))))), v1168);
																							(v1106, v1107) = (v1149, v1179);
																							break 'b187;
																						} else {
																							(v1106, v1107) = (v1149, v1168);
																							break 'b187;
																						}
																					} else {
																						(v1106, v1107) = (v1149, v1151);
																						break 'b187;
																					}
																				} else {
																					(v1106, v1107) = (v1095, v1102);
																					break 'b187;
																				}
																			} else {
																				(v1106, v1107) = (v1072, splat(0u32 as u32));
																				break 'b187;
																			}
																		}
																		v1108 = ceq_r(v1106, splat(2u32 as u32));
																		v1110 = orr_r(v1108, ceq_r(v1106, splat(4u32 as u32)));
																		v1113 = orr_r(v1110, ceq_r(v1106, splat(5u32 as u32)));
																		v1114 = and_r(v1064, v1113);
																		v1117 = bsl_r(v1114, orr_r(v1043, R(core::array::from_fn(|r| vshlq_u32(splat(1u32 as u32).0[r], vreinterpretq_s32_u32(vandq_u32(v1042.0[r], vdupq_n_u32(31))))))), v1043);
																		sta_u32(v1079, v1064, v1106);
																		sta_u32(add64(a1, cat_w(add_r(a4, mul_r(splat(4u32 as u32), add_r(v1075, splat(1u32 as u32)))), R([vdupq_n_u32(0); 1]))), v1064, v1107);
																		v1129 = add64(a1, cat_w(add_r(a4, mul_r(splat(4u32 as u32), add_r(v1075, splat(2u32 as u32)))), R([vdupq_n_u32(0); 1])));
																		v1130 = ld64n((cx.fp as u64 + 18176) as u64);
																		sta_u32(v1129, v1064, (lo::<1, 2>(v1130)));
																		v1137 = add64(a1, cat_w(add_r(a4, mul_r(splat(4u32 as u32), add_r(v1075, splat(3u32 as u32)))), R([vdupq_n_u32(0); 1])));
																		v1138 = ld64n((cx.fp as u64 + 18176) as u64);
																		sta_u32(v1137, v1064, (lo::<1, 2>(shr64(v1138, (32u64 as u32) % 64))));
																		v1143 = bic_r(v1064, v812);
																		v1144 = any(&v1143);
																		if v1144 {
																			v1183 = bsl_r(v1143, add_r(v1042, splat(1u32 as u32)), v1042);
																			(v1041, v1042, v1043) = (v1143, v1183, v1117);
																			continue 'l166;
																		} else {
																			v1046 = v1117;
																			break 'b176;
																		}
																	} else {
																		v1046 = v1043;
																		break 'b176;
																	}
																} else {
																	v1046 = v1043;
																	break 'b176;
																}
															}
															sta_u32(add64(a1, cat_w(add_r(a4, mul_r(splat(4u32 as u32), add_r(v406, splat(7u32 as u32)))), R([vdupq_n_u32(0); 1]))), v817, v1046);
															v1056 = bsl_r(v817, add_r(v406, add_r(splat(8u32 as u32), mul_r(splat(4u32 as u32), v461))), v406);
															v1058 = ne64(v457, v92);
															v1059 = and_r(v817, v1058);
															v1060 = bsl_r(v1059, splat(if false { u32::MAX } else { 0 }), v411);
															(v704, v705, v706, v707, v708, v709, v710) = (v812, v1056, v816, v813, v814, v1060, v880);
															break 'b90;
														}
													} else {
														(v704, v705, v706, v707, v708, v709, v710) = (v812, v406, v816, v813, v814, v411, v412);
														break 'b90;
													}
												} else {
													(v704, v705, v706, v707, v708, v709, v710) = (v630, v406, v631, v634, v410, v411, v412);
													break 'b90;
												}
											}
											v711 = bic_r(v424, v704);
											v712 = any(&v711);
											if v712 {
												v1187 = bsl_r(v711, add_r(v404, splat(1u32 as u32)), v404);
												(v403, v404, v405, v406, v407, v408, v409, v410, v411, v412) = (v711, v1187, v447, v705, v704, v706, v707, v708, v709, v710);
												continue 'l25;
											} else {
												(v415, v416, v417, v418) = (v704, v705, v710, v706);
												break 'b37;
											}
										}
									} else {
										(v415, v416, v417, v418) = (v407, v406, v412, v408);
										break 'b37;
									}
								} else {
									(v415, v416, v417, v418) = (v407, v406, v412, v408);
									break 'b37;
								}
							}
							v419 = bic_r(v257, v415);
							v420 = any(&v419);
							if v420 {
								'b56: {
									v1190 = and_r(v419, v149);
									v1191 = any(&v1190);
									if v1191 {
										sta_u32(add64(a1, cat_w(add_r(a4, mul_r(splat(4u32 as u32), v416)), R([vdupq_n_u32(0); 1]))), v1190, splat(8u32 as u32));
										sta_u32(add64(a1, cat_w(add_r(a4, mul_r(splat(4u32 as u32), add_r(v416, splat(1u32 as u32)))), R([vdupq_n_u32(0); 1]))), v1190, v133);
										sta_u32(add64(a1, cat_w(add_r(a4, mul_r(splat(4u32 as u32), add_r(v416, splat(2u32 as u32)))), R([vdupq_n_u32(0); 1]))), v1190, splat(0u32 as u32));
										sta_u32(add64(a1, cat_w(add_r(a4, mul_r(splat(4u32 as u32), add_r(v416, splat(3u32 as u32)))), R([vdupq_n_u32(0); 1]))), v1190, splat(255u32 as u32));
										sta_u32(add64(a1, cat_w(add_r(a4, mul_r(splat(4u32 as u32), add_r(v416, splat(4u32 as u32)))), R([vdupq_n_u32(0); 1]))), v1190, splat(4294967295u32 as u32));
										sta_u32(add64(a1, cat_w(add_r(a4, mul_r(splat(4u32 as u32), add_r(v416, splat(5u32 as u32)))), R([vdupq_n_u32(0); 1]))), v1190, splat(4294967295u32 as u32));
										sta_u32(add64(a1, cat_w(add_r(a4, mul_r(splat(4u32 as u32), add_r(v416, splat(6u32 as u32)))), R([vdupq_n_u32(0); 1]))), v1190, splat(4294967295u32 as u32));
										sta_u32(add64(a1, cat_w(add_r(a4, mul_r(splat(4u32 as u32), add_r(v416, splat(7u32 as u32)))), R([vdupq_n_u32(0); 1]))), v1190, splat(0u32 as u32));
										sta_u32(v163, v1190, v417);
										v1242 = bsl_r(v1190, splat(0u32 as u32), v418);
										v1243 = orr_r(v415, v1190);
										(v1246, v1247) = (v1243, v1242);
										break 'b56;
									} else {
										(v1246, v1247) = (v415, v418);
										break 'b56;
									}
								}
								v1248 = bic_r(v419, v1246);
								v1249 = any(&v1248);
								if v1249 {
									sta_u32(add64(a1, cat_w(add_r(a4, mul_r(splat(4u32 as u32), v416)), R([vdupq_n_u32(0); 1]))), v1248, splat(6u32 as u32));
									sta_u32(add64(a1, cat_w(add_r(a4, mul_r(splat(4u32 as u32), add_r(v416, splat(1u32 as u32)))), R([vdupq_n_u32(0); 1]))), v1248, v133);
									sta_u32(add64(a1, cat_w(add_r(a4, mul_r(splat(4u32 as u32), add_r(v416, splat(2u32 as u32)))), R([vdupq_n_u32(0); 1]))), v1248, v119);
									sta_u32(add64(a1, cat_w(add_r(a4, mul_r(splat(4u32 as u32), add_r(v416, splat(3u32 as u32)))), R([vdupq_n_u32(0); 1]))), v1248, splat(255u32 as u32));
									sta_u32(add64(a1, cat_w(add_r(a4, mul_r(splat(4u32 as u32), add_r(v416, splat(4u32 as u32)))), R([vdupq_n_u32(0); 1]))), v1248, splat(4294967295u32 as u32));
									sta_u32(add64(a1, cat_w(add_r(a4, mul_r(splat(4u32 as u32), add_r(v416, splat(5u32 as u32)))), R([vdupq_n_u32(0); 1]))), v1248, splat(4294967295u32 as u32));
									sta_u32(add64(a1, cat_w(add_r(a4, mul_r(splat(4u32 as u32), add_r(v416, splat(6u32 as u32)))), R([vdupq_n_u32(0); 1]))), v1248, splat(4294967295u32 as u32));
									(v1294, v1295, v1296, v1297, v1298) = (v1248, splat(0u32 as u32), v1247, v1246, splat(0u32 as u32));
									'l70: loop {
										'b93: {
											v1299 = any(&v1294);
											if v1299 {
												v1308 = clt_r(v1295, v119);
												v1309 = and_r(v1294, v1308);
												v1310 = any(&v1309);
												if v1310 {
													'b116: {
														v1313 = i2aadf2710f245eab(Cx { fp: cx.fp.wrapping_add(19968), ..cx }, v1309, a0, v84, v86, splat64(v118 as u64), splat64(v118 as u64), v1295);
														v1315 = ceq_r(v1313, splat(4294967295u32 as u32));
														v1316 = and_r(v1309, v1315);
														v1317 = bsl_r(v1316, splat(8u32 as u32), v1296);
														v1318 = orr_r(v1297, v1316);
														v1319 = bic_r(v1309, v1318);
														v1320 = any(&v1319);
														if v1320 {
															'b120: {
																v1323 = cat_w(v1313, R([vdupq_n_u32(0); 1]));
																v1324 = fla(cx.fp as u64 + 13568, 8);
																v1325 = i1491ebf692042eaf(Cx { fp: cx.fp.wrapping_add(19968), ..cx }, v1319, a0, v84, v1323, v1324);
																v1326 = add_r(v416, splat(8u32 as u32));
																v1328 = add_r(v1326, mul_r(splat(4u32 as u32), v1295));
																v1330 = ceq_r(v1325, splat(1u32 as u32));
																v1331 = and_r(v1319, v1330);
																v1332 = bic_r(v1319, v1330);
																v1333 = any(&v1331);
																if v1333 {
																	v1342 = ld64n((cx.fp as u64 + 13568) as u64);
																	v1343 = i4856b84a68283f3b(Cx { fp: cx.fp.wrapping_add(19968), ..cx }, v1331, a1, a4, v416, v1342);
																	v1345 = ceq_r(v1343, splat(4294967295u32 as u32));
																	v1346 = and_r(v1331, v1345);
																	v1347 = bsl_r(v1346, splat(6u32 as u32), v1317);
																	v1348 = orr_r(v1318, v1346);
																	v1349 = bic_r(v1331, v1348);
																	v1350 = bsl_r(v1349, splat(2u32 as u32), v1325);
																	v1356 = lda_u32(add64(a1, cat_w(add_r(a4, mul_r(splat(4u32 as u32), add_r(v1343, splat(1u32 as u32)))), R([vdupq_n_u32(0); 1]))), v1349);
																	v1357 = bsl_r(v1349, v1356, splat(0u32 as u32));
																	(v1360, v1361, v1362, v1363) = (v1350, v1347, v1348, v1357);
																	break 'b120;
																} else {
																	(v1360, v1361, v1362, v1363) = (v1325, v1317, v1318, splat(0u32 as u32));
																	break 'b120;
																}
															}
															v1365 = ceq_r(v1360, splat(6u32 as u32));
															v1366 = and_r(v1332, v1365);
															v1367 = bic_r(v1332, v1365);
															v1368 = bsl_r(v1366, splat(6u32 as u32), v1361);
															v1369 = orr_r(v1362, v1366);
															v1371 = ceq_r(v1360, splat(0u32 as u32));
															v1372 = and_r(v1367, v1371);
															v1373 = bsl_r(v1372, splat(8u32 as u32), v1368);
															v1374 = orr_r(v1369, v1372);
															v1375 = bic_r(v1319, v1374);
															v1376 = any(&v1375);
															if v1376 {
																v1380 = bsl_r(v1375, orr_r(v1298, R(core::array::from_fn(|r| vshlq_u32(splat(1u32 as u32).0[r], vreinterpretq_s32_u32(vandq_u32(v1295.0[r], vdupq_n_u32(31))))))), v1298);
																sta_u32(add64(a1, cat_w(add_r(a4, mul_r(splat(4u32 as u32), v1328)), R([vdupq_n_u32(0); 1]))), v1375, v1360);
																sta_u32(add64(a1, cat_w(add_r(a4, mul_r(splat(4u32 as u32), add_r(v1328, splat(1u32 as u32)))), R([vdupq_n_u32(0); 1]))), v1375, v1363);
																v1396 = add64(a1, cat_w(add_r(a4, mul_r(splat(4u32 as u32), add_r(v1328, splat(2u32 as u32)))), R([vdupq_n_u32(0); 1])));
																v1397 = ld64n((cx.fp as u64 + 13568) as u64);
																sta_u32(v1396, v1375, (lo::<1, 2>(v1397)));
																v1404 = add64(a1, cat_w(add_r(a4, mul_r(splat(4u32 as u32), add_r(v1328, splat(3u32 as u32)))), R([vdupq_n_u32(0); 1])));
																v1405 = ld64n((cx.fp as u64 + 13568) as u64);
																sta_u32(v1404, v1375, (lo::<1, 2>(shr64(v1405, (32u64 as u32) % 64))));
																(v1336, v1337, v1338) = (v1374, v1373, v1380);
																break 'b116;
															} else {
																(v1336, v1337, v1338) = (v1374, v1373, v1298);
																break 'b116;
															}
														} else {
															(v1336, v1337, v1338) = (v1318, v1317, v1298);
															break 'b116;
														}
													}
													v1339 = bic_r(v1309, v1336);
													v1340 = any(&v1339);
													if v1340 {
														v1413 = bsl_r(v1339, add_r(v1295, splat(1u32 as u32)), v1295);
														(v1294, v1295, v1296, v1297, v1298) = (v1339, v1413, v1337, v1336, v1338);
														continue 'l70;
													} else {
														(v1301, v1302, v1303) = (v1336, v1338, v1337);
														break 'b93;
													}
												} else {
													(v1301, v1302, v1303) = (v1297, v1298, v1296);
													break 'b93;
												}
											} else {
												(v1301, v1302, v1303) = (v1297, v1298, v1296);
												break 'b93;
											}
										}
										v1304 = bic_r(v1248, v1301);
										v1305 = any(&v1304);
										if v1305 {
											sta_u32(add64(a1, cat_w(add_r(a4, mul_r(splat(4u32 as u32), add_r(v416, splat(7u32 as u32)))), R([vdupq_n_u32(0); 1]))), v1304, v1302);
											sta_u32(v163, v1304, v417);
											v1423 = bsl_r(v1304, splat(0u32 as u32), v1303);
											v80 = v1423;
											break 'b5;
										} else {
											v80 = v1303;
											break 'b5;
										}
									}
								} else {
									v80 = v1247;
									break 'b5;
								}
							} else {
								v80 = v418;
								break 'b5;
							}
						}
					} else {
						v80 = v254;
						break 'b5;
					}
				}
			} else {
				v80 = splat(0u32 as u32);
				break 'b5;
			}
		} else {
			v78 = i50e234adf7351ee0(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v24, v55, v59, a2, a3, a4, v64, a6, a7);
			v80 = v78;
			break 'b5;
		}
	}
	return v80;
}

/// `phase_kill`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn idb8d6e7c15f39aad(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: R<1>) {
	let mut v2: R<1>;
	let mut v18: u64;
	let mut v20: u32;
	let mut v22: u32;
	let mut v24: u32;
	let mut v26: u64;
	let mut v28: u64;
	let mut v30: u32;
	let mut v31: R<1>;
	let mut v32: R<1>;
	let mut v35: R<1>;
	let mut v36: R<1>;
	let mut v37: R<1>;
	let mut v40: R<1>;
	let mut v41: R<1>;
	let mut v44: R<1>;
	let mut v45: R<1>;
	let mut v46: bool;
	let mut v49: R<1>;
	let mut v52: R<1>;
	let mut v55: R<1>;
	let mut v56: R<1>;
	let mut v57: bool;
	let mut v60: R<1>;
	let mut v64: R<1>;
	let mut v65: R<1>;
	let mut v66: R<1>;
	let mut v68: u32;
	let mut v70: R<1>;
	let mut v71: R<1>;
	let mut v72: R<1>;
	let mut v73: bool;
	let mut v75: R<1>;
	let mut v77: R<1>;
	let mut v80: R<1>;
	let mut v81: R<1>;
	let mut v82: R<1>;
	let mut v83: bool;
	let mut v86: R<1>;
	let mut v89: R<1>;
	let mut v91: R<2>;
	let mut v92: R<1>;
	let mut v93: R<1>;
	'b3: {
		v2 = k;
		v18 = (((a1 as u64)) as *const u64).read_unaligned();
		v20 = (((a1.wrapping_add(36u64) as u64)) as *const u32).read_unaligned();
		v22 = (((a0.wrapping_add(208u64) as u64)) as *const u32).read_unaligned();
		v24 = (((a1.wrapping_add(40u64) as u64)) as *const u32).read_unaligned();
		v26 = (((a0.wrapping_add(176u64) as u64)) as *const u64).read_unaligned();
		v28 = (((a0.wrapping_add(184u64) as u64)) as *const u64).read_unaligned();
		v30 = (((a1.wrapping_add(44u64) as u64)) as *const u32).read_unaligned();
		v31 = mul_r(splat(4u32 as u32), a2);
		v32 = add_r(splat(v20 as u32), v31);
		v35 = ld_u32((0u64.wrapping_add((v18 as u64))) as *const u8, ix_on(v2, v32), 1);
		v36 = ie6a7b292cf800f98(Cx { fp: cx.fp.wrapping_add(10752), ..cx }, v2, a0, v22, v35);
		v37 = add_r(splat(v24 as u32), v31);
		v40 = ld_u32((0u64.wrapping_add((v18 as u64))) as *const u8, ix_on(v2, v37), 1);
		v41 = cne_r(v40, splat(1u32 as u32));
		v44 = and_r(v41, ceq_r(v36, splat(4294967295u32 as u32)));
		v45 = and_r(v2, v44);
		v46 = any(&v45);
		if v46 {
			{ let a = [(v18.wrapping_add(8u64) as u64); 16]; let xs = words1(splat(0u32 as u32)); let ys = words1(splat(2u32 as u32)); let b = bits(&v45); let mut o = [0; 16]; for j in 0..16 { if b >> j & 1 != 0 { o[j] = match AtomicU32::from_ptr(a[j] as *mut u32).compare_exchange((xs[j] as u32), (ys[j] as u32), Relaxed, Relaxed) { Ok(o) | Err(o) => o } as _; } } regs1(o) };
			break 'b3;
		} else {
			break 'b3;
		}
	}
	'b6: {
		v52 = ceq_r(v41, R([vdupq_n_u32(0); 1]));
		v55 = and_r(v52, cne_r(v36, splat(4294967295u32 as u32)));
		v56 = and_r(v2, v55);
		v57 = any(&v56);
		if v57 {
			{ let a = [(v18.wrapping_add(8u64) as u64); 16]; let xs = words1(splat(0u32 as u32)); let ys = words1(splat(3u32 as u32)); let b = bits(&v56); let mut o = [0; 16]; for j in 0..16 { if b >> j & 1 != 0 { o[j] = match AtomicU32::from_ptr(a[j] as *mut u32).compare_exchange((xs[j] as u32), (ys[j] as u32), Relaxed, Relaxed) { Ok(o) | Err(o) => o } as _; } } regs1(o) };
			break 'b6;
		} else {
			break 'b6;
		}
	}
	'b9: {
		v64 = and_r(v52, splat(if ((v26 != 0u64)) { u32::MAX } else { 0 }));
		v65 = v64;
		v66 = and_r(v2, v65);
		v68 = (((base_on(&v66, (v28.wrapping_add(8u64) as u64)) as u64)) as *const u32).read_unaligned();
		v70 = and_r(v64, splat(if ((v68 != 0u32)) { u32::MAX } else { 0 }));
		v71 = v70;
		v72 = and_r(v2, v71);
		v73 = any(&v72);
		if v73 {
			v75 = i7079361f905e8fa4(Cx { fp: cx.fp.wrapping_add(10752), ..cx }, v72, a0, a1, a2);
			v77 = bsl_r(v72, ceq_r(v75, R([vdupq_n_u32(0); 1])), v70);
			v80 = v77;
			break 'b9;
		} else {
			v80 = v70;
			break 'b9;
		}
	}
	'b12: {
		v81 = v80;
		v82 = and_r(v2, v81);
		v83 = any(&v82);
		if v83 {
			{ let a = [(v18.wrapping_add(8u64) as u64); 16]; let xs = words1(splat(0u32 as u32)); let ys = words1(splat(4u32 as u32)); let b = bits(&v82); let mut o = [0; 16]; for j in 0..16 { if b >> j & 1 != 0 { o[j] = match AtomicU32::from_ptr(a[j] as *mut u32).compare_exchange((xs[j] as u32), (ys[j] as u32), Relaxed, Relaxed) { Ok(o) | Err(o) => o } as _; } } regs1(o) };
			break 'b12;
		} else {
			break 'b12;
		}
	}
	v89 = add_r(splat(v30 as u32), v31);
	v91 = add64(splat64(v18 as u64), cat_w(v89, R([vdupq_n_u32(0); 1])));
	v92 = v41;
	v93 = bic_r(v2, v92);
	{ let i = words1(v89); stj_u32(v2, bsl_r(v93, splat(4294967295u32 as u32), v36), |j| ((0u64.wrapping_add((v18 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
	return ;
}

/// `clif_col_get`, called.
#[inline(never)]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn idbfc6fb037a7bf66(cx: Cx, k: R<1>, a0: u64, a1: R<1>, a2: u32, a3: R<1>) -> R<2> {
	let mut v4: R<1>;
	let mut v12: R<1>;
	let mut v22: R<2>;
	let mut v24: u64;
	let mut v26: R<2>;
	let mut v27: R<2>;
	let mut v29: R<1>;
	let mut v35: R<2>;
	let mut v36: R<1>;
	let mut v37: u32;
	let mut v38: R<1>;
	let mut v39: R<1>;
	let mut v42: R<1>;
	let mut v44: R<1>;
	let mut v46: R<1>;
	let mut v47: R<1>;
	let mut v50: R<1>;
	let mut v52: R<1>;
	let mut v54: R<1>;
	let mut v57: R<1>;
	let mut v60: R<2>;
	let mut v65: R<1>;
	let mut v66: R<1>;
	let mut v67: R<1>;
	let mut v68: bool;
	let mut v73: R<2>;
	let mut v74: R<2>;
	let mut v77: R<2>;
	let mut v78: bool;
	let mut v82: R<1>;
	let mut v83: R<1>;
	let mut v84: R<1>;
	let mut v88: R<1>;
	let mut v89: R<1>;
	let mut v90: R<1>;
	let mut v91: bool;
	let mut v94: R<2>;
	let mut v98: R<1>;
	let mut v99: R<1>;
	let mut v101: R<2>;
	let mut v102: R<1>;
	let mut v105: R<1>;
	let mut v106: R<1>;
	let mut v110: R<1>;
	let mut v111: R<1>;
	let mut v112: R<1>;
	let mut v113: R<2>;
	let mut v114: bool;
	let mut v117: R<2>;
	let mut v128: R<1>;
	let mut v129: R<1>;
	let mut v130: R<1>;
	let mut v133: R<2>;
	let mut v134: bool;
	let mut v137: R<2>;
	let mut v120: R<2>;
	let mut v122: R<2>;
	let mut v144: R<1>;
	let mut v147: R<1>;
	let mut v148: R<1>;
	let mut v151: R<2>;
	let mut v138: R<2>;
	let mut v154: R<1>;
	let mut v155: R<1>;
	let mut v156: R<1>;
	let mut v157: R<1>;
	let mut v158: R<1>;
	let mut v167: R<1>;
	let mut v152: R<2>;
	let mut v162: R<1>;
	let mut v163: R<1>;
	let mut v164: R<1>;
	let mut v165: bool;
	let mut v173: R<1>;
	let mut v176: R<1>;
	let mut v179: R<1>;
	let mut v181: R<1>;
	let mut v182: R<1>;
	let mut v184: R<1>;
	let mut v185: R<1>;
	let mut v186: R<1>;
	let mut v187: R<1>;
	let mut v188: R<1>;
	let mut v189: R<1>;
	let mut v192: R<1>;
	let mut v193: R<1>;
	let mut v203: R<1>;
	let mut v206: R<1>;
	let mut v210: R<2>;
	let mut v194: R<1>;
	let mut v195: R<1>;
	let mut v196: R<1>;
	let mut v197: bool;
	'b3: {
		v4 = k;
		v12 = R([vdupq_n_u32(0); 1]);
		v22 = cat_w(a3, R([vdupq_n_u32(0); 1]));
		v24 = (((a2 & 63u32)) as u64);
		v26 = add64(shr64(v22, (v24 as u32) % 64), splat64(1u64 as u64));
		v27 = { let w0 = l64(v26); r64(core::array::from_fn(|j| ((((w0[j] as u64)).leading_zeros() as u64) as u64))) };
		v29 = sub_r(splat(63u32 as u32), (lo::<1, 2>(v27)));
		v35 = sub64(v22, shl64(add64(shlv64(splat64(1u64 as u64), and_r(lo::<1, 2>(cat_w(and_r(v29, splat(63u32 as u32)), R([vdupq_n_u32(0); 1]))), splat(63))), splat64(18446744073709551615u64 as u64)), (v24 as u32) % 64));
		v36 = add_r(splat(a2 as u32), v29);
		v37 = (18446744073709551614u64 as u32);
		v38 = add_r(v36, splat(v37 as u32));
		v39 = and_r(v38, splat(63u32 as u32));
		v42 = lo::<1, 2>(shrv64(v35, and_r(lo::<1, 2>(cat_w(v39, R([vdupq_n_u32(0); 1]))), splat(63))));
		v44 = add_r(R(core::array::from_fn(|r| vshlq_u32(v29.0[r], vdupq_n_s32((((2u32 as u32) % 32) as i32))))), v42);
		v46 = clt_r(v39, splat(32u32 as u32));
		v47 = bic_r(v4, v46);
		v50 = bsl_r(v47, splat(0u32 as u32), R(core::array::from_fn(|r| vshlq_u32(splat(1u32 as u32).0[r], vreinterpretq_s32_u32(vandq_u32(and_r(v38, splat(31u32 as u32)).0[r], vdupq_n_u32(31)))))));
		v52 = add_r(v50, splat(((18446744073709551615u64 as u32)) as u32));
		v54 = and_r((lo::<1, 2>(v35)), v52);
		v57 = add_r(add_r(a1, R(core::array::from_fn(|r| vshlq_u32(v44.0[r], vdupq_n_s32((((3u32 as u32) % 32) as i32)))))), splat(8u32 as u32));
		v60 = ld_u64((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v4, v57), 1);
		v65 = cne_r(and_r(ne64(and_r(v60, splat64(1u64 as u64)), splat64(0u64 as u64)), splat(1)), splat((0i64 as i32) as u32));
		v66 = and_r(v4, v65);
		v67 = bic_r(v4, v65);
		v68 = any(&v66);
		if v68 {
			v73 = i95da26c7f24e3291(Cx { fp: cx.fp.wrapping_add(17408), ..cx }, v66, a0, add_r(a1, and_r((lo::<1, 2>(v60)), splat(v37 as u32))), v54);
			v74 = bsl_w(v66, v73, splat64(0u64 as u64));
			v77 = v74;
			break 'b3;
		} else {
			v77 = splat64(0u64 as u64);
			break 'b3;
		}
	}
	'b8: {
		v78 = any(&v67);
		if v78 {
			'b11: {
				v82 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v67, a1), 1);
				v83 = i9f20bb6eb9bc9fb3(Cx { fp: cx.fp.wrapping_add(17408), ..cx }, v67, a0, a1, a2, a3);
				v84 = bsl_r(v67, v83, splat(0u32 as u32));
				v88 = cne_r(and_r(ceq_r(v82, splat(4u32 as u32)), splat(1)), splat((0i64 as i32) as u32));
				v89 = and_r(v67, v88);
				v90 = bic_r(v67, v88);
				v91 = any(&v89);
				if v91 {
					'b14: {
						v98 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v89, v84), 1);
						v99 = bsl_r(v89, v98, splat(0u32 as u32));
						v101 = bsl_w(v89, cat_w(v99, R([vdupq_n_u32(0); 1])), splat64(0u64 as u64));
						v102 = add_r(a1, splat(4u32 as u32));
						v105 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v89, v102), 1);
						v106 = bsl_r(v89, v105, splat(0u32 as u32));
						v110 = cne_r(and_r(ceq_r(v106, splat(0u32 as u32)), splat(1)), splat((0i64 as i32) as u32));
						v111 = and_r(v89, v110);
						v112 = bic_r(v89, v110);
						v113 = bsl_w(v111, v101, splat64(0u64 as u64));
						v114 = any(&v112);
						if v114 {
							'b17: {
								v128 = cne_r(and_r(ceq_r(v106, splat(((18446744071562067968u64 as u32)) as u32)), splat(1)), splat((0i64 as i32) as u32));
								v129 = and_r(v112, v128);
								v130 = bic_r(v112, v128);
								v133 = bsl_w(v129, sx64(v99), splat64(0u64 as u64));
								v134 = any(&v130);
								if v134 {
									'b19: {
										v144 = bsl_r(v130, add_r(a1, R(core::array::from_fn(|r| vshlq_u32(v106.0[r], vdupq_n_s32((((3u32 as u32) % 32) as i32)))))), splat(0u32 as u32));
										v147 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v130, v144), 1);
										v148 = bsl_r(v130, v147, splat(0u32 as u32));
										if v134 {
											(v154, v155, v156, v157, v158) = (v130, splat(0u32 as u32), v148, splat(0u32 as u32), v12);
											'l18: loop {
												'b24: {
													v162 = cne_r(and_r(clt_r(v155, v156), splat(1)), splat((0i64 as i32) as u32));
													v163 = and_r(v154, v162);
													v164 = bic_r(v154, v162);
													v165 = any(&v163);
													if v165 {
														v173 = add_r(v155, R(core::array::from_fn(|r| vshlq_u32(sub_r(v156, v155).0[r], vdupq_n_s32(-(((1u32 as u32) % 32) as i32))))));
														v176 = add_r(add_r(v144, R(core::array::from_fn(|r| vshlq_u32(v173.0[r], vdupq_n_s32((((3u32 as u32) % 32) as i32)))))), splat(8u32 as u32));
														v179 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v163, v176), 1);
														v181 = and_r(cle_r(v179, a3), splat(1));
														v182 = add_r(v173, splat(1u32 as u32));
														v184 = cne_r(v181, splat((0i64 as i32) as u32));
														v185 = bic_r(v163, v184);
														v186 = bsl_r(v185, v155, v182);
														v187 = bsl_r(v185, v173, v156);
														v188 = bsl_r(v163, v186, v155);
														v189 = bsl_r(v163, v187, v156);
														(v192, v193) = (v188, v189);
														break 'b24;
													} else {
														(v192, v193) = (v155, v156);
														break 'b24;
													}
												}
												v194 = bsl_r(v164, v192, v157);
												v195 = orr_r(v158, v164);
												v196 = bic_r(v154, v195);
												v197 = any(&v196);
												if v197 {
													(v154, v155, v156, v157, v158) = (v196, v192, v193, v194, v195);
													continue 'l18;
												} else {
													v167 = v194;
													break 'b19;
												}
											}
										} else {
											v167 = splat(0u32 as u32);
											break 'b19;
										}
									}
									if v134 {
										v203 = add_r(add_r(v144, R(core::array::from_fn(|r| vshlq_u32(v167.0[r], vdupq_n_s32((((3u32 as u32) % 32) as i32)))))), splat(4u32 as u32));
										v206 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v130, v203), 1);
										v210 = bsl_w(v130, orr_r(shl64(cat_w(v206, R([vdupq_n_u32(0); 1])), (32u64 as u32) % 64), v101), v133);
										v151 = v210;
										break 'b17;
									} else {
										v151 = v133;
										break 'b17;
									}
								} else {
									v151 = v133;
									break 'b17;
								}
							}
							v152 = bsl_w(v112, v151, v113);
							v137 = v152;
							break 'b14;
						} else {
							v137 = v113;
							break 'b14;
						}
					}
					v138 = bsl_w(v89, v137, splat64(0u64 as u64));
					v117 = v138;
					break 'b11;
				} else {
					v117 = splat64(0u64 as u64);
					break 'b11;
				}
			}
			v120 = ld_u64(base_on(&v90, 0u64.wrapping_add((a0 as u64))), ix_on(v90, v84), 1);
			v122 = bsl_w(v67, bsl_w(v90, v120, v117), v77);
			v94 = v122;
			break 'b8;
		} else {
			v94 = v77;
			break 'b8;
		}
	}
	return v94;
}

/// `wv_mode`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn idc5a1f245f233f5e(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: R<2>, a3: u64, a4: R<1>, a5: R<1>) -> R<2> {
	let mut v6: R<1>;
	let mut v26: R<1>;
	let mut v29: R<1>;
	let mut v30: R<1>;
	let mut v33: u32;
	let mut v34: R<1>;
	let mut v37: R<1>;
	let mut v38: R<1>;
	let mut v40: R<1>;
	let mut v42: R<1>;
	let mut v43: R<1>;
	let mut v44: R<1>;
	let mut v45: bool;
	let mut v47: R<2>;
	let mut v49: R<1>;
	let mut v52: R<1>;
	let mut v53: R<1>;
	let mut v54: R<1>;
	let mut v55: u64;
	let mut v56: R<1>;
	let mut v57: bool;
	let mut v60: R<1>;
	let mut v61: R<1>;
	let mut v62: u64;
	let mut v63: R<2>;
	let mut v64: R<1>;
	let mut v65: R<1>;
	let mut v66: bool;
	let mut v69: R<2>;
	let mut v71: R<1>;
	let mut v72: R<1>;
	let mut v73: R<1>;
	let mut v74: R<1>;
	let mut v75: R<1>;
	let mut v76: R<1>;
	let mut v82: R<1>;
	let mut v83: R<1>;
	let mut v86: R<1>;
	let mut v87: R<1>;
	let mut v89: R<1>;
	let mut v92: R<1>;
	let mut v93: R<1>;
	let mut v94: bool;
	let mut v97: R<2>;
	let mut v98: R<1>;
	let mut v102: R<1>;
	let mut v103: R<1>;
	let mut v104: R<2>;
	let mut v105: R<1>;
	let mut v106: R<1>;
	let mut v109: R<2>;
	let mut v110: R<1>;
	let mut v113: R<1>;
	let mut v114: R<2>;
	let mut v115: R<1>;
	let mut v116: bool;
	let mut v118: R<1>;
	let mut v119: R<1>;
	let mut v120: R<1>;
	let mut v121: bool;
	let mut v126: R<1>;
	let mut v127: R<1>;
	let mut v129: R<1>;
	let mut v132: R<1>;
	let mut v135: R<1>;
	let mut v136: R<1>;
	let mut v137: R<1>;
	let mut v138: bool;
	let mut v140: R<2>;
	let mut v141: R<1>;
	let mut v145: R<1>;
	let mut v146: R<1>;
	let mut v147: R<2>;
	let mut v148: R<1>;
	let mut v149: R<1>;
	let mut v150: u64;
	let mut v153: R<2>;
	let mut v154: R<1>;
	let mut v157: R<1>;
	let mut v158: R<2>;
	let mut v159: R<1>;
	let mut v164: u32;
	let mut v167: R<2>;
	'b3: {
		v6 = k;
		v26 = add_r(a5, splat(12u32 as u32));
		v29 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v6, v26), 1);
		v30 = and_r(v29, splat(255u32 as u32));
		v33 = (((a1.wrapping_add(32u64).wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
		v34 = add_r(a5, splat(32u32 as u32));
		v37 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v6, v34), 1);
		v38 = ceq_r(v37, splat(2u32 as u32));
		v40 = orr_r(v38, ceq_r(v37, splat(4u32 as u32)));
		v42 = orr_r(v40, ceq_r(v37, splat(5u32 as u32)));
		v43 = v42;
		v44 = and_r(v6, v43);
		v45 = any(&v44);
		if v45 {
			v47 = ic45509d417e7e06d(Cx { fp: cx.fp.wrapping_add(3584), ..cx }, v44, a0, a1, a2, a3, a4, v34);
			v49 = bsl_r(v44, ne64(v47, a2), v42);
			v52 = v49;
			break 'b3;
		} else {
			v52 = v42;
			break 'b3;
		}
	}
	'b8: {
		v53 = v52;
		v54 = and_r(v6, v53);
		v55 = 0u64.wrapping_shl(32u64 as u32);
		v56 = bic_r(v6, v54);
		v57 = any(&v56);
		if v57 {
			v60 = ceq_r(v30, splat(6u32 as u32));
			v61 = and_r(v56, v60);
			v62 = 1u64.wrapping_shl(32u64 as u32);
			v63 = bsl_w(v61, splat64(v62 as u64), splat64(v55 as u64));
			v64 = orr_r(v54, v61);
			v65 = bic_r(v56, v64);
			v66 = any(&v65);
			if v66 {
				'b11: {
					v71 = ceq_r(v30, splat(2u32 as u32));
					v72 = v71;
					v73 = bic_r(v65, v72);
					v74 = ceq_r(v30, splat(3u32 as u32));
					v75 = v74;
					v76 = bic_r(v73, v75);
					v82 = add_r(a5, mul_r(splat(4u32 as u32), add_r(splat(8u32 as u32), mul_r(splat(4u32 as u32), bsl_r(v73, bsl_r(v76, splat(1u32 as u32), splat(2u32 as u32)), splat(3u32 as u32))))));
					v83 = add_r(a5, splat(48u32 as u32));
					v86 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v65, v82), 1);
					v87 = ceq_r(v86, splat(2u32 as u32));
					v89 = orr_r(v87, ceq_r(v86, splat(4u32 as u32)));
					v92 = orr_r(v89, ceq_r(v86, splat(5u32 as u32)));
					v93 = and_r(v65, v92);
					v94 = any(&v93);
					if v94 {
						v97 = ic45509d417e7e06d(Cx { fp: cx.fp.wrapping_add(3584), ..cx }, v93, a0, a1, a2, a3, a4, v82);
						v98 = lt64s(v97, splat64((0i64 as i64) as u64));
						v102 = orr_r(v98, ge64s(v97, splat64(((v33 as i64)) as u64)));
						v103 = and_r(v93, v102);
						v104 = bsl_w(v103, splat64(v55 as u64), v63);
						v105 = orr_r(v64, v103);
						v106 = bic_r(v93, v105);
						v109 = bsl_w(v106, orr_r(splat64(v62 as u64), v97), v104);
						v110 = orr_r(v105, v106);
						(v113, v114) = (v110, v109);
						break 'b11;
					} else {
						(v113, v114) = (v64, v63);
						break 'b11;
					}
				}
				v115 = bic_r(v65, v113);
				v116 = any(&v115);
				if v116 {
					'b16: {
						v118 = orr_r(v71, v74);
						v119 = v118;
						v120 = and_r(v115, v119);
						v121 = any(&v120);
						if v121 {
							v126 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v120, v83), 1);
							v127 = ceq_r(v126, splat(2u32 as u32));
							v129 = orr_r(v127, ceq_r(v126, splat(4u32 as u32)));
							v132 = bsl_r(v120, orr_r(v129, ceq_r(v126, splat(5u32 as u32))), v118);
							v135 = v132;
							break 'b16;
						} else {
							v135 = v118;
							break 'b16;
						}
					}
					'b19: {
						v136 = v135;
						v137 = and_r(v115, v136);
						v138 = any(&v137);
						if v138 {
							v140 = ic45509d417e7e06d(Cx { fp: cx.fp.wrapping_add(3584), ..cx }, v137, a0, a1, a2, a3, a4, v83);
							v141 = lt64s(v140, splat64((0i64 as i64) as u64));
							v145 = orr_r(v141, ge64s(v140, splat64(((v33 as i64)) as u64)));
							v146 = and_r(v137, v145);
							v147 = bsl_w(v146, splat64(v55 as u64), v114);
							v148 = orr_r(v113, v146);
							v149 = bic_r(v137, v148);
							v150 = 2u64.wrapping_shl(32u64 as u32);
							v153 = bsl_w(v149, orr_r(splat64(v150 as u64), v140), v147);
							v154 = orr_r(v148, v149);
							(v157, v158) = (v154, v153);
							break 'b19;
						} else {
							(v157, v158) = (v113, v114);
							break 'b19;
						}
					}
					'b22: {
						v159 = bic_r(v115, v157);
						if ((v33 == 0u32)) {
							v164 = 0u32;
							break 'b22;
						} else {
							v164 = 3u32;
							break 'b22;
						}
					}
					v167 = bsl_w(v159, splat64((((v164 as u64)).wrapping_shl(32u64 as u32)) as u64), v158);
					v69 = v167;
					break 'b8;
				} else {
					v69 = v114;
					break 'b8;
				}
			} else {
				v69 = v63;
				break 'b8;
			}
		} else {
			v69 = splat64(v55 as u64);
			break 'b8;
		}
	}
	return v69;
}

/// `wv_level`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn idc6904ece714d72b(cx: Cx, k: R<1>, a0: R<2>, a1: R<2>, a2: R<2>, a3: R<2>, a4: R<2>, a5: R<1>) -> R<2> {
	let mut v5: R<1>;
	let mut v12: R<1>;
	let mut v17: u32;
	let mut v30: i64;
	let mut v31: u64;
	let mut v33: R<1>;
	let mut v34: R<1>;
	let mut v35: u64;
	let mut v37: R<1>;
	let mut v38: R<1>;
	let mut v39: R<1>;
	let mut v40: u64;
	let mut v42: R<1>;
	let mut v43: R<1>;
	let mut v44: R<1>;
	let mut v45: u64;
	let mut v47: R<1>;
	let mut v48: R<1>;
	let mut v49: R<1>;
	let mut v50: u64;
	let mut v52: R<1>;
	let mut v53: R<1>;
	let mut v54: R<1>;
	let mut v55: bool;
	let mut v57: R<2>;
	let mut v58: R<1>;
	let mut v65: R<1>;
	let mut v67: R<1>;
	let mut v72: R<1>;
	let mut v76: R<1>;
	let mut v77: R<2>;
	let mut v78: R<2>;
	let mut v79: R<1>;
	let mut v80: R<1>;
	let mut v81: bool;
	let mut v83: R<2>;
	let mut v85: R<2>;
	let mut v88: R<2>;
	let mut v92: R<2>;
	let mut v97: R<1>;
	let mut v98: R<1>;
	let mut v99: R<1>;
	let mut v100: R<2>;
	let mut v101: R<2>;
	let mut v102: bool;
	let mut v108: R<1>;
	let mut v109: R<1>;
	let mut v110: bool;
	let mut v104: R<2>;
	let mut v113: R<1>;
	let mut v115: R<2>;
	let mut v116: R<1>;
	let mut v117: R<1>;
	let mut v120: R<1>;
	let mut v121: R<1>;
	let mut v122: R<1>;
	let mut v123: R<1>;
	let mut v124: bool;
	let mut v105: R<2>;
	let mut v129: R<2>;
	let mut v130: R<1>;
	let mut v131: R<1>;
	let mut v132: R<1>;
	let mut v133: R<1>;
	let mut v134: bool;
	let mut v137: R<2>;
	let mut v138: R<2>;
	let mut v143: R<1>;
	let mut v146: R<1>;
	let mut v149: R<1>;
	let mut v150: R<1>;
	let mut v151: R<1>;
	let mut v152: bool;
	let mut v346: R<1>;
	let mut v154: R<1>;
	let mut v156: R<1>;
	let mut v159: R<1>;
	let mut v160: R<1>;
	let mut v161: R<1>;
	let mut v162: R<1>;
	let mut v163: bool;
	let mut v168: R<1>;
	let mut v169: R<1>;
	let mut v170: R<1>;
	let mut v171: R<1>;
	let mut v172: R<1>;
	let mut v173: bool;
	let mut v182: R<1>;
	let mut v184: R<1>;
	let mut v187: R<1>;
	let mut v188: R<1>;
	let mut v189: R<1>;
	let mut v190: bool;
	let mut v198: R<1>;
	let mut v200: R<1>;
	let mut v206: R<1>;
	let mut v209: R<1>;
	let mut v212: R<1>;
	let mut v213: R<1>;
	let mut v214: R<1>;
	let mut v215: R<1>;
	let mut v216: R<1>;
	let mut v217: R<1>;
	let mut v218: bool;
	let mut v220: R<1>;
	let mut v221: R<1>;
	let mut v222: R<1>;
	let mut v229: R<1>;
	let mut v232: R<2>;
	let mut v233: R<1>;
	let mut v237: R<1>;
	let mut v238: R<1>;
	let mut v239: R<1>;
	let mut v240: bool;
	let mut v243: R<1>;
	let mut v246: R<1>;
	let mut v247: R<1>;
	let mut v248: R<1>;
	let mut v251: R<1>;
	let mut v252: R<1>;
	let mut v253: R<1>;
	let mut v254: bool;
	let mut v256: R<1>;
	let mut v258: R<1>;
	let mut v261: R<1>;
	let mut v262: R<1>;
	let mut v263: R<1>;
	let mut v264: R<1>;
	let mut v265: bool;
	let mut v267: R<1>;
	let mut v268: R<1>;
	let mut v269: R<2>;
	let mut v271: R<1>;
	let mut v276: R<1>;
	let mut v277: R<2>;
	let mut v279: R<1>;
	let mut v281: R<2>;
	let mut v282: R<2>;
	let mut v285: R<2>;
	let mut v286: bool;
	let mut v289: R<1>;
	let mut v290: R<1>;
	let mut v291: R<1>;
	let mut v292: bool;
	let mut v295: R<2>;
	let mut v301: R<2>;
	let mut v303: R<1>;
	let mut v308: R<1>;
	let mut v309: R<2>;
	let mut v311: R<1>;
	let mut v313: R<2>;
	let mut v314: R<2>;
	let mut v317: R<2>;
	let mut v297: R<1>;
	let mut v298: R<1>;
	let mut v299: R<2>;
	let mut v318: bool;
	let mut v320: R<1>;
	let mut v322: R<1>;
	let mut v323: R<1>;
	let mut v330: R<1>;
	let mut v332: R<1>;
	let mut v339: R<1>;
	let mut v341: R<2>;
	let mut v342: R<2>;
	'b5: {
		v5 = k;
		v12 = R([vdupq_n_u32(0); 1]);
		v17 = 0u32;
		v30 = 0i64;
		v31 = (l64(a0)[first(&v5)] as u64);
		v33 = eq64(a0, splat64(v31 as u64));
		v34 = bic_r(v5, v33);
		v35 = (l64(a1)[first(&v5)] as u64);
		v37 = eq64(a1, splat64(v35 as u64));
		v38 = bic_r(v5, v37);
		v39 = orr_r(v34, v38);
		v40 = (l64(a2)[first(&v5)] as u64);
		v42 = eq64(a2, splat64(v40 as u64));
		v43 = bic_r(v5, v42);
		v44 = orr_r(v39, v43);
		v45 = (l64(a3)[first(&v5)] as u64);
		v47 = eq64(a3, splat64(v45 as u64));
		v48 = bic_r(v5, v47);
		v49 = orr_r(v44, v48);
		v50 = (l64(a4)[first(&v5)] as u64);
		v52 = eq64(a4, splat64(v50 as u64));
		v53 = bic_r(v5, v52);
		v54 = orr_r(v49, v53);
		v55 = any(&v54);
		if v55 {
			'b6: {
				v57 = add64(a4, splat64(324u64 as u64));
				v58 = lda_u32(v57, v5);
				v65 = lda_u32(add64(a4, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(v58, a5), splat(0u32 as u32)))), R([vdupq_n_u32(0); 1]))), v5);
				v67 = lda_u32(add64(a1, splat64(488u64 as u64)), v5);
				v72 = lda_u32(add64(a1, cat_w(add_r(v67, mul_r(splat(4u32 as u32), v65)), R([vdupq_n_u32(0); 1]))), v5);
				v76 = lda_u32(add64(a1, cat_w(add_r(v72, splat(24u32 as u32)), R([vdupq_n_u32(0); 1]))), v5);
				v77 = fla(cx.fp as u64 + 8704, 280);
				v78 = fla(cx.fp as u64 + 17664, 280);
				v79 = orr_r(v44, v53);
				v80 = orr_r(v79, v48);
				v81 = any(&v80);
				if v81 {
					i295ee0ba17849826(Cx { fp: cx.fp.wrapping_add(29184), ..cx }, v5, a0, a1, a2, a4, a5, a3);
					v88 = fla(cx.fp as u64 + 46592, 280);
					cpy(at((cx.fp as u64 + 17664), iota(0), 280), at((cx.fp as u64 + 46592), iota(0), 280), &v5, 280);
					break 'b6;
				} else {
					i81f4a9d36bcc26ba(Cx { fp: cx.fp.wrapping_add(29184), ..cx }, v5, v31, v35, v40, v50, a5, v45);
					v92 = fla(cx.fp as u64 + 46592, 280);
					cpy(at((cx.fp as u64 + 17664), iota(0), 280), at((cx.fp as u64 + 46592), iota(0), 280), &v5, 280);
					break 'b6;
				}
			}
			cpy(at((cx.fp as u64 + 8704), iota(0), 280), at((cx.fp as u64 + 17664), iota(0), 280), &v5, 280);
			(v97, v98, v99, v100, v101) = (v5, splat(0u32 as u32), v12, splat64(v30 as u64), splat64((0i64 as i64) as u64));
			'l7: loop {
				'b12: {
					v102 = any(&v97);
					if v102 {
						v108 = clt_r(v98, v76);
						v109 = and_r(v97, v108);
						v110 = any(&v109);
						if v110 {
							'b17: {
								v113 = ia40d695ef8e57a18(Cx { fp: cx.fp.wrapping_add(29184), ..cx }, v109, a1, v65, v98);
								v115 = add64(a1, cat_w(v113, R([vdupq_n_u32(0); 1])));
								v116 = lda_u32(v115, v109);
								v117 = ceq_r(v116, splat(6u32 as u32));
								v120 = orr_r(v117, ceq_r(v116, splat(8u32 as u32)));
								v121 = and_r(v109, v120);
								v122 = orr_r(v99, v121);
								v123 = bic_r(v109, v122);
								v124 = any(&v123);
								if v124 {
									'b18: {
										v129 = add64(a1, cat_w(add_r(v113, splat(24u32 as u32)), R([vdupq_n_u32(0); 1])));
										v130 = lda_u32(v129, v123);
										v131 = ceq_r(v130, splat(4294967295u32 as u32));
										v132 = v131;
										v133 = bic_r(v123, v132);
										v134 = any(&v133);
										if v134 {
											v143 = lda_u32(add64(a1, cat_w(add_r(v113, splat(12u32 as u32)), R([vdupq_n_u32(0); 1]))), v133);
											v146 = bsl_r(v133, cne_r(and_r(v143, splat(255u32 as u32)), splat(255u32 as u32)), v131);
											v149 = v146;
											break 'b18;
										} else {
											v149 = v131;
											break 'b18;
										}
									}
									'b23: {
										v150 = v149;
										v151 = bic_r(v123, v150);
										v152 = any(&v151);
										if v152 {
											v154 = lda_u32(v115, v151);
											v156 = bsl_r(v151, ceq_r(v154, splat(7u32 as u32)), v149);
											v159 = v156;
											break 'b23;
										} else {
											v159 = v149;
											break 'b23;
										}
									}
									v160 = v159;
									v161 = and_r(v123, v160);
									v162 = bic_r(v123, v161);
									v163 = any(&v162);
									if v163 {
										'b28: {
											v168 = lda_u32(add64(a1, cat_w(add_r(v113, splat(4u32 as u32)), R([vdupq_n_u32(0); 1]))), v162);
											v169 = ie60b68e2575bb58b(Cx { fp: cx.fp.wrapping_add(29184), ..cx }, v162, a2, v168);
											v170 = ceq_r(v169, splat(4294967295u32 as u32));
											v171 = v170;
											v172 = bic_r(v162, v171);
											v173 = any(&v172);
											if v173 {
												v182 = lda_u32(add64(a2, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(8u32 as u32), v169), splat(4u32 as u32)))), R([vdupq_n_u32(0); 1]))), v172);
												v184 = bsl_r(v172, ceq_r(v182, splat(4294967295u32 as u32)), v170);
												v187 = v184;
												break 'b28;
											} else {
												v187 = v170;
												break 'b28;
											}
										}
										'b31: {
											v188 = v187;
											v189 = bic_r(v162, v188);
											v190 = any(&v189);
											if v190 {
												v198 = lda_u32(add64(a2, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(8u32 as u32), v169), splat(4u32 as u32)))), R([vdupq_n_u32(0); 1]))), v189);
												v200 = lda_u32(add64(a2, splat64(324u64 as u64)), v189);
												v206 = lda_u32(add64(a2, cat_w(add_r(add_r(v200, mul_r(splat(128u32 as u32), v198)), splat(8u32 as u32)), R([vdupq_n_u32(0); 1]))), v189);
												v209 = bsl_r(v189, ceq_r(cne_r(v206, splat(0u32 as u32)), R([vdupq_n_u32(0); 1])), v187);
												v212 = v209;
												break 'b31;
											} else {
												v212 = v187;
												break 'b31;
											}
										}
										v213 = v212;
										v214 = and_r(v162, v213);
										v215 = orr_r(v161, v214);
										v216 = bic_r(v162, v122);
										v217 = bic_r(v216, v215);
										v218 = any(&v217);
										if v218 {
											'b36: {
												v220 = lda_u32(v129, v217);
												v221 = add_r(splat(4u32 as u32), v220);
												v222 = lda_u32(v57, v217);
												v229 = lda_u32(add64(a4, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(v222, a5), v221))), R([vdupq_n_u32(0); 1]))), v217);
												v232 = add64(a1, cat_w(add_r(v113, splat(12u32 as u32)), R([vdupq_n_u32(0); 1])));
												v233 = lda_u32(v232, v217);
												v237 = ceq_r(and_r(R(core::array::from_fn(|r| vshlq_u32(v233.0[r], vdupq_n_s32(-(((8u32 as u32) % 32) as i32))))), splat(255u32 as u32)), splat(2u32 as u32));
												v238 = and_r(v217, v237);
												v239 = bic_r(v217, v237);
												v240 = any(&v238);
												if v240 {
													v243 = ib9ff90ecd59a6e97(Cx { fp: cx.fp.wrapping_add(29184), ..cx }, v238, a2, a3, v169);
													v246 = v243;
													break 'b36;
												} else {
													v246 = splat(v17 as u32);
													break 'b36;
												}
											}
											'b39: {
												v247 = bsl_r(v239, splat(4294967295u32 as u32), v246);
												v248 = ceq_r(v247, splat(4294967295u32 as u32));
												v251 = and_r(v248, cne_r(and_r(v229, splat(2147483648u32 as u32)), splat(0u32 as u32)));
												v252 = v251;
												v253 = and_r(v217, v252);
												v254 = any(&v253);
												if v254 {
													v256 = iec458e9151cd08c6(Cx { fp: cx.fp.wrapping_add(29184), ..cx }, v253, a2, a3, v169);
													v258 = bsl_r(v253, cne_r(v256, splat(4294967295u32 as u32)), v251);
													v261 = v258;
													break 'b39;
												} else {
													v261 = v251;
													break 'b39;
												}
											}
											'b42: {
												v262 = v261;
												v263 = and_r(v217, v262);
												v264 = bic_r(v217, v262);
												v265 = any(&v263);
												if v265 {
													v267 = iec458e9151cd08c6(Cx { fp: cx.fp.wrapping_add(29184), ..cx }, v263, a2, a3, v169);
													v268 = iec458e9151cd08c6(Cx { fp: cx.fp.wrapping_add(29184), ..cx }, v263, a2, a3, v169);
													v269 = lda_u64(a3, v263);
													v271 = lda_u32(add64(a3, splat64(24u64 as u64)), v263);
													v276 = lda_u32(add64(v269, mul64(cat_w(add_r(v271, v268), R([vdupq_n_u32(0); 1])), splat64(4u64 as u64))), v263);
													v277 = i724a0b838c21070b(Cx { fp: cx.fp.wrapping_add(37376), ..cx }, v263, a0, v276);
													v279 = lda_u32(add64(v277, splat64(344u64 as u64)), v263);
													v281 = if164e9b0e1239784(Cx { fp: cx.fp.wrapping_add(29184), ..cx }, v263, a0, a3, v267, v229, sub_r(v279, splat(1u32 as u32)));
													v282 = bsl_w(v263, v281, v100);
													v285 = v282;
													break 'b42;
												} else {
													v285 = v100;
													break 'b42;
												}
											}
											'b47: {
												v286 = any(&v264);
												if v286 {
													'b48: {
														v289 = cne_r(v247, splat(4294967295u32 as u32));
														v290 = and_r(v264, v289);
														v291 = bic_r(v264, v289);
														v292 = any(&v290);
														if v292 {
															v301 = lda_u64(a3, v290);
															v303 = lda_u32(add64(a3, splat64(24u64 as u64)), v290);
															v308 = lda_u32(add64(v301, mul64(cat_w(add_r(v303, v247), R([vdupq_n_u32(0); 1])), splat64(4u64 as u64))), v290);
															v309 = i724a0b838c21070b(Cx { fp: cx.fp.wrapping_add(37376), ..cx }, v290, a0, v308);
															v311 = lda_u32(add64(v309, splat64(344u64 as u64)), v290);
															v313 = ia8bfa33379e58fa8(Cx { fp: cx.fp.wrapping_add(29184), ..cx }, v290, v309, v229, sub_r(v311, splat(1u32 as u32)));
															v314 = bsl_w(v290, v313, v285);
															v317 = v314;
															break 'b48;
														} else {
															v317 = v285;
															break 'b48;
														}
													}
													v318 = any(&v291);
													if v318 {
														v320 = lda_u32(v232, v291);
														v322 = and_r(R(core::array::from_fn(|r| vshlq_u32(v320.0[r], vdupq_n_s32(-(((8u32 as u32) % 32) as i32))))), splat(255u32 as u32));
														v323 = lda_u32(v57, v291);
														v330 = lda_u32(add64(a4, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(v323, a5), splat(2u32 as u32)))), R([vdupq_n_u32(0); 1]))), v291);
														v332 = i52d1e92cd3421eb6(Cx { fp: cx.fp.wrapping_add(29184), ..cx }, v291, v77, v169, v322, v330);
														v339 = lda_u32(add64(a2, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(8u32 as u32), v169), splat(1u32 as u32)))), R([vdupq_n_u32(0); 1]))), v291);
														v341 = i6481f0ce2e8791e9(Cx { fp: cx.fp.wrapping_add(29184), ..cx }, v291, a0, v332, v229, sub_r(v339, splat(1u32 as u32)));
														v342 = bsl_w(v291, v341, v317);
														v295 = v342;
														break 'b47;
													} else {
														v295 = v317;
														break 'b47;
													}
												} else {
													v295 = v285;
													break 'b47;
												}
											}
											v297 = lt64s(v101, v295);
											v298 = and_r(v217, v297);
											v299 = bsl_w(v298, v295, v101);
											(v137, v138) = (v295, v299);
											break 'b17;
										} else {
											(v137, v138) = (v100, v101);
											break 'b17;
										}
									} else {
										(v137, v138) = (v100, v101);
										break 'b17;
									}
								} else {
									(v137, v138) = (v100, v101);
									break 'b17;
								}
							}
							if v124 {
								v346 = bsl_r(v123, add_r(v98, splat(1u32 as u32)), v98);
								(v97, v98, v99, v100, v101) = (v123, v346, v122, v137, v138);
								continue 'l7;
							} else {
								v104 = v138;
								break 'b12;
							}
						} else {
							v104 = v101;
							break 'b12;
						}
					} else {
						v104 = v101;
						break 'b12;
					}
				}
				v105 = add64(v104, splat64((1i64 as i64) as u64));
				v85 = v105;
				break 'b5;
			}
		} else {
			v83 = i16a26274b028ef93(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v5, v31, v35, v40, v45, v50, a5);
			v85 = v83;
			break 'b5;
		}
	}
	return v85;
}

/// `wave_filter_scan_items`'s chunk of every lane.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn idc76e091a51f28f0(cx: Cx) {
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
	i8a90539a7f9947be(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64);
	return;
}

/// `clif_f16_number`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn idc93e360491206e9(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: R<1>) -> R<1> {
	let mut v2: R<1>;
	let mut v14: R<1>;
	let mut v16: R<2>;
	let mut v17: R<1>;
	let mut v22: u32;
	let mut v24: R<1>;
	let mut v25: R<1>;
	let mut v26: R<1>;
	let mut v27: bool;
	let mut v29: R<2>;
	let mut v30: R<1>;
	let mut v31: R<1>;
	let mut v36: u32;
	let mut v40: R<1>;
	let mut v43: R<1>;
	'b3: {
		v2 = k;
		v14 = i41270c76119fd6b6(Cx { fp: cx.fp.wrapping_add(2560), ..cx }, v2, a0, a1, a2, 0u32, R(core::array::from_fn(|r| vshlq_u32(a3.0[r], vdupq_n_s32(-(((10u32 as u32) % 32) as i32))))));
		v16 = i8f193332f0a24b37(Cx { fp: cx.fp.wrapping_add(4608), ..cx }, v2, a0, v14, and_r(a3, splat(1023u32 as u32)), 1u32);
		v17 = lo::<1, 2>(v16);
		v22 = (((a1.wrapping_add((((76u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
		v24 = clt_r(v17, splat(v22 as u32));
		v25 = and_r(v2, v24);
		v26 = bic_r(v2, v25);
		v27 = any(&v26);
		if v27 {
			v29 = i61486d9bad21b74d(Cx { fp: cx.fp.wrapping_add(2560), ..cx }, v26, a0, a1, a2, 0u32, a3);
			v30 = lo::<1, 2>(v29);
			v31 = sub_r(v17, splat(v22 as u32));
			v36 = (((a1.wrapping_add((((80u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v40 = bsl_r(v26, add_r(add_r(splat(v22 as u32), mul_r(v31, splat(v36 as u32))), v30), v17);
			v43 = v40;
			break 'b3;
		} else {
			v43 = v17;
			break 'b3;
		}
	}
	return v43;
}

/// `consolidate_encruns_items`'s chunk of every lane.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn idcae2e82d9b3de09(cx: Cx) {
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
	i58a9fbc6a537edbe(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64);
	return;
}

/// `wv_of_stratum`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn idd0228e56226f6a4(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: R<1>) -> R<1> {
	let mut v2: R<1>;
	let mut v10: u32;
	let mut v11: bool;
	let mut v27: R<1>;
	let mut v15: u32;
	let mut v17: R<1>;
	let mut v20: R<1>;
	let mut v21: R<1>;
	let mut v24: R<1>;
	let mut v25: R<1>;
	'b3: {
		v2 = k;
		v10 = (((a1.wrapping_add(328u64) as u64)) as *const u32).read_unaligned();
		v11 = (v10 == 4294967295u32);
		if v11 {
			v27 = splat(if v11 { u32::MAX } else { 0 });
			break 'b3;
		} else {
			v15 = (((a0.wrapping_add(488u64) as u64)) as *const u32).read_unaligned();
			v17 = add_r(splat(v15 as u32), mul_r(splat(4u32 as u32), a2));
			v20 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v2, v17), 1);
			v21 = add_r(v20, splat(12u32 as u32));
			v24 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v2, v21), 1);
			v25 = ceq_r(v24, splat(v10 as u32));
			v27 = v25;
			break 'b3;
		}
	}
	return v27;
}

