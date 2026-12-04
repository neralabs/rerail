//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use rerail_ukl_lanes::x86::avx2::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::x86::avx2_w8::*;
use super::shared::*;

/// `k0_pass_header_inner`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i37ca1d382680c5da(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: R<2>, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u32, a28: R<1>) {
	let mut v41: R<1>;
	let mut v91: u64;
	let mut v93: R<1>;
	let mut v94: R<1>;
	let mut v95: bool;
	let mut v97: u64;
	let mut v98: u64;
	let mut v100: u64;
	let mut v103: R<1>;
	let mut v105: R<1>;
	let mut v106: R<1>;
	let mut v107: R<1>;
	let mut v108: bool;
	let mut v112: u32;
	let mut v113: R<1>;
	let mut v115: R<1>;
	let mut v120: R<2>;
	let mut v122: R<1>;
	let mut v126: R<2>;
	let mut v132: R<2>;
	let mut v134: R<2>;
	let mut v136: R<2>;
	let mut v139: R<1>;
	let mut v140: R<1>;
	let mut v145: R<1>;
	let mut v146: R<1>;
	let mut v147: R<1>;
	let mut v148: R<1>;
	let mut v149: bool;
	let mut v153: R<1>;
	let mut v154: R<1>;
	let mut v155: R<1>;
	let mut v156: R<1>;
	let mut v158: R<1>;
	let mut v161: R<1>;
	let mut v164: R<1>;
	let mut v165: R<1>;
	let mut v166: R<1>;
	let mut v167: R<1>;
	let mut v168: R<1>;
	let mut v169: bool;
	let mut v171: R<2>;
	let mut v172: R<1>;
	let mut v176: R<1>;
	let mut v177: R<1>;
	let mut v178: bool;
	let mut v181: R<2>;
	let mut v182: R<1>;
	let mut v183: R<2>;
	let mut v186: R<1>;
	let mut v187: R<2>;
	let mut v190: R<1>;
	let mut v191: R<2>;
	let mut v194: R<1>;
	let mut v195: R<2>;
	let mut v198: R<1>;
	let mut v199: R<2>;
	let mut v202: R<1>;
	let mut v203: R<2>;
	let mut v206: R<1>;
	let mut v207: R<2>;
	let mut v210: R<1>;
	let mut v211: R<2>;
	let mut v214: R<1>;
	let mut v215: R<2>;
	let mut v218: R<1>;
	let mut v219: R<2>;
	let mut v222: R<1>;
	let mut v223: R<2>;
	let mut v226: R<1>;
	let mut v227: R<2>;
	let mut v230: R<1>;
	let mut v231: R<2>;
	let mut v234: R<1>;
	let mut v235: R<2>;
	let mut v238: R<1>;
	let mut v239: R<2>;
	let mut v242: R<1>;
	let mut v243: R<2>;
	let mut v246: R<1>;
	let mut v247: R<2>;
	let mut v250: R<1>;
	let mut v251: R<2>;
	let mut v254: R<1>;
	let mut v255: R<2>;
	let mut v258: R<1>;
	let mut v259: R<2>;
	let mut v262: R<1>;
	let mut v263: R<2>;
	let mut v266: R<1>;
	let mut v267: R<2>;
	let mut v270: R<1>;
	let mut v271: R<2>;
	let mut v274: R<1>;
	let mut v275: R<2>;
	let mut v278: R<1>;
	let mut v279: R<2>;
	let mut v282: R<1>;
	let mut v283: R<2>;
	let mut v286: R<1>;
	let mut v287: R<2>;
	let mut v290: R<1>;
	let mut v291: R<2>;
	let mut v294: R<1>;
	let mut v295: R<2>;
	let mut v298: R<1>;
	let mut v299: R<2>;
	let mut v302: R<1>;
	let mut v303: R<2>;
	let mut v306: R<1>;
	let mut v307: R<2>;
	let mut v310: R<1>;
	let mut v311: R<2>;
	let mut v312: u64;
	let mut v313: R<1>;
	let mut v314: R<2>;
	let mut v316: R<2>;
	let mut v317: u64;
	let mut v318: u64;
	let mut v322: R<1>;
	let mut v326: R<1>;
	let mut v327: R<1>;
	let mut v328: bool;
	let mut v330: R<2>;
	let mut v331: R<1>;
	let mut v332: R<2>;
	let mut v335: R<1>;
	let mut v336: R<2>;
	let mut v339: R<1>;
	let mut v340: R<2>;
	let mut v343: R<1>;
	let mut v344: R<2>;
	let mut v347: R<1>;
	let mut v348: R<2>;
	let mut v351: R<1>;
	let mut v352: R<2>;
	let mut v355: R<1>;
	let mut v356: R<2>;
	let mut v359: R<1>;
	let mut v360: R<2>;
	let mut v363: R<1>;
	let mut v364: R<2>;
	let mut v367: R<1>;
	let mut v368: R<2>;
	let mut v371: R<1>;
	let mut v372: R<2>;
	let mut v375: R<1>;
	let mut v376: R<2>;
	let mut v379: R<1>;
	let mut v380: R<2>;
	let mut v383: R<1>;
	let mut v384: R<2>;
	let mut v387: R<1>;
	let mut v388: R<2>;
	let mut v391: R<1>;
	let mut v392: R<2>;
	let mut v395: R<1>;
	let mut v396: R<2>;
	let mut v399: R<1>;
	let mut v400: R<2>;
	let mut v403: R<1>;
	let mut v404: R<2>;
	let mut v407: R<1>;
	let mut v408: R<2>;
	let mut v411: R<1>;
	let mut v412: R<2>;
	let mut v415: R<1>;
	let mut v416: R<2>;
	let mut v419: R<1>;
	let mut v420: R<2>;
	let mut v423: R<1>;
	let mut v424: R<2>;
	let mut v427: R<1>;
	let mut v428: R<2>;
	let mut v431: R<1>;
	let mut v432: R<2>;
	let mut v435: R<1>;
	let mut v436: R<2>;
	let mut v439: R<1>;
	let mut v440: R<2>;
	let mut v443: R<1>;
	let mut v444: R<2>;
	let mut v447: R<1>;
	let mut v448: R<2>;
	let mut v451: R<1>;
	let mut v452: R<2>;
	let mut v455: R<1>;
	let mut v456: R<2>;
	let mut v459: R<1>;
	let mut v460: R<2>;
	let mut v461: u64;
	let mut v462: R<1>;
	let mut v463: R<2>;
	let mut v465: R<2>;
	let mut v466: u64;
	let mut v467: u64;
	let mut v471: R<1>;
	let mut v475: R<1>;
	let mut v476: R<1>;
	let mut v477: bool;
	let mut v479: R<2>;
	let mut v480: R<1>;
	let mut v481: R<2>;
	let mut v484: R<1>;
	let mut v485: R<2>;
	let mut v488: R<1>;
	let mut v489: R<2>;
	let mut v492: R<1>;
	let mut v493: R<2>;
	let mut v496: R<1>;
	let mut v497: R<2>;
	let mut v500: R<1>;
	let mut v501: R<2>;
	let mut v504: R<1>;
	let mut v505: R<2>;
	let mut v508: R<1>;
	let mut v509: R<2>;
	let mut v512: R<1>;
	let mut v513: R<2>;
	let mut v516: R<1>;
	let mut v517: R<2>;
	let mut v520: R<1>;
	let mut v521: R<2>;
	let mut v524: R<1>;
	let mut v525: R<2>;
	let mut v528: R<1>;
	let mut v529: R<2>;
	let mut v532: R<1>;
	let mut v533: R<2>;
	let mut v536: R<1>;
	let mut v537: R<2>;
	let mut v540: R<1>;
	let mut v541: R<2>;
	let mut v544: R<1>;
	let mut v545: R<2>;
	let mut v548: R<1>;
	let mut v549: R<2>;
	let mut v552: R<1>;
	let mut v553: R<2>;
	let mut v556: R<1>;
	let mut v557: R<2>;
	let mut v560: R<1>;
	let mut v561: R<2>;
	let mut v564: R<1>;
	let mut v565: R<2>;
	let mut v568: R<1>;
	let mut v569: R<2>;
	let mut v572: R<1>;
	let mut v573: R<2>;
	let mut v576: R<1>;
	let mut v577: R<2>;
	let mut v580: R<1>;
	let mut v581: R<2>;
	let mut v584: R<1>;
	let mut v585: R<2>;
	let mut v588: R<1>;
	let mut v589: R<2>;
	let mut v592: R<1>;
	let mut v593: R<2>;
	let mut v596: R<1>;
	let mut v597: R<2>;
	let mut v600: R<1>;
	let mut v601: R<2>;
	let mut v604: R<1>;
	let mut v605: R<2>;
	let mut v608: R<1>;
	let mut v609: R<2>;
	let mut v610: u64;
	let mut v611: R<1>;
	let mut v612: R<2>;
	let mut v614: R<2>;
	let mut v615: u64;
	let mut v616: u64;
	let mut v620: R<1>;
	let mut v624: R<1>;
	let mut v625: R<1>;
	let mut v626: bool;
	let mut v628: R<2>;
	let mut v629: R<1>;
	let mut v630: R<2>;
	let mut v633: R<1>;
	let mut v634: R<2>;
	let mut v637: R<1>;
	let mut v638: R<2>;
	let mut v641: R<1>;
	let mut v642: R<2>;
	let mut v645: R<1>;
	let mut v646: R<2>;
	let mut v649: R<1>;
	let mut v650: R<2>;
	let mut v653: R<1>;
	let mut v654: R<2>;
	let mut v657: R<1>;
	let mut v658: R<2>;
	let mut v661: R<1>;
	let mut v662: R<2>;
	let mut v665: R<1>;
	let mut v666: R<2>;
	let mut v669: R<1>;
	let mut v670: R<2>;
	let mut v673: R<1>;
	let mut v674: R<2>;
	let mut v677: R<1>;
	let mut v678: R<2>;
	let mut v681: R<1>;
	let mut v682: R<2>;
	let mut v685: R<1>;
	let mut v686: R<2>;
	let mut v689: R<1>;
	let mut v690: R<2>;
	let mut v693: R<1>;
	let mut v694: R<2>;
	let mut v697: R<1>;
	let mut v698: R<2>;
	let mut v701: R<1>;
	let mut v702: R<2>;
	let mut v705: R<1>;
	let mut v706: R<2>;
	let mut v709: R<1>;
	let mut v710: R<2>;
	let mut v713: R<1>;
	let mut v714: R<2>;
	let mut v717: R<1>;
	let mut v718: R<2>;
	let mut v721: R<1>;
	let mut v722: R<2>;
	let mut v725: R<1>;
	let mut v726: R<2>;
	let mut v729: R<1>;
	let mut v730: R<2>;
	let mut v733: R<1>;
	let mut v734: R<2>;
	let mut v737: R<1>;
	let mut v738: R<2>;
	let mut v741: R<1>;
	let mut v742: R<2>;
	let mut v745: R<1>;
	let mut v746: R<2>;
	let mut v749: R<1>;
	let mut v750: R<2>;
	let mut v753: R<1>;
	let mut v754: R<2>;
	let mut v757: R<1>;
	let mut v758: R<2>;
	let mut v759: u64;
	let mut v760: R<1>;
	let mut v761: R<2>;
	let mut v763: R<2>;
	let mut v764: u64;
	let mut v765: u64;
	let mut v769: R<1>;
	let mut v773: R<1>;
	let mut v774: R<1>;
	let mut v775: bool;
	let mut v777: R<2>;
	let mut v778: R<1>;
	let mut v779: R<2>;
	let mut v782: R<1>;
	let mut v783: R<2>;
	let mut v786: R<1>;
	let mut v787: R<2>;
	let mut v790: R<1>;
	let mut v791: R<2>;
	let mut v794: R<1>;
	let mut v795: R<2>;
	let mut v798: R<1>;
	let mut v799: R<2>;
	let mut v802: R<1>;
	let mut v803: R<2>;
	let mut v806: R<1>;
	let mut v807: R<2>;
	let mut v810: R<1>;
	let mut v811: R<2>;
	let mut v814: R<1>;
	let mut v815: R<2>;
	let mut v818: R<1>;
	let mut v819: R<2>;
	let mut v822: R<1>;
	let mut v823: R<2>;
	let mut v826: R<1>;
	let mut v827: R<2>;
	let mut v830: R<1>;
	let mut v831: R<2>;
	let mut v834: R<1>;
	let mut v835: R<2>;
	let mut v838: R<1>;
	let mut v839: R<2>;
	let mut v842: R<1>;
	let mut v843: R<2>;
	let mut v846: R<1>;
	let mut v847: R<2>;
	let mut v850: R<1>;
	let mut v851: R<2>;
	let mut v854: R<1>;
	let mut v855: R<2>;
	let mut v858: R<1>;
	let mut v859: R<2>;
	let mut v862: R<1>;
	let mut v863: R<2>;
	let mut v866: R<1>;
	let mut v867: R<2>;
	let mut v870: R<1>;
	let mut v871: R<2>;
	let mut v874: R<1>;
	let mut v875: R<2>;
	let mut v878: R<1>;
	let mut v879: R<2>;
	let mut v882: R<1>;
	let mut v883: R<2>;
	let mut v886: R<1>;
	let mut v887: R<2>;
	let mut v890: R<1>;
	let mut v891: R<2>;
	let mut v894: R<1>;
	let mut v895: R<2>;
	let mut v898: R<1>;
	let mut v899: R<2>;
	let mut v902: R<1>;
	let mut v903: R<2>;
	let mut v906: R<1>;
	let mut v907: R<2>;
	let mut v908: u64;
	let mut v909: R<1>;
	let mut v910: R<2>;
	let mut v912: R<2>;
	let mut v913: u64;
	let mut v914: u64;
	let mut v918: R<1>;
	let mut v922: R<1>;
	let mut v923: R<1>;
	let mut v924: bool;
	let mut v926: R<2>;
	let mut v927: R<1>;
	let mut v928: R<2>;
	let mut v931: R<1>;
	let mut v932: R<2>;
	let mut v935: R<1>;
	let mut v936: R<2>;
	let mut v939: R<1>;
	let mut v940: R<2>;
	let mut v943: R<1>;
	let mut v944: R<2>;
	let mut v947: R<1>;
	let mut v948: R<2>;
	let mut v951: R<1>;
	let mut v952: R<2>;
	let mut v955: R<1>;
	let mut v956: R<2>;
	let mut v959: R<1>;
	let mut v960: R<2>;
	let mut v963: R<1>;
	let mut v964: R<2>;
	let mut v967: R<1>;
	let mut v968: R<2>;
	let mut v971: R<1>;
	let mut v972: R<2>;
	let mut v975: R<1>;
	let mut v976: R<2>;
	let mut v979: R<1>;
	let mut v980: R<2>;
	let mut v983: R<1>;
	let mut v984: R<2>;
	let mut v987: R<1>;
	let mut v988: R<2>;
	let mut v991: R<1>;
	let mut v992: R<2>;
	let mut v995: R<1>;
	let mut v996: R<2>;
	let mut v999: R<1>;
	let mut v1000: R<2>;
	let mut v1003: R<1>;
	let mut v1004: R<2>;
	let mut v1007: R<1>;
	let mut v1008: R<2>;
	let mut v1011: R<1>;
	let mut v1012: R<2>;
	let mut v1015: R<1>;
	let mut v1016: R<2>;
	let mut v1019: R<1>;
	let mut v1020: R<2>;
	let mut v1023: R<1>;
	let mut v1024: R<2>;
	let mut v1027: R<1>;
	let mut v1028: R<2>;
	let mut v1031: R<1>;
	let mut v1032: R<2>;
	let mut v1035: R<1>;
	let mut v1036: R<2>;
	let mut v1039: R<1>;
	let mut v1040: R<2>;
	let mut v1043: R<1>;
	let mut v1044: R<2>;
	let mut v1047: R<1>;
	let mut v1048: R<2>;
	let mut v1051: R<1>;
	let mut v1052: R<2>;
	let mut v1055: R<1>;
	let mut v1056: R<2>;
	let mut v1057: u64;
	let mut v1058: R<1>;
	let mut v1059: R<2>;
	let mut v1061: R<2>;
	let mut v1062: u64;
	let mut v1063: u64;
	let mut v1067: R<1>;
	let mut v1071: R<1>;
	let mut v1072: R<1>;
	let mut v1073: bool;
	let mut v1075: R<2>;
	let mut v1076: R<1>;
	let mut v1077: R<2>;
	let mut v1080: R<1>;
	let mut v1081: R<2>;
	let mut v1084: R<1>;
	let mut v1085: R<2>;
	let mut v1088: R<1>;
	let mut v1089: R<2>;
	let mut v1092: R<1>;
	let mut v1093: R<2>;
	let mut v1096: R<1>;
	let mut v1097: R<2>;
	let mut v1100: R<1>;
	let mut v1101: R<2>;
	let mut v1104: R<1>;
	let mut v1105: R<2>;
	let mut v1108: R<1>;
	let mut v1109: R<2>;
	let mut v1112: R<1>;
	let mut v1113: R<2>;
	let mut v1116: R<1>;
	let mut v1117: R<2>;
	let mut v1120: R<1>;
	let mut v1121: R<2>;
	let mut v1124: R<1>;
	let mut v1125: R<2>;
	let mut v1128: R<1>;
	let mut v1129: R<2>;
	let mut v1132: R<1>;
	let mut v1133: R<2>;
	let mut v1136: R<1>;
	let mut v1137: R<2>;
	let mut v1140: R<1>;
	let mut v1141: R<2>;
	let mut v1144: R<1>;
	let mut v1145: R<2>;
	let mut v1148: R<1>;
	let mut v1149: R<2>;
	let mut v1152: R<1>;
	let mut v1153: R<2>;
	let mut v1156: R<1>;
	let mut v1157: R<2>;
	let mut v1160: R<1>;
	let mut v1161: R<2>;
	let mut v1164: R<1>;
	let mut v1165: R<2>;
	let mut v1168: R<1>;
	let mut v1169: R<2>;
	let mut v1172: R<1>;
	let mut v1173: R<2>;
	let mut v1176: R<1>;
	let mut v1177: R<2>;
	let mut v1180: R<1>;
	let mut v1181: R<2>;
	let mut v1184: R<1>;
	let mut v1185: R<2>;
	let mut v1188: R<1>;
	let mut v1189: R<2>;
	let mut v1192: R<1>;
	let mut v1193: R<2>;
	let mut v1196: R<1>;
	let mut v1197: R<2>;
	let mut v1200: R<1>;
	let mut v1201: R<2>;
	let mut v1204: R<1>;
	let mut v1205: R<2>;
	let mut v1206: u64;
	let mut v1207: R<1>;
	let mut v1208: R<2>;
	let mut v1210: R<2>;
	let mut v1211: u64;
	let mut v1212: u64;
	let mut v1216: R<1>;
	let mut v1220: R<1>;
	let mut v1221: R<1>;
	let mut v1222: bool;
	let mut v1224: R<2>;
	let mut v1225: R<1>;
	let mut v1226: R<2>;
	let mut v1229: R<1>;
	let mut v1230: R<2>;
	let mut v1233: R<1>;
	let mut v1234: R<2>;
	let mut v1237: R<1>;
	let mut v1238: R<2>;
	let mut v1241: R<1>;
	let mut v1242: R<2>;
	let mut v1245: R<1>;
	let mut v1246: R<2>;
	let mut v1249: R<1>;
	let mut v1250: R<2>;
	let mut v1253: R<1>;
	let mut v1254: R<2>;
	let mut v1257: R<1>;
	let mut v1258: R<2>;
	let mut v1261: R<1>;
	let mut v1262: R<2>;
	let mut v1265: R<1>;
	let mut v1266: R<2>;
	let mut v1269: R<1>;
	let mut v1270: R<2>;
	let mut v1273: R<1>;
	let mut v1274: R<2>;
	let mut v1277: R<1>;
	let mut v1278: R<2>;
	let mut v1281: R<1>;
	let mut v1282: R<2>;
	let mut v1285: R<1>;
	let mut v1286: R<2>;
	let mut v1289: R<1>;
	let mut v1290: R<2>;
	let mut v1293: R<1>;
	let mut v1294: R<2>;
	let mut v1297: R<1>;
	let mut v1298: R<2>;
	let mut v1301: R<1>;
	let mut v1302: R<2>;
	let mut v1305: R<1>;
	let mut v1306: R<2>;
	let mut v1309: R<1>;
	let mut v1310: R<2>;
	let mut v1313: R<1>;
	let mut v1314: R<2>;
	let mut v1317: R<1>;
	let mut v1318: R<2>;
	let mut v1321: R<1>;
	let mut v1322: R<2>;
	let mut v1325: R<1>;
	let mut v1326: R<2>;
	let mut v1329: R<1>;
	let mut v1330: R<2>;
	let mut v1333: R<1>;
	let mut v1334: R<2>;
	let mut v1337: R<1>;
	let mut v1338: R<2>;
	let mut v1341: R<1>;
	let mut v1342: R<2>;
	let mut v1345: R<1>;
	let mut v1346: R<2>;
	let mut v1349: R<1>;
	let mut v1350: R<2>;
	let mut v1353: R<1>;
	let mut v1354: R<2>;
	let mut v1355: u64;
	let mut v1356: R<1>;
	let mut v1357: R<2>;
	let mut v1359: R<2>;
	let mut v1360: u64;
	let mut v1361: u64;
	let mut v1365: R<1>;
	let mut v1369: R<1>;
	let mut v1370: R<1>;
	let mut v1371: bool;
	let mut v1373: R<2>;
	let mut v1374: R<1>;
	let mut v1375: R<2>;
	let mut v1378: R<1>;
	let mut v1379: R<2>;
	let mut v1382: R<1>;
	let mut v1383: R<2>;
	let mut v1386: R<1>;
	let mut v1387: R<2>;
	let mut v1390: R<1>;
	let mut v1391: R<2>;
	let mut v1394: R<1>;
	let mut v1395: R<2>;
	let mut v1398: R<1>;
	let mut v1399: R<2>;
	let mut v1402: R<1>;
	let mut v1403: R<2>;
	let mut v1406: R<1>;
	let mut v1407: R<2>;
	let mut v1410: R<1>;
	let mut v1411: R<2>;
	let mut v1414: R<1>;
	let mut v1415: R<2>;
	let mut v1418: R<1>;
	let mut v1419: R<2>;
	let mut v1422: R<1>;
	let mut v1423: R<2>;
	let mut v1426: R<1>;
	let mut v1427: R<2>;
	let mut v1430: R<1>;
	let mut v1431: R<2>;
	let mut v1434: R<1>;
	let mut v1435: R<2>;
	let mut v1438: R<1>;
	let mut v1439: R<2>;
	let mut v1442: R<1>;
	let mut v1443: R<2>;
	let mut v1446: R<1>;
	let mut v1447: R<2>;
	let mut v1450: R<1>;
	let mut v1451: R<2>;
	let mut v1454: R<1>;
	let mut v1455: R<2>;
	let mut v1458: R<1>;
	let mut v1459: R<2>;
	let mut v1462: R<1>;
	let mut v1463: R<2>;
	let mut v1466: R<1>;
	let mut v1467: R<2>;
	let mut v1470: R<1>;
	let mut v1471: R<2>;
	let mut v1474: R<1>;
	let mut v1475: R<2>;
	let mut v1478: R<1>;
	let mut v1479: R<2>;
	let mut v1482: R<1>;
	let mut v1483: R<2>;
	let mut v1486: R<1>;
	let mut v1487: R<2>;
	let mut v1490: R<1>;
	let mut v1491: R<2>;
	let mut v1494: R<1>;
	let mut v1495: R<2>;
	let mut v1498: R<1>;
	let mut v1499: R<2>;
	let mut v1502: R<1>;
	let mut v1503: R<2>;
	let mut v1504: u64;
	let mut v1505: R<1>;
	let mut v1506: R<2>;
	let mut v1508: R<2>;
	let mut v1509: u64;
	let mut v1510: u64;
	v41 = k;
	v91 = (l64(a3)[first(&v41)] as u64);
	v93 = eq64(a3, splat64(v91 as u64));
	v94 = bic_r(v41, v93);
	v95 = any(&v94);
	if v95 {
		v97 = (cx.fp as u64 + 7936);
		v98 = (cx.fp as u64 + 13568);
		if23a25e12a490af9(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v41, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
		v100 = (cx.fp as u64 + 37376);
		{ let f = [(v100 as u64); 8]; core::ptr::copy(f[first(&v41)] as *const u8, (v98 as u64) as *mut u8, 176); }
		{ let f = [(v98 as u64); 8]; core::ptr::copy(f[first(&v41)] as *const u8, (v97 as u64) as *mut u8, 176); }
		v103 = i8156b72cc0cacf73(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v41, a5, a3, a27);
		v105 = ceq_r(v103, splat(4294967295u32 as u32));
		v106 = and_r(v41, v105);
		v107 = bic_r(v41, v106);
		v108 = any(&v107);
		if v108 {
			'b7: {
				v112 = (words1(v103)[first(&v107)] as u32);
				v113 = i66ed6d741cc57189(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v107, a5, a3, v112);
				v115 = lda_u32(add64(a3, splat64(12u64 as u64)), v107);
				v120 = bsl_w(v107, add64(splat64(a1 as u64), mul64(cat_w(mul_r(v103, v115), R([vdupq_n_u32(0); 1])), splat64(4u64 as u64))), splat64(a1 as u64));
				v122 = lda_u32(add64(a3, splat64(16u64 as u64)), v107);
				v126 = bsl_w(v107, add64(splat64(a2 as u64), cat_w(mul_r(v103, v122), R([vdupq_n_u32(0); 1]))), splat64(a2 as u64));
				v132 = mul64(cat_w(mul_r(v103, splat((((137u32 & ((!15u32)))).wrapping_add(192u32)) as u32)), R([vdupq_n_u32(0); 1])), splat64(4u64 as u64));
				v134 = bsl_w(v107, add64(splat64(a4 as u64), v132), splat64(a4 as u64));
				v136 = bsl_w(v107, add64(splat64(a5 as u64), v132), splat64(a5 as u64));
				v139 = add_r(mul_r(sub_r(splat(a27 as u32), v113), splat(8u32 as u32)), a28);
				v140 = lda_u32(a3, v107);
				v145 = lda_u32(add64(v134, mul64(cat_w(add_r(splat(0u32 as u32), v140), R([vdupq_n_u32(0); 1])), splat64(4u64 as u64))), v107);
				v146 = cge_r(v139, v145);
				v147 = v146;
				v148 = bic_r(v107, v147);
				v149 = any(&v148);
				if v149 {
					v153 = lda_u32(add64(v136, splat64(360u64 as u64)), v148);
					v154 = cne_r(v153, splat(0u32 as u32));
					v155 = v154;
					v156 = bic_r(v148, v155);
					v158 = lda_u32(add64(v136, splat64(364u64 as u64)), v156);
					v161 = bsl_r(v148, orr_r(v154, cne_r(v158, splat(0u32 as u32))), v146);
					v164 = v161;
					break 'b7;
				} else {
					v164 = v146;
					break 'b7;
				}
			}
			v165 = v164;
			v166 = and_r(v107, v165);
			v167 = orr_r(v106, v166);
			v168 = bic_r(v107, v167);
			v169 = any(&v168);
			if v169 {
				'b12: {
					v171 = add64(v126, splat64(16u64 as u64));
					v172 = lda_u32(v171, v168);
					v176 = cne_r(and_r(R(core::array::from_fn(|r| vshlq_u32(v172.0[r], vdupq_n_s32(-(((0u32 as u32) % 32) as i32))))), splat(1u32 as u32)), R([vdupq_n_u32(0); 1]));
					v177 = and_r(v168, v176);
					v178 = any(&v177);
					if v178 {
						v181 = add64(v120, splat64(16u64 as u64));
						v182 = lda_u32(v181, v177);
						v183 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v177, v97, v182);
						sta_u32(add64(v183, splat64(344u64 as u64)), v177, splat(3u32 as u32));
						v186 = lda_u32(v181, v177);
						v187 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v177, v97, v186);
						sta_u32(add64(v187, splat64(348u64 as u64)), v177, splat(0u32 as u32));
						v190 = lda_u32(v181, v177);
						v191 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v177, v97, v190);
						sta_u32(add64(v191, splat64(352u64 as u64)), v177, splat(0u32 as u32));
						v194 = lda_u32(v181, v177);
						v195 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v177, v97, v194);
						sta_u32(add64(v195, splat64(356u64 as u64)), v177, splat(0u32 as u32));
						v198 = lda_u32(v181, v177);
						v199 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v177, v97, v198);
						sta_u32(add64(v199, splat64(360u64 as u64)), v177, splat(0u32 as u32));
						v202 = lda_u32(v181, v177);
						v203 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v177, v97, v202);
						sta_u32(add64(v203, splat64(364u64 as u64)), v177, splat(0u32 as u32));
						v206 = lda_u32(v181, v177);
						v207 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v177, v97, v206);
						sta_u32(add64(v207, splat64(368u64 as u64)), v177, splat(0u32 as u32));
						v210 = lda_u32(v181, v177);
						v211 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v177, v97, v210);
						sta_u32(add64(v211, splat64(372u64 as u64)), v177, splat(0u32 as u32));
						v214 = lda_u32(v181, v177);
						v215 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v177, v97, v214);
						sta_u32(add64(v215, splat64(376u64 as u64)), v177, splat(0u32 as u32));
						v218 = lda_u32(v181, v177);
						v219 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v177, v97, v218);
						sta_u32(add64(v219, splat64(380u64 as u64)), v177, splat(0u32 as u32));
						v222 = lda_u32(v181, v177);
						v223 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v177, v97, v222);
						sta_u32(add64(v223, splat64(384u64 as u64)), v177, splat(0u32 as u32));
						v226 = lda_u32(v181, v177);
						v227 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v177, v97, v226);
						sta_u32(add64(v227, splat64(388u64 as u64)), v177, splat(0u32 as u32));
						v230 = lda_u32(v181, v177);
						v231 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v177, v97, v230);
						sta_u32(add64(v231, splat64(392u64 as u64)), v177, splat(131328u32 as u32));
						v234 = lda_u32(v181, v177);
						v235 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v177, v97, v234);
						sta_u32(add64(v235, splat64(396u64 as u64)), v177, splat(0u32 as u32));
						v238 = lda_u32(v181, v177);
						v239 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v177, v97, v238);
						sta_u32(add64(v239, splat64(400u64 as u64)), v177, splat(0u32 as u32));
						v242 = lda_u32(v181, v177);
						v243 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v177, v97, v242);
						sta_u32(add64(v243, splat64(404u64 as u64)), v177, splat(0u32 as u32));
						v246 = lda_u32(v181, v177);
						v247 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v177, v97, v246);
						sta_u32(add64(v247, splat64(408u64 as u64)), v177, splat(0u32 as u32));
						v250 = lda_u32(v181, v177);
						v251 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v177, v97, v250);
						sta_u32(add64(v251, splat64(412u64 as u64)), v177, splat(0u32 as u32));
						v254 = lda_u32(v181, v177);
						v255 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v177, v97, v254);
						sta_u32(add64(v255, splat64(416u64 as u64)), v177, splat(0u32 as u32));
						v258 = lda_u32(v181, v177);
						v259 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v177, v97, v258);
						sta_u32(add64(v259, splat64(420u64 as u64)), v177, splat(0u32 as u32));
						v262 = lda_u32(v181, v177);
						v263 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v177, v97, v262);
						sta_u32(add64(v263, splat64(424u64 as u64)), v177, splat(0u32 as u32));
						v266 = lda_u32(v181, v177);
						v267 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v177, v97, v266);
						sta_u32(add64(v267, splat64(428u64 as u64)), v177, splat(0u32 as u32));
						v270 = lda_u32(v181, v177);
						v271 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v177, v97, v270);
						sta_u32(add64(v271, splat64(432u64 as u64)), v177, splat(0u32 as u32));
						v274 = lda_u32(v181, v177);
						v275 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v177, v97, v274);
						sta_u32(add64(v275, splat64(436u64 as u64)), v177, splat(0u32 as u32));
						v278 = lda_u32(v181, v177);
						v279 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v177, v97, v278);
						sta_u32(add64(v279, splat64(440u64 as u64)), v177, splat(0u32 as u32));
						v282 = lda_u32(v181, v177);
						v283 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v177, v97, v282);
						sta_u32(add64(v283, splat64(444u64 as u64)), v177, splat(0u32 as u32));
						v286 = lda_u32(v181, v177);
						v287 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v177, v97, v286);
						sta_u32(add64(v287, splat64(448u64 as u64)), v177, splat(0u32 as u32));
						v290 = lda_u32(v181, v177);
						v291 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v177, v97, v290);
						sta_u32(add64(v291, splat64(452u64 as u64)), v177, splat(0u32 as u32));
						v294 = lda_u32(v181, v177);
						v295 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v177, v97, v294);
						sta_u32(add64(v295, splat64(456u64 as u64)), v177, splat(0u32 as u32));
						v298 = lda_u32(v181, v177);
						v299 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v177, v97, v298);
						sta_u32(add64(v299, splat64(460u64 as u64)), v177, splat(0u32 as u32));
						v302 = lda_u32(v181, v177);
						v303 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v177, v97, v302);
						sta_u32(add64(v303, splat64(464u64 as u64)), v177, splat(0u32 as u32));
						v306 = lda_u32(v181, v177);
						v307 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v177, v97, v306);
						sta_u32(add64(v307, splat64(468u64 as u64)), v177, splat(0u32 as u32));
						v310 = lda_u32(v181, v177);
						v311 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v177, v97, v310);
						v312 = (((v97 as u64)) as *const u64).read_unaligned();
						v313 = lda_u32(v181, v177);
						v314 = i1989f9e95840fcda(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v177, v312, v313);
						v316 = lda_u64(add64(v314, splat64(24u64 as u64)), v177);
						v317 = (l64(v311)[first(&v177)] as u64);
						v318 = (l64(v316)[first(&v177)] as u64);
						id003b536ab6149f8(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v177, v317, v318);
						break 'b12;
					} else {
						break 'b12;
					}
				}
				'b15: {
					v322 = lda_u32(v171, v168);
					v326 = cne_r(and_r(R(core::array::from_fn(|r| vshlq_u32(v322.0[r], vdupq_n_s32(-(((1u32 as u32) % 32) as i32))))), splat(1u32 as u32)), R([vdupq_n_u32(0); 1]));
					v327 = and_r(v168, v326);
					v328 = any(&v327);
					if v328 {
						v330 = add64(v120, splat64(20u64 as u64));
						v331 = lda_u32(v330, v327);
						v332 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v327, v97, v331);
						sta_u32(add64(v332, splat64(344u64 as u64)), v327, splat(6u32 as u32));
						v335 = lda_u32(v330, v327);
						v336 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v327, v97, v335);
						sta_u32(add64(v336, splat64(348u64 as u64)), v327, splat(0u32 as u32));
						v339 = lda_u32(v330, v327);
						v340 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v327, v97, v339);
						sta_u32(add64(v340, splat64(352u64 as u64)), v327, splat(0u32 as u32));
						v343 = lda_u32(v330, v327);
						v344 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v327, v97, v343);
						sta_u32(add64(v344, splat64(356u64 as u64)), v327, splat(0u32 as u32));
						v347 = lda_u32(v330, v327);
						v348 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v327, v97, v347);
						sta_u32(add64(v348, splat64(360u64 as u64)), v327, splat(0u32 as u32));
						v351 = lda_u32(v330, v327);
						v352 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v327, v97, v351);
						sta_u32(add64(v352, splat64(364u64 as u64)), v327, splat(0u32 as u32));
						v355 = lda_u32(v330, v327);
						v356 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v327, v97, v355);
						sta_u32(add64(v356, splat64(368u64 as u64)), v327, splat(0u32 as u32));
						v359 = lda_u32(v330, v327);
						v360 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v327, v97, v359);
						sta_u32(add64(v360, splat64(372u64 as u64)), v327, splat(0u32 as u32));
						v363 = lda_u32(v330, v327);
						v364 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v327, v97, v363);
						sta_u32(add64(v364, splat64(376u64 as u64)), v327, splat(0u32 as u32));
						v367 = lda_u32(v330, v327);
						v368 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v327, v97, v367);
						sta_u32(add64(v368, splat64(380u64 as u64)), v327, splat(0u32 as u32));
						v371 = lda_u32(v330, v327);
						v372 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v327, v97, v371);
						sta_u32(add64(v372, splat64(384u64 as u64)), v327, splat(0u32 as u32));
						v375 = lda_u32(v330, v327);
						v376 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v327, v97, v375);
						sta_u32(add64(v376, splat64(388u64 as u64)), v327, splat(0u32 as u32));
						v379 = lda_u32(v330, v327);
						v380 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v327, v97, v379);
						sta_u32(add64(v380, splat64(392u64 as u64)), v327, splat(50462976u32 as u32));
						v383 = lda_u32(v330, v327);
						v384 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v327, v97, v383);
						sta_u32(add64(v384, splat64(396u64 as u64)), v327, splat(1284u32 as u32));
						v387 = lda_u32(v330, v327);
						v388 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v327, v97, v387);
						sta_u32(add64(v388, splat64(400u64 as u64)), v327, splat(0u32 as u32));
						v391 = lda_u32(v330, v327);
						v392 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v327, v97, v391);
						sta_u32(add64(v392, splat64(404u64 as u64)), v327, splat(0u32 as u32));
						v395 = lda_u32(v330, v327);
						v396 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v327, v97, v395);
						sta_u32(add64(v396, splat64(408u64 as u64)), v327, splat(0u32 as u32));
						v399 = lda_u32(v330, v327);
						v400 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v327, v97, v399);
						sta_u32(add64(v400, splat64(412u64 as u64)), v327, splat(0u32 as u32));
						v403 = lda_u32(v330, v327);
						v404 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v327, v97, v403);
						sta_u32(add64(v404, splat64(416u64 as u64)), v327, splat(0u32 as u32));
						v407 = lda_u32(v330, v327);
						v408 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v327, v97, v407);
						sta_u32(add64(v408, splat64(420u64 as u64)), v327, splat(0u32 as u32));
						v411 = lda_u32(v330, v327);
						v412 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v327, v97, v411);
						sta_u32(add64(v412, splat64(424u64 as u64)), v327, splat(0u32 as u32));
						v415 = lda_u32(v330, v327);
						v416 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v327, v97, v415);
						sta_u32(add64(v416, splat64(428u64 as u64)), v327, splat(0u32 as u32));
						v419 = lda_u32(v330, v327);
						v420 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v327, v97, v419);
						sta_u32(add64(v420, splat64(432u64 as u64)), v327, splat(0u32 as u32));
						v423 = lda_u32(v330, v327);
						v424 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v327, v97, v423);
						sta_u32(add64(v424, splat64(436u64 as u64)), v327, splat(0u32 as u32));
						v427 = lda_u32(v330, v327);
						v428 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v327, v97, v427);
						sta_u32(add64(v428, splat64(440u64 as u64)), v327, splat(0u32 as u32));
						v431 = lda_u32(v330, v327);
						v432 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v327, v97, v431);
						sta_u32(add64(v432, splat64(444u64 as u64)), v327, splat(0u32 as u32));
						v435 = lda_u32(v330, v327);
						v436 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v327, v97, v435);
						sta_u32(add64(v436, splat64(448u64 as u64)), v327, splat(0u32 as u32));
						v439 = lda_u32(v330, v327);
						v440 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v327, v97, v439);
						sta_u32(add64(v440, splat64(452u64 as u64)), v327, splat(0u32 as u32));
						v443 = lda_u32(v330, v327);
						v444 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v327, v97, v443);
						sta_u32(add64(v444, splat64(456u64 as u64)), v327, splat(0u32 as u32));
						v447 = lda_u32(v330, v327);
						v448 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v327, v97, v447);
						sta_u32(add64(v448, splat64(460u64 as u64)), v327, splat(0u32 as u32));
						v451 = lda_u32(v330, v327);
						v452 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v327, v97, v451);
						sta_u32(add64(v452, splat64(464u64 as u64)), v327, splat(0u32 as u32));
						v455 = lda_u32(v330, v327);
						v456 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v327, v97, v455);
						sta_u32(add64(v456, splat64(468u64 as u64)), v327, splat(0u32 as u32));
						v459 = lda_u32(v330, v327);
						v460 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v327, v97, v459);
						v461 = (((v97 as u64)) as *const u64).read_unaligned();
						v462 = lda_u32(v330, v327);
						v463 = i1989f9e95840fcda(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v327, v461, v462);
						v465 = lda_u64(add64(v463, splat64(24u64 as u64)), v327);
						v466 = (l64(v460)[first(&v327)] as u64);
						v467 = (l64(v465)[first(&v327)] as u64);
						id003b536ab6149f8(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v327, v466, v467);
						break 'b15;
					} else {
						break 'b15;
					}
				}
				'b18: {
					v471 = lda_u32(v171, v168);
					v475 = cne_r(and_r(R(core::array::from_fn(|r| vshlq_u32(v471.0[r], vdupq_n_s32(-(((2u32 as u32) % 32) as i32))))), splat(1u32 as u32)), R([vdupq_n_u32(0); 1]));
					v476 = and_r(v168, v475);
					v477 = any(&v476);
					if v477 {
						v479 = add64(v120, splat64(24u64 as u64));
						v480 = lda_u32(v479, v476);
						v481 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v476, v97, v480);
						sta_u32(add64(v481, splat64(344u64 as u64)), v476, splat(6u32 as u32));
						v484 = lda_u32(v479, v476);
						v485 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v476, v97, v484);
						sta_u32(add64(v485, splat64(348u64 as u64)), v476, splat(0u32 as u32));
						v488 = lda_u32(v479, v476);
						v489 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v476, v97, v488);
						sta_u32(add64(v489, splat64(352u64 as u64)), v476, splat(0u32 as u32));
						v492 = lda_u32(v479, v476);
						v493 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v476, v97, v492);
						sta_u32(add64(v493, splat64(356u64 as u64)), v476, splat(0u32 as u32));
						v496 = lda_u32(v479, v476);
						v497 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v476, v97, v496);
						sta_u32(add64(v497, splat64(360u64 as u64)), v476, splat(0u32 as u32));
						v500 = lda_u32(v479, v476);
						v501 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v476, v97, v500);
						sta_u32(add64(v501, splat64(364u64 as u64)), v476, splat(0u32 as u32));
						v504 = lda_u32(v479, v476);
						v505 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v476, v97, v504);
						sta_u32(add64(v505, splat64(368u64 as u64)), v476, splat(0u32 as u32));
						v508 = lda_u32(v479, v476);
						v509 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v476, v97, v508);
						sta_u32(add64(v509, splat64(372u64 as u64)), v476, splat(0u32 as u32));
						v512 = lda_u32(v479, v476);
						v513 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v476, v97, v512);
						sta_u32(add64(v513, splat64(376u64 as u64)), v476, splat(0u32 as u32));
						v516 = lda_u32(v479, v476);
						v517 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v476, v97, v516);
						sta_u32(add64(v517, splat64(380u64 as u64)), v476, splat(0u32 as u32));
						v520 = lda_u32(v479, v476);
						v521 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v476, v97, v520);
						sta_u32(add64(v521, splat64(384u64 as u64)), v476, splat(0u32 as u32));
						v524 = lda_u32(v479, v476);
						v525 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v476, v97, v524);
						sta_u32(add64(v525, splat64(388u64 as u64)), v476, splat(0u32 as u32));
						v528 = lda_u32(v479, v476);
						v529 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v476, v97, v528);
						sta_u32(add64(v529, splat64(392u64 as u64)), v476, splat(50462976u32 as u32));
						v532 = lda_u32(v479, v476);
						v533 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v476, v97, v532);
						sta_u32(add64(v533, splat64(396u64 as u64)), v476, splat(1284u32 as u32));
						v536 = lda_u32(v479, v476);
						v537 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v476, v97, v536);
						sta_u32(add64(v537, splat64(400u64 as u64)), v476, splat(0u32 as u32));
						v540 = lda_u32(v479, v476);
						v541 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v476, v97, v540);
						sta_u32(add64(v541, splat64(404u64 as u64)), v476, splat(0u32 as u32));
						v544 = lda_u32(v479, v476);
						v545 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v476, v97, v544);
						sta_u32(add64(v545, splat64(408u64 as u64)), v476, splat(0u32 as u32));
						v548 = lda_u32(v479, v476);
						v549 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v476, v97, v548);
						sta_u32(add64(v549, splat64(412u64 as u64)), v476, splat(0u32 as u32));
						v552 = lda_u32(v479, v476);
						v553 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v476, v97, v552);
						sta_u32(add64(v553, splat64(416u64 as u64)), v476, splat(0u32 as u32));
						v556 = lda_u32(v479, v476);
						v557 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v476, v97, v556);
						sta_u32(add64(v557, splat64(420u64 as u64)), v476, splat(0u32 as u32));
						v560 = lda_u32(v479, v476);
						v561 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v476, v97, v560);
						sta_u32(add64(v561, splat64(424u64 as u64)), v476, splat(0u32 as u32));
						v564 = lda_u32(v479, v476);
						v565 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v476, v97, v564);
						sta_u32(add64(v565, splat64(428u64 as u64)), v476, splat(0u32 as u32));
						v568 = lda_u32(v479, v476);
						v569 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v476, v97, v568);
						sta_u32(add64(v569, splat64(432u64 as u64)), v476, splat(0u32 as u32));
						v572 = lda_u32(v479, v476);
						v573 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v476, v97, v572);
						sta_u32(add64(v573, splat64(436u64 as u64)), v476, splat(0u32 as u32));
						v576 = lda_u32(v479, v476);
						v577 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v476, v97, v576);
						sta_u32(add64(v577, splat64(440u64 as u64)), v476, splat(0u32 as u32));
						v580 = lda_u32(v479, v476);
						v581 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v476, v97, v580);
						sta_u32(add64(v581, splat64(444u64 as u64)), v476, splat(0u32 as u32));
						v584 = lda_u32(v479, v476);
						v585 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v476, v97, v584);
						sta_u32(add64(v585, splat64(448u64 as u64)), v476, splat(0u32 as u32));
						v588 = lda_u32(v479, v476);
						v589 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v476, v97, v588);
						sta_u32(add64(v589, splat64(452u64 as u64)), v476, splat(0u32 as u32));
						v592 = lda_u32(v479, v476);
						v593 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v476, v97, v592);
						sta_u32(add64(v593, splat64(456u64 as u64)), v476, splat(0u32 as u32));
						v596 = lda_u32(v479, v476);
						v597 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v476, v97, v596);
						sta_u32(add64(v597, splat64(460u64 as u64)), v476, splat(0u32 as u32));
						v600 = lda_u32(v479, v476);
						v601 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v476, v97, v600);
						sta_u32(add64(v601, splat64(464u64 as u64)), v476, splat(0u32 as u32));
						v604 = lda_u32(v479, v476);
						v605 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v476, v97, v604);
						sta_u32(add64(v605, splat64(468u64 as u64)), v476, splat(0u32 as u32));
						v608 = lda_u32(v479, v476);
						v609 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v476, v97, v608);
						v610 = (((v97 as u64)) as *const u64).read_unaligned();
						v611 = lda_u32(v479, v476);
						v612 = i1989f9e95840fcda(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v476, v610, v611);
						v614 = lda_u64(add64(v612, splat64(24u64 as u64)), v476);
						v615 = (l64(v609)[first(&v476)] as u64);
						v616 = (l64(v614)[first(&v476)] as u64);
						id003b536ab6149f8(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v476, v615, v616);
						break 'b18;
					} else {
						break 'b18;
					}
				}
				'b21: {
					v620 = lda_u32(v171, v168);
					v624 = cne_r(and_r(R(core::array::from_fn(|r| vshlq_u32(v620.0[r], vdupq_n_s32(-(((3u32 as u32) % 32) as i32))))), splat(1u32 as u32)), R([vdupq_n_u32(0); 1]));
					v625 = and_r(v168, v624);
					v626 = any(&v625);
					if v626 {
						v628 = add64(v120, splat64(28u64 as u64));
						v629 = lda_u32(v628, v625);
						v630 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v625, v97, v629);
						sta_u32(add64(v630, splat64(344u64 as u64)), v625, splat(3u32 as u32));
						v633 = lda_u32(v628, v625);
						v634 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v625, v97, v633);
						sta_u32(add64(v634, splat64(348u64 as u64)), v625, splat(0u32 as u32));
						v637 = lda_u32(v628, v625);
						v638 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v625, v97, v637);
						sta_u32(add64(v638, splat64(352u64 as u64)), v625, splat(0u32 as u32));
						v641 = lda_u32(v628, v625);
						v642 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v625, v97, v641);
						sta_u32(add64(v642, splat64(356u64 as u64)), v625, splat(0u32 as u32));
						v645 = lda_u32(v628, v625);
						v646 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v625, v97, v645);
						sta_u32(add64(v646, splat64(360u64 as u64)), v625, splat(0u32 as u32));
						v649 = lda_u32(v628, v625);
						v650 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v625, v97, v649);
						sta_u32(add64(v650, splat64(364u64 as u64)), v625, splat(0u32 as u32));
						v653 = lda_u32(v628, v625);
						v654 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v625, v97, v653);
						sta_u32(add64(v654, splat64(368u64 as u64)), v625, splat(0u32 as u32));
						v657 = lda_u32(v628, v625);
						v658 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v625, v97, v657);
						sta_u32(add64(v658, splat64(372u64 as u64)), v625, splat(0u32 as u32));
						v661 = lda_u32(v628, v625);
						v662 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v625, v97, v661);
						sta_u32(add64(v662, splat64(376u64 as u64)), v625, splat(0u32 as u32));
						v665 = lda_u32(v628, v625);
						v666 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v625, v97, v665);
						sta_u32(add64(v666, splat64(380u64 as u64)), v625, splat(0u32 as u32));
						v669 = lda_u32(v628, v625);
						v670 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v625, v97, v669);
						sta_u32(add64(v670, splat64(384u64 as u64)), v625, splat(0u32 as u32));
						v673 = lda_u32(v628, v625);
						v674 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v625, v97, v673);
						sta_u32(add64(v674, splat64(388u64 as u64)), v625, splat(0u32 as u32));
						v677 = lda_u32(v628, v625);
						v678 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v625, v97, v677);
						sta_u32(add64(v678, splat64(392u64 as u64)), v625, splat(131328u32 as u32));
						v681 = lda_u32(v628, v625);
						v682 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v625, v97, v681);
						sta_u32(add64(v682, splat64(396u64 as u64)), v625, splat(0u32 as u32));
						v685 = lda_u32(v628, v625);
						v686 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v625, v97, v685);
						sta_u32(add64(v686, splat64(400u64 as u64)), v625, splat(0u32 as u32));
						v689 = lda_u32(v628, v625);
						v690 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v625, v97, v689);
						sta_u32(add64(v690, splat64(404u64 as u64)), v625, splat(0u32 as u32));
						v693 = lda_u32(v628, v625);
						v694 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v625, v97, v693);
						sta_u32(add64(v694, splat64(408u64 as u64)), v625, splat(0u32 as u32));
						v697 = lda_u32(v628, v625);
						v698 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v625, v97, v697);
						sta_u32(add64(v698, splat64(412u64 as u64)), v625, splat(0u32 as u32));
						v701 = lda_u32(v628, v625);
						v702 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v625, v97, v701);
						sta_u32(add64(v702, splat64(416u64 as u64)), v625, splat(0u32 as u32));
						v705 = lda_u32(v628, v625);
						v706 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v625, v97, v705);
						sta_u32(add64(v706, splat64(420u64 as u64)), v625, splat(0u32 as u32));
						v709 = lda_u32(v628, v625);
						v710 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v625, v97, v709);
						sta_u32(add64(v710, splat64(424u64 as u64)), v625, splat(0u32 as u32));
						v713 = lda_u32(v628, v625);
						v714 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v625, v97, v713);
						sta_u32(add64(v714, splat64(428u64 as u64)), v625, splat(0u32 as u32));
						v717 = lda_u32(v628, v625);
						v718 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v625, v97, v717);
						sta_u32(add64(v718, splat64(432u64 as u64)), v625, splat(0u32 as u32));
						v721 = lda_u32(v628, v625);
						v722 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v625, v97, v721);
						sta_u32(add64(v722, splat64(436u64 as u64)), v625, splat(0u32 as u32));
						v725 = lda_u32(v628, v625);
						v726 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v625, v97, v725);
						sta_u32(add64(v726, splat64(440u64 as u64)), v625, splat(0u32 as u32));
						v729 = lda_u32(v628, v625);
						v730 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v625, v97, v729);
						sta_u32(add64(v730, splat64(444u64 as u64)), v625, splat(0u32 as u32));
						v733 = lda_u32(v628, v625);
						v734 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v625, v97, v733);
						sta_u32(add64(v734, splat64(448u64 as u64)), v625, splat(0u32 as u32));
						v737 = lda_u32(v628, v625);
						v738 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v625, v97, v737);
						sta_u32(add64(v738, splat64(452u64 as u64)), v625, splat(0u32 as u32));
						v741 = lda_u32(v628, v625);
						v742 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v625, v97, v741);
						sta_u32(add64(v742, splat64(456u64 as u64)), v625, splat(0u32 as u32));
						v745 = lda_u32(v628, v625);
						v746 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v625, v97, v745);
						sta_u32(add64(v746, splat64(460u64 as u64)), v625, splat(0u32 as u32));
						v749 = lda_u32(v628, v625);
						v750 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v625, v97, v749);
						sta_u32(add64(v750, splat64(464u64 as u64)), v625, splat(0u32 as u32));
						v753 = lda_u32(v628, v625);
						v754 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v625, v97, v753);
						sta_u32(add64(v754, splat64(468u64 as u64)), v625, splat(0u32 as u32));
						v757 = lda_u32(v628, v625);
						v758 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v625, v97, v757);
						v759 = (((v97 as u64)) as *const u64).read_unaligned();
						v760 = lda_u32(v628, v625);
						v761 = i1989f9e95840fcda(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v625, v759, v760);
						v763 = lda_u64(add64(v761, splat64(24u64 as u64)), v625);
						v764 = (l64(v758)[first(&v625)] as u64);
						v765 = (l64(v763)[first(&v625)] as u64);
						id003b536ab6149f8(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v625, v764, v765);
						break 'b21;
					} else {
						break 'b21;
					}
				}
				'b24: {
					v769 = lda_u32(v171, v168);
					v773 = cne_r(and_r(R(core::array::from_fn(|r| vshlq_u32(v769.0[r], vdupq_n_s32(-(((4u32 as u32) % 32) as i32))))), splat(1u32 as u32)), R([vdupq_n_u32(0); 1]));
					v774 = and_r(v168, v773);
					v775 = any(&v774);
					if v775 {
						v777 = add64(v120, splat64(32u64 as u64));
						v778 = lda_u32(v777, v774);
						v779 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v774, v97, v778);
						sta_u32(add64(v779, splat64(344u64 as u64)), v774, splat(3u32 as u32));
						v782 = lda_u32(v777, v774);
						v783 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v774, v97, v782);
						sta_u32(add64(v783, splat64(348u64 as u64)), v774, splat(0u32 as u32));
						v786 = lda_u32(v777, v774);
						v787 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v774, v97, v786);
						sta_u32(add64(v787, splat64(352u64 as u64)), v774, splat(0u32 as u32));
						v790 = lda_u32(v777, v774);
						v791 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v774, v97, v790);
						sta_u32(add64(v791, splat64(356u64 as u64)), v774, splat(0u32 as u32));
						v794 = lda_u32(v777, v774);
						v795 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v774, v97, v794);
						sta_u32(add64(v795, splat64(360u64 as u64)), v774, splat(0u32 as u32));
						v798 = lda_u32(v777, v774);
						v799 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v774, v97, v798);
						sta_u32(add64(v799, splat64(364u64 as u64)), v774, splat(0u32 as u32));
						v802 = lda_u32(v777, v774);
						v803 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v774, v97, v802);
						sta_u32(add64(v803, splat64(368u64 as u64)), v774, splat(0u32 as u32));
						v806 = lda_u32(v777, v774);
						v807 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v774, v97, v806);
						sta_u32(add64(v807, splat64(372u64 as u64)), v774, splat(0u32 as u32));
						v810 = lda_u32(v777, v774);
						v811 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v774, v97, v810);
						sta_u32(add64(v811, splat64(376u64 as u64)), v774, splat(0u32 as u32));
						v814 = lda_u32(v777, v774);
						v815 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v774, v97, v814);
						sta_u32(add64(v815, splat64(380u64 as u64)), v774, splat(0u32 as u32));
						v818 = lda_u32(v777, v774);
						v819 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v774, v97, v818);
						sta_u32(add64(v819, splat64(384u64 as u64)), v774, splat(0u32 as u32));
						v822 = lda_u32(v777, v774);
						v823 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v774, v97, v822);
						sta_u32(add64(v823, splat64(388u64 as u64)), v774, splat(0u32 as u32));
						v826 = lda_u32(v777, v774);
						v827 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v774, v97, v826);
						sta_u32(add64(v827, splat64(392u64 as u64)), v774, splat(131328u32 as u32));
						v830 = lda_u32(v777, v774);
						v831 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v774, v97, v830);
						sta_u32(add64(v831, splat64(396u64 as u64)), v774, splat(0u32 as u32));
						v834 = lda_u32(v777, v774);
						v835 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v774, v97, v834);
						sta_u32(add64(v835, splat64(400u64 as u64)), v774, splat(0u32 as u32));
						v838 = lda_u32(v777, v774);
						v839 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v774, v97, v838);
						sta_u32(add64(v839, splat64(404u64 as u64)), v774, splat(0u32 as u32));
						v842 = lda_u32(v777, v774);
						v843 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v774, v97, v842);
						sta_u32(add64(v843, splat64(408u64 as u64)), v774, splat(0u32 as u32));
						v846 = lda_u32(v777, v774);
						v847 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v774, v97, v846);
						sta_u32(add64(v847, splat64(412u64 as u64)), v774, splat(0u32 as u32));
						v850 = lda_u32(v777, v774);
						v851 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v774, v97, v850);
						sta_u32(add64(v851, splat64(416u64 as u64)), v774, splat(0u32 as u32));
						v854 = lda_u32(v777, v774);
						v855 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v774, v97, v854);
						sta_u32(add64(v855, splat64(420u64 as u64)), v774, splat(0u32 as u32));
						v858 = lda_u32(v777, v774);
						v859 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v774, v97, v858);
						sta_u32(add64(v859, splat64(424u64 as u64)), v774, splat(0u32 as u32));
						v862 = lda_u32(v777, v774);
						v863 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v774, v97, v862);
						sta_u32(add64(v863, splat64(428u64 as u64)), v774, splat(0u32 as u32));
						v866 = lda_u32(v777, v774);
						v867 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v774, v97, v866);
						sta_u32(add64(v867, splat64(432u64 as u64)), v774, splat(0u32 as u32));
						v870 = lda_u32(v777, v774);
						v871 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v774, v97, v870);
						sta_u32(add64(v871, splat64(436u64 as u64)), v774, splat(0u32 as u32));
						v874 = lda_u32(v777, v774);
						v875 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v774, v97, v874);
						sta_u32(add64(v875, splat64(440u64 as u64)), v774, splat(0u32 as u32));
						v878 = lda_u32(v777, v774);
						v879 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v774, v97, v878);
						sta_u32(add64(v879, splat64(444u64 as u64)), v774, splat(0u32 as u32));
						v882 = lda_u32(v777, v774);
						v883 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v774, v97, v882);
						sta_u32(add64(v883, splat64(448u64 as u64)), v774, splat(0u32 as u32));
						v886 = lda_u32(v777, v774);
						v887 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v774, v97, v886);
						sta_u32(add64(v887, splat64(452u64 as u64)), v774, splat(0u32 as u32));
						v890 = lda_u32(v777, v774);
						v891 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v774, v97, v890);
						sta_u32(add64(v891, splat64(456u64 as u64)), v774, splat(0u32 as u32));
						v894 = lda_u32(v777, v774);
						v895 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v774, v97, v894);
						sta_u32(add64(v895, splat64(460u64 as u64)), v774, splat(0u32 as u32));
						v898 = lda_u32(v777, v774);
						v899 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v774, v97, v898);
						sta_u32(add64(v899, splat64(464u64 as u64)), v774, splat(0u32 as u32));
						v902 = lda_u32(v777, v774);
						v903 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v774, v97, v902);
						sta_u32(add64(v903, splat64(468u64 as u64)), v774, splat(0u32 as u32));
						v906 = lda_u32(v777, v774);
						v907 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v774, v97, v906);
						v908 = (((v97 as u64)) as *const u64).read_unaligned();
						v909 = lda_u32(v777, v774);
						v910 = i1989f9e95840fcda(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v774, v908, v909);
						v912 = lda_u64(add64(v910, splat64(24u64 as u64)), v774);
						v913 = (l64(v907)[first(&v774)] as u64);
						v914 = (l64(v912)[first(&v774)] as u64);
						id003b536ab6149f8(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v774, v913, v914);
						break 'b24;
					} else {
						break 'b24;
					}
				}
				'b27: {
					v918 = lda_u32(v171, v168);
					v922 = cne_r(and_r(R(core::array::from_fn(|r| vshlq_u32(v918.0[r], vdupq_n_s32(-(((5u32 as u32) % 32) as i32))))), splat(1u32 as u32)), R([vdupq_n_u32(0); 1]));
					v923 = and_r(v168, v922);
					v924 = any(&v923);
					if v924 {
						v926 = add64(v120, splat64(36u64 as u64));
						v927 = lda_u32(v926, v923);
						v928 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v923, v97, v927);
						sta_u32(add64(v928, splat64(344u64 as u64)), v923, splat(3u32 as u32));
						v931 = lda_u32(v926, v923);
						v932 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v923, v97, v931);
						sta_u32(add64(v932, splat64(348u64 as u64)), v923, splat(0u32 as u32));
						v935 = lda_u32(v926, v923);
						v936 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v923, v97, v935);
						sta_u32(add64(v936, splat64(352u64 as u64)), v923, splat(0u32 as u32));
						v939 = lda_u32(v926, v923);
						v940 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v923, v97, v939);
						sta_u32(add64(v940, splat64(356u64 as u64)), v923, splat(0u32 as u32));
						v943 = lda_u32(v926, v923);
						v944 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v923, v97, v943);
						sta_u32(add64(v944, splat64(360u64 as u64)), v923, splat(0u32 as u32));
						v947 = lda_u32(v926, v923);
						v948 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v923, v97, v947);
						sta_u32(add64(v948, splat64(364u64 as u64)), v923, splat(0u32 as u32));
						v951 = lda_u32(v926, v923);
						v952 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v923, v97, v951);
						sta_u32(add64(v952, splat64(368u64 as u64)), v923, splat(0u32 as u32));
						v955 = lda_u32(v926, v923);
						v956 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v923, v97, v955);
						sta_u32(add64(v956, splat64(372u64 as u64)), v923, splat(0u32 as u32));
						v959 = lda_u32(v926, v923);
						v960 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v923, v97, v959);
						sta_u32(add64(v960, splat64(376u64 as u64)), v923, splat(65536u32 as u32));
						v963 = lda_u32(v926, v923);
						v964 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v923, v97, v963);
						sta_u32(add64(v964, splat64(380u64 as u64)), v923, splat(0u32 as u32));
						v967 = lda_u32(v926, v923);
						v968 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v923, v97, v967);
						sta_u32(add64(v968, splat64(384u64 as u64)), v923, splat(0u32 as u32));
						v971 = lda_u32(v926, v923);
						v972 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v923, v97, v971);
						sta_u32(add64(v972, splat64(388u64 as u64)), v923, splat(0u32 as u32));
						v975 = lda_u32(v926, v923);
						v976 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v923, v97, v975);
						sta_u32(add64(v976, splat64(392u64 as u64)), v923, splat(131328u32 as u32));
						v979 = lda_u32(v926, v923);
						v980 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v923, v97, v979);
						sta_u32(add64(v980, splat64(396u64 as u64)), v923, splat(0u32 as u32));
						v983 = lda_u32(v926, v923);
						v984 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v923, v97, v983);
						sta_u32(add64(v984, splat64(400u64 as u64)), v923, splat(0u32 as u32));
						v987 = lda_u32(v926, v923);
						v988 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v923, v97, v987);
						sta_u32(add64(v988, splat64(404u64 as u64)), v923, splat(0u32 as u32));
						v991 = lda_u32(v926, v923);
						v992 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v923, v97, v991);
						sta_u32(add64(v992, splat64(408u64 as u64)), v923, splat(0u32 as u32));
						v995 = lda_u32(v926, v923);
						v996 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v923, v97, v995);
						sta_u32(add64(v996, splat64(412u64 as u64)), v923, splat(0u32 as u32));
						v999 = lda_u32(v926, v923);
						v1000 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v923, v97, v999);
						sta_u32(add64(v1000, splat64(416u64 as u64)), v923, splat(0u32 as u32));
						v1003 = lda_u32(v926, v923);
						v1004 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v923, v97, v1003);
						sta_u32(add64(v1004, splat64(420u64 as u64)), v923, splat(0u32 as u32));
						v1007 = lda_u32(v926, v923);
						v1008 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v923, v97, v1007);
						sta_u32(add64(v1008, splat64(424u64 as u64)), v923, splat(0u32 as u32));
						v1011 = lda_u32(v926, v923);
						v1012 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v923, v97, v1011);
						sta_u32(add64(v1012, splat64(428u64 as u64)), v923, splat(0u32 as u32));
						v1015 = lda_u32(v926, v923);
						v1016 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v923, v97, v1015);
						sta_u32(add64(v1016, splat64(432u64 as u64)), v923, splat(0u32 as u32));
						v1019 = lda_u32(v926, v923);
						v1020 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v923, v97, v1019);
						sta_u32(add64(v1020, splat64(436u64 as u64)), v923, splat(0u32 as u32));
						v1023 = lda_u32(v926, v923);
						v1024 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v923, v97, v1023);
						sta_u32(add64(v1024, splat64(440u64 as u64)), v923, splat(0u32 as u32));
						v1027 = lda_u32(v926, v923);
						v1028 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v923, v97, v1027);
						sta_u32(add64(v1028, splat64(444u64 as u64)), v923, splat(0u32 as u32));
						v1031 = lda_u32(v926, v923);
						v1032 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v923, v97, v1031);
						sta_u32(add64(v1032, splat64(448u64 as u64)), v923, splat(0u32 as u32));
						v1035 = lda_u32(v926, v923);
						v1036 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v923, v97, v1035);
						sta_u32(add64(v1036, splat64(452u64 as u64)), v923, splat(0u32 as u32));
						v1039 = lda_u32(v926, v923);
						v1040 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v923, v97, v1039);
						sta_u32(add64(v1040, splat64(456u64 as u64)), v923, splat(0u32 as u32));
						v1043 = lda_u32(v926, v923);
						v1044 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v923, v97, v1043);
						sta_u32(add64(v1044, splat64(460u64 as u64)), v923, splat(0u32 as u32));
						v1047 = lda_u32(v926, v923);
						v1048 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v923, v97, v1047);
						sta_u32(add64(v1048, splat64(464u64 as u64)), v923, splat(0u32 as u32));
						v1051 = lda_u32(v926, v923);
						v1052 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v923, v97, v1051);
						sta_u32(add64(v1052, splat64(468u64 as u64)), v923, splat(0u32 as u32));
						v1055 = lda_u32(v926, v923);
						v1056 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v923, v97, v1055);
						v1057 = (((v97 as u64)) as *const u64).read_unaligned();
						v1058 = lda_u32(v926, v923);
						v1059 = i1989f9e95840fcda(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v923, v1057, v1058);
						v1061 = lda_u64(add64(v1059, splat64(24u64 as u64)), v923);
						v1062 = (l64(v1056)[first(&v923)] as u64);
						v1063 = (l64(v1061)[first(&v923)] as u64);
						id003b536ab6149f8(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v923, v1062, v1063);
						break 'b27;
					} else {
						break 'b27;
					}
				}
				'b30: {
					v1067 = lda_u32(v171, v168);
					v1071 = cne_r(and_r(R(core::array::from_fn(|r| vshlq_u32(v1067.0[r], vdupq_n_s32(-(((6u32 as u32) % 32) as i32))))), splat(1u32 as u32)), R([vdupq_n_u32(0); 1]));
					v1072 = and_r(v168, v1071);
					v1073 = any(&v1072);
					if v1073 {
						v1075 = add64(v120, splat64(40u64 as u64));
						v1076 = lda_u32(v1075, v1072);
						v1077 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v1072, v97, v1076);
						sta_u32(add64(v1077, splat64(344u64 as u64)), v1072, splat(2u32 as u32));
						v1080 = lda_u32(v1075, v1072);
						v1081 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v1072, v97, v1080);
						sta_u32(add64(v1081, splat64(348u64 as u64)), v1072, splat(0u32 as u32));
						v1084 = lda_u32(v1075, v1072);
						v1085 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v1072, v97, v1084);
						sta_u32(add64(v1085, splat64(352u64 as u64)), v1072, splat(0u32 as u32));
						v1088 = lda_u32(v1075, v1072);
						v1089 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v1072, v97, v1088);
						sta_u32(add64(v1089, splat64(356u64 as u64)), v1072, splat(0u32 as u32));
						v1092 = lda_u32(v1075, v1072);
						v1093 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v1072, v97, v1092);
						sta_u32(add64(v1093, splat64(360u64 as u64)), v1072, splat(0u32 as u32));
						v1096 = lda_u32(v1075, v1072);
						v1097 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v1072, v97, v1096);
						sta_u32(add64(v1097, splat64(364u64 as u64)), v1072, splat(0u32 as u32));
						v1100 = lda_u32(v1075, v1072);
						v1101 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v1072, v97, v1100);
						sta_u32(add64(v1101, splat64(368u64 as u64)), v1072, splat(0u32 as u32));
						v1104 = lda_u32(v1075, v1072);
						v1105 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v1072, v97, v1104);
						sta_u32(add64(v1105, splat64(372u64 as u64)), v1072, splat(0u32 as u32));
						v1108 = lda_u32(v1075, v1072);
						v1109 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v1072, v97, v1108);
						sta_u32(add64(v1109, splat64(376u64 as u64)), v1072, splat(0u32 as u32));
						v1112 = lda_u32(v1075, v1072);
						v1113 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v1072, v97, v1112);
						sta_u32(add64(v1113, splat64(380u64 as u64)), v1072, splat(0u32 as u32));
						v1116 = lda_u32(v1075, v1072);
						v1117 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v1072, v97, v1116);
						sta_u32(add64(v1117, splat64(384u64 as u64)), v1072, splat(0u32 as u32));
						v1120 = lda_u32(v1075, v1072);
						v1121 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v1072, v97, v1120);
						sta_u32(add64(v1121, splat64(388u64 as u64)), v1072, splat(0u32 as u32));
						v1124 = lda_u32(v1075, v1072);
						v1125 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v1072, v97, v1124);
						sta_u32(add64(v1125, splat64(392u64 as u64)), v1072, splat(256u32 as u32));
						v1128 = lda_u32(v1075, v1072);
						v1129 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v1072, v97, v1128);
						sta_u32(add64(v1129, splat64(396u64 as u64)), v1072, splat(0u32 as u32));
						v1132 = lda_u32(v1075, v1072);
						v1133 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v1072, v97, v1132);
						sta_u32(add64(v1133, splat64(400u64 as u64)), v1072, splat(0u32 as u32));
						v1136 = lda_u32(v1075, v1072);
						v1137 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v1072, v97, v1136);
						sta_u32(add64(v1137, splat64(404u64 as u64)), v1072, splat(0u32 as u32));
						v1140 = lda_u32(v1075, v1072);
						v1141 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v1072, v97, v1140);
						sta_u32(add64(v1141, splat64(408u64 as u64)), v1072, splat(0u32 as u32));
						v1144 = lda_u32(v1075, v1072);
						v1145 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v1072, v97, v1144);
						sta_u32(add64(v1145, splat64(412u64 as u64)), v1072, splat(0u32 as u32));
						v1148 = lda_u32(v1075, v1072);
						v1149 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v1072, v97, v1148);
						sta_u32(add64(v1149, splat64(416u64 as u64)), v1072, splat(0u32 as u32));
						v1152 = lda_u32(v1075, v1072);
						v1153 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v1072, v97, v1152);
						sta_u32(add64(v1153, splat64(420u64 as u64)), v1072, splat(0u32 as u32));
						v1156 = lda_u32(v1075, v1072);
						v1157 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v1072, v97, v1156);
						sta_u32(add64(v1157, splat64(424u64 as u64)), v1072, splat(0u32 as u32));
						v1160 = lda_u32(v1075, v1072);
						v1161 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v1072, v97, v1160);
						sta_u32(add64(v1161, splat64(428u64 as u64)), v1072, splat(0u32 as u32));
						v1164 = lda_u32(v1075, v1072);
						v1165 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v1072, v97, v1164);
						sta_u32(add64(v1165, splat64(432u64 as u64)), v1072, splat(0u32 as u32));
						v1168 = lda_u32(v1075, v1072);
						v1169 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v1072, v97, v1168);
						sta_u32(add64(v1169, splat64(436u64 as u64)), v1072, splat(0u32 as u32));
						v1172 = lda_u32(v1075, v1072);
						v1173 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v1072, v97, v1172);
						sta_u32(add64(v1173, splat64(440u64 as u64)), v1072, splat(0u32 as u32));
						v1176 = lda_u32(v1075, v1072);
						v1177 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v1072, v97, v1176);
						sta_u32(add64(v1177, splat64(444u64 as u64)), v1072, splat(0u32 as u32));
						v1180 = lda_u32(v1075, v1072);
						v1181 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v1072, v97, v1180);
						sta_u32(add64(v1181, splat64(448u64 as u64)), v1072, splat(0u32 as u32));
						v1184 = lda_u32(v1075, v1072);
						v1185 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v1072, v97, v1184);
						sta_u32(add64(v1185, splat64(452u64 as u64)), v1072, splat(0u32 as u32));
						v1188 = lda_u32(v1075, v1072);
						v1189 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v1072, v97, v1188);
						sta_u32(add64(v1189, splat64(456u64 as u64)), v1072, splat(0u32 as u32));
						v1192 = lda_u32(v1075, v1072);
						v1193 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v1072, v97, v1192);
						sta_u32(add64(v1193, splat64(460u64 as u64)), v1072, splat(0u32 as u32));
						v1196 = lda_u32(v1075, v1072);
						v1197 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v1072, v97, v1196);
						sta_u32(add64(v1197, splat64(464u64 as u64)), v1072, splat(0u32 as u32));
						v1200 = lda_u32(v1075, v1072);
						v1201 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v1072, v97, v1200);
						sta_u32(add64(v1201, splat64(468u64 as u64)), v1072, splat(0u32 as u32));
						v1204 = lda_u32(v1075, v1072);
						v1205 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v1072, v97, v1204);
						v1206 = (((v97 as u64)) as *const u64).read_unaligned();
						v1207 = lda_u32(v1075, v1072);
						v1208 = i1989f9e95840fcda(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v1072, v1206, v1207);
						v1210 = lda_u64(add64(v1208, splat64(24u64 as u64)), v1072);
						v1211 = (l64(v1205)[first(&v1072)] as u64);
						v1212 = (l64(v1210)[first(&v1072)] as u64);
						id003b536ab6149f8(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v1072, v1211, v1212);
						break 'b30;
					} else {
						break 'b30;
					}
				}
				'b33: {
					v1216 = lda_u32(v171, v168);
					v1220 = cne_r(and_r(R(core::array::from_fn(|r| vshlq_u32(v1216.0[r], vdupq_n_s32(-(((7u32 as u32) % 32) as i32))))), splat(1u32 as u32)), R([vdupq_n_u32(0); 1]));
					v1221 = and_r(v168, v1220);
					v1222 = any(&v1221);
					if v1222 {
						v1224 = add64(v120, splat64(44u64 as u64));
						v1225 = lda_u32(v1224, v1221);
						v1226 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v1221, v97, v1225);
						sta_u32(add64(v1226, splat64(344u64 as u64)), v1221, splat(2u32 as u32));
						v1229 = lda_u32(v1224, v1221);
						v1230 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v1221, v97, v1229);
						sta_u32(add64(v1230, splat64(348u64 as u64)), v1221, splat(0u32 as u32));
						v1233 = lda_u32(v1224, v1221);
						v1234 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v1221, v97, v1233);
						sta_u32(add64(v1234, splat64(352u64 as u64)), v1221, splat(0u32 as u32));
						v1237 = lda_u32(v1224, v1221);
						v1238 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v1221, v97, v1237);
						sta_u32(add64(v1238, splat64(356u64 as u64)), v1221, splat(0u32 as u32));
						v1241 = lda_u32(v1224, v1221);
						v1242 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v1221, v97, v1241);
						sta_u32(add64(v1242, splat64(360u64 as u64)), v1221, splat(0u32 as u32));
						v1245 = lda_u32(v1224, v1221);
						v1246 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v1221, v97, v1245);
						sta_u32(add64(v1246, splat64(364u64 as u64)), v1221, splat(0u32 as u32));
						v1249 = lda_u32(v1224, v1221);
						v1250 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v1221, v97, v1249);
						sta_u32(add64(v1250, splat64(368u64 as u64)), v1221, splat(0u32 as u32));
						v1253 = lda_u32(v1224, v1221);
						v1254 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v1221, v97, v1253);
						sta_u32(add64(v1254, splat64(372u64 as u64)), v1221, splat(0u32 as u32));
						v1257 = lda_u32(v1224, v1221);
						v1258 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v1221, v97, v1257);
						sta_u32(add64(v1258, splat64(376u64 as u64)), v1221, splat(0u32 as u32));
						v1261 = lda_u32(v1224, v1221);
						v1262 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v1221, v97, v1261);
						sta_u32(add64(v1262, splat64(380u64 as u64)), v1221, splat(0u32 as u32));
						v1265 = lda_u32(v1224, v1221);
						v1266 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v1221, v97, v1265);
						sta_u32(add64(v1266, splat64(384u64 as u64)), v1221, splat(0u32 as u32));
						v1269 = lda_u32(v1224, v1221);
						v1270 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v1221, v97, v1269);
						sta_u32(add64(v1270, splat64(388u64 as u64)), v1221, splat(0u32 as u32));
						v1273 = lda_u32(v1224, v1221);
						v1274 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v1221, v97, v1273);
						sta_u32(add64(v1274, splat64(392u64 as u64)), v1221, splat(256u32 as u32));
						v1277 = lda_u32(v1224, v1221);
						v1278 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v1221, v97, v1277);
						sta_u32(add64(v1278, splat64(396u64 as u64)), v1221, splat(0u32 as u32));
						v1281 = lda_u32(v1224, v1221);
						v1282 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v1221, v97, v1281);
						sta_u32(add64(v1282, splat64(400u64 as u64)), v1221, splat(0u32 as u32));
						v1285 = lda_u32(v1224, v1221);
						v1286 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v1221, v97, v1285);
						sta_u32(add64(v1286, splat64(404u64 as u64)), v1221, splat(0u32 as u32));
						v1289 = lda_u32(v1224, v1221);
						v1290 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v1221, v97, v1289);
						sta_u32(add64(v1290, splat64(408u64 as u64)), v1221, splat(0u32 as u32));
						v1293 = lda_u32(v1224, v1221);
						v1294 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v1221, v97, v1293);
						sta_u32(add64(v1294, splat64(412u64 as u64)), v1221, splat(0u32 as u32));
						v1297 = lda_u32(v1224, v1221);
						v1298 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v1221, v97, v1297);
						sta_u32(add64(v1298, splat64(416u64 as u64)), v1221, splat(0u32 as u32));
						v1301 = lda_u32(v1224, v1221);
						v1302 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v1221, v97, v1301);
						sta_u32(add64(v1302, splat64(420u64 as u64)), v1221, splat(0u32 as u32));
						v1305 = lda_u32(v1224, v1221);
						v1306 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v1221, v97, v1305);
						sta_u32(add64(v1306, splat64(424u64 as u64)), v1221, splat(0u32 as u32));
						v1309 = lda_u32(v1224, v1221);
						v1310 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v1221, v97, v1309);
						sta_u32(add64(v1310, splat64(428u64 as u64)), v1221, splat(0u32 as u32));
						v1313 = lda_u32(v1224, v1221);
						v1314 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v1221, v97, v1313);
						sta_u32(add64(v1314, splat64(432u64 as u64)), v1221, splat(0u32 as u32));
						v1317 = lda_u32(v1224, v1221);
						v1318 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v1221, v97, v1317);
						sta_u32(add64(v1318, splat64(436u64 as u64)), v1221, splat(0u32 as u32));
						v1321 = lda_u32(v1224, v1221);
						v1322 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v1221, v97, v1321);
						sta_u32(add64(v1322, splat64(440u64 as u64)), v1221, splat(0u32 as u32));
						v1325 = lda_u32(v1224, v1221);
						v1326 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v1221, v97, v1325);
						sta_u32(add64(v1326, splat64(444u64 as u64)), v1221, splat(0u32 as u32));
						v1329 = lda_u32(v1224, v1221);
						v1330 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v1221, v97, v1329);
						sta_u32(add64(v1330, splat64(448u64 as u64)), v1221, splat(0u32 as u32));
						v1333 = lda_u32(v1224, v1221);
						v1334 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v1221, v97, v1333);
						sta_u32(add64(v1334, splat64(452u64 as u64)), v1221, splat(0u32 as u32));
						v1337 = lda_u32(v1224, v1221);
						v1338 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v1221, v97, v1337);
						sta_u32(add64(v1338, splat64(456u64 as u64)), v1221, splat(0u32 as u32));
						v1341 = lda_u32(v1224, v1221);
						v1342 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v1221, v97, v1341);
						sta_u32(add64(v1342, splat64(460u64 as u64)), v1221, splat(0u32 as u32));
						v1345 = lda_u32(v1224, v1221);
						v1346 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v1221, v97, v1345);
						sta_u32(add64(v1346, splat64(464u64 as u64)), v1221, splat(0u32 as u32));
						v1349 = lda_u32(v1224, v1221);
						v1350 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v1221, v97, v1349);
						sta_u32(add64(v1350, splat64(468u64 as u64)), v1221, splat(0u32 as u32));
						v1353 = lda_u32(v1224, v1221);
						v1354 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v1221, v97, v1353);
						v1355 = (((v97 as u64)) as *const u64).read_unaligned();
						v1356 = lda_u32(v1224, v1221);
						v1357 = i1989f9e95840fcda(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v1221, v1355, v1356);
						v1359 = lda_u64(add64(v1357, splat64(24u64 as u64)), v1221);
						v1360 = (l64(v1354)[first(&v1221)] as u64);
						v1361 = (l64(v1359)[first(&v1221)] as u64);
						id003b536ab6149f8(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v1221, v1360, v1361);
						break 'b33;
					} else {
						break 'b33;
					}
				}
				v1365 = lda_u32(v171, v168);
				v1369 = cne_r(and_r(R(core::array::from_fn(|r| vshlq_u32(v1365.0[r], vdupq_n_s32(-(((8u32 as u32) % 32) as i32))))), splat(1u32 as u32)), R([vdupq_n_u32(0); 1]));
				v1370 = and_r(v168, v1369);
				v1371 = any(&v1370);
				if v1371 {
					v1373 = add64(v120, splat64(48u64 as u64));
					v1374 = lda_u32(v1373, v1370);
					v1375 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v1370, v97, v1374);
					sta_u32(add64(v1375, splat64(344u64 as u64)), v1370, splat(6u32 as u32));
					v1378 = lda_u32(v1373, v1370);
					v1379 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v1370, v97, v1378);
					sta_u32(add64(v1379, splat64(348u64 as u64)), v1370, splat(0u32 as u32));
					v1382 = lda_u32(v1373, v1370);
					v1383 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v1370, v97, v1382);
					sta_u32(add64(v1383, splat64(352u64 as u64)), v1370, splat(0u32 as u32));
					v1386 = lda_u32(v1373, v1370);
					v1387 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v1370, v97, v1386);
					sta_u32(add64(v1387, splat64(356u64 as u64)), v1370, splat(0u32 as u32));
					v1390 = lda_u32(v1373, v1370);
					v1391 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v1370, v97, v1390);
					sta_u32(add64(v1391, splat64(360u64 as u64)), v1370, splat(0u32 as u32));
					v1394 = lda_u32(v1373, v1370);
					v1395 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v1370, v97, v1394);
					sta_u32(add64(v1395, splat64(364u64 as u64)), v1370, splat(0u32 as u32));
					v1398 = lda_u32(v1373, v1370);
					v1399 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v1370, v97, v1398);
					sta_u32(add64(v1399, splat64(368u64 as u64)), v1370, splat(0u32 as u32));
					v1402 = lda_u32(v1373, v1370);
					v1403 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v1370, v97, v1402);
					sta_u32(add64(v1403, splat64(372u64 as u64)), v1370, splat(0u32 as u32));
					v1406 = lda_u32(v1373, v1370);
					v1407 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v1370, v97, v1406);
					sta_u32(add64(v1407, splat64(376u64 as u64)), v1370, splat(0u32 as u32));
					v1410 = lda_u32(v1373, v1370);
					v1411 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v1370, v97, v1410);
					sta_u32(add64(v1411, splat64(380u64 as u64)), v1370, splat(0u32 as u32));
					v1414 = lda_u32(v1373, v1370);
					v1415 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v1370, v97, v1414);
					sta_u32(add64(v1415, splat64(384u64 as u64)), v1370, splat(0u32 as u32));
					v1418 = lda_u32(v1373, v1370);
					v1419 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v1370, v97, v1418);
					sta_u32(add64(v1419, splat64(388u64 as u64)), v1370, splat(0u32 as u32));
					v1422 = lda_u32(v1373, v1370);
					v1423 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v1370, v97, v1422);
					sta_u32(add64(v1423, splat64(392u64 as u64)), v1370, splat(50462976u32 as u32));
					v1426 = lda_u32(v1373, v1370);
					v1427 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v1370, v97, v1426);
					sta_u32(add64(v1427, splat64(396u64 as u64)), v1370, splat(1284u32 as u32));
					v1430 = lda_u32(v1373, v1370);
					v1431 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v1370, v97, v1430);
					sta_u32(add64(v1431, splat64(400u64 as u64)), v1370, splat(0u32 as u32));
					v1434 = lda_u32(v1373, v1370);
					v1435 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v1370, v97, v1434);
					sta_u32(add64(v1435, splat64(404u64 as u64)), v1370, splat(0u32 as u32));
					v1438 = lda_u32(v1373, v1370);
					v1439 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v1370, v97, v1438);
					sta_u32(add64(v1439, splat64(408u64 as u64)), v1370, splat(0u32 as u32));
					v1442 = lda_u32(v1373, v1370);
					v1443 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v1370, v97, v1442);
					sta_u32(add64(v1443, splat64(412u64 as u64)), v1370, splat(0u32 as u32));
					v1446 = lda_u32(v1373, v1370);
					v1447 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v1370, v97, v1446);
					sta_u32(add64(v1447, splat64(416u64 as u64)), v1370, splat(0u32 as u32));
					v1450 = lda_u32(v1373, v1370);
					v1451 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v1370, v97, v1450);
					sta_u32(add64(v1451, splat64(420u64 as u64)), v1370, splat(0u32 as u32));
					v1454 = lda_u32(v1373, v1370);
					v1455 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v1370, v97, v1454);
					sta_u32(add64(v1455, splat64(424u64 as u64)), v1370, splat(0u32 as u32));
					v1458 = lda_u32(v1373, v1370);
					v1459 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v1370, v97, v1458);
					sta_u32(add64(v1459, splat64(428u64 as u64)), v1370, splat(0u32 as u32));
					v1462 = lda_u32(v1373, v1370);
					v1463 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v1370, v97, v1462);
					sta_u32(add64(v1463, splat64(432u64 as u64)), v1370, splat(0u32 as u32));
					v1466 = lda_u32(v1373, v1370);
					v1467 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v1370, v97, v1466);
					sta_u32(add64(v1467, splat64(436u64 as u64)), v1370, splat(0u32 as u32));
					v1470 = lda_u32(v1373, v1370);
					v1471 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v1370, v97, v1470);
					sta_u32(add64(v1471, splat64(440u64 as u64)), v1370, splat(0u32 as u32));
					v1474 = lda_u32(v1373, v1370);
					v1475 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v1370, v97, v1474);
					sta_u32(add64(v1475, splat64(444u64 as u64)), v1370, splat(0u32 as u32));
					v1478 = lda_u32(v1373, v1370);
					v1479 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v1370, v97, v1478);
					sta_u32(add64(v1479, splat64(448u64 as u64)), v1370, splat(0u32 as u32));
					v1482 = lda_u32(v1373, v1370);
					v1483 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v1370, v97, v1482);
					sta_u32(add64(v1483, splat64(452u64 as u64)), v1370, splat(0u32 as u32));
					v1486 = lda_u32(v1373, v1370);
					v1487 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v1370, v97, v1486);
					sta_u32(add64(v1487, splat64(456u64 as u64)), v1370, splat(0u32 as u32));
					v1490 = lda_u32(v1373, v1370);
					v1491 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v1370, v97, v1490);
					sta_u32(add64(v1491, splat64(460u64 as u64)), v1370, splat(0u32 as u32));
					v1494 = lda_u32(v1373, v1370);
					v1495 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v1370, v97, v1494);
					sta_u32(add64(v1495, splat64(464u64 as u64)), v1370, splat(0u32 as u32));
					v1498 = lda_u32(v1373, v1370);
					v1499 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v1370, v97, v1498);
					sta_u32(add64(v1499, splat64(468u64 as u64)), v1370, splat(0u32 as u32));
					v1502 = lda_u32(v1373, v1370);
					v1503 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v1370, v97, v1502);
					v1504 = (((v97 as u64)) as *const u64).read_unaligned();
					v1505 = lda_u32(v1373, v1370);
					v1506 = i1989f9e95840fcda(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v1370, v1504, v1505);
					v1508 = lda_u64(add64(v1506, splat64(24u64 as u64)), v1370);
					v1509 = (l64(v1503)[first(&v1370)] as u64);
					v1510 = (l64(v1508)[first(&v1370)] as u64);
					id003b536ab6149f8(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v1370, v1509, v1510);
					return ;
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
		i470c1fb06fc340a8(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v41, a0, a1, a2, v91, a4, a5, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26, a27, a28);
		return ;
	}
}

/// `kept_of`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i37e2d966c7251250(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u32, a3: u32, a4: R<2>, a5: i32, a6: u64, a7: u32, a8: u64, a9: u32, a10: u32) -> R<1> {
	let mut v2: R<1>;
	let mut v22: u32;
	let mut v23: R<2>;
	let mut v24: R<2>;
	let mut v26: R<2>;
	let mut v29: R<1>;
	let mut v31: R<1>;
	let mut v32: R<1>;
	let mut v33: R<1>;
	let mut v34: bool;
	let mut v39: R<1>;
	let mut v40: R<1>;
	let mut v41: bool;
	let mut v36: R<1>;
	let mut v44: R<1>;
	let mut v46: R<1>;
	let mut v47: R<1>;
	let mut v48: R<1>;
	let mut v49: bool;
	let mut v55: R<1>;
	let mut v105: R<1>;
	let mut v106: R<1>;
	let mut v61: u32;
	let mut v66: R<1>;
	let mut v68: u64;
	let mut v69: R<1>;
	let mut v62: R<1>;
	let mut v63: R<2>;
	let mut v96: R<1>;
	let mut v103: R<1>;
	let mut v82: u32;
	v2 = k;
	v22 = (((a1.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
	v23 = fla(cx.fp as u64 + 8192, 368);
	v24 = fla(cx.fp as u64 + 19968, 368);
	i21044f4f82631d4c(Cx { fp: cx.fp.wrapping_add(33280), ..cx }, v2, a0, v22, a2, a4);
	v26 = fla(cx.fp as u64 + 63488, 368);
	cpy(at((cx.fp as u64 + 19968), iota(0), 368), at((cx.fp as u64 + 63488), iota(0), 368), &v2, 368);
	cpy(at((cx.fp as u64 + 8192), iota(0), 368), at((cx.fp as u64 + 19968), iota(0), 368), &v2, 368);
	v29 = i25140296dd4d1bb7(Cx { fp: cx.fp.wrapping_add(33280), ..cx }, v2, v23);
	(v31, v32, v33) = (v2, v29, splat(0u32 as u32));
	'l1: loop {
		'b6: {
			v34 = any(&v31);
			if v34 {
				v39 = cne_r(v32, splat(4294967295u32 as u32));
				v40 = and_r(v31, v39);
				v41 = any(&v40);
				if v41 {
					'b11: {
						v44 = if9d40ef1154e0f22(Cx { fp: cx.fp.wrapping_add(33280), ..cx }, v40, a0, a1, v32);
						v46 = ceq_r(v44, R([vdupq_n_u32(0); 1]));
						v47 = and_r(v40, v46);
						v48 = bic_r(v40, v47);
						v49 = any(&v48);
						if v49 {
							'b14: {
								if ((a6 != 0u64)) {
									'b19: {
										if v49 {
											if ((0u32 < a3)) {
												v61 = 0u32;
												'l22: loop {
													v62 = add_r(splat(a7 as u32), v33);
													v63 = i96a66d48a6483cc4(Cx { fp: cx.fp.wrapping_add(33280), ..cx }, v48, a0, v22, v32, v61);
													ib98a20b211bd23a6(Cx { fp: cx.fp.wrapping_add(33280), ..cx }, v48, splat64(a6 as u64), v62, splat(v61 as u32), v63);
													if v49 {
														v82 = v61.wrapping_add(1u32);
														if v49 {
															if ((v82 < a3)) {
																v61 = v82;
																continue 'l22;
															} else {
																break 'b19;
															}
														} else {
															break 'b19;
														}
													} else {
														break 'b19;
													}
												}
											} else {
												break 'b19;
											}
										} else {
											break 'b19;
										}
									}
									v66 = add_r(splat(a7 as u32), v33);
									v68 = (((a6.wrapping_add(600u64) as u64)) as *const u64).read_unaligned();
									v69 = mul_r(splat(4u32 as u32), v66);
									{ let i = words1(v69); stj_u32(v48, splat(a5 as u32), |j| ((0u64.wrapping_add((v68 as u64)).wrapping_add((a6 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
									i7db29b13d53db118(Cx { fp: cx.fp.wrapping_add(34816), ..cx }, v48, splat64(a6 as u64), v66, splat(a5 as u32));
									break 'b14;
								} else {
									break 'b14;
								}
							}
							'b25: {
								if ((a8 != 0u64)) {
									if ((((a5 as u32)) == a10)) {
										v96 = add_r(splat(336u32 as u32), mul_r(splat(8u32 as u32), add_r(splat(a9 as u32), v33)));
										{ let i = words1(v96); stj_u64(v48, a4, |j| ((0u64.wrapping_add((a8 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
										break 'b25;
									} else {
										break 'b25;
									}
								} else {
									break 'b25;
								}
							}
							v103 = bsl_r(v48, add_r(v33, splat(1u32 as u32)), v33);
							v55 = v103;
							break 'b11;
						} else {
							v55 = v33;
							break 'b11;
						}
					}
					if v41 {
						v105 = i25140296dd4d1bb7(Cx { fp: cx.fp.wrapping_add(33280), ..cx }, v40, v23);
						v106 = bsl_r(v40, v105, v32);
						(v31, v32, v33) = (v40, v106, v55);
						continue 'l1;
					} else {
						v36 = v55;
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

/// `state_get`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i3804ebe29818d823(cx: Cx, k: R<1>, a0: u64, a1: R<1>, a2: R<1>, a3: R<1>) -> R<2> {
	let mut v0: R<1>;
	let mut v5: R<1>;
	let mut v6: R<2>;
	let mut v8: R<2>;
	let mut v10: R<2>;
	v0 = k;
	v5 = i63603a72d6505629(Cx { fp: cx.fp.wrapping_add(9728), ..cx }, v0, a0, a1, a2);
	v6 = fla(cx.fp as u64 + 6400, 80);
	i0e43eaaa788dc3e8(Cx { fp: cx.fp.wrapping_add(9728), ..cx }, v0, a0, v5);
	v8 = fla(cx.fp as u64 + 18432, 80);
	cpy(at((cx.fp as u64 + 6400), iota(0), 80), at((cx.fp as u64 + 18432), iota(0), 80), &v0, 80);
	v10 = i26e8886a50b116fe(Cx { fp: cx.fp.wrapping_add(9728), ..cx }, v0, v6, a2, a3);
	return v10;
}

/// `order_seal_items_inner`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i3805889949f1ff88(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<1>) {
	let mut v6: R<1>;
	let mut v37: u32;
	let mut v44: bool;
	let mut v45: u32;
	let mut v47: u32;
	let mut v49: u32;
	let mut v51: u32;
	let mut v52: u64;
	let mut v53: u64;
	let mut v55: u64;
	let mut v59: R<1>;
	let mut v60: R<1>;
	let mut v61: R<1>;
	let mut v62: bool;
	let mut v67: R<2>;
	let mut v69: R<2>;
	let mut v71: R<1>;
	let mut v72: R<1>;
	let mut v73: bool;
	let mut v85: u32;
	let mut v86: R<1>;
	let mut v87: R<1>;
	let mut v93: u64;
	let mut v94: u64;
	let mut v95: u64;
	let mut v100: u32;
	let mut v101: bool;
	let mut v111: u32;
	let mut v112: bool;
	let mut v115: R<1>;
	let mut v116: R<1>;
	let mut v127: R<1>;
	let mut v123: u32;
	let mut v125: R<1>;
	let mut v117: R<1>;
	let mut v118: R<1>;
	let mut v119: bool;
	let mut v128: R<1>;
	let mut v130: R<1>;
	let mut v135: u64;
	let mut v136: u32;
	let mut v141: R<1>;
	let mut v146: u64;
	let mut v150: R<1>;
	let mut v151: R<1>;
	let mut v154: R<1>;
	let mut v155: R<1>;
	let mut v156: u32;
	let mut v159: u32;
	v6 = k;
	v37 = 0u32;
	v44 = false;
	v45 = (((a3 as u64)) as *const u32).read_unaligned();
	v47 = (((a3.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	v49 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v51 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v52 = (cx.fp as u64 + 7680);
	v53 = (cx.fp as u64 + 13312);
	if23a25e12a490af9(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v6, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v55 = (cx.fp as u64 + 37376);
	{ let f = [(v55 as u64); 8]; core::ptr::copy(f[first(&v6)] as *const u8, (v53 as u64) as *mut u8, 176); }
	{ let f = [(v53 as u64); 8]; core::ptr::copy(f[first(&v6)] as *const u8, (v52 as u64) as *mut u8, 176); }
	v59 = cne_r(a27, splat(0u32 as u32));
	v60 = and_r(v6, v59);
	v61 = bic_r(v6, v60);
	v62 = any(&v61);
	if v62 {
		'b7: {
			if ((v45 == 0u32)) {
				v67 = fla(cx.fp as u64 + 20480, 176);
				cpy(at((cx.fp as u64 + 20480), iota(0), 176), [(v52 as u64); 8], &v61, 176);
				v69 = i12a34647b03590e1(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v61, v67);
				v71 = ne64(v69, splat64(0u64 as u64));
				v72 = and_r(v61, v71);
				v73 = any(&v72);
				if v73 {
					sta_u32(add64(v69, splat64(0u64 as u64)), v72, splat(0u32 as u32));
					sta_u32(add64(v69, splat64(4u64 as u64)), v72, splat(0u32 as u32));
					sta_u32(add64(v69, splat64(8u64 as u64)), v72, splat(0u32 as u32));
					break 'b7;
				} else {
					break 'b7;
				}
			} else {
				break 'b7;
			}
		}
		'b12: {
			if v62 {
				if ((0u32 < v47)) {
					(v85, v86, v87) = (0u32, splat(if v44 { u32::MAX } else { 0 }), splat(v37 as u32));
					'l13: loop {
						'b18: {
							v93 = ((v85.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
							v94 = a4.wrapping_add(v93);
							v95 = a5.wrapping_add(v93);
							v100 = (((v94.wrapping_add((((32u32.wrapping_add(v45) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
							v101 = (v100 != 0u32);
							if v101 {
								'b19: {
									v111 = (((v95.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
									v112 = (v111 != 0u32);
									if v112 {
										v127 = splat(if v112 { u32::MAX } else { 0 });
										break 'b19;
									} else {
										v123 = (((v95.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
										v125 = bsl_r(v61, splat(if ((v123 != 0u32)) { u32::MAX } else { 0 }), splat(if v112 { u32::MAX } else { 0 }));
										v127 = v125;
										break 'b19;
									}
								}
								v128 = bsl_r(v61, v127, v86);
								v130 = bsl_r(v61, ceq_r(v128, R([vdupq_n_u32(0); 1])), splat(if v101 { u32::MAX } else { 0 }));
								(v115, v116) = (v130, v128);
								break 'b18;
							} else {
								(v115, v116) = (splat(if v101 { u32::MAX } else { 0 }), v86);
								break 'b18;
							}
						}
						'b22: {
							v117 = v115;
							v118 = and_r(v61, v117);
							v119 = any(&v118);
							if v119 {
								v135 = v94.wrapping_add((((160u32.wrapping_add(v45) as u64)).wrapping_mul(4u64)));
								v136 = (((v135 as u64)) as *const u32).read_unaligned();
								(((v135 as u64)) as *mut u32).write_unaligned(v136.wrapping_add(1u32));
								break 'b22;
							} else {
								break 'b22;
							}
						}
						'b25: {
							v141 = bic_r(v61, v117);
							if v119 {
								v146 = a1.wrapping_add((((v85.wrapping_mul(v49) as u64)).wrapping_mul(4u64)));
								v150 = ia30761fdbb4f36ca(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v118, v52, v146, a2.wrapping_add(((v85.wrapping_mul(v51) as u64))), a3, v94, v95);
								v151 = bsl_r(v118, v150, v87);
								v154 = v151;
								break 'b25;
							} else {
								v154 = v87;
								break 'b25;
							}
						}
						v155 = bsl_r(v141, splat(0u32 as u32), v154);
						v156 = (words1(v155)[first(&v61)] as u32);
						iff045e865c06f23c(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v61, v94, a3, v156);
						if v62 {
							v159 = v85.wrapping_add(1u32);
							if v62 {
								if ((v159 < v47)) {
									(v85, v86, v87) = (v159, v116, v155);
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
		i50b85ae37046307f(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v61, a5, a3);
		return ;
	} else {
		return ;
	}
}

/// `atoms_place`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i3854d65e70047397(cx: Cx, k: R<1>, a0: R<2>, a1: u32, a2: u64) {
	let mut v3: R<1>;
	let mut v14: u64;
	let mut v16: R<1>;
	let mut v17: R<1>;
	let mut v18: bool;
	let mut v20: R<2>;
	let mut v21: R<1>;
	let mut v22: R<1>;
	let mut v25: R<1>;
	let mut v26: R<2>;
	let mut v29: R<1>;
	let mut v32: R<1>;
	let mut v33: R<2>;
	let mut v34: R<1>;
	let mut v38: R<1>;
	let mut v40: R<1>;
	let mut v44: R<1>;
	let mut v45: R<1>;
	let mut v46: bool;
	let mut v63: R<2>;
	let mut v68: R<1>;
	let mut v70: R<1>;
	let mut v71: R<1>;
	let mut v72: bool;
	let mut v77: R<1>;
	let mut v48: R<2>;
	let mut v50: R<1>;
	let mut v53: R<2>;
	let mut v57: R<2>;
	let mut v59: R<2>;
	v3 = k;
	v14 = (l64(a0)[first(&v3)] as u64);
	v16 = eq64(a0, splat64(v14 as u64));
	v17 = bic_r(v3, v16);
	v18 = any(&v17);
	if v18 {
		v20 = add64(a0, splat64(8u64 as u64));
		v21 = lda_u32(v20, v3);
		v22 = add_r(v21, splat(80u32 as u32));
		v25 = and_r(v22, splat(((!7u32)) as u32));
		v26 = lda_u64(a0, v3);
		v29 = lda_u32(add64(v26, cat_w(v22, R([vdupq_n_u32(0); 1]))), v3);
		v32 = add_r(v25, mul_r(v29, splat((8i64 as i32) as u32)));
		v33 = lda_u64(a0, v3);
		v34 = lda_u32(v20, v3);
		v38 = lda_u32(add64(v33, cat_w(add_r(v34, splat(48u32 as u32)), R([vdupq_n_u32(0); 1]))), v3);
		v40 = and_r(splat(((a2 as u32)) as u32), v38);
		(v44, v45) = (v3, v40);
		'l3: loop {
			'b8: {
				v46 = any(&v44);
				if v46 {
					v63 = lda_u64(a0, v44);
					v68 = lda_u32(add64(v63, cat_w(add_r(v32, mul_r(splat(8u32 as u32), v45)), R([vdupq_n_u32(0); 1]))), v44);
					v70 = cne_r(v68, splat(0u32 as u32));
					v71 = and_r(v44, v70);
					v72 = any(&v71);
					if v72 {
						v77 = bsl_r(v71, and_r(add_r(v45, splat(1u32 as u32)), v38), v45);
						(v44, v45) = (v71, v77);
						continue 'l3;
					} else {
						break 'b8;
					}
				} else {
					break 'b8;
				}
			}
			v48 = lda_u64(a0, v3);
			v50 = add_r(v32, mul_r(splat(8u32 as u32), v45));
			v53 = add64(v48, cat_w(add_r(v50, splat(4u32 as u32)), R([vdupq_n_u32(0); 1])));
			sta_u32(v53, v3, splat(((a2.wrapping_shr(32u64 as u32) as u32)) as u32));
			v57 = lda_u64(a0, v3);
			v59 = add64(v57, cat_w(v50, R([vdupq_n_u32(0); 1])));
			sta_u32(v59, v3, splat(a1.wrapping_add(1u32) as u32));
			return ;
		}
	} else {
		i7e7b7de815b010fd(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v3, v14, a1, a2);
		return ;
	}
}

/// `delta_batch_in_inner`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i385786506e80a326(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: R<1>) {
	let mut v6: R<1>;
	let mut v20: u32;
	let mut v21: u32;
	let mut v23: u32;
	let mut v25: u32;
	let mut v27: R<1>;
	let mut v28: R<1>;
	let mut v29: R<1>;
	let mut v30: bool;
	let mut v33: u32;
	let mut v34: bool;
	let mut v43: u64;
	let mut v44: u32;
	let mut v49: u32;
	let mut v56: u64;
	let mut v69: u32;
	let mut v76: u32;
	let mut v105: u32;
	let mut v88: u64;
	let mut v93: u32;
	let mut v97: u32;
	v6 = k;
	v20 = (((a0.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	v21 = (((a0 as u64)) as *const u32).read_unaligned();
	v23 = (((a0.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
	v25 = (((a0.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v27 = cne_r(a3, splat(0u32 as u32));
	v28 = and_r(v6, v27);
	v29 = bic_r(v6, v28);
	v30 = any(&v29);
	if v30 {
		'b5: {
			v33 = (((a2.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
			v34 = (v33 != 0u32);
			if v34 {
				(((a2.wrapping_add((((8u32.wrapping_add(v20) as u64)).wrapping_mul(4u64))) as u64)) as *mut u32).write_unaligned(1u32);
				break 'b5;
			} else {
				v43 = a2.wrapping_add(8u64);
				v44 = (((v43 as u64)) as *const u32).read_unaligned();
				(((v43 as u64)) as *mut u32).write_unaligned(v44.wrapping_add(1u32));
				break 'b5;
			}
		}
		if v30 {
			if ((0u32 < v21)) {
				v49 = 0u32;
				'l10: loop {
					'b13: {
						v56 = a1.wrapping_add((((v49.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64)));
						if v34 {
							(((v56.wrapping_add(364u64) as u64)) as *mut u32).write_unaligned(1u32);
							break 'b13;
						} else {
							break 'b13;
						}
					}
					'b18: {
						if v30 {
							if ((0u32 < v23)) {
								v69 = 0u32;
								'l19: loop {
									'b26: {
										v76 = (((a2.wrapping_add((((v25.wrapping_add(v49.wrapping_mul(v23)).wrapping_add(v69) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
										if ((v76 != 4294967295u32)) {
											v88 = v56.wrapping_add((((60u32.wrapping_add(v69) as u64)).wrapping_mul(4u64)));
											v93 = (((a2.wrapping_add((((72u32.wrapping_add(v76) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
											(((v88 as u64)) as *mut u32).write_unaligned(v93);
											break 'b26;
										} else {
											break 'b26;
										}
									}
									if v30 {
										v97 = v69.wrapping_add(1u32);
										if v30 {
											if ((v97 < v23)) {
												v69 = v97;
												continue 'l19;
											} else {
												break 'b18;
											}
										} else {
											break 'b18;
										}
									} else {
										break 'b18;
									}
								}
							} else {
								break 'b18;
							}
						} else {
							break 'b18;
						}
					}
					if v30 {
						v105 = v49.wrapping_add(1u32);
						if v30 {
							if ((v105 < v21)) {
								v49 = v105;
								continue 'l10;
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
}

/// `delta_batch_in`'s chunk of every lane.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i38799e6de8c5698a(cx: Cx) {
	let mut v1: R<1>;
	let mut v2: u64;
	let mut v3: u64;
	let mut v4: u64;
	let mut v5: u64;
	let mut v6: u32;
	let mut v12: u32;
	let mut v16: u32;
	let mut v21: u32;
	let mut v26: u32;
	let mut v40: R<1>;
	let mut v30: u32;
	let mut v35: u32;
	'b5: {
		v1 = R([vdupq_n_u32(u32::MAX); 1]);
		v2 = (*cx.argv.add(0) as u64);
		v3 = (*cx.argv.add(1) as *const u64).read_unaligned();
		v4 = (*cx.argv.add(2) as *const u64).read_unaligned();
		v5 = (*cx.argv.add(3) as *const u64).read_unaligned();
		v6 = (*cx.argv.add(4) as *const u32).read_unaligned();
		if ((v5 != 0)) {
			v12 = (if (0u32 as usize) < 3 { cx.l.group[(0u32 as usize)] } else { 0 }) as u32;
			v16 = (((v5.wrapping_add((((v6 as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			if ((v12 >= v16)) {
				return;
			} else {
				v21 = (if (1u32 as usize) < 3 { cx.l.group[(1u32 as usize)] } else { 0 }) as u32;
				v26 = (((v5.wrapping_add((((v6.wrapping_add(1u32) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
				if ((v21 >= v26)) {
					return;
				} else {
					v30 = (if (2u32 as usize) < 3 { cx.l.group[(2u32 as usize)] } else { 0 }) as u32;
					v35 = (((v5.wrapping_add((((v6.wrapping_add(2u32) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
					if ((v30 >= v35)) {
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
	v40 = iota(cx.lid0.wrapping_add(cx.l.group[0].wrapping_mul(cx.l.block[0])));
	i385786506e80a326(Cx { fp: cx.fp.wrapping_add(1536), ..cx }, v1, v2, v3, v4, v40);
	return;
}

