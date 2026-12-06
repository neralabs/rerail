//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, improper_ctypes_definitions, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use rerail_ukl_lanes::x86::avx2::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::x86::avx2_w8::*;
use super::shared::*;

/// `k0_pass_header_inner`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i8b86421d3da92a11(cx: &Cx, fp: *mut u8, k: R<1>, a27: u32, a28: R<1>) {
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
	let mut v41: R<1>;
	let mut v93: u32;
	let mut v95: u32;
	let mut v96: u32;
	let mut v97: u64;
	let mut v98: u64;
	let mut v100: u64;
	let mut v104: u64;
	let mut v105: u32;
	let mut v109: u32;
	let mut v113: u64;
	let mut v116: u64;
	let mut v122: u64;
	let mut v123: u64;
	let mut v124: u64;
	let mut v126: u32;
	let mut v127: bool;
	let mut v134: bool;
	let mut v131: u32;
	let mut v132: bool;
	let mut v139: R<1>;
	let mut v144: u32;
	let mut v146: R<1>;
	let mut v147: R<1>;
	let mut v148: R<1>;
	let mut v149: bool;
	let mut v151: u64;
	let mut v152: u32;
	let mut v158: u64;
	let mut v159: u32;
	let mut v160: u64;
	let mut v163: u32;
	let mut v164: u64;
	let mut v167: u32;
	let mut v168: u64;
	let mut v171: u32;
	let mut v172: u64;
	let mut v175: u32;
	let mut v176: u64;
	let mut v179: u32;
	let mut v180: u64;
	let mut v183: u32;
	let mut v184: u64;
	let mut v187: u32;
	let mut v188: u64;
	let mut v191: u32;
	let mut v192: u64;
	let mut v195: u32;
	let mut v196: u64;
	let mut v199: u32;
	let mut v200: u64;
	let mut v203: u32;
	let mut v204: u64;
	let mut v207: u32;
	let mut v208: u64;
	let mut v211: u32;
	let mut v212: u64;
	let mut v215: u32;
	let mut v216: u64;
	let mut v219: u32;
	let mut v220: u64;
	let mut v223: u32;
	let mut v224: u64;
	let mut v227: u32;
	let mut v228: u64;
	let mut v231: u32;
	let mut v232: u64;
	let mut v235: u32;
	let mut v236: u64;
	let mut v239: u32;
	let mut v240: u64;
	let mut v243: u32;
	let mut v244: u64;
	let mut v247: u32;
	let mut v248: u64;
	let mut v251: u32;
	let mut v252: u64;
	let mut v255: u32;
	let mut v256: u64;
	let mut v259: u32;
	let mut v260: u64;
	let mut v263: u32;
	let mut v264: u64;
	let mut v267: u32;
	let mut v268: u64;
	let mut v271: u32;
	let mut v272: u64;
	let mut v275: u32;
	let mut v276: u64;
	let mut v279: u32;
	let mut v280: u64;
	let mut v283: u32;
	let mut v284: u64;
	let mut v287: u32;
	let mut v288: u64;
	let mut v289: u32;
	let mut v290: u64;
	let mut v292: u64;
	let mut v296: u32;
	let mut v301: u64;
	let mut v302: u32;
	let mut v303: u64;
	let mut v306: u32;
	let mut v307: u64;
	let mut v310: u32;
	let mut v311: u64;
	let mut v314: u32;
	let mut v315: u64;
	let mut v318: u32;
	let mut v319: u64;
	let mut v322: u32;
	let mut v323: u64;
	let mut v326: u32;
	let mut v327: u64;
	let mut v330: u32;
	let mut v331: u64;
	let mut v334: u32;
	let mut v335: u64;
	let mut v338: u32;
	let mut v339: u64;
	let mut v342: u32;
	let mut v343: u64;
	let mut v346: u32;
	let mut v347: u64;
	let mut v350: u32;
	let mut v351: u64;
	let mut v354: u32;
	let mut v355: u64;
	let mut v358: u32;
	let mut v359: u64;
	let mut v362: u32;
	let mut v363: u64;
	let mut v366: u32;
	let mut v367: u64;
	let mut v370: u32;
	let mut v371: u64;
	let mut v374: u32;
	let mut v375: u64;
	let mut v378: u32;
	let mut v379: u64;
	let mut v382: u32;
	let mut v383: u64;
	let mut v386: u32;
	let mut v387: u64;
	let mut v390: u32;
	let mut v391: u64;
	let mut v394: u32;
	let mut v395: u64;
	let mut v398: u32;
	let mut v399: u64;
	let mut v402: u32;
	let mut v403: u64;
	let mut v406: u32;
	let mut v407: u64;
	let mut v410: u32;
	let mut v411: u64;
	let mut v414: u32;
	let mut v415: u64;
	let mut v418: u32;
	let mut v419: u64;
	let mut v422: u32;
	let mut v423: u64;
	let mut v426: u32;
	let mut v427: u64;
	let mut v430: u32;
	let mut v431: u64;
	let mut v432: u32;
	let mut v433: u64;
	let mut v435: u64;
	let mut v439: u32;
	let mut v444: u64;
	let mut v445: u32;
	let mut v446: u64;
	let mut v449: u32;
	let mut v450: u64;
	let mut v453: u32;
	let mut v454: u64;
	let mut v457: u32;
	let mut v458: u64;
	let mut v461: u32;
	let mut v462: u64;
	let mut v465: u32;
	let mut v466: u64;
	let mut v469: u32;
	let mut v470: u64;
	let mut v473: u32;
	let mut v474: u64;
	let mut v477: u32;
	let mut v478: u64;
	let mut v481: u32;
	let mut v482: u64;
	let mut v485: u32;
	let mut v486: u64;
	let mut v489: u32;
	let mut v490: u64;
	let mut v493: u32;
	let mut v494: u64;
	let mut v497: u32;
	let mut v498: u64;
	let mut v501: u32;
	let mut v502: u64;
	let mut v505: u32;
	let mut v506: u64;
	let mut v509: u32;
	let mut v510: u64;
	let mut v513: u32;
	let mut v514: u64;
	let mut v517: u32;
	let mut v518: u64;
	let mut v521: u32;
	let mut v522: u64;
	let mut v525: u32;
	let mut v526: u64;
	let mut v529: u32;
	let mut v530: u64;
	let mut v533: u32;
	let mut v534: u64;
	let mut v537: u32;
	let mut v538: u64;
	let mut v541: u32;
	let mut v542: u64;
	let mut v545: u32;
	let mut v546: u64;
	let mut v549: u32;
	let mut v550: u64;
	let mut v553: u32;
	let mut v554: u64;
	let mut v557: u32;
	let mut v558: u64;
	let mut v561: u32;
	let mut v562: u64;
	let mut v565: u32;
	let mut v566: u64;
	let mut v569: u32;
	let mut v570: u64;
	let mut v573: u32;
	let mut v574: u64;
	let mut v575: u32;
	let mut v576: u64;
	let mut v578: u64;
	let mut v582: u32;
	let mut v587: u64;
	let mut v588: u32;
	let mut v589: u64;
	let mut v592: u32;
	let mut v593: u64;
	let mut v596: u32;
	let mut v597: u64;
	let mut v600: u32;
	let mut v601: u64;
	let mut v604: u32;
	let mut v605: u64;
	let mut v608: u32;
	let mut v609: u64;
	let mut v612: u32;
	let mut v613: u64;
	let mut v616: u32;
	let mut v617: u64;
	let mut v620: u32;
	let mut v621: u64;
	let mut v624: u32;
	let mut v625: u64;
	let mut v628: u32;
	let mut v629: u64;
	let mut v632: u32;
	let mut v633: u64;
	let mut v636: u32;
	let mut v637: u64;
	let mut v640: u32;
	let mut v641: u64;
	let mut v644: u32;
	let mut v645: u64;
	let mut v648: u32;
	let mut v649: u64;
	let mut v652: u32;
	let mut v653: u64;
	let mut v656: u32;
	let mut v657: u64;
	let mut v660: u32;
	let mut v661: u64;
	let mut v664: u32;
	let mut v665: u64;
	let mut v668: u32;
	let mut v669: u64;
	let mut v672: u32;
	let mut v673: u64;
	let mut v676: u32;
	let mut v677: u64;
	let mut v680: u32;
	let mut v681: u64;
	let mut v684: u32;
	let mut v685: u64;
	let mut v688: u32;
	let mut v689: u64;
	let mut v692: u32;
	let mut v693: u64;
	let mut v696: u32;
	let mut v697: u64;
	let mut v700: u32;
	let mut v701: u64;
	let mut v704: u32;
	let mut v705: u64;
	let mut v708: u32;
	let mut v709: u64;
	let mut v712: u32;
	let mut v713: u64;
	let mut v716: u32;
	let mut v717: u64;
	let mut v718: u32;
	let mut v719: u64;
	let mut v721: u64;
	let mut v725: u32;
	let mut v730: u64;
	let mut v731: u32;
	let mut v732: u64;
	let mut v735: u32;
	let mut v736: u64;
	let mut v739: u32;
	let mut v740: u64;
	let mut v743: u32;
	let mut v744: u64;
	let mut v747: u32;
	let mut v748: u64;
	let mut v751: u32;
	let mut v752: u64;
	let mut v755: u32;
	let mut v756: u64;
	let mut v759: u32;
	let mut v760: u64;
	let mut v763: u32;
	let mut v764: u64;
	let mut v767: u32;
	let mut v768: u64;
	let mut v771: u32;
	let mut v772: u64;
	let mut v775: u32;
	let mut v776: u64;
	let mut v779: u32;
	let mut v780: u64;
	let mut v783: u32;
	let mut v784: u64;
	let mut v787: u32;
	let mut v788: u64;
	let mut v791: u32;
	let mut v792: u64;
	let mut v795: u32;
	let mut v796: u64;
	let mut v799: u32;
	let mut v800: u64;
	let mut v803: u32;
	let mut v804: u64;
	let mut v807: u32;
	let mut v808: u64;
	let mut v811: u32;
	let mut v812: u64;
	let mut v815: u32;
	let mut v816: u64;
	let mut v819: u32;
	let mut v820: u64;
	let mut v823: u32;
	let mut v824: u64;
	let mut v827: u32;
	let mut v828: u64;
	let mut v831: u32;
	let mut v832: u64;
	let mut v835: u32;
	let mut v836: u64;
	let mut v839: u32;
	let mut v840: u64;
	let mut v843: u32;
	let mut v844: u64;
	let mut v847: u32;
	let mut v848: u64;
	let mut v851: u32;
	let mut v852: u64;
	let mut v855: u32;
	let mut v856: u64;
	let mut v859: u32;
	let mut v860: u64;
	let mut v861: u32;
	let mut v862: u64;
	let mut v864: u64;
	let mut v868: u32;
	let mut v873: u64;
	let mut v874: u32;
	let mut v875: u64;
	let mut v878: u32;
	let mut v879: u64;
	let mut v882: u32;
	let mut v883: u64;
	let mut v886: u32;
	let mut v887: u64;
	let mut v890: u32;
	let mut v891: u64;
	let mut v894: u32;
	let mut v895: u64;
	let mut v898: u32;
	let mut v899: u64;
	let mut v902: u32;
	let mut v903: u64;
	let mut v906: u32;
	let mut v907: u64;
	let mut v910: u32;
	let mut v911: u64;
	let mut v914: u32;
	let mut v915: u64;
	let mut v918: u32;
	let mut v919: u64;
	let mut v922: u32;
	let mut v923: u64;
	let mut v926: u32;
	let mut v927: u64;
	let mut v930: u32;
	let mut v931: u64;
	let mut v934: u32;
	let mut v935: u64;
	let mut v938: u32;
	let mut v939: u64;
	let mut v942: u32;
	let mut v943: u64;
	let mut v946: u32;
	let mut v947: u64;
	let mut v950: u32;
	let mut v951: u64;
	let mut v954: u32;
	let mut v955: u64;
	let mut v958: u32;
	let mut v959: u64;
	let mut v962: u32;
	let mut v963: u64;
	let mut v966: u32;
	let mut v967: u64;
	let mut v970: u32;
	let mut v971: u64;
	let mut v974: u32;
	let mut v975: u64;
	let mut v978: u32;
	let mut v979: u64;
	let mut v982: u32;
	let mut v983: u64;
	let mut v986: u32;
	let mut v987: u64;
	let mut v990: u32;
	let mut v991: u64;
	let mut v994: u32;
	let mut v995: u64;
	let mut v998: u32;
	let mut v999: u64;
	let mut v1002: u32;
	let mut v1003: u64;
	let mut v1004: u32;
	let mut v1005: u64;
	let mut v1007: u64;
	let mut v1011: u32;
	let mut v1016: u64;
	let mut v1017: u32;
	let mut v1018: u64;
	let mut v1021: u32;
	let mut v1022: u64;
	let mut v1025: u32;
	let mut v1026: u64;
	let mut v1029: u32;
	let mut v1030: u64;
	let mut v1033: u32;
	let mut v1034: u64;
	let mut v1037: u32;
	let mut v1038: u64;
	let mut v1041: u32;
	let mut v1042: u64;
	let mut v1045: u32;
	let mut v1046: u64;
	let mut v1049: u32;
	let mut v1050: u64;
	let mut v1053: u32;
	let mut v1054: u64;
	let mut v1057: u32;
	let mut v1058: u64;
	let mut v1061: u32;
	let mut v1062: u64;
	let mut v1065: u32;
	let mut v1066: u64;
	let mut v1069: u32;
	let mut v1070: u64;
	let mut v1073: u32;
	let mut v1074: u64;
	let mut v1077: u32;
	let mut v1078: u64;
	let mut v1081: u32;
	let mut v1082: u64;
	let mut v1085: u32;
	let mut v1086: u64;
	let mut v1089: u32;
	let mut v1090: u64;
	let mut v1093: u32;
	let mut v1094: u64;
	let mut v1097: u32;
	let mut v1098: u64;
	let mut v1101: u32;
	let mut v1102: u64;
	let mut v1105: u32;
	let mut v1106: u64;
	let mut v1109: u32;
	let mut v1110: u64;
	let mut v1113: u32;
	let mut v1114: u64;
	let mut v1117: u32;
	let mut v1118: u64;
	let mut v1121: u32;
	let mut v1122: u64;
	let mut v1125: u32;
	let mut v1126: u64;
	let mut v1129: u32;
	let mut v1130: u64;
	let mut v1133: u32;
	let mut v1134: u64;
	let mut v1137: u32;
	let mut v1138: u64;
	let mut v1141: u32;
	let mut v1142: u64;
	let mut v1145: u32;
	let mut v1146: u64;
	let mut v1147: u32;
	let mut v1148: u64;
	let mut v1150: u64;
	let mut v1154: u32;
	let mut v1159: u64;
	let mut v1160: u32;
	let mut v1161: u64;
	let mut v1164: u32;
	let mut v1165: u64;
	let mut v1168: u32;
	let mut v1169: u64;
	let mut v1172: u32;
	let mut v1173: u64;
	let mut v1176: u32;
	let mut v1177: u64;
	let mut v1180: u32;
	let mut v1181: u64;
	let mut v1184: u32;
	let mut v1185: u64;
	let mut v1188: u32;
	let mut v1189: u64;
	let mut v1192: u32;
	let mut v1193: u64;
	let mut v1196: u32;
	let mut v1197: u64;
	let mut v1200: u32;
	let mut v1201: u64;
	let mut v1204: u32;
	let mut v1205: u64;
	let mut v1208: u32;
	let mut v1209: u64;
	let mut v1212: u32;
	let mut v1213: u64;
	let mut v1216: u32;
	let mut v1217: u64;
	let mut v1220: u32;
	let mut v1221: u64;
	let mut v1224: u32;
	let mut v1225: u64;
	let mut v1228: u32;
	let mut v1229: u64;
	let mut v1232: u32;
	let mut v1233: u64;
	let mut v1236: u32;
	let mut v1237: u64;
	let mut v1240: u32;
	let mut v1241: u64;
	let mut v1244: u32;
	let mut v1245: u64;
	let mut v1248: u32;
	let mut v1249: u64;
	let mut v1252: u32;
	let mut v1253: u64;
	let mut v1256: u32;
	let mut v1257: u64;
	let mut v1260: u32;
	let mut v1261: u64;
	let mut v1264: u32;
	let mut v1265: u64;
	let mut v1268: u32;
	let mut v1269: u64;
	let mut v1272: u32;
	let mut v1273: u64;
	let mut v1276: u32;
	let mut v1277: u64;
	let mut v1280: u32;
	let mut v1281: u64;
	let mut v1284: u32;
	let mut v1285: u64;
	let mut v1288: u32;
	let mut v1289: u64;
	let mut v1290: u32;
	let mut v1291: u64;
	let mut v1293: u64;
	let mut v1297: u32;
	let mut v1302: u64;
	let mut v1303: u32;
	let mut v1304: u64;
	let mut v1307: u32;
	let mut v1308: u64;
	let mut v1311: u32;
	let mut v1312: u64;
	let mut v1315: u32;
	let mut v1316: u64;
	let mut v1319: u32;
	let mut v1320: u64;
	let mut v1323: u32;
	let mut v1324: u64;
	let mut v1327: u32;
	let mut v1328: u64;
	let mut v1331: u32;
	let mut v1332: u64;
	let mut v1335: u32;
	let mut v1336: u64;
	let mut v1339: u32;
	let mut v1340: u64;
	let mut v1343: u32;
	let mut v1344: u64;
	let mut v1347: u32;
	let mut v1348: u64;
	let mut v1351: u32;
	let mut v1352: u64;
	let mut v1355: u32;
	let mut v1356: u64;
	let mut v1359: u32;
	let mut v1360: u64;
	let mut v1363: u32;
	let mut v1364: u64;
	let mut v1367: u32;
	let mut v1368: u64;
	let mut v1371: u32;
	let mut v1372: u64;
	let mut v1375: u32;
	let mut v1376: u64;
	let mut v1379: u32;
	let mut v1380: u64;
	let mut v1383: u32;
	let mut v1384: u64;
	let mut v1387: u32;
	let mut v1388: u64;
	let mut v1391: u32;
	let mut v1392: u64;
	let mut v1395: u32;
	let mut v1396: u64;
	let mut v1399: u32;
	let mut v1400: u64;
	let mut v1403: u32;
	let mut v1404: u64;
	let mut v1407: u32;
	let mut v1408: u64;
	let mut v1411: u32;
	let mut v1412: u64;
	let mut v1415: u32;
	let mut v1416: u64;
	let mut v1419: u32;
	let mut v1420: u64;
	let mut v1423: u32;
	let mut v1424: u64;
	let mut v1427: u32;
	let mut v1428: u64;
	let mut v1431: u32;
	let mut v1432: u64;
	let mut v1433: u32;
	let mut v1434: u64;
	let mut v1436: u64;
	v41 = k;
	v93 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v95 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v96 = (((a3 as u64)) as *const u32).read_unaligned();
	v97 = (fp as u64).wrapping_add(7936);
	v98 = (fp as u64).wrapping_add(13568);
	i2a65e354c8445799(cx, fp.wrapping_add(20480), v41);
	v100 = (fp as u64).wrapping_add(37376);
	core::ptr::copy((v100 as u64) as *const u8, (v98 as u64) as *mut u8, 176);
	core::ptr::copy((v100 as u64) as *const u8, (v97 as u64) as *mut u8, 176);
	v104 = (((v98.wrapping_add(0u64) as u64)) as *const u64).read_unaligned();
	v105 = i1589d6829c219f01(cx, fp.wrapping_add(20480), v41, a27);
	if ((v105 == 4294967295u32)) {
		return ;
	} else {
		'b5: {
			v109 = i31c96e1c255d59d3(cx, fp.wrapping_add(20480), v41, v105);
			v113 = a1.wrapping_add((((v105.wrapping_mul(v93) as u64)).wrapping_mul(4u64)));
			v116 = a2.wrapping_add(((v105.wrapping_mul(v95) as u64)));
			v122 = ((v105.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v123 = a4.wrapping_add(v122);
			v124 = a5.wrapping_add(v122);
			v126 = (((v124.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
			v127 = (v126 != 0u32);
			if v127 {
				v134 = v127;
				break 'b5;
			} else {
				v131 = (((v124.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
				v132 = (v131 != 0u32);
				v134 = v132;
				break 'b5;
			}
		}
		if v134 {
			return ;
		} else {
			v139 = add_r(splat(a27.wrapping_sub(v109).wrapping_mul(8u32) as u32), a28);
			v144 = (((v123.wrapping_add((((0u32.wrapping_add(v96) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v146 = cge_r(v139, splat(v144 as u32));
			v147 = and_r(v41, v146);
			v148 = bic_r(v41, v147);
			v149 = any(&v148);
			if v149 {
				'b12: {
					v151 = v116.wrapping_add(16u64);
					v152 = (((v151 as u64)) as *const u32).read_unaligned();
					if ((((v152.wrapping_shr(0u32 as u32) & 1u32)) != 0)) {
						v158 = v113.wrapping_add(16u64);
						v159 = (((v158 as u64)) as *const u32).read_unaligned();
						v160 = i3da52405010071fc(cx, fp.wrapping_add(20480), v148, v97, v159);
						(((v160.wrapping_add(344u64) as u64)) as *mut u32).write_unaligned(3u32);
						v163 = (((v158 as u64)) as *const u32).read_unaligned();
						v164 = i3da52405010071fc(cx, fp.wrapping_add(20480), v148, v97, v163);
						(((v164.wrapping_add(348u64) as u64)) as *mut u32).write_unaligned(0u32);
						v167 = (((v158 as u64)) as *const u32).read_unaligned();
						v168 = i3da52405010071fc(cx, fp.wrapping_add(20480), v148, v97, v167);
						(((v168.wrapping_add(352u64) as u64)) as *mut u32).write_unaligned(0u32);
						v171 = (((v158 as u64)) as *const u32).read_unaligned();
						v172 = i3da52405010071fc(cx, fp.wrapping_add(20480), v148, v97, v171);
						(((v172.wrapping_add(356u64) as u64)) as *mut u32).write_unaligned(0u32);
						v175 = (((v158 as u64)) as *const u32).read_unaligned();
						v176 = i3da52405010071fc(cx, fp.wrapping_add(20480), v148, v97, v175);
						(((v176.wrapping_add(360u64) as u64)) as *mut u32).write_unaligned(0u32);
						v179 = (((v158 as u64)) as *const u32).read_unaligned();
						v180 = i3da52405010071fc(cx, fp.wrapping_add(20480), v148, v97, v179);
						(((v180.wrapping_add(364u64) as u64)) as *mut u32).write_unaligned(0u32);
						v183 = (((v158 as u64)) as *const u32).read_unaligned();
						v184 = i3da52405010071fc(cx, fp.wrapping_add(20480), v148, v97, v183);
						(((v184.wrapping_add(368u64) as u64)) as *mut u32).write_unaligned(0u32);
						v187 = (((v158 as u64)) as *const u32).read_unaligned();
						v188 = i3da52405010071fc(cx, fp.wrapping_add(20480), v148, v97, v187);
						(((v188.wrapping_add(372u64) as u64)) as *mut u32).write_unaligned(0u32);
						v191 = (((v158 as u64)) as *const u32).read_unaligned();
						v192 = i3da52405010071fc(cx, fp.wrapping_add(20480), v148, v97, v191);
						(((v192.wrapping_add(376u64) as u64)) as *mut u32).write_unaligned(0u32);
						v195 = (((v158 as u64)) as *const u32).read_unaligned();
						v196 = i3da52405010071fc(cx, fp.wrapping_add(20480), v148, v97, v195);
						(((v196.wrapping_add(380u64) as u64)) as *mut u32).write_unaligned(0u32);
						v199 = (((v158 as u64)) as *const u32).read_unaligned();
						v200 = i3da52405010071fc(cx, fp.wrapping_add(20480), v148, v97, v199);
						(((v200.wrapping_add(384u64) as u64)) as *mut u32).write_unaligned(0u32);
						v203 = (((v158 as u64)) as *const u32).read_unaligned();
						v204 = i3da52405010071fc(cx, fp.wrapping_add(20480), v148, v97, v203);
						(((v204.wrapping_add(388u64) as u64)) as *mut u32).write_unaligned(0u32);
						v207 = (((v158 as u64)) as *const u32).read_unaligned();
						v208 = i3da52405010071fc(cx, fp.wrapping_add(20480), v148, v97, v207);
						(((v208.wrapping_add(392u64) as u64)) as *mut u32).write_unaligned(131328u32);
						v211 = (((v158 as u64)) as *const u32).read_unaligned();
						v212 = i3da52405010071fc(cx, fp.wrapping_add(20480), v148, v97, v211);
						(((v212.wrapping_add(396u64) as u64)) as *mut u32).write_unaligned(0u32);
						v215 = (((v158 as u64)) as *const u32).read_unaligned();
						v216 = i3da52405010071fc(cx, fp.wrapping_add(20480), v148, v97, v215);
						(((v216.wrapping_add(400u64) as u64)) as *mut u32).write_unaligned(0u32);
						v219 = (((v158 as u64)) as *const u32).read_unaligned();
						v220 = i3da52405010071fc(cx, fp.wrapping_add(20480), v148, v97, v219);
						(((v220.wrapping_add(404u64) as u64)) as *mut u32).write_unaligned(0u32);
						v223 = (((v158 as u64)) as *const u32).read_unaligned();
						v224 = i3da52405010071fc(cx, fp.wrapping_add(20480), v148, v97, v223);
						(((v224.wrapping_add(408u64) as u64)) as *mut u32).write_unaligned(0u32);
						v227 = (((v158 as u64)) as *const u32).read_unaligned();
						v228 = i3da52405010071fc(cx, fp.wrapping_add(20480), v148, v97, v227);
						(((v228.wrapping_add(412u64) as u64)) as *mut u32).write_unaligned(0u32);
						v231 = (((v158 as u64)) as *const u32).read_unaligned();
						v232 = i3da52405010071fc(cx, fp.wrapping_add(20480), v148, v97, v231);
						(((v232.wrapping_add(416u64) as u64)) as *mut u32).write_unaligned(0u32);
						v235 = (((v158 as u64)) as *const u32).read_unaligned();
						v236 = i3da52405010071fc(cx, fp.wrapping_add(20480), v148, v97, v235);
						(((v236.wrapping_add(420u64) as u64)) as *mut u32).write_unaligned(0u32);
						v239 = (((v158 as u64)) as *const u32).read_unaligned();
						v240 = i3da52405010071fc(cx, fp.wrapping_add(20480), v148, v97, v239);
						(((v240.wrapping_add(424u64) as u64)) as *mut u32).write_unaligned(0u32);
						v243 = (((v158 as u64)) as *const u32).read_unaligned();
						v244 = i3da52405010071fc(cx, fp.wrapping_add(20480), v148, v97, v243);
						(((v244.wrapping_add(428u64) as u64)) as *mut u32).write_unaligned(0u32);
						v247 = (((v158 as u64)) as *const u32).read_unaligned();
						v248 = i3da52405010071fc(cx, fp.wrapping_add(20480), v148, v97, v247);
						(((v248.wrapping_add(432u64) as u64)) as *mut u32).write_unaligned(0u32);
						v251 = (((v158 as u64)) as *const u32).read_unaligned();
						v252 = i3da52405010071fc(cx, fp.wrapping_add(20480), v148, v97, v251);
						(((v252.wrapping_add(436u64) as u64)) as *mut u32).write_unaligned(0u32);
						v255 = (((v158 as u64)) as *const u32).read_unaligned();
						v256 = i3da52405010071fc(cx, fp.wrapping_add(20480), v148, v97, v255);
						(((v256.wrapping_add(440u64) as u64)) as *mut u32).write_unaligned(0u32);
						v259 = (((v158 as u64)) as *const u32).read_unaligned();
						v260 = i3da52405010071fc(cx, fp.wrapping_add(20480), v148, v97, v259);
						(((v260.wrapping_add(444u64) as u64)) as *mut u32).write_unaligned(0u32);
						v263 = (((v158 as u64)) as *const u32).read_unaligned();
						v264 = i3da52405010071fc(cx, fp.wrapping_add(20480), v148, v97, v263);
						(((v264.wrapping_add(448u64) as u64)) as *mut u32).write_unaligned(0u32);
						v267 = (((v158 as u64)) as *const u32).read_unaligned();
						v268 = i3da52405010071fc(cx, fp.wrapping_add(20480), v148, v97, v267);
						(((v268.wrapping_add(452u64) as u64)) as *mut u32).write_unaligned(0u32);
						v271 = (((v158 as u64)) as *const u32).read_unaligned();
						v272 = i3da52405010071fc(cx, fp.wrapping_add(20480), v148, v97, v271);
						(((v272.wrapping_add(456u64) as u64)) as *mut u32).write_unaligned(0u32);
						v275 = (((v158 as u64)) as *const u32).read_unaligned();
						v276 = i3da52405010071fc(cx, fp.wrapping_add(20480), v148, v97, v275);
						(((v276.wrapping_add(460u64) as u64)) as *mut u32).write_unaligned(0u32);
						v279 = (((v158 as u64)) as *const u32).read_unaligned();
						v280 = i3da52405010071fc(cx, fp.wrapping_add(20480), v148, v97, v279);
						(((v280.wrapping_add(464u64) as u64)) as *mut u32).write_unaligned(0u32);
						v283 = (((v158 as u64)) as *const u32).read_unaligned();
						v284 = i3da52405010071fc(cx, fp.wrapping_add(20480), v148, v97, v283);
						(((v284.wrapping_add(468u64) as u64)) as *mut u32).write_unaligned(0u32);
						v287 = (((v158 as u64)) as *const u32).read_unaligned();
						v288 = i3da52405010071fc(cx, fp.wrapping_add(20480), v148, v97, v287);
						v289 = (((v158 as u64)) as *const u32).read_unaligned();
						v290 = i8dbd44ffb7156cf1(cx, fp.wrapping_add(20480), v148, v104, v289);
						v292 = (((v290.wrapping_add(24u64) as u64)) as *const u64).read_unaligned();
						i768f3e9b3b350051(cx, fp.wrapping_add(20480), v148, v288, v292);
						break 'b12;
					} else {
						break 'b12;
					}
				}
				'b15: {
					v296 = (((v151 as u64)) as *const u32).read_unaligned();
					if ((((v296.wrapping_shr(1u32 as u32) & 1u32)) != 0)) {
						v301 = v113.wrapping_add(20u64);
						v302 = (((v301 as u64)) as *const u32).read_unaligned();
						v303 = i3da52405010071fc(cx, fp.wrapping_add(20480), v148, v97, v302);
						(((v303.wrapping_add(344u64) as u64)) as *mut u32).write_unaligned(6u32);
						v306 = (((v301 as u64)) as *const u32).read_unaligned();
						v307 = i3da52405010071fc(cx, fp.wrapping_add(20480), v148, v97, v306);
						(((v307.wrapping_add(348u64) as u64)) as *mut u32).write_unaligned(0u32);
						v310 = (((v301 as u64)) as *const u32).read_unaligned();
						v311 = i3da52405010071fc(cx, fp.wrapping_add(20480), v148, v97, v310);
						(((v311.wrapping_add(352u64) as u64)) as *mut u32).write_unaligned(0u32);
						v314 = (((v301 as u64)) as *const u32).read_unaligned();
						v315 = i3da52405010071fc(cx, fp.wrapping_add(20480), v148, v97, v314);
						(((v315.wrapping_add(356u64) as u64)) as *mut u32).write_unaligned(0u32);
						v318 = (((v301 as u64)) as *const u32).read_unaligned();
						v319 = i3da52405010071fc(cx, fp.wrapping_add(20480), v148, v97, v318);
						(((v319.wrapping_add(360u64) as u64)) as *mut u32).write_unaligned(0u32);
						v322 = (((v301 as u64)) as *const u32).read_unaligned();
						v323 = i3da52405010071fc(cx, fp.wrapping_add(20480), v148, v97, v322);
						(((v323.wrapping_add(364u64) as u64)) as *mut u32).write_unaligned(0u32);
						v326 = (((v301 as u64)) as *const u32).read_unaligned();
						v327 = i3da52405010071fc(cx, fp.wrapping_add(20480), v148, v97, v326);
						(((v327.wrapping_add(368u64) as u64)) as *mut u32).write_unaligned(0u32);
						v330 = (((v301 as u64)) as *const u32).read_unaligned();
						v331 = i3da52405010071fc(cx, fp.wrapping_add(20480), v148, v97, v330);
						(((v331.wrapping_add(372u64) as u64)) as *mut u32).write_unaligned(0u32);
						v334 = (((v301 as u64)) as *const u32).read_unaligned();
						v335 = i3da52405010071fc(cx, fp.wrapping_add(20480), v148, v97, v334);
						(((v335.wrapping_add(376u64) as u64)) as *mut u32).write_unaligned(0u32);
						v338 = (((v301 as u64)) as *const u32).read_unaligned();
						v339 = i3da52405010071fc(cx, fp.wrapping_add(20480), v148, v97, v338);
						(((v339.wrapping_add(380u64) as u64)) as *mut u32).write_unaligned(0u32);
						v342 = (((v301 as u64)) as *const u32).read_unaligned();
						v343 = i3da52405010071fc(cx, fp.wrapping_add(20480), v148, v97, v342);
						(((v343.wrapping_add(384u64) as u64)) as *mut u32).write_unaligned(0u32);
						v346 = (((v301 as u64)) as *const u32).read_unaligned();
						v347 = i3da52405010071fc(cx, fp.wrapping_add(20480), v148, v97, v346);
						(((v347.wrapping_add(388u64) as u64)) as *mut u32).write_unaligned(0u32);
						v350 = (((v301 as u64)) as *const u32).read_unaligned();
						v351 = i3da52405010071fc(cx, fp.wrapping_add(20480), v148, v97, v350);
						(((v351.wrapping_add(392u64) as u64)) as *mut u32).write_unaligned(50462976u32);
						v354 = (((v301 as u64)) as *const u32).read_unaligned();
						v355 = i3da52405010071fc(cx, fp.wrapping_add(20480), v148, v97, v354);
						(((v355.wrapping_add(396u64) as u64)) as *mut u32).write_unaligned(1284u32);
						v358 = (((v301 as u64)) as *const u32).read_unaligned();
						v359 = i3da52405010071fc(cx, fp.wrapping_add(20480), v148, v97, v358);
						(((v359.wrapping_add(400u64) as u64)) as *mut u32).write_unaligned(0u32);
						v362 = (((v301 as u64)) as *const u32).read_unaligned();
						v363 = i3da52405010071fc(cx, fp.wrapping_add(20480), v148, v97, v362);
						(((v363.wrapping_add(404u64) as u64)) as *mut u32).write_unaligned(0u32);
						v366 = (((v301 as u64)) as *const u32).read_unaligned();
						v367 = i3da52405010071fc(cx, fp.wrapping_add(20480), v148, v97, v366);
						(((v367.wrapping_add(408u64) as u64)) as *mut u32).write_unaligned(0u32);
						v370 = (((v301 as u64)) as *const u32).read_unaligned();
						v371 = i3da52405010071fc(cx, fp.wrapping_add(20480), v148, v97, v370);
						(((v371.wrapping_add(412u64) as u64)) as *mut u32).write_unaligned(0u32);
						v374 = (((v301 as u64)) as *const u32).read_unaligned();
						v375 = i3da52405010071fc(cx, fp.wrapping_add(20480), v148, v97, v374);
						(((v375.wrapping_add(416u64) as u64)) as *mut u32).write_unaligned(0u32);
						v378 = (((v301 as u64)) as *const u32).read_unaligned();
						v379 = i3da52405010071fc(cx, fp.wrapping_add(20480), v148, v97, v378);
						(((v379.wrapping_add(420u64) as u64)) as *mut u32).write_unaligned(0u32);
						v382 = (((v301 as u64)) as *const u32).read_unaligned();
						v383 = i3da52405010071fc(cx, fp.wrapping_add(20480), v148, v97, v382);
						(((v383.wrapping_add(424u64) as u64)) as *mut u32).write_unaligned(0u32);
						v386 = (((v301 as u64)) as *const u32).read_unaligned();
						v387 = i3da52405010071fc(cx, fp.wrapping_add(20480), v148, v97, v386);
						(((v387.wrapping_add(428u64) as u64)) as *mut u32).write_unaligned(0u32);
						v390 = (((v301 as u64)) as *const u32).read_unaligned();
						v391 = i3da52405010071fc(cx, fp.wrapping_add(20480), v148, v97, v390);
						(((v391.wrapping_add(432u64) as u64)) as *mut u32).write_unaligned(0u32);
						v394 = (((v301 as u64)) as *const u32).read_unaligned();
						v395 = i3da52405010071fc(cx, fp.wrapping_add(20480), v148, v97, v394);
						(((v395.wrapping_add(436u64) as u64)) as *mut u32).write_unaligned(0u32);
						v398 = (((v301 as u64)) as *const u32).read_unaligned();
						v399 = i3da52405010071fc(cx, fp.wrapping_add(20480), v148, v97, v398);
						(((v399.wrapping_add(440u64) as u64)) as *mut u32).write_unaligned(0u32);
						v402 = (((v301 as u64)) as *const u32).read_unaligned();
						v403 = i3da52405010071fc(cx, fp.wrapping_add(20480), v148, v97, v402);
						(((v403.wrapping_add(444u64) as u64)) as *mut u32).write_unaligned(0u32);
						v406 = (((v301 as u64)) as *const u32).read_unaligned();
						v407 = i3da52405010071fc(cx, fp.wrapping_add(20480), v148, v97, v406);
						(((v407.wrapping_add(448u64) as u64)) as *mut u32).write_unaligned(0u32);
						v410 = (((v301 as u64)) as *const u32).read_unaligned();
						v411 = i3da52405010071fc(cx, fp.wrapping_add(20480), v148, v97, v410);
						(((v411.wrapping_add(452u64) as u64)) as *mut u32).write_unaligned(0u32);
						v414 = (((v301 as u64)) as *const u32).read_unaligned();
						v415 = i3da52405010071fc(cx, fp.wrapping_add(20480), v148, v97, v414);
						(((v415.wrapping_add(456u64) as u64)) as *mut u32).write_unaligned(0u32);
						v418 = (((v301 as u64)) as *const u32).read_unaligned();
						v419 = i3da52405010071fc(cx, fp.wrapping_add(20480), v148, v97, v418);
						(((v419.wrapping_add(460u64) as u64)) as *mut u32).write_unaligned(0u32);
						v422 = (((v301 as u64)) as *const u32).read_unaligned();
						v423 = i3da52405010071fc(cx, fp.wrapping_add(20480), v148, v97, v422);
						(((v423.wrapping_add(464u64) as u64)) as *mut u32).write_unaligned(0u32);
						v426 = (((v301 as u64)) as *const u32).read_unaligned();
						v427 = i3da52405010071fc(cx, fp.wrapping_add(20480), v148, v97, v426);
						(((v427.wrapping_add(468u64) as u64)) as *mut u32).write_unaligned(0u32);
						v430 = (((v301 as u64)) as *const u32).read_unaligned();
						v431 = i3da52405010071fc(cx, fp.wrapping_add(20480), v148, v97, v430);
						v432 = (((v301 as u64)) as *const u32).read_unaligned();
						v433 = i8dbd44ffb7156cf1(cx, fp.wrapping_add(20480), v148, v104, v432);
						v435 = (((v433.wrapping_add(24u64) as u64)) as *const u64).read_unaligned();
						i768f3e9b3b350051(cx, fp.wrapping_add(20480), v148, v431, v435);
						break 'b15;
					} else {
						break 'b15;
					}
				}
				'b18: {
					v439 = (((v151 as u64)) as *const u32).read_unaligned();
					if ((((v439.wrapping_shr(2u32 as u32) & 1u32)) != 0)) {
						v444 = v113.wrapping_add(24u64);
						v445 = (((v444 as u64)) as *const u32).read_unaligned();
						v446 = i3da52405010071fc(cx, fp.wrapping_add(20480), v148, v97, v445);
						(((v446.wrapping_add(344u64) as u64)) as *mut u32).write_unaligned(6u32);
						v449 = (((v444 as u64)) as *const u32).read_unaligned();
						v450 = i3da52405010071fc(cx, fp.wrapping_add(20480), v148, v97, v449);
						(((v450.wrapping_add(348u64) as u64)) as *mut u32).write_unaligned(0u32);
						v453 = (((v444 as u64)) as *const u32).read_unaligned();
						v454 = i3da52405010071fc(cx, fp.wrapping_add(20480), v148, v97, v453);
						(((v454.wrapping_add(352u64) as u64)) as *mut u32).write_unaligned(0u32);
						v457 = (((v444 as u64)) as *const u32).read_unaligned();
						v458 = i3da52405010071fc(cx, fp.wrapping_add(20480), v148, v97, v457);
						(((v458.wrapping_add(356u64) as u64)) as *mut u32).write_unaligned(0u32);
						v461 = (((v444 as u64)) as *const u32).read_unaligned();
						v462 = i3da52405010071fc(cx, fp.wrapping_add(20480), v148, v97, v461);
						(((v462.wrapping_add(360u64) as u64)) as *mut u32).write_unaligned(0u32);
						v465 = (((v444 as u64)) as *const u32).read_unaligned();
						v466 = i3da52405010071fc(cx, fp.wrapping_add(20480), v148, v97, v465);
						(((v466.wrapping_add(364u64) as u64)) as *mut u32).write_unaligned(0u32);
						v469 = (((v444 as u64)) as *const u32).read_unaligned();
						v470 = i3da52405010071fc(cx, fp.wrapping_add(20480), v148, v97, v469);
						(((v470.wrapping_add(368u64) as u64)) as *mut u32).write_unaligned(0u32);
						v473 = (((v444 as u64)) as *const u32).read_unaligned();
						v474 = i3da52405010071fc(cx, fp.wrapping_add(20480), v148, v97, v473);
						(((v474.wrapping_add(372u64) as u64)) as *mut u32).write_unaligned(0u32);
						v477 = (((v444 as u64)) as *const u32).read_unaligned();
						v478 = i3da52405010071fc(cx, fp.wrapping_add(20480), v148, v97, v477);
						(((v478.wrapping_add(376u64) as u64)) as *mut u32).write_unaligned(0u32);
						v481 = (((v444 as u64)) as *const u32).read_unaligned();
						v482 = i3da52405010071fc(cx, fp.wrapping_add(20480), v148, v97, v481);
						(((v482.wrapping_add(380u64) as u64)) as *mut u32).write_unaligned(0u32);
						v485 = (((v444 as u64)) as *const u32).read_unaligned();
						v486 = i3da52405010071fc(cx, fp.wrapping_add(20480), v148, v97, v485);
						(((v486.wrapping_add(384u64) as u64)) as *mut u32).write_unaligned(0u32);
						v489 = (((v444 as u64)) as *const u32).read_unaligned();
						v490 = i3da52405010071fc(cx, fp.wrapping_add(20480), v148, v97, v489);
						(((v490.wrapping_add(388u64) as u64)) as *mut u32).write_unaligned(0u32);
						v493 = (((v444 as u64)) as *const u32).read_unaligned();
						v494 = i3da52405010071fc(cx, fp.wrapping_add(20480), v148, v97, v493);
						(((v494.wrapping_add(392u64) as u64)) as *mut u32).write_unaligned(50462976u32);
						v497 = (((v444 as u64)) as *const u32).read_unaligned();
						v498 = i3da52405010071fc(cx, fp.wrapping_add(20480), v148, v97, v497);
						(((v498.wrapping_add(396u64) as u64)) as *mut u32).write_unaligned(1284u32);
						v501 = (((v444 as u64)) as *const u32).read_unaligned();
						v502 = i3da52405010071fc(cx, fp.wrapping_add(20480), v148, v97, v501);
						(((v502.wrapping_add(400u64) as u64)) as *mut u32).write_unaligned(0u32);
						v505 = (((v444 as u64)) as *const u32).read_unaligned();
						v506 = i3da52405010071fc(cx, fp.wrapping_add(20480), v148, v97, v505);
						(((v506.wrapping_add(404u64) as u64)) as *mut u32).write_unaligned(0u32);
						v509 = (((v444 as u64)) as *const u32).read_unaligned();
						v510 = i3da52405010071fc(cx, fp.wrapping_add(20480), v148, v97, v509);
						(((v510.wrapping_add(408u64) as u64)) as *mut u32).write_unaligned(0u32);
						v513 = (((v444 as u64)) as *const u32).read_unaligned();
						v514 = i3da52405010071fc(cx, fp.wrapping_add(20480), v148, v97, v513);
						(((v514.wrapping_add(412u64) as u64)) as *mut u32).write_unaligned(0u32);
						v517 = (((v444 as u64)) as *const u32).read_unaligned();
						v518 = i3da52405010071fc(cx, fp.wrapping_add(20480), v148, v97, v517);
						(((v518.wrapping_add(416u64) as u64)) as *mut u32).write_unaligned(0u32);
						v521 = (((v444 as u64)) as *const u32).read_unaligned();
						v522 = i3da52405010071fc(cx, fp.wrapping_add(20480), v148, v97, v521);
						(((v522.wrapping_add(420u64) as u64)) as *mut u32).write_unaligned(0u32);
						v525 = (((v444 as u64)) as *const u32).read_unaligned();
						v526 = i3da52405010071fc(cx, fp.wrapping_add(20480), v148, v97, v525);
						(((v526.wrapping_add(424u64) as u64)) as *mut u32).write_unaligned(0u32);
						v529 = (((v444 as u64)) as *const u32).read_unaligned();
						v530 = i3da52405010071fc(cx, fp.wrapping_add(20480), v148, v97, v529);
						(((v530.wrapping_add(428u64) as u64)) as *mut u32).write_unaligned(0u32);
						v533 = (((v444 as u64)) as *const u32).read_unaligned();
						v534 = i3da52405010071fc(cx, fp.wrapping_add(20480), v148, v97, v533);
						(((v534.wrapping_add(432u64) as u64)) as *mut u32).write_unaligned(0u32);
						v537 = (((v444 as u64)) as *const u32).read_unaligned();
						v538 = i3da52405010071fc(cx, fp.wrapping_add(20480), v148, v97, v537);
						(((v538.wrapping_add(436u64) as u64)) as *mut u32).write_unaligned(0u32);
						v541 = (((v444 as u64)) as *const u32).read_unaligned();
						v542 = i3da52405010071fc(cx, fp.wrapping_add(20480), v148, v97, v541);
						(((v542.wrapping_add(440u64) as u64)) as *mut u32).write_unaligned(0u32);
						v545 = (((v444 as u64)) as *const u32).read_unaligned();
						v546 = i3da52405010071fc(cx, fp.wrapping_add(20480), v148, v97, v545);
						(((v546.wrapping_add(444u64) as u64)) as *mut u32).write_unaligned(0u32);
						v549 = (((v444 as u64)) as *const u32).read_unaligned();
						v550 = i3da52405010071fc(cx, fp.wrapping_add(20480), v148, v97, v549);
						(((v550.wrapping_add(448u64) as u64)) as *mut u32).write_unaligned(0u32);
						v553 = (((v444 as u64)) as *const u32).read_unaligned();
						v554 = i3da52405010071fc(cx, fp.wrapping_add(20480), v148, v97, v553);
						(((v554.wrapping_add(452u64) as u64)) as *mut u32).write_unaligned(0u32);
						v557 = (((v444 as u64)) as *const u32).read_unaligned();
						v558 = i3da52405010071fc(cx, fp.wrapping_add(20480), v148, v97, v557);
						(((v558.wrapping_add(456u64) as u64)) as *mut u32).write_unaligned(0u32);
						v561 = (((v444 as u64)) as *const u32).read_unaligned();
						v562 = i3da52405010071fc(cx, fp.wrapping_add(20480), v148, v97, v561);
						(((v562.wrapping_add(460u64) as u64)) as *mut u32).write_unaligned(0u32);
						v565 = (((v444 as u64)) as *const u32).read_unaligned();
						v566 = i3da52405010071fc(cx, fp.wrapping_add(20480), v148, v97, v565);
						(((v566.wrapping_add(464u64) as u64)) as *mut u32).write_unaligned(0u32);
						v569 = (((v444 as u64)) as *const u32).read_unaligned();
						v570 = i3da52405010071fc(cx, fp.wrapping_add(20480), v148, v97, v569);
						(((v570.wrapping_add(468u64) as u64)) as *mut u32).write_unaligned(0u32);
						v573 = (((v444 as u64)) as *const u32).read_unaligned();
						v574 = i3da52405010071fc(cx, fp.wrapping_add(20480), v148, v97, v573);
						v575 = (((v444 as u64)) as *const u32).read_unaligned();
						v576 = i8dbd44ffb7156cf1(cx, fp.wrapping_add(20480), v148, v104, v575);
						v578 = (((v576.wrapping_add(24u64) as u64)) as *const u64).read_unaligned();
						i768f3e9b3b350051(cx, fp.wrapping_add(20480), v148, v574, v578);
						break 'b18;
					} else {
						break 'b18;
					}
				}
				'b21: {
					v582 = (((v151 as u64)) as *const u32).read_unaligned();
					if ((((v582.wrapping_shr(3u32 as u32) & 1u32)) != 0)) {
						v587 = v113.wrapping_add(28u64);
						v588 = (((v587 as u64)) as *const u32).read_unaligned();
						v589 = i3da52405010071fc(cx, fp.wrapping_add(20480), v148, v97, v588);
						(((v589.wrapping_add(344u64) as u64)) as *mut u32).write_unaligned(3u32);
						v592 = (((v587 as u64)) as *const u32).read_unaligned();
						v593 = i3da52405010071fc(cx, fp.wrapping_add(20480), v148, v97, v592);
						(((v593.wrapping_add(348u64) as u64)) as *mut u32).write_unaligned(0u32);
						v596 = (((v587 as u64)) as *const u32).read_unaligned();
						v597 = i3da52405010071fc(cx, fp.wrapping_add(20480), v148, v97, v596);
						(((v597.wrapping_add(352u64) as u64)) as *mut u32).write_unaligned(0u32);
						v600 = (((v587 as u64)) as *const u32).read_unaligned();
						v601 = i3da52405010071fc(cx, fp.wrapping_add(20480), v148, v97, v600);
						(((v601.wrapping_add(356u64) as u64)) as *mut u32).write_unaligned(0u32);
						v604 = (((v587 as u64)) as *const u32).read_unaligned();
						v605 = i3da52405010071fc(cx, fp.wrapping_add(20480), v148, v97, v604);
						(((v605.wrapping_add(360u64) as u64)) as *mut u32).write_unaligned(0u32);
						v608 = (((v587 as u64)) as *const u32).read_unaligned();
						v609 = i3da52405010071fc(cx, fp.wrapping_add(20480), v148, v97, v608);
						(((v609.wrapping_add(364u64) as u64)) as *mut u32).write_unaligned(0u32);
						v612 = (((v587 as u64)) as *const u32).read_unaligned();
						v613 = i3da52405010071fc(cx, fp.wrapping_add(20480), v148, v97, v612);
						(((v613.wrapping_add(368u64) as u64)) as *mut u32).write_unaligned(0u32);
						v616 = (((v587 as u64)) as *const u32).read_unaligned();
						v617 = i3da52405010071fc(cx, fp.wrapping_add(20480), v148, v97, v616);
						(((v617.wrapping_add(372u64) as u64)) as *mut u32).write_unaligned(0u32);
						v620 = (((v587 as u64)) as *const u32).read_unaligned();
						v621 = i3da52405010071fc(cx, fp.wrapping_add(20480), v148, v97, v620);
						(((v621.wrapping_add(376u64) as u64)) as *mut u32).write_unaligned(0u32);
						v624 = (((v587 as u64)) as *const u32).read_unaligned();
						v625 = i3da52405010071fc(cx, fp.wrapping_add(20480), v148, v97, v624);
						(((v625.wrapping_add(380u64) as u64)) as *mut u32).write_unaligned(0u32);
						v628 = (((v587 as u64)) as *const u32).read_unaligned();
						v629 = i3da52405010071fc(cx, fp.wrapping_add(20480), v148, v97, v628);
						(((v629.wrapping_add(384u64) as u64)) as *mut u32).write_unaligned(0u32);
						v632 = (((v587 as u64)) as *const u32).read_unaligned();
						v633 = i3da52405010071fc(cx, fp.wrapping_add(20480), v148, v97, v632);
						(((v633.wrapping_add(388u64) as u64)) as *mut u32).write_unaligned(0u32);
						v636 = (((v587 as u64)) as *const u32).read_unaligned();
						v637 = i3da52405010071fc(cx, fp.wrapping_add(20480), v148, v97, v636);
						(((v637.wrapping_add(392u64) as u64)) as *mut u32).write_unaligned(131328u32);
						v640 = (((v587 as u64)) as *const u32).read_unaligned();
						v641 = i3da52405010071fc(cx, fp.wrapping_add(20480), v148, v97, v640);
						(((v641.wrapping_add(396u64) as u64)) as *mut u32).write_unaligned(0u32);
						v644 = (((v587 as u64)) as *const u32).read_unaligned();
						v645 = i3da52405010071fc(cx, fp.wrapping_add(20480), v148, v97, v644);
						(((v645.wrapping_add(400u64) as u64)) as *mut u32).write_unaligned(0u32);
						v648 = (((v587 as u64)) as *const u32).read_unaligned();
						v649 = i3da52405010071fc(cx, fp.wrapping_add(20480), v148, v97, v648);
						(((v649.wrapping_add(404u64) as u64)) as *mut u32).write_unaligned(0u32);
						v652 = (((v587 as u64)) as *const u32).read_unaligned();
						v653 = i3da52405010071fc(cx, fp.wrapping_add(20480), v148, v97, v652);
						(((v653.wrapping_add(408u64) as u64)) as *mut u32).write_unaligned(0u32);
						v656 = (((v587 as u64)) as *const u32).read_unaligned();
						v657 = i3da52405010071fc(cx, fp.wrapping_add(20480), v148, v97, v656);
						(((v657.wrapping_add(412u64) as u64)) as *mut u32).write_unaligned(0u32);
						v660 = (((v587 as u64)) as *const u32).read_unaligned();
						v661 = i3da52405010071fc(cx, fp.wrapping_add(20480), v148, v97, v660);
						(((v661.wrapping_add(416u64) as u64)) as *mut u32).write_unaligned(0u32);
						v664 = (((v587 as u64)) as *const u32).read_unaligned();
						v665 = i3da52405010071fc(cx, fp.wrapping_add(20480), v148, v97, v664);
						(((v665.wrapping_add(420u64) as u64)) as *mut u32).write_unaligned(0u32);
						v668 = (((v587 as u64)) as *const u32).read_unaligned();
						v669 = i3da52405010071fc(cx, fp.wrapping_add(20480), v148, v97, v668);
						(((v669.wrapping_add(424u64) as u64)) as *mut u32).write_unaligned(0u32);
						v672 = (((v587 as u64)) as *const u32).read_unaligned();
						v673 = i3da52405010071fc(cx, fp.wrapping_add(20480), v148, v97, v672);
						(((v673.wrapping_add(428u64) as u64)) as *mut u32).write_unaligned(0u32);
						v676 = (((v587 as u64)) as *const u32).read_unaligned();
						v677 = i3da52405010071fc(cx, fp.wrapping_add(20480), v148, v97, v676);
						(((v677.wrapping_add(432u64) as u64)) as *mut u32).write_unaligned(0u32);
						v680 = (((v587 as u64)) as *const u32).read_unaligned();
						v681 = i3da52405010071fc(cx, fp.wrapping_add(20480), v148, v97, v680);
						(((v681.wrapping_add(436u64) as u64)) as *mut u32).write_unaligned(0u32);
						v684 = (((v587 as u64)) as *const u32).read_unaligned();
						v685 = i3da52405010071fc(cx, fp.wrapping_add(20480), v148, v97, v684);
						(((v685.wrapping_add(440u64) as u64)) as *mut u32).write_unaligned(0u32);
						v688 = (((v587 as u64)) as *const u32).read_unaligned();
						v689 = i3da52405010071fc(cx, fp.wrapping_add(20480), v148, v97, v688);
						(((v689.wrapping_add(444u64) as u64)) as *mut u32).write_unaligned(0u32);
						v692 = (((v587 as u64)) as *const u32).read_unaligned();
						v693 = i3da52405010071fc(cx, fp.wrapping_add(20480), v148, v97, v692);
						(((v693.wrapping_add(448u64) as u64)) as *mut u32).write_unaligned(0u32);
						v696 = (((v587 as u64)) as *const u32).read_unaligned();
						v697 = i3da52405010071fc(cx, fp.wrapping_add(20480), v148, v97, v696);
						(((v697.wrapping_add(452u64) as u64)) as *mut u32).write_unaligned(0u32);
						v700 = (((v587 as u64)) as *const u32).read_unaligned();
						v701 = i3da52405010071fc(cx, fp.wrapping_add(20480), v148, v97, v700);
						(((v701.wrapping_add(456u64) as u64)) as *mut u32).write_unaligned(0u32);
						v704 = (((v587 as u64)) as *const u32).read_unaligned();
						v705 = i3da52405010071fc(cx, fp.wrapping_add(20480), v148, v97, v704);
						(((v705.wrapping_add(460u64) as u64)) as *mut u32).write_unaligned(0u32);
						v708 = (((v587 as u64)) as *const u32).read_unaligned();
						v709 = i3da52405010071fc(cx, fp.wrapping_add(20480), v148, v97, v708);
						(((v709.wrapping_add(464u64) as u64)) as *mut u32).write_unaligned(0u32);
						v712 = (((v587 as u64)) as *const u32).read_unaligned();
						v713 = i3da52405010071fc(cx, fp.wrapping_add(20480), v148, v97, v712);
						(((v713.wrapping_add(468u64) as u64)) as *mut u32).write_unaligned(0u32);
						v716 = (((v587 as u64)) as *const u32).read_unaligned();
						v717 = i3da52405010071fc(cx, fp.wrapping_add(20480), v148, v97, v716);
						v718 = (((v587 as u64)) as *const u32).read_unaligned();
						v719 = i8dbd44ffb7156cf1(cx, fp.wrapping_add(20480), v148, v104, v718);
						v721 = (((v719.wrapping_add(24u64) as u64)) as *const u64).read_unaligned();
						i768f3e9b3b350051(cx, fp.wrapping_add(20480), v148, v717, v721);
						break 'b21;
					} else {
						break 'b21;
					}
				}
				'b24: {
					v725 = (((v151 as u64)) as *const u32).read_unaligned();
					if ((((v725.wrapping_shr(4u32 as u32) & 1u32)) != 0)) {
						v730 = v113.wrapping_add(32u64);
						v731 = (((v730 as u64)) as *const u32).read_unaligned();
						v732 = i3da52405010071fc(cx, fp.wrapping_add(20480), v148, v97, v731);
						(((v732.wrapping_add(344u64) as u64)) as *mut u32).write_unaligned(3u32);
						v735 = (((v730 as u64)) as *const u32).read_unaligned();
						v736 = i3da52405010071fc(cx, fp.wrapping_add(20480), v148, v97, v735);
						(((v736.wrapping_add(348u64) as u64)) as *mut u32).write_unaligned(0u32);
						v739 = (((v730 as u64)) as *const u32).read_unaligned();
						v740 = i3da52405010071fc(cx, fp.wrapping_add(20480), v148, v97, v739);
						(((v740.wrapping_add(352u64) as u64)) as *mut u32).write_unaligned(0u32);
						v743 = (((v730 as u64)) as *const u32).read_unaligned();
						v744 = i3da52405010071fc(cx, fp.wrapping_add(20480), v148, v97, v743);
						(((v744.wrapping_add(356u64) as u64)) as *mut u32).write_unaligned(0u32);
						v747 = (((v730 as u64)) as *const u32).read_unaligned();
						v748 = i3da52405010071fc(cx, fp.wrapping_add(20480), v148, v97, v747);
						(((v748.wrapping_add(360u64) as u64)) as *mut u32).write_unaligned(0u32);
						v751 = (((v730 as u64)) as *const u32).read_unaligned();
						v752 = i3da52405010071fc(cx, fp.wrapping_add(20480), v148, v97, v751);
						(((v752.wrapping_add(364u64) as u64)) as *mut u32).write_unaligned(0u32);
						v755 = (((v730 as u64)) as *const u32).read_unaligned();
						v756 = i3da52405010071fc(cx, fp.wrapping_add(20480), v148, v97, v755);
						(((v756.wrapping_add(368u64) as u64)) as *mut u32).write_unaligned(0u32);
						v759 = (((v730 as u64)) as *const u32).read_unaligned();
						v760 = i3da52405010071fc(cx, fp.wrapping_add(20480), v148, v97, v759);
						(((v760.wrapping_add(372u64) as u64)) as *mut u32).write_unaligned(0u32);
						v763 = (((v730 as u64)) as *const u32).read_unaligned();
						v764 = i3da52405010071fc(cx, fp.wrapping_add(20480), v148, v97, v763);
						(((v764.wrapping_add(376u64) as u64)) as *mut u32).write_unaligned(0u32);
						v767 = (((v730 as u64)) as *const u32).read_unaligned();
						v768 = i3da52405010071fc(cx, fp.wrapping_add(20480), v148, v97, v767);
						(((v768.wrapping_add(380u64) as u64)) as *mut u32).write_unaligned(0u32);
						v771 = (((v730 as u64)) as *const u32).read_unaligned();
						v772 = i3da52405010071fc(cx, fp.wrapping_add(20480), v148, v97, v771);
						(((v772.wrapping_add(384u64) as u64)) as *mut u32).write_unaligned(0u32);
						v775 = (((v730 as u64)) as *const u32).read_unaligned();
						v776 = i3da52405010071fc(cx, fp.wrapping_add(20480), v148, v97, v775);
						(((v776.wrapping_add(388u64) as u64)) as *mut u32).write_unaligned(0u32);
						v779 = (((v730 as u64)) as *const u32).read_unaligned();
						v780 = i3da52405010071fc(cx, fp.wrapping_add(20480), v148, v97, v779);
						(((v780.wrapping_add(392u64) as u64)) as *mut u32).write_unaligned(131328u32);
						v783 = (((v730 as u64)) as *const u32).read_unaligned();
						v784 = i3da52405010071fc(cx, fp.wrapping_add(20480), v148, v97, v783);
						(((v784.wrapping_add(396u64) as u64)) as *mut u32).write_unaligned(0u32);
						v787 = (((v730 as u64)) as *const u32).read_unaligned();
						v788 = i3da52405010071fc(cx, fp.wrapping_add(20480), v148, v97, v787);
						(((v788.wrapping_add(400u64) as u64)) as *mut u32).write_unaligned(0u32);
						v791 = (((v730 as u64)) as *const u32).read_unaligned();
						v792 = i3da52405010071fc(cx, fp.wrapping_add(20480), v148, v97, v791);
						(((v792.wrapping_add(404u64) as u64)) as *mut u32).write_unaligned(0u32);
						v795 = (((v730 as u64)) as *const u32).read_unaligned();
						v796 = i3da52405010071fc(cx, fp.wrapping_add(20480), v148, v97, v795);
						(((v796.wrapping_add(408u64) as u64)) as *mut u32).write_unaligned(0u32);
						v799 = (((v730 as u64)) as *const u32).read_unaligned();
						v800 = i3da52405010071fc(cx, fp.wrapping_add(20480), v148, v97, v799);
						(((v800.wrapping_add(412u64) as u64)) as *mut u32).write_unaligned(0u32);
						v803 = (((v730 as u64)) as *const u32).read_unaligned();
						v804 = i3da52405010071fc(cx, fp.wrapping_add(20480), v148, v97, v803);
						(((v804.wrapping_add(416u64) as u64)) as *mut u32).write_unaligned(0u32);
						v807 = (((v730 as u64)) as *const u32).read_unaligned();
						v808 = i3da52405010071fc(cx, fp.wrapping_add(20480), v148, v97, v807);
						(((v808.wrapping_add(420u64) as u64)) as *mut u32).write_unaligned(0u32);
						v811 = (((v730 as u64)) as *const u32).read_unaligned();
						v812 = i3da52405010071fc(cx, fp.wrapping_add(20480), v148, v97, v811);
						(((v812.wrapping_add(424u64) as u64)) as *mut u32).write_unaligned(0u32);
						v815 = (((v730 as u64)) as *const u32).read_unaligned();
						v816 = i3da52405010071fc(cx, fp.wrapping_add(20480), v148, v97, v815);
						(((v816.wrapping_add(428u64) as u64)) as *mut u32).write_unaligned(0u32);
						v819 = (((v730 as u64)) as *const u32).read_unaligned();
						v820 = i3da52405010071fc(cx, fp.wrapping_add(20480), v148, v97, v819);
						(((v820.wrapping_add(432u64) as u64)) as *mut u32).write_unaligned(0u32);
						v823 = (((v730 as u64)) as *const u32).read_unaligned();
						v824 = i3da52405010071fc(cx, fp.wrapping_add(20480), v148, v97, v823);
						(((v824.wrapping_add(436u64) as u64)) as *mut u32).write_unaligned(0u32);
						v827 = (((v730 as u64)) as *const u32).read_unaligned();
						v828 = i3da52405010071fc(cx, fp.wrapping_add(20480), v148, v97, v827);
						(((v828.wrapping_add(440u64) as u64)) as *mut u32).write_unaligned(0u32);
						v831 = (((v730 as u64)) as *const u32).read_unaligned();
						v832 = i3da52405010071fc(cx, fp.wrapping_add(20480), v148, v97, v831);
						(((v832.wrapping_add(444u64) as u64)) as *mut u32).write_unaligned(0u32);
						v835 = (((v730 as u64)) as *const u32).read_unaligned();
						v836 = i3da52405010071fc(cx, fp.wrapping_add(20480), v148, v97, v835);
						(((v836.wrapping_add(448u64) as u64)) as *mut u32).write_unaligned(0u32);
						v839 = (((v730 as u64)) as *const u32).read_unaligned();
						v840 = i3da52405010071fc(cx, fp.wrapping_add(20480), v148, v97, v839);
						(((v840.wrapping_add(452u64) as u64)) as *mut u32).write_unaligned(0u32);
						v843 = (((v730 as u64)) as *const u32).read_unaligned();
						v844 = i3da52405010071fc(cx, fp.wrapping_add(20480), v148, v97, v843);
						(((v844.wrapping_add(456u64) as u64)) as *mut u32).write_unaligned(0u32);
						v847 = (((v730 as u64)) as *const u32).read_unaligned();
						v848 = i3da52405010071fc(cx, fp.wrapping_add(20480), v148, v97, v847);
						(((v848.wrapping_add(460u64) as u64)) as *mut u32).write_unaligned(0u32);
						v851 = (((v730 as u64)) as *const u32).read_unaligned();
						v852 = i3da52405010071fc(cx, fp.wrapping_add(20480), v148, v97, v851);
						(((v852.wrapping_add(464u64) as u64)) as *mut u32).write_unaligned(0u32);
						v855 = (((v730 as u64)) as *const u32).read_unaligned();
						v856 = i3da52405010071fc(cx, fp.wrapping_add(20480), v148, v97, v855);
						(((v856.wrapping_add(468u64) as u64)) as *mut u32).write_unaligned(0u32);
						v859 = (((v730 as u64)) as *const u32).read_unaligned();
						v860 = i3da52405010071fc(cx, fp.wrapping_add(20480), v148, v97, v859);
						v861 = (((v730 as u64)) as *const u32).read_unaligned();
						v862 = i8dbd44ffb7156cf1(cx, fp.wrapping_add(20480), v148, v104, v861);
						v864 = (((v862.wrapping_add(24u64) as u64)) as *const u64).read_unaligned();
						i768f3e9b3b350051(cx, fp.wrapping_add(20480), v148, v860, v864);
						break 'b24;
					} else {
						break 'b24;
					}
				}
				'b27: {
					v868 = (((v151 as u64)) as *const u32).read_unaligned();
					if ((((v868.wrapping_shr(5u32 as u32) & 1u32)) != 0)) {
						v873 = v113.wrapping_add(36u64);
						v874 = (((v873 as u64)) as *const u32).read_unaligned();
						v875 = i3da52405010071fc(cx, fp.wrapping_add(20480), v148, v97, v874);
						(((v875.wrapping_add(344u64) as u64)) as *mut u32).write_unaligned(3u32);
						v878 = (((v873 as u64)) as *const u32).read_unaligned();
						v879 = i3da52405010071fc(cx, fp.wrapping_add(20480), v148, v97, v878);
						(((v879.wrapping_add(348u64) as u64)) as *mut u32).write_unaligned(0u32);
						v882 = (((v873 as u64)) as *const u32).read_unaligned();
						v883 = i3da52405010071fc(cx, fp.wrapping_add(20480), v148, v97, v882);
						(((v883.wrapping_add(352u64) as u64)) as *mut u32).write_unaligned(0u32);
						v886 = (((v873 as u64)) as *const u32).read_unaligned();
						v887 = i3da52405010071fc(cx, fp.wrapping_add(20480), v148, v97, v886);
						(((v887.wrapping_add(356u64) as u64)) as *mut u32).write_unaligned(0u32);
						v890 = (((v873 as u64)) as *const u32).read_unaligned();
						v891 = i3da52405010071fc(cx, fp.wrapping_add(20480), v148, v97, v890);
						(((v891.wrapping_add(360u64) as u64)) as *mut u32).write_unaligned(0u32);
						v894 = (((v873 as u64)) as *const u32).read_unaligned();
						v895 = i3da52405010071fc(cx, fp.wrapping_add(20480), v148, v97, v894);
						(((v895.wrapping_add(364u64) as u64)) as *mut u32).write_unaligned(0u32);
						v898 = (((v873 as u64)) as *const u32).read_unaligned();
						v899 = i3da52405010071fc(cx, fp.wrapping_add(20480), v148, v97, v898);
						(((v899.wrapping_add(368u64) as u64)) as *mut u32).write_unaligned(0u32);
						v902 = (((v873 as u64)) as *const u32).read_unaligned();
						v903 = i3da52405010071fc(cx, fp.wrapping_add(20480), v148, v97, v902);
						(((v903.wrapping_add(372u64) as u64)) as *mut u32).write_unaligned(0u32);
						v906 = (((v873 as u64)) as *const u32).read_unaligned();
						v907 = i3da52405010071fc(cx, fp.wrapping_add(20480), v148, v97, v906);
						(((v907.wrapping_add(376u64) as u64)) as *mut u32).write_unaligned(65536u32);
						v910 = (((v873 as u64)) as *const u32).read_unaligned();
						v911 = i3da52405010071fc(cx, fp.wrapping_add(20480), v148, v97, v910);
						(((v911.wrapping_add(380u64) as u64)) as *mut u32).write_unaligned(0u32);
						v914 = (((v873 as u64)) as *const u32).read_unaligned();
						v915 = i3da52405010071fc(cx, fp.wrapping_add(20480), v148, v97, v914);
						(((v915.wrapping_add(384u64) as u64)) as *mut u32).write_unaligned(0u32);
						v918 = (((v873 as u64)) as *const u32).read_unaligned();
						v919 = i3da52405010071fc(cx, fp.wrapping_add(20480), v148, v97, v918);
						(((v919.wrapping_add(388u64) as u64)) as *mut u32).write_unaligned(0u32);
						v922 = (((v873 as u64)) as *const u32).read_unaligned();
						v923 = i3da52405010071fc(cx, fp.wrapping_add(20480), v148, v97, v922);
						(((v923.wrapping_add(392u64) as u64)) as *mut u32).write_unaligned(131328u32);
						v926 = (((v873 as u64)) as *const u32).read_unaligned();
						v927 = i3da52405010071fc(cx, fp.wrapping_add(20480), v148, v97, v926);
						(((v927.wrapping_add(396u64) as u64)) as *mut u32).write_unaligned(0u32);
						v930 = (((v873 as u64)) as *const u32).read_unaligned();
						v931 = i3da52405010071fc(cx, fp.wrapping_add(20480), v148, v97, v930);
						(((v931.wrapping_add(400u64) as u64)) as *mut u32).write_unaligned(0u32);
						v934 = (((v873 as u64)) as *const u32).read_unaligned();
						v935 = i3da52405010071fc(cx, fp.wrapping_add(20480), v148, v97, v934);
						(((v935.wrapping_add(404u64) as u64)) as *mut u32).write_unaligned(0u32);
						v938 = (((v873 as u64)) as *const u32).read_unaligned();
						v939 = i3da52405010071fc(cx, fp.wrapping_add(20480), v148, v97, v938);
						(((v939.wrapping_add(408u64) as u64)) as *mut u32).write_unaligned(0u32);
						v942 = (((v873 as u64)) as *const u32).read_unaligned();
						v943 = i3da52405010071fc(cx, fp.wrapping_add(20480), v148, v97, v942);
						(((v943.wrapping_add(412u64) as u64)) as *mut u32).write_unaligned(0u32);
						v946 = (((v873 as u64)) as *const u32).read_unaligned();
						v947 = i3da52405010071fc(cx, fp.wrapping_add(20480), v148, v97, v946);
						(((v947.wrapping_add(416u64) as u64)) as *mut u32).write_unaligned(0u32);
						v950 = (((v873 as u64)) as *const u32).read_unaligned();
						v951 = i3da52405010071fc(cx, fp.wrapping_add(20480), v148, v97, v950);
						(((v951.wrapping_add(420u64) as u64)) as *mut u32).write_unaligned(0u32);
						v954 = (((v873 as u64)) as *const u32).read_unaligned();
						v955 = i3da52405010071fc(cx, fp.wrapping_add(20480), v148, v97, v954);
						(((v955.wrapping_add(424u64) as u64)) as *mut u32).write_unaligned(0u32);
						v958 = (((v873 as u64)) as *const u32).read_unaligned();
						v959 = i3da52405010071fc(cx, fp.wrapping_add(20480), v148, v97, v958);
						(((v959.wrapping_add(428u64) as u64)) as *mut u32).write_unaligned(0u32);
						v962 = (((v873 as u64)) as *const u32).read_unaligned();
						v963 = i3da52405010071fc(cx, fp.wrapping_add(20480), v148, v97, v962);
						(((v963.wrapping_add(432u64) as u64)) as *mut u32).write_unaligned(0u32);
						v966 = (((v873 as u64)) as *const u32).read_unaligned();
						v967 = i3da52405010071fc(cx, fp.wrapping_add(20480), v148, v97, v966);
						(((v967.wrapping_add(436u64) as u64)) as *mut u32).write_unaligned(0u32);
						v970 = (((v873 as u64)) as *const u32).read_unaligned();
						v971 = i3da52405010071fc(cx, fp.wrapping_add(20480), v148, v97, v970);
						(((v971.wrapping_add(440u64) as u64)) as *mut u32).write_unaligned(0u32);
						v974 = (((v873 as u64)) as *const u32).read_unaligned();
						v975 = i3da52405010071fc(cx, fp.wrapping_add(20480), v148, v97, v974);
						(((v975.wrapping_add(444u64) as u64)) as *mut u32).write_unaligned(0u32);
						v978 = (((v873 as u64)) as *const u32).read_unaligned();
						v979 = i3da52405010071fc(cx, fp.wrapping_add(20480), v148, v97, v978);
						(((v979.wrapping_add(448u64) as u64)) as *mut u32).write_unaligned(0u32);
						v982 = (((v873 as u64)) as *const u32).read_unaligned();
						v983 = i3da52405010071fc(cx, fp.wrapping_add(20480), v148, v97, v982);
						(((v983.wrapping_add(452u64) as u64)) as *mut u32).write_unaligned(0u32);
						v986 = (((v873 as u64)) as *const u32).read_unaligned();
						v987 = i3da52405010071fc(cx, fp.wrapping_add(20480), v148, v97, v986);
						(((v987.wrapping_add(456u64) as u64)) as *mut u32).write_unaligned(0u32);
						v990 = (((v873 as u64)) as *const u32).read_unaligned();
						v991 = i3da52405010071fc(cx, fp.wrapping_add(20480), v148, v97, v990);
						(((v991.wrapping_add(460u64) as u64)) as *mut u32).write_unaligned(0u32);
						v994 = (((v873 as u64)) as *const u32).read_unaligned();
						v995 = i3da52405010071fc(cx, fp.wrapping_add(20480), v148, v97, v994);
						(((v995.wrapping_add(464u64) as u64)) as *mut u32).write_unaligned(0u32);
						v998 = (((v873 as u64)) as *const u32).read_unaligned();
						v999 = i3da52405010071fc(cx, fp.wrapping_add(20480), v148, v97, v998);
						(((v999.wrapping_add(468u64) as u64)) as *mut u32).write_unaligned(0u32);
						v1002 = (((v873 as u64)) as *const u32).read_unaligned();
						v1003 = i3da52405010071fc(cx, fp.wrapping_add(20480), v148, v97, v1002);
						v1004 = (((v873 as u64)) as *const u32).read_unaligned();
						v1005 = i8dbd44ffb7156cf1(cx, fp.wrapping_add(20480), v148, v104, v1004);
						v1007 = (((v1005.wrapping_add(24u64) as u64)) as *const u64).read_unaligned();
						i768f3e9b3b350051(cx, fp.wrapping_add(20480), v148, v1003, v1007);
						break 'b27;
					} else {
						break 'b27;
					}
				}
				'b30: {
					v1011 = (((v151 as u64)) as *const u32).read_unaligned();
					if ((((v1011.wrapping_shr(6u32 as u32) & 1u32)) != 0)) {
						v1016 = v113.wrapping_add(40u64);
						v1017 = (((v1016 as u64)) as *const u32).read_unaligned();
						v1018 = i3da52405010071fc(cx, fp.wrapping_add(20480), v148, v97, v1017);
						(((v1018.wrapping_add(344u64) as u64)) as *mut u32).write_unaligned(2u32);
						v1021 = (((v1016 as u64)) as *const u32).read_unaligned();
						v1022 = i3da52405010071fc(cx, fp.wrapping_add(20480), v148, v97, v1021);
						(((v1022.wrapping_add(348u64) as u64)) as *mut u32).write_unaligned(0u32);
						v1025 = (((v1016 as u64)) as *const u32).read_unaligned();
						v1026 = i3da52405010071fc(cx, fp.wrapping_add(20480), v148, v97, v1025);
						(((v1026.wrapping_add(352u64) as u64)) as *mut u32).write_unaligned(0u32);
						v1029 = (((v1016 as u64)) as *const u32).read_unaligned();
						v1030 = i3da52405010071fc(cx, fp.wrapping_add(20480), v148, v97, v1029);
						(((v1030.wrapping_add(356u64) as u64)) as *mut u32).write_unaligned(0u32);
						v1033 = (((v1016 as u64)) as *const u32).read_unaligned();
						v1034 = i3da52405010071fc(cx, fp.wrapping_add(20480), v148, v97, v1033);
						(((v1034.wrapping_add(360u64) as u64)) as *mut u32).write_unaligned(0u32);
						v1037 = (((v1016 as u64)) as *const u32).read_unaligned();
						v1038 = i3da52405010071fc(cx, fp.wrapping_add(20480), v148, v97, v1037);
						(((v1038.wrapping_add(364u64) as u64)) as *mut u32).write_unaligned(0u32);
						v1041 = (((v1016 as u64)) as *const u32).read_unaligned();
						v1042 = i3da52405010071fc(cx, fp.wrapping_add(20480), v148, v97, v1041);
						(((v1042.wrapping_add(368u64) as u64)) as *mut u32).write_unaligned(0u32);
						v1045 = (((v1016 as u64)) as *const u32).read_unaligned();
						v1046 = i3da52405010071fc(cx, fp.wrapping_add(20480), v148, v97, v1045);
						(((v1046.wrapping_add(372u64) as u64)) as *mut u32).write_unaligned(0u32);
						v1049 = (((v1016 as u64)) as *const u32).read_unaligned();
						v1050 = i3da52405010071fc(cx, fp.wrapping_add(20480), v148, v97, v1049);
						(((v1050.wrapping_add(376u64) as u64)) as *mut u32).write_unaligned(0u32);
						v1053 = (((v1016 as u64)) as *const u32).read_unaligned();
						v1054 = i3da52405010071fc(cx, fp.wrapping_add(20480), v148, v97, v1053);
						(((v1054.wrapping_add(380u64) as u64)) as *mut u32).write_unaligned(0u32);
						v1057 = (((v1016 as u64)) as *const u32).read_unaligned();
						v1058 = i3da52405010071fc(cx, fp.wrapping_add(20480), v148, v97, v1057);
						(((v1058.wrapping_add(384u64) as u64)) as *mut u32).write_unaligned(0u32);
						v1061 = (((v1016 as u64)) as *const u32).read_unaligned();
						v1062 = i3da52405010071fc(cx, fp.wrapping_add(20480), v148, v97, v1061);
						(((v1062.wrapping_add(388u64) as u64)) as *mut u32).write_unaligned(0u32);
						v1065 = (((v1016 as u64)) as *const u32).read_unaligned();
						v1066 = i3da52405010071fc(cx, fp.wrapping_add(20480), v148, v97, v1065);
						(((v1066.wrapping_add(392u64) as u64)) as *mut u32).write_unaligned(256u32);
						v1069 = (((v1016 as u64)) as *const u32).read_unaligned();
						v1070 = i3da52405010071fc(cx, fp.wrapping_add(20480), v148, v97, v1069);
						(((v1070.wrapping_add(396u64) as u64)) as *mut u32).write_unaligned(0u32);
						v1073 = (((v1016 as u64)) as *const u32).read_unaligned();
						v1074 = i3da52405010071fc(cx, fp.wrapping_add(20480), v148, v97, v1073);
						(((v1074.wrapping_add(400u64) as u64)) as *mut u32).write_unaligned(0u32);
						v1077 = (((v1016 as u64)) as *const u32).read_unaligned();
						v1078 = i3da52405010071fc(cx, fp.wrapping_add(20480), v148, v97, v1077);
						(((v1078.wrapping_add(404u64) as u64)) as *mut u32).write_unaligned(0u32);
						v1081 = (((v1016 as u64)) as *const u32).read_unaligned();
						v1082 = i3da52405010071fc(cx, fp.wrapping_add(20480), v148, v97, v1081);
						(((v1082.wrapping_add(408u64) as u64)) as *mut u32).write_unaligned(0u32);
						v1085 = (((v1016 as u64)) as *const u32).read_unaligned();
						v1086 = i3da52405010071fc(cx, fp.wrapping_add(20480), v148, v97, v1085);
						(((v1086.wrapping_add(412u64) as u64)) as *mut u32).write_unaligned(0u32);
						v1089 = (((v1016 as u64)) as *const u32).read_unaligned();
						v1090 = i3da52405010071fc(cx, fp.wrapping_add(20480), v148, v97, v1089);
						(((v1090.wrapping_add(416u64) as u64)) as *mut u32).write_unaligned(0u32);
						v1093 = (((v1016 as u64)) as *const u32).read_unaligned();
						v1094 = i3da52405010071fc(cx, fp.wrapping_add(20480), v148, v97, v1093);
						(((v1094.wrapping_add(420u64) as u64)) as *mut u32).write_unaligned(0u32);
						v1097 = (((v1016 as u64)) as *const u32).read_unaligned();
						v1098 = i3da52405010071fc(cx, fp.wrapping_add(20480), v148, v97, v1097);
						(((v1098.wrapping_add(424u64) as u64)) as *mut u32).write_unaligned(0u32);
						v1101 = (((v1016 as u64)) as *const u32).read_unaligned();
						v1102 = i3da52405010071fc(cx, fp.wrapping_add(20480), v148, v97, v1101);
						(((v1102.wrapping_add(428u64) as u64)) as *mut u32).write_unaligned(0u32);
						v1105 = (((v1016 as u64)) as *const u32).read_unaligned();
						v1106 = i3da52405010071fc(cx, fp.wrapping_add(20480), v148, v97, v1105);
						(((v1106.wrapping_add(432u64) as u64)) as *mut u32).write_unaligned(0u32);
						v1109 = (((v1016 as u64)) as *const u32).read_unaligned();
						v1110 = i3da52405010071fc(cx, fp.wrapping_add(20480), v148, v97, v1109);
						(((v1110.wrapping_add(436u64) as u64)) as *mut u32).write_unaligned(0u32);
						v1113 = (((v1016 as u64)) as *const u32).read_unaligned();
						v1114 = i3da52405010071fc(cx, fp.wrapping_add(20480), v148, v97, v1113);
						(((v1114.wrapping_add(440u64) as u64)) as *mut u32).write_unaligned(0u32);
						v1117 = (((v1016 as u64)) as *const u32).read_unaligned();
						v1118 = i3da52405010071fc(cx, fp.wrapping_add(20480), v148, v97, v1117);
						(((v1118.wrapping_add(444u64) as u64)) as *mut u32).write_unaligned(0u32);
						v1121 = (((v1016 as u64)) as *const u32).read_unaligned();
						v1122 = i3da52405010071fc(cx, fp.wrapping_add(20480), v148, v97, v1121);
						(((v1122.wrapping_add(448u64) as u64)) as *mut u32).write_unaligned(0u32);
						v1125 = (((v1016 as u64)) as *const u32).read_unaligned();
						v1126 = i3da52405010071fc(cx, fp.wrapping_add(20480), v148, v97, v1125);
						(((v1126.wrapping_add(452u64) as u64)) as *mut u32).write_unaligned(0u32);
						v1129 = (((v1016 as u64)) as *const u32).read_unaligned();
						v1130 = i3da52405010071fc(cx, fp.wrapping_add(20480), v148, v97, v1129);
						(((v1130.wrapping_add(456u64) as u64)) as *mut u32).write_unaligned(0u32);
						v1133 = (((v1016 as u64)) as *const u32).read_unaligned();
						v1134 = i3da52405010071fc(cx, fp.wrapping_add(20480), v148, v97, v1133);
						(((v1134.wrapping_add(460u64) as u64)) as *mut u32).write_unaligned(0u32);
						v1137 = (((v1016 as u64)) as *const u32).read_unaligned();
						v1138 = i3da52405010071fc(cx, fp.wrapping_add(20480), v148, v97, v1137);
						(((v1138.wrapping_add(464u64) as u64)) as *mut u32).write_unaligned(0u32);
						v1141 = (((v1016 as u64)) as *const u32).read_unaligned();
						v1142 = i3da52405010071fc(cx, fp.wrapping_add(20480), v148, v97, v1141);
						(((v1142.wrapping_add(468u64) as u64)) as *mut u32).write_unaligned(0u32);
						v1145 = (((v1016 as u64)) as *const u32).read_unaligned();
						v1146 = i3da52405010071fc(cx, fp.wrapping_add(20480), v148, v97, v1145);
						v1147 = (((v1016 as u64)) as *const u32).read_unaligned();
						v1148 = i8dbd44ffb7156cf1(cx, fp.wrapping_add(20480), v148, v104, v1147);
						v1150 = (((v1148.wrapping_add(24u64) as u64)) as *const u64).read_unaligned();
						i768f3e9b3b350051(cx, fp.wrapping_add(20480), v148, v1146, v1150);
						break 'b30;
					} else {
						break 'b30;
					}
				}
				'b33: {
					v1154 = (((v151 as u64)) as *const u32).read_unaligned();
					if ((((v1154.wrapping_shr(7u32 as u32) & 1u32)) != 0)) {
						v1159 = v113.wrapping_add(44u64);
						v1160 = (((v1159 as u64)) as *const u32).read_unaligned();
						v1161 = i3da52405010071fc(cx, fp.wrapping_add(20480), v148, v97, v1160);
						(((v1161.wrapping_add(344u64) as u64)) as *mut u32).write_unaligned(2u32);
						v1164 = (((v1159 as u64)) as *const u32).read_unaligned();
						v1165 = i3da52405010071fc(cx, fp.wrapping_add(20480), v148, v97, v1164);
						(((v1165.wrapping_add(348u64) as u64)) as *mut u32).write_unaligned(0u32);
						v1168 = (((v1159 as u64)) as *const u32).read_unaligned();
						v1169 = i3da52405010071fc(cx, fp.wrapping_add(20480), v148, v97, v1168);
						(((v1169.wrapping_add(352u64) as u64)) as *mut u32).write_unaligned(0u32);
						v1172 = (((v1159 as u64)) as *const u32).read_unaligned();
						v1173 = i3da52405010071fc(cx, fp.wrapping_add(20480), v148, v97, v1172);
						(((v1173.wrapping_add(356u64) as u64)) as *mut u32).write_unaligned(0u32);
						v1176 = (((v1159 as u64)) as *const u32).read_unaligned();
						v1177 = i3da52405010071fc(cx, fp.wrapping_add(20480), v148, v97, v1176);
						(((v1177.wrapping_add(360u64) as u64)) as *mut u32).write_unaligned(0u32);
						v1180 = (((v1159 as u64)) as *const u32).read_unaligned();
						v1181 = i3da52405010071fc(cx, fp.wrapping_add(20480), v148, v97, v1180);
						(((v1181.wrapping_add(364u64) as u64)) as *mut u32).write_unaligned(0u32);
						v1184 = (((v1159 as u64)) as *const u32).read_unaligned();
						v1185 = i3da52405010071fc(cx, fp.wrapping_add(20480), v148, v97, v1184);
						(((v1185.wrapping_add(368u64) as u64)) as *mut u32).write_unaligned(0u32);
						v1188 = (((v1159 as u64)) as *const u32).read_unaligned();
						v1189 = i3da52405010071fc(cx, fp.wrapping_add(20480), v148, v97, v1188);
						(((v1189.wrapping_add(372u64) as u64)) as *mut u32).write_unaligned(0u32);
						v1192 = (((v1159 as u64)) as *const u32).read_unaligned();
						v1193 = i3da52405010071fc(cx, fp.wrapping_add(20480), v148, v97, v1192);
						(((v1193.wrapping_add(376u64) as u64)) as *mut u32).write_unaligned(0u32);
						v1196 = (((v1159 as u64)) as *const u32).read_unaligned();
						v1197 = i3da52405010071fc(cx, fp.wrapping_add(20480), v148, v97, v1196);
						(((v1197.wrapping_add(380u64) as u64)) as *mut u32).write_unaligned(0u32);
						v1200 = (((v1159 as u64)) as *const u32).read_unaligned();
						v1201 = i3da52405010071fc(cx, fp.wrapping_add(20480), v148, v97, v1200);
						(((v1201.wrapping_add(384u64) as u64)) as *mut u32).write_unaligned(0u32);
						v1204 = (((v1159 as u64)) as *const u32).read_unaligned();
						v1205 = i3da52405010071fc(cx, fp.wrapping_add(20480), v148, v97, v1204);
						(((v1205.wrapping_add(388u64) as u64)) as *mut u32).write_unaligned(0u32);
						v1208 = (((v1159 as u64)) as *const u32).read_unaligned();
						v1209 = i3da52405010071fc(cx, fp.wrapping_add(20480), v148, v97, v1208);
						(((v1209.wrapping_add(392u64) as u64)) as *mut u32).write_unaligned(256u32);
						v1212 = (((v1159 as u64)) as *const u32).read_unaligned();
						v1213 = i3da52405010071fc(cx, fp.wrapping_add(20480), v148, v97, v1212);
						(((v1213.wrapping_add(396u64) as u64)) as *mut u32).write_unaligned(0u32);
						v1216 = (((v1159 as u64)) as *const u32).read_unaligned();
						v1217 = i3da52405010071fc(cx, fp.wrapping_add(20480), v148, v97, v1216);
						(((v1217.wrapping_add(400u64) as u64)) as *mut u32).write_unaligned(0u32);
						v1220 = (((v1159 as u64)) as *const u32).read_unaligned();
						v1221 = i3da52405010071fc(cx, fp.wrapping_add(20480), v148, v97, v1220);
						(((v1221.wrapping_add(404u64) as u64)) as *mut u32).write_unaligned(0u32);
						v1224 = (((v1159 as u64)) as *const u32).read_unaligned();
						v1225 = i3da52405010071fc(cx, fp.wrapping_add(20480), v148, v97, v1224);
						(((v1225.wrapping_add(408u64) as u64)) as *mut u32).write_unaligned(0u32);
						v1228 = (((v1159 as u64)) as *const u32).read_unaligned();
						v1229 = i3da52405010071fc(cx, fp.wrapping_add(20480), v148, v97, v1228);
						(((v1229.wrapping_add(412u64) as u64)) as *mut u32).write_unaligned(0u32);
						v1232 = (((v1159 as u64)) as *const u32).read_unaligned();
						v1233 = i3da52405010071fc(cx, fp.wrapping_add(20480), v148, v97, v1232);
						(((v1233.wrapping_add(416u64) as u64)) as *mut u32).write_unaligned(0u32);
						v1236 = (((v1159 as u64)) as *const u32).read_unaligned();
						v1237 = i3da52405010071fc(cx, fp.wrapping_add(20480), v148, v97, v1236);
						(((v1237.wrapping_add(420u64) as u64)) as *mut u32).write_unaligned(0u32);
						v1240 = (((v1159 as u64)) as *const u32).read_unaligned();
						v1241 = i3da52405010071fc(cx, fp.wrapping_add(20480), v148, v97, v1240);
						(((v1241.wrapping_add(424u64) as u64)) as *mut u32).write_unaligned(0u32);
						v1244 = (((v1159 as u64)) as *const u32).read_unaligned();
						v1245 = i3da52405010071fc(cx, fp.wrapping_add(20480), v148, v97, v1244);
						(((v1245.wrapping_add(428u64) as u64)) as *mut u32).write_unaligned(0u32);
						v1248 = (((v1159 as u64)) as *const u32).read_unaligned();
						v1249 = i3da52405010071fc(cx, fp.wrapping_add(20480), v148, v97, v1248);
						(((v1249.wrapping_add(432u64) as u64)) as *mut u32).write_unaligned(0u32);
						v1252 = (((v1159 as u64)) as *const u32).read_unaligned();
						v1253 = i3da52405010071fc(cx, fp.wrapping_add(20480), v148, v97, v1252);
						(((v1253.wrapping_add(436u64) as u64)) as *mut u32).write_unaligned(0u32);
						v1256 = (((v1159 as u64)) as *const u32).read_unaligned();
						v1257 = i3da52405010071fc(cx, fp.wrapping_add(20480), v148, v97, v1256);
						(((v1257.wrapping_add(440u64) as u64)) as *mut u32).write_unaligned(0u32);
						v1260 = (((v1159 as u64)) as *const u32).read_unaligned();
						v1261 = i3da52405010071fc(cx, fp.wrapping_add(20480), v148, v97, v1260);
						(((v1261.wrapping_add(444u64) as u64)) as *mut u32).write_unaligned(0u32);
						v1264 = (((v1159 as u64)) as *const u32).read_unaligned();
						v1265 = i3da52405010071fc(cx, fp.wrapping_add(20480), v148, v97, v1264);
						(((v1265.wrapping_add(448u64) as u64)) as *mut u32).write_unaligned(0u32);
						v1268 = (((v1159 as u64)) as *const u32).read_unaligned();
						v1269 = i3da52405010071fc(cx, fp.wrapping_add(20480), v148, v97, v1268);
						(((v1269.wrapping_add(452u64) as u64)) as *mut u32).write_unaligned(0u32);
						v1272 = (((v1159 as u64)) as *const u32).read_unaligned();
						v1273 = i3da52405010071fc(cx, fp.wrapping_add(20480), v148, v97, v1272);
						(((v1273.wrapping_add(456u64) as u64)) as *mut u32).write_unaligned(0u32);
						v1276 = (((v1159 as u64)) as *const u32).read_unaligned();
						v1277 = i3da52405010071fc(cx, fp.wrapping_add(20480), v148, v97, v1276);
						(((v1277.wrapping_add(460u64) as u64)) as *mut u32).write_unaligned(0u32);
						v1280 = (((v1159 as u64)) as *const u32).read_unaligned();
						v1281 = i3da52405010071fc(cx, fp.wrapping_add(20480), v148, v97, v1280);
						(((v1281.wrapping_add(464u64) as u64)) as *mut u32).write_unaligned(0u32);
						v1284 = (((v1159 as u64)) as *const u32).read_unaligned();
						v1285 = i3da52405010071fc(cx, fp.wrapping_add(20480), v148, v97, v1284);
						(((v1285.wrapping_add(468u64) as u64)) as *mut u32).write_unaligned(0u32);
						v1288 = (((v1159 as u64)) as *const u32).read_unaligned();
						v1289 = i3da52405010071fc(cx, fp.wrapping_add(20480), v148, v97, v1288);
						v1290 = (((v1159 as u64)) as *const u32).read_unaligned();
						v1291 = i8dbd44ffb7156cf1(cx, fp.wrapping_add(20480), v148, v104, v1290);
						v1293 = (((v1291.wrapping_add(24u64) as u64)) as *const u64).read_unaligned();
						i768f3e9b3b350051(cx, fp.wrapping_add(20480), v148, v1289, v1293);
						break 'b33;
					} else {
						break 'b33;
					}
				}
				v1297 = (((v151 as u64)) as *const u32).read_unaligned();
				if ((((v1297.wrapping_shr(8u32 as u32) & 1u32)) != 0)) {
					v1302 = v113.wrapping_add(48u64);
					v1303 = (((v1302 as u64)) as *const u32).read_unaligned();
					v1304 = i3da52405010071fc(cx, fp.wrapping_add(20480), v148, v97, v1303);
					(((v1304.wrapping_add(344u64) as u64)) as *mut u32).write_unaligned(6u32);
					v1307 = (((v1302 as u64)) as *const u32).read_unaligned();
					v1308 = i3da52405010071fc(cx, fp.wrapping_add(20480), v148, v97, v1307);
					(((v1308.wrapping_add(348u64) as u64)) as *mut u32).write_unaligned(0u32);
					v1311 = (((v1302 as u64)) as *const u32).read_unaligned();
					v1312 = i3da52405010071fc(cx, fp.wrapping_add(20480), v148, v97, v1311);
					(((v1312.wrapping_add(352u64) as u64)) as *mut u32).write_unaligned(0u32);
					v1315 = (((v1302 as u64)) as *const u32).read_unaligned();
					v1316 = i3da52405010071fc(cx, fp.wrapping_add(20480), v148, v97, v1315);
					(((v1316.wrapping_add(356u64) as u64)) as *mut u32).write_unaligned(0u32);
					v1319 = (((v1302 as u64)) as *const u32).read_unaligned();
					v1320 = i3da52405010071fc(cx, fp.wrapping_add(20480), v148, v97, v1319);
					(((v1320.wrapping_add(360u64) as u64)) as *mut u32).write_unaligned(0u32);
					v1323 = (((v1302 as u64)) as *const u32).read_unaligned();
					v1324 = i3da52405010071fc(cx, fp.wrapping_add(20480), v148, v97, v1323);
					(((v1324.wrapping_add(364u64) as u64)) as *mut u32).write_unaligned(0u32);
					v1327 = (((v1302 as u64)) as *const u32).read_unaligned();
					v1328 = i3da52405010071fc(cx, fp.wrapping_add(20480), v148, v97, v1327);
					(((v1328.wrapping_add(368u64) as u64)) as *mut u32).write_unaligned(0u32);
					v1331 = (((v1302 as u64)) as *const u32).read_unaligned();
					v1332 = i3da52405010071fc(cx, fp.wrapping_add(20480), v148, v97, v1331);
					(((v1332.wrapping_add(372u64) as u64)) as *mut u32).write_unaligned(0u32);
					v1335 = (((v1302 as u64)) as *const u32).read_unaligned();
					v1336 = i3da52405010071fc(cx, fp.wrapping_add(20480), v148, v97, v1335);
					(((v1336.wrapping_add(376u64) as u64)) as *mut u32).write_unaligned(0u32);
					v1339 = (((v1302 as u64)) as *const u32).read_unaligned();
					v1340 = i3da52405010071fc(cx, fp.wrapping_add(20480), v148, v97, v1339);
					(((v1340.wrapping_add(380u64) as u64)) as *mut u32).write_unaligned(0u32);
					v1343 = (((v1302 as u64)) as *const u32).read_unaligned();
					v1344 = i3da52405010071fc(cx, fp.wrapping_add(20480), v148, v97, v1343);
					(((v1344.wrapping_add(384u64) as u64)) as *mut u32).write_unaligned(0u32);
					v1347 = (((v1302 as u64)) as *const u32).read_unaligned();
					v1348 = i3da52405010071fc(cx, fp.wrapping_add(20480), v148, v97, v1347);
					(((v1348.wrapping_add(388u64) as u64)) as *mut u32).write_unaligned(0u32);
					v1351 = (((v1302 as u64)) as *const u32).read_unaligned();
					v1352 = i3da52405010071fc(cx, fp.wrapping_add(20480), v148, v97, v1351);
					(((v1352.wrapping_add(392u64) as u64)) as *mut u32).write_unaligned(50462976u32);
					v1355 = (((v1302 as u64)) as *const u32).read_unaligned();
					v1356 = i3da52405010071fc(cx, fp.wrapping_add(20480), v148, v97, v1355);
					(((v1356.wrapping_add(396u64) as u64)) as *mut u32).write_unaligned(1284u32);
					v1359 = (((v1302 as u64)) as *const u32).read_unaligned();
					v1360 = i3da52405010071fc(cx, fp.wrapping_add(20480), v148, v97, v1359);
					(((v1360.wrapping_add(400u64) as u64)) as *mut u32).write_unaligned(0u32);
					v1363 = (((v1302 as u64)) as *const u32).read_unaligned();
					v1364 = i3da52405010071fc(cx, fp.wrapping_add(20480), v148, v97, v1363);
					(((v1364.wrapping_add(404u64) as u64)) as *mut u32).write_unaligned(0u32);
					v1367 = (((v1302 as u64)) as *const u32).read_unaligned();
					v1368 = i3da52405010071fc(cx, fp.wrapping_add(20480), v148, v97, v1367);
					(((v1368.wrapping_add(408u64) as u64)) as *mut u32).write_unaligned(0u32);
					v1371 = (((v1302 as u64)) as *const u32).read_unaligned();
					v1372 = i3da52405010071fc(cx, fp.wrapping_add(20480), v148, v97, v1371);
					(((v1372.wrapping_add(412u64) as u64)) as *mut u32).write_unaligned(0u32);
					v1375 = (((v1302 as u64)) as *const u32).read_unaligned();
					v1376 = i3da52405010071fc(cx, fp.wrapping_add(20480), v148, v97, v1375);
					(((v1376.wrapping_add(416u64) as u64)) as *mut u32).write_unaligned(0u32);
					v1379 = (((v1302 as u64)) as *const u32).read_unaligned();
					v1380 = i3da52405010071fc(cx, fp.wrapping_add(20480), v148, v97, v1379);
					(((v1380.wrapping_add(420u64) as u64)) as *mut u32).write_unaligned(0u32);
					v1383 = (((v1302 as u64)) as *const u32).read_unaligned();
					v1384 = i3da52405010071fc(cx, fp.wrapping_add(20480), v148, v97, v1383);
					(((v1384.wrapping_add(424u64) as u64)) as *mut u32).write_unaligned(0u32);
					v1387 = (((v1302 as u64)) as *const u32).read_unaligned();
					v1388 = i3da52405010071fc(cx, fp.wrapping_add(20480), v148, v97, v1387);
					(((v1388.wrapping_add(428u64) as u64)) as *mut u32).write_unaligned(0u32);
					v1391 = (((v1302 as u64)) as *const u32).read_unaligned();
					v1392 = i3da52405010071fc(cx, fp.wrapping_add(20480), v148, v97, v1391);
					(((v1392.wrapping_add(432u64) as u64)) as *mut u32).write_unaligned(0u32);
					v1395 = (((v1302 as u64)) as *const u32).read_unaligned();
					v1396 = i3da52405010071fc(cx, fp.wrapping_add(20480), v148, v97, v1395);
					(((v1396.wrapping_add(436u64) as u64)) as *mut u32).write_unaligned(0u32);
					v1399 = (((v1302 as u64)) as *const u32).read_unaligned();
					v1400 = i3da52405010071fc(cx, fp.wrapping_add(20480), v148, v97, v1399);
					(((v1400.wrapping_add(440u64) as u64)) as *mut u32).write_unaligned(0u32);
					v1403 = (((v1302 as u64)) as *const u32).read_unaligned();
					v1404 = i3da52405010071fc(cx, fp.wrapping_add(20480), v148, v97, v1403);
					(((v1404.wrapping_add(444u64) as u64)) as *mut u32).write_unaligned(0u32);
					v1407 = (((v1302 as u64)) as *const u32).read_unaligned();
					v1408 = i3da52405010071fc(cx, fp.wrapping_add(20480), v148, v97, v1407);
					(((v1408.wrapping_add(448u64) as u64)) as *mut u32).write_unaligned(0u32);
					v1411 = (((v1302 as u64)) as *const u32).read_unaligned();
					v1412 = i3da52405010071fc(cx, fp.wrapping_add(20480), v148, v97, v1411);
					(((v1412.wrapping_add(452u64) as u64)) as *mut u32).write_unaligned(0u32);
					v1415 = (((v1302 as u64)) as *const u32).read_unaligned();
					v1416 = i3da52405010071fc(cx, fp.wrapping_add(20480), v148, v97, v1415);
					(((v1416.wrapping_add(456u64) as u64)) as *mut u32).write_unaligned(0u32);
					v1419 = (((v1302 as u64)) as *const u32).read_unaligned();
					v1420 = i3da52405010071fc(cx, fp.wrapping_add(20480), v148, v97, v1419);
					(((v1420.wrapping_add(460u64) as u64)) as *mut u32).write_unaligned(0u32);
					v1423 = (((v1302 as u64)) as *const u32).read_unaligned();
					v1424 = i3da52405010071fc(cx, fp.wrapping_add(20480), v148, v97, v1423);
					(((v1424.wrapping_add(464u64) as u64)) as *mut u32).write_unaligned(0u32);
					v1427 = (((v1302 as u64)) as *const u32).read_unaligned();
					v1428 = i3da52405010071fc(cx, fp.wrapping_add(20480), v148, v97, v1427);
					(((v1428.wrapping_add(468u64) as u64)) as *mut u32).write_unaligned(0u32);
					v1431 = (((v1302 as u64)) as *const u32).read_unaligned();
					v1432 = i3da52405010071fc(cx, fp.wrapping_add(20480), v148, v97, v1431);
					v1433 = (((v1302 as u64)) as *const u32).read_unaligned();
					v1434 = i8dbd44ffb7156cf1(cx, fp.wrapping_add(20480), v148, v104, v1433);
					v1436 = (((v1434.wrapping_add(24u64) as u64)) as *const u64).read_unaligned();
					i768f3e9b3b350051(cx, fp.wrapping_add(20480), v148, v1432, v1436);
					return ;
				} else {
					return ;
				}
			} else {
				return ;
			}
		}
	}
}

/// `cache_find`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i8bbc003d5d7bc7bb(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: R<1>, a2: u32, a3: u64) -> R<1> {
	let mut v1: R<1>;
	let mut v6: R<1>;
	let mut v13: u32;
	let mut v14: u64;
	let mut v15: u64;
	let mut v16: u32;
	let mut v25: u32;
	let mut v23: u32;
	let mut v36: R<1>;
	let mut v29: u64;
	let mut v31: u32;
	let mut v32: R<1>;
	let mut v33: u32;
	let mut v34: R<1>;
	let mut v38: R<1>;
	let mut v39: R<1>;
	let mut v40: R<1>;
	let mut v41: R<1>;
	let mut v43: R<1>;
	let mut v46: R<1>;
	let mut v48: R<1>;
	let mut v49: R<1>;
	let mut v50: R<1>;
	let mut v51: R<1>;
	let mut v52: R<1>;
	let mut v53: bool;
	let mut v55: R<1>;
	let mut v56: R<1>;
	let mut v57: R<1>;
	let mut v58: R<1>;
	let mut v59: R<1>;
	let mut v62: R<1>;
	let mut v63: R<1>;
	let mut v64: R<1>;
	let mut v65: bool;
	let mut v68: R<1>;
	'b3: {
		v1 = k;
		v6 = R([vdupq_n_u32(0); 1]);
		v13 = 0u32;
		v14 = a0.wrapping_add(360u64);
		v15 = (((v14 as u64)) as *const u64).read_unaligned();
		v16 = (v15 as u32);
		if ((v16 == 0u32)) {
			v25 = 0u32;
			break 'b3;
		} else {
			v23 = (((a0.wrapping_add(((v16.wrapping_add(24u32) as u64))) as u64)) as *const u32).read_unaligned();
			v25 = v23;
			break 'b3;
		}
	}
	'b6: {
		if ((v25 == 0u32)) {
			v36 = splat(4294967295u32 as u32);
			break 'b6;
		} else {
			v29 = (((v14 as u64)) as *const u64).read_unaligned();
			v31 = ((v29 as u32)).wrapping_add(32u32);
			v32 = i73e4cf5adc7a590f(cx, fp.wrapping_add(2560), v1, a1, a2, a3);
			v33 = v25.wrapping_sub(1u32);
			v34 = and_r(v32, splat(v33 as u32));
			(v38, v39, v40, v41) = (v1, v34, splat(v13 as u32), v6);
			'l7: loop {
				'b10: {
					v43 = add_r(splat(v31 as u32), mul_r(splat(4u32 as u32), v39));
					v46 = ld_u32(base_on(&v38, 0u64.wrapping_add((a0 as u64))), ix_on(v38, v43), 1);
					v48 = ceq_r(v46, splat(0u32 as u32));
					v49 = and_r(v38, v48);
					v50 = bsl_r(v49, splat(4294967295u32 as u32), v40);
					v51 = orr_r(v41, v49);
					v52 = bic_r(v38, v51);
					v53 = any(&v52);
					if v53 {
						v55 = ic43f8030f35ccf52(cx, fp.wrapping_add(2560), v52, a0, v46, a1, a2, a3);
						v56 = v55;
						v57 = and_r(v52, v56);
						v58 = bsl_r(v57, v46, v50);
						v59 = orr_r(v51, v57);
						(v62, v63) = (v59, v58);
						break 'b10;
					} else {
						(v62, v63) = (v51, v50);
						break 'b10;
					}
				}
				v64 = bic_r(v38, v62);
				v65 = any(&v64);
				if v65 {
					v68 = and_r(add_r(v39, splat(1u32 as u32)), splat(v33 as u32));
					if v65 {
						(v38, v39, v40, v41) = (v64, v68, v63, v62);
						continue 'l7;
					} else {
						v36 = v63;
						break 'b6;
					}
				} else {
					v36 = v63;
					break 'b6;
				}
			}
		}
	}
	return v36;
}

/// `chains_names_items_inner`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i8bd5a05efbae994e(cx: &Cx, fp: *mut u8, k: R<1>, a27: R<1>) {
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
	i2a65e354c8445799(cx, fp.wrapping_add(20480), v6);
	v46 = (fp as u64).wrapping_add(37376);
	core::ptr::copy((v46 as u64) as *const u8, (v43 as u64) as *mut u8, 176);
	v50 = cne_r(a27, splat(0u32 as u32));
	v51 = and_r(v6, v50);
	v52 = bic_r(v6, v51);
	v53 = any(&v52);
	if v53 {
		'b7: {
			if ((v40 == 0u32)) {
				v58 = (fp as u64).wrapping_add(20480);
				core::ptr::copy((v43 as u64) as *const u8, (v58 as u64) as *mut u8, 176);
				v60 = i103b8b3bce299b15(cx, fp.wrapping_add(27136), v52, v58);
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
						v133 = (words1(bsl_r(v125, splat(0u32 as u32), splat(v131 as u32)))[first(&v52) & 7] as u32);
						i85a55303f8996ecd(cx, fp.wrapping_add(20480), v52, v80, v133);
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
		if8b3e8c18ebdcca6(cx, fp.wrapping_add(20480), v52);
		return ;
	} else {
		return ;
	}
}

/// `wv_find`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i8bdc91b15fc7beae(cx: &Cx, fp: *mut u8, k: R<1>, a0: R<2>, a1: R<2>, a2: R<2>, a3: R<2>, a4: R<2>, a5: R<2>, a6: R<2>, a7: R<2>, a8: R<1>, a9: R<1>, a10: R<1>, a11: u32, a12: u32) -> R<1> {
	let mut v1: R<1>;
	let mut v15: R<1>;
	let mut v21: u32;
	let mut v22: u64;
	let mut v24: R<1>;
	let mut v25: R<1>;
	let mut v26: u64;
	let mut v28: R<1>;
	let mut v29: R<1>;
	let mut v30: R<1>;
	let mut v31: u64;
	let mut v33: R<1>;
	let mut v34: R<1>;
	let mut v35: R<1>;
	let mut v36: u64;
	let mut v38: R<1>;
	let mut v39: R<1>;
	let mut v40: R<1>;
	let mut v41: u64;
	let mut v43: R<1>;
	let mut v44: R<1>;
	let mut v45: R<1>;
	let mut v46: u64;
	let mut v48: R<1>;
	let mut v49: R<1>;
	let mut v50: R<1>;
	let mut v51: u64;
	let mut v53: R<1>;
	let mut v54: R<1>;
	let mut v55: R<1>;
	let mut v56: u64;
	let mut v58: R<1>;
	let mut v59: R<1>;
	let mut v60: R<1>;
	let mut v61: bool;
	let mut v64: R<1>;
	let mut v65: R<1>;
	let mut v66: R<1>;
	let mut v67: R<1>;
	let mut v73: R<1>;
	let mut v74: u32;
	let mut v75: R<1>;
	let mut v76: R<1>;
	let mut v77: R<1>;
	let mut v69: R<1>;
	let mut v71: R<1>;
	let mut v78: bool;
	let mut v86: R<1>;
	let mut v87: R<1>;
	let mut v88: bool;
	let mut v80: R<1>;
	let mut v81: R<1>;
	let mut v97: R<1>;
	let mut v99: R<1>;
	let mut v100: R<1>;
	let mut v101: R<1>;
	let mut v102: R<1>;
	let mut v103: R<1>;
	let mut v104: bool;
	let mut v82: R<1>;
	let mut v83: R<1>;
	let mut v108: R<1>;
	let mut v109: R<1>;
	let mut v110: R<1>;
	let mut v111: R<1>;
	let mut v112: R<1>;
	let mut v113: R<1>;
	let mut v116: R<1>;
	let mut v119: R<1>;
	let mut v120: R<1>;
	let mut v121: R<1>;
	let mut v122: R<1>;
	let mut v123: bool;
	let mut v125: u32;
	'b4: {
		v1 = k;
		v15 = R([vdupq_n_u32(0); 1]);
		v21 = 0u32;
		v22 = (l64(a0)[first(&v1) & 7] as u64);
		v24 = eq64(a0, splat64(v22 as u64));
		v25 = bic_r(v1, v24);
		v26 = (l64(a1)[first(&v1) & 7] as u64);
		v28 = eq64(a1, splat64(v26 as u64));
		v29 = bic_r(v1, v28);
		v30 = orr_r(v25, v29);
		v31 = (l64(a2)[first(&v1) & 7] as u64);
		v33 = eq64(a2, splat64(v31 as u64));
		v34 = bic_r(v1, v33);
		v35 = orr_r(v30, v34);
		v36 = (l64(a3)[first(&v1) & 7] as u64);
		v38 = eq64(a3, splat64(v36 as u64));
		v39 = bic_r(v1, v38);
		v40 = orr_r(v35, v39);
		v41 = (l64(a4)[first(&v1) & 7] as u64);
		v43 = eq64(a4, splat64(v41 as u64));
		v44 = bic_r(v1, v43);
		v45 = orr_r(v40, v44);
		v46 = (l64(a5)[first(&v1) & 7] as u64);
		v48 = eq64(a5, splat64(v46 as u64));
		v49 = bic_r(v1, v48);
		v50 = orr_r(v45, v49);
		v51 = (l64(a6)[first(&v1) & 7] as u64);
		v53 = eq64(a6, splat64(v51 as u64));
		v54 = bic_r(v1, v53);
		v55 = orr_r(v50, v54);
		v56 = (l64(a7)[first(&v1) & 7] as u64);
		v58 = eq64(a7, splat64(v56 as u64));
		v59 = bic_r(v1, v58);
		v60 = orr_r(v55, v59);
		v61 = any(&v60);
		if v61 {
			v64 = lda_u32_o(add64(a7, splat64(320u64 as u64)), v1);
			v65 = sub_r(v64, splat(1u32 as u32));
			v66 = i114dce3fafc85884(cx, fp.wrapping_add(11776), v1, a0, a1, a2, a3, a4, a5, a6, a8, a9, a10);
			v67 = and_r(v66, v65);
			(v73, v74, v75, v76, v77) = (v1, 0u32, v67, splat(v21 as u32), v15);
			'l3: loop {
				'b9: {
					v78 = any(&v73);
					if v78 {
						v86 = cle_r(splat(v74 as u32), v65);
						v87 = and_r(v73, v86);
						v88 = any(&v87);
						if v88 {
							'b12: {
								v97 = lda_u32(add64(a7, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(4u32 as u32), v75), splat(0u32 as u32)))), R([vdupq_n_u32(0); 1]))), v87);
								v99 = ceq_r(v97, splat(0u32 as u32));
								v100 = and_r(v87, v99);
								v101 = bsl_r(v100, splat(4294967295u32 as u32), v76);
								v102 = orr_r(v77, v100);
								v103 = bic_r(v87, v102);
								v104 = any(&v103);
								if v104 {
									v108 = ie07cb9ed01f9072a(cx, fp.wrapping_add(11776), v103, a0, a1, a2, a3, a4, a5, a6, a8, a9, a10, sub_r(v97, splat(1u32 as u32)), a11, a12);
									v109 = v108;
									v110 = and_r(v103, v109);
									v111 = bsl_r(v110, v75, v101);
									v112 = orr_r(v102, v110);
									v113 = bic_r(v103, v112);
									v116 = bsl_r(v113, and_r(add_r(v75, splat(1u32 as u32)), v65), v75);
									(v119, v120, v121) = (v112, v116, v111);
									break 'b12;
								} else {
									(v119, v120, v121) = (v102, v75, v101);
									break 'b12;
								}
							}
							v122 = bic_r(v87, v119);
							v123 = any(&v122);
							if v123 {
								v125 = v74.wrapping_add(1u32);
								(v73, v74, v75, v76, v77) = (v122, v125, v120, v121, v119);
								continue 'l3;
							} else {
								(v80, v81) = (v119, v121);
								break 'b9;
							}
						} else {
							(v80, v81) = (v77, v76);
							break 'b9;
						}
					} else {
						(v80, v81) = (v77, v76);
						break 'b9;
					}
				}
				v82 = bic_r(v1, v80);
				v83 = bsl_r(v82, splat(4294967295u32 as u32), v81);
				v71 = v83;
				break 'b4;
			}
		} else {
			v69 = i8929e8cbe8a73966(cx, fp.wrapping_add(0), v1, v22, v26, v31, v36, v41, v46, v51, v56, a8, a9, a10, a11, a12);
			v71 = v69;
			break 'b4;
		}
	}
	return v71;
}

/// `ch_next_step`, called.
#[inline(never)]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i8beafe7ca235d2a8(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: i64, a2: i64, a3: bool, a4: R<2>, a5: R<2>) -> R<1> {
	let mut v2: R<1>;
	let mut v14: u32;
	let mut v40: R<1>;
	let mut v18: R<2>;
	let mut v19: u64;
	let mut v20: u64;
	let mut v22: u64;
	let mut v25: u64;
	let mut v27: u64;
	let mut v29: u64;
	let mut v31: u64;
	let mut v33: u64;
	let mut v35: u64;
	let mut v38: R<1>;
	let mut v42: R<1>;
	let mut v43: R<1>;
	let mut v44: R<1>;
	let mut v45: R<2>;
	let mut v46: R<2>;
	let mut v47: bool;
	let mut v50: R<1>;
	let mut v51: R<1>;
	let mut v52: bool;
	let mut v55: R<2>;
	let mut v56: R<2>;
	let mut v57: bool;
	let mut v60: R<1>;
	let mut v61: R<1>;
	let mut v66: R<1>;
	let mut v69: R<1>;
	let mut v70: R<1>;
	let mut v71: R<1>;
	let mut v72: R<1>;
	let mut v73: bool;
	let mut v75: R<1>;
	let mut v76: R<1>;
	let mut v77: R<1>;
	let mut v78: bool;
	let mut v81: R<1>;
	let mut v82: R<2>;
	let mut v83: R<2>;
	let mut v85: R<1>;
	let mut v86: R<1>;
	let mut v90: R<1>;
	let mut v93: R<1>;
	let mut v94: R<1>;
	let mut v95: R<1>;
	let mut v96: R<1>;
	let mut v97: R<2>;
	let mut v98: R<2>;
	let mut v100: R<1>;
	'b3: {
		v2 = k;
		v14 = (((a0.wrapping_add(180u64) as u64)) as *const u32).read_unaligned();
		if ((v14 == 4294967295u32)) {
			v40 = splat(4294967295u32 as u32);
			break 'b3;
		} else {
			v18 = fla((fp as u64).wrapping_add(8960), 368);
			v19 = (fp as u64).wrapping_add(40704);
			v20 = (fp as u64).wrapping_add(52480);
			i5b811087219a0c20(cx, fp.wrapping_add(76288), v2, a0, v14);
			v22 = (fp as u64).wrapping_add(94208);
			core::ptr::copy((v22 as u64) as *const u8, (v19 as u64) as *mut u8, 368);
			v25 = (fp as u64).wrapping_add(41008);
			(((v25 as u64)) as *mut u32).write_unaligned(2u32);
			v27 = (fp as u64).wrapping_add(40984);
			(((v27 as u64)) as *mut u64).write_unaligned(16u64);
			v29 = (fp as u64).wrapping_add(40968);
			(((v29 as u64)) as *mut i64).write_unaligned(a1);
			v31 = (fp as u64).wrapping_add(40976);
			(((v31 as u64)) as *mut i64).write_unaligned(a2);
			v33 = (fp as u64).wrapping_add(64512);
			v35 = (fp as u64).wrapping_add(20736);
			cpy(at((fp as u64).wrapping_add(8960), iota(0), 368), [(v19 as u64); 8], &v2, 368);
			v38 = i7552488495db62d1(cx, fp.wrapping_add(33792), v2, v18);
			(v42, v43, v44, v45, v46) = (v2, v38, splat(4294967295u32 as u32), splat64((0i64 as i64) as u64), splat64((0i64 as i64) as u64));
			'l4: loop {
				v47 = any(&v42);
				if v47 {
					v50 = cne_r(v43, splat(4294967295u32 as u32));
					v51 = and_r(v42, v50);
					v52 = any(&v51);
					if v52 {
						'b11: {
							v55 = i71f9f898b0451e24(cx, fp.wrapping_add(33792), v51, a0, splat(v14 as u32), v43, splat(2u32 as u32));
							v56 = i71f9f898b0451e24(cx, fp.wrapping_add(33792), v51, a0, splat(v14 as u32), v43, splat(3u32 as u32));
							v57 = (!a3);
							if v57 {
								v60 = lt64s(a4, v55);
								v61 = eq64(a4, v55);
								v66 = bsl_r(v51, ceq_r(orr_r(v60, and_r(v61, lt64s(a5, v56))), R([vdupq_n_u32(0); 1])), splat(if v57 { u32::MAX } else { 0 }));
								v69 = v66;
								break 'b11;
							} else {
								v69 = splat(if v57 { u32::MAX } else { 0 });
								break 'b11;
							}
						}
						'b16: {
							v70 = v69;
							v71 = and_r(v51, v70);
							v72 = bic_r(v51, v71);
							v73 = any(&v72);
							if v73 {
								'b17: {
									v75 = ceq_r(v44, splat(4294967295u32 as u32));
									v76 = v75;
									v77 = bic_r(v72, v76);
									v78 = any(&v77);
									if v78 {
										v85 = lt64s(v55, v45);
										v86 = eq64(v55, v45);
										v90 = bsl_r(v77, orr_r(v85, and_r(v86, lt64s(v56, v46))), v75);
										v93 = v90;
										break 'b17;
									} else {
										v93 = v75;
										break 'b17;
									}
								}
								v94 = v93;
								v95 = and_r(v72, v94);
								v96 = bsl_r(v95, v43, v44);
								v97 = bsl_w(v95, v55, v45);
								v98 = bsl_w(v95, v56, v46);
								(v81, v82, v83) = (v96, v97, v98);
								break 'b16;
							} else {
								(v81, v82, v83) = (v44, v45, v46);
								break 'b16;
							}
						}
						if v52 {
							v100 = i7552488495db62d1(cx, fp.wrapping_add(33792), v51, v18);
							(v42, v43, v44, v45, v46) = (v51, v100, v81, v82, v83);
							continue 'l4;
						} else {
							v40 = v81;
							break 'b3;
						}
					} else {
						v40 = v44;
						break 'b3;
					}
				} else {
					v40 = v44;
					break 'b3;
				}
			}
		}
	}
	return v40;
}

/// `cands_of`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i8c01feeadbebc4bd(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: u64) {
	let mut v0: R<1>;
	let mut v13: u32;
	let mut v15: u32;
	let mut v16: bool;
	let mut v26: u32;
	let mut v19: u64;
	let mut v21: u64;
	let mut v24: u32;
	let mut v37: u32;
	let mut v30: u64;
	let mut v32: u64;
	let mut v35: u32;
	let mut v38: bool;
	let mut v57: bool;
	let mut v60: bool;
	let mut v40: u32;
	let mut v41: u32;
	let mut v54: u32;
	let mut v55: u32;
	let mut v42: u64;
	let mut v43: u64;
	let mut v45: u64;
	let mut v49: u32;
	let mut v50: u32;
	let mut v51: u32;
	let mut v52: bool;
	let mut v64: bool;
	let mut v77: bool;
	let mut v75: bool;
	let mut v67: bool;
	let mut v70: bool;
	let mut v82: u32;
	let mut v84: u32;
	let mut v85: u64;
	'b3: {
		v0 = k;
		v13 = (((a1 as u64)) as *const u32).read_unaligned();
		v15 = (((a1.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
		v16 = (v13 == 4294967295u32);
		if v16 {
			v26 = 0u32;
			break 'b3;
		} else {
			v19 = (fp as u64).wrapping_add(19200);
			i67c6cb7ce43562bb(cx, fp.wrapping_add(22528), v0, a0, v13);
			v21 = (fp as u64).wrapping_add(31232);
			core::ptr::copy((v21 as u64) as *const u8, (v19 as u64) as *mut u8, 80);
			v24 = (((v19.wrapping_add(48u64) as u64)) as *const u32).read_unaligned();
			v26 = v24;
			break 'b3;
		}
	}
	'b6: {
		if ((v15 == 4294967295u32)) {
			v37 = 0u32;
			break 'b6;
		} else {
			v30 = (fp as u64).wrapping_add(19200);
			i67c6cb7ce43562bb(cx, fp.wrapping_add(22528), v0, a0, v15);
			v32 = (fp as u64).wrapping_add(31232);
			core::ptr::copy((v32 as u64) as *const u8, (v30 as u64) as *mut u8, 80);
			v35 = (((v30.wrapping_add(48u64) as u64)) as *const u32).read_unaligned();
			v37 = v35;
			break 'b6;
		}
	}
	'b9: {
		v38 = (v15 != 4294967295u32);
		if v38 {
			v57 = (v15 != v13);
			v60 = v57;
			break 'b9;
		} else {
			v60 = v38;
			break 'b9;
		}
	}
	'b13: {
		if v60 {
			(v40, v41) = (v15, 0u32);
			'l12: loop {
				v42 = (fp as u64).wrapping_add(7168);
				v43 = (fp as u64).wrapping_add(9728);
				i67c6cb7ce43562bb(cx, fp.wrapping_add(13312), v0, a0, v40);
				v45 = (fp as u64).wrapping_add(22016);
				core::ptr::copy((v45 as u64) as *const u8, (v43 as u64) as *mut u8, 80);
				core::ptr::copy((v45 as u64) as *const u8, (v42 as u64) as *mut u8, 80);
				v49 = (((v43.wrapping_add(52u64) as u64)) as *const u32).read_unaligned();
				v50 = ib2bd8a6116df59a0(cx, fp.wrapping_add(13312), v0, v42);
				v51 = v41.wrapping_add(v50);
				v52 = any(&v0);
				if v52 {
					'b21: {
						v64 = (v49 != 4294967295u32);
						if v64 {
							v67 = (v49 != v13);
							v70 = v67;
							break 'b21;
						} else {
							v70 = v64;
							break 'b21;
						}
					}
					if v70 {
						(v40, v41) = (v49, v51);
						continue 'l12;
					} else {
						(v54, v55) = (v49, v51);
						break 'b13;
					}
				} else {
					(v54, v55) = (v49, v51);
					break 'b13;
				}
			}
		} else {
			(v54, v55) = (v15, 0u32);
			break 'b13;
		}
	}
	'b20: {
		if v16 {
			v77 = v16;
			break 'b20;
		} else {
			v75 = (v54 != v13);
			v77 = v75;
			break 'b20;
		}
	}
	'b28: {
		if v77 {
			if ((v26 > v37)) {
				v84 = v26;
				break 'b28;
			} else {
				v84 = v37;
				break 'b28;
			}
		} else {
			v82 = v37.wrapping_sub(v26).wrapping_add(v55);
			v84 = v82;
			break 'b28;
		}
	}
	v85 = (fp as u64).wrapping_add(12288);
	(((v85.wrapping_add(0u64) as u64)) as *mut u32).write_unaligned(v13);
	(((v85.wrapping_add(4u64) as u64)) as *mut u32).write_unaligned(v15);
	(((v85.wrapping_add(8u64) as u64)) as *mut u32).write_unaligned(v26);
	(((v85.wrapping_add(12u64) as u64)) as *mut u32).write_unaligned(v37);
	(((v85.wrapping_add(16u64) as u64)) as *mut u32).write_unaligned(v84);
	(((v85.wrapping_add(20u64) as u64)) as *mut u8).write_unaligned((v77 as u8));
	return ;
}

/// `ukl_tg_min`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i8c372f10c230aaca(cx: &Cx, fp: *mut u8, k: R<1>, a0: R<1>, a1: R<1>, a2: u32, a3: u64) -> u32 {
	let mut v0: R<1>;
	let mut v10: R<1>;
	let mut v11: R<1>;
	let mut v12: u32;
	let mut v15: u32;
	let mut v23: u32;
	let mut v17: u32;
	let mut v19: R<1>;
	let mut v20: R<1>;
	let mut v21: bool;
	let mut v33: R<1>;
	let mut v34: R<1>;
	let mut v35: R<1>;
	let mut v36: bool;
	let mut v43: R<1>;
	let mut v44: R<1>;
	let mut v45: bool;
	let mut v38: R<1>;
	let mut v50: R<2>;
	let mut v51: R<1>;
	let mut v53: R<1>;
	let mut v54: R<1>;
	let mut v55: R<1>;
	let mut v56: R<1>;
	let mut v58: R<1>;
	let mut v39: u32;
	let mut v61: R<1>;
	'b3: {
		v0 = k;
		v10 = and_r(a1, splat(7));
		v11 = R(core::array::from_fn(|r| vshlq_u32(a1.0[r], vdupq_n_s32(-3))));
		v12 = a2.checked_div(8u32).unwrap_or(0);
		if ((v12 <= 1u32)) {
			v15 = { let v = words1(a0); let b = bits(&v0); let mut r: Option<u32> = None; for j in 0..8 { if b >> j & 1 != 0 { let x = (v[j] as u32); r = Some(match r { Some(a) => a.min(x), None => x }); } } r.unwrap_or(0u32) };
			v23 = v15;
			break 'b3;
		} else {
			'b6: {
				v17 = { let v = words1(a0); let b = bits(&v0); let mut r: Option<u32> = None; for j in 0..8 { if b >> j & 1 != 0 { let x = (v[j] as u32); r = Some(match r { Some(a) => a.min(x), None => x }); } } r.unwrap_or(0u32) };
				v19 = ceq_r(v10, splat(0u32 as u32));
				v20 = and_r(v0, v19);
				v21 = any(&v20);
				if v21 {
					stg_u32_o((0u64.wrapping_add((a3 as u64))) as *mut u8, v11, 4, v20, splat(v17 as u32));
					break 'b6;
				} else {
					break 'b6;
				}
			}
			(v33, v34, v35) = (v0, v10, splat(4294967295u32 as u32));
			'l7: loop {
				'b12: {
					v36 = any(&v33);
					if v36 {
						v43 = clt_r(v34, splat(v12 as u32));
						v44 = and_r(v33, v43);
						v45 = any(&v44);
						if v45 {
							v50 = add64(splat64(a3 as u64), mul64(cat_w(v34, R([vdupq_n_u32(0); 1])), splat64(4u64 as u64)));
							v51 = R(core::array::from_fn::<_, 1, _>(|r| gather_u32((0u64.wrapping_add((a3 as u64))) as *const u32, v34.0[r], v44.0[r])));
							v53 = clt_r(v51, v35);
							v54 = and_r(v44, v53);
							v55 = bic_r(v44, v53);
							v56 = R(core::array::from_fn::<_, 1, _>(|r| gather_u32((0u64.wrapping_add((a3 as u64))) as *const u32, v34.0[r], v54.0[r])));
							v58 = bsl_r(v44, bsl_r(v55, v35, v56), v35);
							if v45 {
								v61 = add_r(v34, splat(8u32 as u32));
								(v33, v34, v35) = (v44, v61, v58);
								continue 'l7;
							} else {
								v38 = v58;
								break 'b12;
							}
						} else {
							v38 = v35;
							break 'b12;
						}
					} else {
						v38 = v35;
						break 'b12;
					}
				}
				v39 = { let v = words1(v38); let b = bits(&v0); let mut r: Option<u32> = None; for j in 0..8 { if b >> j & 1 != 0 { let x = (v[j] as u32); r = Some(match r { Some(a) => a.min(x), None => x }); } } r.unwrap_or(0u32) };
				v23 = v39;
				break 'b3;
			}
		}
	}
	return v23;
}

/// `consolidate_ranks_items_inner`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i8c81dd55a8700099(cx: &Cx, fp: *mut u8, k: R<1>, a27: R<1>) {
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
	let mut v43: u32;
	let mut v44: u32;
	let mut v46: u32;
	let mut v48: u32;
	let mut v50: u32;
	let mut v51: u64;
	let mut v52: u64;
	let mut v54: u64;
	let mut v58: R<1>;
	let mut v59: R<1>;
	let mut v60: R<1>;
	let mut v61: bool;
	let mut v66: u64;
	let mut v68: u64;
	let mut v81: u32;
	let mut v87: u64;
	let mut v88: u64;
	let mut v89: u64;
	let mut v94: u32;
	let mut v95: bool;
	let mut v105: u32;
	let mut v106: bool;
	let mut v109: R<1>;
	let mut v120: R<1>;
	let mut v116: u32;
	let mut v118: R<1>;
	let mut v110: R<1>;
	let mut v111: R<1>;
	let mut v112: bool;
	let mut v122: R<1>;
	let mut v127: u64;
	let mut v128: u32;
	let mut v133: R<1>;
	let mut v138: u64;
	let mut v142: u32;
	let mut v145: u32;
	let mut v147: u32;
	let mut v150: u32;
	v6 = k;
	v43 = 0u32;
	v44 = (((a3 as u64)) as *const u32).read_unaligned();
	v46 = (((a3.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	v48 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v50 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v51 = (fp as u64).wrapping_add(7680);
	v52 = (fp as u64).wrapping_add(13312);
	i2a65e354c8445799(cx, fp.wrapping_add(20480), v6);
	v54 = (fp as u64).wrapping_add(37376);
	core::ptr::copy((v54 as u64) as *const u8, (v51 as u64) as *mut u8, 176);
	v58 = cne_r(a27, splat(0u32 as u32));
	v59 = and_r(v6, v58);
	v60 = bic_r(v6, v59);
	v61 = any(&v60);
	if v61 {
		'b7: {
			if ((v44 == 0u32)) {
				v66 = (fp as u64).wrapping_add(20480);
				core::ptr::copy((v51 as u64) as *const u8, (v66 as u64) as *mut u8, 176);
				v68 = i103b8b3bce299b15(cx, fp.wrapping_add(27136), v60, v66);
				if ((v68 != 0u64)) {
					(((v68.wrapping_add(0u64) as u64)) as *mut u32).write_unaligned(0u32);
					(((v68.wrapping_add(4u64) as u64)) as *mut u32).write_unaligned(0u32);
					(((v68.wrapping_add(8u64) as u64)) as *mut u32).write_unaligned(0u32);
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
					v81 = 0u32;
					'l13: loop {
						'b18: {
							v87 = ((v81.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
							v88 = a4.wrapping_add(v87);
							v89 = a5.wrapping_add(v87);
							v94 = (((v88.wrapping_add((((32u32.wrapping_add(v44) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
							v95 = (v94 != 0u32);
							if v95 {
								'b19: {
									v105 = (((v89.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
									v106 = (v105 != 0u32);
									if v106 {
										v120 = splat(if v106 { u32::MAX } else { 0 });
										break 'b19;
									} else {
										v116 = (((v89.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
										v118 = bsl_r(v60, splat(if ((v116 != 0u32)) { u32::MAX } else { 0 }), splat(if v106 { u32::MAX } else { 0 }));
										v120 = v118;
										break 'b19;
									}
								}
								v122 = bsl_r(v60, ceq_r(v120, R([vdupq_n_u32(0); 1])), splat(if v95 { u32::MAX } else { 0 }));
								v109 = v122;
								break 'b18;
							} else {
								v109 = splat(if v95 { u32::MAX } else { 0 });
								break 'b18;
							}
						}
						'b22: {
							v110 = v109;
							v111 = and_r(v60, v110);
							v112 = any(&v111);
							if v112 {
								v127 = v88.wrapping_add((((160u32.wrapping_add(v44) as u64)).wrapping_mul(4u64)));
								v128 = (((v127 as u64)) as *const u32).read_unaligned();
								(((v127 as u64)) as *mut u32).write_unaligned(v128.wrapping_add(1u32));
								break 'b22;
							} else {
								break 'b22;
							}
						}
						'b25: {
							v133 = bic_r(v60, v110);
							if v112 {
								v138 = a1.wrapping_add((((v81.wrapping_mul(v48) as u64)).wrapping_mul(4u64)));
								v142 = ic6522e35bd8f6f52(cx, fp.wrapping_add(20480), v111, v51, v138, a2.wrapping_add(((v81.wrapping_mul(v50) as u64))), v88, v89);
								v145 = v142;
								break 'b25;
							} else {
								v145 = v43;
								break 'b25;
							}
						}
						v147 = (words1(bsl_r(v133, splat(0u32 as u32), splat(v145 as u32)))[first(&v60) & 7] as u32);
						i85a55303f8996ecd(cx, fp.wrapping_add(20480), v60, v88, v147);
						if v61 {
							v150 = v81.wrapping_add(1u32);
							if v61 {
								if ((v150 < v46)) {
									v81 = v150;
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
		if8b3e8c18ebdcca6(cx, fp.wrapping_add(20480), v60);
		return ;
	} else {
		return ;
	}
}

