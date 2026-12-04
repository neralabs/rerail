//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use core::arch::aarch64::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::neon::w8::*;
use super::shared::*;

/// `ch_lower`, called.
pub(super) unsafe fn i4f910d3f70d60a92(cx: Cx, k: R<2>, a0: R<4>, a1: R<4>, a2: R<2>, a3: R<2>, a4: R<2>, a5: R<4>, a6: R<2>, a7: bool) -> R<2> {
	let mut v24: R<2>;
	let mut v35: u32;
	let mut v41: i64;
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
	let mut v71: R<2>;
	let mut v73: R<2>;
	let mut v74: R<2>;
	let mut v75: R<2>;
	let mut v76: bool;
	let mut v78: R<2>;
	let mut v80: R<2>;
	let mut v82: R<4>;
	let mut v83: R<2>;
	let mut v84: R<4>;
	let mut v85: R<2>;
	let mut v86: R<4>;
	let mut v87: R<2>;
	let mut v88: R<4>;
	let mut v89: R<2>;
	let mut v91: R<2>;
	let mut v92: R<4>;
	let mut v94: R<2>;
	let mut v95: R<4>;
	let mut v96: R<2>;
	let mut v99: R<2>;
	let mut v100: R<2>;
	let mut v101: R<4>;
	let mut v102: R<4>;
	let mut v103: R<2>;
	let mut v104: R<2>;
	let mut v105: R<2>;
	let mut v106: R<2>;
	let mut v107: R<2>;
	let mut v108: bool;
	let mut v185: R<2>;
	let mut v186: R<2>;
	let mut v187: bool;
	let mut v110: R<2>;
	let mut v111: R<2>;
	let mut v112: R<2>;
	let mut v113: R<2>;
	let mut v190: R<4>;
	let mut v191: R<2>;
	let mut v192: R<4>;
	let mut v193: R<4>;
	let mut v194: R<2>;
	let mut v195: R<4>;
	let mut v196: R<4>;
	let mut v197: R<2>;
	let mut v198: R<2>;
	let mut v199: R<4>;
	let mut v201: R<2>;
	let mut v202: R<2>;
	let mut v204: R<2>;
	let mut v205: R<2>;
	let mut v208: R<2>;
	let mut v209: R<2>;
	let mut v210: R<2>;
	let mut v211: R<2>;
	let mut v213: R<2>;
	let mut v214: R<2>;
	let mut v215: bool;
	let mut v114: R<2>;
	let mut v117: R<2>;
	let mut v118: i64;
	let mut v119: R<2>;
	let mut v122: R<4>;
	let mut v127: R<4>;
	let mut v132: R<4>;
	let mut v133: R<2>;
	let mut v137: R<4>;
	let mut v138: R<2>;
	let mut v146: R<4>;
	let mut v147: R<2>;
	let mut v148: R<2>;
	let mut v149: R<2>;
	let mut v150: R<2>;
	let mut v156: R<4>;
	let mut v157: R<2>;
	let mut v163: R<4>;
	let mut v181: R<2>;
	let mut v182: bool;
	let mut v218: R<2>;
	let mut v219: R<2>;
	let mut v260: R<2>;
	let mut v261: R<2>;
	let mut v262: R<2>;
	let mut v263: R<2>;
	let mut v264: R<2>;
	let mut v252: R<2>;
	let mut v253: R<2>;
	let mut v254: R<2>;
	let mut v255: R<2>;
	let mut v256: R<2>;
	let mut v265: bool;
	let mut v257: R<2>;
	let mut v258: bool;
	let mut v274: R<2>;
	let mut v275: R<2>;
	let mut v276: bool;
	let mut v267: R<2>;
	let mut v268: R<2>;
	let mut v269: R<2>;
	let mut v403: R<2>;
	let mut v404: R<2>;
	let mut v405: R<4>;
	let mut v406: R<2>;
	let mut v407: R<2>;
	let mut v408: R<2>;
	let mut v409: R<2>;
	let mut v410: R<2>;
	let mut v411: R<2>;
	let mut v412: R<2>;
	let mut v279: R<2>;
	let mut v281: R<2>;
	let mut v282: R<2>;
	let mut v283: R<2>;
	let mut v284: R<2>;
	let mut v285: R<2>;
	let mut v286: bool;
	let mut v270: R<2>;
	let mut v271: bool;
	let mut v413: bool;
	let mut v289: R<4>;
	let mut v290: R<4>;
	let mut v291: R<2>;
	let mut v293: R<2>;
	let mut v297: R<4>;
	let mut v300: R<2>;
	let mut v301: R<2>;
	let mut v302: R<2>;
	let mut v303: bool;
	let mut v306: R<2>;
	let mut v307: R<2>;
	let mut v308: R<2>;
	let mut v396: R<2>;
	let mut v397: R<2>;
	let mut v398: R<2>;
	let mut v423: R<2>;
	let mut v424: R<2>;
	let mut v425: bool;
	let mut v415: R<2>;
	let mut v416: R<2>;
	let mut v417: R<2>;
	let mut v418: R<2>;
	let mut v312: R<4>;
	let mut v313: R<2>;
	let mut v315: R<2>;
	let mut v316: R<2>;
	let mut v317: R<2>;
	let mut v318: R<2>;
	let mut v324: R<2>;
	let mut v325: R<2>;
	let mut v326: bool;
	let mut v329: R<2>;
	let mut v330: R<2>;
	let mut v309: R<2>;
	let mut v310: bool;
	let mut v428: R<2>;
	let mut v429: R<2>;
	let mut v430: R<2>;
	let mut v431: R<2>;
	let mut v432: R<2>;
	let mut v433: R<2>;
	let mut v434: R<2>;
	let mut v435: bool;
	let mut v419: R<2>;
	let mut v420: bool;
	let mut v347: R<2>;
	let mut v332: R<2>;
	let mut v333: R<2>;
	let mut v334: R<2>;
	let mut v335: R<2>;
	let mut v336: R<2>;
	let mut v338: R<2>;
	let mut v339: R<2>;
	let mut v340: R<2>;
	let mut v341: R<2>;
	let mut v342: R<2>;
	let mut v343: bool;
	let mut v386: R<2>;
	let mut v440: R<2>;
	let mut v475: R<2>;
	let mut v476: R<2>;
	let mut v477: R<2>;
	let mut v443: R<2>;
	let mut v1190: R<2>;
	let mut v1191: bool;
	let mut v350: R<2>;
	let mut v353: R<2>;
	let mut v354: R<2>;
	let mut v357: R<2>;
	let mut v369: R<4>;
	let mut v370: R<4>;
	let mut v377: R<4>;
	let mut v378: R<4>;
	let mut v478: bool;
	let mut v447: R<4>;
	let mut v448: R<2>;
	let mut v449: R<4>;
	let mut v450: R<4>;
	let mut v451: R<2>;
	let mut v452: R<4>;
	let mut v454: R<2>;
	let mut v455: R<4>;
	let mut v456: R<2>;
	let mut v457: R<4>;
	let mut v458: R<2>;
	let mut v459: R<4>;
	let mut v460: R<4>;
	let mut v461: R<2>;
	let mut v462: R<2>;
	let mut v463: R<2>;
	let mut v465: R<2>;
	let mut v466: R<2>;
	let mut v467: R<2>;
	let mut v469: R<2>;
	let mut v470: R<2>;
	let mut v473: R<2>;
	let mut v621: R<2>;
	let mut v622: R<2>;
	let mut v623: R<2>;
	let mut v624: R<2>;
	let mut v625: R<2>;
	let mut v626: R<2>;
	let mut v627: R<2>;
	let mut v1242: R<2>;
	let mut v1243: R<2>;
	let mut v1246: R<2>;
	let mut v1247: R<2>;
	let mut v484: R<2>;
	let mut v488: R<2>;
	let mut v489: R<2>;
	let mut v490: bool;
	let mut v480: R<2>;
	let mut v628: bool;
	let mut v1248: R<2>;
	let mut v1249: bool;
	let mut v496: R<2>;
	let mut v497: R<2>;
	let mut v498: R<2>;
	let mut v499: bool;
	let mut v481: R<2>;
	let mut v482: R<2>;
	let mut v518: R<2>;
	let mut v519: R<2>;
	let mut v520: R<2>;
	let mut v639: R<2>;
	let mut v640: R<2>;
	let mut v641: bool;
	let mut v630: R<2>;
	let mut v631: R<2>;
	let mut v632: R<2>;
	let mut v633: R<2>;
	let mut v634: R<2>;
	let mut v1294: R<2>;
	let mut v1295: R<2>;
	let mut v1296: R<2>;
	let mut v1297: R<2>;
	let mut v1298: R<2>;
	let mut v502: R<2>;
	let mut v503: R<2>;
	let mut v504: R<2>;
	let mut v507: R<2>;
	let mut v521: bool;
	let mut v644: R<4>;
	let mut v645: R<2>;
	let mut v647: R<2>;
	let mut v648: R<2>;
	let mut v649: R<2>;
	let mut v650: R<2>;
	let mut v651: R<2>;
	let mut v652: bool;
	let mut v635: R<2>;
	let mut v636: bool;
	let mut v1299: bool;
	let mut v508: R<2>;
	let mut v509: R<2>;
	let mut v510: R<2>;
	let mut v511: R<2>;
	let mut v512: bool;
	let mut v532: R<2>;
	let mut v535: R<2>;
	let mut v536: R<2>;
	let mut v537: bool;
	let mut v523: R<2>;
	let mut v655: R<4>;
	let mut v656: R<4>;
	let mut v657: R<2>;
	let mut v659: R<2>;
	let mut v660: R<2>;
	let mut v661: R<2>;
	let mut v662: R<2>;
	let mut v663: R<2>;
	let mut v664: bool;
	let mut v667: R<2>;
	let mut v668: R<2>;
	let mut v669: R<2>;
	let mut v670: R<2>;
	let mut v699: R<2>;
	let mut v700: R<2>;
	let mut v701: bool;
	let mut v704: R<2>;
	let mut v705: R<2>;
	let mut v706: R<2>;
	let mut v707: R<2>;
	let mut v708: R<2>;
	let mut v709: R<2>;
	let mut v710: R<2>;
	let mut v1308: R<2>;
	let mut v1309: R<2>;
	let mut v1310: bool;
	let mut v1301: R<2>;
	let mut v1302: R<2>;
	let mut v1303: R<2>;
	let mut v515: R<2>;
	let mut v544: R<2>;
	let mut v545: R<2>;
	let mut v546: R<2>;
	let mut v547: R<2>;
	let mut v548: bool;
	let mut v525: R<2>;
	let mut v528: R<2>;
	let mut v529: R<2>;
	let mut v530: bool;
	let mut v674: R<2>;
	let mut v675: R<2>;
	let mut v676: R<2>;
	let mut v677: bool;
	let mut v671: R<2>;
	let mut v672: bool;
	let mut v714: R<2>;
	let mut v715: R<2>;
	let mut v718: R<2>;
	let mut v711: R<2>;
	let mut v712: bool;
	let mut v1313: R<2>;
	let mut v1315: R<2>;
	let mut v1316: R<2>;
	let mut v1317: R<2>;
	let mut v1318: R<2>;
	let mut v1319: R<2>;
	let mut v1320: bool;
	let mut v1304: R<2>;
	let mut v1305: bool;
	let mut v552: R<2>;
	let mut v555: R<4>;
	let mut v556: R<2>;
	let mut v557: R<2>;
	let mut v558: R<4>;
	let mut v559: R<2>;
	let mut v562: R<2>;
	let mut v563: R<2>;
	let mut v564: bool;
	let mut v680: R<4>;
	let mut v681: R<2>;
	let mut v683: R<2>;
	let mut v686: R<2>;
	let mut v696: R<2>;
	let mut v719: R<2>;
	let mut v720: bool;
	let mut v1187: R<2>;
	let mut v1323: R<4>;
	let mut v1324: R<4>;
	let mut v1325: R<2>;
	let mut v1326: R<2>;
	let mut v1328: R<2>;
	let mut v1330: R<2>;
	let mut v1331: R<2>;
	let mut v1332: R<2>;
	let mut v1333: bool;
	let mut v1336: R<2>;
	let mut v1337: R<2>;
	let mut v1338: R<2>;
	let mut v1423: R<2>;
	let mut v567: R<2>;
	let mut v570: R<2>;
	let mut v571: R<2>;
	let mut v572: R<2>;
	let mut v687: R<2>;
	let mut v688: R<2>;
	let mut v689: R<2>;
	let mut v691: R<2>;
	let mut v692: R<2>;
	let mut v693: R<2>;
	let mut v729: R<2>;
	let mut v730: R<2>;
	let mut v731: R<2>;
	let mut v724: R<2>;
	let mut v725: R<2>;
	let mut v726: R<2>;
	let mut v727: R<2>;
	let mut v1342: R<4>;
	let mut v1343: R<2>;
	let mut v1345: R<2>;
	let mut v1346: R<2>;
	let mut v1347: R<2>;
	let mut v1348: R<2>;
	let mut v1349: R<2>;
	let mut v1350: R<2>;
	let mut v1356: R<2>;
	let mut v1357: R<2>;
	let mut v1360: R<2>;
	let mut v1361: R<2>;
	let mut v1362: R<2>;
	let mut v1363: R<2>;
	let mut v1339: R<2>;
	let mut v1340: bool;
	let mut v573: bool;
	let mut v732: bool;
	let mut v1365: R<2>;
	let mut v1366: R<2>;
	let mut v1367: R<2>;
	let mut v1368: R<2>;
	let mut v1369: R<2>;
	let mut v1371: R<2>;
	let mut v1372: R<2>;
	let mut v1373: R<2>;
	let mut v1374: R<2>;
	let mut v1375: R<2>;
	let mut v1376: bool;
	let mut v1413: R<2>;
	let mut v575: R<2>;
	let mut v578: R<2>;
	let mut v579: R<2>;
	let mut v580: bool;
	let mut v751: R<2>;
	let mut v754: R<2>;
	let mut v755: R<2>;
	let mut v756: bool;
	let mut v734: R<2>;
	let mut v790: R<2>;
	let mut v791: R<2>;
	let mut v792: R<2>;
	let mut v795: R<2>;
	let mut v796: R<2>;
	let mut v797: R<2>;
	let mut v798: R<2>;
	let mut v799: R<2>;
	let mut v800: R<2>;
	let mut v802: R<2>;
	let mut v804: R<2>;
	let mut v805: R<2>;
	let mut v807: R<2>;
	let mut v808: R<2>;
	let mut v809: bool;
	let mut v812: R<2>;
	let mut v813: R<2>;
	let mut v814: R<2>;
	let mut v815: R<2>;
	let mut v816: R<2>;
	let mut v1380: R<2>;
	let mut v1396: R<4>;
	let mut v1397: R<4>;
	let mut v1404: R<4>;
	let mut v1405: R<4>;
	let mut v586: R<2>;
	let mut v587: R<2>;
	let mut v588: R<2>;
	let mut v589: R<2>;
	let mut v590: R<2>;
	let mut v591: R<2>;
	let mut v592: bool;
	let mut v763: R<4>;
	let mut v764: R<2>;
	let mut v766: R<2>;
	let mut v767: R<2>;
	let mut v768: R<2>;
	let mut v769: bool;
	let mut v735: R<2>;
	let mut v737: R<2>;
	let mut v738: R<2>;
	let mut v739: R<2>;
	let mut v740: R<2>;
	let mut v741: R<2>;
	let mut v743: R<2>;
	let mut v744: R<2>;
	let mut v745: R<2>;
	let mut v746: R<2>;
	let mut v747: R<2>;
	let mut v748: R<2>;
	let mut v749: R<2>;
	let mut v820: R<2>;
	let mut v823: R<2>;
	let mut v824: R<2>;
	let mut v825: R<2>;
	let mut v826: bool;
	let mut v817: R<2>;
	let mut v818: bool;
	let mut v595: R<2>;
	let mut v596: R<2>;
	let mut v597: R<4>;
	let mut v600: R<4>;
	let mut v772: R<2>;
	let mut v775: R<2>;
	let mut v778: R<2>;
	let mut v829: R<2>;
	let mut v830: R<2>;
	let mut v831: bool;
	let mut v834: R<2>;
	let mut v864: R<2>;
	let mut v867: R<2>;
	let mut v868: R<2>;
	let mut v869: bool;
	let mut v601: R<4>;
	let mut v606: R<2>;
	let mut v608: R<2>;
	let mut v611: R<2>;
	let mut v612: R<2>;
	let mut v613: R<2>;
	let mut v614: R<2>;
	let mut v615: bool;
	let mut v779: R<2>;
	let mut v780: R<2>;
	let mut v781: R<2>;
	let mut v782: R<2>;
	let mut v783: bool;
	let mut v848: R<2>;
	let mut v849: R<2>;
	let mut v850: R<2>;
	let mut v851: bool;
	let mut v854: R<2>;
	let mut v837: R<2>;
	let mut v838: R<2>;
	let mut v839: R<2>;
	let mut v840: R<2>;
	let mut v843: R<2>;
	let mut v844: R<2>;
	let mut v846: R<2>;
	let mut v873: R<2>;
	let mut v874: R<2>;
	let mut v875: bool;
	let mut v878: R<2>;
	let mut v879: R<2>;
	let mut v880: R<2>;
	let mut v618: R<2>;
	let mut v786: R<2>;
	let mut v857: R<2>;
	let mut v858: R<2>;
	let mut v861: R<2>;
	let mut v855: R<2>;
	let mut v932: R<2>;
	let mut v933: R<2>;
	let mut v935: R<2>;
	let mut v936: R<2>;
	let mut v938: R<2>;
	let mut v939: R<2>;
	let mut v943: R<2>;
	let mut v946: R<2>;
	let mut v890: R<4>;
	let mut v903: R<4>;
	let mut v905: R<2>;
	let mut v913: R<4>;
	let mut v914: R<4>;
	let mut v921: R<4>;
	let mut v1041: R<2>;
	let mut v1042: R<2>;
	let mut v1043: R<2>;
	let mut v862: R<2>;
	let mut v948: R<2>;
	let mut v949: R<2>;
	let mut v950: bool;
	let mut v1044: bool;
	let mut v952: R<4>;
	let mut v953: R<2>;
	let mut v954: R<2>;
	let mut v955: R<2>;
	let mut v956: R<2>;
	let mut v957: bool;
	let mut v960: R<2>;
	let mut v1063: R<2>;
	let mut v1064: R<2>;
	let mut v1065: bool;
	let mut v1046: R<2>;
	let mut v967: R<4>;
	let mut v968: R<4>;
	let mut v969: R<2>;
	let mut v971: R<2>;
	let mut v974: R<2>;
	let mut v962: R<2>;
	let mut v963: R<2>;
	let mut v964: R<2>;
	let mut v965: bool;
	let mut v1068: R<4>;
	let mut v1069: R<2>;
	let mut v1070: R<4>;
	let mut v1071: R<4>;
	let mut v1072: R<2>;
	let mut v1073: R<2>;
	let mut v1075: R<2>;
	let mut v1079: R<4>;
	let mut v1082: R<2>;
	let mut v1083: R<2>;
	let mut v1084: bool;
	let mut v1056: R<2>;
	let mut v1058: R<2>;
	let mut v1059: R<2>;
	let mut v1060: R<2>;
	let mut v975: R<2>;
	let mut v976: R<2>;
	let mut v977: bool;
	let mut v1026: R<2>;
	let mut v1029: R<2>;
	let mut v1087: R<4>;
	let mut v1088: R<2>;
	let mut v1089: R<2>;
	let mut v1092: R<2>;
	let mut v1093: R<2>;
	let mut v1094: R<2>;
	let mut v1095: R<2>;
	let mut v1100: R<4>;
	let mut v1101: R<2>;
	let mut v1102: R<2>;
	let mut v1103: bool;
	let mut v1106: R<2>;
	let mut v1107: R<2>;
	let mut v979: R<4>;
	let mut v980: R<4>;
	let mut v981: R<2>;
	let mut v983: R<2>;
	let mut v984: R<2>;
	let mut v985: bool;
	let mut v1034: R<2>;
	let mut v1035: R<2>;
	let mut v1036: R<2>;
	let mut v1037: R<2>;
	let mut v1039: R<2>;
	let mut v1146: R<2>;
	let mut v1147: R<2>;
	let mut v1148: R<2>;
	let mut v1149: R<2>;
	let mut v1150: R<2>;
	let mut v1151: R<2>;
	let mut v1152: bool;
	let mut v1108: R<2>;
	let mut v1110: R<2>;
	let mut v1113: R<2>;
	let mut v1114: R<2>;
	let mut v1117: R<2>;
	let mut v1129: R<4>;
	let mut v1130: R<4>;
	let mut v1137: R<4>;
	let mut v1138: R<4>;
	let mut v1143: R<2>;
	let mut v1144: bool;
	let mut v993: R<2>;
	let mut v995: R<2>;
	let mut v996: R<2>;
	let mut v997: R<2>;
	let mut v998: R<2>;
	let mut v999: bool;
	let mut v1156: R<2>;
	let mut v1159: R<2>;
	let mut v1160: R<2>;
	let mut v1161: R<2>;
	let mut v1162: bool;
	let mut v1183: R<2>;
	let mut v1003: R<2>;
	let mut v1005: R<2>;
	let mut v1006: R<2>;
	let mut v1008: R<2>;
	let mut v1009: R<2>;
	let mut v1011: R<2>;
	let mut v1012: R<2>;
	let mut v1017: R<2>;
	let mut v1020: R<2>;
	let mut v1165: R<2>;
	let mut v1168: R<2>;
	let mut v1021: R<2>;
	let mut v1022: R<2>;
	let mut v1023: R<2>;
	let mut v1169: bool;
	let mut v1172: R<2>;
	let mut v1173: R<2>;
	let mut v1176: R<2>;
	let mut v1179: R<2>;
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
			v71 = i0920277d3ab81220(Cx { fp: cx.fp.wrapping_add(19968), ..cx }, v24, a0, a2);
			v73 = ceq_r(v71, splat(4294967295u32 as u32));
			v74 = and_r(v24, v73);
			v75 = bic_r(v24, v74);
			v76 = any(&v75);
			if v76 {
				v82 = add64(a0, splat64(176u64 as u64));
				v83 = lda_u32(v82, v75);
				v84 = ieac200485bc359ba(Cx { fp: cx.fp.wrapping_add(19968), ..cx }, v75, a0, v83, a2, splat(0u32 as u32));
				v85 = lda_u32(v82, v75);
				v86 = ieac200485bc359ba(Cx { fp: cx.fp.wrapping_add(19968), ..cx }, v75, a0, v85, a2, splat(1u32 as u32));
				v87 = lda_u32(v82, v75);
				v88 = ieac200485bc359ba(Cx { fp: cx.fp.wrapping_add(19968), ..cx }, v75, a0, v87, a2, splat(2u32 as u32));
				v89 = i157176af834fbfa5(Cx { fp: cx.fp.wrapping_add(19968), ..cx }, v75, a0, a1, v84, v86);
				v91 = lda_u32(add64(a1, splat64(424u64 as u64)), v75);
				v92 = cat_w(v91, R([vdupq_n_u32(0); 2]));
				v94 = lda_u32(add64(a1, splat64(420u64 as u64)), v75);
				v95 = cat_w(v94, R([vdupq_n_u32(0); 2]));
				v96 = ib8acab0a60fd331a(Cx { fp: cx.fp.wrapping_add(19968), ..cx }, v75, a0, v84, v86, splat(if true { u32::MAX } else { 0 }), splat64((0i64 as i64) as u64), splat64((0i64 as i64) as u64));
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
								v192 = ieac200485bc359ba(Cx { fp: cx.fp.wrapping_add(27648), ..cx }, v186, a0, v191, v100, splat(2u32 as u32));
								v193 = bsl_w(v186, v192, v101);
								v194 = lda_u32(v190, v186);
								v195 = ieac200485bc359ba(Cx { fp: cx.fp.wrapping_add(27648), ..cx }, v186, a0, v194, v100, splat(3u32 as u32));
								v196 = bsl_w(v186, v195, v102);
								v197 = bsl_r(v186, splat(if false { u32::MAX } else { 0 }), v103);
								v198 = lda_u32(v190, v186);
								v199 = ieac200485bc359ba(Cx { fp: cx.fp.wrapping_add(19968), ..cx }, v186, a0, v198, v100, splat(4u32 as u32));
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
									v218 = ib8acab0a60fd331a(Cx { fp: cx.fp.wrapping_add(19968), ..cx }, v214, a0, v84, v86, v197, v193, v196);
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
						v114 = ceq_r(v89, R([vdupq_n_u32(0); 2]));
						v117 = and_r(v114, ceq_r(a3, add_r(v110, splat(1u32 as u32))));
						v118 = ((-1i64 as i32) as i64);
						v119 = i1bf3085c58c07c45(Cx { fp: cx.fp.wrapping_add(19968), ..cx }, v75, a0, v84, v86, splat64(v118 as u64), splat64(v118 as u64));
						v122 = add64(a1, cat_w(add_r(a4, splat(0u32 as u32)), R([vdupq_n_u32(0); 2])));
						sta_u32(v122, v75, (lo::<2, 4>(v84)));
						v127 = add64(a1, cat_w(add_r(a4, splat(4u32 as u32)), R([vdupq_n_u32(0); 2])));
						sta_u32(v127, v75, (lo::<2, 4>(v86)));
						v132 = add64(a1, cat_w(add_r(a4, splat(8u32 as u32)), R([vdupq_n_u32(0); 2])));
						v133 = lo::<2, 4>(v88);
						sta_u32(v132, v75, v133);
						v137 = add64(a1, cat_w(add_r(a4, splat(12u32 as u32)), R([vdupq_n_u32(0); 2])));
						v138 = i72f58aa3f8fffe44(Cx { fp: cx.fp.wrapping_add(19968), ..cx }, v75, a0, v84);
						sta_u32(v137, v75, v138);
						sta_u32(add64(a1, cat_w(add_r(a4, splat(16u32 as u32)), R([vdupq_n_u32(0); 2]))), v75, v111);
						v146 = add64(a1, cat_w(add_r(a4, splat(20u32 as u32)), R([vdupq_n_u32(0); 2])));
						v147 = v89;
						v148 = bic_r(v75, v147);
						v149 = v117;
						v150 = bic_r(v148, v149);
						sta_u32(v146, v75, bsl_r(v148, bsl_r(v150, splat(1u32 as u32), splat(2u32 as u32)), splat(0u32 as u32)));
						v156 = add64(a1, cat_w(add_r(a4, splat(24u32 as u32)), R([vdupq_n_u32(0); 2])));
						v157 = bic_r(v75, v149);
						sta_u32(v156, v75, add_r(v112, bsl_r(v157, splat(0u32 as u32), splat(1u32 as u32))));
						v163 = add64(a1, cat_w(add_r(a4, splat(28u32 as u32)), R([vdupq_n_u32(0); 2])));
						sta_u32(v163, v75, splat(0u32 as u32));
						sta_u32(add64(a1, cat_w(add_r(a4, splat(32u32 as u32)), R([vdupq_n_u32(0); 2]))), v75, v119);
						sta_u32(add64(a1, cat_w(add_r(a4, splat(36u32 as u32)), R([vdupq_n_u32(0); 2]))), v75, a2);
						sta_u32(add64(a1, cat_w(add_r(a4, splat(40u32 as u32)), R([vdupq_n_u32(0); 2]))), v75, a3);
						sta_u32(add64(a1, cat_w(add_r(a4, splat(44u32 as u32)), R([vdupq_n_u32(0); 2]))), v75, splat(0u32 as u32));
						v181 = and_r(v75, v149);
						v182 = any(&v181);
						if v182 {
							sta_u32(add64(a1, cat_w(add_r(a4, splat(48u32 as u32)), R([vdupq_n_u32(0); 2]))), v181, splat(7u32 as u32));
							sta_u32(add64(a1, cat_w(add_r(a4, splat(52u32 as u32)), R([vdupq_n_u32(0); 2]))), v181, v133);
							sta_u32(add64(a1, cat_w(add_r(a4, splat(56u32 as u32)), R([vdupq_n_u32(0); 2]))), v181, v119);
							sta_u32(add64(a1, cat_w(add_r(a4, splat(60u32 as u32)), R([vdupq_n_u32(0); 2]))), v181, splat(511u32 as u32));
							sta_u32(add64(a1, cat_w(add_r(a4, splat(64u32 as u32)), R([vdupq_n_u32(0); 2]))), v181, splat(4294967295u32 as u32));
							sta_u32(add64(a1, cat_w(add_r(a4, splat(68u32 as u32)), R([vdupq_n_u32(0); 2]))), v181, splat(4294967295u32 as u32));
							sta_u32(add64(a1, cat_w(add_r(a4, splat(72u32 as u32)), R([vdupq_n_u32(0); 2]))), v181, splat(0u32 as u32));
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
												v279 = i3d35a8253c7c4e50(Cx { fp: cx.fp.wrapping_add(19968), ..cx }, v275, a0, v84, v86, splat64(v118 as u64), splat64(v118 as u64), v261);
												v281 = ceq_r(v279, splat(4294967295u32 as u32));
												v282 = and_r(v275, v281);
												v283 = bsl_r(v282, splat(8u32 as u32), v262);
												v284 = orr_r(v263, v282);
												v285 = bic_r(v275, v284);
												v286 = any(&v285);
												if v286 {
													'b40: {
														v289 = cat_w(v279, R([vdupq_n_u32(0); 2]));
														v290 = fla(cx.fp as u64 + 13568, 8);
														v291 = i759c09cd1b7d0d91(Cx { fp: cx.fp.wrapping_add(19968), ..cx }, v285, a0, v84, v289, v290);
														v293 = add_r(splat(20u32 as u32), mul_r(splat(4u32 as u32), v261));
														v297 = add64(a1, cat_w(add_r(a4, mul_r(splat(4u32 as u32), v293)), R([vdupq_n_u32(0); 2])));
														sta_u32(v297, v285, splat(0u32 as u32));
														v300 = ceq_r(v291, splat(1u32 as u32));
														v301 = and_r(v285, v300);
														v302 = bic_r(v285, v300);
														v303 = any(&v301);
														if v303 {
															v312 = ld64n((cx.fp as u64 + 13568) as u64);
															v313 = i19bcea307d97e3dc(Cx { fp: cx.fp.wrapping_add(19968), ..cx }, v301, a1, a4, v293, v312);
															v315 = cne_r(v313, splat(4294967295u32 as u32));
															v316 = and_r(v301, v315);
															v317 = bic_r(v301, v315);
															v318 = bsl_r(v316, splat(3u32 as u32), v291);
															v324 = lda_u32(add64(a1, cat_w(add_r(a4, mul_r(splat(4u32 as u32), add_r(v313, splat(1u32 as u32)))), R([vdupq_n_u32(0); 2]))), v316);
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
														sta_u32(add64(a1, cat_w(add_r(a4, mul_r(splat(4u32 as u32), add_r(v293, splat(1u32 as u32)))), R([vdupq_n_u32(0); 2]))), v342, v330);
														v369 = add64(a1, cat_w(add_r(a4, mul_r(splat(4u32 as u32), add_r(v293, splat(2u32 as u32)))), R([vdupq_n_u32(0); 2])));
														v370 = ld64n((cx.fp as u64 + 13568) as u64);
														sta_u32(v369, v342, (lo::<2, 4>(v370)));
														v377 = add64(a1, cat_w(add_r(a4, mul_r(splat(4u32 as u32), add_r(v293, splat(3u32 as u32)))), R([vdupq_n_u32(0); 2])));
														v378 = ld64n((cx.fp as u64 + 13568) as u64);
														sta_u32(v377, v342, (lo::<2, 4>(shr64(v378, (32u64 as u32) % 64))));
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
									sta_u32(add64(a1, cat_w(add_r(a4, splat(76u32 as u32)), R([vdupq_n_u32(0); 2]))), v270, v268);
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
																	v496 = eq64(and_r(shrv64(v405, and_r(lo::<2, 4>(cat_w(v476, R([vdupq_n_u32(0); 2]))), splat(63))), splat64(1u64 as u64)), splat64(0u64 as u64));
																	v497 = v496;
																	v498 = and_r(v489, v497);
																	v499 = any(&v498);
																	if v499 {
																		v502 = ia990621782bcb1c7(Cx { fp: cx.fp.wrapping_add(19968), ..cx }, v498, a0, v84, v86, v476);
																		v503 = i5a07a763b05f41b0(Cx { fp: cx.fp.wrapping_add(19968), ..cx }, v498, a0, a1, a4, v406, v84, v86, v502, v89, v117, v88);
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
																	v544 = eq64(and_r(shrv64(v405, and_r(lo::<2, 4>(cat_w(v519, R([vdupq_n_u32(0); 2]))), splat(63))), splat64(1u64 as u64)), splat64(0u64 as u64));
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
														v528 = and_r(v525, ceq_r(v482, R([vdupq_n_u32(0); 2])));
														v529 = and_r(v481, v528);
														v530 = any(&v529);
														if v530 {
															v555 = add64(a0, splat64(180u64 as u64));
															v556 = lda_u32(v555, v529);
															v557 = ia990621782bcb1c7(Cx { fp: cx.fp.wrapping_add(19968), ..cx }, v529, a0, v84, v86, v523);
															v558 = ieac200485bc359ba(Cx { fp: cx.fp.wrapping_add(19968), ..cx }, v529, a0, v556, v557, splat(4u32 as u32));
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
																				v586 = lda_u8(add64(a5, cat_w(add_r(a6, v571), R([vdupq_n_u32(0); 2]))), v579);
																				v587 = v586;
																				v588 = clt_r(v587, v112);
																				v589 = v588;
																				v590 = and_r(v579, v589);
																				v591 = bic_r(v579, v589);
																				v592 = any(&v590);
																				if v592 {
																					v595 = lda_u32(v555, v590);
																					v596 = ia990621782bcb1c7(Cx { fp: cx.fp.wrapping_add(19968), ..cx }, v590, a0, v84, v86, v587);
																					v597 = ieac200485bc359ba(Cx { fp: cx.fp.wrapping_add(19968), ..cx }, v590, a0, v595, v596, splat(4u32 as u32));
																					v600 = v597;
																					break 'b147;
																				} else {
																					v600 = splat64(v41 as u64);
																					break 'b147;
																				}
																			}
																			v601 = bsl_w(v591, v92, v600);
																			v606 = and_r(v588, eq64(and_r(shrv64(v405, and_r(lo::<2, 4>(cat_w(v586, R([vdupq_n_u32(0); 2]))), splat(63))), splat64(1u64 as u64)), splat64(0u64 as u64)));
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
										v447 = bsl_w(v424, orr_r(v405, shlv64(splat64(1u64 as u64), and_r(lo::<2, 4>(cat_w(v443, R([vdupq_n_u32(0); 2]))), splat(63)))), v405);
										v448 = ia990621782bcb1c7(Cx { fp: cx.fp.wrapping_add(19968), ..cx }, v424, a0, v84, v86, v443);
										v449 = fla(cx.fp as u64 + 13568, 8);
										v450 = add64(a0, splat64(180u64 as u64));
										v451 = lda_u32(v450, v424);
										v452 = ieac200485bc359ba(Cx { fp: cx.fp.wrapping_add(27648), ..cx }, v424, a0, v451, v448, splat(2u32 as u32));
										{ let i = words2(iota(0)); stj_u64(v424, v452, |j| (((cx.fp as u64 + 13568)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
										v454 = lda_u32(v450, v424);
										v455 = ieac200485bc359ba(Cx { fp: cx.fp.wrapping_add(27648), ..cx }, v424, a0, v454, v448, splat(3u32 as u32));
										v456 = lda_u32(v450, v424);
										v457 = ieac200485bc359ba(Cx { fp: cx.fp.wrapping_add(19968), ..cx }, v424, a0, v456, v448, splat(4u32 as u32));
										v458 = lda_u32(v450, v424);
										v459 = ieac200485bc359ba(Cx { fp: cx.fp.wrapping_add(19968), ..cx }, v424, a0, v458, v448, splat(5u32 as u32));
										v460 = ld64n((cx.fp as u64 + 13568) as u64);
										v461 = i1bf3085c58c07c45(Cx { fp: cx.fp.wrapping_add(19968), ..cx }, v424, a0, v84, v86, v460, v455);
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
															v645 = i3d35a8253c7c4e50(Cx { fp: cx.fp.wrapping_add(19968), ..cx }, v640, a0, v84, v86, v644, v455, v622);
															v647 = ceq_r(v645, splat(4294967295u32 as u32));
															v648 = and_r(v640, v647);
															v649 = bsl_r(v648, splat(8u32 as u32), v623);
															v650 = orr_r(v624, v648);
															v651 = bic_r(v640, v650);
															v652 = any(&v651);
															if v652 {
																v655 = cat_w(v645, R([vdupq_n_u32(0); 2]));
																v656 = fla(cx.fp as u64 + 16384, 8);
																v657 = i759c09cd1b7d0d91(Cx { fp: cx.fp.wrapping_add(19968), ..cx }, v651, a0, v84, v655, v656);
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
																			v681 = i19bcea307d97e3dc(Cx { fp: cx.fp.wrapping_add(19968), ..cx }, v676, a1, a4, v406, v680);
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
															v714 = ibecbb4c6ac8fcb2d(Cx { fp: cx.fp.wrapping_add(19968), ..cx }, v700, a1, v459, v461);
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
																				v763 = add64(a1, cat_w(add_r(splat(320u32 as u32), mul_r(splat(4u32 as u32), add_r(splat(7u32 as u32), v730))), R([vdupq_n_u32(0); 2])));
																				v764 = lda_u32(v763, v755);
																				v766 = ne64(cat_w(v764, R([vdupq_n_u32(0); 2])), splat64((0i64 as i64) as u64));
																				v767 = v766;
																				v768 = and_r(v755, v767);
																				v769 = any(&v768);
																				if v769 {
																					v772 = lda_u32(v763, v768);
																					v775 = bsl_r(v768, eq64(cat_w(v772, R([vdupq_n_u32(0); 2])), v459), v766);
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
															v795 = and_r(ceq_r(v430, R([vdupq_n_u32(0); 2])), v632);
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
																	v823 = orr_r(v632, and_r(v820, ceq_r(v117, R([vdupq_n_u32(0); 2]))));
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
																						v857 = if7da5eef0fe15d40(Cx { fp: cx.fp.wrapping_add(19968), ..cx }, v850, a0, v459);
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
																			v953 = i3d35a8253c7c4e50(Cx { fp: cx.fp.wrapping_add(19968), ..cx }, v949, a0, v84, v86, v952, v455, v946);
																			v954 = cne_r(v953, splat(4294967295u32 as u32));
																			v955 = v954;
																			v956 = and_r(v949, v955);
																			v957 = any(&v956);
																			if v957 {
																				v967 = cat_w(v953, R([vdupq_n_u32(0); 2]));
																				v968 = fla(cx.fp as u64 + 18176, 8);
																				v969 = i759c09cd1b7d0d91(Cx { fp: cx.fp.wrapping_add(19968), ..cx }, v956, a0, v84, v967, v968);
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
																			v981 = i19bcea307d97e3dc(Cx { fp: cx.fp.wrapping_add(19968), ..cx }, v976, a1, a4, v406, v980);
																			v983 = cne_r(v981, splat(4294967295u32 as u32));
																			v984 = and_r(v976, v983);
																			v985 = any(&v984);
																			if v985 {
																				'b198: {
																					v993 = lda_u32(add64(a1, cat_w(add_r(a4, mul_r(splat(4u32 as u32), add_r(v981, splat(1u32 as u32)))), R([vdupq_n_u32(0); 2]))), v984);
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
																v1034 = orr_r(ceq_r(and_r(v89, ceq_r(v718, splat(6u32 as u32))), R([vdupq_n_u32(0); 2])), v430);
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
														sta_u32(add64(a1, cat_w(add_r(a4, mul_r(splat(4u32 as u32), v406)), R([vdupq_n_u32(0); 2]))), v817, v813);
														v890 = add64(a1, cat_w(add_r(a4, mul_r(splat(4u32 as u32), add_r(v406, splat(1u32 as u32)))), R([vdupq_n_u32(0); 2])));
														sta_u32(v890, v817, (lo::<2, 4>(v459)));
														sta_u32(add64(a1, cat_w(add_r(a4, mul_r(splat(4u32 as u32), add_r(v406, splat(2u32 as u32)))), R([vdupq_n_u32(0); 2]))), v817, v461);
														v903 = add64(a1, cat_w(add_r(a4, mul_r(splat(4u32 as u32), add_r(v406, splat(3u32 as u32)))), R([vdupq_n_u32(0); 2])));
														v905 = orr_r(v814, R(core::array::from_fn(|r| vshlq_u32(v473.0[r], vdupq_n_s32((((8u32 as u32) % 32) as i32))))));
														sta_u32(v903, v817, orr_r(v905, R(core::array::from_fn(|r| vshlq_u32(v815.0[r], vdupq_n_s32((((16u32 as u32) % 32) as i32)))))));
														v913 = add64(a1, cat_w(add_r(a4, mul_r(splat(4u32 as u32), add_r(v406, splat(4u32 as u32)))), R([vdupq_n_u32(0); 2])));
														v914 = ld64n((cx.fp as u64 + 13568) as u64);
														sta_u32(v913, v817, (lo::<2, 4>(v914)));
														v921 = add64(a1, cat_w(add_r(a4, mul_r(splat(4u32 as u32), add_r(v406, splat(5u32 as u32)))), R([vdupq_n_u32(0); 2])));
														sta_u32(v921, v817, (lo::<2, 4>(v455)));
														sta_u32(add64(a1, cat_w(add_r(a4, mul_r(splat(4u32 as u32), add_r(v406, splat(6u32 as u32)))), R([vdupq_n_u32(0); 2]))), v817, v878);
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
																			v1069 = i3d35a8253c7c4e50(Cx { fp: cx.fp.wrapping_add(19968), ..cx }, v1064, a0, v84, v86, v1068, v455, v1042);
																			v1070 = cat_w(v1069, R([vdupq_n_u32(0); 2]));
																			v1071 = fla(cx.fp as u64 + 18176, 8);
																			v1072 = i759c09cd1b7d0d91(Cx { fp: cx.fp.wrapping_add(19968), ..cx }, v1064, a0, v84, v1070, v1071);
																			v1073 = add_r(v406, splat(8u32 as u32));
																			v1075 = add_r(v1073, mul_r(splat(4u32 as u32), v1042));
																			v1079 = add64(a1, cat_w(add_r(a4, mul_r(splat(4u32 as u32), v1075)), R([vdupq_n_u32(0); 2])));
																			sta_u32(v1079, v1064, splat(0u32 as u32));
																			v1082 = ceq_r(v1072, splat(1u32 as u32));
																			v1083 = and_r(v1064, v1082);
																			v1084 = any(&v1083);
																			if v1084 {
																				v1087 = ld64n((cx.fp as u64 + 18176) as u64);
																				v1088 = i19bcea307d97e3dc(Cx { fp: cx.fp.wrapping_add(19968), ..cx }, v1083, a1, a4, v1075, v1087);
																				v1089 = cne_r(v1088, splat(4294967295u32 as u32));
																				v1092 = and_r(v1089, cge_r(v1088, v406));
																				v1093 = and_r(v1083, v1092);
																				v1094 = bic_r(v1083, v1092);
																				v1095 = bsl_r(v1093, splat(3u32 as u32), v1072);
																				v1100 = add64(a1, cat_w(add_r(a4, mul_r(splat(4u32 as u32), add_r(v1088, splat(1u32 as u32)))), R([vdupq_n_u32(0); 2])));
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
																		sta_u32(add64(a1, cat_w(add_r(a4, mul_r(splat(4u32 as u32), add_r(v1075, splat(1u32 as u32)))), R([vdupq_n_u32(0); 2]))), v1064, v1107);
																		v1129 = add64(a1, cat_w(add_r(a4, mul_r(splat(4u32 as u32), add_r(v1075, splat(2u32 as u32)))), R([vdupq_n_u32(0); 2])));
																		v1130 = ld64n((cx.fp as u64 + 18176) as u64);
																		sta_u32(v1129, v1064, (lo::<2, 4>(v1130)));
																		v1137 = add64(a1, cat_w(add_r(a4, mul_r(splat(4u32 as u32), add_r(v1075, splat(3u32 as u32)))), R([vdupq_n_u32(0); 2])));
																		v1138 = ld64n((cx.fp as u64 + 18176) as u64);
																		sta_u32(v1137, v1064, (lo::<2, 4>(shr64(v1138, (32u64 as u32) % 64))));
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
															sta_u32(add64(a1, cat_w(add_r(a4, mul_r(splat(4u32 as u32), add_r(v406, splat(7u32 as u32)))), R([vdupq_n_u32(0); 2]))), v817, v1046);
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
										sta_u32(add64(a1, cat_w(add_r(a4, mul_r(splat(4u32 as u32), v416)), R([vdupq_n_u32(0); 2]))), v1190, splat(8u32 as u32));
										sta_u32(add64(a1, cat_w(add_r(a4, mul_r(splat(4u32 as u32), add_r(v416, splat(1u32 as u32)))), R([vdupq_n_u32(0); 2]))), v1190, v133);
										sta_u32(add64(a1, cat_w(add_r(a4, mul_r(splat(4u32 as u32), add_r(v416, splat(2u32 as u32)))), R([vdupq_n_u32(0); 2]))), v1190, splat(0u32 as u32));
										sta_u32(add64(a1, cat_w(add_r(a4, mul_r(splat(4u32 as u32), add_r(v416, splat(3u32 as u32)))), R([vdupq_n_u32(0); 2]))), v1190, splat(255u32 as u32));
										sta_u32(add64(a1, cat_w(add_r(a4, mul_r(splat(4u32 as u32), add_r(v416, splat(4u32 as u32)))), R([vdupq_n_u32(0); 2]))), v1190, splat(4294967295u32 as u32));
										sta_u32(add64(a1, cat_w(add_r(a4, mul_r(splat(4u32 as u32), add_r(v416, splat(5u32 as u32)))), R([vdupq_n_u32(0); 2]))), v1190, splat(4294967295u32 as u32));
										sta_u32(add64(a1, cat_w(add_r(a4, mul_r(splat(4u32 as u32), add_r(v416, splat(6u32 as u32)))), R([vdupq_n_u32(0); 2]))), v1190, splat(4294967295u32 as u32));
										sta_u32(add64(a1, cat_w(add_r(a4, mul_r(splat(4u32 as u32), add_r(v416, splat(7u32 as u32)))), R([vdupq_n_u32(0); 2]))), v1190, splat(0u32 as u32));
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
									sta_u32(add64(a1, cat_w(add_r(a4, mul_r(splat(4u32 as u32), v416)), R([vdupq_n_u32(0); 2]))), v1248, splat(6u32 as u32));
									sta_u32(add64(a1, cat_w(add_r(a4, mul_r(splat(4u32 as u32), add_r(v416, splat(1u32 as u32)))), R([vdupq_n_u32(0); 2]))), v1248, v133);
									sta_u32(add64(a1, cat_w(add_r(a4, mul_r(splat(4u32 as u32), add_r(v416, splat(2u32 as u32)))), R([vdupq_n_u32(0); 2]))), v1248, v119);
									sta_u32(add64(a1, cat_w(add_r(a4, mul_r(splat(4u32 as u32), add_r(v416, splat(3u32 as u32)))), R([vdupq_n_u32(0); 2]))), v1248, splat(255u32 as u32));
									sta_u32(add64(a1, cat_w(add_r(a4, mul_r(splat(4u32 as u32), add_r(v416, splat(4u32 as u32)))), R([vdupq_n_u32(0); 2]))), v1248, splat(4294967295u32 as u32));
									sta_u32(add64(a1, cat_w(add_r(a4, mul_r(splat(4u32 as u32), add_r(v416, splat(5u32 as u32)))), R([vdupq_n_u32(0); 2]))), v1248, splat(4294967295u32 as u32));
									sta_u32(add64(a1, cat_w(add_r(a4, mul_r(splat(4u32 as u32), add_r(v416, splat(6u32 as u32)))), R([vdupq_n_u32(0); 2]))), v1248, splat(4294967295u32 as u32));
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
														v1313 = i3d35a8253c7c4e50(Cx { fp: cx.fp.wrapping_add(19968), ..cx }, v1309, a0, v84, v86, splat64(v118 as u64), splat64(v118 as u64), v1295);
														v1315 = ceq_r(v1313, splat(4294967295u32 as u32));
														v1316 = and_r(v1309, v1315);
														v1317 = bsl_r(v1316, splat(8u32 as u32), v1296);
														v1318 = orr_r(v1297, v1316);
														v1319 = bic_r(v1309, v1318);
														v1320 = any(&v1319);
														if v1320 {
															'b120: {
																v1323 = cat_w(v1313, R([vdupq_n_u32(0); 2]));
																v1324 = fla(cx.fp as u64 + 13568, 8);
																v1325 = i759c09cd1b7d0d91(Cx { fp: cx.fp.wrapping_add(19968), ..cx }, v1319, a0, v84, v1323, v1324);
																v1326 = add_r(v416, splat(8u32 as u32));
																v1328 = add_r(v1326, mul_r(splat(4u32 as u32), v1295));
																v1330 = ceq_r(v1325, splat(1u32 as u32));
																v1331 = and_r(v1319, v1330);
																v1332 = bic_r(v1319, v1330);
																v1333 = any(&v1331);
																if v1333 {
																	v1342 = ld64n((cx.fp as u64 + 13568) as u64);
																	v1343 = i19bcea307d97e3dc(Cx { fp: cx.fp.wrapping_add(19968), ..cx }, v1331, a1, a4, v416, v1342);
																	v1345 = ceq_r(v1343, splat(4294967295u32 as u32));
																	v1346 = and_r(v1331, v1345);
																	v1347 = bsl_r(v1346, splat(6u32 as u32), v1317);
																	v1348 = orr_r(v1318, v1346);
																	v1349 = bic_r(v1331, v1348);
																	v1350 = bsl_r(v1349, splat(2u32 as u32), v1325);
																	v1356 = lda_u32(add64(a1, cat_w(add_r(a4, mul_r(splat(4u32 as u32), add_r(v1343, splat(1u32 as u32)))), R([vdupq_n_u32(0); 2]))), v1349);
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
																sta_u32(add64(a1, cat_w(add_r(a4, mul_r(splat(4u32 as u32), v1328)), R([vdupq_n_u32(0); 2]))), v1375, v1360);
																sta_u32(add64(a1, cat_w(add_r(a4, mul_r(splat(4u32 as u32), add_r(v1328, splat(1u32 as u32)))), R([vdupq_n_u32(0); 2]))), v1375, v1363);
																v1396 = add64(a1, cat_w(add_r(a4, mul_r(splat(4u32 as u32), add_r(v1328, splat(2u32 as u32)))), R([vdupq_n_u32(0); 2])));
																v1397 = ld64n((cx.fp as u64 + 13568) as u64);
																sta_u32(v1396, v1375, (lo::<2, 4>(v1397)));
																v1404 = add64(a1, cat_w(add_r(a4, mul_r(splat(4u32 as u32), add_r(v1328, splat(3u32 as u32)))), R([vdupq_n_u32(0); 2])));
																v1405 = ld64n((cx.fp as u64 + 13568) as u64);
																sta_u32(v1404, v1375, (lo::<2, 4>(shr64(v1405, (32u64 as u32) % 64))));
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
											sta_u32(add64(a1, cat_w(add_r(a4, mul_r(splat(4u32 as u32), add_r(v416, splat(7u32 as u32)))), R([vdupq_n_u32(0); 2]))), v1304, v1302);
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
			v78 = if20e78722691f2bb(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v24, v55, v59, a2, a3, a4, v64, a6, a7);
			v80 = v78;
			break 'b5;
		}
	}
	return v80;
}

/// `enc_for_reads`, called.
pub(super) unsafe fn i4fa6a3dd2eca8836(cx: Cx, k: R<2>, a0: u64, a1: u32) {
	let mut v1: R<2>;
	let mut v5: R<2>;
	let mut v7: R<4>;
	let mut v8: R<4>;
	let mut v10: R<4>;
	let mut v13: R<4>;
	let mut v14: R<2>;
	let mut v18: R<2>;
	let mut v19: R<2>;
	let mut v20: bool;
	let mut v22: R<4>;
	let mut v23: R<4>;
	let mut v24: u64;
	let mut v26: R<2>;
	let mut v27: R<2>;
	let mut v28: bool;
	let mut v31: R<2>;
	let mut v36: R<4>;
	let mut v40: R<4>;
	let mut v32: R<2>;
	let mut v33: bool;
	let mut v44: R<2>;
	let mut v46: R<2>;
	let mut v47: R<2>;
	let mut v48: R<4>;
	let mut v51: R<4>;
	let mut v52: u64;
	let mut v54: R<2>;
	let mut v55: R<2>;
	let mut v56: bool;
	let mut v60: R<4>;
	let mut v64: R<4>;
	let mut v67: R<4>;
	'b5: {
		v1 = k;
		v5 = R([vdupq_n_u32(0); 2]);
		v7 = fla(cx.fp as u64 + 3072, 248);
		v8 = fla(cx.fp as u64 + 11008, 248);
		i62a47bdcd25958ae(Cx { fp: cx.fp.wrapping_add(25600), ..cx }, v1, a0, 32u32);
		v10 = fla(cx.fp as u64 + 40960, 248);
		cpy(at((cx.fp as u64 + 11008), iota(0), 248), at((cx.fp as u64 + 40960), iota(0), 248), &v1, 248);
		cpy(at((cx.fp as u64 + 3072), iota(0), 248), at((cx.fp as u64 + 11008), iota(0), 248), &v1, 248);
		v13 = i3b3640d55c33f07d(Cx { fp: cx.fp.wrapping_add(25600), ..cx }, v1, v7);
		v14 = ge64(v13, splat64(2u64 as u64));
		v18 = and_r(v14, ge64(v13, splat64(((a1 as u64)) as u64)));
		v19 = and_r(v1, v18);
		v20 = any(&v19);
		if v20 {
			'b6: {
				v22 = fla(cx.fp as u64 + 19200, 64);
				v23 = fla(cx.fp as u64 + 21248, 64);
				v24 = (l64(v7)[first(&v19)] as u64);
				v26 = eq64(v7, splat64(v24 as u64));
				v27 = bic_r(v19, v26);
				v28 = any(&v27);
				if v28 {
					id5cc24bc9ae3c538(Cx { fp: cx.fp.wrapping_add(25600), ..cx }, v19, v7, a1);
					v36 = fla(cx.fp as u64 + 38912, 64);
					cpy(at((cx.fp as u64 + 21248), iota(0), 64), at((cx.fp as u64 + 38912), iota(0), 64), &v19, 64);
					break 'b6;
				} else {
					i8f5cd80dee28f53f(Cx { fp: cx.fp.wrapping_add(25600), ..cx }, v19, v24, a1);
					v40 = fla(cx.fp as u64 + 38912, 64);
					cpy(at((cx.fp as u64 + 21248), iota(0), 64), at((cx.fp as u64 + 38912), iota(0), 64), &v19, 64);
					break 'b6;
				}
			}
			cpy(at((cx.fp as u64 + 19200), iota(0), 64), at((cx.fp as u64 + 21248), iota(0), 64), &v19, 64);
			v44 = ld_u32(((cx.fp as u64 + 19200)) as *const u8, iota(0), 64);
			v46 = ceq_r(v44, splat(5u32 as u32));
			v47 = and_r(v19, v46);
			v48 = fla(cx.fp as u64 + 23552, 64);
			cpy(at((cx.fp as u64 + 23552), iota(0), 64), at((cx.fp as u64 + 19200), iota(0), 64), &v47, 64);
			v31 = v47;
			break 'b5;
		} else {
			v31 = v5;
			break 'b5;
		}
	}
	v32 = bic_r(v1, v31);
	v33 = any(&v32);
	if v33 {
		'b11: {
			v51 = fla(cx.fp as u64 + 19200, 64);
			v52 = (l64(v7)[first(&v32)] as u64);
			v54 = eq64(v7, splat64(v52 as u64));
			v55 = bic_r(v32, v54);
			v56 = any(&v55);
			if v56 {
				i20f07cc56f7fea2d(Cx { fp: cx.fp.wrapping_add(25600), ..cx }, v32, v7);
				v60 = fla(cx.fp as u64 + 38400, 64);
				cpy(at((cx.fp as u64 + 19200), iota(0), 64), at((cx.fp as u64 + 38400), iota(0), 64), &v32, 64);
				break 'b11;
			} else {
				i4810e337ed52c53f(Cx { fp: cx.fp.wrapping_add(25600), ..cx }, v32, v52);
				v64 = fla(cx.fp as u64 + 38400, 64);
				cpy(at((cx.fp as u64 + 19200), iota(0), 64), at((cx.fp as u64 + 38400), iota(0), 64), &v32, 64);
				break 'b11;
			}
		}
		v67 = fla(cx.fp as u64 + 23552, 64);
		cpy(at((cx.fp as u64 + 23552), iota(0), 64), at((cx.fp as u64 + 19200), iota(0), 64), &v32, 64);
		return ;
	} else {
		return ;
	}
}

/// `blob_find`, called.
pub(super) unsafe fn i4fbc02b988370c0c(cx: Cx, k: R<2>, a0: u64, a1: R<2>, a2: u64, a3: u64) -> R<2> {
	let mut v3: R<2>;
	let mut v10: R<2>;
	let mut v17: bool;
	let mut v18: R<4>;
	let mut v20: i64;
	let mut v21: R<4>;
	let mut v23: R<4>;
	let mut v26: R<2>;
	let mut v28: R<2>;
	let mut v29: R<2>;
	let mut v30: R<2>;
	let mut v31: R<2>;
	let mut v32: bool;
	let mut v40: R<2>;
	let mut v41: R<2>;
	let mut v42: bool;
	let mut v34: R<2>;
	let mut v35: R<2>;
	let mut v47: R<2>;
	let mut v48: R<2>;
	let mut v49: R<2>;
	let mut v36: R<2>;
	let mut v50: bool;
	let mut v63: R<2>;
	let mut v64: R<2>;
	let mut v65: bool;
	let mut v52: R<2>;
	let mut v68: R<4>;
	let mut v72: R<4>;
	let mut v74: R<2>;
	let mut v75: R<2>;
	let mut v76: bool;
	let mut v53: R<2>;
	let mut v55: R<2>;
	let mut v56: R<2>;
	let mut v57: R<2>;
	let mut v58: R<2>;
	let mut v59: bool;
	let mut v80: R<2>;
	let mut v83: R<4>;
	let mut v86: u64;
	let mut v87: R<4>;
	let mut v90: u64;
	let mut v91: R<4>;
	let mut v94: R<2>;
	let mut v95: R<2>;
	let mut v98: R<2>;
	let mut v99: R<2>;
	let mut v100: R<2>;
	let mut v101: bool;
	let mut v103: R<2>;
	let mut v104: R<2>;
	v3 = k;
	v10 = R([vdupq_n_u32(0); 2]);
	v17 = false;
	v18 = fla(cx.fp as u64 + 6400, 368);
	v20 = (((a2.wrapping_add(0u64) as u64)) as *const i64).read_unaligned();
	v21 = fla(cx.fp as u64 + 18176, 368);
	ia3409fb44228a642(Cx { fp: cx.fp.wrapping_add(31232), ..cx }, v3, a0, a1, 0u32, v20);
	v23 = fla(cx.fp as u64 + 61440, 368);
	cpy(at((cx.fp as u64 + 18176), iota(0), 368), at((cx.fp as u64 + 61440), iota(0), 368), &v3, 368);
	cpy(at((cx.fp as u64 + 6400), iota(0), 368), at((cx.fp as u64 + 18176), iota(0), 368), &v3, 368);
	v26 = i6f4c20fe2b76527c(Cx { fp: cx.fp.wrapping_add(31232), ..cx }, v3, v18);
	(v28, v29, v30, v31) = (v3, v26, v10, splat(if v17 { u32::MAX } else { 0 }));
	'l1: loop {
		'b6: {
			v32 = any(&v28);
			if v32 {
				v40 = cne_r(v29, splat(4294967295u32 as u32));
				v41 = and_r(v28, v40);
				v42 = any(&v41);
				if v42 {
					(v47, v48, v49) = (v41, splat(1u32 as u32), splat(if true { u32::MAX } else { 0 }));
					'l7: loop {
						'b12: {
							v50 = any(&v47);
							if v50 {
								v63 = and_r(clt_r(v48, splat(4u32 as u32)), v49);
								v64 = and_r(v47, v63);
								v65 = any(&v64);
								if v65 {
									v68 = i5c76404f53f9ad08(Cx { fp: cx.fp.wrapping_add(31232), ..cx }, v64, a0, a1, v29, v48);
									v72 = ld_u64((0u64.wrapping_add((a2 as u64))) as *const u8, ix_on(v64, v48), 8);
									v74 = bsl_r(v64, eq64(v68, v72), v49);
									v75 = bic_r(v64, v30);
									v76 = any(&v75);
									if v76 {
										v80 = bsl_r(v75, add_r(v48, splat(1u32 as u32)), v48);
										(v47, v48, v49) = (v75, v80, v74);
										continue 'l7;
									} else {
										v52 = v74;
										break 'b12;
									}
								} else {
									v52 = v49;
									break 'b12;
								}
							} else {
								v52 = v49;
								break 'b12;
							}
						}
						'b17: {
							v53 = bic_r(v41, v30);
							v55 = ceq_r(v52, R([vdupq_n_u32(0); 2]));
							v56 = and_r(v53, v55);
							v57 = bic_r(v53, v56);
							v58 = bic_r(v57, v30);
							v59 = any(&v58);
							if v59 {
								v83 = ida4e112f6bbe8273(Cx { fp: cx.fp.wrapping_add(31232), ..cx }, v58, a0, a1, v29, 4u32);
								(((a3 as u64)) as *mut u32).write_unaligned((words2((lo::<2, 4>(v83)))[last(&v58)] as u32));
								v86 = a3.wrapping_add(4u64);
								v87 = ida4e112f6bbe8273(Cx { fp: cx.fp.wrapping_add(31232), ..cx }, v58, a0, a1, v29, 5u32);
								(((v86 as u64)) as *mut u32).write_unaligned((words2((lo::<2, 4>(v87)))[last(&v58)] as u32));
								v90 = a3.wrapping_add(8u64);
								v91 = ida4e112f6bbe8273(Cx { fp: cx.fp.wrapping_add(31232), ..cx }, v58, a0, a1, v29, 6u32);
								(((v90 as u64)) as *mut u32).write_unaligned((words2((lo::<2, 4>(v91)))[last(&v58)] as u32));
								v94 = bsl_r(v58, splat(if true { u32::MAX } else { 0 }), v31);
								v95 = orr_r(v30, v58);
								(v98, v99) = (v95, v94);
								break 'b17;
							} else {
								(v98, v99) = (v30, v31);
								break 'b17;
							}
						}
						v100 = bic_r(v41, v98);
						v101 = any(&v100);
						if v101 {
							v103 = i6f4c20fe2b76527c(Cx { fp: cx.fp.wrapping_add(31232), ..cx }, v100, v18);
							v104 = bsl_r(v100, v103, v29);
							(v28, v29, v30, v31) = (v100, v104, v98, v99);
							continue 'l1;
						} else {
							(v34, v35) = (v98, v99);
							break 'b6;
						}
					}
				} else {
					(v34, v35) = (v30, v31);
					break 'b6;
				}
			} else {
				(v34, v35) = (v30, v31);
				break 'b6;
			}
		}
		v36 = bic_r(v3, v34);
		return bsl_r(v36, splat(if false { u32::MAX } else { 0 }), v35);
	}
}

/// `runs_first`, called.
pub(super) unsafe fn i4fcd2a7fdb73b3b8(cx: Cx, k: R<2>, a0: u64, a1: R<2>) -> R<2> {
	let mut v2: R<2>;
	let mut v9: u64;
	let mut v11: u64;
	let mut v13: u64;
	let mut v14: R<2>;
	let mut v19: R<2>;
	let mut v23: R<2>;
	v2 = k;
	v9 = (((a0.wrapping_add(616u64) as u64)) as *const u64).read_unaligned();
	v11 = a0.wrapping_add(((v9 as u64)));
	v13 = (((a0.wrapping_add(608u64) as u64)) as *const u64).read_unaligned();
	v14 = mul_r(splat(4u32 as u32), a1);
	v19 = ld_u32((0u64.wrapping_add((v13 as u64)).wrapping_add((a0 as u64))) as *const u8, ix_on(v2, v14), 1);
	v23 = { let a = at(0u64.wrapping_add((v11 as u64)), v19, 4); let xs = [0; 8]; let ys = [0; 8]; let b = bits(&v2); let mut o = [0; 8]; for j in 0..8 { if b >> j & 1 != 0 { o[j] = AtomicU32::from_ptr(a[j] as *mut u32).load(Relaxed) as _; } } regs2(o) };
	return ceq_r(v23, add_r(a1, splat(1u32 as u32)));
}

/// `merge_enc_items_inner`, called.
pub(super) unsafe fn i50549d625a443bb4(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<2>) {
	let mut v6: R<2>;
	let mut v43: u32;
	let mut v44: u32;
	let mut v46: u32;
	let mut v48: u32;
	let mut v50: u32;
	let mut v51: u64;
	let mut v52: u64;
	let mut v54: u64;
	let mut v58: R<2>;
	let mut v59: R<2>;
	let mut v60: R<2>;
	let mut v61: bool;
	let mut v66: R<4>;
	let mut v68: R<4>;
	let mut v70: R<2>;
	let mut v71: R<2>;
	let mut v72: bool;
	let mut v84: u32;
	let mut v90: u64;
	let mut v91: u64;
	let mut v92: u64;
	let mut v97: u32;
	let mut v98: bool;
	let mut v108: u32;
	let mut v109: bool;
	let mut v112: R<2>;
	let mut v123: R<2>;
	let mut v119: u32;
	let mut v121: R<2>;
	let mut v113: R<2>;
	let mut v114: R<2>;
	let mut v115: bool;
	let mut v125: R<2>;
	let mut v130: u64;
	let mut v131: u32;
	let mut v136: R<2>;
	let mut v141: u64;
	let mut v145: R<2>;
	let mut v148: R<2>;
	let mut v150: u32;
	let mut v153: u32;
	v6 = k;
	v43 = 0u32;
	v44 = (((a3 as u64)) as *const u32).read_unaligned();
	v46 = (((a3.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	v48 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v50 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v51 = (cx.fp as u64 + 7680);
	v52 = (cx.fp as u64 + 13312);
	ideb17078baaa5355(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v6, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v54 = (cx.fp as u64 + 37376);
	{ let f = [(v54 as u64); 8]; core::ptr::copy(f[first(&v6)] as *const u8, (v52 as u64) as *mut u8, 176); }
	{ let f = [(v52 as u64); 8]; core::ptr::copy(f[first(&v6)] as *const u8, (v51 as u64) as *mut u8, 176); }
	v58 = cne_r(a27, splat(0u32 as u32));
	v59 = and_r(v6, v58);
	v60 = bic_r(v6, v59);
	v61 = any(&v60);
	if v61 {
		'b7: {
			if ((v44 == 0u32)) {
				v66 = fla(cx.fp as u64 + 20480, 176);
				cpy(at((cx.fp as u64 + 20480), iota(0), 176), [(v51 as u64); 8], &v60, 176);
				v68 = i713e395c30bed966(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v60, v66);
				v70 = ne64(v68, splat64(0u64 as u64));
				v71 = and_r(v60, v70);
				v72 = any(&v71);
				if v72 {
					sta_u32(add64(v68, splat64(0u64 as u64)), v71, splat(0u32 as u32));
					sta_u32(add64(v68, splat64(4u64 as u64)), v71, splat(0u32 as u32));
					sta_u32(add64(v68, splat64(8u64 as u64)), v71, splat(0u32 as u32));
					break 'b7;
				} else {
					break 'b7;
				}
			} else {
				break 'b7;
			}
		}
		'b12: {
			if v61 {
				if ((0u32 < v46)) {
					v84 = 0u32;
					'l13: loop {
						'b18: {
							v90 = ((v84.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
							v91 = a4.wrapping_add(v90);
							v92 = a5.wrapping_add(v90);
							v97 = (((v91.wrapping_add((((32u32.wrapping_add(v44) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
							v98 = (v97 != 0u32);
							if v98 {
								'b19: {
									v108 = (((v92.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
									v109 = (v108 != 0u32);
									if v109 {
										v123 = splat(if v109 { u32::MAX } else { 0 });
										break 'b19;
									} else {
										v119 = (((v92.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
										v121 = bsl_r(v60, splat(if ((v119 != 0u32)) { u32::MAX } else { 0 }), splat(if v109 { u32::MAX } else { 0 }));
										v123 = v121;
										break 'b19;
									}
								}
								v125 = bsl_r(v60, ceq_r(v123, R([vdupq_n_u32(0); 2])), splat(if v98 { u32::MAX } else { 0 }));
								v112 = v125;
								break 'b18;
							} else {
								v112 = splat(if v98 { u32::MAX } else { 0 });
								break 'b18;
							}
						}
						'b22: {
							v113 = v112;
							v114 = and_r(v60, v113);
							v115 = any(&v114);
							if v115 {
								v130 = v91.wrapping_add((((160u32.wrapping_add(v44) as u64)).wrapping_mul(4u64)));
								v131 = (((v130 as u64)) as *const u32).read_unaligned();
								(((v130 as u64)) as *mut u32).write_unaligned(v131.wrapping_add(1u32));
								break 'b22;
							} else {
								break 'b22;
							}
						}
						'b25: {
							v136 = bic_r(v60, v113);
							if v115 {
								v141 = a1.wrapping_add((((v84.wrapping_mul(v48) as u64)).wrapping_mul(4u64)));
								v145 = i299fa5d95154abaf(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v114, v51, v141, a2.wrapping_add(((v84.wrapping_mul(v50) as u64))), a3, v91, v92);
								v148 = v145;
								break 'b25;
							} else {
								v148 = splat(v43 as u32);
								break 'b25;
							}
						}
						v150 = (words2(bsl_r(v136, splat(0u32 as u32), v148))[first(&v60)] as u32);
						i0dbac3a01379c123(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v60, v91, a3, v150);
						if v61 {
							v153 = v84.wrapping_add(1u32);
							if v61 {
								if ((v153 < v46)) {
									v84 = v153;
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
		i19f46376ece71108(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v60, a5, a3);
		return ;
	} else {
		return ;
	}
}

/// `consolidate_ranks_items`'s chunk of every lane.
pub(super) unsafe fn i50560da3f96af78d(cx: Cx) {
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
	ibad60835a1bb2886(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64);
	return;
}

/// `clif_rows_get`, called.
pub(super) unsafe fn i50b6a7ce65031cda(cx: Cx, k: R<2>, a0: u64, a1: u32, a2: R<2>, a3: R<2>) -> R<4> {
	let mut v1: R<2>;
	let mut v12: u32;
	let mut v13: u32;
	let mut v16: u32;
	let mut v18: u32;
	let mut v20: u32;
	let mut v22: u32;
	let mut v25: R<4>;
	v1 = k;
	v12 = (((a0.wrapping_add(((a1.wrapping_add(8u32) as u64))) as u64)) as *const u32).read_unaligned();
	v13 = a1.wrapping_add(24u32);
	v16 = (((a0.wrapping_add(((v13 as u64))) as u64)) as *const u32).read_unaligned();
	v18 = (((v16 as i32)) as u32);
	v20 = (v13 & ((18446744073709551608u64 as u32)));
	v22 = v20.wrapping_add(v18.wrapping_mul(8u32));
	v25 = i33cc1f44aec6c19e(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v1, a0, add_r(splat(v22 as u32), mul_r(a3, splat(776u32 as u32))), v12, a2);
	return v25;
}

/// `clif_rows_width`, called.
pub(super) unsafe fn i50cb894588851c61(cx: Cx, k: R<2>, a0: u64, a1: u32, a2: u32) -> u32 {
	let mut v2: R<2>;
	let mut v8: u32;
	let mut v11: u32;
	let mut v13: u32;
	let mut v15: u32;
	let mut v17: u32;
	let mut v22: u32;
	v2 = k;
	v8 = a1.wrapping_add(24u32);
	v11 = (((a0.wrapping_add(((v8 as u64))) as u64)) as *const u32).read_unaligned();
	v13 = (((v11 as i32)) as u32);
	v15 = (v8 & ((18446744073709551608u64 as u32)));
	v17 = v15.wrapping_add(v13.wrapping_mul(8u32));
	v22 = (((a0.wrapping_add(((v17.wrapping_add(a2.wrapping_mul(776u32)) as u64))) as u64)) as *const u32).read_unaligned();
	return v22;
}

/// `phase_kill`, called.
pub(super) unsafe fn i51057c4dd37f3b4a(cx: Cx, k: R<2>, a0: R<4>, a1: R<4>, a2: R<2>) {
	let mut v2: R<2>;
	let mut v18: u64;
	let mut v20: R<2>;
	let mut v21: R<2>;
	let mut v22: u64;
	let mut v24: R<2>;
	let mut v25: R<2>;
	let mut v26: R<2>;
	let mut v27: bool;
	let mut v29: R<4>;
	let mut v31: R<2>;
	let mut v32: R<2>;
	let mut v36: R<2>;
	let mut v38: R<2>;
	let mut v39: u32;
	let mut v40: R<2>;
	let mut v41: R<4>;
	let mut v43: R<2>;
	let mut v47: R<2>;
	let mut v48: R<2>;
	let mut v51: R<2>;
	let mut v52: R<2>;
	let mut v53: bool;
	let mut v57: R<4>;
	let mut v59: R<2>;
	let mut v62: R<2>;
	let mut v65: R<2>;
	let mut v66: R<2>;
	let mut v67: bool;
	let mut v69: R<4>;
	let mut v71: R<2>;
	let mut v74: R<2>;
	let mut v75: R<2>;
	let mut v77: R<4>;
	let mut v79: R<2>;
	let mut v80: R<2>;
	let mut v81: R<2>;
	let mut v83: R<4>;
	let mut v85: R<2>;
	let mut v87: R<2>;
	let mut v88: R<2>;
	let mut v89: R<2>;
	let mut v90: bool;
	let mut v92: R<2>;
	let mut v94: R<2>;
	let mut v97: R<2>;
	let mut v98: R<2>;
	let mut v99: R<2>;
	let mut v100: bool;
	let mut v102: R<4>;
	let mut v104: R<2>;
	let mut v107: R<4>;
	let mut v109: R<2>;
	let mut v112: R<4>;
	let mut v113: R<2>;
	let mut v114: R<2>;
	v2 = k;
	v18 = (l64(a0)[first(&v2)] as u64);
	v20 = eq64(a0, splat64(v18 as u64));
	v21 = bic_r(v2, v20);
	v22 = (l64(a1)[first(&v2)] as u64);
	v24 = eq64(a1, splat64(v22 as u64));
	v25 = bic_r(v2, v24);
	v26 = orr_r(v21, v25);
	v27 = any(&v26);
	if v27 {
		'b5: {
			v29 = lda_u64(a1, v2);
			v31 = lda_u32(add64(a1, splat64(36u64 as u64)), v2);
			v32 = mul_r(splat(4u32 as u32), a2);
			v36 = lda_u32(add64(v29, cat_w(add_r(v31, v32), R([vdupq_n_u32(0); 2]))), v2);
			v38 = lda_u32(add64(a0, splat64(208u64 as u64)), v2);
			v39 = (words2(v38)[first(&v2)] as u32);
			v40 = ic79b7c192c382ac9(Cx { fp: cx.fp.wrapping_add(10752), ..cx }, v2, a0, v39, v36);
			v41 = lda_u64(a1, v2);
			v43 = lda_u32(add64(a1, splat64(40u64 as u64)), v2);
			v47 = lda_u32(add64(v41, cat_w(add_r(v43, v32), R([vdupq_n_u32(0); 2]))), v2);
			v48 = cne_r(v47, splat(1u32 as u32));
			v51 = and_r(v48, ceq_r(v40, splat(4294967295u32 as u32)));
			v52 = and_r(v2, v51);
			v53 = any(&v52);
			if v53 {
				v57 = lda_u64(a1, v52);
				{ let a = l64(add64(v57, splat64(8u64 as u64))); let xs = words2(splat(0u32 as u32)); let ys = words2(splat(2u32 as u32)); let b = bits(&v52); let mut o = [0; 8]; for j in 0..8 { if b >> j & 1 != 0 { o[j] = match AtomicU32::from_ptr(a[j] as *mut u32).compare_exchange((xs[j] as u32), (ys[j] as u32), Relaxed, Relaxed) { Ok(o) | Err(o) => o } as _; } } regs2(o) };
				break 'b5;
			} else {
				break 'b5;
			}
		}
		'b8: {
			v62 = ceq_r(v48, R([vdupq_n_u32(0); 2]));
			v65 = and_r(v62, cne_r(v40, splat(4294967295u32 as u32)));
			v66 = and_r(v2, v65);
			v67 = any(&v66);
			if v67 {
				v69 = lda_u64(a1, v66);
				{ let a = l64(add64(v69, splat64(8u64 as u64))); let xs = words2(splat(0u32 as u32)); let ys = words2(splat(3u32 as u32)); let b = bits(&v66); let mut o = [0; 8]; for j in 0..8 { if b >> j & 1 != 0 { o[j] = match AtomicU32::from_ptr(a[j] as *mut u32).compare_exchange((xs[j] as u32), (ys[j] as u32), Relaxed, Relaxed) { Ok(o) | Err(o) => o } as _; } } regs2(o) };
				break 'b8;
			} else {
				break 'b8;
			}
		}
		'b11: {
			v74 = v62;
			v75 = and_r(v2, v74);
			v77 = lda_u64(add64(a0, splat64(176u64 as u64)), v75);
			v79 = and_r(v62, ne64(v77, splat64(0u64 as u64)));
			v80 = v79;
			v81 = and_r(v2, v80);
			v83 = lda_u64(add64(a0, splat64(184u64 as u64)), v81);
			v85 = lda_u32(add64(v83, splat64(8u64 as u64)), v81);
			v87 = and_r(v79, cne_r(v85, splat(0u32 as u32)));
			v88 = v87;
			v89 = and_r(v2, v88);
			v90 = any(&v89);
			if v90 {
				v92 = i8f1adb3a985ec588(Cx { fp: cx.fp.wrapping_add(10752), ..cx }, v89, a0, a1, a2);
				v94 = bsl_r(v89, ceq_r(v92, R([vdupq_n_u32(0); 2])), v87);
				v97 = v94;
				break 'b11;
			} else {
				v97 = v87;
				break 'b11;
			}
		}
		'b14: {
			v98 = v97;
			v99 = and_r(v2, v98);
			v100 = any(&v99);
			if v100 {
				v102 = lda_u64(a1, v99);
				{ let a = l64(add64(v102, splat64(8u64 as u64))); let xs = words2(splat(0u32 as u32)); let ys = words2(splat(4u32 as u32)); let b = bits(&v99); let mut o = [0; 8]; for j in 0..8 { if b >> j & 1 != 0 { o[j] = match AtomicU32::from_ptr(a[j] as *mut u32).compare_exchange((xs[j] as u32), (ys[j] as u32), Relaxed, Relaxed) { Ok(o) | Err(o) => o } as _; } } regs2(o) };
				break 'b14;
			} else {
				break 'b14;
			}
		}
		v107 = lda_u64(a1, v2);
		v109 = lda_u32(add64(a1, splat64(44u64 as u64)), v2);
		v112 = add64(v107, cat_w(add_r(v109, v32), R([vdupq_n_u32(0); 2])));
		v113 = v48;
		v114 = bic_r(v2, v113);
		sta_u32(v112, v2, bsl_r(v114, splat(4294967295u32 as u32), v40));
		return ;
	} else {
		i0ac67e9c110678d7(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v2, v18, v22, a2);
		return ;
	}
}

/// `po_waits_on`, called.
pub(super) unsafe fn i5164278e73776e8a(cx: Cx, k: R<2>, a0: R<4>, a1: R<4>, a2: R<2>, a3: R<4>, a4: bool, a5: R<2>, a6: R<4>) -> R<2> {
	let mut v4: R<2>;
	let mut v12: R<2>;
	let mut v16: bool;
	let mut v17: u64;
	let mut v19: R<2>;
	let mut v20: R<2>;
	let mut v21: u64;
	let mut v23: R<2>;
	let mut v24: R<2>;
	let mut v25: R<2>;
	let mut v26: bool;
	let mut v33: R<2>;
	let mut v34: R<2>;
	let mut v35: R<2>;
	let mut v36: R<2>;
	let mut v29: R<2>;
	let mut v31: R<2>;
	let mut v37: bool;
	let mut v45: R<2>;
	let mut v47: R<2>;
	let mut v48: R<2>;
	let mut v49: bool;
	let mut v39: R<2>;
	let mut v40: R<2>;
	let mut v52: R<2>;
	let mut v53: R<2>;
	let mut v54: R<2>;
	let mut v41: R<2>;
	let mut v42: R<2>;
	let mut v61: R<2>;
	let mut v64: R<2>;
	let mut v65: R<2>;
	let mut v66: R<2>;
	let mut v67: R<2>;
	let mut v68: bool;
	let mut v70: R<2>;
	let mut v72: R<2>;
	let mut v75: R<2>;
	let mut v76: R<2>;
	let mut v77: R<2>;
	let mut v78: R<2>;
	let mut v79: R<2>;
	let mut v80: bool;
	let mut v82: R<2>;
	let mut v83: R<2>;
	let mut v84: bool;
	let mut v87: R<2>;
	let mut v88: R<2>;
	let mut v92: R<4>;
	let mut v94: R<2>;
	let mut v95: R<2>;
	let mut v96: R<2>;
	let mut v97: R<2>;
	let mut v98: R<2>;
	let mut v99: R<2>;
	let mut v100: R<2>;
	let mut v103: R<2>;
	let mut v104: R<2>;
	let mut v105: R<2>;
	let mut v89: R<2>;
	let mut v90: bool;
	let mut v106: R<2>;
	let mut v107: R<2>;
	let mut v108: bool;
	let mut v147: R<2>;
	let mut v110: R<2>;
	let mut v113: R<2>;
	let mut v114: R<2>;
	let mut v115: R<2>;
	let mut v116: R<2>;
	let mut v117: bool;
	let mut v120: R<2>;
	let mut v121: R<2>;
	let mut v122: bool;
	let mut v125: R<4>;
	let mut v126: u32;
	let mut v127: R<2>;
	let mut v128: R<2>;
	let mut v129: R<2>;
	let mut v130: R<2>;
	let mut v131: R<4>;
	let mut v134: R<2>;
	let mut v135: R<2>;
	let mut v136: R<2>;
	let mut v137: R<2>;
	let mut v138: R<2>;
	let mut v139: bool;
	let mut v143: R<2>;
	'b4: {
		v4 = k;
		v12 = R([vdupq_n_u32(0); 2]);
		v16 = false;
		v17 = (l64(a0)[first(&v4)] as u64);
		v19 = eq64(a0, splat64(v17 as u64));
		v20 = bic_r(v4, v19);
		v21 = (l64(a1)[first(&v4)] as u64);
		v23 = eq64(a1, splat64(v21 as u64));
		v24 = bic_r(v4, v23);
		v25 = orr_r(v20, v24);
		v26 = any(&v25);
		if v26 {
			(v33, v34, v35, v36) = (v4, splat(0u32 as u32), v12, splat(if v16 { u32::MAX } else { 0 }));
			'l3: loop {
				'b9: {
					v37 = any(&v33);
					if v37 {
						v45 = lda_u32(add64(a1, splat64(52u64 as u64)), v33);
						v47 = clt_r(v34, v45);
						v48 = and_r(v33, v47);
						v49 = any(&v48);
						if v49 {
							'b12: {
								v52 = ceq_r(v34, a2);
								v53 = v52;
								v54 = bic_r(v48, v53);
								if a4 {
									v61 = bsl_r(v54, eq64(and_r(shrv64(a3, and_r(lo::<2, 4>(cat_w(v34, R([vdupq_n_u32(0); 2]))), splat(63))), splat64(1u64 as u64)), splat64(0u64 as u64)), splat(if a4 { u32::MAX } else { 0 }));
									v64 = v61;
									break 'b12;
								} else {
									v64 = splat(if a4 { u32::MAX } else { 0 });
									break 'b12;
								}
							}
							'b15: {
								v65 = orr_r(v52, v64);
								v66 = v65;
								v67 = bic_r(v48, v66);
								v68 = any(&v67);
								if v68 {
									v70 = ica1416406ede50d4(Cx { fp: cx.fp.wrapping_add(11776), ..cx }, v67, a0, a1, v34);
									v72 = bsl_r(v67, ceq_r(v70, R([vdupq_n_u32(0); 2])), v65);
									v75 = v72;
									break 'b15;
								} else {
									v75 = v65;
									break 'b15;
								}
							}
							'b20: {
								v76 = v75;
								v77 = and_r(v48, v76);
								v78 = bic_r(v48, v77);
								v79 = bic_r(v78, v35);
								v80 = any(&v79);
								if v80 {
									'b21: {
										v82 = a5;
										v83 = and_r(v79, v82);
										v84 = any(&v83);
										if v84 {
											v92 = i0b8fb8b12fe1b723(Cx { fp: cx.fp.wrapping_add(11776), ..cx }, v83, a0, a1, v34);
											v94 = eq64(v92, a6);
											v95 = and_r(v83, v94);
											v96 = bsl_r(v95, splat(if true { u32::MAX } else { 0 }), v36);
											v97 = orr_r(v35, v95);
											v98 = bic_r(v83, v77);
											v99 = bic_r(v98, v97);
											v100 = orr_r(v77, v99);
											(v103, v104, v105) = (v100, v97, v96);
											break 'b21;
										} else {
											(v103, v104, v105) = (v77, v35, v36);
											break 'b21;
										}
									}
									v106 = bic_r(v79, v103);
									v107 = bic_r(v106, v104);
									v108 = any(&v107);
									if v108 {
										v110 = i08220912895d0ddb(Cx { fp: cx.fp.wrapping_add(11776), ..cx }, v107, a0, a1, v34);
										(v113, v114, v115, v116) = (v107, splat(0u32 as u32), v105, v104);
										'l26: loop {
											v117 = any(&v113);
											if v117 {
												v120 = clt_r(v114, v110);
												v121 = and_r(v113, v120);
												v122 = any(&v121);
												if v122 {
													v125 = fla(cx.fp as u64 + 11008, 8);
													v126 = (words2(v114)[first(&v121)] as u32);
													v127 = i1ed3d6c7ead5a5ac(Cx { fp: cx.fp.wrapping_add(11776), ..cx }, v121, a0, a1, v34, v126, v125);
													v128 = ceq_r(v127, splat(1u32 as u32));
													v129 = v128;
													v130 = and_r(v121, v129);
													v131 = ld64n((cx.fp as u64 + 11008) as u64);
													v134 = and_r(v128, eq64(v131, a6));
													v135 = and_r(v121, v134);
													v136 = bsl_r(v135, splat(if true { u32::MAX } else { 0 }), v115);
													v137 = orr_r(v116, v135);
													v138 = bic_r(v121, v137);
													v139 = any(&v138);
													if v139 {
														v143 = bsl_r(v138, add_r(v114, splat(1u32 as u32)), v114);
														(v113, v114, v115, v116) = (v138, v143, v136, v137);
														continue 'l26;
													} else {
														(v87, v88) = (v137, v136);
														break 'b20;
													}
												} else {
													(v87, v88) = (v116, v115);
													break 'b20;
												}
											} else {
												(v87, v88) = (v116, v115);
												break 'b20;
											}
										}
									} else {
										(v87, v88) = (v104, v105);
										break 'b20;
									}
								} else {
									(v87, v88) = (v35, v36);
									break 'b20;
								}
							}
							v89 = bic_r(v48, v87);
							v90 = any(&v89);
							if v90 {
								v147 = bsl_r(v89, add_r(v34, splat(1u32 as u32)), v34);
								(v33, v34, v35, v36) = (v89, v147, v87, v88);
								continue 'l3;
							} else {
								(v39, v40) = (v87, v88);
								break 'b9;
							}
						} else {
							(v39, v40) = (v35, v36);
							break 'b9;
						}
					} else {
						(v39, v40) = (v35, v36);
						break 'b9;
					}
				}
				v41 = bic_r(v4, v39);
				v42 = bsl_r(v41, splat(if false { u32::MAX } else { 0 }), v40);
				v31 = v42;
				break 'b4;
			}
		} else {
			v29 = i863a4d718c03d241(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v4, v17, v21, a2, a3, a4, a5, a6);
			v31 = v29;
			break 'b4;
		}
	}
	return v31;
}

/// `phase_bloom_open`, called.
pub(super) unsafe fn i51644e7000f732ef(cx: Cx, k: R<2>, a0: R<4>, a1: u64, a2: R<4>, a3: u64) {
	let mut v0: R<2>;
	let mut v5: R<2>;
	let mut v17: u64;
	let mut v19: R<2>;
	let mut v20: R<2>;
	let mut v21: u64;
	let mut v23: R<2>;
	let mut v24: R<2>;
	let mut v25: R<2>;
	let mut v26: bool;
	let mut v28: R<4>;
	let mut v29: R<4>;
	let mut v30: R<2>;
	let mut v34: R<2>;
	let mut v35: R<2>;
	let mut v36: R<2>;
	let mut v37: bool;
	let mut v40: R<2>;
	let mut v41: R<2>;
	let mut v42: bool;
	let mut v46: R<2>;
	let mut v49: R<2>;
	let mut v52: R<2>;
	let mut v53: R<2>;
	let mut v54: bool;
	let mut v69: R<2>;
	let mut v70: R<2>;
	let mut v71: bool;
	let mut v75: R<2>;
	let mut v56: R<2>;
	let mut v58: R<2>;
	let mut v59: R<2>;
	let mut v62: R<2>;
	let mut v63: R<2>;
	let mut v64: R<2>;
	let mut v65: R<2>;
	let mut v66: bool;
	let mut v79: R<4>;
	let mut v80: R<2>;
	let mut v82: R<2>;
	let mut v84: R<4>;
	let mut v91: R<2>;
	v0 = k;
	v5 = R([vdupq_n_u32(0); 2]);
	v17 = (l64(a0)[first(&v0)] as u64);
	v19 = eq64(a0, splat64(v17 as u64));
	v20 = bic_r(v0, v19);
	v21 = (l64(a2)[first(&v0)] as u64);
	v23 = eq64(a2, splat64(v21 as u64));
	v24 = bic_r(v0, v23);
	v25 = orr_r(v20, v24);
	v26 = any(&v25);
	if v26 {
		v28 = add64(a0, splat64(184u64 as u64));
		v29 = lda_u64(v28, v0);
		v30 = ia26e856bc409ef3f(Cx { fp: cx.fp.wrapping_add(24576), ..cx }, v0, v29);
		(v34, v35, v36) = (v0, splat(0u32 as u32), v5);
		'l3: loop {
			v37 = any(&v34);
			if v37 {
				v40 = clt_r(v35, v30);
				v41 = and_r(v34, v40);
				v42 = any(&v41);
				if v42 {
					v46 = lda_u32(add64(a2, splat64(220u64 as u64)), v41);
					v49 = R(core::array::from_fn(|r| vshlq_u32(add_r(mul_r(v46, splat(10u32 as u32)), splat(63u32 as u32)).0[r], vdupq_n_s32(-6))));
					(v52, v53) = (v41, splat(1u32 as u32));
					'l8: loop {
						'b13: {
							v54 = any(&v52);
							if v54 {
								v69 = clt_r(v53, v49);
								v70 = and_r(v52, v69);
								v71 = any(&v70);
								if v71 {
									v75 = bsl_r(v70, mul_r(v53, splat(2u32 as u32)), v53);
									(v52, v53) = (v70, v75);
									continue 'l8;
								} else {
									break 'b13;
								}
							} else {
								break 'b13;
							}
						}
						'b16: {
							v56 = i1af5e04cfe98e00b(Cx { fp: cx.fp.wrapping_add(24576), ..cx }, v41, a3, 1u32, 64u32, 64u32);
							v58 = id978111053e586c1(Cx { fp: cx.fp.wrapping_add(24576), ..cx }, v41, a3, 1u32, mul_r(splat(8u32 as u32), v53), 64u32);
							v59 = ceq_r(v56, splat(4294967295u32 as u32));
							v62 = orr_r(v59, ceq_r(v58, splat(4294967295u32 as u32)));
							v63 = and_r(v41, v62);
							v64 = orr_r(v36, v63);
							v65 = bic_r(v41, v64);
							v66 = any(&v65);
							if v66 {
								i53410e3ed883f9be(Cx { fp: cx.fp.wrapping_add(24576), ..cx }, v65, a1, v56, v58, v53, 8u32);
								v79 = lda_u64(v28, v65);
								v80 = ib61c2624ba978b92(Cx { fp: cx.fp.wrapping_add(24576), ..cx }, v65, v79, v35);
								v82 = add_r(splat(400u32 as u32), mul_r(splat(8u32 as u32), v80));
								v84 = add64(splat64(a1 as u64), cat_w(v82, R([vdupq_n_u32(0); 2])));
								{ let i = words2(v82); stj_u64(v65, cat_w(v56, R([vdupq_n_u32(0); 2])), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
								break 'b16;
							} else {
								break 'b16;
							}
						}
						if v66 {
							v91 = bsl_r(v65, add_r(v35, splat(1u32 as u32)), v35);
							(v34, v35, v36) = (v65, v91, v64);
							continue 'l3;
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
		}
	} else {
		ie86a747d86d95fd8(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v0, v17, a1, v21, a3);
		return ;
	}
}

/// `enc_rel`, called.
pub(super) unsafe fn i518c544062c69c68(cx: Cx, k: R<2>, a0: u64, a1: R<2>, a2: R<2>) -> R<2> {
	let mut v2: R<2>;
	let mut v12: R<2>;
	let mut v13: R<2>;
	let mut v14: R<2>;
	let mut v15: bool;
	let mut v21: R<2>;
	let mut v22: R<2>;
	let mut v23: R<2>;
	let mut v19: R<2>;
	let mut v24: bool;
	let mut v36: R<2>;
	let mut v37: R<2>;
	let mut v40: R<2>;
	let mut v41: R<2>;
	let mut v42: bool;
	let mut v26: R<2>;
	let mut v45: R<2>;
	let mut v46: R<2>;
	let mut v47: R<2>;
	let mut v50: R<2>;
	let mut v54: R<2>;
	let mut v55: R<2>;
	let mut v56: bool;
	let mut v28: R<2>;
	let mut v29: R<2>;
	let mut v31: u8;
	let mut v60: R<2>;
	let mut v65: u32;
	let mut v67: R<2>;
	'b4: {
		v2 = k;
		v12 = ceq_r(a2, splat(0u32 as u32));
		v13 = and_r(v2, v12);
		v14 = bic_r(v2, v13);
		v15 = any(&v14);
		if v15 {
			(v21, v22, v23) = (v14, splat(0u32 as u32), splat(if false { u32::MAX } else { 0 }));
			'l3: loop {
				'b9: {
					v24 = any(&v21);
					if v24 {
						v36 = clt_r(a1, splat(8u32 as u32));
						v37 = bic_r(v21, v36);
						v40 = clt_r(v22, bsl_r(v37, splat(8u32 as u32), a1));
						v41 = and_r(v21, v40);
						v42 = any(&v41);
						if v42 {
							v45 = v23;
							v46 = bic_r(v41, v45);
							v47 = add_r(splat(48u32 as u32), v22);
							v50 = ld_u8(base_on(&v46, 0u64.wrapping_add((a0 as u64))), ix_on(v46, v47), 1);
							v54 = bsl_r(v41, orr_r(v23, ceq_r(v50, a2)), v23);
							v55 = bic_r(v41, v13);
							v56 = any(&v55);
							if v56 {
								v60 = bsl_r(v55, add_r(v22, splat(1u32 as u32)), v22);
								(v21, v22, v23) = (v55, v60, v54);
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
					v28 = ceq_r(v26, R([vdupq_n_u32(0); 2]));
					v29 = bic_r(v14, v28);
					v31 = (((base_on(&v29, (a0.wrapping_add(48u64) as u64)) as u64)) as *const u8).read_unaligned();
					if ((((v31 as u32)) == 0u32)) {
						v65 = 1u32;
						break 'b14;
					} else {
						v65 = 0u32;
						break 'b14;
					}
				}
				v67 = bsl_r(v14, bsl_r(v29, splat(v65 as u32), splat(2u32 as u32)), splat(0u32 as u32));
				v19 = v67;
				break 'b4;
			}
		} else {
			v19 = splat(0u32 as u32);
			break 'b4;
		}
	}
	return v19;
}

