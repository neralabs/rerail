//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use core::arch::aarch64::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::neon::w8::*;
use super::shared::*;

/// `ch_lower`, called.
pub(super) unsafe fn if20e78722691f2bb(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: R<2>, a3: R<2>, a4: R<2>, a5: u64, a6: R<2>, a7: bool) -> R<2> {
	let mut v24: R<2>;
	let mut v35: u32;
	let mut v41: i64;
	let mut v56: u32;
	let mut v58: u32;
	let mut v59: R<2>;
	let mut v61: R<2>;
	let mut v62: R<2>;
	let mut v63: R<2>;
	let mut v64: bool;
	let mut v66: R<4>;
	let mut v67: R<4>;
	let mut v68: R<4>;
	let mut v69: R<2>;
	let mut v71: u32;
	let mut v72: i64;
	let mut v74: u32;
	let mut v75: i64;
	let mut v76: R<2>;
	let mut v81: R<2>;
	let mut v82: R<2>;
	let mut v83: R<4>;
	let mut v84: R<4>;
	let mut v85: R<2>;
	let mut v86: R<2>;
	let mut v87: R<2>;
	let mut v88: R<2>;
	let mut v89: R<2>;
	let mut v79: R<2>;
	let mut v90: bool;
	let mut v167: R<2>;
	let mut v168: R<2>;
	let mut v169: bool;
	let mut v92: R<2>;
	let mut v93: R<2>;
	let mut v94: R<2>;
	let mut v95: R<2>;
	let mut v172: R<4>;
	let mut v173: R<4>;
	let mut v174: R<4>;
	let mut v175: R<4>;
	let mut v176: R<2>;
	let mut v177: R<4>;
	let mut v179: R<2>;
	let mut v180: R<2>;
	let mut v182: R<2>;
	let mut v183: R<2>;
	let mut v186: R<2>;
	let mut v187: R<2>;
	let mut v188: R<2>;
	let mut v189: R<2>;
	let mut v191: R<2>;
	let mut v192: R<2>;
	let mut v193: bool;
	let mut v96: R<2>;
	let mut v99: R<2>;
	let mut v100: i64;
	let mut v101: R<2>;
	let mut v102: R<2>;
	let mut v104: R<4>;
	let mut v107: R<2>;
	let mut v109: R<4>;
	let mut v112: R<2>;
	let mut v114: R<4>;
	let mut v115: R<2>;
	let mut v117: R<2>;
	let mut v119: R<4>;
	let mut v120: R<2>;
	let mut v122: R<2>;
	let mut v126: R<2>;
	let mut v128: R<4>;
	let mut v129: R<2>;
	let mut v130: R<2>;
	let mut v131: R<2>;
	let mut v132: R<2>;
	let mut v136: R<2>;
	let mut v138: R<4>;
	let mut v139: R<2>;
	let mut v143: R<2>;
	let mut v145: R<4>;
	let mut v147: R<2>;
	let mut v151: R<2>;
	let mut v155: R<2>;
	let mut v159: R<2>;
	let mut v163: R<2>;
	let mut v164: bool;
	let mut v196: R<2>;
	let mut v197: R<2>;
	let mut v200: R<2>;
	let mut v204: R<2>;
	let mut v208: R<2>;
	let mut v212: R<2>;
	let mut v216: R<2>;
	let mut v220: R<2>;
	let mut v224: R<2>;
	let mut v238: R<2>;
	let mut v239: R<2>;
	let mut v240: R<2>;
	let mut v241: R<2>;
	let mut v242: R<2>;
	let mut v230: R<2>;
	let mut v231: R<2>;
	let mut v232: R<2>;
	let mut v233: R<2>;
	let mut v234: R<2>;
	let mut v243: bool;
	let mut v235: R<2>;
	let mut v236: bool;
	let mut v252: R<2>;
	let mut v253: R<2>;
	let mut v254: bool;
	let mut v245: R<2>;
	let mut v246: R<2>;
	let mut v247: R<2>;
	let mut v381: R<2>;
	let mut v382: R<2>;
	let mut v383: R<4>;
	let mut v384: R<2>;
	let mut v385: R<2>;
	let mut v386: R<2>;
	let mut v387: R<2>;
	let mut v388: R<2>;
	let mut v389: R<2>;
	let mut v390: R<2>;
	let mut v257: R<2>;
	let mut v259: R<2>;
	let mut v260: R<2>;
	let mut v261: R<2>;
	let mut v262: R<2>;
	let mut v263: R<2>;
	let mut v264: bool;
	let mut v248: R<2>;
	let mut v249: bool;
	let mut v391: bool;
	let mut v267: R<4>;
	let mut v268: R<4>;
	let mut v269: R<2>;
	let mut v271: R<2>;
	let mut v273: R<2>;
	let mut v275: R<4>;
	let mut v278: R<2>;
	let mut v279: R<2>;
	let mut v280: R<2>;
	let mut v281: bool;
	let mut v284: R<2>;
	let mut v285: R<2>;
	let mut v286: R<2>;
	let mut v367: R<2>;
	let mut v374: R<2>;
	let mut v375: R<2>;
	let mut v376: R<2>;
	let mut v401: R<2>;
	let mut v402: R<2>;
	let mut v403: bool;
	let mut v393: R<2>;
	let mut v394: R<2>;
	let mut v395: R<2>;
	let mut v396: R<2>;
	let mut v290: R<4>;
	let mut v291: R<2>;
	let mut v293: R<2>;
	let mut v294: R<2>;
	let mut v295: R<2>;
	let mut v296: R<2>;
	let mut v299: R<2>;
	let mut v302: R<2>;
	let mut v303: R<2>;
	let mut v304: bool;
	let mut v307: R<2>;
	let mut v308: R<2>;
	let mut v287: R<2>;
	let mut v288: bool;
	let mut v406: R<2>;
	let mut v407: R<2>;
	let mut v408: R<2>;
	let mut v409: R<2>;
	let mut v410: R<2>;
	let mut v411: R<2>;
	let mut v412: R<2>;
	let mut v413: bool;
	let mut v397: R<2>;
	let mut v398: bool;
	let mut v325: R<2>;
	let mut v310: R<2>;
	let mut v311: R<2>;
	let mut v312: R<2>;
	let mut v313: R<2>;
	let mut v314: R<2>;
	let mut v316: R<2>;
	let mut v317: R<2>;
	let mut v318: R<2>;
	let mut v319: R<2>;
	let mut v320: R<2>;
	let mut v321: bool;
	let mut v364: R<2>;
	let mut v418: R<2>;
	let mut v448: R<2>;
	let mut v449: R<2>;
	let mut v450: R<2>;
	let mut v421: R<2>;
	let mut v1160: R<2>;
	let mut v1161: bool;
	let mut v328: R<2>;
	let mut v331: R<2>;
	let mut v332: R<2>;
	let mut v335: R<2>;
	let mut v339: R<2>;
	let mut v345: R<2>;
	let mut v347: R<4>;
	let mut v348: R<4>;
	let mut v353: R<2>;
	let mut v355: R<4>;
	let mut v356: R<4>;
	let mut v451: bool;
	let mut v425: R<4>;
	let mut v426: R<2>;
	let mut v427: R<4>;
	let mut v428: R<4>;
	let mut v430: R<4>;
	let mut v431: R<4>;
	let mut v432: R<4>;
	let mut v433: R<4>;
	let mut v434: R<2>;
	let mut v435: R<2>;
	let mut v436: R<2>;
	let mut v438: R<2>;
	let mut v439: R<2>;
	let mut v440: R<2>;
	let mut v442: R<2>;
	let mut v443: R<2>;
	let mut v446: R<2>;
	let mut v591: R<2>;
	let mut v592: R<2>;
	let mut v593: R<2>;
	let mut v594: R<2>;
	let mut v595: R<2>;
	let mut v596: R<2>;
	let mut v597: R<2>;
	let mut v1165: R<2>;
	let mut v1171: R<2>;
	let mut v1177: R<2>;
	let mut v1183: R<2>;
	let mut v1189: R<2>;
	let mut v1195: R<2>;
	let mut v1201: R<2>;
	let mut v1207: R<2>;
	let mut v1212: R<2>;
	let mut v1213: R<2>;
	let mut v1216: R<2>;
	let mut v1217: R<2>;
	let mut v457: R<2>;
	let mut v461: R<2>;
	let mut v462: R<2>;
	let mut v463: bool;
	let mut v453: R<2>;
	let mut v598: bool;
	let mut v1218: R<2>;
	let mut v1219: bool;
	let mut v469: R<2>;
	let mut v470: R<2>;
	let mut v471: R<2>;
	let mut v472: bool;
	let mut v454: R<2>;
	let mut v455: R<2>;
	let mut v491: R<2>;
	let mut v492: R<2>;
	let mut v493: R<2>;
	let mut v609: R<2>;
	let mut v610: R<2>;
	let mut v611: bool;
	let mut v600: R<2>;
	let mut v601: R<2>;
	let mut v602: R<2>;
	let mut v603: R<2>;
	let mut v604: R<2>;
	let mut v1222: R<2>;
	let mut v1228: R<2>;
	let mut v1234: R<2>;
	let mut v1240: R<2>;
	let mut v1246: R<2>;
	let mut v1252: R<2>;
	let mut v1258: R<2>;
	let mut v1264: R<2>;
	let mut v1265: R<2>;
	let mut v1266: R<2>;
	let mut v1267: R<2>;
	let mut v1268: R<2>;
	let mut v475: R<2>;
	let mut v476: R<2>;
	let mut v477: R<2>;
	let mut v480: R<2>;
	let mut v494: bool;
	let mut v614: R<4>;
	let mut v615: R<2>;
	let mut v617: R<2>;
	let mut v618: R<2>;
	let mut v619: R<2>;
	let mut v620: R<2>;
	let mut v621: R<2>;
	let mut v622: bool;
	let mut v605: R<2>;
	let mut v606: bool;
	let mut v1269: bool;
	let mut v481: R<2>;
	let mut v482: R<2>;
	let mut v483: R<2>;
	let mut v484: R<2>;
	let mut v485: bool;
	let mut v505: R<2>;
	let mut v508: R<2>;
	let mut v509: R<2>;
	let mut v510: bool;
	let mut v496: R<2>;
	let mut v625: R<4>;
	let mut v626: R<4>;
	let mut v627: R<2>;
	let mut v629: R<2>;
	let mut v630: R<2>;
	let mut v631: R<2>;
	let mut v632: R<2>;
	let mut v633: R<2>;
	let mut v634: bool;
	let mut v637: R<2>;
	let mut v638: R<2>;
	let mut v639: R<2>;
	let mut v640: R<2>;
	let mut v669: R<2>;
	let mut v670: R<2>;
	let mut v671: bool;
	let mut v674: R<2>;
	let mut v675: R<2>;
	let mut v676: R<2>;
	let mut v677: R<2>;
	let mut v678: R<2>;
	let mut v679: R<2>;
	let mut v680: R<2>;
	let mut v1278: R<2>;
	let mut v1279: R<2>;
	let mut v1280: bool;
	let mut v1271: R<2>;
	let mut v1272: R<2>;
	let mut v1273: R<2>;
	let mut v488: R<2>;
	let mut v517: R<2>;
	let mut v518: R<2>;
	let mut v519: R<2>;
	let mut v520: R<2>;
	let mut v521: bool;
	let mut v498: R<2>;
	let mut v501: R<2>;
	let mut v502: R<2>;
	let mut v503: bool;
	let mut v644: R<2>;
	let mut v645: R<2>;
	let mut v646: R<2>;
	let mut v647: bool;
	let mut v641: R<2>;
	let mut v642: bool;
	let mut v684: R<2>;
	let mut v685: R<2>;
	let mut v688: R<2>;
	let mut v681: R<2>;
	let mut v682: bool;
	let mut v1283: R<2>;
	let mut v1285: R<2>;
	let mut v1286: R<2>;
	let mut v1287: R<2>;
	let mut v1288: R<2>;
	let mut v1289: R<2>;
	let mut v1290: bool;
	let mut v1274: R<2>;
	let mut v1275: bool;
	let mut v525: R<2>;
	let mut v528: R<2>;
	let mut v529: R<4>;
	let mut v530: R<2>;
	let mut v533: R<2>;
	let mut v534: R<2>;
	let mut v535: bool;
	let mut v650: R<4>;
	let mut v651: R<2>;
	let mut v653: R<2>;
	let mut v656: R<2>;
	let mut v666: R<2>;
	let mut v689: R<2>;
	let mut v690: bool;
	let mut v1157: R<2>;
	let mut v1293: R<4>;
	let mut v1294: R<4>;
	let mut v1295: R<2>;
	let mut v1296: R<2>;
	let mut v1298: R<2>;
	let mut v1300: R<2>;
	let mut v1301: R<2>;
	let mut v1302: R<2>;
	let mut v1303: bool;
	let mut v1306: R<2>;
	let mut v1307: R<2>;
	let mut v1308: R<2>;
	let mut v1388: R<2>;
	let mut v1393: R<2>;
	let mut v538: R<2>;
	let mut v541: R<2>;
	let mut v542: R<2>;
	let mut v543: R<2>;
	let mut v657: R<2>;
	let mut v658: R<2>;
	let mut v659: R<2>;
	let mut v661: R<2>;
	let mut v662: R<2>;
	let mut v663: R<2>;
	let mut v699: R<2>;
	let mut v700: R<2>;
	let mut v701: R<2>;
	let mut v694: R<2>;
	let mut v695: R<2>;
	let mut v696: R<2>;
	let mut v697: R<2>;
	let mut v1312: R<4>;
	let mut v1313: R<2>;
	let mut v1315: R<2>;
	let mut v1316: R<2>;
	let mut v1317: R<2>;
	let mut v1318: R<2>;
	let mut v1319: R<2>;
	let mut v1320: R<2>;
	let mut v1323: R<2>;
	let mut v1326: R<2>;
	let mut v1327: R<2>;
	let mut v1330: R<2>;
	let mut v1331: R<2>;
	let mut v1332: R<2>;
	let mut v1333: R<2>;
	let mut v1309: R<2>;
	let mut v1310: bool;
	let mut v544: bool;
	let mut v702: bool;
	let mut v1335: R<2>;
	let mut v1336: R<2>;
	let mut v1337: R<2>;
	let mut v1338: R<2>;
	let mut v1339: R<2>;
	let mut v1341: R<2>;
	let mut v1342: R<2>;
	let mut v1343: R<2>;
	let mut v1344: R<2>;
	let mut v1345: R<2>;
	let mut v1346: bool;
	let mut v1383: R<2>;
	let mut v546: R<2>;
	let mut v549: R<2>;
	let mut v550: R<2>;
	let mut v551: bool;
	let mut v721: R<2>;
	let mut v724: R<2>;
	let mut v725: R<2>;
	let mut v726: bool;
	let mut v704: R<2>;
	let mut v760: R<2>;
	let mut v761: R<2>;
	let mut v762: R<2>;
	let mut v765: R<2>;
	let mut v766: R<2>;
	let mut v767: R<2>;
	let mut v768: R<2>;
	let mut v769: R<2>;
	let mut v770: R<2>;
	let mut v772: R<2>;
	let mut v774: R<2>;
	let mut v775: R<2>;
	let mut v777: R<2>;
	let mut v778: R<2>;
	let mut v779: bool;
	let mut v782: R<2>;
	let mut v783: R<2>;
	let mut v784: R<2>;
	let mut v785: R<2>;
	let mut v786: R<2>;
	let mut v1350: R<2>;
	let mut v1352: R<2>;
	let mut v1358: R<2>;
	let mut v1364: R<2>;
	let mut v1366: R<4>;
	let mut v1367: R<4>;
	let mut v1372: R<2>;
	let mut v1374: R<4>;
	let mut v1375: R<4>;
	let mut v554: R<2>;
	let mut v557: R<2>;
	let mut v558: R<2>;
	let mut v559: R<2>;
	let mut v560: R<2>;
	let mut v561: R<2>;
	let mut v562: R<2>;
	let mut v563: bool;
	let mut v731: R<2>;
	let mut v733: R<4>;
	let mut v734: R<2>;
	let mut v736: R<2>;
	let mut v737: R<2>;
	let mut v738: R<2>;
	let mut v739: bool;
	let mut v705: R<2>;
	let mut v707: R<2>;
	let mut v708: R<2>;
	let mut v709: R<2>;
	let mut v710: R<2>;
	let mut v711: R<2>;
	let mut v713: R<2>;
	let mut v714: R<2>;
	let mut v715: R<2>;
	let mut v716: R<2>;
	let mut v717: R<2>;
	let mut v718: R<2>;
	let mut v719: R<2>;
	let mut v790: R<2>;
	let mut v793: R<2>;
	let mut v794: R<2>;
	let mut v795: R<2>;
	let mut v796: bool;
	let mut v787: R<2>;
	let mut v788: bool;
	let mut v566: R<2>;
	let mut v567: R<4>;
	let mut v570: R<4>;
	let mut v742: R<2>;
	let mut v745: R<2>;
	let mut v748: R<2>;
	let mut v799: R<2>;
	let mut v800: R<2>;
	let mut v801: bool;
	let mut v804: R<2>;
	let mut v834: R<2>;
	let mut v837: R<2>;
	let mut v838: R<2>;
	let mut v839: bool;
	let mut v571: R<4>;
	let mut v576: R<2>;
	let mut v578: R<2>;
	let mut v581: R<2>;
	let mut v582: R<2>;
	let mut v583: R<2>;
	let mut v584: R<2>;
	let mut v585: bool;
	let mut v749: R<2>;
	let mut v750: R<2>;
	let mut v751: R<2>;
	let mut v752: R<2>;
	let mut v753: bool;
	let mut v818: R<2>;
	let mut v819: R<2>;
	let mut v820: R<2>;
	let mut v821: bool;
	let mut v824: R<2>;
	let mut v807: R<2>;
	let mut v808: R<2>;
	let mut v809: R<2>;
	let mut v810: R<2>;
	let mut v813: R<2>;
	let mut v814: R<2>;
	let mut v816: R<2>;
	let mut v843: R<2>;
	let mut v844: R<2>;
	let mut v845: bool;
	let mut v848: R<2>;
	let mut v849: R<2>;
	let mut v850: R<2>;
	let mut v588: R<2>;
	let mut v756: R<2>;
	let mut v827: R<2>;
	let mut v828: R<2>;
	let mut v831: R<2>;
	let mut v825: R<2>;
	let mut v902: R<2>;
	let mut v903: R<2>;
	let mut v905: R<2>;
	let mut v906: R<2>;
	let mut v908: R<2>;
	let mut v909: R<2>;
	let mut v913: R<2>;
	let mut v916: R<2>;
	let mut v852: R<2>;
	let mut v858: R<2>;
	let mut v860: R<4>;
	let mut v865: R<2>;
	let mut v871: R<2>;
	let mut v873: R<4>;
	let mut v875: R<2>;
	let mut v881: R<2>;
	let mut v883: R<4>;
	let mut v884: R<4>;
	let mut v889: R<2>;
	let mut v891: R<4>;
	let mut v896: R<2>;
	let mut v1011: R<2>;
	let mut v1012: R<2>;
	let mut v1013: R<2>;
	let mut v832: R<2>;
	let mut v918: R<2>;
	let mut v919: R<2>;
	let mut v920: bool;
	let mut v1014: bool;
	let mut v922: R<4>;
	let mut v923: R<2>;
	let mut v924: R<2>;
	let mut v925: R<2>;
	let mut v926: R<2>;
	let mut v927: bool;
	let mut v930: R<2>;
	let mut v1033: R<2>;
	let mut v1034: R<2>;
	let mut v1035: bool;
	let mut v1016: R<2>;
	let mut v937: R<4>;
	let mut v938: R<4>;
	let mut v939: R<2>;
	let mut v941: R<2>;
	let mut v944: R<2>;
	let mut v932: R<2>;
	let mut v933: R<2>;
	let mut v934: R<2>;
	let mut v935: bool;
	let mut v1038: R<4>;
	let mut v1039: R<2>;
	let mut v1040: R<4>;
	let mut v1041: R<4>;
	let mut v1042: R<2>;
	let mut v1043: R<2>;
	let mut v1045: R<2>;
	let mut v1047: R<2>;
	let mut v1049: R<4>;
	let mut v1052: R<2>;
	let mut v1053: R<2>;
	let mut v1054: bool;
	let mut v1019: R<2>;
	let mut v1026: R<2>;
	let mut v1028: R<2>;
	let mut v1029: R<2>;
	let mut v1030: R<2>;
	let mut v945: R<2>;
	let mut v946: R<2>;
	let mut v947: bool;
	let mut v996: R<2>;
	let mut v999: R<2>;
	let mut v1057: R<4>;
	let mut v1058: R<2>;
	let mut v1059: R<2>;
	let mut v1062: R<2>;
	let mut v1063: R<2>;
	let mut v1064: R<2>;
	let mut v1065: R<2>;
	let mut v1068: R<2>;
	let mut v1070: R<4>;
	let mut v1071: R<2>;
	let mut v1072: R<2>;
	let mut v1073: bool;
	let mut v1076: R<2>;
	let mut v1077: R<2>;
	let mut v949: R<4>;
	let mut v950: R<4>;
	let mut v951: R<2>;
	let mut v953: R<2>;
	let mut v954: R<2>;
	let mut v955: bool;
	let mut v1004: R<2>;
	let mut v1005: R<2>;
	let mut v1006: R<2>;
	let mut v1007: R<2>;
	let mut v1009: R<2>;
	let mut v1116: R<2>;
	let mut v1117: R<2>;
	let mut v1118: R<2>;
	let mut v1119: R<2>;
	let mut v1120: R<2>;
	let mut v1121: R<2>;
	let mut v1122: bool;
	let mut v1078: R<2>;
	let mut v1080: R<2>;
	let mut v1083: R<2>;
	let mut v1084: R<2>;
	let mut v1087: R<2>;
	let mut v1091: R<2>;
	let mut v1097: R<2>;
	let mut v1099: R<4>;
	let mut v1100: R<4>;
	let mut v1105: R<2>;
	let mut v1107: R<4>;
	let mut v1108: R<4>;
	let mut v1113: R<2>;
	let mut v1114: bool;
	let mut v960: R<2>;
	let mut v963: R<2>;
	let mut v965: R<2>;
	let mut v966: R<2>;
	let mut v967: R<2>;
	let mut v968: R<2>;
	let mut v969: bool;
	let mut v1126: R<2>;
	let mut v1129: R<2>;
	let mut v1130: R<2>;
	let mut v1131: R<2>;
	let mut v1132: bool;
	let mut v1153: R<2>;
	let mut v973: R<2>;
	let mut v975: R<2>;
	let mut v976: R<2>;
	let mut v978: R<2>;
	let mut v979: R<2>;
	let mut v981: R<2>;
	let mut v982: R<2>;
	let mut v987: R<2>;
	let mut v990: R<2>;
	let mut v1135: R<2>;
	let mut v1138: R<2>;
	let mut v991: R<2>;
	let mut v992: R<2>;
	let mut v993: R<2>;
	let mut v1139: bool;
	let mut v1142: R<2>;
	let mut v1143: R<2>;
	let mut v1146: R<2>;
	let mut v1149: R<2>;
	'b4: {
		v24 = k;
		v35 = 0u32;
		v41 = 0i64;
		v56 = (((a0.wrapping_add(176u64) as u64)) as *const u32).read_unaligned();
		v58 = (((a0.wrapping_add(180u64) as u64)) as *const u32).read_unaligned();
		v59 = ie6cc8aa9dd10ba01(Cx { fp: cx.fp.wrapping_add(19968), ..cx }, v24, a0, a2);
		v61 = ceq_r(v59, splat(4294967295u32 as u32));
		v62 = and_r(v24, v61);
		v63 = bic_r(v24, v62);
		v64 = any(&v63);
		if v64 {
			v66 = iff72d96e81eea049(Cx { fp: cx.fp.wrapping_add(19968), ..cx }, v63, a0, v56, a2, 0u32);
			v67 = iff72d96e81eea049(Cx { fp: cx.fp.wrapping_add(19968), ..cx }, v63, a0, v56, a2, 1u32);
			v68 = iff72d96e81eea049(Cx { fp: cx.fp.wrapping_add(19968), ..cx }, v63, a0, v56, a2, 2u32);
			v69 = ie339ce12873b8f26(Cx { fp: cx.fp.wrapping_add(19968), ..cx }, v63, a0, a1, v66, v67);
			v71 = (((a1.wrapping_add(424u64) as u64)) as *const u32).read_unaligned();
			v72 = (v71 as i64);
			v74 = (((a1.wrapping_add(420u64) as u64)) as *const u32).read_unaligned();
			v75 = (v74 as i64);
			v76 = iea90b8ad9f4fdc66(Cx { fp: cx.fp.wrapping_add(19968), ..cx }, v63, a0, v66, v67, true, (0i64 as i64), (0i64 as i64));
			(v81, v82, v83, v84, v85, v86, v87, v88, v89) = (v63, v76, splat64((0i64 as i64) as u64), splat64((0i64 as i64) as u64), splat(if true { u32::MAX } else { 0 }), splat(0u32 as u32), splat(4294967295u32 as u32), splat(0u32 as u32), splat(4294967295u32 as u32));
			'l3: loop {
				'b9: {
					v90 = any(&v81);
					if v90 {
						v167 = cne_r(v82, splat(4294967295u32 as u32));
						v168 = and_r(v81, v167);
						v169 = any(&v168);
						if v169 {
							v172 = iff72d96e81eea049(Cx { fp: cx.fp.wrapping_add(27648), ..cx }, v168, a0, v58, v82, 2u32);
							v173 = bsl_w(v168, v172, v83);
							v174 = iff72d96e81eea049(Cx { fp: cx.fp.wrapping_add(27648), ..cx }, v168, a0, v58, v82, 3u32);
							v175 = bsl_w(v168, v174, v84);
							v176 = bsl_r(v168, splat(if false { u32::MAX } else { 0 }), v85);
							v177 = iff72d96e81eea049(Cx { fp: cx.fp.wrapping_add(19968), ..cx }, v168, a0, v58, v82, 4u32);
							v179 = ne64(v177, splat64(v72 as u64));
							v180 = and_r(v168, v179);
							v182 = bsl_r(v180, add_r(v86, splat(1u32 as u32)), v86);
							v183 = cgt_r(a3, splat(0u32 as u32));
							v186 = and_r(v183, ceq_r(v182, a3));
							v187 = and_r(v180, v186);
							v188 = bsl_r(v187, v82, v87);
							v189 = bsl_r(v187, v88, v89);
							v191 = bsl_r(v168, add_r(v88, splat(1u32 as u32)), v88);
							v192 = bic_r(v168, v62);
							v193 = any(&v192);
							if v193 {
								v196 = i66350b49c0413608(Cx { fp: cx.fp.wrapping_add(19968), ..cx }, v192, a0, v66, v67, v176, v173, v175);
								v197 = bsl_r(v192, v196, v82);
								(v81, v82, v83, v84, v85, v86, v87, v88, v89) = (v192, v197, v173, v175, v176, v182, v188, v191, v189);
								continue 'l3;
							} else {
								(v92, v93, v94, v95) = (v182, v189, v191, v188);
								break 'b9;
							}
						} else {
							(v92, v93, v94, v95) = (v86, v89, v88, v87);
							break 'b9;
						}
					} else {
						(v92, v93, v94, v95) = (v86, v89, v88, v87);
						break 'b9;
					}
				}
				'b15: {
					v96 = ceq_r(v69, R([vdupq_n_u32(0); 2]));
					v99 = and_r(v96, ceq_r(a3, add_r(v92, splat(1u32 as u32))));
					v100 = ((-1i64 as i32) as i64);
					v101 = i62f03dad731c827b(Cx { fp: cx.fp.wrapping_add(19968), ..cx }, v63, a0, v66, v67, v100, v100);
					v102 = add_r(a4, splat(0u32 as u32));
					v104 = add64(splat64(a1 as u64), cat_w(v102, R([vdupq_n_u32(0); 2])));
					{ let i = words2(v102); stj_u32(v63, (lo::<2, 4>(v66)), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
					v107 = add_r(a4, splat(4u32 as u32));
					v109 = add64(splat64(a1 as u64), cat_w(v107, R([vdupq_n_u32(0); 2])));
					{ let i = words2(v107); stj_u32(v63, (lo::<2, 4>(v67)), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
					v112 = add_r(a4, splat(8u32 as u32));
					v114 = add64(splat64(a1 as u64), cat_w(v112, R([vdupq_n_u32(0); 2])));
					v115 = lo::<2, 4>(v68);
					{ let i = words2(v112); stj_u32(v63, v115, |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
					v117 = add_r(a4, splat(12u32 as u32));
					v119 = add64(splat64(a1 as u64), cat_w(v117, R([vdupq_n_u32(0); 2])));
					v120 = icca73e4fae686e95(Cx { fp: cx.fp.wrapping_add(19968), ..cx }, v63, a0, v66);
					{ let i = words2(v117); stj_u32(v63, v120, |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
					v122 = add_r(a4, splat(16u32 as u32));
					{ let i = words2(v122); stj_u32(v63, v93, |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
					v126 = add_r(a4, splat(20u32 as u32));
					v128 = add64(splat64(a1 as u64), cat_w(v126, R([vdupq_n_u32(0); 2])));
					v129 = v69;
					v130 = bic_r(v63, v129);
					v131 = v99;
					v132 = bic_r(v130, v131);
					{ let i = words2(v126); stj_u32(v63, bsl_r(v130, bsl_r(v132, splat(1u32 as u32), splat(2u32 as u32)), splat(0u32 as u32)), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
					v136 = add_r(a4, splat(24u32 as u32));
					v138 = add64(splat64(a1 as u64), cat_w(v136, R([vdupq_n_u32(0); 2])));
					v139 = bic_r(v63, v131);
					{ let i = words2(v136); stj_u32(v63, add_r(v94, bsl_r(v139, splat(0u32 as u32), splat(1u32 as u32))), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
					v143 = add_r(a4, splat(28u32 as u32));
					v145 = add64(splat64(a1 as u64), cat_w(v143, R([vdupq_n_u32(0); 2])));
					{ let i = words2(v143); stj_u32(v63, splat(0u32 as u32), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
					v147 = add_r(a4, splat(32u32 as u32));
					{ let i = words2(v147); stj_u32(v63, v101, |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
					v151 = add_r(a4, splat(36u32 as u32));
					{ let i = words2(v151); stj_u32(v63, a2, |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
					v155 = add_r(a4, splat(40u32 as u32));
					{ let i = words2(v155); stj_u32(v63, a3, |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
					v159 = add_r(a4, splat(44u32 as u32));
					{ let i = words2(v159); stj_u32(v63, splat(0u32 as u32), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
					v163 = and_r(v63, v131);
					v164 = any(&v163);
					if v164 {
						v200 = add_r(a4, splat(48u32 as u32));
						{ let i = words2(v200); stj_u32(v163, splat(7u32 as u32), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
						v204 = add_r(a4, splat(52u32 as u32));
						{ let i = words2(v204); stj_u32(v163, v115, |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
						v208 = add_r(a4, splat(56u32 as u32));
						{ let i = words2(v208); stj_u32(v163, v101, |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
						v212 = add_r(a4, splat(60u32 as u32));
						{ let i = words2(v212); stj_u32(v163, splat(511u32 as u32), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
						v216 = add_r(a4, splat(64u32 as u32));
						{ let i = words2(v216); stj_u32(v163, splat(4294967295u32 as u32), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
						v220 = add_r(a4, splat(68u32 as u32));
						{ let i = words2(v220); stj_u32(v163, splat(4294967295u32 as u32), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
						v224 = add_r(a4, splat(72u32 as u32));
						{ let i = words2(v224); stj_u32(v163, splat(0u32 as u32), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
						(v238, v239, v240, v241, v242) = (v163, splat(0u32 as u32), splat(0u32 as u32), v62, splat(0u32 as u32));
						'l14: loop {
							'b22: {
								v243 = any(&v238);
								if v243 {
									v252 = clt_r(v239, v101);
									v253 = and_r(v238, v252);
									v254 = any(&v253);
									if v254 {
										'b32: {
											v257 = i421f14582762fa81(Cx { fp: cx.fp.wrapping_add(19968), ..cx }, v253, a0, v66, v67, v100, v100, v239);
											v259 = ceq_r(v257, splat(4294967295u32 as u32));
											v260 = and_r(v253, v259);
											v261 = bsl_r(v260, splat(8u32 as u32), v240);
											v262 = orr_r(v241, v260);
											v263 = bic_r(v253, v262);
											v264 = any(&v263);
											if v264 {
												'b38: {
													v267 = cat_w(v257, R([vdupq_n_u32(0); 2]));
													v268 = fla(cx.fp as u64 + 13568, 8);
													v269 = i759c09cd1b7d0d91(Cx { fp: cx.fp.wrapping_add(19968), ..cx }, v263, splat64(a0 as u64), v66, v267, v268);
													v271 = add_r(splat(20u32 as u32), mul_r(splat(4u32 as u32), v239));
													v273 = add_r(a4, mul_r(splat(4u32 as u32), v271));
													v275 = add64(splat64(a1 as u64), cat_w(v273, R([vdupq_n_u32(0); 2])));
													{ let i = words2(v273); stj_u32(v263, splat(0u32 as u32), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
													v278 = ceq_r(v269, splat(1u32 as u32));
													v279 = and_r(v263, v278);
													v280 = bic_r(v263, v278);
													v281 = any(&v279);
													if v281 {
														v290 = ld64n((cx.fp as u64 + 13568) as u64);
														v291 = i19bcea307d97e3dc(Cx { fp: cx.fp.wrapping_add(19968), ..cx }, v279, splat64(a1 as u64), a4, v271, v290);
														v293 = cne_r(v291, splat(4294967295u32 as u32));
														v294 = and_r(v279, v293);
														v295 = bic_r(v279, v293);
														v296 = bsl_r(v294, splat(3u32 as u32), v269);
														v299 = add_r(a4, mul_r(splat(4u32 as u32), add_r(v291, splat(1u32 as u32))));
														v302 = ld_u32(base_on(&v294, 0u64.wrapping_add((a1 as u64))), ix_on(v294, v299), 1);
														v303 = bsl_r(v294, v302, splat(0u32 as u32));
														v304 = any(&v295);
														if v304 {
															v325 = bsl_r(v295, orr_r(splat(65024u32 as u32), R(core::array::from_fn(|r| vshlq_u32(v239.0[r], vdupq_n_s32((((16u32 as u32) % 32) as i32)))))), v303);
															(v307, v308) = (v296, v325);
															break 'b38;
														} else {
															(v307, v308) = (v296, v303);
															break 'b38;
														}
													} else {
														(v307, v308) = (v269, splat(0u32 as u32));
														break 'b38;
													}
												}
												v310 = ceq_r(v307, splat(6u32 as u32));
												v311 = and_r(v280, v310);
												v312 = bic_r(v280, v310);
												v313 = bsl_r(v311, splat(6u32 as u32), v261);
												v314 = orr_r(v262, v311);
												v316 = ceq_r(v307, splat(0u32 as u32));
												v317 = and_r(v312, v316);
												v318 = bsl_r(v317, splat(8u32 as u32), v313);
												v319 = orr_r(v314, v317);
												v320 = bic_r(v263, v319);
												v321 = any(&v320);
												if v321 {
													v328 = ceq_r(v307, splat(4u32 as u32));
													v331 = orr_r(v328, ceq_r(v307, splat(5u32 as u32)));
													v332 = and_r(v320, v331);
													v335 = bsl_r(v332, orr_r(v242, R(core::array::from_fn(|r| vshlq_u32(splat(1u32 as u32).0[r], vreinterpretq_s32_u32(vandq_u32(v239.0[r], vdupq_n_u32(31))))))), v242);
													{ let i = words2(v273); stj_u32(v320, v307, |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
													v339 = add_r(a4, mul_r(splat(4u32 as u32), add_r(v271, splat(1u32 as u32))));
													{ let i = words2(v339); stj_u32(v320, v308, |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
													v345 = add_r(a4, mul_r(splat(4u32 as u32), add_r(v271, splat(2u32 as u32))));
													v347 = add64(splat64(a1 as u64), cat_w(v345, R([vdupq_n_u32(0); 2])));
													v348 = ld64n((cx.fp as u64 + 13568) as u64);
													{ let i = words2(v345); stj_u32(v320, (lo::<2, 4>(v348)), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
													v353 = add_r(a4, mul_r(splat(4u32 as u32), add_r(v271, splat(3u32 as u32))));
													v355 = add64(splat64(a1 as u64), cat_w(v353, R([vdupq_n_u32(0); 2])));
													v356 = ld64n((cx.fp as u64 + 13568) as u64);
													{ let i = words2(v353); stj_u32(v320, (lo::<2, 4>(shr64(v356, (32u64 as u32) % 64))), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
													(v284, v285, v286) = (v319, v318, v335);
													break 'b32;
												} else {
													(v284, v285, v286) = (v319, v318, v242);
													break 'b32;
												}
											} else {
												(v284, v285, v286) = (v262, v261, v242);
												break 'b32;
											}
										}
										v287 = bic_r(v253, v284);
										v288 = any(&v287);
										if v288 {
											v364 = bsl_r(v287, add_r(v239, splat(1u32 as u32)), v239);
											(v238, v239, v240, v241, v242) = (v287, v364, v285, v284, v286);
											continue 'l14;
										} else {
											(v245, v246, v247) = (v284, v286, v285);
											break 'b22;
										}
									} else {
										(v245, v246, v247) = (v241, v242, v240);
										break 'b22;
									}
								} else {
									(v245, v246, v247) = (v241, v242, v240);
									break 'b22;
								}
							}
							v248 = bic_r(v163, v245);
							v249 = any(&v248);
							if v249 {
								v367 = add_r(a4, splat(76u32 as u32));
								{ let i = words2(v367); stj_u32(v248, v246, |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
								v374 = bsl_r(v248, add_r(splat(12u32 as u32), add_r(splat(8u32 as u32), mul_r(splat(4u32 as u32), v101))), splat(12u32 as u32));
								v375 = bsl_r(v248, splat(1u32 as u32), splat(0u32 as u32));
								v376 = bsl_r(v248, splat(if false { u32::MAX } else { 0 }), splat(if true { u32::MAX } else { 0 }));
								(v230, v231, v232, v233, v234) = (v245, v374, v247, v376, v375);
								break 'b15;
							} else {
								(v230, v231, v232, v233, v234) = (v245, splat(12u32 as u32), v247, splat(if true { u32::MAX } else { 0 }), splat(0u32 as u32));
								break 'b15;
							}
						}
					} else {
						(v230, v231, v232, v233, v234) = (v62, splat(12u32 as u32), splat(0u32 as u32), splat(if true { u32::MAX } else { 0 }), splat(0u32 as u32));
						break 'b15;
					}
				}
				v235 = bic_r(v63, v230);
				v236 = any(&v235);
				if v236 {
					(v381, v382, v383, v384, v385, v386, v387, v388, v389, v390) = (v235, splat(0u32 as u32), splat64(0u64 as u64), v231, v230, v232, splat(v35 as u32), splat(v35 as u32), v233, v234);
					'l23: loop {
						'b35: {
							v391 = any(&v381);
							if v391 {
								v401 = clt_r(v382, v94);
								v402 = and_r(v381, v401);
								v403 = any(&v402);
								if v403 {
									'b48: {
										v406 = ceq_r(v382, splat(0u32 as u32));
										v407 = cne_r(v95, splat(4294967295u32 as u32));
										v408 = and_r(v406, v407);
										v409 = v408;
										v410 = and_r(v402, v409);
										v411 = bic_r(v402, v409);
										v412 = bsl_r(v410, v93, splat(4294967295u32 as u32));
										v413 = any(&v411);
										if v413 {
											v418 = orr_r(orr_r(cgt_r(v382, splat(0u32 as u32)), v407), v99);
											(v448, v449, v450) = (v411, splat(0u32 as u32), v412);
											'l47: loop {
												'b57: {
													v451 = any(&v448);
													if v451 {
														v457 = clt_r(v449, v94);
														v461 = and_r(and_r(v457, ceq_r(v450, splat(4294967295u32 as u32))), v418);
														v462 = and_r(v448, v461);
														v463 = any(&v462);
														if v463 {
															'b69: {
																v469 = eq64(and_r(shrv64(v383, and_r(lo::<2, 4>(cat_w(v449, R([vdupq_n_u32(0); 2]))), splat(63))), splat64(1u64 as u64)), splat64(0u64 as u64));
																v470 = v469;
																v471 = and_r(v462, v470);
																v472 = any(&v471);
																if v472 {
																	v475 = i92bc7e6711e62bcc(Cx { fp: cx.fp.wrapping_add(19968), ..cx }, v471, a0, v66, v67, v449);
																	v476 = i5a07a763b05f41b0(Cx { fp: cx.fp.wrapping_add(19968), ..cx }, v471, splat64(a0 as u64), splat64(a1 as u64), a4, v384, v66, v67, v475, v69, v99, v68);
																	v477 = bsl_r(v471, v476, v469);
																	v480 = v477;
																	break 'b69;
																} else {
																	v480 = v469;
																	break 'b69;
																}
															}
															v481 = v480;
															v482 = and_r(v462, v481);
															v483 = bsl_r(v482, v449, v450);
															v484 = bic_r(v462, v385);
															v485 = any(&v484);
															if v485 {
																v488 = bsl_r(v484, add_r(v449, splat(1u32 as u32)), v449);
																(v448, v449, v450) = (v484, v488, v483);
																continue 'l47;
															} else {
																v453 = v483;
																break 'b57;
															}
														} else {
															v453 = v450;
															break 'b57;
														}
													} else {
														v453 = v450;
														break 'b57;
													}
												}
												v454 = bic_r(v411, v385);
												v455 = cne_r(v453, splat(4294967295u32 as u32));
												(v491, v492, v493) = (v454, splat(0u32 as u32), v453);
												'l64: loop {
													'b82: {
														v494 = any(&v491);
														if v494 {
															v505 = clt_r(v492, v94);
															v508 = and_r(v505, ceq_r(v493, splat(4294967295u32 as u32)));
															v509 = and_r(v491, v508);
															v510 = any(&v509);
															if v510 {
																v517 = eq64(and_r(shrv64(v383, and_r(lo::<2, 4>(cat_w(v492, R([vdupq_n_u32(0); 2]))), splat(63))), splat64(1u64 as u64)), splat64(0u64 as u64));
																v518 = and_r(v509, v517);
																v519 = bsl_r(v518, v492, v493);
																v520 = bic_r(v509, v385);
																v521 = any(&v520);
																if v521 {
																	v525 = bsl_r(v520, add_r(v492, splat(1u32 as u32)), v492);
																	(v491, v492, v493) = (v520, v525, v519);
																	continue 'l64;
																} else {
																	v496 = v519;
																	break 'b82;
																}
															} else {
																v496 = v493;
																break 'b82;
															}
														} else {
															v496 = v493;
															break 'b82;
														}
													}
													v498 = and_r(cne_r(v496, splat(4294967295u32 as u32)), splat(if a7 { u32::MAX } else { 0 }));
													v501 = and_r(v498, ceq_r(v455, R([vdupq_n_u32(0); 2])));
													v502 = and_r(v454, v501);
													v503 = any(&v502);
													if v503 {
														v528 = i92bc7e6711e62bcc(Cx { fp: cx.fp.wrapping_add(19968), ..cx }, v502, a0, v66, v67, v496);
														v529 = iff72d96e81eea049(Cx { fp: cx.fp.wrapping_add(19968), ..cx }, v502, a0, v58, v528, 4u32);
														v530 = ne64(v529, splat64(v72 as u64));
														v533 = and_r(v530, ne64(v529, splat64(v75 as u64)));
														v534 = and_r(v502, v533);
														v535 = any(&v534);
														if v535 {
															v538 = bsl_r(v534, splat(4294967295u32 as u32), v496);
															(v541, v542, v543) = (v534, splat(0u32 as u32), v538);
															'l115: loop {
																v544 = any(&v541);
																if v544 {
																	v546 = clt_r(v542, splat(64u32 as u32));
																	v549 = and_r(v546, ceq_r(v543, splat(4294967295u32 as u32)));
																	v550 = and_r(v541, v549);
																	v551 = any(&v550);
																	if v551 {
																		'b145: {
																			v554 = add_r(a6, v542);
																			v557 = ld_u8((0u64.wrapping_add((a5 as u64))) as *const u8, ix_on(v550, v554), 1);
																			v558 = v557;
																			v559 = clt_r(v558, v94);
																			v560 = v559;
																			v561 = and_r(v550, v560);
																			v562 = bic_r(v550, v560);
																			v563 = any(&v561);
																			if v563 {
																				v566 = i92bc7e6711e62bcc(Cx { fp: cx.fp.wrapping_add(19968), ..cx }, v561, a0, v66, v67, v558);
																				v567 = iff72d96e81eea049(Cx { fp: cx.fp.wrapping_add(19968), ..cx }, v561, a0, v58, v566, 4u32);
																				v570 = v567;
																				break 'b145;
																			} else {
																				v570 = splat64(v41 as u64);
																				break 'b145;
																			}
																		}
																		v571 = bsl_w(v562, splat64(v72 as u64), v570);
																		v576 = and_r(v559, eq64(and_r(shrv64(v383, and_r(lo::<2, 4>(cat_w(v557, R([vdupq_n_u32(0); 2]))), splat(63))), splat64(1u64 as u64)), splat64(0u64 as u64)));
																		v578 = and_r(v576, ne64(v571, splat64(v72 as u64)));
																		v581 = and_r(v578, ne64(v571, splat64(v75 as u64)));
																		v582 = and_r(v550, v581);
																		v583 = bsl_r(v582, v558, v543);
																		v584 = bic_r(v550, v385);
																		v585 = any(&v584);
																		if v585 {
																			v588 = bsl_r(v584, add_r(v542, splat(1u32 as u32)), v542);
																			(v541, v542, v543) = (v584, v588, v583);
																			continue 'l115;
																		} else {
																			v421 = v583;
																			break 'b48;
																		}
																	} else {
																		v421 = v543;
																		break 'b48;
																	}
																} else {
																	v421 = v543;
																	break 'b48;
																}
															}
														} else {
															v421 = v496;
															break 'b48;
														}
													} else {
														v421 = v496;
														break 'b48;
													}
												}
											}
										} else {
											v421 = v412;
											break 'b48;
										}
									}
									v425 = bsl_w(v402, orr_r(v383, shlv64(splat64(1u64 as u64), and_r(lo::<2, 4>(cat_w(v421, R([vdupq_n_u32(0); 2]))), splat(63)))), v383);
									v426 = i92bc7e6711e62bcc(Cx { fp: cx.fp.wrapping_add(19968), ..cx }, v402, a0, v66, v67, v421);
									v427 = fla(cx.fp as u64 + 13568, 8);
									v428 = iff72d96e81eea049(Cx { fp: cx.fp.wrapping_add(27648), ..cx }, v402, a0, v58, v426, 2u32);
									{ let i = words2(iota(0)); stj_u64(v402, v428, |j| (((cx.fp as u64 + 13568)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
									v430 = iff72d96e81eea049(Cx { fp: cx.fp.wrapping_add(27648), ..cx }, v402, a0, v58, v426, 3u32);
									v431 = iff72d96e81eea049(Cx { fp: cx.fp.wrapping_add(19968), ..cx }, v402, a0, v58, v426, 4u32);
									v432 = iff72d96e81eea049(Cx { fp: cx.fp.wrapping_add(19968), ..cx }, v402, a0, v58, v426, 5u32);
									v433 = ld64n((cx.fp as u64 + 13568) as u64);
									v434 = i58e89ac19dd3c38b(Cx { fp: cx.fp.wrapping_add(19968), ..cx }, v402, a0, v66, v67, v433, v430);
									v435 = ceq_r(v95, splat(4294967295u32 as u32));
									v436 = eq64(v431, splat64(v72 as u64));
									v438 = orr_r(v435, v436);
									v439 = bic_r(v402, v438);
									v440 = bic_r(v439, v409);
									v442 = clt_r(v421, v93);
									v443 = bic_r(v440, v442);
									v446 = bsl_r(v439, bsl_r(v440, bsl_r(v443, splat(3u32 as u32), splat(4u32 as u32)), splat(2u32 as u32)), splat(0u32 as u32));
									(v591, v592, v593, v594, v595, v596, v597) = (v402, splat(0u32 as u32), v386, v385, splat(if false { u32::MAX } else { 0 }), splat(if false { u32::MAX } else { 0 }), v387);
									'l53: loop {
										'b67: {
											v598 = any(&v591);
											if v598 {
												v609 = clt_r(v592, v434);
												v610 = and_r(v591, v609);
												v611 = any(&v610);
												if v611 {
													'b85: {
														v614 = ld64n((cx.fp as u64 + 13568) as u64);
														v615 = i56f8eacaf0eb5aa5(Cx { fp: cx.fp.wrapping_add(19968), ..cx }, v610, a0, v66, v67, v614, v430, v592);
														v617 = ceq_r(v615, splat(4294967295u32 as u32));
														v618 = and_r(v610, v617);
														v619 = bsl_r(v618, splat(8u32 as u32), v593);
														v620 = orr_r(v594, v618);
														v621 = bic_r(v610, v620);
														v622 = any(&v621);
														if v622 {
															v625 = cat_w(v615, R([vdupq_n_u32(0); 2]));
															v626 = fla(cx.fp as u64 + 16384, 8);
															v627 = i759c09cd1b7d0d91(Cx { fp: cx.fp.wrapping_add(19968), ..cx }, v621, splat64(a0 as u64), v66, v625, v626);
															v629 = ceq_r(v627, splat(0u32 as u32));
															v630 = and_r(v621, v629);
															v631 = bsl_r(v630, splat(8u32 as u32), v619);
															v632 = orr_r(v620, v630);
															v633 = bic_r(v621, v632);
															v634 = any(&v633);
															if v634 {
																'b109: {
																	v644 = ceq_r(v627, splat(1u32 as u32));
																	v645 = v644;
																	v646 = and_r(v633, v645);
																	v647 = any(&v646);
																	if v647 {
																		v650 = ld64n((cx.fp as u64 + 16384) as u64);
																		v651 = i19bcea307d97e3dc(Cx { fp: cx.fp.wrapping_add(19968), ..cx }, v646, splat64(a1 as u64), a4, v384, v650);
																		v653 = bsl_r(v646, ceq_r(v651, splat(4294967295u32 as u32)), v644);
																		v656 = v653;
																		break 'b109;
																	} else {
																		v656 = v644;
																		break 'b109;
																	}
																}
																v657 = v656;
																v658 = and_r(v633, v657);
																v659 = bsl_r(v658, splat(if true { u32::MAX } else { 0 }), v595);
																v661 = ceq_r(v627, splat(6u32 as u32));
																v662 = and_r(v633, v661);
																v663 = bsl_r(v662, splat(if true { u32::MAX } else { 0 }), v596);
																(v637, v638, v639, v640) = (v632, v631, v659, v663);
																break 'b85;
															} else {
																(v637, v638, v639, v640) = (v632, v631, v595, v596);
																break 'b85;
															}
														} else {
															(v637, v638, v639, v640) = (v620, v619, v595, v596);
															break 'b85;
														}
													}
													v641 = bic_r(v610, v637);
													v642 = any(&v641);
													if v642 {
														v666 = bsl_r(v641, add_r(v592, splat(1u32 as u32)), v592);
														(v591, v592, v593, v594, v595, v596, v597) = (v641, v666, v638, v637, v639, v640, v615);
														continue 'l53;
													} else {
														(v600, v601, v602, v603, v604) = (v637, v638, v639, v640, v615);
														break 'b67;
													}
												} else {
													(v600, v601, v602, v603, v604) = (v594, v593, v595, v596, v597);
													break 'b67;
												}
											} else {
												(v600, v601, v602, v603, v604) = (v594, v593, v595, v596, v597);
												break 'b67;
											}
										}
										'b88: {
											v605 = bic_r(v402, v600);
											v606 = any(&v605);
											if v606 {
												'b100: {
													v669 = v436;
													v670 = bic_r(v605, v669);
													v671 = any(&v670);
													if v671 {
														v684 = ibecbb4c6ac8fcb2d(Cx { fp: cx.fp.wrapping_add(19968), ..cx }, v670, splat64(a1 as u64), v432, v434);
														v685 = bsl_r(v670, v684, splat(4294967295u32 as u32));
														v688 = v685;
														break 'b100;
													} else {
														v688 = splat(4294967295u32 as u32);
														break 'b100;
													}
												}
												'b117: {
													v689 = and_r(v605, v669);
													v690 = any(&v689);
													if v690 {
														(v699, v700, v701) = (v689, splat(0u32 as u32), splat(4294967295u32 as u32));
														'l116: loop {
															'b133: {
																v702 = any(&v699);
																if v702 {
																	v721 = clt_r(v700, splat(6u32 as u32));
																	v724 = and_r(v721, ceq_r(v701, splat(4294967295u32 as u32)));
																	v725 = and_r(v699, v724);
																	v726 = any(&v725);
																	if v726 {
																		'b146: {
																			v731 = add_r(splat(320u32 as u32), mul_r(splat(4u32 as u32), add_r(splat(7u32 as u32), v700)));
																			v733 = add64(splat64(a1 as u64), cat_w(v731, R([vdupq_n_u32(0); 2])));
																			v734 = ld_u32((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v725, v731), 1);
																			v736 = ne64(cat_w(v734, R([vdupq_n_u32(0); 2])), splat64((0i64 as i64) as u64));
																			v737 = v736;
																			v738 = and_r(v725, v737);
																			v739 = any(&v738);
																			if v739 {
																				v742 = ld_u32((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v738, v731), 1);
																				v745 = bsl_r(v738, eq64(cat_w(v742, R([vdupq_n_u32(0); 2])), v432), v736);
																				v748 = v745;
																				break 'b146;
																			} else {
																				v748 = v736;
																				break 'b146;
																			}
																		}
																		v749 = v748;
																		v750 = and_r(v725, v749);
																		v751 = bsl_r(v750, v700, v701);
																		v752 = bic_r(v725, v600);
																		v753 = any(&v752);
																		if v753 {
																			v756 = bsl_r(v752, add_r(v700, splat(1u32 as u32)), v700);
																			(v699, v700, v701) = (v752, v756, v751);
																			continue 'l116;
																		} else {
																			v704 = v751;
																			break 'b133;
																		}
																	} else {
																		v704 = v701;
																		break 'b133;
																	}
																} else {
																	v704 = v701;
																	break 'b133;
																}
															}
															v705 = bic_r(v689, v600);
															v707 = ceq_r(v704, splat(4294967295u32 as u32));
															v708 = and_r(v705, v707);
															v709 = bsl_r(v708, splat(7u32 as u32), v601);
															v710 = orr_r(v600, v708);
															v711 = bic_r(v705, v710);
															v713 = orr_r(v602, v603);
															v714 = and_r(v711, v713);
															v715 = bsl_r(v714, splat(5u32 as u32), v709);
															v716 = orr_r(v710, v714);
															v717 = bic_r(v711, v716);
															v718 = bsl_r(v717, splat(5u32 as u32), v604);
															v719 = bsl_r(v717, v704, v388);
															(v694, v695, v696, v697) = (v715, v716, v718, v719);
															break 'b117;
														}
													} else {
														(v694, v695, v696, v697) = (v601, v600, v604, v388);
														break 'b117;
													}
												}
												'b136: {
													if v671 {
														v760 = eq64(v431, splat64(v75 as u64));
														v761 = and_r(v670, v760);
														v762 = bic_r(v670, v760);
														v765 = and_r(ceq_r(v408, R([vdupq_n_u32(0); 2])), v602);
														v766 = and_r(v761, v765);
														v767 = bsl_r(v766, splat(4u32 as u32), v694);
														v768 = orr_r(v695, v766);
														v769 = bic_r(v761, v768);
														v770 = bic_r(v769, v409);
														v772 = bsl_r(v769, bsl_r(v770, splat(4u32 as u32), splat(1u32 as u32)), v696);
														v774 = ceq_r(v688, splat(4294967295u32 as u32));
														v775 = bic_r(v769, v774);
														v777 = bsl_r(v769, bsl_r(v775, v688, splat(255u32 as u32)), v697);
														v778 = bsl_r(v769, splat(1u32 as u32), splat(0u32 as u32));
														v779 = any(&v762);
														if v779 {
															'b149: {
																v790 = and_r(v603, v96);
																v793 = orr_r(v602, and_r(v790, ceq_r(v99, R([vdupq_n_u32(0); 2]))));
																v794 = v793;
																v795 = bic_r(v762, v794);
																v796 = any(&v795);
																if v796 {
																	'b158: {
																		v799 = v96;
																		v800 = and_r(v795, v799);
																		v801 = any(&v800);
																		if v801 {
																			'b162: {
																				v818 = eq64(v432, v68);
																				v819 = v818;
																				v820 = bic_r(v800, v819);
																				v821 = any(&v820);
																				if v821 {
																					v827 = i4b3dc9f12323fad2(Cx { fp: cx.fp.wrapping_add(19968), ..cx }, v820, a0, v432);
																					v828 = bsl_r(v820, v827, v818);
																					v831 = v828;
																					break 'b162;
																				} else {
																					v831 = v818;
																					break 'b162;
																				}
																			}
																			v832 = bsl_r(v800, v831, v96);
																			v824 = v832;
																			break 'b158;
																		} else {
																			v824 = v96;
																			break 'b158;
																		}
																	}
																	v825 = bsl_r(v795, v824, v793);
																	v804 = v825;
																	break 'b149;
																} else {
																	v804 = v793;
																	break 'b149;
																}
															}
															v807 = orr_r(v408, and_r(v804, v389));
															v808 = bic_r(v762, v807);
															v809 = v804;
															v810 = bic_r(v808, v809);
															v813 = bsl_r(v762, bsl_r(v808, bsl_r(v810, splat(3u32 as u32), splat(2u32 as u32)), splat(1u32 as u32)), v772);
															v814 = bic_r(v762, v774);
															v816 = bsl_r(v762, bsl_r(v814, v688, splat(255u32 as u32)), v777);
															(v782, v783, v784, v785, v786) = (v768, v813, v816, v778, v767);
															break 'b136;
														} else {
															(v782, v783, v784, v785, v786) = (v768, v772, v777, v778, v767);
															break 'b136;
														}
													} else {
														(v782, v783, v784, v785, v786) = (v695, v696, v697, splat(0u32 as u32), v694);
														break 'b136;
													}
												}
												v787 = bic_r(v605, v782);
												v788 = any(&v787);
												if v788 {
													'b161: {
														v834 = ceq_r(v783, splat(1u32 as u32));
														v837 = orr_r(v834, ceq_r(v783, splat(2u32 as u32)));
														v838 = and_r(v787, v837);
														v839 = any(&v838);
														if v839 {
															'b163: {
																v843 = ceq_r(v688, splat(4294967295u32 as u32));
																v844 = bic_r(v838, v843);
																v845 = any(&v844);
																if v845 {
																	v902 = ceq_r(v688, splat(2u32 as u32));
																	v903 = bic_r(v844, v902);
																	v905 = ceq_r(v688, splat(3u32 as u32));
																	v906 = bic_r(v903, v905);
																	v908 = ceq_r(v688, splat(6u32 as u32));
																	v909 = bic_r(v906, v908);
																	v913 = bsl_r(v844, bsl_r(v903, bsl_r(v906, bsl_r(v909, splat(1u32 as u32), splat(4294967295u32 as u32)), splat(2u32 as u32)), splat(3u32 as u32)), splat(4294967295u32 as u32));
																	v916 = v913;
																	break 'b163;
																} else {
																	v916 = splat(4294967295u32 as u32);
																	break 'b163;
																}
															}
															'b171: {
																v918 = cne_r(v916, splat(4294967295u32 as u32));
																v919 = and_r(v838, v918);
																v920 = any(&v919);
																if v920 {
																	'b175: {
																		v922 = ld64n((cx.fp as u64 + 13568) as u64);
																		v923 = i56f8eacaf0eb5aa5(Cx { fp: cx.fp.wrapping_add(19968), ..cx }, v919, a0, v66, v67, v922, v430, v916);
																		v924 = cne_r(v923, splat(4294967295u32 as u32));
																		v925 = v924;
																		v926 = and_r(v919, v925);
																		v927 = any(&v926);
																		if v927 {
																			v937 = cat_w(v923, R([vdupq_n_u32(0); 2]));
																			v938 = fla(cx.fp as u64 + 18176, 8);
																			v939 = i759c09cd1b7d0d91(Cx { fp: cx.fp.wrapping_add(19968), ..cx }, v926, splat64(a0 as u64), v66, v937, v938);
																			v941 = bsl_r(v926, ceq_r(v939, splat(1u32 as u32)), v924);
																			v944 = v941;
																			break 'b175;
																		} else {
																			v944 = v924;
																			break 'b175;
																		}
																	}
																	v945 = v944;
																	v946 = and_r(v919, v945);
																	v947 = any(&v946);
																	if v947 {
																		v949 = fla(cx.fp as u64 + 18176, 8);
																		v950 = ld64n((cx.fp as u64 + 18176) as u64);
																		v951 = i19bcea307d97e3dc(Cx { fp: cx.fp.wrapping_add(19968), ..cx }, v946, splat64(a1 as u64), a4, v384, v950);
																		v953 = cne_r(v951, splat(4294967295u32 as u32));
																		v954 = and_r(v946, v953);
																		v955 = any(&v954);
																		if v955 {
																			'b196: {
																				v960 = add_r(a4, mul_r(splat(4u32 as u32), add_r(v951, splat(1u32 as u32))));
																				v963 = ld_u32((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v954, v960), 1);
																				v965 = and_r(R(core::array::from_fn(|r| vshlq_u32(v963.0[r], vdupq_n_s32(-(((8u32 as u32) % 32) as i32))))), splat(255u32 as u32));
																				v966 = clt_r(v965, splat(6u32 as u32));
																				v967 = v966;
																				v968 = and_r(v954, v967);
																				v969 = any(&v968);
																				if v969 {
																					v973 = and_r(R(core::array::from_fn(|r| vshlq_u32(v963.0[r], vdupq_n_s32(-(((16u32 as u32) % 32) as i32))))), splat(255u32 as u32));
																					v975 = ceq_r(v965, splat(2u32 as u32));
																					v976 = bic_r(v968, v975);
																					v978 = ceq_r(v965, splat(3u32 as u32));
																					v979 = bic_r(v976, v978);
																					v981 = ceq_r(v965, splat(6u32 as u32));
																					v982 = bic_r(v979, v981);
																					v987 = bsl_r(v968, ceq_r(v973, bsl_r(v976, bsl_r(v979, bsl_r(v982, splat(1u32 as u32), splat(4294967295u32 as u32)), splat(2u32 as u32)), splat(3u32 as u32))), v966);
																					v990 = v987;
																					break 'b196;
																				} else {
																					v990 = v966;
																					break 'b196;
																				}
																			}
																			v991 = v990;
																			v992 = and_r(v954, v991);
																			v993 = bsl_r(v992, v963, splat(4294967295u32 as u32));
																			v930 = v993;
																			break 'b171;
																		} else {
																			v930 = splat(4294967295u32 as u32);
																			break 'b171;
																		}
																	} else {
																		v930 = splat(4294967295u32 as u32);
																		break 'b171;
																	}
																} else {
																	v930 = splat(4294967295u32 as u32);
																	break 'b171;
																}
															}
															'b182: {
																v932 = cne_r(v930, splat(4294967295u32 as u32));
																v933 = and_r(v838, v932);
																v934 = bic_r(v838, v932);
																v935 = any(&v933);
																if v935 {
																	v996 = bsl_r(v933, and_r(v930, splat(255u32 as u32)), splat(255u32 as u32));
																	v999 = v996;
																	break 'b182;
																} else {
																	v999 = splat(255u32 as u32);
																	break 'b182;
																}
															}
															v1004 = orr_r(ceq_r(and_r(v69, ceq_r(v688, splat(6u32 as u32))), R([vdupq_n_u32(0); 2])), v408);
															v1005 = and_r(v934, v1004);
															v1006 = bsl_r(v1005, v390, splat(4294967295u32 as u32));
															v1007 = bsl_r(v1005, v390, v999);
															v1009 = bsl_r(v1005, add_r(v390, splat(1u32 as u32)), v390);
															(v848, v849, v850) = (v1006, v1007, v1009);
															break 'b161;
														} else {
															(v848, v849, v850) = (splat(4294967295u32 as u32), splat(255u32 as u32), v390);
															break 'b161;
														}
													}
													v852 = add_r(a4, mul_r(splat(4u32 as u32), v384));
													{ let i = words2(v852); stj_u32(v787, v783, |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
													v858 = add_r(a4, mul_r(splat(4u32 as u32), add_r(v384, splat(1u32 as u32))));
													v860 = add64(splat64(a1 as u64), cat_w(v858, R([vdupq_n_u32(0); 2])));
													{ let i = words2(v858); stj_u32(v787, (lo::<2, 4>(v432)), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
													v865 = add_r(a4, mul_r(splat(4u32 as u32), add_r(v384, splat(2u32 as u32))));
													{ let i = words2(v865); stj_u32(v787, v434, |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
													v871 = add_r(a4, mul_r(splat(4u32 as u32), add_r(v384, splat(3u32 as u32))));
													v873 = add64(splat64(a1 as u64), cat_w(v871, R([vdupq_n_u32(0); 2])));
													v875 = orr_r(v784, R(core::array::from_fn(|r| vshlq_u32(v446.0[r], vdupq_n_s32((((8u32 as u32) % 32) as i32))))));
													{ let i = words2(v871); stj_u32(v787, orr_r(v875, R(core::array::from_fn(|r| vshlq_u32(v785.0[r], vdupq_n_s32((((16u32 as u32) % 32) as i32)))))), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
													v881 = add_r(a4, mul_r(splat(4u32 as u32), add_r(v384, splat(4u32 as u32))));
													v883 = add64(splat64(a1 as u64), cat_w(v881, R([vdupq_n_u32(0); 2])));
													v884 = ld64n((cx.fp as u64 + 13568) as u64);
													{ let i = words2(v881); stj_u32(v787, (lo::<2, 4>(v884)), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
													v889 = add_r(a4, mul_r(splat(4u32 as u32), add_r(v384, splat(5u32 as u32))));
													v891 = add64(splat64(a1 as u64), cat_w(v889, R([vdupq_n_u32(0); 2])));
													{ let i = words2(v889); stj_u32(v787, (lo::<2, 4>(v430)), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
													v896 = add_r(a4, mul_r(splat(4u32 as u32), add_r(v384, splat(6u32 as u32))));
													{ let i = words2(v896); stj_u32(v787, v848, |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
													(v1011, v1012, v1013) = (v787, splat(0u32 as u32), splat(0u32 as u32));
													'l164: loop {
														'b174: {
															v1014 = any(&v1011);
															if v1014 {
																v1033 = clt_r(v1012, v434);
																v1034 = and_r(v1011, v1033);
																v1035 = any(&v1034);
																if v1035 {
																	'b185: {
																		v1038 = ld64n((cx.fp as u64 + 13568) as u64);
																		v1039 = i56f8eacaf0eb5aa5(Cx { fp: cx.fp.wrapping_add(19968), ..cx }, v1034, a0, v66, v67, v1038, v430, v1012);
																		v1040 = cat_w(v1039, R([vdupq_n_u32(0); 2]));
																		v1041 = fla(cx.fp as u64 + 18176, 8);
																		v1042 = i759c09cd1b7d0d91(Cx { fp: cx.fp.wrapping_add(19968), ..cx }, v1034, splat64(a0 as u64), v66, v1040, v1041);
																		v1043 = add_r(v384, splat(8u32 as u32));
																		v1045 = add_r(v1043, mul_r(splat(4u32 as u32), v1012));
																		v1047 = add_r(a4, mul_r(splat(4u32 as u32), v1045));
																		v1049 = add64(splat64(a1 as u64), cat_w(v1047, R([vdupq_n_u32(0); 2])));
																		{ let i = words2(v1047); stj_u32(v1034, splat(0u32 as u32), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																		v1052 = ceq_r(v1042, splat(1u32 as u32));
																		v1053 = and_r(v1034, v1052);
																		v1054 = any(&v1053);
																		if v1054 {
																			v1057 = ld64n((cx.fp as u64 + 18176) as u64);
																			v1058 = i19bcea307d97e3dc(Cx { fp: cx.fp.wrapping_add(19968), ..cx }, v1053, splat64(a1 as u64), a4, v1045, v1057);
																			v1059 = cne_r(v1058, splat(4294967295u32 as u32));
																			v1062 = and_r(v1059, cge_r(v1058, v384));
																			v1063 = and_r(v1053, v1062);
																			v1064 = bic_r(v1053, v1062);
																			v1065 = bsl_r(v1063, splat(3u32 as u32), v1042);
																			v1068 = add_r(a4, mul_r(splat(4u32 as u32), add_r(v1058, splat(1u32 as u32))));
																			v1070 = add64(splat64(a1 as u64), cat_w(v1068, R([vdupq_n_u32(0); 2])));
																			v1071 = ld_u32(base_on(&v1063, 0u64.wrapping_add((a1 as u64))), ix_on(v1063, v1068), 1);
																			v1072 = bsl_r(v1063, v1071, splat(0u32 as u32));
																			v1073 = any(&v1064);
																			if v1073 {
																				v1116 = v1059;
																				v1117 = and_r(v1064, v1116);
																				v1118 = bic_r(v1064, v1116);
																				v1119 = bsl_r(v1117, splat(2u32 as u32), v1065);
																				v1120 = ld_u32(base_on(&v1117, 0u64.wrapping_add((a1 as u64))), ix_on(v1117, v1068), 1);
																				v1121 = bsl_r(v1117, v1120, v1072);
																				v1122 = any(&v1118);
																				if v1122 {
																					'b197: {
																						v1126 = and_r(v69, cne_r(v688, splat(4294967295u32 as u32)));
																						v1129 = and_r(v1126, ceq_r(v1012, splat(0u32 as u32)));
																						v1130 = and_r(v1118, v1129);
																						v1131 = bic_r(v1118, v1129);
																						v1132 = any(&v1130);
																						if v1132 {
																							v1135 = bsl_r(v1130, splat(65535u32 as u32), v1121);
																							v1138 = v1135;
																							break 'b197;
																						} else {
																							v1138 = v1121;
																							break 'b197;
																						}
																					}
																					v1139 = any(&v1131);
																					if v1139 {
																						v1142 = ceq_r(v688, splat(4294967295u32 as u32));
																						v1143 = bic_r(v1131, v1142);
																						v1146 = orr_r(v849, R(core::array::from_fn(|r| vshlq_u32(bsl_r(v1143, v688, splat(254u32 as u32)).0[r], vdupq_n_s32((((8u32 as u32) % 32) as i32))))));
																						v1149 = bsl_r(v1131, orr_r(v1146, R(core::array::from_fn(|r| vshlq_u32(v1012.0[r], vdupq_n_s32((((16u32 as u32) % 32) as i32)))))), v1138);
																						(v1076, v1077) = (v1119, v1149);
																						break 'b185;
																					} else {
																						(v1076, v1077) = (v1119, v1138);
																						break 'b185;
																					}
																				} else {
																					(v1076, v1077) = (v1119, v1121);
																					break 'b185;
																				}
																			} else {
																				(v1076, v1077) = (v1065, v1072);
																				break 'b185;
																			}
																		} else {
																			(v1076, v1077) = (v1042, splat(0u32 as u32));
																			break 'b185;
																		}
																	}
																	v1078 = ceq_r(v1076, splat(2u32 as u32));
																	v1080 = orr_r(v1078, ceq_r(v1076, splat(4u32 as u32)));
																	v1083 = orr_r(v1080, ceq_r(v1076, splat(5u32 as u32)));
																	v1084 = and_r(v1034, v1083);
																	v1087 = bsl_r(v1084, orr_r(v1013, R(core::array::from_fn(|r| vshlq_u32(splat(1u32 as u32).0[r], vreinterpretq_s32_u32(vandq_u32(v1012.0[r], vdupq_n_u32(31))))))), v1013);
																	{ let i = words2(v1047); stj_u32(v1034, v1076, |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																	v1091 = add_r(a4, mul_r(splat(4u32 as u32), add_r(v1045, splat(1u32 as u32))));
																	{ let i = words2(v1091); stj_u32(v1034, v1077, |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																	v1097 = add_r(a4, mul_r(splat(4u32 as u32), add_r(v1045, splat(2u32 as u32))));
																	v1099 = add64(splat64(a1 as u64), cat_w(v1097, R([vdupq_n_u32(0); 2])));
																	v1100 = ld64n((cx.fp as u64 + 18176) as u64);
																	{ let i = words2(v1097); stj_u32(v1034, (lo::<2, 4>(v1100)), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																	v1105 = add_r(a4, mul_r(splat(4u32 as u32), add_r(v1045, splat(3u32 as u32))));
																	v1107 = add64(splat64(a1 as u64), cat_w(v1105, R([vdupq_n_u32(0); 2])));
																	v1108 = ld64n((cx.fp as u64 + 18176) as u64);
																	{ let i = words2(v1105); stj_u32(v1034, (lo::<2, 4>(shr64(v1108, (32u64 as u32) % 64))), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																	v1113 = bic_r(v1034, v782);
																	v1114 = any(&v1113);
																	if v1114 {
																		v1153 = bsl_r(v1113, add_r(v1012, splat(1u32 as u32)), v1012);
																		(v1011, v1012, v1013) = (v1113, v1153, v1087);
																		continue 'l164;
																	} else {
																		v1016 = v1087;
																		break 'b174;
																	}
																} else {
																	v1016 = v1013;
																	break 'b174;
																}
															} else {
																v1016 = v1013;
																break 'b174;
															}
														}
														v1019 = add_r(a4, mul_r(splat(4u32 as u32), add_r(v384, splat(7u32 as u32))));
														{ let i = words2(v1019); stj_u32(v787, v1016, |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
														v1026 = bsl_r(v787, add_r(v384, add_r(splat(8u32 as u32), mul_r(splat(4u32 as u32), v434))), v384);
														v1028 = ne64(v431, splat64(v72 as u64));
														v1029 = and_r(v787, v1028);
														v1030 = bsl_r(v1029, splat(if false { u32::MAX } else { 0 }), v389);
														(v674, v675, v676, v677, v678, v679, v680) = (v782, v1026, v786, v783, v784, v1030, v850);
														break 'b88;
													}
												} else {
													(v674, v675, v676, v677, v678, v679, v680) = (v782, v384, v786, v783, v784, v389, v390);
													break 'b88;
												}
											} else {
												(v674, v675, v676, v677, v678, v679, v680) = (v600, v384, v601, v604, v388, v389, v390);
												break 'b88;
											}
										}
										v681 = bic_r(v402, v674);
										v682 = any(&v681);
										if v682 {
											v1157 = bsl_r(v681, add_r(v382, splat(1u32 as u32)), v382);
											(v381, v382, v383, v384, v385, v386, v387, v388, v389, v390) = (v681, v1157, v425, v675, v674, v676, v677, v678, v679, v680);
											continue 'l23;
										} else {
											(v393, v394, v395, v396) = (v674, v675, v680, v676);
											break 'b35;
										}
									}
								} else {
									(v393, v394, v395, v396) = (v385, v384, v390, v386);
									break 'b35;
								}
							} else {
								(v393, v394, v395, v396) = (v385, v384, v390, v386);
								break 'b35;
							}
						}
						v397 = bic_r(v235, v393);
						v398 = any(&v397);
						if v398 {
							'b54: {
								v1160 = and_r(v397, v131);
								v1161 = any(&v1160);
								if v1161 {
									v1165 = add_r(a4, mul_r(splat(4u32 as u32), v394));
									{ let i = words2(v1165); stj_u32(v1160, splat(8u32 as u32), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
									v1171 = add_r(a4, mul_r(splat(4u32 as u32), add_r(v394, splat(1u32 as u32))));
									{ let i = words2(v1171); stj_u32(v1160, v115, |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
									v1177 = add_r(a4, mul_r(splat(4u32 as u32), add_r(v394, splat(2u32 as u32))));
									{ let i = words2(v1177); stj_u32(v1160, splat(0u32 as u32), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
									v1183 = add_r(a4, mul_r(splat(4u32 as u32), add_r(v394, splat(3u32 as u32))));
									{ let i = words2(v1183); stj_u32(v1160, splat(255u32 as u32), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
									v1189 = add_r(a4, mul_r(splat(4u32 as u32), add_r(v394, splat(4u32 as u32))));
									{ let i = words2(v1189); stj_u32(v1160, splat(4294967295u32 as u32), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
									v1195 = add_r(a4, mul_r(splat(4u32 as u32), add_r(v394, splat(5u32 as u32))));
									{ let i = words2(v1195); stj_u32(v1160, splat(4294967295u32 as u32), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
									v1201 = add_r(a4, mul_r(splat(4u32 as u32), add_r(v394, splat(6u32 as u32))));
									{ let i = words2(v1201); stj_u32(v1160, splat(4294967295u32 as u32), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
									v1207 = add_r(a4, mul_r(splat(4u32 as u32), add_r(v394, splat(7u32 as u32))));
									{ let i = words2(v1207); stj_u32(v1160, splat(0u32 as u32), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
									{ let i = words2(v143); stj_u32(v1160, v395, |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
									v1212 = bsl_r(v1160, splat(0u32 as u32), v396);
									v1213 = orr_r(v393, v1160);
									(v1216, v1217) = (v1213, v1212);
									break 'b54;
								} else {
									(v1216, v1217) = (v393, v396);
									break 'b54;
								}
							}
							v1218 = bic_r(v397, v1216);
							v1219 = any(&v1218);
							if v1219 {
								v1222 = add_r(a4, mul_r(splat(4u32 as u32), v394));
								{ let i = words2(v1222); stj_u32(v1218, splat(6u32 as u32), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
								v1228 = add_r(a4, mul_r(splat(4u32 as u32), add_r(v394, splat(1u32 as u32))));
								{ let i = words2(v1228); stj_u32(v1218, v115, |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
								v1234 = add_r(a4, mul_r(splat(4u32 as u32), add_r(v394, splat(2u32 as u32))));
								{ let i = words2(v1234); stj_u32(v1218, v101, |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
								v1240 = add_r(a4, mul_r(splat(4u32 as u32), add_r(v394, splat(3u32 as u32))));
								{ let i = words2(v1240); stj_u32(v1218, splat(255u32 as u32), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
								v1246 = add_r(a4, mul_r(splat(4u32 as u32), add_r(v394, splat(4u32 as u32))));
								{ let i = words2(v1246); stj_u32(v1218, splat(4294967295u32 as u32), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
								v1252 = add_r(a4, mul_r(splat(4u32 as u32), add_r(v394, splat(5u32 as u32))));
								{ let i = words2(v1252); stj_u32(v1218, splat(4294967295u32 as u32), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
								v1258 = add_r(a4, mul_r(splat(4u32 as u32), add_r(v394, splat(6u32 as u32))));
								{ let i = words2(v1258); stj_u32(v1218, splat(4294967295u32 as u32), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
								(v1264, v1265, v1266, v1267, v1268) = (v1218, splat(0u32 as u32), v1217, v1216, splat(0u32 as u32));
								'l68: loop {
									'b91: {
										v1269 = any(&v1264);
										if v1269 {
											v1278 = clt_r(v1265, v101);
											v1279 = and_r(v1264, v1278);
											v1280 = any(&v1279);
											if v1280 {
												'b114: {
													v1283 = i421f14582762fa81(Cx { fp: cx.fp.wrapping_add(19968), ..cx }, v1279, a0, v66, v67, v100, v100, v1265);
													v1285 = ceq_r(v1283, splat(4294967295u32 as u32));
													v1286 = and_r(v1279, v1285);
													v1287 = bsl_r(v1286, splat(8u32 as u32), v1266);
													v1288 = orr_r(v1267, v1286);
													v1289 = bic_r(v1279, v1288);
													v1290 = any(&v1289);
													if v1290 {
														'b118: {
															v1293 = cat_w(v1283, R([vdupq_n_u32(0); 2]));
															v1294 = fla(cx.fp as u64 + 13568, 8);
															v1295 = i759c09cd1b7d0d91(Cx { fp: cx.fp.wrapping_add(19968), ..cx }, v1289, splat64(a0 as u64), v66, v1293, v1294);
															v1296 = add_r(v394, splat(8u32 as u32));
															v1298 = add_r(v1296, mul_r(splat(4u32 as u32), v1265));
															v1300 = ceq_r(v1295, splat(1u32 as u32));
															v1301 = and_r(v1289, v1300);
															v1302 = bic_r(v1289, v1300);
															v1303 = any(&v1301);
															if v1303 {
																v1312 = ld64n((cx.fp as u64 + 13568) as u64);
																v1313 = i19bcea307d97e3dc(Cx { fp: cx.fp.wrapping_add(19968), ..cx }, v1301, splat64(a1 as u64), a4, v394, v1312);
																v1315 = ceq_r(v1313, splat(4294967295u32 as u32));
																v1316 = and_r(v1301, v1315);
																v1317 = bsl_r(v1316, splat(6u32 as u32), v1287);
																v1318 = orr_r(v1288, v1316);
																v1319 = bic_r(v1301, v1318);
																v1320 = bsl_r(v1319, splat(2u32 as u32), v1295);
																v1323 = add_r(a4, mul_r(splat(4u32 as u32), add_r(v1313, splat(1u32 as u32))));
																v1326 = ld_u32(base_on(&v1319, 0u64.wrapping_add((a1 as u64))), ix_on(v1319, v1323), 1);
																v1327 = bsl_r(v1319, v1326, splat(0u32 as u32));
																(v1330, v1331, v1332, v1333) = (v1320, v1317, v1318, v1327);
																break 'b118;
															} else {
																(v1330, v1331, v1332, v1333) = (v1295, v1287, v1288, splat(0u32 as u32));
																break 'b118;
															}
														}
														v1335 = ceq_r(v1330, splat(6u32 as u32));
														v1336 = and_r(v1302, v1335);
														v1337 = bic_r(v1302, v1335);
														v1338 = bsl_r(v1336, splat(6u32 as u32), v1331);
														v1339 = orr_r(v1332, v1336);
														v1341 = ceq_r(v1330, splat(0u32 as u32));
														v1342 = and_r(v1337, v1341);
														v1343 = bsl_r(v1342, splat(8u32 as u32), v1338);
														v1344 = orr_r(v1339, v1342);
														v1345 = bic_r(v1289, v1344);
														v1346 = any(&v1345);
														if v1346 {
															v1350 = bsl_r(v1345, orr_r(v1268, R(core::array::from_fn(|r| vshlq_u32(splat(1u32 as u32).0[r], vreinterpretq_s32_u32(vandq_u32(v1265.0[r], vdupq_n_u32(31))))))), v1268);
															v1352 = add_r(a4, mul_r(splat(4u32 as u32), v1298));
															{ let i = words2(v1352); stj_u32(v1345, v1330, |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
															v1358 = add_r(a4, mul_r(splat(4u32 as u32), add_r(v1298, splat(1u32 as u32))));
															{ let i = words2(v1358); stj_u32(v1345, v1333, |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
															v1364 = add_r(a4, mul_r(splat(4u32 as u32), add_r(v1298, splat(2u32 as u32))));
															v1366 = add64(splat64(a1 as u64), cat_w(v1364, R([vdupq_n_u32(0); 2])));
															v1367 = ld64n((cx.fp as u64 + 13568) as u64);
															{ let i = words2(v1364); stj_u32(v1345, (lo::<2, 4>(v1367)), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
															v1372 = add_r(a4, mul_r(splat(4u32 as u32), add_r(v1298, splat(3u32 as u32))));
															v1374 = add64(splat64(a1 as u64), cat_w(v1372, R([vdupq_n_u32(0); 2])));
															v1375 = ld64n((cx.fp as u64 + 13568) as u64);
															{ let i = words2(v1372); stj_u32(v1345, (lo::<2, 4>(shr64(v1375, (32u64 as u32) % 64))), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
															(v1306, v1307, v1308) = (v1344, v1343, v1350);
															break 'b114;
														} else {
															(v1306, v1307, v1308) = (v1344, v1343, v1268);
															break 'b114;
														}
													} else {
														(v1306, v1307, v1308) = (v1288, v1287, v1268);
														break 'b114;
													}
												}
												v1309 = bic_r(v1279, v1306);
												v1310 = any(&v1309);
												if v1310 {
													v1383 = bsl_r(v1309, add_r(v1265, splat(1u32 as u32)), v1265);
													(v1264, v1265, v1266, v1267, v1268) = (v1309, v1383, v1307, v1306, v1308);
													continue 'l68;
												} else {
													(v1271, v1272, v1273) = (v1306, v1308, v1307);
													break 'b91;
												}
											} else {
												(v1271, v1272, v1273) = (v1267, v1268, v1266);
												break 'b91;
											}
										} else {
											(v1271, v1272, v1273) = (v1267, v1268, v1266);
											break 'b91;
										}
									}
									v1274 = bic_r(v1218, v1271);
									v1275 = any(&v1274);
									if v1275 {
										v1388 = add_r(a4, mul_r(splat(4u32 as u32), add_r(v394, splat(7u32 as u32))));
										{ let i = words2(v1388); stj_u32(v1274, v1272, |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
										{ let i = words2(v143); stj_u32(v1274, v395, |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
										v1393 = bsl_r(v1274, splat(0u32 as u32), v1273);
										v79 = v1393;
										break 'b4;
									} else {
										v79 = v1273;
										break 'b4;
									}
								}
							} else {
								v79 = v1217;
								break 'b4;
							}
						} else {
							v79 = v396;
							break 'b4;
						}
					}
				} else {
					v79 = v232;
					break 'b4;
				}
			}
		} else {
			v79 = splat(0u32 as u32);
			break 'b4;
		}
	}
	return v79;
}

/// `ch_arg`, called.
pub(super) unsafe fn if21239ff46ee1be8(cx: Cx, k: R<2>, a0: u64, a1: R<4>, a2: R<4>, a3: R<4>, a4: R<4>, a5: u32) -> R<2> {
	let mut v0: R<2>;
	let mut v9: R<2>;
	let mut v16: u32;
	let mut v18: u32;
	let mut v30: R<2>;
	let mut v22: R<4>;
	let mut v23: R<4>;
	let mut v25: R<4>;
	let mut v28: R<2>;
	let mut v32: R<2>;
	let mut v33: R<2>;
	let mut v34: R<2>;
	let mut v35: R<2>;
	let mut v36: bool;
	let mut v44: R<2>;
	let mut v45: R<2>;
	let mut v46: bool;
	let mut v38: R<2>;
	let mut v39: R<2>;
	let mut v49: R<4>;
	let mut v50: R<2>;
	let mut v51: R<2>;
	let mut v52: R<2>;
	let mut v53: bool;
	let mut v40: R<2>;
	let mut v41: R<2>;
	let mut v56: R<4>;
	let mut v58: R<2>;
	let mut v61: R<2>;
	let mut v62: R<2>;
	let mut v63: R<2>;
	let mut v64: bool;
	let mut v66: R<4>;
	let mut v69: R<2>;
	let mut v72: R<2>;
	let mut v73: R<2>;
	let mut v74: R<2>;
	let mut v75: bool;
	let mut v77: R<4>;
	let mut v79: R<2>;
	let mut v80: R<2>;
	let mut v83: R<2>;
	let mut v84: R<2>;
	let mut v85: R<2>;
	let mut v86: bool;
	let mut v88: R<2>;
	let mut v89: R<2>;
	'b3: {
		v0 = k;
		v9 = R([vdupq_n_u32(0); 2]);
		v16 = 0u32;
		v18 = (((a0.wrapping_add(184u64) as u64)) as *const u32).read_unaligned();
		if ((v18 == 4294967295u32)) {
			v30 = splat(4294967295u32 as u32);
			break 'b3;
		} else {
			v22 = fla(cx.fp as u64 + 8192, 368);
			v23 = fla(cx.fp as u64 + 19968, 368);
			i01dfe16b667c1dbf(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v0, a0, v18, 0u32, a1, 1u32, a2);
			v25 = fla(cx.fp as u64 + 63488, 368);
			cpy(at((cx.fp as u64 + 19968), iota(0), 368), at((cx.fp as u64 + 63488), iota(0), 368), &v0, 368);
			cpy(at((cx.fp as u64 + 8192), iota(0), 368), at((cx.fp as u64 + 19968), iota(0), 368), &v0, 368);
			v28 = i6f4c20fe2b76527c(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v0, v22);
			(v32, v33, v34, v35) = (v0, v28, splat(v16 as u32), v9);
			'l4: loop {
				'b9: {
					v36 = any(&v32);
					if v36 {
						v44 = cne_r(v33, splat(4294967295u32 as u32));
						v45 = and_r(v32, v44);
						v46 = any(&v45);
						if v46 {
							'b12: {
								v49 = iff72d96e81eea049(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v45, a0, v18, v33, 2u32);
								v50 = eq64(v49, a3);
								v51 = v50;
								v52 = and_r(v45, v51);
								v53 = any(&v52);
								if v53 {
									v56 = iff72d96e81eea049(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v52, a0, v18, v33, 3u32);
									v58 = bsl_r(v52, eq64(v56, a4), v50);
									v61 = v58;
									break 'b12;
								} else {
									v61 = v50;
									break 'b12;
								}
							}
							'b15: {
								v62 = v61;
								v63 = and_r(v45, v62);
								v64 = any(&v63);
								if v64 {
									v66 = iff72d96e81eea049(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v63, a0, v18, v33, 4u32);
									v69 = bsl_r(v63, eq64(v66, splat64(((a5 as i64)) as u64)), v61);
									v72 = v69;
									break 'b15;
								} else {
									v72 = v61;
									break 'b15;
								}
							}
							'b18: {
								v73 = v72;
								v74 = and_r(v45, v73);
								v75 = any(&v74);
								if v75 {
									v77 = iff72d96e81eea049(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v74, a0, v18, v33, 5u32);
									v79 = bsl_r(v74, (lo::<2, 4>(v77)), v34);
									v80 = orr_r(v35, v74);
									(v83, v84) = (v80, v79);
									break 'b18;
								} else {
									(v83, v84) = (v35, v34);
									break 'b18;
								}
							}
							v85 = bic_r(v45, v83);
							v86 = any(&v85);
							if v86 {
								v88 = i6f4c20fe2b76527c(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v85, v22);
								v89 = bsl_r(v85, v88, v33);
								(v32, v33, v34, v35) = (v85, v89, v84, v83);
								continue 'l4;
							} else {
								(v38, v39) = (v83, v84);
								break 'b9;
							}
						} else {
							(v38, v39) = (v35, v34);
							break 'b9;
						}
					} else {
						(v38, v39) = (v35, v34);
						break 'b9;
					}
				}
				v40 = bic_r(v0, v38);
				v41 = bsl_r(v40, splat(4294967295u32 as u32), v39);
				v30 = v41;
				break 'b3;
			}
		}
	}
	return v30;
}

/// `po_kf`, called.
pub(super) unsafe fn if253bcaf77009f7b(cx: Cx, k: R<2>, a0: R<4>, a1: R<4>) {
	let mut v0: R<2>;
	let mut v13: R<4>;
	let mut v15: R<4>;
	let mut v16: R<4>;
	let mut v18: R<2>;
	let mut v19: R<2>;
	let mut v23: R<4>;
	let mut v25: R<4>;
	let mut v27: R<2>;
	let mut v28: R<2>;
	let mut v32: R<4>;
	let mut v34: R<4>;
	let mut v36: R<2>;
	let mut v37: R<2>;
	let mut v41: R<4>;
	let mut v43: R<4>;
	let mut v45: R<2>;
	let mut v46: R<2>;
	let mut v50: R<4>;
	let mut v52: R<4>;
	let mut v54: R<2>;
	let mut v55: R<2>;
	let mut v59: R<4>;
	let mut v61: R<4>;
	let mut v63: R<2>;
	let mut v64: R<2>;
	let mut v68: R<4>;
	let mut v70: R<4>;
	let mut v72: R<2>;
	let mut v73: R<2>;
	let mut v77: R<4>;
	let mut v79: R<4>;
	let mut v81: R<2>;
	let mut v82: R<2>;
	let mut v86: R<4>;
	let mut v88: R<4>;
	let mut v90: R<2>;
	let mut v91: R<2>;
	let mut v95: R<4>;
	v0 = k;
	v13 = fla(cx.fp as u64 + 8448, 216);
	cpy(at((cx.fp as u64 + 8448), iota(0), 216), l64(a0), &v0, 176);
	v15 = fla(cx.fp as u64 + 8624, 216);
	v16 = lda_u64(a1, v0);
	v18 = eq64(v16, splat64(18446744073709551615u64 as u64));
	v19 = bic_r(v0, v18);
	{ let i = words2(iota(0)); stj_u32(v0, bsl_r(v19, (lo::<2, 4>(v16)), splat(4294967295u32 as u32)), |j| (((cx.fp as u64 + 8624)).wrapping_add(i[j] as u64 * 216)) as *mut u8); }
	v23 = fla(cx.fp as u64 + 8628, 216);
	v25 = lda_u64(add64(a1, splat64(8u64 as u64)), v0);
	v27 = eq64(v25, splat64(18446744073709551615u64 as u64));
	v28 = bic_r(v0, v27);
	{ let i = words2(iota(0)); stj_u32(v0, bsl_r(v28, (lo::<2, 4>(v25)), splat(4294967295u32 as u32)), |j| (((cx.fp as u64 + 8628)).wrapping_add(i[j] as u64 * 216)) as *mut u8); }
	v32 = fla(cx.fp as u64 + 8632, 216);
	v34 = lda_u64(add64(a1, splat64(16u64 as u64)), v0);
	v36 = eq64(v34, splat64(18446744073709551615u64 as u64));
	v37 = bic_r(v0, v36);
	{ let i = words2(iota(0)); stj_u32(v0, bsl_r(v37, (lo::<2, 4>(v34)), splat(4294967295u32 as u32)), |j| (((cx.fp as u64 + 8632)).wrapping_add(i[j] as u64 * 216)) as *mut u8); }
	v41 = fla(cx.fp as u64 + 8636, 216);
	v43 = lda_u64(add64(a1, splat64(24u64 as u64)), v0);
	v45 = eq64(v43, splat64(18446744073709551615u64 as u64));
	v46 = bic_r(v0, v45);
	{ let i = words2(iota(0)); stj_u32(v0, bsl_r(v46, (lo::<2, 4>(v43)), splat(4294967295u32 as u32)), |j| (((cx.fp as u64 + 8636)).wrapping_add(i[j] as u64 * 216)) as *mut u8); }
	v50 = fla(cx.fp as u64 + 8640, 216);
	v52 = lda_u64(add64(a1, splat64(32u64 as u64)), v0);
	v54 = eq64(v52, splat64(18446744073709551615u64 as u64));
	v55 = bic_r(v0, v54);
	{ let i = words2(iota(0)); stj_u32(v0, bsl_r(v55, (lo::<2, 4>(v52)), splat(4294967295u32 as u32)), |j| (((cx.fp as u64 + 8640)).wrapping_add(i[j] as u64 * 216)) as *mut u8); }
	v59 = fla(cx.fp as u64 + 8644, 216);
	v61 = lda_u64(add64(a1, splat64(40u64 as u64)), v0);
	v63 = eq64(v61, splat64(18446744073709551615u64 as u64));
	v64 = bic_r(v0, v63);
	{ let i = words2(iota(0)); stj_u32(v0, bsl_r(v64, (lo::<2, 4>(v61)), splat(4294967295u32 as u32)), |j| (((cx.fp as u64 + 8644)).wrapping_add(i[j] as u64 * 216)) as *mut u8); }
	v68 = fla(cx.fp as u64 + 8648, 216);
	v70 = lda_u64(add64(a1, splat64(48u64 as u64)), v0);
	v72 = eq64(v70, splat64(18446744073709551615u64 as u64));
	v73 = bic_r(v0, v72);
	{ let i = words2(iota(0)); stj_u32(v0, bsl_r(v73, (lo::<2, 4>(v70)), splat(4294967295u32 as u32)), |j| (((cx.fp as u64 + 8648)).wrapping_add(i[j] as u64 * 216)) as *mut u8); }
	v77 = fla(cx.fp as u64 + 8652, 216);
	v79 = lda_u64(add64(a1, splat64(56u64 as u64)), v0);
	v81 = eq64(v79, splat64(18446744073709551615u64 as u64));
	v82 = bic_r(v0, v81);
	{ let i = words2(iota(0)); stj_u32(v0, bsl_r(v82, (lo::<2, 4>(v79)), splat(4294967295u32 as u32)), |j| (((cx.fp as u64 + 8652)).wrapping_add(i[j] as u64 * 216)) as *mut u8); }
	v86 = fla(cx.fp as u64 + 8656, 216);
	v88 = lda_u64(add64(a1, splat64(64u64 as u64)), v0);
	v90 = eq64(v88, splat64(18446744073709551615u64 as u64));
	v91 = bic_r(v0, v90);
	{ let i = words2(iota(0)); stj_u32(v0, bsl_r(v91, (lo::<2, 4>(v88)), splat(4294967295u32 as u32)), |j| (((cx.fp as u64 + 8656)).wrapping_add(i[j] as u64 * 216)) as *mut u8); }
	v95 = fla(cx.fp as u64 + 15360, 216);
	cpy(at((cx.fp as u64 + 15360), iota(0), 216), at((cx.fp as u64 + 8448), iota(0), 216), &v0, 216);
	return ;
}

/// `po_group_walk`, called.
pub(super) unsafe fn if266ebdfd80cacd8(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: R<2>, a3: R<4>, a4: R<4>) -> R<4> {
	let mut v4: R<2>;
	let mut v12: u64;
	let mut v17: u32;
	let mut v18: R<2>;
	let mut v19: R<2>;
	let mut v20: R<2>;
	let mut v21: R<2>;
	let mut v22: R<2>;
	let mut v23: bool;
	let mut v27: R<4>;
	let mut v30: R<4>;
	let mut v52: R<2>;
	let mut v53: R<4>;
	let mut v54: R<4>;
	let mut v32: u32;
	let mut v33: R<4>;
	let mut v34: R<4>;
	let mut v35: R<2>;
	let mut v36: R<4>;
	let mut v38: R<4>;
	let mut v40: R<4>;
	let mut v42: R<2>;
	let mut v43: u64;
	let mut v47: R<2>;
	let mut v48: R<2>;
	let mut v49: R<2>;
	let mut v50: bool;
	let mut v228: R<2>;
	let mut v229: R<2>;
	let mut v230: R<2>;
	let mut v231: bool;
	let mut v61: R<2>;
	let mut v63: R<2>;
	let mut v66: R<2>;
	let mut v234: R<4>;
	let mut v235: R<4>;
	let mut v237: R<2>;
	let mut v238: R<2>;
	let mut v239: R<4>;
	let mut v242: R<4>;
	let mut v67: R<2>;
	let mut v68: R<2>;
	let mut v69: bool;
	let mut v244: R<4>;
	let mut v71: R<2>;
	let mut v72: R<2>;
	let mut v75: R<2>;
	let mut v76: R<2>;
	let mut v77: R<2>;
	let mut v78: bool;
	let mut v80: R<2>;
	let mut v82: R<2>;
	let mut v85: R<2>;
	let mut v86: R<2>;
	let mut v87: R<2>;
	let mut v88: R<2>;
	let mut v89: R<2>;
	let mut v90: bool;
	let mut v92: R<2>;
	let mut v93: R<2>;
	let mut v95: R<2>;
	let mut v96: R<2>;
	let mut v97: R<2>;
	let mut v98: R<2>;
	let mut v99: R<2>;
	let mut v100: bool;
	let mut v103: R<4>;
	let mut v104: R<4>;
	let mut v105: R<2>;
	let mut v109: R<2>;
	let mut v110: R<2>;
	let mut v111: R<2>;
	let mut v112: bool;
	let mut v219: u32;
	let mut v124: R<2>;
	let mut v125: R<2>;
	let mut v126: bool;
	let mut v114: R<2>;
	let mut v129: R<4>;
	let mut v131: u32;
	let mut v132: R<2>;
	let mut v133: R<2>;
	let mut v134: R<2>;
	let mut v135: R<2>;
	let mut v136: bool;
	let mut v116: R<2>;
	let mut v117: R<2>;
	let mut v118: R<2>;
	let mut v119: R<2>;
	let mut v120: R<2>;
	let mut v121: bool;
	let mut v139: R<4>;
	let mut v140: R<2>;
	let mut v142: R<2>;
	let mut v145: R<2>;
	let mut v167: R<2>;
	let mut v169: R<2>;
	let mut v170: R<2>;
	let mut v171: R<2>;
	let mut v172: R<2>;
	let mut v173: R<2>;
	let mut v174: R<2>;
	let mut v176: R<2>;
	let mut v177: R<2>;
	let mut v178: R<2>;
	let mut v179: R<2>;
	let mut v180: R<2>;
	let mut v181: bool;
	let mut v146: R<2>;
	let mut v147: R<2>;
	let mut v148: bool;
	let mut v184: R<2>;
	let mut v186: R<2>;
	let mut v187: R<2>;
	let mut v188: R<2>;
	let mut v189: R<2>;
	let mut v190: R<2>;
	let mut v191: bool;
	let mut v150: R<4>;
	let mut v151: R<2>;
	let mut v153: R<2>;
	let mut v156: R<2>;
	let mut v194: R<4>;
	let mut v196: R<4>;
	let mut v198: R<4>;
	let mut v200: R<2>;
	let mut v201: R<4>;
	let mut v202: R<2>;
	let mut v203: R<4>;
	let mut v204: R<4>;
	let mut v205: R<4>;
	let mut v207: R<2>;
	let mut v208: R<2>;
	let mut v209: R<4>;
	let mut v210: R<4>;
	let mut v212: R<2>;
	let mut v213: R<2>;
	let mut v215: R<4>;
	let mut v216: R<2>;
	let mut v157: R<2>;
	let mut v158: R<2>;
	let mut v159: R<2>;
	let mut v160: R<2>;
	let mut v161: bool;
	let mut v164: R<2>;
	'b5: {
		v4 = k;
		v12 = 0u64;
		v17 = (((a1.wrapping_add(52u64) as u64)) as *const u32).read_unaligned();
		v18 = ib23190924cb69a87(Cx { fp: cx.fp.wrapping_add(14848), ..cx }, v4, a0, a1, a2);
		v19 = ic9d1000a90032f4e(Cx { fp: cx.fp.wrapping_add(14848), ..cx }, v4, a0, a1, a2);
		v20 = v19;
		v21 = and_r(v4, v20);
		v22 = bic_r(v4, v21);
		v23 = any(&v22);
		if v23 {
			'b8: {
				v27 = orr_r(a3, shlv64(splat64(1u64 as u64), and_r(lo::<2, 4>(cat_w(a2, R([vdupq_n_u32(0); 2]))), splat(63))));
				if v23 {
					if ((0u32 < v17)) {
						(v32, v33, v34, v35) = (0u32, a4, splat64(0u64 as u64), splat(0u32 as u32));
						'l9: loop {
							'b16: {
								v36 = fla(cx.fp as u64 + 11264, 4);
								{ let i = words2(iota(0)); stj_u32(v22, splat(4294967295u32 as u32), |j| (((cx.fp as u64 + 11264)).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
								v38 = fla(cx.fp as u64 + 11520, 4);
								{ let i = words2(iota(0)); stj_u32(v22, splat(4294967295u32 as u32), |j| (((cx.fp as u64 + 11520)).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
								v40 = fla(cx.fp as u64 + 11776, 4);
								{ let i = words2(iota(0)); stj_u32(v22, splat(0u32 as u32), |j| (((cx.fp as u64 + 11776)).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
								v42 = ceq_r(splat(v32 as u32), a2);
								v43 = (v32 as u64);
								v47 = orr_r(v42, ne64(and_r(shr64(a3, (v43 as u32) % 64), splat64(1u64 as u64)), splat64(0u64 as u64)));
								v48 = v47;
								v49 = bic_r(v22, v48);
								v50 = any(&v49);
								if v50 {
									v61 = i680c42351fd3879e(Cx { fp: cx.fp.wrapping_add(14848), ..cx }, v49, a0, a1, v32);
									v63 = bsl_r(v49, ceq_r(v61, R([vdupq_n_u32(0); 2])), v47);
									v66 = v63;
									break 'b16;
								} else {
									v66 = v47;
									break 'b16;
								}
							}
							'b20: {
								v67 = v66;
								v68 = bic_r(v22, v67);
								v69 = any(&v68);
								if v69 {
									v71 = ia394c16179cd384e(Cx { fp: cx.fp.wrapping_add(14848), ..cx }, v68, a0, a1, v32);
									v72 = bsl_r(v68, v71, v66);
									v75 = v72;
									break 'b20;
								} else {
									v75 = v66;
									break 'b20;
								}
							}
							'b23: {
								v76 = v75;
								v77 = bic_r(v22, v76);
								v78 = any(&v77);
								if v78 {
									v80 = i27d00fd113d80dd4(Cx { fp: cx.fp.wrapping_add(14848), ..cx }, v77, splat64(a0 as u64), splat64(a1 as u64), splat(v32 as u32), v36, v38);
									v82 = bsl_r(v77, ceq_r(v80, splat(4294967295u32 as u32)), v75);
									v85 = v82;
									break 'b23;
								} else {
									v85 = v75;
									break 'b23;
								}
							}
							'b28: {
								v86 = v85;
								v87 = and_r(v22, v86);
								v88 = bic_r(v22, v87);
								v89 = bic_r(v88, v21);
								v90 = any(&v89);
								if v90 {
									v92 = i6ea28b78a8b16717(Cx { fp: cx.fp.wrapping_add(14848), ..cx }, v89, splat64(a0 as u64), splat64(a1 as u64), splat(v32 as u32), v27, v40);
									v93 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((cx.fp as u64 + 11776)) as *const u32).add(4 * r))));
									v95 = ceq_r(v93, splat(0u32 as u32));
									v96 = and_r(v89, v95);
									v97 = orr_r(v87, v96);
									v98 = bic_r(v89, v97);
									v99 = bic_r(v98, v21);
									v100 = any(&v99);
									if v100 {
										(v109, v110, v111) = (v99, splat(0u32 as u32), splat(0u32 as u32));
										'l29: loop {
											'b38: {
												v112 = any(&v109);
												if v112 {
													v124 = clt_r(v110, v18);
													v125 = and_r(v109, v124);
													v126 = any(&v125);
													if v126 {
														'b45: {
															v129 = fla(cx.fp as u64 + 12544, 8);
															{ let i = words2(iota(0)); stj_u64(v125, splat64((0i64 as i64) as u64), |j| (((cx.fp as u64 + 12544)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
															v131 = (words2(v110)[first(&v125)] as u32);
															v132 = i1ed3d6c7ead5a5ac(Cx { fp: cx.fp.wrapping_add(14848), ..cx }, v125, splat64(a0 as u64), splat64(a1 as u64), a2, v131, v129);
															v133 = ceq_r(v132, splat(1u32 as u32));
															v134 = v133;
															v135 = and_r(v125, v134);
															v136 = any(&v135);
															if v136 {
																v139 = ld64n((cx.fp as u64 + 12544) as u64);
																v140 = ib3fc8fdedd80f32b(Cx { fp: cx.fp.wrapping_add(14848), ..cx }, v135, a0, a1, v139, a3);
																v142 = bsl_r(v135, ceq_r(v140, R([vdupq_n_u32(0); 2])), v133);
																v145 = v142;
																break 'b45;
															} else {
																v145 = v133;
																break 'b45;
															}
														}
														'b52: {
															v146 = v145;
															v147 = and_r(v125, v146);
															v148 = any(&v147);
															if v148 {
																v150 = ld64n((cx.fp as u64 + 12544) as u64);
																v151 = i2db89317966334e9(Cx { fp: cx.fp.wrapping_add(14848), ..cx }, v147, a0, a1, v32, v150);
																v153 = bsl_r(v147, ceq_r(v151, R([vdupq_n_u32(0); 2])), v145);
																v156 = v153;
																break 'b52;
															} else {
																v156 = v145;
																break 'b52;
															}
														}
														v157 = v156;
														v158 = and_r(v125, v157);
														v159 = bsl_r(v158, splat(1u32 as u32), v111);
														v160 = bic_r(v125, v21);
														v161 = any(&v160);
														if v161 {
															v164 = bsl_r(v160, add_r(v110, splat(1u32 as u32)), v110);
															(v109, v110, v111) = (v160, v164, v159);
															continue 'l29;
														} else {
															v114 = v159;
															break 'b38;
														}
													} else {
														v114 = v111;
														break 'b38;
													}
												} else {
													v114 = v111;
													break 'b38;
												}
											}
											v116 = cne_r(v114, splat(0u32 as u32));
											v117 = and_r(v99, v116);
											v118 = orr_r(v97, v117);
											v119 = bic_r(v99, v118);
											v120 = bic_r(v119, v21);
											v121 = any(&v120);
											if v121 {
												v167 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((cx.fp as u64 + 11520)) as *const u32).add(4 * r))));
												v169 = cne_r(v167, splat(4294967295u32 as u32));
												v170 = and_r(v120, v169);
												v171 = bic_r(v120, v169);
												v172 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((cx.fp as u64 + 11520)) as *const u32).add(4 * r))));
												v173 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((cx.fp as u64 + 11264)) as *const u32).add(4 * r))));
												v174 = bsl_r(v171, v173, v172);
												v176 = ceq_r(v174, splat(4294967295u32 as u32));
												v177 = and_r(v120, v176);
												v178 = orr_r(v118, v177);
												v179 = bic_r(v120, v178);
												v180 = bic_r(v179, v21);
												v181 = any(&v180);
												if v181 {
													v184 = i6ea28b78a8b16717(Cx { fp: cx.fp.wrapping_add(14848), ..cx }, v180, splat64(a0 as u64), splat64(a1 as u64), splat(v32 as u32), a3, v40);
													v186 = ceq_r(v184, splat(0u32 as u32));
													v187 = and_r(v180, v186);
													v188 = orr_r(v178, v187);
													v189 = bic_r(v180, v188);
													v190 = bic_r(v189, v21);
													v191 = any(&v190);
													if v191 {
														v194 = fla(cx.fp as u64 + 12800, 4);
														{ let i = words2(iota(0)); stj_u32(v190, splat(0u32 as u32), |j| (((cx.fp as u64 + 12800)).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
														v196 = fla(cx.fp as u64 + 13056, 4);
														{ let i = words2(iota(0)); stj_u32(v190, splat(0u32 as u32), |j| (((cx.fp as u64 + 13056)).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
														v198 = fla(cx.fp as u64 + 13312, 8);
														{ let i = words2(iota(0)); stj_u64(v190, splat64(0u64 as u64), |j| (((cx.fp as u64 + 13312)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
														v200 = i975ccfcb6752748d(Cx { fp: cx.fp.wrapping_add(14848), ..cx }, v190, a0, a1, v32);
														v201 = ie81703f72edf1df0(Cx { fp: cx.fp.wrapping_add(14848), ..cx }, v190, v200, v184, v194);
														v202 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((cx.fp as u64 + 12800)) as *const u32).add(4 * r))));
														v203 = i3a1dee27dba5fc3e(Cx { fp: cx.fp.wrapping_add(14848), ..cx }, v190, splat64(a0 as u64), v174, v201, v202, v198);
														v204 = ibb765c2a944daed9(Cx { fp: cx.fp.wrapping_add(14848), ..cx }, v190, a0, v174, 0u64, 0u32);
														v205 = i58db28970ab47c2e(Cx { fp: cx.fp.wrapping_add(14848), ..cx }, v190, splat64(a0 as u64), splat64(a1 as u64), splat(v32 as u32), v174, v184, v204, v196);
														v207 = lt64(v205, v33);
														v208 = and_r(v190, v207);
														v209 = bsl_w(v208, v205, v33);
														v210 = add64(v34, v203);
														v212 = lt64(v210, v34);
														v213 = bic_r(v190, v212);
														v215 = bsl_w(v190, bsl_w(v213, v210, splat64(18446744073709551615u64 as u64)), v34);
														v216 = bsl_r(v190, splat(1u32 as u32), v35);
														(v103, v104, v105) = (v209, v215, v216);
														break 'b28;
													} else {
														(v103, v104, v105) = (v33, v34, v35);
														break 'b28;
													}
												} else {
													(v103, v104, v105) = (v33, v34, v35);
													break 'b28;
												}
											} else {
												(v103, v104, v105) = (v33, v34, v35);
												break 'b28;
											}
										}
									} else {
										(v103, v104, v105) = (v33, v34, v35);
										break 'b28;
									}
								} else {
									(v103, v104, v105) = (v33, v34, v35);
									break 'b28;
								}
							}
							if v23 {
								v219 = v32.wrapping_add(1u32);
								if v23 {
									if ((v219 < v17)) {
										(v32, v33, v34, v35) = (v219, v103, v104, v105);
										continue 'l9;
									} else {
										(v52, v53, v54) = (v105, v103, v104);
										break 'b8;
									}
								} else {
									(v52, v53, v54) = (v105, v103, v104);
									break 'b8;
								}
							} else {
								(v52, v53, v54) = (v105, v103, v104);
								break 'b8;
							}
						}
					} else {
						(v52, v53, v54) = (splat(0u32 as u32), a4, splat64(0u64 as u64));
						break 'b8;
					}
				} else {
					(v52, v53, v54) = (splat(0u32 as u32), a4, splat64(0u64 as u64));
					break 'b8;
				}
			}
			if v23 {
				'b17: {
					v228 = cne_r(v52, splat(0u32 as u32));
					v229 = and_r(v22, v228);
					v230 = bic_r(v22, v228);
					v231 = any(&v229);
					if v231 {
						v234 = i347d1b2c5f0ff34d(Cx { fp: cx.fp.wrapping_add(14848), ..cx }, v229, v54, 65536u64);
						v235 = add64(v53, v234);
						v237 = lt64(v235, v53);
						v238 = bic_r(v229, v237);
						v239 = bsl_w(v238, v235, splat64(18446744073709551615u64 as u64));
						v242 = v239;
						break 'b17;
					} else {
						v242 = splat64(v12 as u64);
						break 'b17;
					}
				}
				v244 = bsl_w(v22, bsl_w(v230, splat64(18446744073709551615u64 as u64), v242), splat64(18446744073709551615u64 as u64));
				v30 = v244;
				break 'b5;
			} else {
				v30 = splat64(18446744073709551615u64 as u64);
				break 'b5;
			}
		} else {
			v30 = splat64(18446744073709551615u64 as u64);
			break 'b5;
		}
	}
	return v30;
}

/// `merge_xpasses`'s chunk of every lane.
pub(super) unsafe fn if2753cc19b272063(cx: Cx) {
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
	idfce69dc2219b674(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64, v65);
	return;
}

/// `clif_f16_start`, called.
#[inline]
pub(super) unsafe fn if2a839fc88912c91(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: R<2>) -> R<2> {
	let mut v0: R<2>;
	let mut v8: R<2>;
	let mut v13: u32;
	let mut v15: R<2>;
	let mut v16: R<2>;
	v0 = k;
	v8 = i5df1f48da74be163(Cx { fp: cx.fp.wrapping_add(1536), ..cx }, v0, a0, a1, a2, a3);
	v13 = (((a1.wrapping_add((((92u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
	v15 = clt_r(v8, splat(v13 as u32));
	v16 = bic_r(v0, v15);
	return bsl_r(v16, splat(v13 as u32), v8);
}

/// `consolidate_encruns_items`'s chunk of every lane.
pub(super) unsafe fn if2ba3688045ec541(cx: Cx) {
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
	ic1c31048462295ad(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64);
	return;
}

