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
pub(super) unsafe fn ia045847fff5f3e43(cx: &Cx, fp: *mut u8, k: R<1>, a27: u32, a28: R<1>) {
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
	i55014eab7f2cb483(cx, fp.wrapping_add(20480), v41);
	v100 = (fp as u64).wrapping_add(37376);
	core::ptr::copy((v100 as u64) as *const u8, (v98 as u64) as *mut u8, 176);
	core::ptr::copy((v98 as u64) as *const u8, (v97 as u64) as *mut u8, 176);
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

/// `consolidate_open`'s chunk of every lane.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ia045cdf9c6eeacfd(cx: Cx) {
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
	i2cb286fefd9ffa87(cx, fp.wrapping_add(8192), v1, v34, v35, v66, v67, v68);
	return;
}

/// `sk_log2_q30`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ia070d71a2f4f9226(cx: &Cx, fp: *mut u8, k: R<1>, a0: R<2>) -> R<2> {
	let mut v5: R<1>;
	let mut v10: R<2>;
	let mut v13: R<2>;
	let mut v15: R<2>;
	let mut v17: R<2>;
	let mut v18: R<2>;
	let mut v19: u32;
	let mut v21: R<2>;
	let mut v22: R<2>;
	let mut v25: R<1>;
	let mut v26: R<1>;
	let mut v28: R<2>;
	let mut v30: R<2>;
	let mut v31: bool;
	let mut v36: u32;
	v5 = k;
	v10 = { let w0 = l64(a0); r64({ let mut _o = [0u64; 8]; let mut j = 0usize; while j < 8 { _o[j] = ((((w0[j] as u64)).leading_zeros() as u64) as u64); j += 1; } _o }) };
	v13 = sub64(splat64(63u64 as u64), cat_w((lo::<1, 2>(v10)), R([vdupq_n_u32(0); 1])));
	v15 = shrv64(shl64(a0, (30u64 as u32) % 64), and_r(lo::<1, 2>(v13), splat(63)));
	(v17, v18, v19) = (v15, splat64(0u64 as u64), 0u32);
	'l1: loop {
		'b6: {
			v21 = shr64(mul64(v17, v17), (30u64 as u32) % 64);
			v22 = shl64(v18, (1u64 as u32) % 64);
			v25 = ge64(v21, splat64(1u64.wrapping_shl(31u64 as u32) as u64));
			v26 = and_r(v5, v25);
			v28 = bsl_w(v26, shr64(v21, (1u64 as u32) % 64), v21);
			v30 = bsl_w(v26, orr_r(v22, splat64(1u64 as u64)), v22);
			v31 = any(&v5);
			if v31 {
				v36 = v19.wrapping_add(1u32);
				if v31 {
					if ((v36 < 30u32)) {
						(v17, v18, v19) = (v28, v30, v36);
						continue 'l1;
					} else {
						break 'b6;
					}
				} else {
					break 'b6;
				}
			} else {
				break 'b6;
			}
		}
		return orr_r(shl64(v13, (30u64 as u32) % 64), v30);
	}
}

/// `packed_get`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ia0a1be4a8de81a3a(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: u32, a2: u32) -> i64 {
	let mut v4: R<1>;
	let mut v11: u64;
	let mut v13: u32;
	let mut v16: i64;
	let mut v26: i64;
	let mut v18: u64;
	let mut v19: i64;
	let mut v21: i64;
	let mut v23: u32;
	let mut v28: i64;
	let mut v35: i64;
	let mut v36: u64;
	let mut v41: i64;
	let mut v46: u64;
	let mut v49: i64;
	'b3: {
		v4 = k;
		v11 = if9e48d189e19fa0e(cx, fp.wrapping_add(2560), v4, a0, a2);
		v13 = (((v11.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
		if ((v13 == 0u32)) {
			v16 = ie535bfe0968ab66d(cx, fp.wrapping_add(2560), v4, v11, a1);
			v26 = v16;
			break 'b3;
		} else {
			'b6: {
				v18 = if9e48d189e19fa0e(cx, fp.wrapping_add(2560), v4, a0, 0u32);
				v19 = ie535bfe0968ab66d(cx, fp.wrapping_add(2560), v4, v18, a1);
				v21 = i0447c146b5ae6d6f(cx, fp.wrapping_add(2560), v4, v11.wrapping_add(8u64), a1);
				v23 = (((v11.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
				if ((v23 == 0u32)) {
					break 'b6;
				} else {
					if ((v23 >= 63u32)) {
						break 'b6;
					} else {
						v35 = i0447c146b5ae6d6f(cx, fp.wrapping_add(2560), v4, v11.wrapping_add(72u64), a1);
						v36 = (v23 as u64);
						v41 = v35.wrapping_add(((v19 & ((1u64.wrapping_shl(v36 as u32).wrapping_sub(1u64) as i64)))));
						v46 = ((v21.wrapping_add(v19.wrapping_shr(((v23 as i64)) as u32)) as u64)).wrapping_shl(v36 as u32);
						v49 = (((v46 | ((v41 as u64)))) as i64);
						v26 = v49;
						break 'b3;
					}
				}
			}
			v28 = v21.wrapping_add(v19);
			v26 = v28;
			break 'b3;
		}
	}
	return v26;
}

/// `consolidate_passes_items_n`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ia11e3250d84c67ec(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: u64, a2: u64, a4: u64, a5: u64) -> u32 {
	let a3: u64 = (*cx.argv.add(3) as u64);
	let mut v2: R<1>;
	let mut v10: u64;
	let mut v12: u64;
	let mut v15: u32;
	let mut v16: u64;
	let mut v17: u32;
	let mut v18: u64;
	let mut v19: u64;
	let mut v21: u64;
	let mut v24: u64;
	let mut v25: u32;
	let mut v26: u64;
	let mut v28: u32;
	let mut v33: u32;
	'b3: {
		v2 = k;
		v10 = (fp as u64).wrapping_add(14336);
		ief93e876a038bd56(cx, fp.wrapping_add(26112), v2, a0, a1, a2, true);
		v12 = (fp as u64).wrapping_add(46080);
		core::ptr::copy((v12 as u64) as *const u8, (v10 as u64) as *mut u8, 216);
		v15 = (((v10.wrapping_add(212u64) as u64)) as *const u32).read_unaligned();
		v16 = a1.wrapping_add(4u64);
		v17 = (((v16 as u64)) as *const u32).read_unaligned();
		v18 = i3da52405010071fc(cx, fp.wrapping_add(26112), v2, a0, v17);
		v19 = (fp as u64).wrapping_add(23296);
		i2aad52c6f8475174(cx, fp.wrapping_add(26112), v2, v18, v15);
		v21 = (fp as u64).wrapping_add(29184);
		core::ptr::copy((v21 as u64) as *const u8, (v19 as u64) as *mut u8, 64);
		v24 = (((v19.wrapping_add(0u64) as u64)) as *const u64).read_unaligned();
		v25 = (((v16 as u64)) as *const u32).read_unaligned();
		v26 = i3da52405010071fc(cx, fp.wrapping_add(26112), v2, a0, v25);
		v28 = (((v24.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
		if ((v28 < v15)) {
			v33 = v15;
			break 'b3;
		} else {
			v33 = 0u32;
			break 'b3;
		}
	}
	return v33;
}

/// `clif_f17_end`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ia14f347549187552(cx: &Cx, fp: *mut u8, k: R<1>, a0: R<2>, a1: R<2>, a2: R<2>, a3: R<1>) -> R<1> {
	let mut v0: R<1>;
	let mut v8: R<1>;
	let mut v12: R<2>;
	let mut v13: R<1>;
	let mut v15: R<1>;
	let mut v16: R<1>;
	let mut v17: R<1>;
	let mut v18: R<1>;
	let mut v20: R<1>;
	let mut v21: R<1>;
	let mut v22: R<1>;
	let mut v23: R<1>;
	let mut v25: R<1>;
	let mut v26: R<1>;
	v0 = k;
	v8 = i5662cc0c6eb3fcbe(cx, fp.wrapping_add(3584), v0, a0, a1, a2, a3);
	v12 = add64(a1, splat64((((92u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64)) as u64));
	v13 = lda_u32(v12, v0);
	v15 = clt_r(v8, v13);
	v16 = bic_r(v0, v15);
	v17 = bsl_r(v16, v13, v8);
	v18 = iba1d3d6b96643c9d(cx, fp.wrapping_add(2048), v0, a0, a1, a2, a3);
	v20 = clt_r(v18, v17);
	v21 = bic_r(v0, v20);
	v22 = bsl_r(v21, v18, v17);
	v23 = lda_u32(v12, v0);
	v25 = clt_r(v22, v23);
	v26 = bic_r(v0, v25);
	return bsl_r(v26, v23, v22);
}

/// `ch_pv_joins`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ia186a4ef58121dd7(cx: &Cx, fp: *mut u8, k: R<1>, a0: R<2>, a1: R<2>, a2: R<2>, a3: R<1>) -> R<1> {
	let mut v3: R<1>;
	let mut v8: R<1>;
	let mut v9: R<2>;
	let mut v11: R<1>;
	let mut v13: R<1>;
	let mut v14: R<1>;
	let mut v15: R<1>;
	let mut v16: bool;
	let mut v19: R<1>;
	let mut v22: R<1>;
	let mut v25: R<1>;
	let mut v26: R<1>;
	let mut v27: R<1>;
	let mut v28: bool;
	let mut v31: R<1>;
	let mut v34: R<1>;
	let mut v37: R<1>;
	'b3: {
		v3 = k;
		v8 = i99bb09bf86fb25f8(cx, fp.wrapping_add(10240), v3, a0, a1, a2, a3);
		v9 = ibb2f50613f149b10(cx, fp.wrapping_add(10240), v3, a0, a1, a2, v8);
		v11 = lda_u32(add64(a1, splat64(424u64 as u64)), v3);
		v13 = ne64(v9, cat_w(v11, R([vdupq_n_u32(0); 1])));
		v14 = v13;
		v15 = and_r(v3, v14);
		v16 = any(&v15);
		if v16 {
			v19 = lda_u32(add64(a1, splat64(420u64 as u64)), v15);
			v22 = bsl_r(v15, ne64(v9, cat_w(v19, R([vdupq_n_u32(0); 1]))), v13);
			v25 = v22;
			break 'b3;
		} else {
			v25 = v13;
			break 'b3;
		}
	}
	'b6: {
		v26 = v25;
		v27 = and_r(v3, v26);
		v28 = any(&v27);
		if v28 {
			v31 = lda_u32(add64(a1, splat64(428u64 as u64)), v27);
			v34 = bsl_r(v27, ne64(v9, cat_w(v31, R([vdupq_n_u32(0); 1]))), v25);
			v37 = v34;
			break 'b6;
		} else {
			v37 = v25;
			break 'b6;
		}
	}
	return v37;
}

/// `ix_less`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ia1928031022b2fda(cx: &Cx, fp: *mut u8, k: R<1>, a0: R<2>, a1: R<1>, a2: R<1>) -> R<1> {
	let mut v0: R<1>;
	let mut v18: R<2>;
	let mut v19: R<1>;
	let mut v20: R<1>;
	let mut v21: R<1>;
	let mut v22: R<1>;
	let mut v24: R<1>;
	let mut v25: R<1>;
	let mut v26: R<1>;
	let mut v27: R<1>;
	let mut v28: bool;
	let mut v30: R<2>;
	let mut v31: R<1>;
	let mut v33: R<1>;
	let mut v34: R<1>;
	let mut v35: bool;
	let mut v38: R<1>;
	let mut v41: R<2>;
	let mut v42: R<1>;
	let mut v44: R<1>;
	let mut v45: R<2>;
	let mut v46: R<1>;
	let mut v48: R<2>;
	let mut v49: R<1>;
	let mut v51: R<2>;
	let mut v53: R<1>;
	let mut v54: R<1>;
	let mut v56: R<1>;
	let mut v61: R<1>;
	let mut v62: R<1>;
	let mut v65: R<1>;
	let mut v66: R<1>;
	let mut v67: R<1>;
	let mut v68: bool;
	let mut v71: R<1>;
	let mut v73: R<1>;
	let mut v74: R<1>;
	let mut v75: bool;
	let mut v79: R<1>;
	let mut v81: R<1>;
	let mut v82: R<2>;
	let mut v83: R<2>;
	let mut v87: R<1>;
	let mut v95: R<1>;
	let mut v96: u32;
	let mut v97: R<1>;
	let mut v98: R<1>;
	let mut v90: R<1>;
	let mut v91: R<1>;
	let mut v99: bool;
	let mut v92: R<1>;
	let mut v93: bool;
	let mut v109: R<1>;
	let mut v110: R<1>;
	let mut v111: bool;
	let mut v101: R<1>;
	let mut v102: R<1>;
	let mut v143: R<2>;
	let mut v144: R<2>;
	let mut v145: R<1>;
	let mut v150: R<2>;
	let mut v151: R<1>;
	let mut v152: R<2>;
	let mut v153: R<1>;
	let mut v154: R<1>;
	let mut v155: R<2>;
	let mut v156: R<1>;
	let mut v161: R<2>;
	let mut v162: R<1>;
	let mut v163: R<1>;
	let mut v164: R<1>;
	let mut v166: R<1>;
	let mut v167: R<1>;
	let mut v169: R<1>;
	let mut v170: R<1>;
	let mut v171: R<1>;
	let mut v173: R<1>;
	let mut v114: R<2>;
	let mut v117: R<2>;
	let mut v121: R<1>;
	let mut v122: R<1>;
	let mut v123: R<2>;
	let mut v124: R<1>;
	let mut v126: R<2>;
	let mut v127: R<1>;
	let mut v129: R<2>;
	let mut v131: R<1>;
	let mut v132: R<1>;
	let mut v134: R<1>;
	let mut v135: R<1>;
	let mut v136: R<1>;
	let mut v137: bool;
	let mut v103: R<1>;
	let mut v105: R<1>;
	let mut v106: R<1>;
	let mut v140: u32;
	'b5: {
		v0 = k;
		v18 = add64(a0, splat64(20u64 as u64));
		v19 = lda_u32(v18, v0);
		v20 = bsl_r(v0, { let w0 = words1(a1); let w1 = words1(v19); regs1({ let mut _o = [0u32; 8]; let mut j = 0usize; while j < 8 { _o[j] = ((((w0[j] as u32)).checked_div(((w1[j] as u32))).unwrap_or(0)) as u32); j += 1; } _o }) }, R([vdupq_n_u32(0); 1]));
		v21 = lda_u32(v18, v0);
		v22 = bsl_r(v0, { let w0 = words1(a2); let w1 = words1(v21); regs1({ let mut _o = [0u32; 8]; let mut j = 0usize; while j < 8 { _o[j] = ((((w0[j] as u32)).checked_div(((w1[j] as u32))).unwrap_or(0)) as u32); j += 1; } _o }) }, R([vdupq_n_u32(0); 1]));
		v24 = cne_r(v20, v22);
		v25 = and_r(v0, v24);
		v26 = clt_r(v20, v22);
		v27 = bic_r(v0, v25);
		v28 = any(&v27);
		if v28 {
			'b6: {
				v30 = add64(a0, splat64(32u64 as u64));
				v31 = lda_u32(v30, v27);
				v33 = cge_r(v20, v31);
				v34 = and_r(v27, v33);
				v35 = any(&v34);
				if v35 {
					v41 = lda_u64(add64(a0, splat64(256u64 as u64)), v34);
					v42 = lda_u32(v30, v34);
					v44 = i141e024dd3ed6d00(cx, fp.wrapping_add(12288), v34, v41, sub_r(v20, v42));
					v45 = add64(a0, splat64(40u64 as u64));
					v46 = lda_u32(v18, v34);
					v48 = i5d0728b001849c48(cx, fp.wrapping_add(12288), v34, v45, bsl_r(v34, { let w0 = words1(a1); let w1 = words1(v46); regs1({ let mut _o = [0u32; 8]; let mut j = 0usize; while j < 8 { _o[j] = ((((w0[j] as u32)).checked_rem(((w1[j] as u32))).unwrap_or(0)) as u32); j += 1; } _o }) }, R([vdupq_n_u32(0); 1])), v44);
					v49 = lda_u32(v18, v34);
					v51 = i5d0728b001849c48(cx, fp.wrapping_add(12288), v34, v45, bsl_r(v34, { let w0 = words1(a2); let w1 = words1(v49); regs1({ let mut _o = [0u32; 8]; let mut j = 0usize; while j < 8 { _o[j] = ((((w0[j] as u32)).checked_rem(((w1[j] as u32))).unwrap_or(0)) as u32); j += 1; } _o }) }, R([vdupq_n_u32(0); 1])), v44);
					v53 = ne64(v48, v51);
					v54 = bic_r(v34, v53);
					v56 = and_r(lt64s(v48, v51), splat(1));
					v61 = bsl_r(v34, cne_r(bsl_r(v54, and_r(clt_r(a1, a2), splat(1)), v56), R([vdupq_n_u32(0); 1])), v26);
					v62 = orr_r(v25, v34);
					(v65, v66) = (v62, v61);
					break 'b6;
				} else {
					(v65, v66) = (v25, v26);
					break 'b6;
				}
			}
			v67 = bic_r(v27, v65);
			v68 = any(&v67);
			if v68 {
				'b12: {
					v71 = lda_u32(add64(a0, splat64(28u64 as u64)), v67);
					v73 = cge_r(v20, v71);
					v74 = and_r(v67, v73);
					v75 = any(&v74);
					if v75 {
						v79 = lda_u32(add64(a0, splat64(36u64 as u64)), v74);
						v81 = add_r(v79, mul_r(v20, splat(120u32 as u32)));
						v82 = add64(a0, splat64(8u64 as u64));
						v83 = lda_u64(v82, v74);
						v87 = lda_u32_o(add64(v83, cat_w(add_r(v81, splat(0u32 as u32)), R([vdupq_n_u32(0); 1]))), v74);
						(v95, v96, v97, v98) = (v74, 0u32, v66, v65);
						'l11: loop {
							'b19: {
								v99 = any(&v95);
								if v99 {
									v109 = clt_r(splat(v96 as u32), v87);
									v110 = and_r(v95, v109);
									v111 = any(&v110);
									if v111 {
										v114 = lda_u64(v82, v110);
										v117 = add64(add64(v114, cat_w(v81, R([vdupq_n_u32(0); 1]))), splat64(8u64 as u64));
										v121 = lda_u16(add64(v117, splat64(((2u32.wrapping_mul(v96) as u64)) as u64)), v110);
										v122 = v121;
										v123 = add64(a0, splat64(40u64 as u64));
										v124 = lda_u32(v18, v110);
										v126 = i5d0728b001849c48(cx, fp.wrapping_add(12288), v110, v123, bsl_r(v110, { let w0 = words1(a1); let w1 = words1(v124); regs1({ let mut _o = [0u32; 8]; let mut j = 0usize; while j < 8 { _o[j] = ((((w0[j] as u32)).checked_rem(((w1[j] as u32))).unwrap_or(0)) as u32); j += 1; } _o }) }, R([vdupq_n_u32(0); 1])), v122);
										v127 = lda_u32(v18, v110);
										v129 = i5d0728b001849c48(cx, fp.wrapping_add(12288), v110, v123, bsl_r(v110, { let w0 = words1(a2); let w1 = words1(v127); regs1({ let mut _o = [0u32; 8]; let mut j = 0usize; while j < 8 { _o[j] = ((((w0[j] as u32)).checked_rem(((w1[j] as u32))).unwrap_or(0)) as u32); j += 1; } _o }) }, R([vdupq_n_u32(0); 1])), v122);
										v131 = ne64(v126, v129);
										v132 = and_r(v110, v131);
										v134 = bsl_r(v132, lt64s(v126, v129), v97);
										v135 = orr_r(v98, v132);
										v136 = bic_r(v110, v135);
										v137 = any(&v136);
										if v137 {
											v140 = v96.wrapping_add(1u32);
											(v95, v96, v97, v98) = (v136, v140, v134, v135);
											continue 'l11;
										} else {
											(v101, v102) = (v135, v134);
											break 'b19;
										}
									} else {
										(v101, v102) = (v98, v97);
										break 'b19;
									}
								} else {
									(v101, v102) = (v98, v97);
									break 'b19;
								}
							}
							v103 = bic_r(v74, v101);
							v105 = bsl_r(v103, clt_r(a1, a2), v102);
							v106 = orr_r(v101, v103);
							(v90, v91) = (v106, v105);
							break 'b12;
						}
					} else {
						(v90, v91) = (v65, v66);
						break 'b12;
					}
				}
				v92 = bic_r(v67, v90);
				v93 = any(&v92);
				if v93 {
					v143 = lda_u64(a0, v92);
					v144 = add64(a0, splat64(16u64 as u64));
					v145 = lda_u32(v144, v92);
					v150 = lda_u64_o(add64(v143, cat_w(add_r(v145, mul_r(splat(8u32 as u32), a1)), R([vdupq_n_u32(0); 1]))), v92);
					v151 = lo::<1, 2>(v150);
					v152 = add64(a0, splat64(24u64 as u64));
					v153 = lda_u32(v152, v92);
					v154 = and_r(v151, v153);
					v155 = lda_u64(a0, v92);
					v156 = lda_u32(v144, v92);
					v161 = lda_u64_o(add64(v155, cat_w(add_r(v156, mul_r(splat(8u32 as u32), a2)), R([vdupq_n_u32(0); 1]))), v92);
					v162 = lo::<1, 2>(v161);
					v163 = lda_u32(v152, v92);
					v164 = and_r(v162, v163);
					v166 = cne_r(v154, v164);
					v167 = and_r(v92, v166);
					v169 = bsl_r(v167, clt_r(v154, v164), v91);
					v170 = orr_r(v90, v167);
					v171 = bic_r(v92, v170);
					v173 = bsl_r(v171, clt_r(a1, a2), v169);
					v38 = v173;
					break 'b5;
				} else {
					v38 = v91;
					break 'b5;
				}
			} else {
				v38 = v66;
				break 'b5;
			}
		} else {
			v38 = v26;
			break 'b5;
		}
	}
	return v38;
}

/// `blooms_n`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ia19822c13d985bf6(cx: &Cx, fp: *mut u8, k: R<1>, a0: R<2>) -> R<1> {
	let mut v1: R<1>;
	let mut v7: u64;
	let mut v9: R<1>;
	let mut v10: R<1>;
	let mut v11: bool;
	let mut v18: R<1>;
	let mut v19: u32;
	let mut v20: R<1>;
	let mut v14: u32;
	let mut v16: R<1>;
	let mut v21: bool;
	let mut v24: R<1>;
	let mut v26: R<1>;
	let mut v27: R<1>;
	let mut v28: bool;
	let mut v35: R<1>;
	let mut v37: R<1>;
	let mut v38: R<1>;
	let mut v41: R<1>;
	let mut v44: u32;
	'b4: {
		v1 = k;
		v7 = (l64(a0)[first(&v1) & 7] as u64);
		v9 = eq64(a0, splat64(v7 as u64));
		v10 = bic_r(v1, v9);
		v11 = any(&v10);
		if v11 {
			(v18, v19, v20) = (v1, 0u32, splat(0u32 as u32));
			'l3: loop {
				v21 = any(&v18);
				if v21 {
					v24 = lda_u32(add64(a0, splat64(24u64 as u64)), v18);
					v26 = clt_r(splat(v19 as u32), v24);
					v27 = and_r(v18, v26);
					v28 = any(&v27);
					if v28 {
						v35 = lda_u32(add64(a0, splat64(((64u32.wrapping_add(v19.wrapping_mul(16u32)) as u64)) as u64)), v27);
						v37 = ceq_r(v35, splat(16u32 as u32));
						v38 = bic_r(v27, v37);
						v41 = bsl_r(v27, add_r(v20, bsl_r(v38, splat(0u32 as u32), splat(1u32 as u32))), v20);
						if v28 {
							v44 = v19.wrapping_add(1u32);
							(v18, v19, v20) = (v27, v44, v41);
							continue 'l3;
						} else {
							v16 = v41;
							break 'b4;
						}
					} else {
						v16 = v20;
						break 'b4;
					}
				} else {
					v16 = v20;
					break 'b4;
				}
			}
		} else {
			v14 = i82a11ea577231726(cx, fp.wrapping_add(0), v1, v7);
			v16 = splat(v14 as u32);
			break 'b4;
		}
	}
	return v16;
}

/// `k0_doc`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ia1d42cf53dee8705(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: u64, a2: u64, a3: R<1>) {
	let mut v1: R<1>;
	let mut v15: R<1>;
	let mut v18: R<1>;
	let mut v21: R<2>;
	let mut v23: R<2>;
	let mut v26: R<1>;
	let mut v29: R<2>;
	let mut v32: R<1>;
	let mut v35: R<2>;
	let mut v37: R<2>;
	let mut v40: R<1>;
	let mut v43: R<2>;
	let mut v46: R<1>;
	let mut v49: R<2>;
	let mut v52: R<1>;
	let mut v55: R<2>;
	let mut v57: R<2>;
	let mut v58: R<2>;
	let mut v62: R<2>;
	let mut v66: R<2>;
	let mut v68: R<2>;
	let mut v70: R<2>;
	let mut v72: R<2>;
	let mut v75: R<2>;
	let mut v77: R<2>;
	let mut v79: R<2>;
	v1 = k;
	v15 = mul_r(splat(8u32 as u32), a3);
	v18 = add_r(splat(352u32 as u32), mul_r(splat(8u32 as u32), add_r(v15, splat(1u32 as u32))));
	v21 = ldg_u64_o((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v1, v18), 1);
	v23 = i6c2029adf23c09f0(cx, fp.wrapping_add(18432), v1, a0, (lo::<1, 2>(v21)));
	v26 = add_r(splat(352u32 as u32), mul_r(splat(8u32 as u32), add_r(v15, splat(4u32 as u32))));
	v29 = ldg_u64_o((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v1, v26), 1);
	v32 = add_r(splat(352u32 as u32), mul_r(splat(8u32 as u32), add_r(v15, splat(2u32 as u32))));
	v35 = ldg_u64_o((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v1, v32), 1);
	v37 = i6c2029adf23c09f0(cx, fp.wrapping_add(18432), v1, a0, (lo::<1, 2>(v35)));
	v40 = add_r(splat(352u32 as u32), mul_r(splat(8u32 as u32), add_r(v15, splat(6u32 as u32))));
	v43 = ldg_u64_o((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v1, v40), 1);
	v46 = add_r(splat(352u32 as u32), mul_r(splat(8u32 as u32), add_r(v15, splat(7u32 as u32))));
	v49 = ldg_u64_o((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v1, v46), 1);
	v52 = add_r(splat(352u32 as u32), mul_r(splat(8u32 as u32), add_r(v15, splat(3u32 as u32))));
	v55 = ldg_u64_o((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v1, v52), 1);
	v57 = i6c2029adf23c09f0(cx, fp.wrapping_add(18432), v1, a0, (lo::<1, 2>(v55)));
	v58 = fla((fp as u64).wrapping_add(20224), 184);
	stj_u64(v1, add64(v23, v29), |j| (((fp as u64).wrapping_add(20224)).wrapping_add(j as u64 * 184)) as *mut u8);
	v62 = fla((fp as u64).wrapping_add(20232), 184);
	stj_u64(v1, add64(v37, v43), |j| (((fp as u64).wrapping_add(20232)).wrapping_add(j as u64 * 184)) as *mut u8);
	v66 = fla((fp as u64).wrapping_add(20240), 184);
	stj_u64(v1, v57, |j| (((fp as u64).wrapping_add(20240)).wrapping_add(j as u64 * 184)) as *mut u8);
	v68 = fla((fp as u64).wrapping_add(20248), 184);
	stj_u64(v1, splat64(a2 as u64), |j| (((fp as u64).wrapping_add(20248)).wrapping_add(j as u64 * 184)) as *mut u8);
	v70 = fla((fp as u64).wrapping_add(20256), 184);
	stj_u64(v1, splat64(0u64 as u64), |j| (((fp as u64).wrapping_add(20256)).wrapping_add(j as u64 * 184)) as *mut u8);
	v72 = ld_u64(((fp as u64).wrapping_add(20232)) as *const u8, iota(0), 184);
	i7692c9ded6f29afa(cx, fp.wrapping_add(32256), v1, v72, v49, add64(v58, splat64(40u64 as u64)));
	v75 = fla((fp as u64).wrapping_add(26112), 184);
	cpyb((fp as u64).wrapping_add(26112), (fp as u64).wrapping_add(20224), &v1, 184);
	v77 = fla((fp as u64).wrapping_add(6400), 184);
	cpyb((fp as u64).wrapping_add(6400), (fp as u64).wrapping_add(26112), &v1, 184);
	v79 = fla((fp as u64).wrapping_add(12288), 184);
	cpyb((fp as u64).wrapping_add(12288), (fp as u64).wrapping_add(6400), &v1, 184);
	return ;
}

/// `clif_f16_parent`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ia1f5663387498298(cx: &Cx, fp: *mut u8, k: R<1>, a0: R<2>, a1: R<2>, a2: R<2>, a3: R<1>) -> R<1> {
	let mut v3: R<1>;
	let mut v9: R<1>;
	let mut v13: u32;
	let mut v14: R<2>;
	let mut v16: R<1>;
	let mut v17: R<2>;
	let mut v18: R<1>;
	let mut v19: R<1>;
	let mut v20: R<1>;
	let mut v21: bool;
	let mut v30: R<1>;
	let mut v31: R<1>;
	let mut v32: bool;
	let mut v36: R<1>;
	let mut v37: R<1>;
	let mut v38: R<1>;
	let mut v39: R<1>;
	let mut v40: R<1>;
	let mut v41: bool;
	let mut v23: R<1>;
	let mut v45: R<1>;
	let mut v47: R<2>;
	let mut v48: R<2>;
	v3 = k;
	v9 = R([vdupq_n_u32(0); 1]);
	v13 = 0u32;
	v14 = i86954a79f5145d41(cx, fp.wrapping_add(2048), v3, a0, a1, a2, a3);
	(v16, v17, v18, v19, v20) = (v3, v14, splat(0u32 as u32), splat(v13 as u32), v9);
	'l1: loop {
		'b6: {
			v21 = any(&v16);
			if v21 {
				v30 = ne64(and_r(v17, splat64(1u64.wrapping_shl(32u64 as u32) as u64)), splat64(0u64 as u64));
				v31 = and_r(v16, v30);
				v32 = any(&v31);
				if v32 {
					v36 = cge_r(v18, splat(8u32 as u32));
					v37 = and_r(v31, v36);
					v38 = bsl_r(v37, splat(4294967295u32 as u32), v19);
					v39 = orr_r(v20, v37);
					v40 = bic_r(v31, v39);
					v41 = any(&v40);
					if v41 {
						v45 = bsl_r(v40, add_r(v18, splat(1u32 as u32)), v18);
						v47 = i86954a79f5145d41(cx, fp.wrapping_add(2048), v40, a0, a1, a2, (lo::<1, 2>(v17)));
						v48 = bsl_w(v40, v47, v17);
						(v16, v17, v18, v19, v20) = (v40, v48, v45, v38, v39);
						continue 'l1;
					} else {
						(v16, v17, v18, v19, v20) = (v40, v17, v18, v38, v39);
						continue 'l1;
					}
				} else {
					break 'b6;
				}
			} else {
				break 'b6;
			}
		}
		v23 = bic_r(v3, v20);
		return bsl_r(v23, (lo::<1, 2>(v17)), v19);
	}
}

/// `ord_a1`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ia1ff5dfee310e278(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64) -> u32 {
	let mut v2: R<1>;
	let mut v11: u32;
	let mut v13: u32;
	let mut v15: u32;
	let mut v16: u64;
	let mut v19: u32;
	let mut v20: u64;
	let mut v24: u32;
	let mut v21: u32;
	let mut v22: bool;
	let mut v30: u64;
	let mut v40: u32;
	'b4: {
		v2 = k;
		v11 = (((a0.wrapping_add(108u64) as u64)) as *const u32).read_unaligned();
		v13 = (((a0.wrapping_add(132u64) as u64)) as *const u32).read_unaligned();
		v15 = (((a0.wrapping_add(120u64) as u64)) as *const u32).read_unaligned();
		v16 = (v11 as u64);
		if ((64u64 < v16)) {
			(v19, v20) = (0u32, 64u64);
			'l3: loop {
				v21 = v19.wrapping_add(1u32);
				v22 = any(&v2);
				if v22 {
					v30 = v20.wrapping_mul(16u64);
					if v22 {
						if ((v30 < v16)) {
							(v19, v20) = (v21, v30);
							continue 'l3;
						} else {
							v24 = v21;
							break 'b4;
						}
					} else {
						v24 = v21;
						break 'b4;
					}
				} else {
					v24 = v21;
					break 'b4;
				}
			}
		} else {
			v24 = 0u32;
			break 'b4;
		}
	}
	'b11: {
		if ((v24.checked_rem(2u32).unwrap_or(0) == 0u32)) {
			v40 = v13;
			break 'b11;
		} else {
			v40 = v15;
			break 'b11;
		}
	}
	return v40;
}

/// `anti_rows_header`'s chunk of every lane.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ia22feee82bd9cd02(cx: Cx) {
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
	let mut v36: u32;
	let mut v40: u32;
	let mut v45: u32;
	let mut v50: u32;
	let mut v64: u32;
	let mut v65: R<1>;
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
	v64 = (if (0u32 as usize) < 3 { cx.l.group[(0u32 as usize)] } else { 0 }) as u32;
	v65 = iota(cx.lid0);
	id18313677e998e73(cx, fp.wrapping_add(8192), v1, v64, v65);
	return;
}

