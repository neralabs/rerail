//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, improper_ctypes_definitions, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use rerail_ukl_lanes::sve2::sve2::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::sve2::w8::*;
use super::shared::*;

/// `k0_pass_header_inner`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i088bd5988c02fea9(cx: &Cx, fp: *mut u8, k: R<2>, a27: u32, a28: R<2>) {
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
	let mut v41: R<2>;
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
	let mut v139: R<2>;
	let mut v144: u32;
	let mut v146: R<2>;
	let mut v147: R<2>;
	let mut v148: R<2>;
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
	i10479d4debb85a5b(cx, fp.wrapping_add(20480), v41);
	v100 = (fp as u64).wrapping_add(37376);
	core::ptr::copy((v100 as u64) as *const u8, (v98 as u64) as *mut u8, 176);
	core::ptr::copy((v98 as u64) as *const u8, (v97 as u64) as *mut u8, 176);
	v104 = (((v98.wrapping_add(0u64) as u64)) as *const u64).read_unaligned();
	v105 = ia215259217eebe44(cx, fp.wrapping_add(20480), v41, a27);
	if ((v105 == 4294967295u32)) {
		return ;
	} else {
		'b5: {
			v109 = i6506bd37c82c5674(cx, fp.wrapping_add(20480), v41, v105);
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
						v160 = ic615d51c72033cfa(cx, fp.wrapping_add(20480), v148, v97, v159);
						(((v160.wrapping_add(344u64) as u64)) as *mut u32).write_unaligned(3u32);
						v163 = (((v158 as u64)) as *const u32).read_unaligned();
						v164 = ic615d51c72033cfa(cx, fp.wrapping_add(20480), v148, v97, v163);
						(((v164.wrapping_add(348u64) as u64)) as *mut u32).write_unaligned(0u32);
						v167 = (((v158 as u64)) as *const u32).read_unaligned();
						v168 = ic615d51c72033cfa(cx, fp.wrapping_add(20480), v148, v97, v167);
						(((v168.wrapping_add(352u64) as u64)) as *mut u32).write_unaligned(0u32);
						v171 = (((v158 as u64)) as *const u32).read_unaligned();
						v172 = ic615d51c72033cfa(cx, fp.wrapping_add(20480), v148, v97, v171);
						(((v172.wrapping_add(356u64) as u64)) as *mut u32).write_unaligned(0u32);
						v175 = (((v158 as u64)) as *const u32).read_unaligned();
						v176 = ic615d51c72033cfa(cx, fp.wrapping_add(20480), v148, v97, v175);
						(((v176.wrapping_add(360u64) as u64)) as *mut u32).write_unaligned(0u32);
						v179 = (((v158 as u64)) as *const u32).read_unaligned();
						v180 = ic615d51c72033cfa(cx, fp.wrapping_add(20480), v148, v97, v179);
						(((v180.wrapping_add(364u64) as u64)) as *mut u32).write_unaligned(0u32);
						v183 = (((v158 as u64)) as *const u32).read_unaligned();
						v184 = ic615d51c72033cfa(cx, fp.wrapping_add(20480), v148, v97, v183);
						(((v184.wrapping_add(368u64) as u64)) as *mut u32).write_unaligned(0u32);
						v187 = (((v158 as u64)) as *const u32).read_unaligned();
						v188 = ic615d51c72033cfa(cx, fp.wrapping_add(20480), v148, v97, v187);
						(((v188.wrapping_add(372u64) as u64)) as *mut u32).write_unaligned(0u32);
						v191 = (((v158 as u64)) as *const u32).read_unaligned();
						v192 = ic615d51c72033cfa(cx, fp.wrapping_add(20480), v148, v97, v191);
						(((v192.wrapping_add(376u64) as u64)) as *mut u32).write_unaligned(0u32);
						v195 = (((v158 as u64)) as *const u32).read_unaligned();
						v196 = ic615d51c72033cfa(cx, fp.wrapping_add(20480), v148, v97, v195);
						(((v196.wrapping_add(380u64) as u64)) as *mut u32).write_unaligned(0u32);
						v199 = (((v158 as u64)) as *const u32).read_unaligned();
						v200 = ic615d51c72033cfa(cx, fp.wrapping_add(20480), v148, v97, v199);
						(((v200.wrapping_add(384u64) as u64)) as *mut u32).write_unaligned(0u32);
						v203 = (((v158 as u64)) as *const u32).read_unaligned();
						v204 = ic615d51c72033cfa(cx, fp.wrapping_add(20480), v148, v97, v203);
						(((v204.wrapping_add(388u64) as u64)) as *mut u32).write_unaligned(0u32);
						v207 = (((v158 as u64)) as *const u32).read_unaligned();
						v208 = ic615d51c72033cfa(cx, fp.wrapping_add(20480), v148, v97, v207);
						(((v208.wrapping_add(392u64) as u64)) as *mut u32).write_unaligned(131328u32);
						v211 = (((v158 as u64)) as *const u32).read_unaligned();
						v212 = ic615d51c72033cfa(cx, fp.wrapping_add(20480), v148, v97, v211);
						(((v212.wrapping_add(396u64) as u64)) as *mut u32).write_unaligned(0u32);
						v215 = (((v158 as u64)) as *const u32).read_unaligned();
						v216 = ic615d51c72033cfa(cx, fp.wrapping_add(20480), v148, v97, v215);
						(((v216.wrapping_add(400u64) as u64)) as *mut u32).write_unaligned(0u32);
						v219 = (((v158 as u64)) as *const u32).read_unaligned();
						v220 = ic615d51c72033cfa(cx, fp.wrapping_add(20480), v148, v97, v219);
						(((v220.wrapping_add(404u64) as u64)) as *mut u32).write_unaligned(0u32);
						v223 = (((v158 as u64)) as *const u32).read_unaligned();
						v224 = ic615d51c72033cfa(cx, fp.wrapping_add(20480), v148, v97, v223);
						(((v224.wrapping_add(408u64) as u64)) as *mut u32).write_unaligned(0u32);
						v227 = (((v158 as u64)) as *const u32).read_unaligned();
						v228 = ic615d51c72033cfa(cx, fp.wrapping_add(20480), v148, v97, v227);
						(((v228.wrapping_add(412u64) as u64)) as *mut u32).write_unaligned(0u32);
						v231 = (((v158 as u64)) as *const u32).read_unaligned();
						v232 = ic615d51c72033cfa(cx, fp.wrapping_add(20480), v148, v97, v231);
						(((v232.wrapping_add(416u64) as u64)) as *mut u32).write_unaligned(0u32);
						v235 = (((v158 as u64)) as *const u32).read_unaligned();
						v236 = ic615d51c72033cfa(cx, fp.wrapping_add(20480), v148, v97, v235);
						(((v236.wrapping_add(420u64) as u64)) as *mut u32).write_unaligned(0u32);
						v239 = (((v158 as u64)) as *const u32).read_unaligned();
						v240 = ic615d51c72033cfa(cx, fp.wrapping_add(20480), v148, v97, v239);
						(((v240.wrapping_add(424u64) as u64)) as *mut u32).write_unaligned(0u32);
						v243 = (((v158 as u64)) as *const u32).read_unaligned();
						v244 = ic615d51c72033cfa(cx, fp.wrapping_add(20480), v148, v97, v243);
						(((v244.wrapping_add(428u64) as u64)) as *mut u32).write_unaligned(0u32);
						v247 = (((v158 as u64)) as *const u32).read_unaligned();
						v248 = ic615d51c72033cfa(cx, fp.wrapping_add(20480), v148, v97, v247);
						(((v248.wrapping_add(432u64) as u64)) as *mut u32).write_unaligned(0u32);
						v251 = (((v158 as u64)) as *const u32).read_unaligned();
						v252 = ic615d51c72033cfa(cx, fp.wrapping_add(20480), v148, v97, v251);
						(((v252.wrapping_add(436u64) as u64)) as *mut u32).write_unaligned(0u32);
						v255 = (((v158 as u64)) as *const u32).read_unaligned();
						v256 = ic615d51c72033cfa(cx, fp.wrapping_add(20480), v148, v97, v255);
						(((v256.wrapping_add(440u64) as u64)) as *mut u32).write_unaligned(0u32);
						v259 = (((v158 as u64)) as *const u32).read_unaligned();
						v260 = ic615d51c72033cfa(cx, fp.wrapping_add(20480), v148, v97, v259);
						(((v260.wrapping_add(444u64) as u64)) as *mut u32).write_unaligned(0u32);
						v263 = (((v158 as u64)) as *const u32).read_unaligned();
						v264 = ic615d51c72033cfa(cx, fp.wrapping_add(20480), v148, v97, v263);
						(((v264.wrapping_add(448u64) as u64)) as *mut u32).write_unaligned(0u32);
						v267 = (((v158 as u64)) as *const u32).read_unaligned();
						v268 = ic615d51c72033cfa(cx, fp.wrapping_add(20480), v148, v97, v267);
						(((v268.wrapping_add(452u64) as u64)) as *mut u32).write_unaligned(0u32);
						v271 = (((v158 as u64)) as *const u32).read_unaligned();
						v272 = ic615d51c72033cfa(cx, fp.wrapping_add(20480), v148, v97, v271);
						(((v272.wrapping_add(456u64) as u64)) as *mut u32).write_unaligned(0u32);
						v275 = (((v158 as u64)) as *const u32).read_unaligned();
						v276 = ic615d51c72033cfa(cx, fp.wrapping_add(20480), v148, v97, v275);
						(((v276.wrapping_add(460u64) as u64)) as *mut u32).write_unaligned(0u32);
						v279 = (((v158 as u64)) as *const u32).read_unaligned();
						v280 = ic615d51c72033cfa(cx, fp.wrapping_add(20480), v148, v97, v279);
						(((v280.wrapping_add(464u64) as u64)) as *mut u32).write_unaligned(0u32);
						v283 = (((v158 as u64)) as *const u32).read_unaligned();
						v284 = ic615d51c72033cfa(cx, fp.wrapping_add(20480), v148, v97, v283);
						(((v284.wrapping_add(468u64) as u64)) as *mut u32).write_unaligned(0u32);
						v287 = (((v158 as u64)) as *const u32).read_unaligned();
						v288 = ic615d51c72033cfa(cx, fp.wrapping_add(20480), v148, v97, v287);
						v289 = (((v158 as u64)) as *const u32).read_unaligned();
						v290 = i20da52abc35fd108(cx, fp.wrapping_add(20480), v148, v104, v289);
						v292 = (((v290.wrapping_add(24u64) as u64)) as *const u64).read_unaligned();
						i2fbb0bc42e9d9057(cx, fp.wrapping_add(20480), v148, v288, v292);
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
						v303 = ic615d51c72033cfa(cx, fp.wrapping_add(20480), v148, v97, v302);
						(((v303.wrapping_add(344u64) as u64)) as *mut u32).write_unaligned(6u32);
						v306 = (((v301 as u64)) as *const u32).read_unaligned();
						v307 = ic615d51c72033cfa(cx, fp.wrapping_add(20480), v148, v97, v306);
						(((v307.wrapping_add(348u64) as u64)) as *mut u32).write_unaligned(0u32);
						v310 = (((v301 as u64)) as *const u32).read_unaligned();
						v311 = ic615d51c72033cfa(cx, fp.wrapping_add(20480), v148, v97, v310);
						(((v311.wrapping_add(352u64) as u64)) as *mut u32).write_unaligned(0u32);
						v314 = (((v301 as u64)) as *const u32).read_unaligned();
						v315 = ic615d51c72033cfa(cx, fp.wrapping_add(20480), v148, v97, v314);
						(((v315.wrapping_add(356u64) as u64)) as *mut u32).write_unaligned(0u32);
						v318 = (((v301 as u64)) as *const u32).read_unaligned();
						v319 = ic615d51c72033cfa(cx, fp.wrapping_add(20480), v148, v97, v318);
						(((v319.wrapping_add(360u64) as u64)) as *mut u32).write_unaligned(0u32);
						v322 = (((v301 as u64)) as *const u32).read_unaligned();
						v323 = ic615d51c72033cfa(cx, fp.wrapping_add(20480), v148, v97, v322);
						(((v323.wrapping_add(364u64) as u64)) as *mut u32).write_unaligned(0u32);
						v326 = (((v301 as u64)) as *const u32).read_unaligned();
						v327 = ic615d51c72033cfa(cx, fp.wrapping_add(20480), v148, v97, v326);
						(((v327.wrapping_add(368u64) as u64)) as *mut u32).write_unaligned(0u32);
						v330 = (((v301 as u64)) as *const u32).read_unaligned();
						v331 = ic615d51c72033cfa(cx, fp.wrapping_add(20480), v148, v97, v330);
						(((v331.wrapping_add(372u64) as u64)) as *mut u32).write_unaligned(0u32);
						v334 = (((v301 as u64)) as *const u32).read_unaligned();
						v335 = ic615d51c72033cfa(cx, fp.wrapping_add(20480), v148, v97, v334);
						(((v335.wrapping_add(376u64) as u64)) as *mut u32).write_unaligned(0u32);
						v338 = (((v301 as u64)) as *const u32).read_unaligned();
						v339 = ic615d51c72033cfa(cx, fp.wrapping_add(20480), v148, v97, v338);
						(((v339.wrapping_add(380u64) as u64)) as *mut u32).write_unaligned(0u32);
						v342 = (((v301 as u64)) as *const u32).read_unaligned();
						v343 = ic615d51c72033cfa(cx, fp.wrapping_add(20480), v148, v97, v342);
						(((v343.wrapping_add(384u64) as u64)) as *mut u32).write_unaligned(0u32);
						v346 = (((v301 as u64)) as *const u32).read_unaligned();
						v347 = ic615d51c72033cfa(cx, fp.wrapping_add(20480), v148, v97, v346);
						(((v347.wrapping_add(388u64) as u64)) as *mut u32).write_unaligned(0u32);
						v350 = (((v301 as u64)) as *const u32).read_unaligned();
						v351 = ic615d51c72033cfa(cx, fp.wrapping_add(20480), v148, v97, v350);
						(((v351.wrapping_add(392u64) as u64)) as *mut u32).write_unaligned(50462976u32);
						v354 = (((v301 as u64)) as *const u32).read_unaligned();
						v355 = ic615d51c72033cfa(cx, fp.wrapping_add(20480), v148, v97, v354);
						(((v355.wrapping_add(396u64) as u64)) as *mut u32).write_unaligned(1284u32);
						v358 = (((v301 as u64)) as *const u32).read_unaligned();
						v359 = ic615d51c72033cfa(cx, fp.wrapping_add(20480), v148, v97, v358);
						(((v359.wrapping_add(400u64) as u64)) as *mut u32).write_unaligned(0u32);
						v362 = (((v301 as u64)) as *const u32).read_unaligned();
						v363 = ic615d51c72033cfa(cx, fp.wrapping_add(20480), v148, v97, v362);
						(((v363.wrapping_add(404u64) as u64)) as *mut u32).write_unaligned(0u32);
						v366 = (((v301 as u64)) as *const u32).read_unaligned();
						v367 = ic615d51c72033cfa(cx, fp.wrapping_add(20480), v148, v97, v366);
						(((v367.wrapping_add(408u64) as u64)) as *mut u32).write_unaligned(0u32);
						v370 = (((v301 as u64)) as *const u32).read_unaligned();
						v371 = ic615d51c72033cfa(cx, fp.wrapping_add(20480), v148, v97, v370);
						(((v371.wrapping_add(412u64) as u64)) as *mut u32).write_unaligned(0u32);
						v374 = (((v301 as u64)) as *const u32).read_unaligned();
						v375 = ic615d51c72033cfa(cx, fp.wrapping_add(20480), v148, v97, v374);
						(((v375.wrapping_add(416u64) as u64)) as *mut u32).write_unaligned(0u32);
						v378 = (((v301 as u64)) as *const u32).read_unaligned();
						v379 = ic615d51c72033cfa(cx, fp.wrapping_add(20480), v148, v97, v378);
						(((v379.wrapping_add(420u64) as u64)) as *mut u32).write_unaligned(0u32);
						v382 = (((v301 as u64)) as *const u32).read_unaligned();
						v383 = ic615d51c72033cfa(cx, fp.wrapping_add(20480), v148, v97, v382);
						(((v383.wrapping_add(424u64) as u64)) as *mut u32).write_unaligned(0u32);
						v386 = (((v301 as u64)) as *const u32).read_unaligned();
						v387 = ic615d51c72033cfa(cx, fp.wrapping_add(20480), v148, v97, v386);
						(((v387.wrapping_add(428u64) as u64)) as *mut u32).write_unaligned(0u32);
						v390 = (((v301 as u64)) as *const u32).read_unaligned();
						v391 = ic615d51c72033cfa(cx, fp.wrapping_add(20480), v148, v97, v390);
						(((v391.wrapping_add(432u64) as u64)) as *mut u32).write_unaligned(0u32);
						v394 = (((v301 as u64)) as *const u32).read_unaligned();
						v395 = ic615d51c72033cfa(cx, fp.wrapping_add(20480), v148, v97, v394);
						(((v395.wrapping_add(436u64) as u64)) as *mut u32).write_unaligned(0u32);
						v398 = (((v301 as u64)) as *const u32).read_unaligned();
						v399 = ic615d51c72033cfa(cx, fp.wrapping_add(20480), v148, v97, v398);
						(((v399.wrapping_add(440u64) as u64)) as *mut u32).write_unaligned(0u32);
						v402 = (((v301 as u64)) as *const u32).read_unaligned();
						v403 = ic615d51c72033cfa(cx, fp.wrapping_add(20480), v148, v97, v402);
						(((v403.wrapping_add(444u64) as u64)) as *mut u32).write_unaligned(0u32);
						v406 = (((v301 as u64)) as *const u32).read_unaligned();
						v407 = ic615d51c72033cfa(cx, fp.wrapping_add(20480), v148, v97, v406);
						(((v407.wrapping_add(448u64) as u64)) as *mut u32).write_unaligned(0u32);
						v410 = (((v301 as u64)) as *const u32).read_unaligned();
						v411 = ic615d51c72033cfa(cx, fp.wrapping_add(20480), v148, v97, v410);
						(((v411.wrapping_add(452u64) as u64)) as *mut u32).write_unaligned(0u32);
						v414 = (((v301 as u64)) as *const u32).read_unaligned();
						v415 = ic615d51c72033cfa(cx, fp.wrapping_add(20480), v148, v97, v414);
						(((v415.wrapping_add(456u64) as u64)) as *mut u32).write_unaligned(0u32);
						v418 = (((v301 as u64)) as *const u32).read_unaligned();
						v419 = ic615d51c72033cfa(cx, fp.wrapping_add(20480), v148, v97, v418);
						(((v419.wrapping_add(460u64) as u64)) as *mut u32).write_unaligned(0u32);
						v422 = (((v301 as u64)) as *const u32).read_unaligned();
						v423 = ic615d51c72033cfa(cx, fp.wrapping_add(20480), v148, v97, v422);
						(((v423.wrapping_add(464u64) as u64)) as *mut u32).write_unaligned(0u32);
						v426 = (((v301 as u64)) as *const u32).read_unaligned();
						v427 = ic615d51c72033cfa(cx, fp.wrapping_add(20480), v148, v97, v426);
						(((v427.wrapping_add(468u64) as u64)) as *mut u32).write_unaligned(0u32);
						v430 = (((v301 as u64)) as *const u32).read_unaligned();
						v431 = ic615d51c72033cfa(cx, fp.wrapping_add(20480), v148, v97, v430);
						v432 = (((v301 as u64)) as *const u32).read_unaligned();
						v433 = i20da52abc35fd108(cx, fp.wrapping_add(20480), v148, v104, v432);
						v435 = (((v433.wrapping_add(24u64) as u64)) as *const u64).read_unaligned();
						i2fbb0bc42e9d9057(cx, fp.wrapping_add(20480), v148, v431, v435);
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
						v446 = ic615d51c72033cfa(cx, fp.wrapping_add(20480), v148, v97, v445);
						(((v446.wrapping_add(344u64) as u64)) as *mut u32).write_unaligned(6u32);
						v449 = (((v444 as u64)) as *const u32).read_unaligned();
						v450 = ic615d51c72033cfa(cx, fp.wrapping_add(20480), v148, v97, v449);
						(((v450.wrapping_add(348u64) as u64)) as *mut u32).write_unaligned(0u32);
						v453 = (((v444 as u64)) as *const u32).read_unaligned();
						v454 = ic615d51c72033cfa(cx, fp.wrapping_add(20480), v148, v97, v453);
						(((v454.wrapping_add(352u64) as u64)) as *mut u32).write_unaligned(0u32);
						v457 = (((v444 as u64)) as *const u32).read_unaligned();
						v458 = ic615d51c72033cfa(cx, fp.wrapping_add(20480), v148, v97, v457);
						(((v458.wrapping_add(356u64) as u64)) as *mut u32).write_unaligned(0u32);
						v461 = (((v444 as u64)) as *const u32).read_unaligned();
						v462 = ic615d51c72033cfa(cx, fp.wrapping_add(20480), v148, v97, v461);
						(((v462.wrapping_add(360u64) as u64)) as *mut u32).write_unaligned(0u32);
						v465 = (((v444 as u64)) as *const u32).read_unaligned();
						v466 = ic615d51c72033cfa(cx, fp.wrapping_add(20480), v148, v97, v465);
						(((v466.wrapping_add(364u64) as u64)) as *mut u32).write_unaligned(0u32);
						v469 = (((v444 as u64)) as *const u32).read_unaligned();
						v470 = ic615d51c72033cfa(cx, fp.wrapping_add(20480), v148, v97, v469);
						(((v470.wrapping_add(368u64) as u64)) as *mut u32).write_unaligned(0u32);
						v473 = (((v444 as u64)) as *const u32).read_unaligned();
						v474 = ic615d51c72033cfa(cx, fp.wrapping_add(20480), v148, v97, v473);
						(((v474.wrapping_add(372u64) as u64)) as *mut u32).write_unaligned(0u32);
						v477 = (((v444 as u64)) as *const u32).read_unaligned();
						v478 = ic615d51c72033cfa(cx, fp.wrapping_add(20480), v148, v97, v477);
						(((v478.wrapping_add(376u64) as u64)) as *mut u32).write_unaligned(0u32);
						v481 = (((v444 as u64)) as *const u32).read_unaligned();
						v482 = ic615d51c72033cfa(cx, fp.wrapping_add(20480), v148, v97, v481);
						(((v482.wrapping_add(380u64) as u64)) as *mut u32).write_unaligned(0u32);
						v485 = (((v444 as u64)) as *const u32).read_unaligned();
						v486 = ic615d51c72033cfa(cx, fp.wrapping_add(20480), v148, v97, v485);
						(((v486.wrapping_add(384u64) as u64)) as *mut u32).write_unaligned(0u32);
						v489 = (((v444 as u64)) as *const u32).read_unaligned();
						v490 = ic615d51c72033cfa(cx, fp.wrapping_add(20480), v148, v97, v489);
						(((v490.wrapping_add(388u64) as u64)) as *mut u32).write_unaligned(0u32);
						v493 = (((v444 as u64)) as *const u32).read_unaligned();
						v494 = ic615d51c72033cfa(cx, fp.wrapping_add(20480), v148, v97, v493);
						(((v494.wrapping_add(392u64) as u64)) as *mut u32).write_unaligned(50462976u32);
						v497 = (((v444 as u64)) as *const u32).read_unaligned();
						v498 = ic615d51c72033cfa(cx, fp.wrapping_add(20480), v148, v97, v497);
						(((v498.wrapping_add(396u64) as u64)) as *mut u32).write_unaligned(1284u32);
						v501 = (((v444 as u64)) as *const u32).read_unaligned();
						v502 = ic615d51c72033cfa(cx, fp.wrapping_add(20480), v148, v97, v501);
						(((v502.wrapping_add(400u64) as u64)) as *mut u32).write_unaligned(0u32);
						v505 = (((v444 as u64)) as *const u32).read_unaligned();
						v506 = ic615d51c72033cfa(cx, fp.wrapping_add(20480), v148, v97, v505);
						(((v506.wrapping_add(404u64) as u64)) as *mut u32).write_unaligned(0u32);
						v509 = (((v444 as u64)) as *const u32).read_unaligned();
						v510 = ic615d51c72033cfa(cx, fp.wrapping_add(20480), v148, v97, v509);
						(((v510.wrapping_add(408u64) as u64)) as *mut u32).write_unaligned(0u32);
						v513 = (((v444 as u64)) as *const u32).read_unaligned();
						v514 = ic615d51c72033cfa(cx, fp.wrapping_add(20480), v148, v97, v513);
						(((v514.wrapping_add(412u64) as u64)) as *mut u32).write_unaligned(0u32);
						v517 = (((v444 as u64)) as *const u32).read_unaligned();
						v518 = ic615d51c72033cfa(cx, fp.wrapping_add(20480), v148, v97, v517);
						(((v518.wrapping_add(416u64) as u64)) as *mut u32).write_unaligned(0u32);
						v521 = (((v444 as u64)) as *const u32).read_unaligned();
						v522 = ic615d51c72033cfa(cx, fp.wrapping_add(20480), v148, v97, v521);
						(((v522.wrapping_add(420u64) as u64)) as *mut u32).write_unaligned(0u32);
						v525 = (((v444 as u64)) as *const u32).read_unaligned();
						v526 = ic615d51c72033cfa(cx, fp.wrapping_add(20480), v148, v97, v525);
						(((v526.wrapping_add(424u64) as u64)) as *mut u32).write_unaligned(0u32);
						v529 = (((v444 as u64)) as *const u32).read_unaligned();
						v530 = ic615d51c72033cfa(cx, fp.wrapping_add(20480), v148, v97, v529);
						(((v530.wrapping_add(428u64) as u64)) as *mut u32).write_unaligned(0u32);
						v533 = (((v444 as u64)) as *const u32).read_unaligned();
						v534 = ic615d51c72033cfa(cx, fp.wrapping_add(20480), v148, v97, v533);
						(((v534.wrapping_add(432u64) as u64)) as *mut u32).write_unaligned(0u32);
						v537 = (((v444 as u64)) as *const u32).read_unaligned();
						v538 = ic615d51c72033cfa(cx, fp.wrapping_add(20480), v148, v97, v537);
						(((v538.wrapping_add(436u64) as u64)) as *mut u32).write_unaligned(0u32);
						v541 = (((v444 as u64)) as *const u32).read_unaligned();
						v542 = ic615d51c72033cfa(cx, fp.wrapping_add(20480), v148, v97, v541);
						(((v542.wrapping_add(440u64) as u64)) as *mut u32).write_unaligned(0u32);
						v545 = (((v444 as u64)) as *const u32).read_unaligned();
						v546 = ic615d51c72033cfa(cx, fp.wrapping_add(20480), v148, v97, v545);
						(((v546.wrapping_add(444u64) as u64)) as *mut u32).write_unaligned(0u32);
						v549 = (((v444 as u64)) as *const u32).read_unaligned();
						v550 = ic615d51c72033cfa(cx, fp.wrapping_add(20480), v148, v97, v549);
						(((v550.wrapping_add(448u64) as u64)) as *mut u32).write_unaligned(0u32);
						v553 = (((v444 as u64)) as *const u32).read_unaligned();
						v554 = ic615d51c72033cfa(cx, fp.wrapping_add(20480), v148, v97, v553);
						(((v554.wrapping_add(452u64) as u64)) as *mut u32).write_unaligned(0u32);
						v557 = (((v444 as u64)) as *const u32).read_unaligned();
						v558 = ic615d51c72033cfa(cx, fp.wrapping_add(20480), v148, v97, v557);
						(((v558.wrapping_add(456u64) as u64)) as *mut u32).write_unaligned(0u32);
						v561 = (((v444 as u64)) as *const u32).read_unaligned();
						v562 = ic615d51c72033cfa(cx, fp.wrapping_add(20480), v148, v97, v561);
						(((v562.wrapping_add(460u64) as u64)) as *mut u32).write_unaligned(0u32);
						v565 = (((v444 as u64)) as *const u32).read_unaligned();
						v566 = ic615d51c72033cfa(cx, fp.wrapping_add(20480), v148, v97, v565);
						(((v566.wrapping_add(464u64) as u64)) as *mut u32).write_unaligned(0u32);
						v569 = (((v444 as u64)) as *const u32).read_unaligned();
						v570 = ic615d51c72033cfa(cx, fp.wrapping_add(20480), v148, v97, v569);
						(((v570.wrapping_add(468u64) as u64)) as *mut u32).write_unaligned(0u32);
						v573 = (((v444 as u64)) as *const u32).read_unaligned();
						v574 = ic615d51c72033cfa(cx, fp.wrapping_add(20480), v148, v97, v573);
						v575 = (((v444 as u64)) as *const u32).read_unaligned();
						v576 = i20da52abc35fd108(cx, fp.wrapping_add(20480), v148, v104, v575);
						v578 = (((v576.wrapping_add(24u64) as u64)) as *const u64).read_unaligned();
						i2fbb0bc42e9d9057(cx, fp.wrapping_add(20480), v148, v574, v578);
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
						v589 = ic615d51c72033cfa(cx, fp.wrapping_add(20480), v148, v97, v588);
						(((v589.wrapping_add(344u64) as u64)) as *mut u32).write_unaligned(3u32);
						v592 = (((v587 as u64)) as *const u32).read_unaligned();
						v593 = ic615d51c72033cfa(cx, fp.wrapping_add(20480), v148, v97, v592);
						(((v593.wrapping_add(348u64) as u64)) as *mut u32).write_unaligned(0u32);
						v596 = (((v587 as u64)) as *const u32).read_unaligned();
						v597 = ic615d51c72033cfa(cx, fp.wrapping_add(20480), v148, v97, v596);
						(((v597.wrapping_add(352u64) as u64)) as *mut u32).write_unaligned(0u32);
						v600 = (((v587 as u64)) as *const u32).read_unaligned();
						v601 = ic615d51c72033cfa(cx, fp.wrapping_add(20480), v148, v97, v600);
						(((v601.wrapping_add(356u64) as u64)) as *mut u32).write_unaligned(0u32);
						v604 = (((v587 as u64)) as *const u32).read_unaligned();
						v605 = ic615d51c72033cfa(cx, fp.wrapping_add(20480), v148, v97, v604);
						(((v605.wrapping_add(360u64) as u64)) as *mut u32).write_unaligned(0u32);
						v608 = (((v587 as u64)) as *const u32).read_unaligned();
						v609 = ic615d51c72033cfa(cx, fp.wrapping_add(20480), v148, v97, v608);
						(((v609.wrapping_add(364u64) as u64)) as *mut u32).write_unaligned(0u32);
						v612 = (((v587 as u64)) as *const u32).read_unaligned();
						v613 = ic615d51c72033cfa(cx, fp.wrapping_add(20480), v148, v97, v612);
						(((v613.wrapping_add(368u64) as u64)) as *mut u32).write_unaligned(0u32);
						v616 = (((v587 as u64)) as *const u32).read_unaligned();
						v617 = ic615d51c72033cfa(cx, fp.wrapping_add(20480), v148, v97, v616);
						(((v617.wrapping_add(372u64) as u64)) as *mut u32).write_unaligned(0u32);
						v620 = (((v587 as u64)) as *const u32).read_unaligned();
						v621 = ic615d51c72033cfa(cx, fp.wrapping_add(20480), v148, v97, v620);
						(((v621.wrapping_add(376u64) as u64)) as *mut u32).write_unaligned(0u32);
						v624 = (((v587 as u64)) as *const u32).read_unaligned();
						v625 = ic615d51c72033cfa(cx, fp.wrapping_add(20480), v148, v97, v624);
						(((v625.wrapping_add(380u64) as u64)) as *mut u32).write_unaligned(0u32);
						v628 = (((v587 as u64)) as *const u32).read_unaligned();
						v629 = ic615d51c72033cfa(cx, fp.wrapping_add(20480), v148, v97, v628);
						(((v629.wrapping_add(384u64) as u64)) as *mut u32).write_unaligned(0u32);
						v632 = (((v587 as u64)) as *const u32).read_unaligned();
						v633 = ic615d51c72033cfa(cx, fp.wrapping_add(20480), v148, v97, v632);
						(((v633.wrapping_add(388u64) as u64)) as *mut u32).write_unaligned(0u32);
						v636 = (((v587 as u64)) as *const u32).read_unaligned();
						v637 = ic615d51c72033cfa(cx, fp.wrapping_add(20480), v148, v97, v636);
						(((v637.wrapping_add(392u64) as u64)) as *mut u32).write_unaligned(131328u32);
						v640 = (((v587 as u64)) as *const u32).read_unaligned();
						v641 = ic615d51c72033cfa(cx, fp.wrapping_add(20480), v148, v97, v640);
						(((v641.wrapping_add(396u64) as u64)) as *mut u32).write_unaligned(0u32);
						v644 = (((v587 as u64)) as *const u32).read_unaligned();
						v645 = ic615d51c72033cfa(cx, fp.wrapping_add(20480), v148, v97, v644);
						(((v645.wrapping_add(400u64) as u64)) as *mut u32).write_unaligned(0u32);
						v648 = (((v587 as u64)) as *const u32).read_unaligned();
						v649 = ic615d51c72033cfa(cx, fp.wrapping_add(20480), v148, v97, v648);
						(((v649.wrapping_add(404u64) as u64)) as *mut u32).write_unaligned(0u32);
						v652 = (((v587 as u64)) as *const u32).read_unaligned();
						v653 = ic615d51c72033cfa(cx, fp.wrapping_add(20480), v148, v97, v652);
						(((v653.wrapping_add(408u64) as u64)) as *mut u32).write_unaligned(0u32);
						v656 = (((v587 as u64)) as *const u32).read_unaligned();
						v657 = ic615d51c72033cfa(cx, fp.wrapping_add(20480), v148, v97, v656);
						(((v657.wrapping_add(412u64) as u64)) as *mut u32).write_unaligned(0u32);
						v660 = (((v587 as u64)) as *const u32).read_unaligned();
						v661 = ic615d51c72033cfa(cx, fp.wrapping_add(20480), v148, v97, v660);
						(((v661.wrapping_add(416u64) as u64)) as *mut u32).write_unaligned(0u32);
						v664 = (((v587 as u64)) as *const u32).read_unaligned();
						v665 = ic615d51c72033cfa(cx, fp.wrapping_add(20480), v148, v97, v664);
						(((v665.wrapping_add(420u64) as u64)) as *mut u32).write_unaligned(0u32);
						v668 = (((v587 as u64)) as *const u32).read_unaligned();
						v669 = ic615d51c72033cfa(cx, fp.wrapping_add(20480), v148, v97, v668);
						(((v669.wrapping_add(424u64) as u64)) as *mut u32).write_unaligned(0u32);
						v672 = (((v587 as u64)) as *const u32).read_unaligned();
						v673 = ic615d51c72033cfa(cx, fp.wrapping_add(20480), v148, v97, v672);
						(((v673.wrapping_add(428u64) as u64)) as *mut u32).write_unaligned(0u32);
						v676 = (((v587 as u64)) as *const u32).read_unaligned();
						v677 = ic615d51c72033cfa(cx, fp.wrapping_add(20480), v148, v97, v676);
						(((v677.wrapping_add(432u64) as u64)) as *mut u32).write_unaligned(0u32);
						v680 = (((v587 as u64)) as *const u32).read_unaligned();
						v681 = ic615d51c72033cfa(cx, fp.wrapping_add(20480), v148, v97, v680);
						(((v681.wrapping_add(436u64) as u64)) as *mut u32).write_unaligned(0u32);
						v684 = (((v587 as u64)) as *const u32).read_unaligned();
						v685 = ic615d51c72033cfa(cx, fp.wrapping_add(20480), v148, v97, v684);
						(((v685.wrapping_add(440u64) as u64)) as *mut u32).write_unaligned(0u32);
						v688 = (((v587 as u64)) as *const u32).read_unaligned();
						v689 = ic615d51c72033cfa(cx, fp.wrapping_add(20480), v148, v97, v688);
						(((v689.wrapping_add(444u64) as u64)) as *mut u32).write_unaligned(0u32);
						v692 = (((v587 as u64)) as *const u32).read_unaligned();
						v693 = ic615d51c72033cfa(cx, fp.wrapping_add(20480), v148, v97, v692);
						(((v693.wrapping_add(448u64) as u64)) as *mut u32).write_unaligned(0u32);
						v696 = (((v587 as u64)) as *const u32).read_unaligned();
						v697 = ic615d51c72033cfa(cx, fp.wrapping_add(20480), v148, v97, v696);
						(((v697.wrapping_add(452u64) as u64)) as *mut u32).write_unaligned(0u32);
						v700 = (((v587 as u64)) as *const u32).read_unaligned();
						v701 = ic615d51c72033cfa(cx, fp.wrapping_add(20480), v148, v97, v700);
						(((v701.wrapping_add(456u64) as u64)) as *mut u32).write_unaligned(0u32);
						v704 = (((v587 as u64)) as *const u32).read_unaligned();
						v705 = ic615d51c72033cfa(cx, fp.wrapping_add(20480), v148, v97, v704);
						(((v705.wrapping_add(460u64) as u64)) as *mut u32).write_unaligned(0u32);
						v708 = (((v587 as u64)) as *const u32).read_unaligned();
						v709 = ic615d51c72033cfa(cx, fp.wrapping_add(20480), v148, v97, v708);
						(((v709.wrapping_add(464u64) as u64)) as *mut u32).write_unaligned(0u32);
						v712 = (((v587 as u64)) as *const u32).read_unaligned();
						v713 = ic615d51c72033cfa(cx, fp.wrapping_add(20480), v148, v97, v712);
						(((v713.wrapping_add(468u64) as u64)) as *mut u32).write_unaligned(0u32);
						v716 = (((v587 as u64)) as *const u32).read_unaligned();
						v717 = ic615d51c72033cfa(cx, fp.wrapping_add(20480), v148, v97, v716);
						v718 = (((v587 as u64)) as *const u32).read_unaligned();
						v719 = i20da52abc35fd108(cx, fp.wrapping_add(20480), v148, v104, v718);
						v721 = (((v719.wrapping_add(24u64) as u64)) as *const u64).read_unaligned();
						i2fbb0bc42e9d9057(cx, fp.wrapping_add(20480), v148, v717, v721);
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
						v732 = ic615d51c72033cfa(cx, fp.wrapping_add(20480), v148, v97, v731);
						(((v732.wrapping_add(344u64) as u64)) as *mut u32).write_unaligned(3u32);
						v735 = (((v730 as u64)) as *const u32).read_unaligned();
						v736 = ic615d51c72033cfa(cx, fp.wrapping_add(20480), v148, v97, v735);
						(((v736.wrapping_add(348u64) as u64)) as *mut u32).write_unaligned(0u32);
						v739 = (((v730 as u64)) as *const u32).read_unaligned();
						v740 = ic615d51c72033cfa(cx, fp.wrapping_add(20480), v148, v97, v739);
						(((v740.wrapping_add(352u64) as u64)) as *mut u32).write_unaligned(0u32);
						v743 = (((v730 as u64)) as *const u32).read_unaligned();
						v744 = ic615d51c72033cfa(cx, fp.wrapping_add(20480), v148, v97, v743);
						(((v744.wrapping_add(356u64) as u64)) as *mut u32).write_unaligned(0u32);
						v747 = (((v730 as u64)) as *const u32).read_unaligned();
						v748 = ic615d51c72033cfa(cx, fp.wrapping_add(20480), v148, v97, v747);
						(((v748.wrapping_add(360u64) as u64)) as *mut u32).write_unaligned(0u32);
						v751 = (((v730 as u64)) as *const u32).read_unaligned();
						v752 = ic615d51c72033cfa(cx, fp.wrapping_add(20480), v148, v97, v751);
						(((v752.wrapping_add(364u64) as u64)) as *mut u32).write_unaligned(0u32);
						v755 = (((v730 as u64)) as *const u32).read_unaligned();
						v756 = ic615d51c72033cfa(cx, fp.wrapping_add(20480), v148, v97, v755);
						(((v756.wrapping_add(368u64) as u64)) as *mut u32).write_unaligned(0u32);
						v759 = (((v730 as u64)) as *const u32).read_unaligned();
						v760 = ic615d51c72033cfa(cx, fp.wrapping_add(20480), v148, v97, v759);
						(((v760.wrapping_add(372u64) as u64)) as *mut u32).write_unaligned(0u32);
						v763 = (((v730 as u64)) as *const u32).read_unaligned();
						v764 = ic615d51c72033cfa(cx, fp.wrapping_add(20480), v148, v97, v763);
						(((v764.wrapping_add(376u64) as u64)) as *mut u32).write_unaligned(0u32);
						v767 = (((v730 as u64)) as *const u32).read_unaligned();
						v768 = ic615d51c72033cfa(cx, fp.wrapping_add(20480), v148, v97, v767);
						(((v768.wrapping_add(380u64) as u64)) as *mut u32).write_unaligned(0u32);
						v771 = (((v730 as u64)) as *const u32).read_unaligned();
						v772 = ic615d51c72033cfa(cx, fp.wrapping_add(20480), v148, v97, v771);
						(((v772.wrapping_add(384u64) as u64)) as *mut u32).write_unaligned(0u32);
						v775 = (((v730 as u64)) as *const u32).read_unaligned();
						v776 = ic615d51c72033cfa(cx, fp.wrapping_add(20480), v148, v97, v775);
						(((v776.wrapping_add(388u64) as u64)) as *mut u32).write_unaligned(0u32);
						v779 = (((v730 as u64)) as *const u32).read_unaligned();
						v780 = ic615d51c72033cfa(cx, fp.wrapping_add(20480), v148, v97, v779);
						(((v780.wrapping_add(392u64) as u64)) as *mut u32).write_unaligned(131328u32);
						v783 = (((v730 as u64)) as *const u32).read_unaligned();
						v784 = ic615d51c72033cfa(cx, fp.wrapping_add(20480), v148, v97, v783);
						(((v784.wrapping_add(396u64) as u64)) as *mut u32).write_unaligned(0u32);
						v787 = (((v730 as u64)) as *const u32).read_unaligned();
						v788 = ic615d51c72033cfa(cx, fp.wrapping_add(20480), v148, v97, v787);
						(((v788.wrapping_add(400u64) as u64)) as *mut u32).write_unaligned(0u32);
						v791 = (((v730 as u64)) as *const u32).read_unaligned();
						v792 = ic615d51c72033cfa(cx, fp.wrapping_add(20480), v148, v97, v791);
						(((v792.wrapping_add(404u64) as u64)) as *mut u32).write_unaligned(0u32);
						v795 = (((v730 as u64)) as *const u32).read_unaligned();
						v796 = ic615d51c72033cfa(cx, fp.wrapping_add(20480), v148, v97, v795);
						(((v796.wrapping_add(408u64) as u64)) as *mut u32).write_unaligned(0u32);
						v799 = (((v730 as u64)) as *const u32).read_unaligned();
						v800 = ic615d51c72033cfa(cx, fp.wrapping_add(20480), v148, v97, v799);
						(((v800.wrapping_add(412u64) as u64)) as *mut u32).write_unaligned(0u32);
						v803 = (((v730 as u64)) as *const u32).read_unaligned();
						v804 = ic615d51c72033cfa(cx, fp.wrapping_add(20480), v148, v97, v803);
						(((v804.wrapping_add(416u64) as u64)) as *mut u32).write_unaligned(0u32);
						v807 = (((v730 as u64)) as *const u32).read_unaligned();
						v808 = ic615d51c72033cfa(cx, fp.wrapping_add(20480), v148, v97, v807);
						(((v808.wrapping_add(420u64) as u64)) as *mut u32).write_unaligned(0u32);
						v811 = (((v730 as u64)) as *const u32).read_unaligned();
						v812 = ic615d51c72033cfa(cx, fp.wrapping_add(20480), v148, v97, v811);
						(((v812.wrapping_add(424u64) as u64)) as *mut u32).write_unaligned(0u32);
						v815 = (((v730 as u64)) as *const u32).read_unaligned();
						v816 = ic615d51c72033cfa(cx, fp.wrapping_add(20480), v148, v97, v815);
						(((v816.wrapping_add(428u64) as u64)) as *mut u32).write_unaligned(0u32);
						v819 = (((v730 as u64)) as *const u32).read_unaligned();
						v820 = ic615d51c72033cfa(cx, fp.wrapping_add(20480), v148, v97, v819);
						(((v820.wrapping_add(432u64) as u64)) as *mut u32).write_unaligned(0u32);
						v823 = (((v730 as u64)) as *const u32).read_unaligned();
						v824 = ic615d51c72033cfa(cx, fp.wrapping_add(20480), v148, v97, v823);
						(((v824.wrapping_add(436u64) as u64)) as *mut u32).write_unaligned(0u32);
						v827 = (((v730 as u64)) as *const u32).read_unaligned();
						v828 = ic615d51c72033cfa(cx, fp.wrapping_add(20480), v148, v97, v827);
						(((v828.wrapping_add(440u64) as u64)) as *mut u32).write_unaligned(0u32);
						v831 = (((v730 as u64)) as *const u32).read_unaligned();
						v832 = ic615d51c72033cfa(cx, fp.wrapping_add(20480), v148, v97, v831);
						(((v832.wrapping_add(444u64) as u64)) as *mut u32).write_unaligned(0u32);
						v835 = (((v730 as u64)) as *const u32).read_unaligned();
						v836 = ic615d51c72033cfa(cx, fp.wrapping_add(20480), v148, v97, v835);
						(((v836.wrapping_add(448u64) as u64)) as *mut u32).write_unaligned(0u32);
						v839 = (((v730 as u64)) as *const u32).read_unaligned();
						v840 = ic615d51c72033cfa(cx, fp.wrapping_add(20480), v148, v97, v839);
						(((v840.wrapping_add(452u64) as u64)) as *mut u32).write_unaligned(0u32);
						v843 = (((v730 as u64)) as *const u32).read_unaligned();
						v844 = ic615d51c72033cfa(cx, fp.wrapping_add(20480), v148, v97, v843);
						(((v844.wrapping_add(456u64) as u64)) as *mut u32).write_unaligned(0u32);
						v847 = (((v730 as u64)) as *const u32).read_unaligned();
						v848 = ic615d51c72033cfa(cx, fp.wrapping_add(20480), v148, v97, v847);
						(((v848.wrapping_add(460u64) as u64)) as *mut u32).write_unaligned(0u32);
						v851 = (((v730 as u64)) as *const u32).read_unaligned();
						v852 = ic615d51c72033cfa(cx, fp.wrapping_add(20480), v148, v97, v851);
						(((v852.wrapping_add(464u64) as u64)) as *mut u32).write_unaligned(0u32);
						v855 = (((v730 as u64)) as *const u32).read_unaligned();
						v856 = ic615d51c72033cfa(cx, fp.wrapping_add(20480), v148, v97, v855);
						(((v856.wrapping_add(468u64) as u64)) as *mut u32).write_unaligned(0u32);
						v859 = (((v730 as u64)) as *const u32).read_unaligned();
						v860 = ic615d51c72033cfa(cx, fp.wrapping_add(20480), v148, v97, v859);
						v861 = (((v730 as u64)) as *const u32).read_unaligned();
						v862 = i20da52abc35fd108(cx, fp.wrapping_add(20480), v148, v104, v861);
						v864 = (((v862.wrapping_add(24u64) as u64)) as *const u64).read_unaligned();
						i2fbb0bc42e9d9057(cx, fp.wrapping_add(20480), v148, v860, v864);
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
						v875 = ic615d51c72033cfa(cx, fp.wrapping_add(20480), v148, v97, v874);
						(((v875.wrapping_add(344u64) as u64)) as *mut u32).write_unaligned(3u32);
						v878 = (((v873 as u64)) as *const u32).read_unaligned();
						v879 = ic615d51c72033cfa(cx, fp.wrapping_add(20480), v148, v97, v878);
						(((v879.wrapping_add(348u64) as u64)) as *mut u32).write_unaligned(0u32);
						v882 = (((v873 as u64)) as *const u32).read_unaligned();
						v883 = ic615d51c72033cfa(cx, fp.wrapping_add(20480), v148, v97, v882);
						(((v883.wrapping_add(352u64) as u64)) as *mut u32).write_unaligned(0u32);
						v886 = (((v873 as u64)) as *const u32).read_unaligned();
						v887 = ic615d51c72033cfa(cx, fp.wrapping_add(20480), v148, v97, v886);
						(((v887.wrapping_add(356u64) as u64)) as *mut u32).write_unaligned(0u32);
						v890 = (((v873 as u64)) as *const u32).read_unaligned();
						v891 = ic615d51c72033cfa(cx, fp.wrapping_add(20480), v148, v97, v890);
						(((v891.wrapping_add(360u64) as u64)) as *mut u32).write_unaligned(0u32);
						v894 = (((v873 as u64)) as *const u32).read_unaligned();
						v895 = ic615d51c72033cfa(cx, fp.wrapping_add(20480), v148, v97, v894);
						(((v895.wrapping_add(364u64) as u64)) as *mut u32).write_unaligned(0u32);
						v898 = (((v873 as u64)) as *const u32).read_unaligned();
						v899 = ic615d51c72033cfa(cx, fp.wrapping_add(20480), v148, v97, v898);
						(((v899.wrapping_add(368u64) as u64)) as *mut u32).write_unaligned(0u32);
						v902 = (((v873 as u64)) as *const u32).read_unaligned();
						v903 = ic615d51c72033cfa(cx, fp.wrapping_add(20480), v148, v97, v902);
						(((v903.wrapping_add(372u64) as u64)) as *mut u32).write_unaligned(0u32);
						v906 = (((v873 as u64)) as *const u32).read_unaligned();
						v907 = ic615d51c72033cfa(cx, fp.wrapping_add(20480), v148, v97, v906);
						(((v907.wrapping_add(376u64) as u64)) as *mut u32).write_unaligned(65536u32);
						v910 = (((v873 as u64)) as *const u32).read_unaligned();
						v911 = ic615d51c72033cfa(cx, fp.wrapping_add(20480), v148, v97, v910);
						(((v911.wrapping_add(380u64) as u64)) as *mut u32).write_unaligned(0u32);
						v914 = (((v873 as u64)) as *const u32).read_unaligned();
						v915 = ic615d51c72033cfa(cx, fp.wrapping_add(20480), v148, v97, v914);
						(((v915.wrapping_add(384u64) as u64)) as *mut u32).write_unaligned(0u32);
						v918 = (((v873 as u64)) as *const u32).read_unaligned();
						v919 = ic615d51c72033cfa(cx, fp.wrapping_add(20480), v148, v97, v918);
						(((v919.wrapping_add(388u64) as u64)) as *mut u32).write_unaligned(0u32);
						v922 = (((v873 as u64)) as *const u32).read_unaligned();
						v923 = ic615d51c72033cfa(cx, fp.wrapping_add(20480), v148, v97, v922);
						(((v923.wrapping_add(392u64) as u64)) as *mut u32).write_unaligned(131328u32);
						v926 = (((v873 as u64)) as *const u32).read_unaligned();
						v927 = ic615d51c72033cfa(cx, fp.wrapping_add(20480), v148, v97, v926);
						(((v927.wrapping_add(396u64) as u64)) as *mut u32).write_unaligned(0u32);
						v930 = (((v873 as u64)) as *const u32).read_unaligned();
						v931 = ic615d51c72033cfa(cx, fp.wrapping_add(20480), v148, v97, v930);
						(((v931.wrapping_add(400u64) as u64)) as *mut u32).write_unaligned(0u32);
						v934 = (((v873 as u64)) as *const u32).read_unaligned();
						v935 = ic615d51c72033cfa(cx, fp.wrapping_add(20480), v148, v97, v934);
						(((v935.wrapping_add(404u64) as u64)) as *mut u32).write_unaligned(0u32);
						v938 = (((v873 as u64)) as *const u32).read_unaligned();
						v939 = ic615d51c72033cfa(cx, fp.wrapping_add(20480), v148, v97, v938);
						(((v939.wrapping_add(408u64) as u64)) as *mut u32).write_unaligned(0u32);
						v942 = (((v873 as u64)) as *const u32).read_unaligned();
						v943 = ic615d51c72033cfa(cx, fp.wrapping_add(20480), v148, v97, v942);
						(((v943.wrapping_add(412u64) as u64)) as *mut u32).write_unaligned(0u32);
						v946 = (((v873 as u64)) as *const u32).read_unaligned();
						v947 = ic615d51c72033cfa(cx, fp.wrapping_add(20480), v148, v97, v946);
						(((v947.wrapping_add(416u64) as u64)) as *mut u32).write_unaligned(0u32);
						v950 = (((v873 as u64)) as *const u32).read_unaligned();
						v951 = ic615d51c72033cfa(cx, fp.wrapping_add(20480), v148, v97, v950);
						(((v951.wrapping_add(420u64) as u64)) as *mut u32).write_unaligned(0u32);
						v954 = (((v873 as u64)) as *const u32).read_unaligned();
						v955 = ic615d51c72033cfa(cx, fp.wrapping_add(20480), v148, v97, v954);
						(((v955.wrapping_add(424u64) as u64)) as *mut u32).write_unaligned(0u32);
						v958 = (((v873 as u64)) as *const u32).read_unaligned();
						v959 = ic615d51c72033cfa(cx, fp.wrapping_add(20480), v148, v97, v958);
						(((v959.wrapping_add(428u64) as u64)) as *mut u32).write_unaligned(0u32);
						v962 = (((v873 as u64)) as *const u32).read_unaligned();
						v963 = ic615d51c72033cfa(cx, fp.wrapping_add(20480), v148, v97, v962);
						(((v963.wrapping_add(432u64) as u64)) as *mut u32).write_unaligned(0u32);
						v966 = (((v873 as u64)) as *const u32).read_unaligned();
						v967 = ic615d51c72033cfa(cx, fp.wrapping_add(20480), v148, v97, v966);
						(((v967.wrapping_add(436u64) as u64)) as *mut u32).write_unaligned(0u32);
						v970 = (((v873 as u64)) as *const u32).read_unaligned();
						v971 = ic615d51c72033cfa(cx, fp.wrapping_add(20480), v148, v97, v970);
						(((v971.wrapping_add(440u64) as u64)) as *mut u32).write_unaligned(0u32);
						v974 = (((v873 as u64)) as *const u32).read_unaligned();
						v975 = ic615d51c72033cfa(cx, fp.wrapping_add(20480), v148, v97, v974);
						(((v975.wrapping_add(444u64) as u64)) as *mut u32).write_unaligned(0u32);
						v978 = (((v873 as u64)) as *const u32).read_unaligned();
						v979 = ic615d51c72033cfa(cx, fp.wrapping_add(20480), v148, v97, v978);
						(((v979.wrapping_add(448u64) as u64)) as *mut u32).write_unaligned(0u32);
						v982 = (((v873 as u64)) as *const u32).read_unaligned();
						v983 = ic615d51c72033cfa(cx, fp.wrapping_add(20480), v148, v97, v982);
						(((v983.wrapping_add(452u64) as u64)) as *mut u32).write_unaligned(0u32);
						v986 = (((v873 as u64)) as *const u32).read_unaligned();
						v987 = ic615d51c72033cfa(cx, fp.wrapping_add(20480), v148, v97, v986);
						(((v987.wrapping_add(456u64) as u64)) as *mut u32).write_unaligned(0u32);
						v990 = (((v873 as u64)) as *const u32).read_unaligned();
						v991 = ic615d51c72033cfa(cx, fp.wrapping_add(20480), v148, v97, v990);
						(((v991.wrapping_add(460u64) as u64)) as *mut u32).write_unaligned(0u32);
						v994 = (((v873 as u64)) as *const u32).read_unaligned();
						v995 = ic615d51c72033cfa(cx, fp.wrapping_add(20480), v148, v97, v994);
						(((v995.wrapping_add(464u64) as u64)) as *mut u32).write_unaligned(0u32);
						v998 = (((v873 as u64)) as *const u32).read_unaligned();
						v999 = ic615d51c72033cfa(cx, fp.wrapping_add(20480), v148, v97, v998);
						(((v999.wrapping_add(468u64) as u64)) as *mut u32).write_unaligned(0u32);
						v1002 = (((v873 as u64)) as *const u32).read_unaligned();
						v1003 = ic615d51c72033cfa(cx, fp.wrapping_add(20480), v148, v97, v1002);
						v1004 = (((v873 as u64)) as *const u32).read_unaligned();
						v1005 = i20da52abc35fd108(cx, fp.wrapping_add(20480), v148, v104, v1004);
						v1007 = (((v1005.wrapping_add(24u64) as u64)) as *const u64).read_unaligned();
						i2fbb0bc42e9d9057(cx, fp.wrapping_add(20480), v148, v1003, v1007);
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
						v1018 = ic615d51c72033cfa(cx, fp.wrapping_add(20480), v148, v97, v1017);
						(((v1018.wrapping_add(344u64) as u64)) as *mut u32).write_unaligned(2u32);
						v1021 = (((v1016 as u64)) as *const u32).read_unaligned();
						v1022 = ic615d51c72033cfa(cx, fp.wrapping_add(20480), v148, v97, v1021);
						(((v1022.wrapping_add(348u64) as u64)) as *mut u32).write_unaligned(0u32);
						v1025 = (((v1016 as u64)) as *const u32).read_unaligned();
						v1026 = ic615d51c72033cfa(cx, fp.wrapping_add(20480), v148, v97, v1025);
						(((v1026.wrapping_add(352u64) as u64)) as *mut u32).write_unaligned(0u32);
						v1029 = (((v1016 as u64)) as *const u32).read_unaligned();
						v1030 = ic615d51c72033cfa(cx, fp.wrapping_add(20480), v148, v97, v1029);
						(((v1030.wrapping_add(356u64) as u64)) as *mut u32).write_unaligned(0u32);
						v1033 = (((v1016 as u64)) as *const u32).read_unaligned();
						v1034 = ic615d51c72033cfa(cx, fp.wrapping_add(20480), v148, v97, v1033);
						(((v1034.wrapping_add(360u64) as u64)) as *mut u32).write_unaligned(0u32);
						v1037 = (((v1016 as u64)) as *const u32).read_unaligned();
						v1038 = ic615d51c72033cfa(cx, fp.wrapping_add(20480), v148, v97, v1037);
						(((v1038.wrapping_add(364u64) as u64)) as *mut u32).write_unaligned(0u32);
						v1041 = (((v1016 as u64)) as *const u32).read_unaligned();
						v1042 = ic615d51c72033cfa(cx, fp.wrapping_add(20480), v148, v97, v1041);
						(((v1042.wrapping_add(368u64) as u64)) as *mut u32).write_unaligned(0u32);
						v1045 = (((v1016 as u64)) as *const u32).read_unaligned();
						v1046 = ic615d51c72033cfa(cx, fp.wrapping_add(20480), v148, v97, v1045);
						(((v1046.wrapping_add(372u64) as u64)) as *mut u32).write_unaligned(0u32);
						v1049 = (((v1016 as u64)) as *const u32).read_unaligned();
						v1050 = ic615d51c72033cfa(cx, fp.wrapping_add(20480), v148, v97, v1049);
						(((v1050.wrapping_add(376u64) as u64)) as *mut u32).write_unaligned(0u32);
						v1053 = (((v1016 as u64)) as *const u32).read_unaligned();
						v1054 = ic615d51c72033cfa(cx, fp.wrapping_add(20480), v148, v97, v1053);
						(((v1054.wrapping_add(380u64) as u64)) as *mut u32).write_unaligned(0u32);
						v1057 = (((v1016 as u64)) as *const u32).read_unaligned();
						v1058 = ic615d51c72033cfa(cx, fp.wrapping_add(20480), v148, v97, v1057);
						(((v1058.wrapping_add(384u64) as u64)) as *mut u32).write_unaligned(0u32);
						v1061 = (((v1016 as u64)) as *const u32).read_unaligned();
						v1062 = ic615d51c72033cfa(cx, fp.wrapping_add(20480), v148, v97, v1061);
						(((v1062.wrapping_add(388u64) as u64)) as *mut u32).write_unaligned(0u32);
						v1065 = (((v1016 as u64)) as *const u32).read_unaligned();
						v1066 = ic615d51c72033cfa(cx, fp.wrapping_add(20480), v148, v97, v1065);
						(((v1066.wrapping_add(392u64) as u64)) as *mut u32).write_unaligned(256u32);
						v1069 = (((v1016 as u64)) as *const u32).read_unaligned();
						v1070 = ic615d51c72033cfa(cx, fp.wrapping_add(20480), v148, v97, v1069);
						(((v1070.wrapping_add(396u64) as u64)) as *mut u32).write_unaligned(0u32);
						v1073 = (((v1016 as u64)) as *const u32).read_unaligned();
						v1074 = ic615d51c72033cfa(cx, fp.wrapping_add(20480), v148, v97, v1073);
						(((v1074.wrapping_add(400u64) as u64)) as *mut u32).write_unaligned(0u32);
						v1077 = (((v1016 as u64)) as *const u32).read_unaligned();
						v1078 = ic615d51c72033cfa(cx, fp.wrapping_add(20480), v148, v97, v1077);
						(((v1078.wrapping_add(404u64) as u64)) as *mut u32).write_unaligned(0u32);
						v1081 = (((v1016 as u64)) as *const u32).read_unaligned();
						v1082 = ic615d51c72033cfa(cx, fp.wrapping_add(20480), v148, v97, v1081);
						(((v1082.wrapping_add(408u64) as u64)) as *mut u32).write_unaligned(0u32);
						v1085 = (((v1016 as u64)) as *const u32).read_unaligned();
						v1086 = ic615d51c72033cfa(cx, fp.wrapping_add(20480), v148, v97, v1085);
						(((v1086.wrapping_add(412u64) as u64)) as *mut u32).write_unaligned(0u32);
						v1089 = (((v1016 as u64)) as *const u32).read_unaligned();
						v1090 = ic615d51c72033cfa(cx, fp.wrapping_add(20480), v148, v97, v1089);
						(((v1090.wrapping_add(416u64) as u64)) as *mut u32).write_unaligned(0u32);
						v1093 = (((v1016 as u64)) as *const u32).read_unaligned();
						v1094 = ic615d51c72033cfa(cx, fp.wrapping_add(20480), v148, v97, v1093);
						(((v1094.wrapping_add(420u64) as u64)) as *mut u32).write_unaligned(0u32);
						v1097 = (((v1016 as u64)) as *const u32).read_unaligned();
						v1098 = ic615d51c72033cfa(cx, fp.wrapping_add(20480), v148, v97, v1097);
						(((v1098.wrapping_add(424u64) as u64)) as *mut u32).write_unaligned(0u32);
						v1101 = (((v1016 as u64)) as *const u32).read_unaligned();
						v1102 = ic615d51c72033cfa(cx, fp.wrapping_add(20480), v148, v97, v1101);
						(((v1102.wrapping_add(428u64) as u64)) as *mut u32).write_unaligned(0u32);
						v1105 = (((v1016 as u64)) as *const u32).read_unaligned();
						v1106 = ic615d51c72033cfa(cx, fp.wrapping_add(20480), v148, v97, v1105);
						(((v1106.wrapping_add(432u64) as u64)) as *mut u32).write_unaligned(0u32);
						v1109 = (((v1016 as u64)) as *const u32).read_unaligned();
						v1110 = ic615d51c72033cfa(cx, fp.wrapping_add(20480), v148, v97, v1109);
						(((v1110.wrapping_add(436u64) as u64)) as *mut u32).write_unaligned(0u32);
						v1113 = (((v1016 as u64)) as *const u32).read_unaligned();
						v1114 = ic615d51c72033cfa(cx, fp.wrapping_add(20480), v148, v97, v1113);
						(((v1114.wrapping_add(440u64) as u64)) as *mut u32).write_unaligned(0u32);
						v1117 = (((v1016 as u64)) as *const u32).read_unaligned();
						v1118 = ic615d51c72033cfa(cx, fp.wrapping_add(20480), v148, v97, v1117);
						(((v1118.wrapping_add(444u64) as u64)) as *mut u32).write_unaligned(0u32);
						v1121 = (((v1016 as u64)) as *const u32).read_unaligned();
						v1122 = ic615d51c72033cfa(cx, fp.wrapping_add(20480), v148, v97, v1121);
						(((v1122.wrapping_add(448u64) as u64)) as *mut u32).write_unaligned(0u32);
						v1125 = (((v1016 as u64)) as *const u32).read_unaligned();
						v1126 = ic615d51c72033cfa(cx, fp.wrapping_add(20480), v148, v97, v1125);
						(((v1126.wrapping_add(452u64) as u64)) as *mut u32).write_unaligned(0u32);
						v1129 = (((v1016 as u64)) as *const u32).read_unaligned();
						v1130 = ic615d51c72033cfa(cx, fp.wrapping_add(20480), v148, v97, v1129);
						(((v1130.wrapping_add(456u64) as u64)) as *mut u32).write_unaligned(0u32);
						v1133 = (((v1016 as u64)) as *const u32).read_unaligned();
						v1134 = ic615d51c72033cfa(cx, fp.wrapping_add(20480), v148, v97, v1133);
						(((v1134.wrapping_add(460u64) as u64)) as *mut u32).write_unaligned(0u32);
						v1137 = (((v1016 as u64)) as *const u32).read_unaligned();
						v1138 = ic615d51c72033cfa(cx, fp.wrapping_add(20480), v148, v97, v1137);
						(((v1138.wrapping_add(464u64) as u64)) as *mut u32).write_unaligned(0u32);
						v1141 = (((v1016 as u64)) as *const u32).read_unaligned();
						v1142 = ic615d51c72033cfa(cx, fp.wrapping_add(20480), v148, v97, v1141);
						(((v1142.wrapping_add(468u64) as u64)) as *mut u32).write_unaligned(0u32);
						v1145 = (((v1016 as u64)) as *const u32).read_unaligned();
						v1146 = ic615d51c72033cfa(cx, fp.wrapping_add(20480), v148, v97, v1145);
						v1147 = (((v1016 as u64)) as *const u32).read_unaligned();
						v1148 = i20da52abc35fd108(cx, fp.wrapping_add(20480), v148, v104, v1147);
						v1150 = (((v1148.wrapping_add(24u64) as u64)) as *const u64).read_unaligned();
						i2fbb0bc42e9d9057(cx, fp.wrapping_add(20480), v148, v1146, v1150);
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
						v1161 = ic615d51c72033cfa(cx, fp.wrapping_add(20480), v148, v97, v1160);
						(((v1161.wrapping_add(344u64) as u64)) as *mut u32).write_unaligned(2u32);
						v1164 = (((v1159 as u64)) as *const u32).read_unaligned();
						v1165 = ic615d51c72033cfa(cx, fp.wrapping_add(20480), v148, v97, v1164);
						(((v1165.wrapping_add(348u64) as u64)) as *mut u32).write_unaligned(0u32);
						v1168 = (((v1159 as u64)) as *const u32).read_unaligned();
						v1169 = ic615d51c72033cfa(cx, fp.wrapping_add(20480), v148, v97, v1168);
						(((v1169.wrapping_add(352u64) as u64)) as *mut u32).write_unaligned(0u32);
						v1172 = (((v1159 as u64)) as *const u32).read_unaligned();
						v1173 = ic615d51c72033cfa(cx, fp.wrapping_add(20480), v148, v97, v1172);
						(((v1173.wrapping_add(356u64) as u64)) as *mut u32).write_unaligned(0u32);
						v1176 = (((v1159 as u64)) as *const u32).read_unaligned();
						v1177 = ic615d51c72033cfa(cx, fp.wrapping_add(20480), v148, v97, v1176);
						(((v1177.wrapping_add(360u64) as u64)) as *mut u32).write_unaligned(0u32);
						v1180 = (((v1159 as u64)) as *const u32).read_unaligned();
						v1181 = ic615d51c72033cfa(cx, fp.wrapping_add(20480), v148, v97, v1180);
						(((v1181.wrapping_add(364u64) as u64)) as *mut u32).write_unaligned(0u32);
						v1184 = (((v1159 as u64)) as *const u32).read_unaligned();
						v1185 = ic615d51c72033cfa(cx, fp.wrapping_add(20480), v148, v97, v1184);
						(((v1185.wrapping_add(368u64) as u64)) as *mut u32).write_unaligned(0u32);
						v1188 = (((v1159 as u64)) as *const u32).read_unaligned();
						v1189 = ic615d51c72033cfa(cx, fp.wrapping_add(20480), v148, v97, v1188);
						(((v1189.wrapping_add(372u64) as u64)) as *mut u32).write_unaligned(0u32);
						v1192 = (((v1159 as u64)) as *const u32).read_unaligned();
						v1193 = ic615d51c72033cfa(cx, fp.wrapping_add(20480), v148, v97, v1192);
						(((v1193.wrapping_add(376u64) as u64)) as *mut u32).write_unaligned(0u32);
						v1196 = (((v1159 as u64)) as *const u32).read_unaligned();
						v1197 = ic615d51c72033cfa(cx, fp.wrapping_add(20480), v148, v97, v1196);
						(((v1197.wrapping_add(380u64) as u64)) as *mut u32).write_unaligned(0u32);
						v1200 = (((v1159 as u64)) as *const u32).read_unaligned();
						v1201 = ic615d51c72033cfa(cx, fp.wrapping_add(20480), v148, v97, v1200);
						(((v1201.wrapping_add(384u64) as u64)) as *mut u32).write_unaligned(0u32);
						v1204 = (((v1159 as u64)) as *const u32).read_unaligned();
						v1205 = ic615d51c72033cfa(cx, fp.wrapping_add(20480), v148, v97, v1204);
						(((v1205.wrapping_add(388u64) as u64)) as *mut u32).write_unaligned(0u32);
						v1208 = (((v1159 as u64)) as *const u32).read_unaligned();
						v1209 = ic615d51c72033cfa(cx, fp.wrapping_add(20480), v148, v97, v1208);
						(((v1209.wrapping_add(392u64) as u64)) as *mut u32).write_unaligned(256u32);
						v1212 = (((v1159 as u64)) as *const u32).read_unaligned();
						v1213 = ic615d51c72033cfa(cx, fp.wrapping_add(20480), v148, v97, v1212);
						(((v1213.wrapping_add(396u64) as u64)) as *mut u32).write_unaligned(0u32);
						v1216 = (((v1159 as u64)) as *const u32).read_unaligned();
						v1217 = ic615d51c72033cfa(cx, fp.wrapping_add(20480), v148, v97, v1216);
						(((v1217.wrapping_add(400u64) as u64)) as *mut u32).write_unaligned(0u32);
						v1220 = (((v1159 as u64)) as *const u32).read_unaligned();
						v1221 = ic615d51c72033cfa(cx, fp.wrapping_add(20480), v148, v97, v1220);
						(((v1221.wrapping_add(404u64) as u64)) as *mut u32).write_unaligned(0u32);
						v1224 = (((v1159 as u64)) as *const u32).read_unaligned();
						v1225 = ic615d51c72033cfa(cx, fp.wrapping_add(20480), v148, v97, v1224);
						(((v1225.wrapping_add(408u64) as u64)) as *mut u32).write_unaligned(0u32);
						v1228 = (((v1159 as u64)) as *const u32).read_unaligned();
						v1229 = ic615d51c72033cfa(cx, fp.wrapping_add(20480), v148, v97, v1228);
						(((v1229.wrapping_add(412u64) as u64)) as *mut u32).write_unaligned(0u32);
						v1232 = (((v1159 as u64)) as *const u32).read_unaligned();
						v1233 = ic615d51c72033cfa(cx, fp.wrapping_add(20480), v148, v97, v1232);
						(((v1233.wrapping_add(416u64) as u64)) as *mut u32).write_unaligned(0u32);
						v1236 = (((v1159 as u64)) as *const u32).read_unaligned();
						v1237 = ic615d51c72033cfa(cx, fp.wrapping_add(20480), v148, v97, v1236);
						(((v1237.wrapping_add(420u64) as u64)) as *mut u32).write_unaligned(0u32);
						v1240 = (((v1159 as u64)) as *const u32).read_unaligned();
						v1241 = ic615d51c72033cfa(cx, fp.wrapping_add(20480), v148, v97, v1240);
						(((v1241.wrapping_add(424u64) as u64)) as *mut u32).write_unaligned(0u32);
						v1244 = (((v1159 as u64)) as *const u32).read_unaligned();
						v1245 = ic615d51c72033cfa(cx, fp.wrapping_add(20480), v148, v97, v1244);
						(((v1245.wrapping_add(428u64) as u64)) as *mut u32).write_unaligned(0u32);
						v1248 = (((v1159 as u64)) as *const u32).read_unaligned();
						v1249 = ic615d51c72033cfa(cx, fp.wrapping_add(20480), v148, v97, v1248);
						(((v1249.wrapping_add(432u64) as u64)) as *mut u32).write_unaligned(0u32);
						v1252 = (((v1159 as u64)) as *const u32).read_unaligned();
						v1253 = ic615d51c72033cfa(cx, fp.wrapping_add(20480), v148, v97, v1252);
						(((v1253.wrapping_add(436u64) as u64)) as *mut u32).write_unaligned(0u32);
						v1256 = (((v1159 as u64)) as *const u32).read_unaligned();
						v1257 = ic615d51c72033cfa(cx, fp.wrapping_add(20480), v148, v97, v1256);
						(((v1257.wrapping_add(440u64) as u64)) as *mut u32).write_unaligned(0u32);
						v1260 = (((v1159 as u64)) as *const u32).read_unaligned();
						v1261 = ic615d51c72033cfa(cx, fp.wrapping_add(20480), v148, v97, v1260);
						(((v1261.wrapping_add(444u64) as u64)) as *mut u32).write_unaligned(0u32);
						v1264 = (((v1159 as u64)) as *const u32).read_unaligned();
						v1265 = ic615d51c72033cfa(cx, fp.wrapping_add(20480), v148, v97, v1264);
						(((v1265.wrapping_add(448u64) as u64)) as *mut u32).write_unaligned(0u32);
						v1268 = (((v1159 as u64)) as *const u32).read_unaligned();
						v1269 = ic615d51c72033cfa(cx, fp.wrapping_add(20480), v148, v97, v1268);
						(((v1269.wrapping_add(452u64) as u64)) as *mut u32).write_unaligned(0u32);
						v1272 = (((v1159 as u64)) as *const u32).read_unaligned();
						v1273 = ic615d51c72033cfa(cx, fp.wrapping_add(20480), v148, v97, v1272);
						(((v1273.wrapping_add(456u64) as u64)) as *mut u32).write_unaligned(0u32);
						v1276 = (((v1159 as u64)) as *const u32).read_unaligned();
						v1277 = ic615d51c72033cfa(cx, fp.wrapping_add(20480), v148, v97, v1276);
						(((v1277.wrapping_add(460u64) as u64)) as *mut u32).write_unaligned(0u32);
						v1280 = (((v1159 as u64)) as *const u32).read_unaligned();
						v1281 = ic615d51c72033cfa(cx, fp.wrapping_add(20480), v148, v97, v1280);
						(((v1281.wrapping_add(464u64) as u64)) as *mut u32).write_unaligned(0u32);
						v1284 = (((v1159 as u64)) as *const u32).read_unaligned();
						v1285 = ic615d51c72033cfa(cx, fp.wrapping_add(20480), v148, v97, v1284);
						(((v1285.wrapping_add(468u64) as u64)) as *mut u32).write_unaligned(0u32);
						v1288 = (((v1159 as u64)) as *const u32).read_unaligned();
						v1289 = ic615d51c72033cfa(cx, fp.wrapping_add(20480), v148, v97, v1288);
						v1290 = (((v1159 as u64)) as *const u32).read_unaligned();
						v1291 = i20da52abc35fd108(cx, fp.wrapping_add(20480), v148, v104, v1290);
						v1293 = (((v1291.wrapping_add(24u64) as u64)) as *const u64).read_unaligned();
						i2fbb0bc42e9d9057(cx, fp.wrapping_add(20480), v148, v1289, v1293);
						break 'b33;
					} else {
						break 'b33;
					}
				}
				v1297 = (((v151 as u64)) as *const u32).read_unaligned();
				if ((((v1297.wrapping_shr(8u32 as u32) & 1u32)) != 0)) {
					v1302 = v113.wrapping_add(48u64);
					v1303 = (((v1302 as u64)) as *const u32).read_unaligned();
					v1304 = ic615d51c72033cfa(cx, fp.wrapping_add(20480), v148, v97, v1303);
					(((v1304.wrapping_add(344u64) as u64)) as *mut u32).write_unaligned(6u32);
					v1307 = (((v1302 as u64)) as *const u32).read_unaligned();
					v1308 = ic615d51c72033cfa(cx, fp.wrapping_add(20480), v148, v97, v1307);
					(((v1308.wrapping_add(348u64) as u64)) as *mut u32).write_unaligned(0u32);
					v1311 = (((v1302 as u64)) as *const u32).read_unaligned();
					v1312 = ic615d51c72033cfa(cx, fp.wrapping_add(20480), v148, v97, v1311);
					(((v1312.wrapping_add(352u64) as u64)) as *mut u32).write_unaligned(0u32);
					v1315 = (((v1302 as u64)) as *const u32).read_unaligned();
					v1316 = ic615d51c72033cfa(cx, fp.wrapping_add(20480), v148, v97, v1315);
					(((v1316.wrapping_add(356u64) as u64)) as *mut u32).write_unaligned(0u32);
					v1319 = (((v1302 as u64)) as *const u32).read_unaligned();
					v1320 = ic615d51c72033cfa(cx, fp.wrapping_add(20480), v148, v97, v1319);
					(((v1320.wrapping_add(360u64) as u64)) as *mut u32).write_unaligned(0u32);
					v1323 = (((v1302 as u64)) as *const u32).read_unaligned();
					v1324 = ic615d51c72033cfa(cx, fp.wrapping_add(20480), v148, v97, v1323);
					(((v1324.wrapping_add(364u64) as u64)) as *mut u32).write_unaligned(0u32);
					v1327 = (((v1302 as u64)) as *const u32).read_unaligned();
					v1328 = ic615d51c72033cfa(cx, fp.wrapping_add(20480), v148, v97, v1327);
					(((v1328.wrapping_add(368u64) as u64)) as *mut u32).write_unaligned(0u32);
					v1331 = (((v1302 as u64)) as *const u32).read_unaligned();
					v1332 = ic615d51c72033cfa(cx, fp.wrapping_add(20480), v148, v97, v1331);
					(((v1332.wrapping_add(372u64) as u64)) as *mut u32).write_unaligned(0u32);
					v1335 = (((v1302 as u64)) as *const u32).read_unaligned();
					v1336 = ic615d51c72033cfa(cx, fp.wrapping_add(20480), v148, v97, v1335);
					(((v1336.wrapping_add(376u64) as u64)) as *mut u32).write_unaligned(0u32);
					v1339 = (((v1302 as u64)) as *const u32).read_unaligned();
					v1340 = ic615d51c72033cfa(cx, fp.wrapping_add(20480), v148, v97, v1339);
					(((v1340.wrapping_add(380u64) as u64)) as *mut u32).write_unaligned(0u32);
					v1343 = (((v1302 as u64)) as *const u32).read_unaligned();
					v1344 = ic615d51c72033cfa(cx, fp.wrapping_add(20480), v148, v97, v1343);
					(((v1344.wrapping_add(384u64) as u64)) as *mut u32).write_unaligned(0u32);
					v1347 = (((v1302 as u64)) as *const u32).read_unaligned();
					v1348 = ic615d51c72033cfa(cx, fp.wrapping_add(20480), v148, v97, v1347);
					(((v1348.wrapping_add(388u64) as u64)) as *mut u32).write_unaligned(0u32);
					v1351 = (((v1302 as u64)) as *const u32).read_unaligned();
					v1352 = ic615d51c72033cfa(cx, fp.wrapping_add(20480), v148, v97, v1351);
					(((v1352.wrapping_add(392u64) as u64)) as *mut u32).write_unaligned(50462976u32);
					v1355 = (((v1302 as u64)) as *const u32).read_unaligned();
					v1356 = ic615d51c72033cfa(cx, fp.wrapping_add(20480), v148, v97, v1355);
					(((v1356.wrapping_add(396u64) as u64)) as *mut u32).write_unaligned(1284u32);
					v1359 = (((v1302 as u64)) as *const u32).read_unaligned();
					v1360 = ic615d51c72033cfa(cx, fp.wrapping_add(20480), v148, v97, v1359);
					(((v1360.wrapping_add(400u64) as u64)) as *mut u32).write_unaligned(0u32);
					v1363 = (((v1302 as u64)) as *const u32).read_unaligned();
					v1364 = ic615d51c72033cfa(cx, fp.wrapping_add(20480), v148, v97, v1363);
					(((v1364.wrapping_add(404u64) as u64)) as *mut u32).write_unaligned(0u32);
					v1367 = (((v1302 as u64)) as *const u32).read_unaligned();
					v1368 = ic615d51c72033cfa(cx, fp.wrapping_add(20480), v148, v97, v1367);
					(((v1368.wrapping_add(408u64) as u64)) as *mut u32).write_unaligned(0u32);
					v1371 = (((v1302 as u64)) as *const u32).read_unaligned();
					v1372 = ic615d51c72033cfa(cx, fp.wrapping_add(20480), v148, v97, v1371);
					(((v1372.wrapping_add(412u64) as u64)) as *mut u32).write_unaligned(0u32);
					v1375 = (((v1302 as u64)) as *const u32).read_unaligned();
					v1376 = ic615d51c72033cfa(cx, fp.wrapping_add(20480), v148, v97, v1375);
					(((v1376.wrapping_add(416u64) as u64)) as *mut u32).write_unaligned(0u32);
					v1379 = (((v1302 as u64)) as *const u32).read_unaligned();
					v1380 = ic615d51c72033cfa(cx, fp.wrapping_add(20480), v148, v97, v1379);
					(((v1380.wrapping_add(420u64) as u64)) as *mut u32).write_unaligned(0u32);
					v1383 = (((v1302 as u64)) as *const u32).read_unaligned();
					v1384 = ic615d51c72033cfa(cx, fp.wrapping_add(20480), v148, v97, v1383);
					(((v1384.wrapping_add(424u64) as u64)) as *mut u32).write_unaligned(0u32);
					v1387 = (((v1302 as u64)) as *const u32).read_unaligned();
					v1388 = ic615d51c72033cfa(cx, fp.wrapping_add(20480), v148, v97, v1387);
					(((v1388.wrapping_add(428u64) as u64)) as *mut u32).write_unaligned(0u32);
					v1391 = (((v1302 as u64)) as *const u32).read_unaligned();
					v1392 = ic615d51c72033cfa(cx, fp.wrapping_add(20480), v148, v97, v1391);
					(((v1392.wrapping_add(432u64) as u64)) as *mut u32).write_unaligned(0u32);
					v1395 = (((v1302 as u64)) as *const u32).read_unaligned();
					v1396 = ic615d51c72033cfa(cx, fp.wrapping_add(20480), v148, v97, v1395);
					(((v1396.wrapping_add(436u64) as u64)) as *mut u32).write_unaligned(0u32);
					v1399 = (((v1302 as u64)) as *const u32).read_unaligned();
					v1400 = ic615d51c72033cfa(cx, fp.wrapping_add(20480), v148, v97, v1399);
					(((v1400.wrapping_add(440u64) as u64)) as *mut u32).write_unaligned(0u32);
					v1403 = (((v1302 as u64)) as *const u32).read_unaligned();
					v1404 = ic615d51c72033cfa(cx, fp.wrapping_add(20480), v148, v97, v1403);
					(((v1404.wrapping_add(444u64) as u64)) as *mut u32).write_unaligned(0u32);
					v1407 = (((v1302 as u64)) as *const u32).read_unaligned();
					v1408 = ic615d51c72033cfa(cx, fp.wrapping_add(20480), v148, v97, v1407);
					(((v1408.wrapping_add(448u64) as u64)) as *mut u32).write_unaligned(0u32);
					v1411 = (((v1302 as u64)) as *const u32).read_unaligned();
					v1412 = ic615d51c72033cfa(cx, fp.wrapping_add(20480), v148, v97, v1411);
					(((v1412.wrapping_add(452u64) as u64)) as *mut u32).write_unaligned(0u32);
					v1415 = (((v1302 as u64)) as *const u32).read_unaligned();
					v1416 = ic615d51c72033cfa(cx, fp.wrapping_add(20480), v148, v97, v1415);
					(((v1416.wrapping_add(456u64) as u64)) as *mut u32).write_unaligned(0u32);
					v1419 = (((v1302 as u64)) as *const u32).read_unaligned();
					v1420 = ic615d51c72033cfa(cx, fp.wrapping_add(20480), v148, v97, v1419);
					(((v1420.wrapping_add(460u64) as u64)) as *mut u32).write_unaligned(0u32);
					v1423 = (((v1302 as u64)) as *const u32).read_unaligned();
					v1424 = ic615d51c72033cfa(cx, fp.wrapping_add(20480), v148, v97, v1423);
					(((v1424.wrapping_add(464u64) as u64)) as *mut u32).write_unaligned(0u32);
					v1427 = (((v1302 as u64)) as *const u32).read_unaligned();
					v1428 = ic615d51c72033cfa(cx, fp.wrapping_add(20480), v148, v97, v1427);
					(((v1428.wrapping_add(468u64) as u64)) as *mut u32).write_unaligned(0u32);
					v1431 = (((v1302 as u64)) as *const u32).read_unaligned();
					v1432 = ic615d51c72033cfa(cx, fp.wrapping_add(20480), v148, v97, v1431);
					v1433 = (((v1302 as u64)) as *const u32).read_unaligned();
					v1434 = i20da52abc35fd108(cx, fp.wrapping_add(20480), v148, v104, v1433);
					v1436 = (((v1434.wrapping_add(24u64) as u64)) as *const u64).read_unaligned();
					i2fbb0bc42e9d9057(cx, fp.wrapping_add(20480), v148, v1432, v1436);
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

/// `clif_f17_size`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i08a94cfcba561213(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u32) -> u32 {
	let mut v1: R<2>;
	let mut v8: u64;
	let mut v10: u32;
	let mut v12: u32;
	let mut v17: u32;
	'b3: {
		v1 = k;
		v8 = i6095ad22454fe153(cx, fp.wrapping_add(2048), v1, a0, a1, a2, a3);
		v10 = (v8.wrapping_shr(32u64 as u32) as u32);
		v12 = idf4bcfb4962d0926(cx, fp.wrapping_add(2048), v1, a0, a1, a2, v10, ((v8 as u32)), 0u32, 1u32, a3);
		if ((v12 < 1u32)) {
			v17 = 1u32;
			break 'b3;
		} else {
			v17 = v12;
			break 'b3;
		}
	}
	return v17;
}

/// `probe_open_below`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i08bee5689fbebd01(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: u64) -> bool {
	let mut v10: R<2>;
	let mut v16: R<2>;
	let mut v37: bool;
	let mut v39: u32;
	let mut v41: u64;
	let mut v43: u32;
	let mut v45: u32;
	let mut v47: bool;
	let mut v48: u64;
	let mut v49: u64;
	let mut v50: u32;
	let mut v58: bool;
	let mut v55: u32;
	let mut v56: bool;
	let mut v67: bool;
	let mut v70: bool;
	let mut v73: u8;
	let mut v74: u32;
	let mut v76: u64;
	let mut v80: bool;
	let mut v83: bool;
	let mut v60: u32;
	let mut v64: u32;
	let mut v61: u32;
	let mut v62: bool;
	let mut v87: bool;
	let mut v90: bool;
	let mut v93: bool;
	let mut v118: u8;
	let mut v119: u32;
	let mut v120: u32;
	let mut v127: R<2>;
	let mut v128: R<2>;
	let mut v129: R<2>;
	let mut v212: u32;
	let mut v210: u32;
	let mut v97: u8;
	let mut v98: u32;
	let mut v100: u64;
	let mut v106: bool;
	let mut v109: bool;
	let mut v130: bool;
	let mut v133: R<2>;
	let mut v134: R<2>;
	let mut v135: bool;
	let mut v150: R<2>;
	let mut v151: R<2>;
	let mut v152: R<2>;
	let mut v215: R<2>;
	let mut v216: u32;
	let mut v217: R<2>;
	let mut v218: bool;
	let mut v224: R<2>;
	let mut v225: bool;
	let mut v139: R<2>;
	let mut v140: R<2>;
	let mut v142: R<2>;
	let mut v143: R<2>;
	let mut v144: R<2>;
	let mut v146: R<2>;
	let mut v147: R<2>;
	let mut v153: bool;
	let mut v219: u64;
	let mut v221: u32;
	let mut v222: bool;
	let mut v226: R<2>;
	let mut v227: bool;
	let mut v156: R<2>;
	let mut v157: R<2>;
	let mut v158: bool;
	let mut v173: R<2>;
	let mut v174: R<2>;
	let mut v175: R<2>;
	let mut v232: u32;
	let mut v234: bool;
	let mut v237: bool;
	let mut v162: R<2>;
	let mut v163: R<2>;
	let mut v165: R<2>;
	let mut v166: R<2>;
	let mut v167: R<2>;
	let mut v169: R<2>;
	let mut v170: R<2>;
	let mut v176: bool;
	let mut v188: R<2>;
	let mut v189: R<2>;
	let mut v190: bool;
	let mut v239: u64;
	let mut v243: u16;
	let mut v244: u32;
	let mut v245: u32;
	let mut v247: bool;
	let mut v250: bool;
	let mut v194: R<2>;
	let mut v195: u32;
	let mut v196: R<4>;
	let mut v198: i64;
	let mut v200: R<2>;
	let mut v201: R<2>;
	let mut v202: R<2>;
	let mut v204: R<2>;
	let mut v205: R<2>;
	let mut v251: bool;
	let mut v274: bool;
	let mut v280: bool;
	let mut v283: bool;
	let mut v275: R<2>;
	let mut v303: R<2>;
	let mut v304: bool;
	let mut v301: bool;
	let mut v253: R<2>;
	let mut v254: u32;
	let mut v255: bool;
	let mut v305: R<2>;
	let mut v306: bool;
	let mut v256: u64;
	let mut v260: u16;
	let mut v261: u32;
	let mut v263: u64;
	let mut v270: bool;
	let mut v271: R<2>;
	let mut v272: bool;
	let mut v387: u32;
	let mut v315: i64;
	let mut v319: u32;
	let mut v320: u64;
	let mut v321: u32;
	let mut v324: i64;
	let mut v327: i32;
	let mut v335: u64;
	let mut v339: u32;
	let mut v287: u32;
	let mut v343: u32;
	let mut v344: u64;
	let mut v345: u32;
	let mut v347: R<2>;
	let mut v348: R<2>;
	let mut v349: R<2>;
	let mut v290: bool;
	let mut v350: bool;
	let mut v293: bool;
	let mut v296: bool;
	let mut v357: R<2>;
	let mut v358: R<2>;
	let mut v359: bool;
	let mut v363: R<2>;
	let mut v365: u64;
	let mut v367: u32;
	let mut v369: R<2>;
	let mut v372: R<2>;
	let mut v373: u32;
	let mut v374: R<4>;
	let mut v376: i64;
	let mut v378: R<2>;
	let mut v379: R<2>;
	let mut v380: R<2>;
	let mut v382: R<2>;
	let mut v383: R<2>;
	let mut v384: R<2>;
	let mut v353: bool;
	let mut v354: R<2>;
	'b3: {
		v10 = k;
		v16 = R([vdupq_n_u32(0); 2]);
		v37 = false;
		v39 = (((a1.wrapping_add(56u64) as u64)) as *const u32).read_unaligned();
		v41 = (((a1.wrapping_add(24u64) as u64)) as *const u64).read_unaligned();
		v43 = (((a1.wrapping_add(44u64) as u64)) as *const u32).read_unaligned();
		v45 = (((a1.wrapping_add(48u64) as u64)) as *const u32).read_unaligned();
		v47 = ((((a1.wrapping_add(64u64) as u64)) as *const u8).read_unaligned() != 0);
		v48 = (((a1 as u64)) as *const u64).read_unaligned();
		v49 = a0.wrapping_add(352u64);
		v50 = (((v49 as u64)) as *const u32).read_unaligned();
		if ((v50 == 4294967295u32)) {
			v58 = false;
			break 'b3;
		} else {
			'b6: {
				v55 = (((a0.wrapping_add(304u64) as u64)) as *const u32).read_unaligned();
				v56 = (0u32 < v55);
				if v56 {
					v67 = (0u32 < v39);
					v70 = v67;
					break 'b6;
				} else {
					v70 = v56;
					break 'b6;
				}
			}
			'b9: {
				if v70 {
					v73 = (((v41.wrapping_add(0u64) as u64)) as *const u8).read_unaligned();
					v74 = (v73 as u32);
					v76 = (((a0.wrapping_add(280u64) as u64)) as *const u64).read_unaligned();
					v80 = (v74 == ((((v76.wrapping_shr(0u64 as u32) as u32)) & 15u32)));
					v83 = v80;
					break 'b9;
				} else {
					v83 = v70;
					break 'b9;
				}
			}
			'b13: {
				if v83 {
					v60 = 0u32;
					'l12: loop {
						v61 = v60.wrapping_add(1u32);
						v62 = any(&v10);
						if v62 {
							'b23: {
								v87 = (v61 < v55);
								if v87 {
									v90 = (v61 < v39);
									v93 = v90;
									break 'b23;
								} else {
									v93 = v87;
									break 'b23;
								}
							}
							'b32: {
								if v93 {
									v97 = (((v41.wrapping_add(((v61 as u64))) as u64)) as *const u8).read_unaligned();
									v98 = (v97 as u32);
									v100 = (((a0.wrapping_add(280u64) as u64)) as *const u64).read_unaligned();
									v106 = (v98 == ((((v100.wrapping_shr(((4u32.wrapping_mul(v61) as u64)) as u32) as u32)) & 15u32)));
									v109 = v106;
									break 'b32;
								} else {
									v109 = v93;
									break 'b32;
								}
							}
							if v109 {
								v60 = v61;
								continue 'l12;
							} else {
								v64 = v61;
								break 'b13;
							}
						} else {
							v64 = v61;
							break 'b13;
						}
					}
				} else {
					v64 = 0u32;
					break 'b13;
				}
			}
			'b22: {
				if ((v64 == v55)) {
					if ((v55 < v39)) {
						v118 = (((v41.wrapping_add(((v55 as u64))) as u64)) as *const u8).read_unaligned();
						v119 = (v118 as u32);
						v120 = (((v49 as u64)) as *const u32).read_unaligned();
						if ((v119 == v120)) {
							(v127, v128, v129) = (v10, splat(v43 as u32), splat(v45 as u32));
							'l30: loop {
								'b41: {
									v130 = any(&v127);
									if v130 {
										v133 = clt_r(v128, v129);
										v134 = and_r(v127, v133);
										v135 = any(&v134);
										if v135 {
											v139 = R(core::array::from_fn::<_, 2, _>(|r| vshlq_u32(add_r(v128, v129).0[r], vdupq_n_s32(-1))));
											v140 = i3ee980071644547e(cx, fp.wrapping_add(5632), v134, a0, a1, v139, splat(v55 as u32));
											v142 = R(core::array::from_fn::<_, 2, _>(|r| vcltq_s32(vreinterpretq_s32_u32(v140.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r]))));
											v143 = and_r(v134, v142);
											v144 = bic_r(v134, v142);
											v146 = bsl_r(v143, add_r(v139, splat(1u32 as u32)), v128);
											v147 = bsl_r(v144, v139, v129);
											(v127, v128, v129) = (v134, v146, v147);
											continue 'l30;
										} else {
											(v150, v151, v152) = (v10, v128, splat(v45 as u32));
											break 'b41;
										}
									} else {
										(v150, v151, v152) = (v10, v128, splat(v45 as u32));
										break 'b41;
									}
								}
								'l41: loop {
									'b50: {
										v153 = any(&v150);
										if v153 {
											v156 = clt_r(v151, v152);
											v157 = and_r(v150, v156);
											v158 = any(&v157);
											if v158 {
												v162 = R(core::array::from_fn::<_, 2, _>(|r| vshlq_u32(add_r(v151, v152).0[r], vdupq_n_s32(-1))));
												v163 = i3ee980071644547e(cx, fp.wrapping_add(5632), v157, a0, a1, v162, splat(v55 as u32));
												v165 = R(core::array::from_fn::<_, 2, _>(|r| vcleq_s32(vreinterpretq_s32_u32(v163.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r]))));
												v166 = and_r(v157, v165);
												v167 = bic_r(v157, v165);
												v169 = bsl_r(v166, add_r(v162, splat(1u32 as u32)), v151);
												v170 = bsl_r(v167, v162, v152);
												(v150, v151, v152) = (v157, v169, v170);
												continue 'l41;
											} else {
												(v173, v174, v175) = (v10, v128, v151);
												break 'b50;
											}
										} else {
											(v173, v174, v175) = (v10, v128, v151);
											break 'b50;
										}
									}
									'l50: loop {
										'b58: {
											v176 = any(&v173);
											if v176 {
												v188 = clt_r(v174, v175);
												v189 = and_r(v173, v188);
												v190 = any(&v189);
												if v190 {
													v194 = R(core::array::from_fn::<_, 2, _>(|r| vshlq_u32(add_r(v174, v175).0[r], vdupq_n_s32(-1))));
													v195 = (((v49 as u64)) as *const u32).read_unaligned();
													v196 = ic2905f2c03634f24(cx, fp.wrapping_add(5632), v189, a1, v194, splat(v195 as u32));
													v198 = (((a0.wrapping_add(360u64) as u64)) as *const i64).read_unaligned();
													v200 = lt64s(v196, splat64(v198 as u64));
													v201 = and_r(v189, v200);
													v202 = bic_r(v189, v200);
													v204 = bsl_r(v201, add_r(v194, splat(1u32 as u32)), v174);
													v205 = bsl_r(v202, v194, v175);
													(v173, v174, v175) = (v189, v204, v205);
													continue 'l50;
												} else {
													break 'b58;
												}
											} else {
												break 'b58;
											}
										}
										(((a0.wrapping_add(320u64) as u64)) as *mut u32).write_unaligned(0u32);
										(((a0.wrapping_add(336u64) as u64)) as *mut u32).write_unaligned(v55);
										(((a0.wrapping_add(328u64) as u64)) as *mut u32).write_unaligned((words2(v128)[last(&v10)] as u32));
										(((a0.wrapping_add(332u64) as u64)) as *mut u32).write_unaligned((words2(v174)[last(&v10)] as u32));
										v58 = true;
										break 'b3;
									}
								}
							}
						} else {
							break 'b22;
						}
					} else {
						break 'b22;
					}
				} else {
					break 'b22;
				}
			}
			'b31: {
				if v47 {
					v212 = 0u32;
					break 'b31;
				} else {
					v210 = (((v48.wrapping_add(36u64) as u64)) as *const u32).read_unaligned();
					v212 = v210;
					break 'b31;
				}
			}
			'b43: {
				if ((0u32 < v212)) {
					(v215, v216, v217, v218) = (v10, 0u32, v16, v37);
					'l42: loop {
						'b51: {
							v219 = ia9a44d6e349543dd(cx, fp.wrapping_add(5632), v215, a1, v216);
							v221 = (((base_on(&v215, (v219.wrapping_add(4u64) as u64)) as u64)) as *const u32).read_unaligned();
							v222 = (v221 == 2u32);
							if v222 {
								v232 = (((base_on(&v215, (v219.wrapping_add(0u64) as u64)) as u64)) as *const u32).read_unaligned();
								v234 = if any(&v215) { ((v232 > v55)) } else { v222 };
								v237 = v234;
								break 'b51;
							} else {
								v237 = v222;
								break 'b51;
							}
						}
						'b59: {
							if v237 {
								v239 = v219.wrapping_add(8u64);
								v243 = (((base_on(&v215, (v239.wrapping_add(((2u32.wrapping_mul(v55) as u64))) as u64)) as u64)) as *const u16).read_unaligned();
								v244 = (v243 as u32);
								v245 = (((base_on(&v215, (v49 as u64)) as u64)) as *const u32).read_unaligned();
								v247 = if any(&v215) { ((v244 == v245)) } else { v237 };
								v250 = v247;
								break 'b59;
							} else {
								v250 = v237;
								break 'b59;
							}
						}
						'b64: {
							v251 = any(&v215);
							if v251 {
								'b65: {
									if v56 {
										v280 = if any(&v215) { v250 } else { v56 };
										v283 = v280;
										break 'b65;
									} else {
										v283 = v56;
										break 'b65;
									}
								}
								if v283 {
									(v253, v254, v255) = (v215, 0u32, v250);
									'l73: loop {
										v256 = v219.wrapping_add(8u64);
										v260 = (((base_on(&v253, (v256.wrapping_add(((2u32.wrapping_mul(v254) as u64))) as u64)) as u64)) as *const u16).read_unaligned();
										v261 = (v260 as u32);
										v263 = (((base_on(&v253, (a0.wrapping_add(280u64) as u64)) as u64)) as *const u64).read_unaligned();
										v270 = if any(&v253) { ((v261 == ((((v263.wrapping_shr(((4u32.wrapping_mul(v254) as u64)) as u32) as u32)) & 15u32)))) } else { v255 };
										v271 = bic_r(v253, v217);
										v272 = any(&v271);
										if v272 {
											v287 = v254.wrapping_add(1u32);
											if v272 {
												'b92: {
													v290 = (v287 < v55);
													if v290 {
														v293 = if any(&v271) { v270 } else { v290 };
														v296 = v293;
														break 'b92;
													} else {
														v296 = v290;
														break 'b92;
													}
												}
												if v296 {
													(v253, v254, v255) = (v271, v287, v270);
													continue 'l73;
												} else {
													v274 = v270;
													break 'b64;
												}
											} else {
												v274 = v270;
												break 'b64;
											}
										} else {
											v274 = v270;
											break 'b64;
										}
									}
								} else {
									v274 = v250;
									break 'b64;
								}
							} else {
								v274 = v250;
								break 'b64;
							}
						}
						'b70: {
							v275 = bic_r(v215, v217);
							if ((!v274)) {
								(v303, v304) = (v217, v218);
								break 'b70;
							} else {
								v301 = any(&v275);
								if v301 {
									'b82: {
										(((a0.wrapping_add(320u64) as u64)) as *mut u32).write_unaligned(4u32);
										if ((v55 != 0u32)) {
											i770d59d432f538a6(cx, fp.wrapping_add(5632), v275, a0, v219);
											break 'b82;
										} else {
											v315 = (v219 as i64);
											v319 = (v315.wrapping_sub(((v48 as i64))).checked_div((1i64 as i64)).unwrap_or(0) as u32);
											v320 = a0.wrapping_add(340u64);
											v321 = v319.wrapping_add(40u32);
											v324 = (((v321 & ((!3u32)))) as i64);
											v327 = (((v48.wrapping_add(((v321 as u64))) as u64)) as *const i32).read_unaligned();
											(((v320 as u64)) as *mut u32).write_unaligned(((v324.wrapping_add((((v327 as i64)).wrapping_mul((4i64 as i64)))) as u32)));
											(((a0.wrapping_add(328u64) as u64)) as *mut u32).write_unaligned(0u32);
											v335 = a0.wrapping_add(332u64);
											v339 = (((v48.wrapping_add(((v321.wrapping_add(4u32) as u64))) as u64)) as *const u32).read_unaligned();
											(((v335 as u64)) as *mut u32).write_unaligned(v339);
											break 'b82;
										}
									}
									v343 = (((a0.wrapping_add(328u64) as u64)) as *const u32).read_unaligned();
									v344 = a0.wrapping_add(332u64);
									v345 = (((v344 as u64)) as *const u32).read_unaligned();
									(v347, v348, v349) = (v275, splat(v343 as u32), splat(v345 as u32));
									'l87: loop {
										'b95: {
											v350 = any(&v347);
											if v350 {
												v357 = clt_r(v348, v349);
												v358 = and_r(v347, v357);
												v359 = any(&v358);
												if v359 {
													v363 = R(core::array::from_fn::<_, 2, _>(|r| vshlq_u32(add_r(v348, v349).0[r], vdupq_n_s32(-1))));
													v365 = (((a0.wrapping_add(184u64) as u64)) as *const u64).read_unaligned();
													v367 = (((a0.wrapping_add(340u64) as u64)) as *const u32).read_unaligned();
													v369 = add_r(splat(v367 as u32), mul_r(splat(4u32 as u32), v363));
													v372 = ld_u32((0u64.wrapping_add((v365 as u64))) as *const u8, ix_on(v358, v369), 1);
													v373 = (((v49 as u64)) as *const u32).read_unaligned();
													v374 = idd5f927c0d7d0922(cx, fp.wrapping_add(5632), v358, a1, v372, v373);
													v376 = (((a0.wrapping_add(360u64) as u64)) as *const i64).read_unaligned();
													v378 = lt64s(v374, splat64(v376 as u64));
													v379 = and_r(v358, v378);
													v380 = bic_r(v358, v378);
													v382 = bsl_r(v379, add_r(v363, splat(1u32 as u32)), v348);
													v383 = bsl_r(v380, v363, v349);
													v384 = bic_r(v358, v217);
													(v347, v348, v349) = (v384, v382, v383);
													continue 'l87;
												} else {
													break 'b95;
												}
											} else {
												break 'b95;
											}
										}
										(((v344 as u64)) as *mut u32).write_unaligned((words2(v348)[last(&v275)] as u32));
										v353 = if any(&v275) { true } else { v218 };
										v354 = orr_r(v217, v275);
										(v303, v304) = (v354, v353);
										break 'b70;
									}
								} else {
									(v303, v304) = (v217, v218);
									break 'b70;
								}
							}
						}
						v305 = bic_r(v215, v303);
						v306 = any(&v305);
						if v306 {
							v387 = v216.wrapping_add(1u32);
							if v306 {
								if ((v387 < v212)) {
									(v215, v216, v217, v218) = (v305, v387, v303, v304);
									continue 'l42;
								} else {
									(v224, v225) = (v303, v304);
									break 'b43;
								}
							} else {
								(v224, v225) = (v303, v304);
								break 'b43;
							}
						} else {
							(v224, v225) = (v303, v304);
							break 'b43;
						}
					}
				} else {
					(v224, v225) = (v16, v37);
					break 'b43;
				}
			}
			v226 = bic_r(v10, v224);
			v227 = if any(&v226) { false } else { v225 };
			v58 = v227;
			break 'b3;
		}
	}
	return v58;
}

