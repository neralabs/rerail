//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use rerail_ukl_lanes::x86::avx2::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::x86::avx2_w8::*;
use super::shared::*;

/// `ch_lower`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ie43c1d13541a991e(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: R<1>, a3: R<1>, a4: R<1>, a5: u64, a6: R<1>, a7: bool) -> R<1> {
	let mut v24: R<1>;
	let mut v35: u32;
	let mut v37: i64;
	let mut v56: u32;
	let mut v58: u32;
	let mut v59: bool;
	let mut v65: R<1>;
	let mut v62: R<1>;
	let mut v63: R<1>;
	let mut v66: R<1>;
	let mut v67: R<1>;
	let mut v68: bool;
	let mut v70: R<1>;
	let mut v72: R<1>;
	let mut v75: R<1>;
	let mut v76: R<1>;
	let mut v77: R<1>;
	let mut v78: R<1>;
	let mut v81: R<1>;
	let mut v82: R<1>;
	let mut v83: R<1>;
	let mut v84: bool;
	let mut v86: R<1>;
	let mut v87: R<2>;
	let mut v89: R<2>;
	let mut v91: R<2>;
	let mut v92: R<1>;
	let mut v95: R<2>;
	let mut v96: R<1>;
	let mut v99: R<2>;
	let mut v100: R<1>;
	let mut v102: u32;
	let mut v103: i64;
	let mut v105: u32;
	let mut v106: i64;
	let mut v107: R<1>;
	let mut v112: R<1>;
	let mut v113: R<1>;
	let mut v114: R<2>;
	let mut v115: R<2>;
	let mut v116: R<1>;
	let mut v117: R<1>;
	let mut v118: R<1>;
	let mut v119: R<1>;
	let mut v120: R<1>;
	let mut v110: R<1>;
	let mut v121: bool;
	let mut v198: R<1>;
	let mut v199: R<1>;
	let mut v200: bool;
	let mut v123: R<1>;
	let mut v124: R<1>;
	let mut v125: R<1>;
	let mut v126: R<1>;
	let mut v203: R<2>;
	let mut v204: R<2>;
	let mut v205: R<2>;
	let mut v206: R<2>;
	let mut v207: R<1>;
	let mut v208: R<1>;
	let mut v211: R<2>;
	let mut v213: R<1>;
	let mut v214: R<1>;
	let mut v216: R<1>;
	let mut v217: R<1>;
	let mut v220: R<1>;
	let mut v221: R<1>;
	let mut v222: R<1>;
	let mut v223: R<1>;
	let mut v225: R<1>;
	let mut v226: R<1>;
	let mut v227: bool;
	let mut v127: R<1>;
	let mut v130: R<1>;
	let mut v131: i64;
	let mut v132: R<1>;
	let mut v133: R<1>;
	let mut v135: R<2>;
	let mut v138: R<1>;
	let mut v140: R<2>;
	let mut v143: R<1>;
	let mut v145: R<2>;
	let mut v146: R<1>;
	let mut v148: R<1>;
	let mut v150: R<2>;
	let mut v151: R<1>;
	let mut v153: R<1>;
	let mut v157: R<1>;
	let mut v159: R<2>;
	let mut v160: R<1>;
	let mut v161: R<1>;
	let mut v162: R<1>;
	let mut v163: R<1>;
	let mut v167: R<1>;
	let mut v169: R<2>;
	let mut v170: R<1>;
	let mut v174: R<1>;
	let mut v176: R<2>;
	let mut v178: R<1>;
	let mut v182: R<1>;
	let mut v186: R<1>;
	let mut v190: R<1>;
	let mut v194: R<1>;
	let mut v195: bool;
	let mut v230: R<1>;
	let mut v231: R<1>;
	let mut v234: R<1>;
	let mut v238: R<1>;
	let mut v242: R<1>;
	let mut v246: R<1>;
	let mut v250: R<1>;
	let mut v254: R<1>;
	let mut v258: R<1>;
	let mut v272: R<1>;
	let mut v273: R<1>;
	let mut v274: R<1>;
	let mut v275: R<1>;
	let mut v276: R<1>;
	let mut v264: R<1>;
	let mut v265: R<1>;
	let mut v266: R<1>;
	let mut v267: R<1>;
	let mut v268: R<1>;
	let mut v277: bool;
	let mut v269: R<1>;
	let mut v270: bool;
	let mut v286: R<1>;
	let mut v287: R<1>;
	let mut v288: bool;
	let mut v279: R<1>;
	let mut v280: R<1>;
	let mut v281: R<1>;
	let mut v415: R<1>;
	let mut v416: R<1>;
	let mut v417: R<2>;
	let mut v418: R<1>;
	let mut v419: R<1>;
	let mut v420: R<1>;
	let mut v421: R<1>;
	let mut v422: R<1>;
	let mut v423: R<1>;
	let mut v424: R<1>;
	let mut v291: R<1>;
	let mut v293: R<1>;
	let mut v294: R<1>;
	let mut v295: R<1>;
	let mut v296: R<1>;
	let mut v297: R<1>;
	let mut v298: bool;
	let mut v282: R<1>;
	let mut v283: bool;
	let mut v425: bool;
	let mut v301: R<2>;
	let mut v302: R<2>;
	let mut v303: R<1>;
	let mut v305: R<1>;
	let mut v307: R<1>;
	let mut v309: R<2>;
	let mut v312: R<1>;
	let mut v313: R<1>;
	let mut v314: R<1>;
	let mut v315: bool;
	let mut v318: R<1>;
	let mut v319: R<1>;
	let mut v320: R<1>;
	let mut v401: R<1>;
	let mut v408: R<1>;
	let mut v409: R<1>;
	let mut v410: R<1>;
	let mut v435: R<1>;
	let mut v436: R<1>;
	let mut v437: bool;
	let mut v427: R<1>;
	let mut v428: R<1>;
	let mut v429: R<1>;
	let mut v430: R<1>;
	let mut v324: R<2>;
	let mut v325: R<1>;
	let mut v327: R<1>;
	let mut v328: R<1>;
	let mut v329: R<1>;
	let mut v330: R<1>;
	let mut v333: R<1>;
	let mut v336: R<1>;
	let mut v337: R<1>;
	let mut v338: bool;
	let mut v341: R<1>;
	let mut v342: R<1>;
	let mut v321: R<1>;
	let mut v322: bool;
	let mut v440: R<1>;
	let mut v441: R<1>;
	let mut v442: R<1>;
	let mut v443: R<1>;
	let mut v444: R<1>;
	let mut v445: R<1>;
	let mut v446: R<1>;
	let mut v447: bool;
	let mut v431: R<1>;
	let mut v432: bool;
	let mut v359: R<1>;
	let mut v344: R<1>;
	let mut v345: R<1>;
	let mut v346: R<1>;
	let mut v347: R<1>;
	let mut v348: R<1>;
	let mut v350: R<1>;
	let mut v351: R<1>;
	let mut v352: R<1>;
	let mut v353: R<1>;
	let mut v354: R<1>;
	let mut v355: bool;
	let mut v398: R<1>;
	let mut v452: R<1>;
	let mut v488: R<1>;
	let mut v489: R<1>;
	let mut v490: R<1>;
	let mut v455: R<1>;
	let mut v1206: R<1>;
	let mut v1207: bool;
	let mut v362: R<1>;
	let mut v365: R<1>;
	let mut v366: R<1>;
	let mut v369: R<1>;
	let mut v373: R<1>;
	let mut v379: R<1>;
	let mut v381: R<2>;
	let mut v382: R<2>;
	let mut v387: R<1>;
	let mut v389: R<2>;
	let mut v390: R<2>;
	let mut v491: bool;
	let mut v459: R<2>;
	let mut v460: R<1>;
	let mut v461: R<2>;
	let mut v462: R<2>;
	let mut v464: R<2>;
	let mut v465: R<1>;
	let mut v468: R<2>;
	let mut v469: R<1>;
	let mut v472: R<2>;
	let mut v473: R<2>;
	let mut v474: R<1>;
	let mut v475: R<1>;
	let mut v476: R<1>;
	let mut v478: R<1>;
	let mut v479: R<1>;
	let mut v480: R<1>;
	let mut v482: R<1>;
	let mut v483: R<1>;
	let mut v486: R<1>;
	let mut v637: R<1>;
	let mut v638: R<1>;
	let mut v639: R<1>;
	let mut v640: R<1>;
	let mut v641: R<1>;
	let mut v642: R<1>;
	let mut v643: R<1>;
	let mut v1211: R<1>;
	let mut v1217: R<1>;
	let mut v1223: R<1>;
	let mut v1229: R<1>;
	let mut v1235: R<1>;
	let mut v1241: R<1>;
	let mut v1247: R<1>;
	let mut v1253: R<1>;
	let mut v1258: R<1>;
	let mut v1259: R<1>;
	let mut v1262: R<1>;
	let mut v1263: R<1>;
	let mut v497: R<1>;
	let mut v501: R<1>;
	let mut v502: R<1>;
	let mut v503: bool;
	let mut v493: R<1>;
	let mut v644: bool;
	let mut v1264: R<1>;
	let mut v1265: bool;
	let mut v509: R<1>;
	let mut v510: R<1>;
	let mut v511: R<1>;
	let mut v512: bool;
	let mut v494: R<1>;
	let mut v495: R<1>;
	let mut v531: R<1>;
	let mut v532: R<1>;
	let mut v533: R<1>;
	let mut v655: R<1>;
	let mut v656: R<1>;
	let mut v657: bool;
	let mut v646: R<1>;
	let mut v647: R<1>;
	let mut v648: R<1>;
	let mut v649: R<1>;
	let mut v650: R<1>;
	let mut v1268: R<1>;
	let mut v1274: R<1>;
	let mut v1280: R<1>;
	let mut v1286: R<1>;
	let mut v1292: R<1>;
	let mut v1298: R<1>;
	let mut v1304: R<1>;
	let mut v1310: R<1>;
	let mut v1311: R<1>;
	let mut v1312: R<1>;
	let mut v1313: R<1>;
	let mut v1314: R<1>;
	let mut v515: R<1>;
	let mut v516: R<1>;
	let mut v517: R<1>;
	let mut v520: R<1>;
	let mut v534: bool;
	let mut v660: R<2>;
	let mut v661: R<1>;
	let mut v663: R<1>;
	let mut v664: R<1>;
	let mut v665: R<1>;
	let mut v666: R<1>;
	let mut v667: R<1>;
	let mut v668: bool;
	let mut v651: R<1>;
	let mut v652: bool;
	let mut v1315: bool;
	let mut v521: R<1>;
	let mut v522: R<1>;
	let mut v523: R<1>;
	let mut v524: R<1>;
	let mut v525: bool;
	let mut v545: R<1>;
	let mut v548: R<1>;
	let mut v549: R<1>;
	let mut v550: bool;
	let mut v536: R<1>;
	let mut v671: R<2>;
	let mut v672: R<2>;
	let mut v673: R<1>;
	let mut v675: R<1>;
	let mut v676: R<1>;
	let mut v677: R<1>;
	let mut v678: R<1>;
	let mut v679: R<1>;
	let mut v680: bool;
	let mut v683: R<1>;
	let mut v684: R<1>;
	let mut v685: R<1>;
	let mut v686: R<1>;
	let mut v715: R<1>;
	let mut v716: R<1>;
	let mut v717: bool;
	let mut v720: R<1>;
	let mut v721: R<1>;
	let mut v722: R<1>;
	let mut v723: R<1>;
	let mut v724: R<1>;
	let mut v725: R<1>;
	let mut v726: R<1>;
	let mut v1324: R<1>;
	let mut v1325: R<1>;
	let mut v1326: bool;
	let mut v1317: R<1>;
	let mut v1318: R<1>;
	let mut v1319: R<1>;
	let mut v528: R<1>;
	let mut v557: R<1>;
	let mut v558: R<1>;
	let mut v559: R<1>;
	let mut v560: R<1>;
	let mut v561: bool;
	let mut v538: R<1>;
	let mut v541: R<1>;
	let mut v542: R<1>;
	let mut v543: bool;
	let mut v690: R<1>;
	let mut v691: R<1>;
	let mut v692: R<1>;
	let mut v693: bool;
	let mut v687: R<1>;
	let mut v688: bool;
	let mut v730: R<1>;
	let mut v731: R<1>;
	let mut v734: R<1>;
	let mut v727: R<1>;
	let mut v728: bool;
	let mut v1329: R<1>;
	let mut v1331: R<1>;
	let mut v1332: R<1>;
	let mut v1333: R<1>;
	let mut v1334: R<1>;
	let mut v1335: R<1>;
	let mut v1336: bool;
	let mut v1320: R<1>;
	let mut v1321: bool;
	let mut v565: R<1>;
	let mut v568: R<1>;
	let mut v569: R<1>;
	let mut v572: R<2>;
	let mut v573: R<1>;
	let mut v576: R<1>;
	let mut v577: R<1>;
	let mut v578: bool;
	let mut v696: R<2>;
	let mut v697: R<1>;
	let mut v699: R<1>;
	let mut v702: R<1>;
	let mut v712: R<1>;
	let mut v735: R<1>;
	let mut v736: bool;
	let mut v1203: R<1>;
	let mut v1339: R<2>;
	let mut v1340: R<2>;
	let mut v1341: R<1>;
	let mut v1342: R<1>;
	let mut v1344: R<1>;
	let mut v1346: R<1>;
	let mut v1347: R<1>;
	let mut v1348: R<1>;
	let mut v1349: bool;
	let mut v1352: R<1>;
	let mut v1353: R<1>;
	let mut v1354: R<1>;
	let mut v1434: R<1>;
	let mut v1439: R<1>;
	let mut v581: R<1>;
	let mut v584: R<1>;
	let mut v585: R<1>;
	let mut v586: R<1>;
	let mut v703: R<1>;
	let mut v704: R<1>;
	let mut v705: R<1>;
	let mut v707: R<1>;
	let mut v708: R<1>;
	let mut v709: R<1>;
	let mut v745: R<1>;
	let mut v746: R<1>;
	let mut v747: R<1>;
	let mut v740: R<1>;
	let mut v741: R<1>;
	let mut v742: R<1>;
	let mut v743: R<1>;
	let mut v1358: R<2>;
	let mut v1359: R<1>;
	let mut v1361: R<1>;
	let mut v1362: R<1>;
	let mut v1363: R<1>;
	let mut v1364: R<1>;
	let mut v1365: R<1>;
	let mut v1366: R<1>;
	let mut v1369: R<1>;
	let mut v1372: R<1>;
	let mut v1373: R<1>;
	let mut v1376: R<1>;
	let mut v1377: R<1>;
	let mut v1378: R<1>;
	let mut v1379: R<1>;
	let mut v1355: R<1>;
	let mut v1356: bool;
	let mut v587: bool;
	let mut v748: bool;
	let mut v1381: R<1>;
	let mut v1382: R<1>;
	let mut v1383: R<1>;
	let mut v1384: R<1>;
	let mut v1385: R<1>;
	let mut v1387: R<1>;
	let mut v1388: R<1>;
	let mut v1389: R<1>;
	let mut v1390: R<1>;
	let mut v1391: R<1>;
	let mut v1392: bool;
	let mut v1429: R<1>;
	let mut v589: R<1>;
	let mut v592: R<1>;
	let mut v593: R<1>;
	let mut v594: bool;
	let mut v767: R<1>;
	let mut v770: R<1>;
	let mut v771: R<1>;
	let mut v772: bool;
	let mut v750: R<1>;
	let mut v806: R<1>;
	let mut v807: R<1>;
	let mut v808: R<1>;
	let mut v811: R<1>;
	let mut v812: R<1>;
	let mut v813: R<1>;
	let mut v814: R<1>;
	let mut v815: R<1>;
	let mut v816: R<1>;
	let mut v818: R<1>;
	let mut v820: R<1>;
	let mut v821: R<1>;
	let mut v823: R<1>;
	let mut v824: R<1>;
	let mut v825: bool;
	let mut v828: R<1>;
	let mut v829: R<1>;
	let mut v830: R<1>;
	let mut v831: R<1>;
	let mut v832: R<1>;
	let mut v1396: R<1>;
	let mut v1398: R<1>;
	let mut v1404: R<1>;
	let mut v1410: R<1>;
	let mut v1412: R<2>;
	let mut v1413: R<2>;
	let mut v1418: R<1>;
	let mut v1420: R<2>;
	let mut v1421: R<2>;
	let mut v597: R<1>;
	let mut v600: R<1>;
	let mut v601: R<1>;
	let mut v602: R<1>;
	let mut v603: R<1>;
	let mut v604: R<1>;
	let mut v605: R<1>;
	let mut v606: bool;
	let mut v777: R<1>;
	let mut v779: R<2>;
	let mut v780: R<1>;
	let mut v782: R<1>;
	let mut v783: R<1>;
	let mut v784: R<1>;
	let mut v785: bool;
	let mut v751: R<1>;
	let mut v753: R<1>;
	let mut v754: R<1>;
	let mut v755: R<1>;
	let mut v756: R<1>;
	let mut v757: R<1>;
	let mut v759: R<1>;
	let mut v760: R<1>;
	let mut v761: R<1>;
	let mut v762: R<1>;
	let mut v763: R<1>;
	let mut v764: R<1>;
	let mut v765: R<1>;
	let mut v836: R<1>;
	let mut v839: R<1>;
	let mut v840: R<1>;
	let mut v841: R<1>;
	let mut v842: bool;
	let mut v833: R<1>;
	let mut v834: bool;
	let mut v609: R<1>;
	let mut v610: R<1>;
	let mut v613: R<2>;
	let mut v616: R<2>;
	let mut v788: R<1>;
	let mut v791: R<1>;
	let mut v794: R<1>;
	let mut v845: R<1>;
	let mut v846: R<1>;
	let mut v847: bool;
	let mut v850: R<1>;
	let mut v880: R<1>;
	let mut v883: R<1>;
	let mut v884: R<1>;
	let mut v885: bool;
	let mut v617: R<2>;
	let mut v622: R<1>;
	let mut v624: R<1>;
	let mut v627: R<1>;
	let mut v628: R<1>;
	let mut v629: R<1>;
	let mut v630: R<1>;
	let mut v631: bool;
	let mut v795: R<1>;
	let mut v796: R<1>;
	let mut v797: R<1>;
	let mut v798: R<1>;
	let mut v799: bool;
	let mut v864: R<1>;
	let mut v865: R<1>;
	let mut v866: R<1>;
	let mut v867: bool;
	let mut v870: R<1>;
	let mut v853: R<1>;
	let mut v854: R<1>;
	let mut v855: R<1>;
	let mut v856: R<1>;
	let mut v859: R<1>;
	let mut v860: R<1>;
	let mut v862: R<1>;
	let mut v889: R<1>;
	let mut v890: R<1>;
	let mut v891: bool;
	let mut v894: R<1>;
	let mut v895: R<1>;
	let mut v896: R<1>;
	let mut v634: R<1>;
	let mut v802: R<1>;
	let mut v873: R<1>;
	let mut v874: R<1>;
	let mut v877: R<1>;
	let mut v871: R<1>;
	let mut v948: R<1>;
	let mut v949: R<1>;
	let mut v951: R<1>;
	let mut v952: R<1>;
	let mut v954: R<1>;
	let mut v955: R<1>;
	let mut v959: R<1>;
	let mut v962: R<1>;
	let mut v898: R<1>;
	let mut v904: R<1>;
	let mut v906: R<2>;
	let mut v911: R<1>;
	let mut v917: R<1>;
	let mut v919: R<2>;
	let mut v921: R<1>;
	let mut v927: R<1>;
	let mut v929: R<2>;
	let mut v930: R<2>;
	let mut v935: R<1>;
	let mut v937: R<2>;
	let mut v942: R<1>;
	let mut v1057: R<1>;
	let mut v1058: R<1>;
	let mut v1059: R<1>;
	let mut v878: R<1>;
	let mut v964: R<1>;
	let mut v965: R<1>;
	let mut v966: bool;
	let mut v1060: bool;
	let mut v968: R<2>;
	let mut v969: R<1>;
	let mut v970: R<1>;
	let mut v971: R<1>;
	let mut v972: R<1>;
	let mut v973: bool;
	let mut v976: R<1>;
	let mut v1079: R<1>;
	let mut v1080: R<1>;
	let mut v1081: bool;
	let mut v1062: R<1>;
	let mut v983: R<2>;
	let mut v984: R<2>;
	let mut v985: R<1>;
	let mut v987: R<1>;
	let mut v990: R<1>;
	let mut v978: R<1>;
	let mut v979: R<1>;
	let mut v980: R<1>;
	let mut v981: bool;
	let mut v1084: R<2>;
	let mut v1085: R<1>;
	let mut v1086: R<2>;
	let mut v1087: R<2>;
	let mut v1088: R<1>;
	let mut v1089: R<1>;
	let mut v1091: R<1>;
	let mut v1093: R<1>;
	let mut v1095: R<2>;
	let mut v1098: R<1>;
	let mut v1099: R<1>;
	let mut v1100: bool;
	let mut v1065: R<1>;
	let mut v1072: R<1>;
	let mut v1074: R<1>;
	let mut v1075: R<1>;
	let mut v1076: R<1>;
	let mut v991: R<1>;
	let mut v992: R<1>;
	let mut v993: bool;
	let mut v1042: R<1>;
	let mut v1045: R<1>;
	let mut v1103: R<2>;
	let mut v1104: R<1>;
	let mut v1105: R<1>;
	let mut v1108: R<1>;
	let mut v1109: R<1>;
	let mut v1110: R<1>;
	let mut v1111: R<1>;
	let mut v1114: R<1>;
	let mut v1116: R<2>;
	let mut v1117: R<1>;
	let mut v1118: R<1>;
	let mut v1119: bool;
	let mut v1122: R<1>;
	let mut v1123: R<1>;
	let mut v995: R<2>;
	let mut v996: R<2>;
	let mut v997: R<1>;
	let mut v999: R<1>;
	let mut v1000: R<1>;
	let mut v1001: bool;
	let mut v1050: R<1>;
	let mut v1051: R<1>;
	let mut v1052: R<1>;
	let mut v1053: R<1>;
	let mut v1055: R<1>;
	let mut v1162: R<1>;
	let mut v1163: R<1>;
	let mut v1164: R<1>;
	let mut v1165: R<1>;
	let mut v1166: R<1>;
	let mut v1167: R<1>;
	let mut v1168: bool;
	let mut v1124: R<1>;
	let mut v1126: R<1>;
	let mut v1129: R<1>;
	let mut v1130: R<1>;
	let mut v1133: R<1>;
	let mut v1137: R<1>;
	let mut v1143: R<1>;
	let mut v1145: R<2>;
	let mut v1146: R<2>;
	let mut v1151: R<1>;
	let mut v1153: R<2>;
	let mut v1154: R<2>;
	let mut v1159: R<1>;
	let mut v1160: bool;
	let mut v1006: R<1>;
	let mut v1009: R<1>;
	let mut v1011: R<1>;
	let mut v1012: R<1>;
	let mut v1013: R<1>;
	let mut v1014: R<1>;
	let mut v1015: bool;
	let mut v1172: R<1>;
	let mut v1175: R<1>;
	let mut v1176: R<1>;
	let mut v1177: R<1>;
	let mut v1178: bool;
	let mut v1199: R<1>;
	let mut v1019: R<1>;
	let mut v1021: R<1>;
	let mut v1022: R<1>;
	let mut v1024: R<1>;
	let mut v1025: R<1>;
	let mut v1027: R<1>;
	let mut v1028: R<1>;
	let mut v1033: R<1>;
	let mut v1036: R<1>;
	let mut v1181: R<1>;
	let mut v1184: R<1>;
	let mut v1037: R<1>;
	let mut v1038: R<1>;
	let mut v1039: R<1>;
	let mut v1185: bool;
	let mut v1188: R<1>;
	let mut v1189: R<1>;
	let mut v1192: R<1>;
	let mut v1195: R<1>;
	'b3: {
		v24 = k;
		v35 = 0u32;
		v37 = 0i64;
		v56 = (((a0.wrapping_add(176u64) as u64)) as *const u32).read_unaligned();
		v58 = (((a0.wrapping_add(180u64) as u64)) as *const u32).read_unaligned();
		v59 = (v56 == 4294967295u32);
		if v59 {
			v65 = splat(if v59 { u32::MAX } else { 0 });
			break 'b3;
		} else {
			v62 = ic391a25d79920c9b(Cx { fp: cx.fp.wrapping_add(27648), ..cx }, v24, a0, v56);
			v63 = cge_r(a2, v62);
			v65 = v63;
			break 'b3;
		}
	}
	'b6: {
		v66 = v65;
		v67 = bic_r(v24, v66);
		v68 = any(&v67);
		if v68 {
			v70 = i4b187975a93b44d3(Cx { fp: cx.fp.wrapping_add(27648), ..cx }, v67, a0, v56, a2);
			v72 = bsl_r(v67, ceq_r(v70, R([vdupq_n_u32(0); 1])), v65);
			v75 = v72;
			break 'b6;
		} else {
			v75 = v65;
			break 'b6;
		}
	}
	'b10: {
		v76 = v75;
		v77 = and_r(v24, v76);
		v78 = bic_r(v24, v77);
		v81 = ceq_r(bsl_r(v78, a2, splat(4294967295u32 as u32)), splat(4294967295u32 as u32));
		v82 = and_r(v24, v81);
		v83 = bic_r(v24, v82);
		v84 = any(&v83);
		if v84 {
			v86 = ie8f7173394383671(Cx { fp: cx.fp.wrapping_add(29696), ..cx }, v83, a0, v56, a2);
			v87 = fla((cx.fp as u64).wrapping_add(26368), 80);
			ib0b75e66f1d9b0b6(Cx { fp: cx.fp.wrapping_add(29696), ..cx }, v83, a0, v86);
			v89 = fla((cx.fp as u64).wrapping_add(38400), 80);
			cpyb((cx.fp as u64).wrapping_add(26368), (cx.fp as u64).wrapping_add(38400), &v83, 80);
			v91 = ief128bacd117ba22(Cx { fp: cx.fp.wrapping_add(29696), ..cx }, v83, v87, a2, splat(0u32 as u32));
			v92 = ie8f7173394383671(Cx { fp: cx.fp.wrapping_add(29696), ..cx }, v83, a0, v56, a2);
			ib0b75e66f1d9b0b6(Cx { fp: cx.fp.wrapping_add(29696), ..cx }, v83, a0, v92);
			cpyb((cx.fp as u64).wrapping_add(26368), (cx.fp as u64).wrapping_add(38400), &v83, 80);
			v95 = ief128bacd117ba22(Cx { fp: cx.fp.wrapping_add(29696), ..cx }, v83, v87, a2, splat(1u32 as u32));
			v96 = ie8f7173394383671(Cx { fp: cx.fp.wrapping_add(29696), ..cx }, v83, a0, v56, a2);
			ib0b75e66f1d9b0b6(Cx { fp: cx.fp.wrapping_add(29696), ..cx }, v83, a0, v96);
			cpyb((cx.fp as u64).wrapping_add(26368), (cx.fp as u64).wrapping_add(38400), &v83, 80);
			v99 = ief128bacd117ba22(Cx { fp: cx.fp.wrapping_add(29696), ..cx }, v83, v87, a2, splat(2u32 as u32));
			v100 = i4413a7d0c66efe16(Cx { fp: cx.fp.wrapping_add(19968), ..cx }, v83, a0, a1, v91, v95);
			v102 = (((a1.wrapping_add(424u64) as u64)) as *const u32).read_unaligned();
			v103 = (v102 as i64);
			v105 = (((a1.wrapping_add(420u64) as u64)) as *const u32).read_unaligned();
			v106 = (v105 as i64);
			v107 = if0aeb985810436d1(Cx { fp: cx.fp.wrapping_add(19968), ..cx }, v83, a0, v91, v95, true, (0i64 as i64), (0i64 as i64));
			(v112, v113, v114, v115, v116, v117, v118, v119, v120) = (v83, v107, splat64((0i64 as i64) as u64), splat64((0i64 as i64) as u64), splat(if true { u32::MAX } else { 0 }), splat(0u32 as u32), splat(4294967295u32 as u32), splat(0u32 as u32), splat(4294967295u32 as u32));
			'l9: loop {
				'b15: {
					v121 = any(&v112);
					if v121 {
						v198 = cne_r(v113, splat(4294967295u32 as u32));
						v199 = and_r(v112, v198);
						v200 = any(&v199);
						if v200 {
							v203 = ibd57bf154af6778e(Cx { fp: cx.fp.wrapping_add(19968), ..cx }, v199, a0, v113);
							v204 = bsl_w(v199, v203, v114);
							v205 = i5c15224620eab1ec(Cx { fp: cx.fp.wrapping_add(19968), ..cx }, v199, a0, v113);
							v206 = bsl_w(v199, v205, v115);
							v207 = bsl_r(v199, splat(if false { u32::MAX } else { 0 }), v116);
							v208 = ie8f7173394383671(Cx { fp: cx.fp.wrapping_add(29696), ..cx }, v199, a0, v58, v113);
							ib0b75e66f1d9b0b6(Cx { fp: cx.fp.wrapping_add(29696), ..cx }, v199, a0, v208);
							cpyb((cx.fp as u64).wrapping_add(26368), (cx.fp as u64).wrapping_add(38400), &v199, 80);
							v211 = ief128bacd117ba22(Cx { fp: cx.fp.wrapping_add(29696), ..cx }, v199, v87, v113, splat(4u32 as u32));
							v213 = ne64(v211, splat64(v103 as u64));
							v214 = and_r(v199, v213);
							v216 = bsl_r(v214, add_r(v117, splat(1u32 as u32)), v117);
							v217 = cgt_r(a3, splat(0u32 as u32));
							v220 = and_r(v217, ceq_r(v216, a3));
							v221 = and_r(v214, v220);
							v222 = bsl_r(v221, v113, v118);
							v223 = bsl_r(v221, v119, v120);
							v225 = bsl_r(v199, add_r(v119, splat(1u32 as u32)), v119);
							v226 = bic_r(v199, v82);
							v227 = any(&v226);
							if v227 {
								v230 = id7246fc102bb9b28(Cx { fp: cx.fp.wrapping_add(19968), ..cx }, v226, a0, v91, v95, v207, v204, v206);
								v231 = bsl_r(v226, v230, v113);
								(v112, v113, v114, v115, v116, v117, v118, v119, v120) = (v226, v231, v204, v206, v207, v216, v222, v225, v223);
								continue 'l9;
							} else {
								(v123, v124, v125, v126) = (v216, v223, v225, v222);
								break 'b15;
							}
						} else {
							(v123, v124, v125, v126) = (v117, v120, v119, v118);
							break 'b15;
						}
					} else {
						(v123, v124, v125, v126) = (v117, v120, v119, v118);
						break 'b15;
					}
				}
				'b21: {
					v127 = ceq_r(v100, R([vdupq_n_u32(0); 1]));
					v130 = and_r(v127, ceq_r(a3, add_r(v123, splat(1u32 as u32))));
					v131 = ((-1i64 as i32) as i64);
					v132 = i912d4d4f61b6aad1(Cx { fp: cx.fp.wrapping_add(19968), ..cx }, v83, a0, v91, v95, v131, v131);
					v133 = add_r(a4, splat(0u32 as u32));
					v135 = add64(splat64(a1 as u64), cat_w(v133, R([vdupq_n_u32(0); 1])));
					{ let i = words1(v133); stj_u32(v83, (lo::<1, 2>(v91)), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
					v138 = add_r(a4, splat(4u32 as u32));
					v140 = add64(splat64(a1 as u64), cat_w(v138, R([vdupq_n_u32(0); 1])));
					{ let i = words1(v138); stj_u32(v83, (lo::<1, 2>(v95)), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
					v143 = add_r(a4, splat(8u32 as u32));
					v145 = add64(splat64(a1 as u64), cat_w(v143, R([vdupq_n_u32(0); 1])));
					v146 = lo::<1, 2>(v99);
					{ let i = words1(v143); stj_u32(v83, v146, |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
					v148 = add_r(a4, splat(12u32 as u32));
					v150 = add64(splat64(a1 as u64), cat_w(v148, R([vdupq_n_u32(0); 1])));
					v151 = i0eb27b96d962a0d8(Cx { fp: cx.fp.wrapping_add(19968), ..cx }, v83, a0, v91);
					{ let i = words1(v148); stj_u32(v83, v151, |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
					v153 = add_r(a4, splat(16u32 as u32));
					{ let i = words1(v153); stj_u32(v83, v124, |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
					v157 = add_r(a4, splat(20u32 as u32));
					v159 = add64(splat64(a1 as u64), cat_w(v157, R([vdupq_n_u32(0); 1])));
					v160 = v100;
					v161 = bic_r(v83, v160);
					v162 = v130;
					v163 = bic_r(v161, v162);
					{ let i = words1(v157); stj_u32(v83, bsl_r(v161, bsl_r(v163, splat(1u32 as u32), splat(2u32 as u32)), splat(0u32 as u32)), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
					v167 = add_r(a4, splat(24u32 as u32));
					v169 = add64(splat64(a1 as u64), cat_w(v167, R([vdupq_n_u32(0); 1])));
					v170 = bic_r(v83, v162);
					{ let i = words1(v167); stj_u32(v83, add_r(v125, bsl_r(v170, splat(0u32 as u32), splat(1u32 as u32))), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
					v174 = add_r(a4, splat(28u32 as u32));
					v176 = add64(splat64(a1 as u64), cat_w(v174, R([vdupq_n_u32(0); 1])));
					{ let i = words1(v174); stj_u32(v83, splat(0u32 as u32), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
					v178 = add_r(a4, splat(32u32 as u32));
					{ let i = words1(v178); stj_u32(v83, v132, |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
					v182 = add_r(a4, splat(36u32 as u32));
					{ let i = words1(v182); stj_u32(v83, a2, |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
					v186 = add_r(a4, splat(40u32 as u32));
					{ let i = words1(v186); stj_u32(v83, a3, |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
					v190 = add_r(a4, splat(44u32 as u32));
					{ let i = words1(v190); stj_u32(v83, splat(0u32 as u32), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
					v194 = and_r(v83, v162);
					v195 = any(&v194);
					if v195 {
						v234 = add_r(a4, splat(48u32 as u32));
						{ let i = words1(v234); stj_u32(v194, splat(7u32 as u32), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
						v238 = add_r(a4, splat(52u32 as u32));
						{ let i = words1(v238); stj_u32(v194, v146, |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
						v242 = add_r(a4, splat(56u32 as u32));
						{ let i = words1(v242); stj_u32(v194, v132, |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
						v246 = add_r(a4, splat(60u32 as u32));
						{ let i = words1(v246); stj_u32(v194, splat(511u32 as u32), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
						v250 = add_r(a4, splat(64u32 as u32));
						{ let i = words1(v250); stj_u32(v194, splat(4294967295u32 as u32), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
						v254 = add_r(a4, splat(68u32 as u32));
						{ let i = words1(v254); stj_u32(v194, splat(4294967295u32 as u32), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
						v258 = add_r(a4, splat(72u32 as u32));
						{ let i = words1(v258); stj_u32(v194, splat(0u32 as u32), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
						(v272, v273, v274, v275, v276) = (v194, splat(0u32 as u32), splat(0u32 as u32), v82, splat(0u32 as u32));
						'l20: loop {
							'b28: {
								v277 = any(&v272);
								if v277 {
									v286 = clt_r(v273, v132);
									v287 = and_r(v272, v286);
									v288 = any(&v287);
									if v288 {
										'b38: {
											v291 = i655251790e20bad6(Cx { fp: cx.fp.wrapping_add(19968), ..cx }, v287, a0, v91, v95, v131, v131, v273);
											v293 = ceq_r(v291, splat(4294967295u32 as u32));
											v294 = and_r(v287, v293);
											v295 = bsl_r(v294, splat(8u32 as u32), v274);
											v296 = orr_r(v275, v294);
											v297 = bic_r(v287, v296);
											v298 = any(&v297);
											if v298 {
												'b44: {
													v301 = cat_w(v291, R([vdupq_n_u32(0); 1]));
													v302 = fla((cx.fp as u64).wrapping_add(13568), 8);
													v303 = i68cf4ba30936a211(Cx { fp: cx.fp.wrapping_add(19968), ..cx }, v297, splat64(a0 as u64), v91, v301, v302);
													v305 = add_r(splat(20u32 as u32), mul_r(splat(4u32 as u32), v273));
													v307 = add_r(a4, mul_r(splat(4u32 as u32), v305));
													v309 = add64(splat64(a1 as u64), cat_w(v307, R([vdupq_n_u32(0); 1])));
													{ let i = words1(v307); stj_u32(v297, splat(0u32 as u32), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
													v312 = ceq_r(v303, splat(1u32 as u32));
													v313 = and_r(v297, v312);
													v314 = bic_r(v297, v312);
													v315 = any(&v313);
													if v315 {
														v324 = ld64n((cx.fp as u64).wrapping_add(13568) as u64);
														v325 = id053be7395c81d06(Cx { fp: cx.fp.wrapping_add(19968), ..cx }, v313, a1, a4, v305, v324);
														v327 = cne_r(v325, splat(4294967295u32 as u32));
														v328 = and_r(v313, v327);
														v329 = bic_r(v313, v327);
														v330 = bsl_r(v328, splat(3u32 as u32), v303);
														v333 = add_r(a4, mul_r(splat(4u32 as u32), add_r(v325, splat(1u32 as u32))));
														v336 = ld_u32(base_on(&v328, 0u64.wrapping_add((a1 as u64))), ix_on(v328, v333), 1);
														v337 = bsl_r(v328, v336, splat(0u32 as u32));
														v338 = any(&v329);
														if v338 {
															v359 = bsl_r(v329, orr_r(splat(65024u32 as u32), R(core::array::from_fn(|r| vshlq_u32(v273.0[r], vdupq_n_s32((((16u32 as u32) % 32) as i32)))))), v337);
															(v341, v342) = (v330, v359);
															break 'b44;
														} else {
															(v341, v342) = (v330, v337);
															break 'b44;
														}
													} else {
														(v341, v342) = (v303, splat(0u32 as u32));
														break 'b44;
													}
												}
												v344 = ceq_r(v341, splat(6u32 as u32));
												v345 = and_r(v314, v344);
												v346 = bic_r(v314, v344);
												v347 = bsl_r(v345, splat(6u32 as u32), v295);
												v348 = orr_r(v296, v345);
												v350 = ceq_r(v341, splat(0u32 as u32));
												v351 = and_r(v346, v350);
												v352 = bsl_r(v351, splat(8u32 as u32), v347);
												v353 = orr_r(v348, v351);
												v354 = bic_r(v297, v353);
												v355 = any(&v354);
												if v355 {
													v362 = ceq_r(v341, splat(4u32 as u32));
													v365 = orr_r(v362, ceq_r(v341, splat(5u32 as u32)));
													v366 = and_r(v354, v365);
													v369 = bsl_r(v366, orr_r(v276, R(core::array::from_fn(|r| vshlq_u32(splat(1u32 as u32).0[r], vreinterpretq_s32_u32(vandq_u32(v273.0[r], vdupq_n_u32(31))))))), v276);
													{ let i = words1(v307); stj_u32(v354, v341, |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
													v373 = add_r(a4, mul_r(splat(4u32 as u32), add_r(v305, splat(1u32 as u32))));
													{ let i = words1(v373); stj_u32(v354, v342, |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
													v379 = add_r(a4, mul_r(splat(4u32 as u32), add_r(v305, splat(2u32 as u32))));
													v381 = add64(splat64(a1 as u64), cat_w(v379, R([vdupq_n_u32(0); 1])));
													v382 = ld64n((cx.fp as u64).wrapping_add(13568) as u64);
													{ let i = words1(v379); stj_u32(v354, (lo::<1, 2>(v382)), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
													v387 = add_r(a4, mul_r(splat(4u32 as u32), add_r(v305, splat(3u32 as u32))));
													v389 = add64(splat64(a1 as u64), cat_w(v387, R([vdupq_n_u32(0); 1])));
													v390 = ld64n((cx.fp as u64).wrapping_add(13568) as u64);
													{ let i = words1(v387); stj_u32(v354, (lo::<1, 2>(shr64(v390, (32u64 as u32) % 64))), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
													(v318, v319, v320) = (v353, v352, v369);
													break 'b38;
												} else {
													(v318, v319, v320) = (v353, v352, v276);
													break 'b38;
												}
											} else {
												(v318, v319, v320) = (v296, v295, v276);
												break 'b38;
											}
										}
										v321 = bic_r(v287, v318);
										v322 = any(&v321);
										if v322 {
											v398 = bsl_r(v321, add_r(v273, splat(1u32 as u32)), v273);
											(v272, v273, v274, v275, v276) = (v321, v398, v319, v318, v320);
											continue 'l20;
										} else {
											(v279, v280, v281) = (v318, v320, v319);
											break 'b28;
										}
									} else {
										(v279, v280, v281) = (v275, v276, v274);
										break 'b28;
									}
								} else {
									(v279, v280, v281) = (v275, v276, v274);
									break 'b28;
								}
							}
							v282 = bic_r(v194, v279);
							v283 = any(&v282);
							if v283 {
								v401 = add_r(a4, splat(76u32 as u32));
								{ let i = words1(v401); stj_u32(v282, v280, |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
								v408 = bsl_r(v282, add_r(splat(12u32 as u32), add_r(splat(8u32 as u32), mul_r(splat(4u32 as u32), v132))), splat(12u32 as u32));
								v409 = bsl_r(v282, splat(1u32 as u32), splat(0u32 as u32));
								v410 = bsl_r(v282, splat(if false { u32::MAX } else { 0 }), splat(if true { u32::MAX } else { 0 }));
								(v264, v265, v266, v267, v268) = (v279, v408, v281, v410, v409);
								break 'b21;
							} else {
								(v264, v265, v266, v267, v268) = (v279, splat(12u32 as u32), v281, splat(if true { u32::MAX } else { 0 }), splat(0u32 as u32));
								break 'b21;
							}
						}
					} else {
						(v264, v265, v266, v267, v268) = (v82, splat(12u32 as u32), splat(0u32 as u32), splat(if true { u32::MAX } else { 0 }), splat(0u32 as u32));
						break 'b21;
					}
				}
				v269 = bic_r(v83, v264);
				v270 = any(&v269);
				if v270 {
					(v415, v416, v417, v418, v419, v420, v421, v422, v423, v424) = (v269, splat(0u32 as u32), splat64(0u64 as u64), v265, v264, v266, splat(v35 as u32), splat(v35 as u32), v267, v268);
					'l29: loop {
						'b41: {
							v425 = any(&v415);
							if v425 {
								v435 = clt_r(v416, v125);
								v436 = and_r(v415, v435);
								v437 = any(&v436);
								if v437 {
									'b54: {
										v440 = ceq_r(v416, splat(0u32 as u32));
										v441 = cne_r(v126, splat(4294967295u32 as u32));
										v442 = and_r(v440, v441);
										v443 = v442;
										v444 = and_r(v436, v443);
										v445 = bic_r(v436, v443);
										v446 = bsl_r(v444, v124, splat(4294967295u32 as u32));
										v447 = any(&v445);
										if v447 {
											v452 = orr_r(orr_r(cgt_r(v416, splat(0u32 as u32)), v441), v130);
											(v488, v489, v490) = (v445, splat(0u32 as u32), v446);
											'l53: loop {
												'b63: {
													v491 = any(&v488);
													if v491 {
														v497 = clt_r(v489, v125);
														v501 = and_r(and_r(v497, ceq_r(v490, splat(4294967295u32 as u32))), v452);
														v502 = and_r(v488, v501);
														v503 = any(&v502);
														if v503 {
															'b75: {
																v509 = eq64(and_r(shrv64(v417, and_r(lo::<1, 2>(cat_w(v489, R([vdupq_n_u32(0); 1]))), splat(63))), splat64(1u64 as u64)), splat64(0u64 as u64));
																v510 = v509;
																v511 = and_r(v502, v510);
																v512 = any(&v511);
																if v512 {
																	v515 = ic9da46f07de99ffc(Cx { fp: cx.fp.wrapping_add(19968), ..cx }, v511, a0, v91, v95, v489);
																	v516 = idba8275fba39122c(Cx { fp: cx.fp.wrapping_add(19968), ..cx }, v511, a0, a1, a4, v418, v91, v95, v515, v100, v130, v99);
																	v517 = bsl_r(v511, v516, v509);
																	v520 = v517;
																	break 'b75;
																} else {
																	v520 = v509;
																	break 'b75;
																}
															}
															v521 = v520;
															v522 = and_r(v502, v521);
															v523 = bsl_r(v522, v489, v490);
															v524 = bic_r(v502, v419);
															v525 = any(&v524);
															if v525 {
																v528 = bsl_r(v524, add_r(v489, splat(1u32 as u32)), v489);
																(v488, v489, v490) = (v524, v528, v523);
																continue 'l53;
															} else {
																v493 = v523;
																break 'b63;
															}
														} else {
															v493 = v490;
															break 'b63;
														}
													} else {
														v493 = v490;
														break 'b63;
													}
												}
												v494 = bic_r(v445, v419);
												v495 = cne_r(v493, splat(4294967295u32 as u32));
												(v531, v532, v533) = (v494, splat(0u32 as u32), v493);
												'l70: loop {
													'b88: {
														v534 = any(&v531);
														if v534 {
															v545 = clt_r(v532, v125);
															v548 = and_r(v545, ceq_r(v533, splat(4294967295u32 as u32)));
															v549 = and_r(v531, v548);
															v550 = any(&v549);
															if v550 {
																v557 = eq64(and_r(shrv64(v417, and_r(lo::<1, 2>(cat_w(v532, R([vdupq_n_u32(0); 1]))), splat(63))), splat64(1u64 as u64)), splat64(0u64 as u64));
																v558 = and_r(v549, v557);
																v559 = bsl_r(v558, v532, v533);
																v560 = bic_r(v549, v419);
																v561 = any(&v560);
																if v561 {
																	v565 = bsl_r(v560, add_r(v532, splat(1u32 as u32)), v532);
																	(v531, v532, v533) = (v560, v565, v559);
																	continue 'l70;
																} else {
																	v536 = v559;
																	break 'b88;
																}
															} else {
																v536 = v533;
																break 'b88;
															}
														} else {
															v536 = v533;
															break 'b88;
														}
													}
													v538 = and_r(cne_r(v536, splat(4294967295u32 as u32)), splat(if a7 { u32::MAX } else { 0 }));
													v541 = and_r(v538, ceq_r(v495, R([vdupq_n_u32(0); 1])));
													v542 = and_r(v494, v541);
													v543 = any(&v542);
													if v543 {
														v568 = ic9da46f07de99ffc(Cx { fp: cx.fp.wrapping_add(19968), ..cx }, v542, a0, v91, v95, v536);
														v569 = ie8f7173394383671(Cx { fp: cx.fp.wrapping_add(29696), ..cx }, v542, a0, v58, v568);
														ib0b75e66f1d9b0b6(Cx { fp: cx.fp.wrapping_add(29696), ..cx }, v542, a0, v569);
														cpyb((cx.fp as u64).wrapping_add(26368), (cx.fp as u64).wrapping_add(38400), &v542, 80);
														v572 = ief128bacd117ba22(Cx { fp: cx.fp.wrapping_add(29696), ..cx }, v542, v87, v568, splat(4u32 as u32));
														v573 = ne64(v572, splat64(v103 as u64));
														v576 = and_r(v573, ne64(v572, splat64(v106 as u64)));
														v577 = and_r(v542, v576);
														v578 = any(&v577);
														if v578 {
															v581 = bsl_r(v577, splat(4294967295u32 as u32), v536);
															(v584, v585, v586) = (v577, splat(0u32 as u32), v581);
															'l121: loop {
																v587 = any(&v584);
																if v587 {
																	v589 = clt_r(v585, splat(64u32 as u32));
																	v592 = and_r(v589, ceq_r(v586, splat(4294967295u32 as u32)));
																	v593 = and_r(v584, v592);
																	v594 = any(&v593);
																	if v594 {
																		'b151: {
																			v597 = add_r(a6, v585);
																			v600 = ld_u8((0u64.wrapping_add((a5 as u64))) as *const u8, ix_on(v593, v597), 1);
																			v601 = v600;
																			v602 = clt_r(v601, v125);
																			v603 = v602;
																			v604 = and_r(v593, v603);
																			v605 = bic_r(v593, v603);
																			v606 = any(&v604);
																			if v606 {
																				v609 = ic9da46f07de99ffc(Cx { fp: cx.fp.wrapping_add(19968), ..cx }, v604, a0, v91, v95, v601);
																				v610 = ie8f7173394383671(Cx { fp: cx.fp.wrapping_add(29696), ..cx }, v604, a0, v58, v609);
																				ib0b75e66f1d9b0b6(Cx { fp: cx.fp.wrapping_add(29696), ..cx }, v604, a0, v610);
																				cpyb((cx.fp as u64).wrapping_add(26368), (cx.fp as u64).wrapping_add(38400), &v604, 80);
																				v613 = ief128bacd117ba22(Cx { fp: cx.fp.wrapping_add(29696), ..cx }, v604, v87, v609, splat(4u32 as u32));
																				v616 = v613;
																				break 'b151;
																			} else {
																				v616 = splat64(v37 as u64);
																				break 'b151;
																			}
																		}
																		v617 = bsl_w(v605, splat64(v103 as u64), v616);
																		v622 = and_r(v602, eq64(and_r(shrv64(v417, and_r(lo::<1, 2>(cat_w(v600, R([vdupq_n_u32(0); 1]))), splat(63))), splat64(1u64 as u64)), splat64(0u64 as u64)));
																		v624 = and_r(v622, ne64(v617, splat64(v103 as u64)));
																		v627 = and_r(v624, ne64(v617, splat64(v106 as u64)));
																		v628 = and_r(v593, v627);
																		v629 = bsl_r(v628, v601, v586);
																		v630 = bic_r(v593, v419);
																		v631 = any(&v630);
																		if v631 {
																			v634 = bsl_r(v630, add_r(v585, splat(1u32 as u32)), v585);
																			(v584, v585, v586) = (v630, v634, v629);
																			continue 'l121;
																		} else {
																			v455 = v629;
																			break 'b54;
																		}
																	} else {
																		v455 = v586;
																		break 'b54;
																	}
																} else {
																	v455 = v586;
																	break 'b54;
																}
															}
														} else {
															v455 = v536;
															break 'b54;
														}
													} else {
														v455 = v536;
														break 'b54;
													}
												}
											}
										} else {
											v455 = v446;
											break 'b54;
										}
									}
									v459 = bsl_w(v436, orr_r(v417, shlv64(splat64(1u64 as u64), and_r(lo::<1, 2>(cat_w(v455, R([vdupq_n_u32(0); 1]))), splat(63)))), v417);
									v460 = ic9da46f07de99ffc(Cx { fp: cx.fp.wrapping_add(19968), ..cx }, v436, a0, v91, v95, v455);
									v461 = fla((cx.fp as u64).wrapping_add(13568), 8);
									v462 = ibd57bf154af6778e(Cx { fp: cx.fp.wrapping_add(19968), ..cx }, v436, a0, v460);
									{ let i = words1(iota(0)); stj_u64(v436, v462, |j| (((cx.fp as u64).wrapping_add(13568)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
									v464 = i5c15224620eab1ec(Cx { fp: cx.fp.wrapping_add(19968), ..cx }, v436, a0, v460);
									v465 = ie8f7173394383671(Cx { fp: cx.fp.wrapping_add(29696), ..cx }, v436, a0, v58, v460);
									ib0b75e66f1d9b0b6(Cx { fp: cx.fp.wrapping_add(29696), ..cx }, v436, a0, v465);
									cpyb((cx.fp as u64).wrapping_add(26368), (cx.fp as u64).wrapping_add(38400), &v436, 80);
									v468 = ief128bacd117ba22(Cx { fp: cx.fp.wrapping_add(29696), ..cx }, v436, v87, v460, splat(4u32 as u32));
									v469 = ie8f7173394383671(Cx { fp: cx.fp.wrapping_add(29696), ..cx }, v436, a0, v58, v460);
									ib0b75e66f1d9b0b6(Cx { fp: cx.fp.wrapping_add(29696), ..cx }, v436, a0, v469);
									cpyb((cx.fp as u64).wrapping_add(26368), (cx.fp as u64).wrapping_add(38400), &v436, 80);
									v472 = ief128bacd117ba22(Cx { fp: cx.fp.wrapping_add(29696), ..cx }, v436, v87, v460, splat(5u32 as u32));
									v473 = ld64n((cx.fp as u64).wrapping_add(13568) as u64);
									v474 = i417a91364125da99(Cx { fp: cx.fp.wrapping_add(19968), ..cx }, v436, a0, v91, v95, v473, v464);
									v475 = ceq_r(v126, splat(4294967295u32 as u32));
									v476 = eq64(v468, splat64(v103 as u64));
									v478 = orr_r(v475, v476);
									v479 = bic_r(v436, v478);
									v480 = bic_r(v479, v443);
									v482 = clt_r(v455, v124);
									v483 = bic_r(v480, v482);
									v486 = bsl_r(v479, bsl_r(v480, bsl_r(v483, splat(3u32 as u32), splat(4u32 as u32)), splat(2u32 as u32)), splat(0u32 as u32));
									(v637, v638, v639, v640, v641, v642, v643) = (v436, splat(0u32 as u32), v420, v419, splat(if false { u32::MAX } else { 0 }), splat(if false { u32::MAX } else { 0 }), v421);
									'l59: loop {
										'b73: {
											v644 = any(&v637);
											if v644 {
												v655 = clt_r(v638, v474);
												v656 = and_r(v637, v655);
												v657 = any(&v656);
												if v657 {
													'b91: {
														v660 = ld64n((cx.fp as u64).wrapping_add(13568) as u64);
														v661 = if2a937dc33fc1c32(Cx { fp: cx.fp.wrapping_add(19968), ..cx }, v656, a0, v91, v95, v660, v464, v638);
														v663 = ceq_r(v661, splat(4294967295u32 as u32));
														v664 = and_r(v656, v663);
														v665 = bsl_r(v664, splat(8u32 as u32), v639);
														v666 = orr_r(v640, v664);
														v667 = bic_r(v656, v666);
														v668 = any(&v667);
														if v668 {
															v671 = cat_w(v661, R([vdupq_n_u32(0); 1]));
															v672 = fla((cx.fp as u64).wrapping_add(16384), 8);
															v673 = i68cf4ba30936a211(Cx { fp: cx.fp.wrapping_add(19968), ..cx }, v667, splat64(a0 as u64), v91, v671, v672);
															v675 = ceq_r(v673, splat(0u32 as u32));
															v676 = and_r(v667, v675);
															v677 = bsl_r(v676, splat(8u32 as u32), v665);
															v678 = orr_r(v666, v676);
															v679 = bic_r(v667, v678);
															v680 = any(&v679);
															if v680 {
																'b115: {
																	v690 = ceq_r(v673, splat(1u32 as u32));
																	v691 = v690;
																	v692 = and_r(v679, v691);
																	v693 = any(&v692);
																	if v693 {
																		v696 = ld64n((cx.fp as u64).wrapping_add(16384) as u64);
																		v697 = id053be7395c81d06(Cx { fp: cx.fp.wrapping_add(19968), ..cx }, v692, a1, a4, v418, v696);
																		v699 = bsl_r(v692, ceq_r(v697, splat(4294967295u32 as u32)), v690);
																		v702 = v699;
																		break 'b115;
																	} else {
																		v702 = v690;
																		break 'b115;
																	}
																}
																v703 = v702;
																v704 = and_r(v679, v703);
																v705 = bsl_r(v704, splat(if true { u32::MAX } else { 0 }), v641);
																v707 = ceq_r(v673, splat(6u32 as u32));
																v708 = and_r(v679, v707);
																v709 = bsl_r(v708, splat(if true { u32::MAX } else { 0 }), v642);
																(v683, v684, v685, v686) = (v678, v677, v705, v709);
																break 'b91;
															} else {
																(v683, v684, v685, v686) = (v678, v677, v641, v642);
																break 'b91;
															}
														} else {
															(v683, v684, v685, v686) = (v666, v665, v641, v642);
															break 'b91;
														}
													}
													v687 = bic_r(v656, v683);
													v688 = any(&v687);
													if v688 {
														v712 = bsl_r(v687, add_r(v638, splat(1u32 as u32)), v638);
														(v637, v638, v639, v640, v641, v642, v643) = (v687, v712, v684, v683, v685, v686, v661);
														continue 'l59;
													} else {
														(v646, v647, v648, v649, v650) = (v683, v684, v685, v686, v661);
														break 'b73;
													}
												} else {
													(v646, v647, v648, v649, v650) = (v640, v639, v641, v642, v643);
													break 'b73;
												}
											} else {
												(v646, v647, v648, v649, v650) = (v640, v639, v641, v642, v643);
												break 'b73;
											}
										}
										'b94: {
											v651 = bic_r(v436, v646);
											v652 = any(&v651);
											if v652 {
												'b106: {
													v715 = v476;
													v716 = bic_r(v651, v715);
													v717 = any(&v716);
													if v717 {
														v730 = idd26548d97743222(Cx { fp: cx.fp.wrapping_add(19968), ..cx }, v716, a1, v472, v474);
														v731 = bsl_r(v716, v730, splat(4294967295u32 as u32));
														v734 = v731;
														break 'b106;
													} else {
														v734 = splat(4294967295u32 as u32);
														break 'b106;
													}
												}
												'b123: {
													v735 = and_r(v651, v715);
													v736 = any(&v735);
													if v736 {
														(v745, v746, v747) = (v735, splat(0u32 as u32), splat(4294967295u32 as u32));
														'l122: loop {
															'b139: {
																v748 = any(&v745);
																if v748 {
																	v767 = clt_r(v746, splat(6u32 as u32));
																	v770 = and_r(v767, ceq_r(v747, splat(4294967295u32 as u32)));
																	v771 = and_r(v745, v770);
																	v772 = any(&v771);
																	if v772 {
																		'b152: {
																			v777 = add_r(splat(320u32 as u32), mul_r(splat(4u32 as u32), add_r(splat(7u32 as u32), v746)));
																			v779 = add64(splat64(a1 as u64), cat_w(v777, R([vdupq_n_u32(0); 1])));
																			v780 = ld_u32((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v771, v777), 1);
																			v782 = ne64(cat_w(v780, R([vdupq_n_u32(0); 1])), splat64((0i64 as i64) as u64));
																			v783 = v782;
																			v784 = and_r(v771, v783);
																			v785 = any(&v784);
																			if v785 {
																				v788 = ld_u32((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v784, v777), 1);
																				v791 = bsl_r(v784, eq64(cat_w(v788, R([vdupq_n_u32(0); 1])), v472), v782);
																				v794 = v791;
																				break 'b152;
																			} else {
																				v794 = v782;
																				break 'b152;
																			}
																		}
																		v795 = v794;
																		v796 = and_r(v771, v795);
																		v797 = bsl_r(v796, v746, v747);
																		v798 = bic_r(v771, v646);
																		v799 = any(&v798);
																		if v799 {
																			v802 = bsl_r(v798, add_r(v746, splat(1u32 as u32)), v746);
																			(v745, v746, v747) = (v798, v802, v797);
																			continue 'l122;
																		} else {
																			v750 = v797;
																			break 'b139;
																		}
																	} else {
																		v750 = v747;
																		break 'b139;
																	}
																} else {
																	v750 = v747;
																	break 'b139;
																}
															}
															v751 = bic_r(v735, v646);
															v753 = ceq_r(v750, splat(4294967295u32 as u32));
															v754 = and_r(v751, v753);
															v755 = bsl_r(v754, splat(7u32 as u32), v647);
															v756 = orr_r(v646, v754);
															v757 = bic_r(v751, v756);
															v759 = orr_r(v648, v649);
															v760 = and_r(v757, v759);
															v761 = bsl_r(v760, splat(5u32 as u32), v755);
															v762 = orr_r(v756, v760);
															v763 = bic_r(v757, v762);
															v764 = bsl_r(v763, splat(5u32 as u32), v650);
															v765 = bsl_r(v763, v750, v422);
															(v740, v741, v742, v743) = (v761, v762, v764, v765);
															break 'b123;
														}
													} else {
														(v740, v741, v742, v743) = (v647, v646, v650, v422);
														break 'b123;
													}
												}
												'b142: {
													if v717 {
														v806 = eq64(v468, splat64(v106 as u64));
														v807 = and_r(v716, v806);
														v808 = bic_r(v716, v806);
														v811 = and_r(ceq_r(v442, R([vdupq_n_u32(0); 1])), v648);
														v812 = and_r(v807, v811);
														v813 = bsl_r(v812, splat(4u32 as u32), v740);
														v814 = orr_r(v741, v812);
														v815 = bic_r(v807, v814);
														v816 = bic_r(v815, v443);
														v818 = bsl_r(v815, bsl_r(v816, splat(4u32 as u32), splat(1u32 as u32)), v742);
														v820 = ceq_r(v734, splat(4294967295u32 as u32));
														v821 = bic_r(v815, v820);
														v823 = bsl_r(v815, bsl_r(v821, v734, splat(255u32 as u32)), v743);
														v824 = bsl_r(v815, splat(1u32 as u32), splat(0u32 as u32));
														v825 = any(&v808);
														if v825 {
															'b155: {
																v836 = and_r(v649, v127);
																v839 = orr_r(v648, and_r(v836, ceq_r(v130, R([vdupq_n_u32(0); 1]))));
																v840 = v839;
																v841 = bic_r(v808, v840);
																v842 = any(&v841);
																if v842 {
																	'b164: {
																		v845 = v127;
																		v846 = and_r(v841, v845);
																		v847 = any(&v846);
																		if v847 {
																			'b168: {
																				v864 = eq64(v472, v99);
																				v865 = v864;
																				v866 = bic_r(v846, v865);
																				v867 = any(&v866);
																				if v867 {
																					v873 = i7406abfa00f47cf1(Cx { fp: cx.fp.wrapping_add(19968), ..cx }, v866, a0, v472);
																					v874 = bsl_r(v866, v873, v864);
																					v877 = v874;
																					break 'b168;
																				} else {
																					v877 = v864;
																					break 'b168;
																				}
																			}
																			v878 = bsl_r(v846, v877, v127);
																			v870 = v878;
																			break 'b164;
																		} else {
																			v870 = v127;
																			break 'b164;
																		}
																	}
																	v871 = bsl_r(v841, v870, v839);
																	v850 = v871;
																	break 'b155;
																} else {
																	v850 = v839;
																	break 'b155;
																}
															}
															v853 = orr_r(v442, and_r(v850, v423));
															v854 = bic_r(v808, v853);
															v855 = v850;
															v856 = bic_r(v854, v855);
															v859 = bsl_r(v808, bsl_r(v854, bsl_r(v856, splat(3u32 as u32), splat(2u32 as u32)), splat(1u32 as u32)), v818);
															v860 = bic_r(v808, v820);
															v862 = bsl_r(v808, bsl_r(v860, v734, splat(255u32 as u32)), v823);
															(v828, v829, v830, v831, v832) = (v814, v859, v862, v824, v813);
															break 'b142;
														} else {
															(v828, v829, v830, v831, v832) = (v814, v818, v823, v824, v813);
															break 'b142;
														}
													} else {
														(v828, v829, v830, v831, v832) = (v741, v742, v743, splat(0u32 as u32), v740);
														break 'b142;
													}
												}
												v833 = bic_r(v651, v828);
												v834 = any(&v833);
												if v834 {
													'b167: {
														v880 = ceq_r(v829, splat(1u32 as u32));
														v883 = orr_r(v880, ceq_r(v829, splat(2u32 as u32)));
														v884 = and_r(v833, v883);
														v885 = any(&v884);
														if v885 {
															'b169: {
																v889 = ceq_r(v734, splat(4294967295u32 as u32));
																v890 = bic_r(v884, v889);
																v891 = any(&v890);
																if v891 {
																	v948 = ceq_r(v734, splat(2u32 as u32));
																	v949 = bic_r(v890, v948);
																	v951 = ceq_r(v734, splat(3u32 as u32));
																	v952 = bic_r(v949, v951);
																	v954 = ceq_r(v734, splat(6u32 as u32));
																	v955 = bic_r(v952, v954);
																	v959 = bsl_r(v890, bsl_r(v949, bsl_r(v952, bsl_r(v955, splat(1u32 as u32), splat(4294967295u32 as u32)), splat(2u32 as u32)), splat(3u32 as u32)), splat(4294967295u32 as u32));
																	v962 = v959;
																	break 'b169;
																} else {
																	v962 = splat(4294967295u32 as u32);
																	break 'b169;
																}
															}
															'b177: {
																v964 = cne_r(v962, splat(4294967295u32 as u32));
																v965 = and_r(v884, v964);
																v966 = any(&v965);
																if v966 {
																	'b181: {
																		v968 = ld64n((cx.fp as u64).wrapping_add(13568) as u64);
																		v969 = if2a937dc33fc1c32(Cx { fp: cx.fp.wrapping_add(19968), ..cx }, v965, a0, v91, v95, v968, v464, v962);
																		v970 = cne_r(v969, splat(4294967295u32 as u32));
																		v971 = v970;
																		v972 = and_r(v965, v971);
																		v973 = any(&v972);
																		if v973 {
																			v983 = cat_w(v969, R([vdupq_n_u32(0); 1]));
																			v984 = fla((cx.fp as u64).wrapping_add(18176), 8);
																			v985 = i68cf4ba30936a211(Cx { fp: cx.fp.wrapping_add(19968), ..cx }, v972, splat64(a0 as u64), v91, v983, v984);
																			v987 = bsl_r(v972, ceq_r(v985, splat(1u32 as u32)), v970);
																			v990 = v987;
																			break 'b181;
																		} else {
																			v990 = v970;
																			break 'b181;
																		}
																	}
																	v991 = v990;
																	v992 = and_r(v965, v991);
																	v993 = any(&v992);
																	if v993 {
																		v995 = fla((cx.fp as u64).wrapping_add(18176), 8);
																		v996 = ld64n((cx.fp as u64).wrapping_add(18176) as u64);
																		v997 = id053be7395c81d06(Cx { fp: cx.fp.wrapping_add(19968), ..cx }, v992, a1, a4, v418, v996);
																		v999 = cne_r(v997, splat(4294967295u32 as u32));
																		v1000 = and_r(v992, v999);
																		v1001 = any(&v1000);
																		if v1001 {
																			'b202: {
																				v1006 = add_r(a4, mul_r(splat(4u32 as u32), add_r(v997, splat(1u32 as u32))));
																				v1009 = ld_u32((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v1000, v1006), 1);
																				v1011 = and_r(R(core::array::from_fn(|r| vshlq_u32(v1009.0[r], vdupq_n_s32(-(((8u32 as u32) % 32) as i32))))), splat(255u32 as u32));
																				v1012 = clt_r(v1011, splat(6u32 as u32));
																				v1013 = v1012;
																				v1014 = and_r(v1000, v1013);
																				v1015 = any(&v1014);
																				if v1015 {
																					v1019 = and_r(R(core::array::from_fn(|r| vshlq_u32(v1009.0[r], vdupq_n_s32(-(((16u32 as u32) % 32) as i32))))), splat(255u32 as u32));
																					v1021 = ceq_r(v1011, splat(2u32 as u32));
																					v1022 = bic_r(v1014, v1021);
																					v1024 = ceq_r(v1011, splat(3u32 as u32));
																					v1025 = bic_r(v1022, v1024);
																					v1027 = ceq_r(v1011, splat(6u32 as u32));
																					v1028 = bic_r(v1025, v1027);
																					v1033 = bsl_r(v1014, ceq_r(v1019, bsl_r(v1022, bsl_r(v1025, bsl_r(v1028, splat(1u32 as u32), splat(4294967295u32 as u32)), splat(2u32 as u32)), splat(3u32 as u32))), v1012);
																					v1036 = v1033;
																					break 'b202;
																				} else {
																					v1036 = v1012;
																					break 'b202;
																				}
																			}
																			v1037 = v1036;
																			v1038 = and_r(v1000, v1037);
																			v1039 = bsl_r(v1038, v1009, splat(4294967295u32 as u32));
																			v976 = v1039;
																			break 'b177;
																		} else {
																			v976 = splat(4294967295u32 as u32);
																			break 'b177;
																		}
																	} else {
																		v976 = splat(4294967295u32 as u32);
																		break 'b177;
																	}
																} else {
																	v976 = splat(4294967295u32 as u32);
																	break 'b177;
																}
															}
															'b188: {
																v978 = cne_r(v976, splat(4294967295u32 as u32));
																v979 = and_r(v884, v978);
																v980 = bic_r(v884, v978);
																v981 = any(&v979);
																if v981 {
																	v1042 = bsl_r(v979, and_r(v976, splat(255u32 as u32)), splat(255u32 as u32));
																	v1045 = v1042;
																	break 'b188;
																} else {
																	v1045 = splat(255u32 as u32);
																	break 'b188;
																}
															}
															v1050 = orr_r(ceq_r(and_r(v100, ceq_r(v734, splat(6u32 as u32))), R([vdupq_n_u32(0); 1])), v442);
															v1051 = and_r(v980, v1050);
															v1052 = bsl_r(v1051, v424, splat(4294967295u32 as u32));
															v1053 = bsl_r(v1051, v424, v1045);
															v1055 = bsl_r(v1051, add_r(v424, splat(1u32 as u32)), v424);
															(v894, v895, v896) = (v1052, v1053, v1055);
															break 'b167;
														} else {
															(v894, v895, v896) = (splat(4294967295u32 as u32), splat(255u32 as u32), v424);
															break 'b167;
														}
													}
													v898 = add_r(a4, mul_r(splat(4u32 as u32), v418));
													{ let i = words1(v898); stj_u32(v833, v829, |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
													v904 = add_r(a4, mul_r(splat(4u32 as u32), add_r(v418, splat(1u32 as u32))));
													v906 = add64(splat64(a1 as u64), cat_w(v904, R([vdupq_n_u32(0); 1])));
													{ let i = words1(v904); stj_u32(v833, (lo::<1, 2>(v472)), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
													v911 = add_r(a4, mul_r(splat(4u32 as u32), add_r(v418, splat(2u32 as u32))));
													{ let i = words1(v911); stj_u32(v833, v474, |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
													v917 = add_r(a4, mul_r(splat(4u32 as u32), add_r(v418, splat(3u32 as u32))));
													v919 = add64(splat64(a1 as u64), cat_w(v917, R([vdupq_n_u32(0); 1])));
													v921 = orr_r(v830, R(core::array::from_fn(|r| vshlq_u32(v486.0[r], vdupq_n_s32((((8u32 as u32) % 32) as i32))))));
													{ let i = words1(v917); stj_u32(v833, orr_r(v921, R(core::array::from_fn(|r| vshlq_u32(v831.0[r], vdupq_n_s32((((16u32 as u32) % 32) as i32)))))), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
													v927 = add_r(a4, mul_r(splat(4u32 as u32), add_r(v418, splat(4u32 as u32))));
													v929 = add64(splat64(a1 as u64), cat_w(v927, R([vdupq_n_u32(0); 1])));
													v930 = ld64n((cx.fp as u64).wrapping_add(13568) as u64);
													{ let i = words1(v927); stj_u32(v833, (lo::<1, 2>(v930)), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
													v935 = add_r(a4, mul_r(splat(4u32 as u32), add_r(v418, splat(5u32 as u32))));
													v937 = add64(splat64(a1 as u64), cat_w(v935, R([vdupq_n_u32(0); 1])));
													{ let i = words1(v935); stj_u32(v833, (lo::<1, 2>(v464)), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
													v942 = add_r(a4, mul_r(splat(4u32 as u32), add_r(v418, splat(6u32 as u32))));
													{ let i = words1(v942); stj_u32(v833, v894, |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
													(v1057, v1058, v1059) = (v833, splat(0u32 as u32), splat(0u32 as u32));
													'l170: loop {
														'b180: {
															v1060 = any(&v1057);
															if v1060 {
																v1079 = clt_r(v1058, v474);
																v1080 = and_r(v1057, v1079);
																v1081 = any(&v1080);
																if v1081 {
																	'b191: {
																		v1084 = ld64n((cx.fp as u64).wrapping_add(13568) as u64);
																		v1085 = if2a937dc33fc1c32(Cx { fp: cx.fp.wrapping_add(19968), ..cx }, v1080, a0, v91, v95, v1084, v464, v1058);
																		v1086 = cat_w(v1085, R([vdupq_n_u32(0); 1]));
																		v1087 = fla((cx.fp as u64).wrapping_add(18176), 8);
																		v1088 = i68cf4ba30936a211(Cx { fp: cx.fp.wrapping_add(19968), ..cx }, v1080, splat64(a0 as u64), v91, v1086, v1087);
																		v1089 = add_r(v418, splat(8u32 as u32));
																		v1091 = add_r(v1089, mul_r(splat(4u32 as u32), v1058));
																		v1093 = add_r(a4, mul_r(splat(4u32 as u32), v1091));
																		v1095 = add64(splat64(a1 as u64), cat_w(v1093, R([vdupq_n_u32(0); 1])));
																		{ let i = words1(v1093); stj_u32(v1080, splat(0u32 as u32), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																		v1098 = ceq_r(v1088, splat(1u32 as u32));
																		v1099 = and_r(v1080, v1098);
																		v1100 = any(&v1099);
																		if v1100 {
																			v1103 = ld64n((cx.fp as u64).wrapping_add(18176) as u64);
																			v1104 = id053be7395c81d06(Cx { fp: cx.fp.wrapping_add(19968), ..cx }, v1099, a1, a4, v1091, v1103);
																			v1105 = cne_r(v1104, splat(4294967295u32 as u32));
																			v1108 = and_r(v1105, cge_r(v1104, v418));
																			v1109 = and_r(v1099, v1108);
																			v1110 = bic_r(v1099, v1108);
																			v1111 = bsl_r(v1109, splat(3u32 as u32), v1088);
																			v1114 = add_r(a4, mul_r(splat(4u32 as u32), add_r(v1104, splat(1u32 as u32))));
																			v1116 = add64(splat64(a1 as u64), cat_w(v1114, R([vdupq_n_u32(0); 1])));
																			v1117 = ld_u32(base_on(&v1109, 0u64.wrapping_add((a1 as u64))), ix_on(v1109, v1114), 1);
																			v1118 = bsl_r(v1109, v1117, splat(0u32 as u32));
																			v1119 = any(&v1110);
																			if v1119 {
																				v1162 = v1105;
																				v1163 = and_r(v1110, v1162);
																				v1164 = bic_r(v1110, v1162);
																				v1165 = bsl_r(v1163, splat(2u32 as u32), v1111);
																				v1166 = ld_u32(base_on(&v1163, 0u64.wrapping_add((a1 as u64))), ix_on(v1163, v1114), 1);
																				v1167 = bsl_r(v1163, v1166, v1118);
																				v1168 = any(&v1164);
																				if v1168 {
																					'b203: {
																						v1172 = and_r(v100, cne_r(v734, splat(4294967295u32 as u32)));
																						v1175 = and_r(v1172, ceq_r(v1058, splat(0u32 as u32)));
																						v1176 = and_r(v1164, v1175);
																						v1177 = bic_r(v1164, v1175);
																						v1178 = any(&v1176);
																						if v1178 {
																							v1181 = bsl_r(v1176, splat(65535u32 as u32), v1167);
																							v1184 = v1181;
																							break 'b203;
																						} else {
																							v1184 = v1167;
																							break 'b203;
																						}
																					}
																					v1185 = any(&v1177);
																					if v1185 {
																						v1188 = ceq_r(v734, splat(4294967295u32 as u32));
																						v1189 = bic_r(v1177, v1188);
																						v1192 = orr_r(v895, R(core::array::from_fn(|r| vshlq_u32(bsl_r(v1189, v734, splat(254u32 as u32)).0[r], vdupq_n_s32((((8u32 as u32) % 32) as i32))))));
																						v1195 = bsl_r(v1177, orr_r(v1192, R(core::array::from_fn(|r| vshlq_u32(v1058.0[r], vdupq_n_s32((((16u32 as u32) % 32) as i32)))))), v1184);
																						(v1122, v1123) = (v1165, v1195);
																						break 'b191;
																					} else {
																						(v1122, v1123) = (v1165, v1184);
																						break 'b191;
																					}
																				} else {
																					(v1122, v1123) = (v1165, v1167);
																					break 'b191;
																				}
																			} else {
																				(v1122, v1123) = (v1111, v1118);
																				break 'b191;
																			}
																		} else {
																			(v1122, v1123) = (v1088, splat(0u32 as u32));
																			break 'b191;
																		}
																	}
																	v1124 = ceq_r(v1122, splat(2u32 as u32));
																	v1126 = orr_r(v1124, ceq_r(v1122, splat(4u32 as u32)));
																	v1129 = orr_r(v1126, ceq_r(v1122, splat(5u32 as u32)));
																	v1130 = and_r(v1080, v1129);
																	v1133 = bsl_r(v1130, orr_r(v1059, R(core::array::from_fn(|r| vshlq_u32(splat(1u32 as u32).0[r], vreinterpretq_s32_u32(vandq_u32(v1058.0[r], vdupq_n_u32(31))))))), v1059);
																	{ let i = words1(v1093); stj_u32(v1080, v1122, |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																	v1137 = add_r(a4, mul_r(splat(4u32 as u32), add_r(v1091, splat(1u32 as u32))));
																	{ let i = words1(v1137); stj_u32(v1080, v1123, |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																	v1143 = add_r(a4, mul_r(splat(4u32 as u32), add_r(v1091, splat(2u32 as u32))));
																	v1145 = add64(splat64(a1 as u64), cat_w(v1143, R([vdupq_n_u32(0); 1])));
																	v1146 = ld64n((cx.fp as u64).wrapping_add(18176) as u64);
																	{ let i = words1(v1143); stj_u32(v1080, (lo::<1, 2>(v1146)), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																	v1151 = add_r(a4, mul_r(splat(4u32 as u32), add_r(v1091, splat(3u32 as u32))));
																	v1153 = add64(splat64(a1 as u64), cat_w(v1151, R([vdupq_n_u32(0); 1])));
																	v1154 = ld64n((cx.fp as u64).wrapping_add(18176) as u64);
																	{ let i = words1(v1151); stj_u32(v1080, (lo::<1, 2>(shr64(v1154, (32u64 as u32) % 64))), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																	v1159 = bic_r(v1080, v828);
																	v1160 = any(&v1159);
																	if v1160 {
																		v1199 = bsl_r(v1159, add_r(v1058, splat(1u32 as u32)), v1058);
																		(v1057, v1058, v1059) = (v1159, v1199, v1133);
																		continue 'l170;
																	} else {
																		v1062 = v1133;
																		break 'b180;
																	}
																} else {
																	v1062 = v1059;
																	break 'b180;
																}
															} else {
																v1062 = v1059;
																break 'b180;
															}
														}
														v1065 = add_r(a4, mul_r(splat(4u32 as u32), add_r(v418, splat(7u32 as u32))));
														{ let i = words1(v1065); stj_u32(v833, v1062, |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
														v1072 = bsl_r(v833, add_r(v418, add_r(splat(8u32 as u32), mul_r(splat(4u32 as u32), v474))), v418);
														v1074 = ne64(v468, splat64(v103 as u64));
														v1075 = and_r(v833, v1074);
														v1076 = bsl_r(v1075, splat(if false { u32::MAX } else { 0 }), v423);
														(v720, v721, v722, v723, v724, v725, v726) = (v828, v1072, v832, v829, v830, v1076, v896);
														break 'b94;
													}
												} else {
													(v720, v721, v722, v723, v724, v725, v726) = (v828, v418, v832, v829, v830, v423, v424);
													break 'b94;
												}
											} else {
												(v720, v721, v722, v723, v724, v725, v726) = (v646, v418, v647, v650, v422, v423, v424);
												break 'b94;
											}
										}
										v727 = bic_r(v436, v720);
										v728 = any(&v727);
										if v728 {
											v1203 = bsl_r(v727, add_r(v416, splat(1u32 as u32)), v416);
											(v415, v416, v417, v418, v419, v420, v421, v422, v423, v424) = (v727, v1203, v459, v721, v720, v722, v723, v724, v725, v726);
											continue 'l29;
										} else {
											(v427, v428, v429, v430) = (v720, v721, v726, v722);
											break 'b41;
										}
									}
								} else {
									(v427, v428, v429, v430) = (v419, v418, v424, v420);
									break 'b41;
								}
							} else {
								(v427, v428, v429, v430) = (v419, v418, v424, v420);
								break 'b41;
							}
						}
						v431 = bic_r(v269, v427);
						v432 = any(&v431);
						if v432 {
							'b60: {
								v1206 = and_r(v431, v162);
								v1207 = any(&v1206);
								if v1207 {
									v1211 = add_r(a4, mul_r(splat(4u32 as u32), v428));
									{ let i = words1(v1211); stj_u32(v1206, splat(8u32 as u32), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
									v1217 = add_r(a4, mul_r(splat(4u32 as u32), add_r(v428, splat(1u32 as u32))));
									{ let i = words1(v1217); stj_u32(v1206, v146, |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
									v1223 = add_r(a4, mul_r(splat(4u32 as u32), add_r(v428, splat(2u32 as u32))));
									{ let i = words1(v1223); stj_u32(v1206, splat(0u32 as u32), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
									v1229 = add_r(a4, mul_r(splat(4u32 as u32), add_r(v428, splat(3u32 as u32))));
									{ let i = words1(v1229); stj_u32(v1206, splat(255u32 as u32), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
									v1235 = add_r(a4, mul_r(splat(4u32 as u32), add_r(v428, splat(4u32 as u32))));
									{ let i = words1(v1235); stj_u32(v1206, splat(4294967295u32 as u32), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
									v1241 = add_r(a4, mul_r(splat(4u32 as u32), add_r(v428, splat(5u32 as u32))));
									{ let i = words1(v1241); stj_u32(v1206, splat(4294967295u32 as u32), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
									v1247 = add_r(a4, mul_r(splat(4u32 as u32), add_r(v428, splat(6u32 as u32))));
									{ let i = words1(v1247); stj_u32(v1206, splat(4294967295u32 as u32), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
									v1253 = add_r(a4, mul_r(splat(4u32 as u32), add_r(v428, splat(7u32 as u32))));
									{ let i = words1(v1253); stj_u32(v1206, splat(0u32 as u32), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
									{ let i = words1(v174); stj_u32(v1206, v429, |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
									v1258 = bsl_r(v1206, splat(0u32 as u32), v430);
									v1259 = orr_r(v427, v1206);
									(v1262, v1263) = (v1259, v1258);
									break 'b60;
								} else {
									(v1262, v1263) = (v427, v430);
									break 'b60;
								}
							}
							v1264 = bic_r(v431, v1262);
							v1265 = any(&v1264);
							if v1265 {
								v1268 = add_r(a4, mul_r(splat(4u32 as u32), v428));
								{ let i = words1(v1268); stj_u32(v1264, splat(6u32 as u32), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
								v1274 = add_r(a4, mul_r(splat(4u32 as u32), add_r(v428, splat(1u32 as u32))));
								{ let i = words1(v1274); stj_u32(v1264, v146, |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
								v1280 = add_r(a4, mul_r(splat(4u32 as u32), add_r(v428, splat(2u32 as u32))));
								{ let i = words1(v1280); stj_u32(v1264, v132, |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
								v1286 = add_r(a4, mul_r(splat(4u32 as u32), add_r(v428, splat(3u32 as u32))));
								{ let i = words1(v1286); stj_u32(v1264, splat(255u32 as u32), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
								v1292 = add_r(a4, mul_r(splat(4u32 as u32), add_r(v428, splat(4u32 as u32))));
								{ let i = words1(v1292); stj_u32(v1264, splat(4294967295u32 as u32), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
								v1298 = add_r(a4, mul_r(splat(4u32 as u32), add_r(v428, splat(5u32 as u32))));
								{ let i = words1(v1298); stj_u32(v1264, splat(4294967295u32 as u32), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
								v1304 = add_r(a4, mul_r(splat(4u32 as u32), add_r(v428, splat(6u32 as u32))));
								{ let i = words1(v1304); stj_u32(v1264, splat(4294967295u32 as u32), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
								(v1310, v1311, v1312, v1313, v1314) = (v1264, splat(0u32 as u32), v1263, v1262, splat(0u32 as u32));
								'l74: loop {
									'b97: {
										v1315 = any(&v1310);
										if v1315 {
											v1324 = clt_r(v1311, v132);
											v1325 = and_r(v1310, v1324);
											v1326 = any(&v1325);
											if v1326 {
												'b120: {
													v1329 = i655251790e20bad6(Cx { fp: cx.fp.wrapping_add(19968), ..cx }, v1325, a0, v91, v95, v131, v131, v1311);
													v1331 = ceq_r(v1329, splat(4294967295u32 as u32));
													v1332 = and_r(v1325, v1331);
													v1333 = bsl_r(v1332, splat(8u32 as u32), v1312);
													v1334 = orr_r(v1313, v1332);
													v1335 = bic_r(v1325, v1334);
													v1336 = any(&v1335);
													if v1336 {
														'b124: {
															v1339 = cat_w(v1329, R([vdupq_n_u32(0); 1]));
															v1340 = fla((cx.fp as u64).wrapping_add(13568), 8);
															v1341 = i68cf4ba30936a211(Cx { fp: cx.fp.wrapping_add(19968), ..cx }, v1335, splat64(a0 as u64), v91, v1339, v1340);
															v1342 = add_r(v428, splat(8u32 as u32));
															v1344 = add_r(v1342, mul_r(splat(4u32 as u32), v1311));
															v1346 = ceq_r(v1341, splat(1u32 as u32));
															v1347 = and_r(v1335, v1346);
															v1348 = bic_r(v1335, v1346);
															v1349 = any(&v1347);
															if v1349 {
																v1358 = ld64n((cx.fp as u64).wrapping_add(13568) as u64);
																v1359 = id053be7395c81d06(Cx { fp: cx.fp.wrapping_add(19968), ..cx }, v1347, a1, a4, v428, v1358);
																v1361 = ceq_r(v1359, splat(4294967295u32 as u32));
																v1362 = and_r(v1347, v1361);
																v1363 = bsl_r(v1362, splat(6u32 as u32), v1333);
																v1364 = orr_r(v1334, v1362);
																v1365 = bic_r(v1347, v1364);
																v1366 = bsl_r(v1365, splat(2u32 as u32), v1341);
																v1369 = add_r(a4, mul_r(splat(4u32 as u32), add_r(v1359, splat(1u32 as u32))));
																v1372 = ld_u32(base_on(&v1365, 0u64.wrapping_add((a1 as u64))), ix_on(v1365, v1369), 1);
																v1373 = bsl_r(v1365, v1372, splat(0u32 as u32));
																(v1376, v1377, v1378, v1379) = (v1366, v1363, v1364, v1373);
																break 'b124;
															} else {
																(v1376, v1377, v1378, v1379) = (v1341, v1333, v1334, splat(0u32 as u32));
																break 'b124;
															}
														}
														v1381 = ceq_r(v1376, splat(6u32 as u32));
														v1382 = and_r(v1348, v1381);
														v1383 = bic_r(v1348, v1381);
														v1384 = bsl_r(v1382, splat(6u32 as u32), v1377);
														v1385 = orr_r(v1378, v1382);
														v1387 = ceq_r(v1376, splat(0u32 as u32));
														v1388 = and_r(v1383, v1387);
														v1389 = bsl_r(v1388, splat(8u32 as u32), v1384);
														v1390 = orr_r(v1385, v1388);
														v1391 = bic_r(v1335, v1390);
														v1392 = any(&v1391);
														if v1392 {
															v1396 = bsl_r(v1391, orr_r(v1314, R(core::array::from_fn(|r| vshlq_u32(splat(1u32 as u32).0[r], vreinterpretq_s32_u32(vandq_u32(v1311.0[r], vdupq_n_u32(31))))))), v1314);
															v1398 = add_r(a4, mul_r(splat(4u32 as u32), v1344));
															{ let i = words1(v1398); stj_u32(v1391, v1376, |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
															v1404 = add_r(a4, mul_r(splat(4u32 as u32), add_r(v1344, splat(1u32 as u32))));
															{ let i = words1(v1404); stj_u32(v1391, v1379, |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
															v1410 = add_r(a4, mul_r(splat(4u32 as u32), add_r(v1344, splat(2u32 as u32))));
															v1412 = add64(splat64(a1 as u64), cat_w(v1410, R([vdupq_n_u32(0); 1])));
															v1413 = ld64n((cx.fp as u64).wrapping_add(13568) as u64);
															{ let i = words1(v1410); stj_u32(v1391, (lo::<1, 2>(v1413)), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
															v1418 = add_r(a4, mul_r(splat(4u32 as u32), add_r(v1344, splat(3u32 as u32))));
															v1420 = add64(splat64(a1 as u64), cat_w(v1418, R([vdupq_n_u32(0); 1])));
															v1421 = ld64n((cx.fp as u64).wrapping_add(13568) as u64);
															{ let i = words1(v1418); stj_u32(v1391, (lo::<1, 2>(shr64(v1421, (32u64 as u32) % 64))), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
															(v1352, v1353, v1354) = (v1390, v1389, v1396);
															break 'b120;
														} else {
															(v1352, v1353, v1354) = (v1390, v1389, v1314);
															break 'b120;
														}
													} else {
														(v1352, v1353, v1354) = (v1334, v1333, v1314);
														break 'b120;
													}
												}
												v1355 = bic_r(v1325, v1352);
												v1356 = any(&v1355);
												if v1356 {
													v1429 = bsl_r(v1355, add_r(v1311, splat(1u32 as u32)), v1311);
													(v1310, v1311, v1312, v1313, v1314) = (v1355, v1429, v1353, v1352, v1354);
													continue 'l74;
												} else {
													(v1317, v1318, v1319) = (v1352, v1354, v1353);
													break 'b97;
												}
											} else {
												(v1317, v1318, v1319) = (v1313, v1314, v1312);
												break 'b97;
											}
										} else {
											(v1317, v1318, v1319) = (v1313, v1314, v1312);
											break 'b97;
										}
									}
									v1320 = bic_r(v1264, v1317);
									v1321 = any(&v1320);
									if v1321 {
										v1434 = add_r(a4, mul_r(splat(4u32 as u32), add_r(v428, splat(7u32 as u32))));
										{ let i = words1(v1434); stj_u32(v1320, v1318, |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
										{ let i = words1(v174); stj_u32(v1320, v429, |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
										v1439 = bsl_r(v1320, splat(0u32 as u32), v1319);
										v110 = v1439;
										break 'b10;
									} else {
										v110 = v1319;
										break 'b10;
									}
								}
							} else {
								v110 = v1263;
								break 'b10;
							}
						} else {
							v110 = v430;
							break 'b10;
						}
					}
				} else {
					v110 = v266;
					break 'b10;
				}
			}
		} else {
			v110 = splat(0u32 as u32);
			break 'b10;
		}
	}
	return v110;
}

/// `merge_pscan_items`'s chunk of every lane.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ie45ff35dce8f45f8(cx: Cx) {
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
	i6cd0c0a736e42a66(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64);
	return;
}

/// `src_place`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ie4a6f12ea8c420a4(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: R<1>, a3: R<1>, a4: R<1>, a5: R<1>) -> R<1> {
	let mut v0: R<1>;
	let mut v12: R<1>;
	let mut v14: R<1>;
	let mut v16: R<1>;
	let mut v18: R<1>;
	let mut v21: R<1>;
	let mut v23: R<1>;
	let mut v26: R<1>;
	let mut v27: R<1>;
	let mut v29: R<1>;
	let mut v31: R<1>;
	let mut v32: R<1>;
	let mut v33: R<1>;
	let mut v34: bool;
	let mut v39: R<1>;
	let mut v40: R<1>;
	let mut v41: bool;
	let mut v36: R<1>;
	let mut v45: R<1>;
	let mut v46: R<1>;
	let mut v47: R<1>;
	let mut v48: bool;
	let mut v53: R<1>;
	let mut v54: R<1>;
	let mut v56: R<1>;
	let mut v61: R<1>;
	let mut v62: R<1>;
	let mut v63: R<1>;
	let mut v59: R<1>;
	let mut v64: bool;
	let mut v71: R<1>;
	let mut v72: R<1>;
	let mut v73: bool;
	let mut v98: R<1>;
	let mut v77: R<1>;
	let mut v79: R<1>;
	let mut v82: R<1>;
	let mut v83: R<1>;
	let mut v84: R<1>;
	let mut v85: R<1>;
	let mut v89: R<1>;
	let mut v90: R<1>;
	let mut v91: R<1>;
	let mut v93: R<1>;
	let mut v94: R<1>;
	let mut v68: R<1>;
	v0 = k;
	v12 = mul_r(a4, splat(16u32 as u32));
	v14 = mul_r(bsl_r(v0, { let w0 = words1(a5); let w1 = words1(v12); regs1(core::array::from_fn(|j| ((((w0[j] as u32)).checked_div(((w1[j] as u32))).unwrap_or(0)) as u32))) }, R([vdupq_n_u32(0); 1])), v12);
	v16 = mul_r(bsl_r(v0, { let w0 = words1(a5); let w1 = words1(a4); regs1(core::array::from_fn(|j| ((((w0[j] as u32)).checked_div(((w1[j] as u32))).unwrap_or(0)) as u32))) }, R([vdupq_n_u32(0); 1])), a4);
	v18 = add_r(a2, mul_r(splat(4u32 as u32), a5));
	v21 = ld_u32((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v0, v18), 1);
	v23 = add_r(v14, sub_r(a5, v16));
	v26 = clt_r(sub_r(a3, v14), v12);
	v27 = bic_r(v0, v26);
	v29 = bsl_r(v27, add_r(v14, v12), a3);
	(v31, v32, v33) = (v0, v14, v23);
	'l1: loop {
		'b6: {
			v34 = any(&v31);
			if v34 {
				v39 = clt_r(v32, v29);
				v40 = and_r(v31, v39);
				v41 = any(&v40);
				if v41 {
					'b10: {
						v45 = ceq_r(v32, v16);
						v46 = and_r(v40, v45);
						v47 = bic_r(v40, v46);
						v48 = any(&v47);
						if v48 {
							v53 = clt_r(sub_r(v29, v32), a4);
							v54 = bic_r(v47, v53);
							v56 = bsl_r(v54, add_r(v32, a4), v29);
							(v61, v62, v63) = (v47, v32, v56);
							'l9: loop {
								'b17: {
									v64 = any(&v61);
									if v64 {
										v71 = clt_r(v62, v63);
										v72 = and_r(v61, v71);
										v73 = any(&v72);
										if v73 {
											v77 = R(core::array::from_fn(|r| vshlq_u32(add_r(v62, v63).0[r], vdupq_n_s32(-1))));
											v79 = add_r(a2, mul_r(splat(4u32 as u32), v77));
											v82 = ld_u32((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v72, v79), 1);
											v83 = idc0be8442547daea(Cx { fp: cx.fp.wrapping_add(19456), ..cx }, v72, a0, v82, v21);
											v84 = R(core::array::from_fn(|r| vcltq_s32(vreinterpretq_s32_u32(v83.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r]))));
											v85 = ceq_r(v83, splat((0i64 as i32) as u32));
											v89 = orr_r(v84, and_r(v85, clt_r(v82, v21)));
											v90 = and_r(v72, v89);
											v91 = bic_r(v72, v89);
											v93 = bsl_r(v90, add_r(v77, splat(1u32 as u32)), v62);
											v94 = bsl_r(v91, v77, v63);
											(v61, v62, v63) = (v72, v93, v94);
											continue 'l9;
										} else {
											break 'b17;
										}
									} else {
										break 'b17;
									}
								}
								v68 = bsl_r(v47, add_r(v33, sub_r(v62, v32)), v33);
								v59 = v68;
								break 'b10;
							}
						} else {
							v59 = v33;
							break 'b10;
						}
					}
					if v41 {
						v98 = bsl_r(v40, add_r(v32, a4), v32);
						(v31, v32, v33) = (v40, v98, v59);
						continue 'l1;
					} else {
						v36 = v59;
						break 'b6;
					}
				} else {
					v36 = v33;
					break 'b6;
				}
			} else {
				v36 = v33;
				break 'b6;
			}
		}
		return v36;
	}
}

/// `wv_settled`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ie5084c0e75206713(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: R<1>, a3: u32, a4: u32) -> R<1> {
	let mut v0: R<1>;
	let mut v13: u32;
	let mut v18: R<1>;
	let mut v21: R<1>;
	let mut v24: R<1>;
	let mut v28: R<1>;
	let mut v31: R<1>;
	let mut v34: R<1>;
	let mut v37: R<1>;
	let mut v38: R<1>;
	let mut v39: R<1>;
	let mut v40: R<1>;
	let mut v44: R<1>;
	let mut v45: R<1>;
	let mut v46: R<1>;
	let mut v47: bool;
	let mut v52: R<1>;
	let mut v54: R<1>;
	let mut v56: R<1>;
	let mut v59: R<1>;
	let mut v63: R<1>;
	let mut v61: bool;
	let mut v65: R<1>;
	let mut v66: R<1>;
	let mut v67: R<1>;
	let mut v68: bool;
	let mut v70: R<1>;
	let mut v73: R<1>;
	let mut v86: R<1>;
	let mut v89: R<1>;
	let mut v74: R<1>;
	let mut v75: R<1>;
	let mut v78: R<1>;
	let mut v81: R<1>;
	let mut v84: R<1>;
	let mut v91: R<1>;
	'b5: {
		v0 = k;
		v13 = 0u32;
		v18 = mul_r(splat(8u32 as u32), a2);
		v21 = add_r(splat(480u32 as u32), mul_r(splat(4u32 as u32), add_r(v18, splat(0u32 as u32))));
		v24 = ld_u32((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v0, v21), 1);
		v28 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(8u32 as u32), v24), splat(4u32 as u32))));
		v31 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v0, v28), 1);
		v34 = add_r(splat(480u32 as u32), mul_r(splat(4u32 as u32), add_r(v18, splat(5u32 as u32))));
		v37 = ld_u32((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v0, v34), 1);
		v38 = ceq_r(v31, splat(4294967295u32 as u32));
		v39 = v38;
		v40 = bic_r(v0, v39);
		v44 = orr_r(v38, cne_r(R(core::array::from_fn(|r| vshlq_u32(v31.0[r], vdupq_n_s32(-3)))), splat(a3 as u32)));
		v45 = and_r(v0, v44);
		v46 = bic_r(v0, v45);
		v47 = any(&v46);
		if v47 {
			'b6: {
				if ((a4 == 4u32)) {
					v54 = ceq_r(v37, splat(5u32 as u32));
					v56 = orr_r(v54, ceq_r(v37, splat(6u32 as u32)));
					v59 = and_r(orr_r(v56, ceq_r(v37, splat(7u32 as u32))), splat(1));
					v63 = v59;
					break 'b6;
				} else {
					'b11: {
						v61 = (a4 == 3u32);
						if v61 {
							v70 = ceq_r(v37, splat(0u32 as u32));
							v73 = v70;
							break 'b11;
						} else {
							v73 = splat(if v61 { u32::MAX } else { 0 });
							break 'b11;
						}
					}
					v74 = v73;
					v75 = and_r(v46, v74);
					v78 = add_r(splat(480u32 as u32), mul_r(splat(4u32 as u32), add_r(v18, splat(2u32 as u32))));
					v81 = ld_u32(base_on(&v75, 0u64.wrapping_add((a1 as u64))), ix_on(v75, v78), 1);
					v84 = and_r(and_r(v73, ceq_r(v81, splat(0u32 as u32))), splat(1));
					v63 = v84;
					break 'b6;
				}
			}
			'b12: {
				v65 = cne_r(v63, R([vdupq_n_u32(0); 1]));
				v66 = and_r(v46, v65);
				v67 = bic_r(v46, v65);
				v68 = any(&v66);
				if v68 {
					v86 = and_r(v31, splat(7));
					v89 = v86;
					break 'b12;
				} else {
					v89 = splat(v13 as u32);
					break 'b12;
				}
			}
			v91 = bsl_r(v46, bsl_r(v67, splat(4294967295u32 as u32), v89), splat(4294967295u32 as u32));
			v52 = v91;
			break 'b5;
		} else {
			v52 = splat(4294967295u32 as u32);
			break 'b5;
		}
	}
	return v52;
}

/// `extra_col`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ie551b4236eed92d2(cx: Cx, k: R<1>, a0: u64, a1: u32) -> u32 {
	let mut v1: R<1>;
	let mut v5: R<1>;
	let mut v8: u32;
	let mut v12: u64;
	let mut v13: u32;
	let mut v16: R<1>;
	let mut v17: u32;
	let mut v18: u32;
	let mut v19: u32;
	let mut v20: R<1>;
	let mut v28: R<1>;
	let mut v29: u32;
	let mut v30: u32;
	let mut v22: u32;
	let mut v25: u32;
	let mut v31: R<1>;
	let mut v37: u32;
	let mut v50: R<1>;
	let mut v51: u32;
	let mut v52: u32;
	let mut v44: u8;
	let mut v46: u32;
	let mut v47: R<1>;
	let mut v53: R<1>;
	let mut v54: bool;
	let mut v57: u32;
	let mut v60: u32;
	'b4: {
		v1 = k;
		v5 = R([vdupq_n_u32(0); 1]);
		v8 = 0u32;
		v12 = a0.wrapping_add(24u64);
		v13 = (((v12 as u64)) as *const u32).read_unaligned();
		if ((0u32 < v13)) {
			(v16, v17, v18, v19, v20) = (v1, 0u32, a1, v8, v5);
			'l3: loop {
				'b9: {
					v22 = 64u32.wrapping_add(v17.wrapping_mul(16u32));
					v25 = (((base_on(&v16, (a0.wrapping_add(((v22 as u64))) as u64)) as u64)) as *const u32).read_unaligned();
					if ((v25 == 32u32)) {
						v37 = if any(&v16) { v18.wrapping_sub(1u32) } else { v18 };
						if ((v18 == 0u32)) {
							v44 = (((base_on(&v16, (a0.wrapping_add(((v22.wrapping_add(8u32) as u64))) as u64)) as u64)) as *const u8).read_unaligned();
							v46 = if any(&v16) { ((v44 as u32)) } else { v19 };
							v47 = orr_r(v20, v16);
							(v50, v51, v52) = (v47, v37, v46);
							break 'b9;
						} else {
							(v50, v51, v52) = (v20, v37, v19);
							break 'b9;
						}
					} else {
						(v50, v51, v52) = (v20, v18, v19);
						break 'b9;
					}
				}
				v53 = bic_r(v16, v50);
				v54 = any(&v53);
				if v54 {
					v57 = if any(&v53) { v17.wrapping_add(1u32) } else { v17 };
					if v54 {
						v60 = (((v12 as u64)) as *const u32).read_unaligned();
						if ((v57 < v60)) {
							(v16, v17, v18, v19, v20) = (v53, v57, v51, v52, v50);
							continue 'l3;
						} else {
							(v28, v29, v30) = (v50, v51, v52);
							break 'b4;
						}
					} else {
						(v28, v29, v30) = (v50, v51, v52);
						break 'b4;
					}
				} else {
					(v28, v29, v30) = (v50, v51, v52);
					break 'b4;
				}
			}
		} else {
			(v28, v29, v30) = (v5, a1, v8);
			break 'b4;
		}
	}
	v31 = bic_r(v1, v28);
	return (if any(&v31) { v29 } else { v30 });
}

/// `semi_change_semi_items_inner`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ie557a1d4577e932e(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<1>) {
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
	let mut v58: R<2>;
	let mut v60: R<2>;
	let mut v62: R<1>;
	let mut v63: R<1>;
	let mut v64: bool;
	let mut v76: u32;
	let mut v82: u64;
	let mut v83: u64;
	let mut v84: u64;
	let mut v89: u32;
	let mut v90: bool;
	let mut v100: u32;
	let mut v101: bool;
	let mut v104: R<1>;
	let mut v115: R<1>;
	let mut v111: u32;
	let mut v113: R<1>;
	let mut v105: R<1>;
	let mut v106: R<1>;
	let mut v107: bool;
	let mut v117: R<1>;
	let mut v122: u64;
	let mut v123: u32;
	let mut v128: R<1>;
	let mut v130: R<2>;
	let mut v134: u32;
	let mut v136: u32;
	let mut v139: u32;
	v6 = k;
	v39 = 0u32;
	v40 = (((a3 as u64)) as *const u32).read_unaligned();
	v42 = (((a3.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	v43 = (cx.fp as u64).wrapping_add(7680);
	v44 = (cx.fp as u64).wrapping_add(13312);
	i34ae136cbd948596(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v6, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v46 = (cx.fp as u64).wrapping_add(37376);
	core::ptr::copy((v46 as u64) as *const u8, (v44 as u64) as *mut u8, 176);
	core::ptr::copy((v44 as u64) as *const u8, (v43 as u64) as *mut u8, 176);
	v50 = cne_r(a27, splat(0u32 as u32));
	v51 = and_r(v6, v50);
	v52 = bic_r(v6, v51);
	v53 = any(&v52);
	if v53 {
		'b7: {
			if ((v40 == 0u32)) {
				v58 = fla((cx.fp as u64).wrapping_add(20480), 176);
				cpy(at((cx.fp as u64).wrapping_add(20480), iota(0), 176), [(v43 as u64); 8], &v52, 176);
				v60 = i56f75e17f462e4e4(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v52, v58);
				v62 = ne64(v60, splat64(0u64 as u64));
				v63 = and_r(v52, v62);
				v64 = any(&v63);
				if v64 {
					sta_u32(add64(v60, splat64(0u64 as u64)), v63, splat(0u32 as u32));
					sta_u32(add64(v60, splat64(4u64 as u64)), v63, splat(0u32 as u32));
					sta_u32(add64(v60, splat64(8u64 as u64)), v63, splat(0u32 as u32));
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
					v76 = 0u32;
					'l13: loop {
						'b18: {
							v82 = ((v76.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
							v83 = a4.wrapping_add(v82);
							v84 = a5.wrapping_add(v82);
							v89 = (((v83.wrapping_add((((32u32.wrapping_add(v40) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
							v90 = (v89 != 0u32);
							if v90 {
								'b19: {
									v100 = (((v84.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
									v101 = (v100 != 0u32);
									if v101 {
										v115 = splat(if v101 { u32::MAX } else { 0 });
										break 'b19;
									} else {
										v111 = (((v84.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
										v113 = bsl_r(v52, splat(if ((v111 != 0u32)) { u32::MAX } else { 0 }), splat(if v101 { u32::MAX } else { 0 }));
										v115 = v113;
										break 'b19;
									}
								}
								v117 = bsl_r(v52, ceq_r(v115, R([vdupq_n_u32(0); 1])), splat(if v90 { u32::MAX } else { 0 }));
								v104 = v117;
								break 'b18;
							} else {
								v104 = splat(if v90 { u32::MAX } else { 0 });
								break 'b18;
							}
						}
						'b22: {
							v105 = v104;
							v106 = and_r(v52, v105);
							v107 = any(&v106);
							if v107 {
								v122 = v83.wrapping_add((((160u32.wrapping_add(v40) as u64)).wrapping_mul(4u64)));
								v123 = (((v122 as u64)) as *const u32).read_unaligned();
								(((v122 as u64)) as *mut u32).write_unaligned(v123.wrapping_add(1u32));
								break 'b22;
							} else {
								break 'b22;
							}
						}
						'b25: {
							v128 = bic_r(v52, v105);
							if v107 {
								v130 = fla((cx.fp as u64).wrapping_add(20480), 176);
								cpy(at((cx.fp as u64).wrapping_add(20480), iota(0), 176), [(v43 as u64); 8], &v106, 176);
								v134 = 1u32;
								break 'b25;
							} else {
								v134 = v39;
								break 'b25;
							}
						}
						v136 = (words1(bsl_r(v128, splat(0u32 as u32), splat(v134 as u32)))[first(&v52) & 7] as u32);
						iff045e865c06f23c(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v52, v83, a3, v136);
						if v53 {
							v139 = v76.wrapping_add(1u32);
							if v53 {
								if ((v139 < v42)) {
									v76 = v139;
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
		i50b85ae37046307f(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v52, a5, a3);
		return ;
	} else {
		return ;
	}
}

/// `k0_term`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ie6098c06d070bcee(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: R<1>, a3: u64) -> R<1> {
	let mut v2: R<1>;
	let mut v7: R<1>;
	let mut v17: u32;
	let mut v26: R<1>;
	let mut v27: R<1>;
	let mut v29: R<1>;
	let mut v30: R<1>;
	let mut v31: R<1>;
	let mut v32: bool;
	let mut v35: i64;
	let mut v36: R<2>;
	let mut v37: R<2>;
	let mut v41: bool;
	let mut v44: R<1>;
	let mut v45: R<1>;
	let mut v46: R<1>;
	let mut v47: bool;
	let mut v50: R<1>;
	let mut v51: R<1>;
	let mut v55: u64;
	let mut v56: u64;
	let mut v58: R<1>;
	let mut v61: R<2>;
	let mut v63: R<1>;
	let mut v65: R<1>;
	let mut v66: R<1>;
	let mut v67: bool;
	let mut v70: u32;
	let mut v71: R<1>;
	let mut v52: R<1>;
	let mut v77: R<1>;
	let mut v78: u32;
	let mut v72: bool;
	let mut v79: R<1>;
	let mut v80: bool;
	let mut v93: R<1>;
	let mut v94: R<1>;
	let mut v95: R<1>;
	let mut v96: bool;
	let mut v83: i64;
	let mut v84: R<2>;
	let mut v85: u64;
	let mut v87: R<1>;
	let mut v99: R<2>;
	let mut v100: R<1>;
	let mut v102: R<1>;
	let mut v103: R<1>;
	let mut v104: bool;
	let mut v107: R<1>;
	let mut v108: R<1>;
	let mut v112: R<1>;
	let mut v113: R<1>;
	let mut v116: R<1>;
	let mut v117: R<1>;
	let mut v109: bool;
	let mut v118: R<1>;
	let mut v119: bool;
	let mut v129: R<1>;
	let mut v130: R<1>;
	let mut v131: R<1>;
	let mut v132: bool;
	let mut v122: i64;
	let mut v123: R<2>;
	let mut v124: R<2>;
	let mut v136: i64;
	let mut v141: bool;
	let mut v144: R<1>;
	let mut v145: R<1>;
	'b3: {
		v2 = k;
		v7 = R([vdupq_n_u32(0); 1]);
		v17 = 0u32;
		v26 = i9d4dc09aaebf41d4(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v2, a0, a2);
		v27 = and_r(v26, splat(65535u32 as u32));
		v29 = ceq_r(v27, splat(42u32 as u32));
		v30 = and_r(v2, v29);
		v31 = bic_r(v2, v29);
		v32 = any(&v30);
		if v32 {
			v35 = (((a0.wrapping_add(168u64) as u64)) as *const i64).read_unaligned();
			v36 = cat_w(a2, R([vdupq_n_u32(0); 1]));
			v37 = i596891aac3ee3d8c(Cx { fp: cx.fp.wrapping_add(2048), ..cx }, v30, a0, a2);
			id2717653f782c338(Cx { fp: cx.fp.wrapping_add(2048), ..cx }, v30, a1, 3u32, v35, v36, v37, (0i64 as i64), (0i64 as i64), (0i64 as i64));
			break 'b3;
		} else {
			break 'b3;
		}
	}
	'b8: {
		v41 = any(&v31);
		if v41 {
			'b11: {
				v44 = ceq_r(v27, splat(46u32 as u32));
				v45 = and_r(v31, v44);
				v46 = bic_r(v31, v44);
				v47 = any(&v45);
				if v47 {
					'b12: {
						v55 = a0.wrapping_add(16u64);
						v56 = (((v55 as u64)) as *const u64).read_unaligned();
						v58 = add_r(splat(328u32 as u32), mul_r(splat(8u32 as u32), a2));
						v61 = add64(cat_w(v58, R([vdupq_n_u32(0); 1])), splat64(4u64 as u64));
						v63 = ld_u32((0u64.wrapping_add(4u64).wrapping_add((v56 as u64))) as *const u8, ix_on(v45, v58), 1);
						v65 = ceq_r(v63, splat(0u32 as u32));
						v66 = and_r(v45, v65);
						v67 = any(&v66);
						if v67 {
							(((a3 as u64)) as *mut u32).write_unaligned((words1(a2)[last(&v66)] as u32));
							(v77, v78) = (v66, 0u32);
							break 'b12;
						} else {
							(v77, v78) = (v7, v17);
							break 'b12;
						}
					}
					v79 = bic_r(v45, v77);
					v80 = any(&v79);
					if v80 {
						v83 = (((a0.wrapping_add(168u64) as u64)) as *const i64).read_unaligned();
						v84 = cat_w(a2, R([vdupq_n_u32(0); 1]));
						v85 = (((v55 as u64)) as *const u64).read_unaligned();
						v87 = ld_u32((0u64.wrapping_add(4u64).wrapping_add((v85 as u64))) as *const u8, ix_on(v79, v58), 1);
						id2717653f782c338(Cx { fp: cx.fp.wrapping_add(2048), ..cx }, v79, a1, 4u32, v83, v84, cat_w(v87, R([vdupq_n_u32(0); 1])), (0i64 as i64), (0i64 as i64), (0i64 as i64));
						(v70, v71) = (v78, v77);
						break 'b11;
					} else {
						(v70, v71) = (v78, v77);
						break 'b11;
					}
				} else {
					(v70, v71) = (v17, v7);
					break 'b11;
				}
			}
			v72 = any(&v46);
			if v72 {
				'b21: {
					v93 = ceq_r(v27, splat(44u32 as u32));
					v94 = and_r(v46, v93);
					v95 = bic_r(v46, v93);
					v96 = any(&v94);
					if v96 {
						'b22: {
							v99 = fla((cx.fp as u64).wrapping_add(1280), 8);
							v100 = ia46b77b2b33bb177(Cx { fp: cx.fp.wrapping_add(2048), ..cx }, v94, splat64(a0 as u64), a2, v99);
							v102 = ceq_r(v100, R([vdupq_n_u32(0); 1]));
							v103 = and_r(v94, v102);
							v104 = any(&v103);
							if v104 {
								(((a3 as u64)) as *mut u32).write_unaligned((words1(a2)[last(&v103)] as u32));
								v112 = bsl_r(v103, splat(1u32 as u32), splat(v70 as u32));
								v113 = orr_r(v71, v103);
								(v116, v117) = (v113, v112);
								break 'b22;
							} else {
								(v116, v117) = (v71, splat(v70 as u32));
								break 'b22;
							}
						}
						v118 = bic_r(v94, v116);
						v119 = any(&v118);
						if v119 {
							v122 = (((a0.wrapping_add(168u64) as u64)) as *const i64).read_unaligned();
							v123 = cat_w(a2, R([vdupq_n_u32(0); 1]));
							v124 = ld64n((cx.fp as u64).wrapping_add(1280) as u64);
							id2717653f782c338(Cx { fp: cx.fp.wrapping_add(2048), ..cx }, v118, a1, 5u32, v122, v123, v124, (0i64 as i64), (0i64 as i64), (0i64 as i64));
							(v107, v108) = (v117, v116);
							break 'b21;
						} else {
							(v107, v108) = (v117, v116);
							break 'b21;
						}
					} else {
						(v107, v108) = (splat(v70 as u32), v71);
						break 'b21;
					}
				}
				v109 = any(&v95);
				if v109 {
					'b29: {
						v129 = ceq_r(v27, splat(43u32 as u32));
						v130 = and_r(v95, v129);
						v131 = bic_r(v95, v129);
						v132 = any(&v130);
						if v132 {
							v136 = (((a0.wrapping_add(168u64) as u64)) as *const i64).read_unaligned();
							iccea26f22483e9a3(Cx { fp: cx.fp.wrapping_add(2048), ..cx }, v130, a1, 6u32, v136, cat_w(a2, R([vdupq_n_u32(0); 1])), (0i64 as i64), (0i64 as i64), (0i64 as i64), (0i64 as i64));
							break 'b29;
						} else {
							break 'b29;
						}
					}
					v141 = any(&v131);
					if v141 {
						(((a3 as u64)) as *mut u32).write_unaligned((words1(a2)[last(&v131)] as u32));
						v144 = bsl_r(v131, splat(2u32 as u32), v107);
						v145 = orr_r(v108, v131);
						(v50, v51) = (v145, v144);
						break 'b8;
					} else {
						(v50, v51) = (v108, v107);
						break 'b8;
					}
				} else {
					(v50, v51) = (v108, v107);
					break 'b8;
				}
			} else {
				(v50, v51) = (v71, splat(v70 as u32));
				break 'b8;
			}
		} else {
			(v50, v51) = (v7, splat(v17 as u32));
			break 'b8;
		}
	}
	v52 = bic_r(v2, v50);
	return bsl_r(v52, splat(4294967295u32 as u32), v51);
}

/// `wv_parent`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ie60ff54f818b35c7(cx: Cx, k: R<1>, a0: u64, a1: R<1>) -> R<1> {
	let mut v0: R<1>;
	let mut v6: u64;
	let mut v7: u64;
	let mut v8: u64;
	let mut v9: u64;
	let mut v10: R<1>;
	let mut v12: R<1>;
	let mut v13: R<1>;
	v0 = k;
	v6 = a0.wrapping_add(8u64);
	v7 = (((v6 as u64)) as *const u64).read_unaligned();
	v8 = a0.wrapping_add(32u64);
	v9 = (((v6 as u64)) as *const u64).read_unaligned();
	v10 = i2ec771874a92b5a5(Cx { fp: cx.fp.wrapping_add(1536), ..cx }, v0, v7, v8, v9, a1);
	v12 = ceq_r(v10, splat(4294967295u32 as u32));
	v13 = bic_r(v0, v12);
	return bsl_r(v13, v10, splat(4294967295u32 as u32));
}

/// `consolidate_ranges_items`'s chunk of every lane.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ie665a49e1d75157a(cx: Cx) {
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
	i6ed98443f8a4e53d(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64);
	return;
}

/// `clif_rel_get`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ie681b569a66d4fda(cx: Cx, k: R<1>, a0: u64, a1: u32, a2: u32, a3: R<1>, a4: u64) -> R<2> {
	let mut v3: R<1>;
	let mut v16: u32;
	let mut v20: u64;
	let mut v36: u32;
	let mut v29: u32;
	let mut v30: u32;
	let mut v32: R<2>;
	let mut v34: R<2>;
	let mut v40: u32;
	let mut v44: u64;
	let mut v46: i32;
	let mut v61: u32;
	let mut v54: u32;
	let mut v55: u32;
	let mut v68: u32;
	let mut v56: bool;
	let mut v70: u32;
	let mut v74: u64;
	let mut v78: u32;
	let mut v80: i32;
	let mut v84: u8;
	let mut v86: u32;
	let mut v97: u32;
	let mut v99: R<2>;
	let mut v92: u32;
	let mut v93: bool;
	'b4: {
		v3 = k;
		v16 = (a4 as u32);
		v20 = (((a0.wrapping_add(((a1.wrapping_add(144u32) as u64))) as u64)) as *const u64).read_unaligned();
		if ((((((v20 != 0u64)) as i32)) != (0i64 as i32))) {
			v36 = a1;
			'l3: loop {
				'b9: {
					v40 = (((a0.wrapping_add(((v36.wrapping_add(8u32) as u64))) as u64)) as *const u32).read_unaligned();
					v44 = (((a0.wrapping_add(((v36.wrapping_add(144u32) as u64))) as u64)) as *const u64).read_unaligned();
					v46 = (((a2 < v40)) as i32);
					if ((((((((v46 & ((((v44 != 0u64)) as i32)))) as u8)) as i32)) != (0i64 as i32))) {
						'b10: {
							v61 = (((a0.wrapping_add(((v36.wrapping_add(4u32) as u64))) as u64)) as *const u32).read_unaligned();
							if ((((v61 & 64u32)) != 0u32)) {
								v68 = v16;
								break 'b10;
							} else {
								v68 = v36;
								break 'b10;
							}
						}
						'b15: {
							v70 = v68.wrapping_add(((v44 as u32)));
							v74 = (((a0.wrapping_add(((v36.wrapping_add(152u32) as u64))) as u64)) as *const u64).read_unaligned();
							v78 = (((a0.wrapping_add(((v36.wrapping_add(160u32) as u64))) as u64)) as *const u32).read_unaligned();
							v80 = (((v74 != 0u64)) as i32);
							v84 = (((v80 & ((((a2 < v78)) as i32)))) as u8);
							v86 = v36.wrapping_add(((v74 as u32)));
							if ((((v84 as i32)) != (0i64 as i32))) {
								v92 = v86;
								break 'b15;
							} else {
								v92 = v70;
								break 'b15;
							}
						}
						v93 = any(&v3);
						if v93 {
							v36 = v92;
							continue 'l3;
						} else {
							(v54, v55) = (0u32, 0u32);
							break 'b9;
						}
					} else {
						(v54, v55) = (v40, v36);
						break 'b9;
					}
				}
				v56 = any(&v3);
				if v56 {
					v97 = a2.wrapping_sub(v54);
					v99 = i307e9a43d62835a3(Cx { fp: cx.fp.wrapping_add(8704), ..cx }, v3, splat64(a0 as u64), splat(v55.wrapping_add(40u32) as u32), splat(v97 as u32), a3);
					v34 = v99;
					break 'b4;
				} else {
					v34 = splat64(0u64 as u64);
					break 'b4;
				}
			}
		} else {
			v29 = (((a0.wrapping_add(((a1.wrapping_add(8u32) as u64))) as u64)) as *const u32).read_unaligned();
			v30 = a2.wrapping_sub(v29);
			v32 = i4f2823da95cfe187(Cx { fp: cx.fp.wrapping_add(8704), ..cx }, v3, a0, splat(a1.wrapping_add(40u32) as u32), splat(v30 as u32), a3);
			v34 = v32;
			break 'b4;
		}
	}
	return v34;
}

/// `own_get`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ie6a3059b97ea9a05(cx: Cx, k: R<1>, a0: R<2>, a1: R<1>, a2: R<1>) -> R<2> {
	let mut v0: R<1>;
	let mut v9: i64;
	let mut v12: u64;
	let mut v14: R<1>;
	let mut v15: R<1>;
	let mut v16: bool;
	let mut v19: R<1>;
	let mut v20: R<1>;
	let mut v21: R<1>;
	let mut v22: R<1>;
	let mut v23: bool;
	let mut v25: R<2>;
	let mut v27: R<2>;
	let mut v29: R<2>;
	let mut v31: R<2>;
	let mut v33: R<1>;
	let mut v38: R<1>;
	let mut v39: R<2>;
	let mut v42: R<2>;
	let mut v43: bool;
	let mut v45: R<2>;
	let mut v47: R<1>;
	let mut v49: R<2>;
	let mut v51: R<2>;
	'b5: {
		v0 = k;
		v9 = 0i64;
		v12 = (l64(a0)[first(&v0) & 7] as u64);
		v14 = eq64(a0, splat64(v12 as u64));
		v15 = bic_r(v0, v14);
		v16 = any(&v15);
		if v16 {
			'b6: {
				v19 = cne_r(lda_u8(add64(a0, splat64(24u64 as u64)), v0), R([vdupq_n_u32(0); 1]));
				v20 = v19;
				v21 = and_r(v0, v20);
				v22 = bic_r(v0, v20);
				v23 = any(&v21);
				if v23 {
					v29 = add64(a0, splat64(32u64 as u64));
					v31 = lda_u64(add64(a0, splat64(8u64 as u64)), v21);
					v33 = lda_u32(add64(a0, splat64(20u64 as u64)), v21);
					v38 = lda_u32(add64(v31, cat_w(add_r(v33, mul_r(splat(4u32 as u32), a1)), R([vdupq_n_u32(0); 1]))), v21);
					v39 = i5020cd2c0d51f938(Cx { fp: cx.fp.wrapping_add(9216), ..cx }, v21, v29, v38, a2);
					v42 = v39;
					break 'b6;
				} else {
					v42 = splat64(v9 as u64);
					break 'b6;
				}
			}
			v43 = any(&v22);
			if v43 {
				v45 = lda_u64(a0, v22);
				v47 = lda_u32(add64(a0, splat64(16u64 as u64)), v22);
				v49 = i307e9a43d62835a3(Cx { fp: cx.fp.wrapping_add(10752), ..cx }, v22, v45, add_r(v47, splat(40u32 as u32)), a1, a2);
				v51 = bsl_w(v22, v49, v42);
				v27 = v51;
				break 'b5;
			} else {
				v27 = v42;
				break 'b5;
			}
		} else {
			v25 = ic11a1252513996b9(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v0, v12, a1, a2);
			v27 = v25;
			break 'b5;
		}
	}
	return v27;
}

