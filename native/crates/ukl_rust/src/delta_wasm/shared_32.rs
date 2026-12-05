//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use rerail_ukl_lanes::wasm::simd128::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::wasm::w8::*;
use super::shared::*;

/// `k0_pass_header_inner`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i6b5d635ad60f986f(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u32, a28: R<2>) {
	let mut v41: R<2>;
	let mut v92: u32;
	let mut v94: u32;
	let mut v95: u32;
	let mut v96: u64;
	let mut v97: u64;
	let mut v99: u64;
	let mut v102: u32;
	let mut v106: u32;
	let mut v110: u64;
	let mut v113: u64;
	let mut v119: u64;
	let mut v120: u64;
	let mut v121: u64;
	let mut v124: R<2>;
	let mut v129: u32;
	let mut v130: R<2>;
	let mut v131: R<2>;
	let mut v132: R<2>;
	let mut v133: bool;
	let mut v136: u32;
	let mut v137: bool;
	let mut v140: R<2>;
	let mut v152: R<2>;
	let mut v148: u32;
	let mut v150: R<2>;
	let mut v141: R<2>;
	let mut v142: R<2>;
	let mut v143: R<2>;
	let mut v144: bool;
	let mut v153: R<2>;
	let mut v155: u64;
	let mut v156: u32;
	let mut v162: u64;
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
	let mut v291: u32;
	let mut v292: u64;
	let mut v293: u64;
	let mut v294: u32;
	let mut v295: u64;
	let mut v297: u64;
	let mut v301: u32;
	let mut v306: u64;
	let mut v307: u32;
	let mut v308: u64;
	let mut v311: u32;
	let mut v312: u64;
	let mut v315: u32;
	let mut v316: u64;
	let mut v319: u32;
	let mut v320: u64;
	let mut v323: u32;
	let mut v324: u64;
	let mut v327: u32;
	let mut v328: u64;
	let mut v331: u32;
	let mut v332: u64;
	let mut v335: u32;
	let mut v336: u64;
	let mut v339: u32;
	let mut v340: u64;
	let mut v343: u32;
	let mut v344: u64;
	let mut v347: u32;
	let mut v348: u64;
	let mut v351: u32;
	let mut v352: u64;
	let mut v355: u32;
	let mut v356: u64;
	let mut v359: u32;
	let mut v360: u64;
	let mut v363: u32;
	let mut v364: u64;
	let mut v367: u32;
	let mut v368: u64;
	let mut v371: u32;
	let mut v372: u64;
	let mut v375: u32;
	let mut v376: u64;
	let mut v379: u32;
	let mut v380: u64;
	let mut v383: u32;
	let mut v384: u64;
	let mut v387: u32;
	let mut v388: u64;
	let mut v391: u32;
	let mut v392: u64;
	let mut v395: u32;
	let mut v396: u64;
	let mut v399: u32;
	let mut v400: u64;
	let mut v403: u32;
	let mut v404: u64;
	let mut v407: u32;
	let mut v408: u64;
	let mut v411: u32;
	let mut v412: u64;
	let mut v415: u32;
	let mut v416: u64;
	let mut v419: u32;
	let mut v420: u64;
	let mut v423: u32;
	let mut v424: u64;
	let mut v427: u32;
	let mut v428: u64;
	let mut v431: u32;
	let mut v432: u64;
	let mut v435: u32;
	let mut v436: u64;
	let mut v437: u64;
	let mut v438: u32;
	let mut v439: u64;
	let mut v441: u64;
	let mut v445: u32;
	let mut v450: u64;
	let mut v451: u32;
	let mut v452: u64;
	let mut v455: u32;
	let mut v456: u64;
	let mut v459: u32;
	let mut v460: u64;
	let mut v463: u32;
	let mut v464: u64;
	let mut v467: u32;
	let mut v468: u64;
	let mut v471: u32;
	let mut v472: u64;
	let mut v475: u32;
	let mut v476: u64;
	let mut v479: u32;
	let mut v480: u64;
	let mut v483: u32;
	let mut v484: u64;
	let mut v487: u32;
	let mut v488: u64;
	let mut v491: u32;
	let mut v492: u64;
	let mut v495: u32;
	let mut v496: u64;
	let mut v499: u32;
	let mut v500: u64;
	let mut v503: u32;
	let mut v504: u64;
	let mut v507: u32;
	let mut v508: u64;
	let mut v511: u32;
	let mut v512: u64;
	let mut v515: u32;
	let mut v516: u64;
	let mut v519: u32;
	let mut v520: u64;
	let mut v523: u32;
	let mut v524: u64;
	let mut v527: u32;
	let mut v528: u64;
	let mut v531: u32;
	let mut v532: u64;
	let mut v535: u32;
	let mut v536: u64;
	let mut v539: u32;
	let mut v540: u64;
	let mut v543: u32;
	let mut v544: u64;
	let mut v547: u32;
	let mut v548: u64;
	let mut v551: u32;
	let mut v552: u64;
	let mut v555: u32;
	let mut v556: u64;
	let mut v559: u32;
	let mut v560: u64;
	let mut v563: u32;
	let mut v564: u64;
	let mut v567: u32;
	let mut v568: u64;
	let mut v571: u32;
	let mut v572: u64;
	let mut v575: u32;
	let mut v576: u64;
	let mut v579: u32;
	let mut v580: u64;
	let mut v581: u64;
	let mut v582: u32;
	let mut v583: u64;
	let mut v585: u64;
	let mut v589: u32;
	let mut v594: u64;
	let mut v595: u32;
	let mut v596: u64;
	let mut v599: u32;
	let mut v600: u64;
	let mut v603: u32;
	let mut v604: u64;
	let mut v607: u32;
	let mut v608: u64;
	let mut v611: u32;
	let mut v612: u64;
	let mut v615: u32;
	let mut v616: u64;
	let mut v619: u32;
	let mut v620: u64;
	let mut v623: u32;
	let mut v624: u64;
	let mut v627: u32;
	let mut v628: u64;
	let mut v631: u32;
	let mut v632: u64;
	let mut v635: u32;
	let mut v636: u64;
	let mut v639: u32;
	let mut v640: u64;
	let mut v643: u32;
	let mut v644: u64;
	let mut v647: u32;
	let mut v648: u64;
	let mut v651: u32;
	let mut v652: u64;
	let mut v655: u32;
	let mut v656: u64;
	let mut v659: u32;
	let mut v660: u64;
	let mut v663: u32;
	let mut v664: u64;
	let mut v667: u32;
	let mut v668: u64;
	let mut v671: u32;
	let mut v672: u64;
	let mut v675: u32;
	let mut v676: u64;
	let mut v679: u32;
	let mut v680: u64;
	let mut v683: u32;
	let mut v684: u64;
	let mut v687: u32;
	let mut v688: u64;
	let mut v691: u32;
	let mut v692: u64;
	let mut v695: u32;
	let mut v696: u64;
	let mut v699: u32;
	let mut v700: u64;
	let mut v703: u32;
	let mut v704: u64;
	let mut v707: u32;
	let mut v708: u64;
	let mut v711: u32;
	let mut v712: u64;
	let mut v715: u32;
	let mut v716: u64;
	let mut v719: u32;
	let mut v720: u64;
	let mut v723: u32;
	let mut v724: u64;
	let mut v725: u64;
	let mut v726: u32;
	let mut v727: u64;
	let mut v729: u64;
	let mut v733: u32;
	let mut v738: u64;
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
	let mut v863: u32;
	let mut v864: u64;
	let mut v867: u32;
	let mut v868: u64;
	let mut v869: u64;
	let mut v870: u32;
	let mut v871: u64;
	let mut v873: u64;
	let mut v877: u32;
	let mut v882: u64;
	let mut v883: u32;
	let mut v884: u64;
	let mut v887: u32;
	let mut v888: u64;
	let mut v891: u32;
	let mut v892: u64;
	let mut v895: u32;
	let mut v896: u64;
	let mut v899: u32;
	let mut v900: u64;
	let mut v903: u32;
	let mut v904: u64;
	let mut v907: u32;
	let mut v908: u64;
	let mut v911: u32;
	let mut v912: u64;
	let mut v915: u32;
	let mut v916: u64;
	let mut v919: u32;
	let mut v920: u64;
	let mut v923: u32;
	let mut v924: u64;
	let mut v927: u32;
	let mut v928: u64;
	let mut v931: u32;
	let mut v932: u64;
	let mut v935: u32;
	let mut v936: u64;
	let mut v939: u32;
	let mut v940: u64;
	let mut v943: u32;
	let mut v944: u64;
	let mut v947: u32;
	let mut v948: u64;
	let mut v951: u32;
	let mut v952: u64;
	let mut v955: u32;
	let mut v956: u64;
	let mut v959: u32;
	let mut v960: u64;
	let mut v963: u32;
	let mut v964: u64;
	let mut v967: u32;
	let mut v968: u64;
	let mut v971: u32;
	let mut v972: u64;
	let mut v975: u32;
	let mut v976: u64;
	let mut v979: u32;
	let mut v980: u64;
	let mut v983: u32;
	let mut v984: u64;
	let mut v987: u32;
	let mut v988: u64;
	let mut v991: u32;
	let mut v992: u64;
	let mut v995: u32;
	let mut v996: u64;
	let mut v999: u32;
	let mut v1000: u64;
	let mut v1003: u32;
	let mut v1004: u64;
	let mut v1007: u32;
	let mut v1008: u64;
	let mut v1011: u32;
	let mut v1012: u64;
	let mut v1013: u64;
	let mut v1014: u32;
	let mut v1015: u64;
	let mut v1017: u64;
	let mut v1021: u32;
	let mut v1026: u64;
	let mut v1027: u32;
	let mut v1028: u64;
	let mut v1031: u32;
	let mut v1032: u64;
	let mut v1035: u32;
	let mut v1036: u64;
	let mut v1039: u32;
	let mut v1040: u64;
	let mut v1043: u32;
	let mut v1044: u64;
	let mut v1047: u32;
	let mut v1048: u64;
	let mut v1051: u32;
	let mut v1052: u64;
	let mut v1055: u32;
	let mut v1056: u64;
	let mut v1059: u32;
	let mut v1060: u64;
	let mut v1063: u32;
	let mut v1064: u64;
	let mut v1067: u32;
	let mut v1068: u64;
	let mut v1071: u32;
	let mut v1072: u64;
	let mut v1075: u32;
	let mut v1076: u64;
	let mut v1079: u32;
	let mut v1080: u64;
	let mut v1083: u32;
	let mut v1084: u64;
	let mut v1087: u32;
	let mut v1088: u64;
	let mut v1091: u32;
	let mut v1092: u64;
	let mut v1095: u32;
	let mut v1096: u64;
	let mut v1099: u32;
	let mut v1100: u64;
	let mut v1103: u32;
	let mut v1104: u64;
	let mut v1107: u32;
	let mut v1108: u64;
	let mut v1111: u32;
	let mut v1112: u64;
	let mut v1115: u32;
	let mut v1116: u64;
	let mut v1119: u32;
	let mut v1120: u64;
	let mut v1123: u32;
	let mut v1124: u64;
	let mut v1127: u32;
	let mut v1128: u64;
	let mut v1131: u32;
	let mut v1132: u64;
	let mut v1135: u32;
	let mut v1136: u64;
	let mut v1139: u32;
	let mut v1140: u64;
	let mut v1143: u32;
	let mut v1144: u64;
	let mut v1147: u32;
	let mut v1148: u64;
	let mut v1151: u32;
	let mut v1152: u64;
	let mut v1155: u32;
	let mut v1156: u64;
	let mut v1157: u64;
	let mut v1158: u32;
	let mut v1159: u64;
	let mut v1161: u64;
	let mut v1165: u32;
	let mut v1170: u64;
	let mut v1171: u32;
	let mut v1172: u64;
	let mut v1175: u32;
	let mut v1176: u64;
	let mut v1179: u32;
	let mut v1180: u64;
	let mut v1183: u32;
	let mut v1184: u64;
	let mut v1187: u32;
	let mut v1188: u64;
	let mut v1191: u32;
	let mut v1192: u64;
	let mut v1195: u32;
	let mut v1196: u64;
	let mut v1199: u32;
	let mut v1200: u64;
	let mut v1203: u32;
	let mut v1204: u64;
	let mut v1207: u32;
	let mut v1208: u64;
	let mut v1211: u32;
	let mut v1212: u64;
	let mut v1215: u32;
	let mut v1216: u64;
	let mut v1219: u32;
	let mut v1220: u64;
	let mut v1223: u32;
	let mut v1224: u64;
	let mut v1227: u32;
	let mut v1228: u64;
	let mut v1231: u32;
	let mut v1232: u64;
	let mut v1235: u32;
	let mut v1236: u64;
	let mut v1239: u32;
	let mut v1240: u64;
	let mut v1243: u32;
	let mut v1244: u64;
	let mut v1247: u32;
	let mut v1248: u64;
	let mut v1251: u32;
	let mut v1252: u64;
	let mut v1255: u32;
	let mut v1256: u64;
	let mut v1259: u32;
	let mut v1260: u64;
	let mut v1263: u32;
	let mut v1264: u64;
	let mut v1267: u32;
	let mut v1268: u64;
	let mut v1271: u32;
	let mut v1272: u64;
	let mut v1275: u32;
	let mut v1276: u64;
	let mut v1279: u32;
	let mut v1280: u64;
	let mut v1283: u32;
	let mut v1284: u64;
	let mut v1287: u32;
	let mut v1288: u64;
	let mut v1291: u32;
	let mut v1292: u64;
	let mut v1295: u32;
	let mut v1296: u64;
	let mut v1299: u32;
	let mut v1300: u64;
	let mut v1301: u64;
	let mut v1302: u32;
	let mut v1303: u64;
	let mut v1305: u64;
	let mut v1309: u32;
	let mut v1314: u64;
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
	let mut v1435: u32;
	let mut v1436: u64;
	let mut v1439: u32;
	let mut v1440: u64;
	let mut v1443: u32;
	let mut v1444: u64;
	let mut v1445: u64;
	let mut v1446: u32;
	let mut v1447: u64;
	let mut v1449: u64;
	v41 = k;
	v92 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v94 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v95 = (((a3 as u64)) as *const u32).read_unaligned();
	v96 = (cx.fp as u64).wrapping_add(7936);
	v97 = (cx.fp as u64).wrapping_add(13568);
	ieb80a7aaea84a78f(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v41, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v99 = (cx.fp as u64).wrapping_add(37376);
	core::ptr::copy((v99 as u64) as *const u8, (v97 as u64) as *mut u8, 176);
	core::ptr::copy((v97 as u64) as *const u8, (v96 as u64) as *mut u8, 176);
	v102 = i347dbb2c26c3494f(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v41, a5, a3, a27);
	if ((v102 == 4294967295u32)) {
		return ;
	} else {
		'b7: {
			v106 = i149bd986a7b181d1(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v41, a5, a3, v102);
			v110 = a1.wrapping_add((((v102.wrapping_mul(v92) as u64)).wrapping_mul(4u64)));
			v113 = a2.wrapping_add(((v102.wrapping_mul(v94) as u64)));
			v119 = ((v102.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v120 = a4.wrapping_add(v119);
			v121 = a5.wrapping_add(v119);
			v124 = add_r(splat(a27.wrapping_sub(v106).wrapping_mul(8u32) as u32), a28);
			v129 = (((v120.wrapping_add((((0u32.wrapping_add(v95) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v130 = cge_r(v124, splat(v129 as u32));
			v131 = v130;
			v132 = bic_r(v41, v131);
			v133 = any(&v132);
			if v133 {
				'b8: {
					v136 = (((v121.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
					v137 = (v136 != 0u32);
					if v137 {
						v152 = splat(if v137 { u32::MAX } else { 0 });
						break 'b8;
					} else {
						v148 = (((v121.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
						v150 = bsl_r(v132, splat(if ((v148 != 0u32)) { u32::MAX } else { 0 }), splat(if v137 { u32::MAX } else { 0 }));
						v152 = v150;
						break 'b8;
					}
				}
				v153 = bsl_r(v132, v152, v130);
				v140 = v153;
				break 'b7;
			} else {
				v140 = v130;
				break 'b7;
			}
		}
		v141 = v140;
		v142 = and_r(v41, v141);
		v143 = bic_r(v41, v142);
		v144 = any(&v143);
		if v144 {
			'b13: {
				v155 = v113.wrapping_add(16u64);
				v156 = (((v155 as u64)) as *const u32).read_unaligned();
				if ((((v156.wrapping_shr(0u32 as u32) & 1u32)) != 0)) {
					v162 = v110.wrapping_add(16u64);
					v163 = (((v162 as u64)) as *const u32).read_unaligned();
					v164 = i05fa84e00920a837(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v143, v96, v163);
					(((v164.wrapping_add(344u64) as u64)) as *mut u32).write_unaligned(3u32);
					v167 = (((v162 as u64)) as *const u32).read_unaligned();
					v168 = i05fa84e00920a837(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v143, v96, v167);
					(((v168.wrapping_add(348u64) as u64)) as *mut u32).write_unaligned(0u32);
					v171 = (((v162 as u64)) as *const u32).read_unaligned();
					v172 = i05fa84e00920a837(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v143, v96, v171);
					(((v172.wrapping_add(352u64) as u64)) as *mut u32).write_unaligned(0u32);
					v175 = (((v162 as u64)) as *const u32).read_unaligned();
					v176 = i05fa84e00920a837(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v143, v96, v175);
					(((v176.wrapping_add(356u64) as u64)) as *mut u32).write_unaligned(0u32);
					v179 = (((v162 as u64)) as *const u32).read_unaligned();
					v180 = i05fa84e00920a837(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v143, v96, v179);
					(((v180.wrapping_add(360u64) as u64)) as *mut u32).write_unaligned(0u32);
					v183 = (((v162 as u64)) as *const u32).read_unaligned();
					v184 = i05fa84e00920a837(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v143, v96, v183);
					(((v184.wrapping_add(364u64) as u64)) as *mut u32).write_unaligned(0u32);
					v187 = (((v162 as u64)) as *const u32).read_unaligned();
					v188 = i05fa84e00920a837(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v143, v96, v187);
					(((v188.wrapping_add(368u64) as u64)) as *mut u32).write_unaligned(0u32);
					v191 = (((v162 as u64)) as *const u32).read_unaligned();
					v192 = i05fa84e00920a837(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v143, v96, v191);
					(((v192.wrapping_add(372u64) as u64)) as *mut u32).write_unaligned(0u32);
					v195 = (((v162 as u64)) as *const u32).read_unaligned();
					v196 = i05fa84e00920a837(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v143, v96, v195);
					(((v196.wrapping_add(376u64) as u64)) as *mut u32).write_unaligned(0u32);
					v199 = (((v162 as u64)) as *const u32).read_unaligned();
					v200 = i05fa84e00920a837(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v143, v96, v199);
					(((v200.wrapping_add(380u64) as u64)) as *mut u32).write_unaligned(0u32);
					v203 = (((v162 as u64)) as *const u32).read_unaligned();
					v204 = i05fa84e00920a837(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v143, v96, v203);
					(((v204.wrapping_add(384u64) as u64)) as *mut u32).write_unaligned(0u32);
					v207 = (((v162 as u64)) as *const u32).read_unaligned();
					v208 = i05fa84e00920a837(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v143, v96, v207);
					(((v208.wrapping_add(388u64) as u64)) as *mut u32).write_unaligned(0u32);
					v211 = (((v162 as u64)) as *const u32).read_unaligned();
					v212 = i05fa84e00920a837(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v143, v96, v211);
					(((v212.wrapping_add(392u64) as u64)) as *mut u32).write_unaligned(131328u32);
					v215 = (((v162 as u64)) as *const u32).read_unaligned();
					v216 = i05fa84e00920a837(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v143, v96, v215);
					(((v216.wrapping_add(396u64) as u64)) as *mut u32).write_unaligned(0u32);
					v219 = (((v162 as u64)) as *const u32).read_unaligned();
					v220 = i05fa84e00920a837(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v143, v96, v219);
					(((v220.wrapping_add(400u64) as u64)) as *mut u32).write_unaligned(0u32);
					v223 = (((v162 as u64)) as *const u32).read_unaligned();
					v224 = i05fa84e00920a837(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v143, v96, v223);
					(((v224.wrapping_add(404u64) as u64)) as *mut u32).write_unaligned(0u32);
					v227 = (((v162 as u64)) as *const u32).read_unaligned();
					v228 = i05fa84e00920a837(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v143, v96, v227);
					(((v228.wrapping_add(408u64) as u64)) as *mut u32).write_unaligned(0u32);
					v231 = (((v162 as u64)) as *const u32).read_unaligned();
					v232 = i05fa84e00920a837(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v143, v96, v231);
					(((v232.wrapping_add(412u64) as u64)) as *mut u32).write_unaligned(0u32);
					v235 = (((v162 as u64)) as *const u32).read_unaligned();
					v236 = i05fa84e00920a837(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v143, v96, v235);
					(((v236.wrapping_add(416u64) as u64)) as *mut u32).write_unaligned(0u32);
					v239 = (((v162 as u64)) as *const u32).read_unaligned();
					v240 = i05fa84e00920a837(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v143, v96, v239);
					(((v240.wrapping_add(420u64) as u64)) as *mut u32).write_unaligned(0u32);
					v243 = (((v162 as u64)) as *const u32).read_unaligned();
					v244 = i05fa84e00920a837(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v143, v96, v243);
					(((v244.wrapping_add(424u64) as u64)) as *mut u32).write_unaligned(0u32);
					v247 = (((v162 as u64)) as *const u32).read_unaligned();
					v248 = i05fa84e00920a837(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v143, v96, v247);
					(((v248.wrapping_add(428u64) as u64)) as *mut u32).write_unaligned(0u32);
					v251 = (((v162 as u64)) as *const u32).read_unaligned();
					v252 = i05fa84e00920a837(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v143, v96, v251);
					(((v252.wrapping_add(432u64) as u64)) as *mut u32).write_unaligned(0u32);
					v255 = (((v162 as u64)) as *const u32).read_unaligned();
					v256 = i05fa84e00920a837(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v143, v96, v255);
					(((v256.wrapping_add(436u64) as u64)) as *mut u32).write_unaligned(0u32);
					v259 = (((v162 as u64)) as *const u32).read_unaligned();
					v260 = i05fa84e00920a837(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v143, v96, v259);
					(((v260.wrapping_add(440u64) as u64)) as *mut u32).write_unaligned(0u32);
					v263 = (((v162 as u64)) as *const u32).read_unaligned();
					v264 = i05fa84e00920a837(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v143, v96, v263);
					(((v264.wrapping_add(444u64) as u64)) as *mut u32).write_unaligned(0u32);
					v267 = (((v162 as u64)) as *const u32).read_unaligned();
					v268 = i05fa84e00920a837(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v143, v96, v267);
					(((v268.wrapping_add(448u64) as u64)) as *mut u32).write_unaligned(0u32);
					v271 = (((v162 as u64)) as *const u32).read_unaligned();
					v272 = i05fa84e00920a837(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v143, v96, v271);
					(((v272.wrapping_add(452u64) as u64)) as *mut u32).write_unaligned(0u32);
					v275 = (((v162 as u64)) as *const u32).read_unaligned();
					v276 = i05fa84e00920a837(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v143, v96, v275);
					(((v276.wrapping_add(456u64) as u64)) as *mut u32).write_unaligned(0u32);
					v279 = (((v162 as u64)) as *const u32).read_unaligned();
					v280 = i05fa84e00920a837(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v143, v96, v279);
					(((v280.wrapping_add(460u64) as u64)) as *mut u32).write_unaligned(0u32);
					v283 = (((v162 as u64)) as *const u32).read_unaligned();
					v284 = i05fa84e00920a837(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v143, v96, v283);
					(((v284.wrapping_add(464u64) as u64)) as *mut u32).write_unaligned(0u32);
					v287 = (((v162 as u64)) as *const u32).read_unaligned();
					v288 = i05fa84e00920a837(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v143, v96, v287);
					(((v288.wrapping_add(468u64) as u64)) as *mut u32).write_unaligned(0u32);
					v291 = (((v162 as u64)) as *const u32).read_unaligned();
					v292 = i05fa84e00920a837(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v143, v96, v291);
					v293 = (((v96 as u64)) as *const u64).read_unaligned();
					v294 = (((v162 as u64)) as *const u32).read_unaligned();
					v295 = i743c6535af34b353(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v143, v293, v294);
					v297 = (((v295.wrapping_add(24u64) as u64)) as *const u64).read_unaligned();
					i068173b0c695b8dc(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v143, v292, v297);
					break 'b13;
				} else {
					break 'b13;
				}
			}
			'b16: {
				v301 = (((v155 as u64)) as *const u32).read_unaligned();
				if ((((v301.wrapping_shr(1u32 as u32) & 1u32)) != 0)) {
					v306 = v110.wrapping_add(20u64);
					v307 = (((v306 as u64)) as *const u32).read_unaligned();
					v308 = i05fa84e00920a837(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v143, v96, v307);
					(((v308.wrapping_add(344u64) as u64)) as *mut u32).write_unaligned(6u32);
					v311 = (((v306 as u64)) as *const u32).read_unaligned();
					v312 = i05fa84e00920a837(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v143, v96, v311);
					(((v312.wrapping_add(348u64) as u64)) as *mut u32).write_unaligned(0u32);
					v315 = (((v306 as u64)) as *const u32).read_unaligned();
					v316 = i05fa84e00920a837(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v143, v96, v315);
					(((v316.wrapping_add(352u64) as u64)) as *mut u32).write_unaligned(0u32);
					v319 = (((v306 as u64)) as *const u32).read_unaligned();
					v320 = i05fa84e00920a837(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v143, v96, v319);
					(((v320.wrapping_add(356u64) as u64)) as *mut u32).write_unaligned(0u32);
					v323 = (((v306 as u64)) as *const u32).read_unaligned();
					v324 = i05fa84e00920a837(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v143, v96, v323);
					(((v324.wrapping_add(360u64) as u64)) as *mut u32).write_unaligned(0u32);
					v327 = (((v306 as u64)) as *const u32).read_unaligned();
					v328 = i05fa84e00920a837(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v143, v96, v327);
					(((v328.wrapping_add(364u64) as u64)) as *mut u32).write_unaligned(0u32);
					v331 = (((v306 as u64)) as *const u32).read_unaligned();
					v332 = i05fa84e00920a837(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v143, v96, v331);
					(((v332.wrapping_add(368u64) as u64)) as *mut u32).write_unaligned(0u32);
					v335 = (((v306 as u64)) as *const u32).read_unaligned();
					v336 = i05fa84e00920a837(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v143, v96, v335);
					(((v336.wrapping_add(372u64) as u64)) as *mut u32).write_unaligned(0u32);
					v339 = (((v306 as u64)) as *const u32).read_unaligned();
					v340 = i05fa84e00920a837(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v143, v96, v339);
					(((v340.wrapping_add(376u64) as u64)) as *mut u32).write_unaligned(0u32);
					v343 = (((v306 as u64)) as *const u32).read_unaligned();
					v344 = i05fa84e00920a837(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v143, v96, v343);
					(((v344.wrapping_add(380u64) as u64)) as *mut u32).write_unaligned(0u32);
					v347 = (((v306 as u64)) as *const u32).read_unaligned();
					v348 = i05fa84e00920a837(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v143, v96, v347);
					(((v348.wrapping_add(384u64) as u64)) as *mut u32).write_unaligned(0u32);
					v351 = (((v306 as u64)) as *const u32).read_unaligned();
					v352 = i05fa84e00920a837(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v143, v96, v351);
					(((v352.wrapping_add(388u64) as u64)) as *mut u32).write_unaligned(0u32);
					v355 = (((v306 as u64)) as *const u32).read_unaligned();
					v356 = i05fa84e00920a837(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v143, v96, v355);
					(((v356.wrapping_add(392u64) as u64)) as *mut u32).write_unaligned(50462976u32);
					v359 = (((v306 as u64)) as *const u32).read_unaligned();
					v360 = i05fa84e00920a837(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v143, v96, v359);
					(((v360.wrapping_add(396u64) as u64)) as *mut u32).write_unaligned(1284u32);
					v363 = (((v306 as u64)) as *const u32).read_unaligned();
					v364 = i05fa84e00920a837(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v143, v96, v363);
					(((v364.wrapping_add(400u64) as u64)) as *mut u32).write_unaligned(0u32);
					v367 = (((v306 as u64)) as *const u32).read_unaligned();
					v368 = i05fa84e00920a837(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v143, v96, v367);
					(((v368.wrapping_add(404u64) as u64)) as *mut u32).write_unaligned(0u32);
					v371 = (((v306 as u64)) as *const u32).read_unaligned();
					v372 = i05fa84e00920a837(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v143, v96, v371);
					(((v372.wrapping_add(408u64) as u64)) as *mut u32).write_unaligned(0u32);
					v375 = (((v306 as u64)) as *const u32).read_unaligned();
					v376 = i05fa84e00920a837(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v143, v96, v375);
					(((v376.wrapping_add(412u64) as u64)) as *mut u32).write_unaligned(0u32);
					v379 = (((v306 as u64)) as *const u32).read_unaligned();
					v380 = i05fa84e00920a837(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v143, v96, v379);
					(((v380.wrapping_add(416u64) as u64)) as *mut u32).write_unaligned(0u32);
					v383 = (((v306 as u64)) as *const u32).read_unaligned();
					v384 = i05fa84e00920a837(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v143, v96, v383);
					(((v384.wrapping_add(420u64) as u64)) as *mut u32).write_unaligned(0u32);
					v387 = (((v306 as u64)) as *const u32).read_unaligned();
					v388 = i05fa84e00920a837(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v143, v96, v387);
					(((v388.wrapping_add(424u64) as u64)) as *mut u32).write_unaligned(0u32);
					v391 = (((v306 as u64)) as *const u32).read_unaligned();
					v392 = i05fa84e00920a837(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v143, v96, v391);
					(((v392.wrapping_add(428u64) as u64)) as *mut u32).write_unaligned(0u32);
					v395 = (((v306 as u64)) as *const u32).read_unaligned();
					v396 = i05fa84e00920a837(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v143, v96, v395);
					(((v396.wrapping_add(432u64) as u64)) as *mut u32).write_unaligned(0u32);
					v399 = (((v306 as u64)) as *const u32).read_unaligned();
					v400 = i05fa84e00920a837(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v143, v96, v399);
					(((v400.wrapping_add(436u64) as u64)) as *mut u32).write_unaligned(0u32);
					v403 = (((v306 as u64)) as *const u32).read_unaligned();
					v404 = i05fa84e00920a837(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v143, v96, v403);
					(((v404.wrapping_add(440u64) as u64)) as *mut u32).write_unaligned(0u32);
					v407 = (((v306 as u64)) as *const u32).read_unaligned();
					v408 = i05fa84e00920a837(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v143, v96, v407);
					(((v408.wrapping_add(444u64) as u64)) as *mut u32).write_unaligned(0u32);
					v411 = (((v306 as u64)) as *const u32).read_unaligned();
					v412 = i05fa84e00920a837(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v143, v96, v411);
					(((v412.wrapping_add(448u64) as u64)) as *mut u32).write_unaligned(0u32);
					v415 = (((v306 as u64)) as *const u32).read_unaligned();
					v416 = i05fa84e00920a837(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v143, v96, v415);
					(((v416.wrapping_add(452u64) as u64)) as *mut u32).write_unaligned(0u32);
					v419 = (((v306 as u64)) as *const u32).read_unaligned();
					v420 = i05fa84e00920a837(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v143, v96, v419);
					(((v420.wrapping_add(456u64) as u64)) as *mut u32).write_unaligned(0u32);
					v423 = (((v306 as u64)) as *const u32).read_unaligned();
					v424 = i05fa84e00920a837(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v143, v96, v423);
					(((v424.wrapping_add(460u64) as u64)) as *mut u32).write_unaligned(0u32);
					v427 = (((v306 as u64)) as *const u32).read_unaligned();
					v428 = i05fa84e00920a837(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v143, v96, v427);
					(((v428.wrapping_add(464u64) as u64)) as *mut u32).write_unaligned(0u32);
					v431 = (((v306 as u64)) as *const u32).read_unaligned();
					v432 = i05fa84e00920a837(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v143, v96, v431);
					(((v432.wrapping_add(468u64) as u64)) as *mut u32).write_unaligned(0u32);
					v435 = (((v306 as u64)) as *const u32).read_unaligned();
					v436 = i05fa84e00920a837(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v143, v96, v435);
					v437 = (((v96 as u64)) as *const u64).read_unaligned();
					v438 = (((v306 as u64)) as *const u32).read_unaligned();
					v439 = i743c6535af34b353(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v143, v437, v438);
					v441 = (((v439.wrapping_add(24u64) as u64)) as *const u64).read_unaligned();
					i068173b0c695b8dc(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v143, v436, v441);
					break 'b16;
				} else {
					break 'b16;
				}
			}
			'b19: {
				v445 = (((v155 as u64)) as *const u32).read_unaligned();
				if ((((v445.wrapping_shr(2u32 as u32) & 1u32)) != 0)) {
					v450 = v110.wrapping_add(24u64);
					v451 = (((v450 as u64)) as *const u32).read_unaligned();
					v452 = i05fa84e00920a837(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v143, v96, v451);
					(((v452.wrapping_add(344u64) as u64)) as *mut u32).write_unaligned(6u32);
					v455 = (((v450 as u64)) as *const u32).read_unaligned();
					v456 = i05fa84e00920a837(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v143, v96, v455);
					(((v456.wrapping_add(348u64) as u64)) as *mut u32).write_unaligned(0u32);
					v459 = (((v450 as u64)) as *const u32).read_unaligned();
					v460 = i05fa84e00920a837(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v143, v96, v459);
					(((v460.wrapping_add(352u64) as u64)) as *mut u32).write_unaligned(0u32);
					v463 = (((v450 as u64)) as *const u32).read_unaligned();
					v464 = i05fa84e00920a837(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v143, v96, v463);
					(((v464.wrapping_add(356u64) as u64)) as *mut u32).write_unaligned(0u32);
					v467 = (((v450 as u64)) as *const u32).read_unaligned();
					v468 = i05fa84e00920a837(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v143, v96, v467);
					(((v468.wrapping_add(360u64) as u64)) as *mut u32).write_unaligned(0u32);
					v471 = (((v450 as u64)) as *const u32).read_unaligned();
					v472 = i05fa84e00920a837(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v143, v96, v471);
					(((v472.wrapping_add(364u64) as u64)) as *mut u32).write_unaligned(0u32);
					v475 = (((v450 as u64)) as *const u32).read_unaligned();
					v476 = i05fa84e00920a837(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v143, v96, v475);
					(((v476.wrapping_add(368u64) as u64)) as *mut u32).write_unaligned(0u32);
					v479 = (((v450 as u64)) as *const u32).read_unaligned();
					v480 = i05fa84e00920a837(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v143, v96, v479);
					(((v480.wrapping_add(372u64) as u64)) as *mut u32).write_unaligned(0u32);
					v483 = (((v450 as u64)) as *const u32).read_unaligned();
					v484 = i05fa84e00920a837(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v143, v96, v483);
					(((v484.wrapping_add(376u64) as u64)) as *mut u32).write_unaligned(0u32);
					v487 = (((v450 as u64)) as *const u32).read_unaligned();
					v488 = i05fa84e00920a837(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v143, v96, v487);
					(((v488.wrapping_add(380u64) as u64)) as *mut u32).write_unaligned(0u32);
					v491 = (((v450 as u64)) as *const u32).read_unaligned();
					v492 = i05fa84e00920a837(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v143, v96, v491);
					(((v492.wrapping_add(384u64) as u64)) as *mut u32).write_unaligned(0u32);
					v495 = (((v450 as u64)) as *const u32).read_unaligned();
					v496 = i05fa84e00920a837(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v143, v96, v495);
					(((v496.wrapping_add(388u64) as u64)) as *mut u32).write_unaligned(0u32);
					v499 = (((v450 as u64)) as *const u32).read_unaligned();
					v500 = i05fa84e00920a837(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v143, v96, v499);
					(((v500.wrapping_add(392u64) as u64)) as *mut u32).write_unaligned(50462976u32);
					v503 = (((v450 as u64)) as *const u32).read_unaligned();
					v504 = i05fa84e00920a837(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v143, v96, v503);
					(((v504.wrapping_add(396u64) as u64)) as *mut u32).write_unaligned(1284u32);
					v507 = (((v450 as u64)) as *const u32).read_unaligned();
					v508 = i05fa84e00920a837(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v143, v96, v507);
					(((v508.wrapping_add(400u64) as u64)) as *mut u32).write_unaligned(0u32);
					v511 = (((v450 as u64)) as *const u32).read_unaligned();
					v512 = i05fa84e00920a837(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v143, v96, v511);
					(((v512.wrapping_add(404u64) as u64)) as *mut u32).write_unaligned(0u32);
					v515 = (((v450 as u64)) as *const u32).read_unaligned();
					v516 = i05fa84e00920a837(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v143, v96, v515);
					(((v516.wrapping_add(408u64) as u64)) as *mut u32).write_unaligned(0u32);
					v519 = (((v450 as u64)) as *const u32).read_unaligned();
					v520 = i05fa84e00920a837(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v143, v96, v519);
					(((v520.wrapping_add(412u64) as u64)) as *mut u32).write_unaligned(0u32);
					v523 = (((v450 as u64)) as *const u32).read_unaligned();
					v524 = i05fa84e00920a837(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v143, v96, v523);
					(((v524.wrapping_add(416u64) as u64)) as *mut u32).write_unaligned(0u32);
					v527 = (((v450 as u64)) as *const u32).read_unaligned();
					v528 = i05fa84e00920a837(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v143, v96, v527);
					(((v528.wrapping_add(420u64) as u64)) as *mut u32).write_unaligned(0u32);
					v531 = (((v450 as u64)) as *const u32).read_unaligned();
					v532 = i05fa84e00920a837(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v143, v96, v531);
					(((v532.wrapping_add(424u64) as u64)) as *mut u32).write_unaligned(0u32);
					v535 = (((v450 as u64)) as *const u32).read_unaligned();
					v536 = i05fa84e00920a837(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v143, v96, v535);
					(((v536.wrapping_add(428u64) as u64)) as *mut u32).write_unaligned(0u32);
					v539 = (((v450 as u64)) as *const u32).read_unaligned();
					v540 = i05fa84e00920a837(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v143, v96, v539);
					(((v540.wrapping_add(432u64) as u64)) as *mut u32).write_unaligned(0u32);
					v543 = (((v450 as u64)) as *const u32).read_unaligned();
					v544 = i05fa84e00920a837(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v143, v96, v543);
					(((v544.wrapping_add(436u64) as u64)) as *mut u32).write_unaligned(0u32);
					v547 = (((v450 as u64)) as *const u32).read_unaligned();
					v548 = i05fa84e00920a837(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v143, v96, v547);
					(((v548.wrapping_add(440u64) as u64)) as *mut u32).write_unaligned(0u32);
					v551 = (((v450 as u64)) as *const u32).read_unaligned();
					v552 = i05fa84e00920a837(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v143, v96, v551);
					(((v552.wrapping_add(444u64) as u64)) as *mut u32).write_unaligned(0u32);
					v555 = (((v450 as u64)) as *const u32).read_unaligned();
					v556 = i05fa84e00920a837(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v143, v96, v555);
					(((v556.wrapping_add(448u64) as u64)) as *mut u32).write_unaligned(0u32);
					v559 = (((v450 as u64)) as *const u32).read_unaligned();
					v560 = i05fa84e00920a837(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v143, v96, v559);
					(((v560.wrapping_add(452u64) as u64)) as *mut u32).write_unaligned(0u32);
					v563 = (((v450 as u64)) as *const u32).read_unaligned();
					v564 = i05fa84e00920a837(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v143, v96, v563);
					(((v564.wrapping_add(456u64) as u64)) as *mut u32).write_unaligned(0u32);
					v567 = (((v450 as u64)) as *const u32).read_unaligned();
					v568 = i05fa84e00920a837(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v143, v96, v567);
					(((v568.wrapping_add(460u64) as u64)) as *mut u32).write_unaligned(0u32);
					v571 = (((v450 as u64)) as *const u32).read_unaligned();
					v572 = i05fa84e00920a837(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v143, v96, v571);
					(((v572.wrapping_add(464u64) as u64)) as *mut u32).write_unaligned(0u32);
					v575 = (((v450 as u64)) as *const u32).read_unaligned();
					v576 = i05fa84e00920a837(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v143, v96, v575);
					(((v576.wrapping_add(468u64) as u64)) as *mut u32).write_unaligned(0u32);
					v579 = (((v450 as u64)) as *const u32).read_unaligned();
					v580 = i05fa84e00920a837(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v143, v96, v579);
					v581 = (((v96 as u64)) as *const u64).read_unaligned();
					v582 = (((v450 as u64)) as *const u32).read_unaligned();
					v583 = i743c6535af34b353(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v143, v581, v582);
					v585 = (((v583.wrapping_add(24u64) as u64)) as *const u64).read_unaligned();
					i068173b0c695b8dc(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v143, v580, v585);
					break 'b19;
				} else {
					break 'b19;
				}
			}
			'b22: {
				v589 = (((v155 as u64)) as *const u32).read_unaligned();
				if ((((v589.wrapping_shr(3u32 as u32) & 1u32)) != 0)) {
					v594 = v110.wrapping_add(28u64);
					v595 = (((v594 as u64)) as *const u32).read_unaligned();
					v596 = i05fa84e00920a837(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v143, v96, v595);
					(((v596.wrapping_add(344u64) as u64)) as *mut u32).write_unaligned(3u32);
					v599 = (((v594 as u64)) as *const u32).read_unaligned();
					v600 = i05fa84e00920a837(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v143, v96, v599);
					(((v600.wrapping_add(348u64) as u64)) as *mut u32).write_unaligned(0u32);
					v603 = (((v594 as u64)) as *const u32).read_unaligned();
					v604 = i05fa84e00920a837(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v143, v96, v603);
					(((v604.wrapping_add(352u64) as u64)) as *mut u32).write_unaligned(0u32);
					v607 = (((v594 as u64)) as *const u32).read_unaligned();
					v608 = i05fa84e00920a837(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v143, v96, v607);
					(((v608.wrapping_add(356u64) as u64)) as *mut u32).write_unaligned(0u32);
					v611 = (((v594 as u64)) as *const u32).read_unaligned();
					v612 = i05fa84e00920a837(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v143, v96, v611);
					(((v612.wrapping_add(360u64) as u64)) as *mut u32).write_unaligned(0u32);
					v615 = (((v594 as u64)) as *const u32).read_unaligned();
					v616 = i05fa84e00920a837(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v143, v96, v615);
					(((v616.wrapping_add(364u64) as u64)) as *mut u32).write_unaligned(0u32);
					v619 = (((v594 as u64)) as *const u32).read_unaligned();
					v620 = i05fa84e00920a837(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v143, v96, v619);
					(((v620.wrapping_add(368u64) as u64)) as *mut u32).write_unaligned(0u32);
					v623 = (((v594 as u64)) as *const u32).read_unaligned();
					v624 = i05fa84e00920a837(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v143, v96, v623);
					(((v624.wrapping_add(372u64) as u64)) as *mut u32).write_unaligned(0u32);
					v627 = (((v594 as u64)) as *const u32).read_unaligned();
					v628 = i05fa84e00920a837(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v143, v96, v627);
					(((v628.wrapping_add(376u64) as u64)) as *mut u32).write_unaligned(0u32);
					v631 = (((v594 as u64)) as *const u32).read_unaligned();
					v632 = i05fa84e00920a837(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v143, v96, v631);
					(((v632.wrapping_add(380u64) as u64)) as *mut u32).write_unaligned(0u32);
					v635 = (((v594 as u64)) as *const u32).read_unaligned();
					v636 = i05fa84e00920a837(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v143, v96, v635);
					(((v636.wrapping_add(384u64) as u64)) as *mut u32).write_unaligned(0u32);
					v639 = (((v594 as u64)) as *const u32).read_unaligned();
					v640 = i05fa84e00920a837(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v143, v96, v639);
					(((v640.wrapping_add(388u64) as u64)) as *mut u32).write_unaligned(0u32);
					v643 = (((v594 as u64)) as *const u32).read_unaligned();
					v644 = i05fa84e00920a837(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v143, v96, v643);
					(((v644.wrapping_add(392u64) as u64)) as *mut u32).write_unaligned(131328u32);
					v647 = (((v594 as u64)) as *const u32).read_unaligned();
					v648 = i05fa84e00920a837(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v143, v96, v647);
					(((v648.wrapping_add(396u64) as u64)) as *mut u32).write_unaligned(0u32);
					v651 = (((v594 as u64)) as *const u32).read_unaligned();
					v652 = i05fa84e00920a837(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v143, v96, v651);
					(((v652.wrapping_add(400u64) as u64)) as *mut u32).write_unaligned(0u32);
					v655 = (((v594 as u64)) as *const u32).read_unaligned();
					v656 = i05fa84e00920a837(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v143, v96, v655);
					(((v656.wrapping_add(404u64) as u64)) as *mut u32).write_unaligned(0u32);
					v659 = (((v594 as u64)) as *const u32).read_unaligned();
					v660 = i05fa84e00920a837(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v143, v96, v659);
					(((v660.wrapping_add(408u64) as u64)) as *mut u32).write_unaligned(0u32);
					v663 = (((v594 as u64)) as *const u32).read_unaligned();
					v664 = i05fa84e00920a837(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v143, v96, v663);
					(((v664.wrapping_add(412u64) as u64)) as *mut u32).write_unaligned(0u32);
					v667 = (((v594 as u64)) as *const u32).read_unaligned();
					v668 = i05fa84e00920a837(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v143, v96, v667);
					(((v668.wrapping_add(416u64) as u64)) as *mut u32).write_unaligned(0u32);
					v671 = (((v594 as u64)) as *const u32).read_unaligned();
					v672 = i05fa84e00920a837(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v143, v96, v671);
					(((v672.wrapping_add(420u64) as u64)) as *mut u32).write_unaligned(0u32);
					v675 = (((v594 as u64)) as *const u32).read_unaligned();
					v676 = i05fa84e00920a837(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v143, v96, v675);
					(((v676.wrapping_add(424u64) as u64)) as *mut u32).write_unaligned(0u32);
					v679 = (((v594 as u64)) as *const u32).read_unaligned();
					v680 = i05fa84e00920a837(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v143, v96, v679);
					(((v680.wrapping_add(428u64) as u64)) as *mut u32).write_unaligned(0u32);
					v683 = (((v594 as u64)) as *const u32).read_unaligned();
					v684 = i05fa84e00920a837(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v143, v96, v683);
					(((v684.wrapping_add(432u64) as u64)) as *mut u32).write_unaligned(0u32);
					v687 = (((v594 as u64)) as *const u32).read_unaligned();
					v688 = i05fa84e00920a837(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v143, v96, v687);
					(((v688.wrapping_add(436u64) as u64)) as *mut u32).write_unaligned(0u32);
					v691 = (((v594 as u64)) as *const u32).read_unaligned();
					v692 = i05fa84e00920a837(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v143, v96, v691);
					(((v692.wrapping_add(440u64) as u64)) as *mut u32).write_unaligned(0u32);
					v695 = (((v594 as u64)) as *const u32).read_unaligned();
					v696 = i05fa84e00920a837(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v143, v96, v695);
					(((v696.wrapping_add(444u64) as u64)) as *mut u32).write_unaligned(0u32);
					v699 = (((v594 as u64)) as *const u32).read_unaligned();
					v700 = i05fa84e00920a837(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v143, v96, v699);
					(((v700.wrapping_add(448u64) as u64)) as *mut u32).write_unaligned(0u32);
					v703 = (((v594 as u64)) as *const u32).read_unaligned();
					v704 = i05fa84e00920a837(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v143, v96, v703);
					(((v704.wrapping_add(452u64) as u64)) as *mut u32).write_unaligned(0u32);
					v707 = (((v594 as u64)) as *const u32).read_unaligned();
					v708 = i05fa84e00920a837(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v143, v96, v707);
					(((v708.wrapping_add(456u64) as u64)) as *mut u32).write_unaligned(0u32);
					v711 = (((v594 as u64)) as *const u32).read_unaligned();
					v712 = i05fa84e00920a837(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v143, v96, v711);
					(((v712.wrapping_add(460u64) as u64)) as *mut u32).write_unaligned(0u32);
					v715 = (((v594 as u64)) as *const u32).read_unaligned();
					v716 = i05fa84e00920a837(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v143, v96, v715);
					(((v716.wrapping_add(464u64) as u64)) as *mut u32).write_unaligned(0u32);
					v719 = (((v594 as u64)) as *const u32).read_unaligned();
					v720 = i05fa84e00920a837(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v143, v96, v719);
					(((v720.wrapping_add(468u64) as u64)) as *mut u32).write_unaligned(0u32);
					v723 = (((v594 as u64)) as *const u32).read_unaligned();
					v724 = i05fa84e00920a837(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v143, v96, v723);
					v725 = (((v96 as u64)) as *const u64).read_unaligned();
					v726 = (((v594 as u64)) as *const u32).read_unaligned();
					v727 = i743c6535af34b353(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v143, v725, v726);
					v729 = (((v727.wrapping_add(24u64) as u64)) as *const u64).read_unaligned();
					i068173b0c695b8dc(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v143, v724, v729);
					break 'b22;
				} else {
					break 'b22;
				}
			}
			'b25: {
				v733 = (((v155 as u64)) as *const u32).read_unaligned();
				if ((((v733.wrapping_shr(4u32 as u32) & 1u32)) != 0)) {
					v738 = v110.wrapping_add(32u64);
					v739 = (((v738 as u64)) as *const u32).read_unaligned();
					v740 = i05fa84e00920a837(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v143, v96, v739);
					(((v740.wrapping_add(344u64) as u64)) as *mut u32).write_unaligned(3u32);
					v743 = (((v738 as u64)) as *const u32).read_unaligned();
					v744 = i05fa84e00920a837(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v143, v96, v743);
					(((v744.wrapping_add(348u64) as u64)) as *mut u32).write_unaligned(0u32);
					v747 = (((v738 as u64)) as *const u32).read_unaligned();
					v748 = i05fa84e00920a837(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v143, v96, v747);
					(((v748.wrapping_add(352u64) as u64)) as *mut u32).write_unaligned(0u32);
					v751 = (((v738 as u64)) as *const u32).read_unaligned();
					v752 = i05fa84e00920a837(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v143, v96, v751);
					(((v752.wrapping_add(356u64) as u64)) as *mut u32).write_unaligned(0u32);
					v755 = (((v738 as u64)) as *const u32).read_unaligned();
					v756 = i05fa84e00920a837(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v143, v96, v755);
					(((v756.wrapping_add(360u64) as u64)) as *mut u32).write_unaligned(0u32);
					v759 = (((v738 as u64)) as *const u32).read_unaligned();
					v760 = i05fa84e00920a837(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v143, v96, v759);
					(((v760.wrapping_add(364u64) as u64)) as *mut u32).write_unaligned(0u32);
					v763 = (((v738 as u64)) as *const u32).read_unaligned();
					v764 = i05fa84e00920a837(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v143, v96, v763);
					(((v764.wrapping_add(368u64) as u64)) as *mut u32).write_unaligned(0u32);
					v767 = (((v738 as u64)) as *const u32).read_unaligned();
					v768 = i05fa84e00920a837(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v143, v96, v767);
					(((v768.wrapping_add(372u64) as u64)) as *mut u32).write_unaligned(0u32);
					v771 = (((v738 as u64)) as *const u32).read_unaligned();
					v772 = i05fa84e00920a837(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v143, v96, v771);
					(((v772.wrapping_add(376u64) as u64)) as *mut u32).write_unaligned(0u32);
					v775 = (((v738 as u64)) as *const u32).read_unaligned();
					v776 = i05fa84e00920a837(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v143, v96, v775);
					(((v776.wrapping_add(380u64) as u64)) as *mut u32).write_unaligned(0u32);
					v779 = (((v738 as u64)) as *const u32).read_unaligned();
					v780 = i05fa84e00920a837(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v143, v96, v779);
					(((v780.wrapping_add(384u64) as u64)) as *mut u32).write_unaligned(0u32);
					v783 = (((v738 as u64)) as *const u32).read_unaligned();
					v784 = i05fa84e00920a837(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v143, v96, v783);
					(((v784.wrapping_add(388u64) as u64)) as *mut u32).write_unaligned(0u32);
					v787 = (((v738 as u64)) as *const u32).read_unaligned();
					v788 = i05fa84e00920a837(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v143, v96, v787);
					(((v788.wrapping_add(392u64) as u64)) as *mut u32).write_unaligned(131328u32);
					v791 = (((v738 as u64)) as *const u32).read_unaligned();
					v792 = i05fa84e00920a837(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v143, v96, v791);
					(((v792.wrapping_add(396u64) as u64)) as *mut u32).write_unaligned(0u32);
					v795 = (((v738 as u64)) as *const u32).read_unaligned();
					v796 = i05fa84e00920a837(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v143, v96, v795);
					(((v796.wrapping_add(400u64) as u64)) as *mut u32).write_unaligned(0u32);
					v799 = (((v738 as u64)) as *const u32).read_unaligned();
					v800 = i05fa84e00920a837(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v143, v96, v799);
					(((v800.wrapping_add(404u64) as u64)) as *mut u32).write_unaligned(0u32);
					v803 = (((v738 as u64)) as *const u32).read_unaligned();
					v804 = i05fa84e00920a837(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v143, v96, v803);
					(((v804.wrapping_add(408u64) as u64)) as *mut u32).write_unaligned(0u32);
					v807 = (((v738 as u64)) as *const u32).read_unaligned();
					v808 = i05fa84e00920a837(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v143, v96, v807);
					(((v808.wrapping_add(412u64) as u64)) as *mut u32).write_unaligned(0u32);
					v811 = (((v738 as u64)) as *const u32).read_unaligned();
					v812 = i05fa84e00920a837(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v143, v96, v811);
					(((v812.wrapping_add(416u64) as u64)) as *mut u32).write_unaligned(0u32);
					v815 = (((v738 as u64)) as *const u32).read_unaligned();
					v816 = i05fa84e00920a837(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v143, v96, v815);
					(((v816.wrapping_add(420u64) as u64)) as *mut u32).write_unaligned(0u32);
					v819 = (((v738 as u64)) as *const u32).read_unaligned();
					v820 = i05fa84e00920a837(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v143, v96, v819);
					(((v820.wrapping_add(424u64) as u64)) as *mut u32).write_unaligned(0u32);
					v823 = (((v738 as u64)) as *const u32).read_unaligned();
					v824 = i05fa84e00920a837(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v143, v96, v823);
					(((v824.wrapping_add(428u64) as u64)) as *mut u32).write_unaligned(0u32);
					v827 = (((v738 as u64)) as *const u32).read_unaligned();
					v828 = i05fa84e00920a837(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v143, v96, v827);
					(((v828.wrapping_add(432u64) as u64)) as *mut u32).write_unaligned(0u32);
					v831 = (((v738 as u64)) as *const u32).read_unaligned();
					v832 = i05fa84e00920a837(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v143, v96, v831);
					(((v832.wrapping_add(436u64) as u64)) as *mut u32).write_unaligned(0u32);
					v835 = (((v738 as u64)) as *const u32).read_unaligned();
					v836 = i05fa84e00920a837(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v143, v96, v835);
					(((v836.wrapping_add(440u64) as u64)) as *mut u32).write_unaligned(0u32);
					v839 = (((v738 as u64)) as *const u32).read_unaligned();
					v840 = i05fa84e00920a837(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v143, v96, v839);
					(((v840.wrapping_add(444u64) as u64)) as *mut u32).write_unaligned(0u32);
					v843 = (((v738 as u64)) as *const u32).read_unaligned();
					v844 = i05fa84e00920a837(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v143, v96, v843);
					(((v844.wrapping_add(448u64) as u64)) as *mut u32).write_unaligned(0u32);
					v847 = (((v738 as u64)) as *const u32).read_unaligned();
					v848 = i05fa84e00920a837(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v143, v96, v847);
					(((v848.wrapping_add(452u64) as u64)) as *mut u32).write_unaligned(0u32);
					v851 = (((v738 as u64)) as *const u32).read_unaligned();
					v852 = i05fa84e00920a837(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v143, v96, v851);
					(((v852.wrapping_add(456u64) as u64)) as *mut u32).write_unaligned(0u32);
					v855 = (((v738 as u64)) as *const u32).read_unaligned();
					v856 = i05fa84e00920a837(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v143, v96, v855);
					(((v856.wrapping_add(460u64) as u64)) as *mut u32).write_unaligned(0u32);
					v859 = (((v738 as u64)) as *const u32).read_unaligned();
					v860 = i05fa84e00920a837(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v143, v96, v859);
					(((v860.wrapping_add(464u64) as u64)) as *mut u32).write_unaligned(0u32);
					v863 = (((v738 as u64)) as *const u32).read_unaligned();
					v864 = i05fa84e00920a837(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v143, v96, v863);
					(((v864.wrapping_add(468u64) as u64)) as *mut u32).write_unaligned(0u32);
					v867 = (((v738 as u64)) as *const u32).read_unaligned();
					v868 = i05fa84e00920a837(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v143, v96, v867);
					v869 = (((v96 as u64)) as *const u64).read_unaligned();
					v870 = (((v738 as u64)) as *const u32).read_unaligned();
					v871 = i743c6535af34b353(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v143, v869, v870);
					v873 = (((v871.wrapping_add(24u64) as u64)) as *const u64).read_unaligned();
					i068173b0c695b8dc(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v143, v868, v873);
					break 'b25;
				} else {
					break 'b25;
				}
			}
			'b28: {
				v877 = (((v155 as u64)) as *const u32).read_unaligned();
				if ((((v877.wrapping_shr(5u32 as u32) & 1u32)) != 0)) {
					v882 = v110.wrapping_add(36u64);
					v883 = (((v882 as u64)) as *const u32).read_unaligned();
					v884 = i05fa84e00920a837(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v143, v96, v883);
					(((v884.wrapping_add(344u64) as u64)) as *mut u32).write_unaligned(3u32);
					v887 = (((v882 as u64)) as *const u32).read_unaligned();
					v888 = i05fa84e00920a837(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v143, v96, v887);
					(((v888.wrapping_add(348u64) as u64)) as *mut u32).write_unaligned(0u32);
					v891 = (((v882 as u64)) as *const u32).read_unaligned();
					v892 = i05fa84e00920a837(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v143, v96, v891);
					(((v892.wrapping_add(352u64) as u64)) as *mut u32).write_unaligned(0u32);
					v895 = (((v882 as u64)) as *const u32).read_unaligned();
					v896 = i05fa84e00920a837(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v143, v96, v895);
					(((v896.wrapping_add(356u64) as u64)) as *mut u32).write_unaligned(0u32);
					v899 = (((v882 as u64)) as *const u32).read_unaligned();
					v900 = i05fa84e00920a837(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v143, v96, v899);
					(((v900.wrapping_add(360u64) as u64)) as *mut u32).write_unaligned(0u32);
					v903 = (((v882 as u64)) as *const u32).read_unaligned();
					v904 = i05fa84e00920a837(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v143, v96, v903);
					(((v904.wrapping_add(364u64) as u64)) as *mut u32).write_unaligned(0u32);
					v907 = (((v882 as u64)) as *const u32).read_unaligned();
					v908 = i05fa84e00920a837(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v143, v96, v907);
					(((v908.wrapping_add(368u64) as u64)) as *mut u32).write_unaligned(0u32);
					v911 = (((v882 as u64)) as *const u32).read_unaligned();
					v912 = i05fa84e00920a837(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v143, v96, v911);
					(((v912.wrapping_add(372u64) as u64)) as *mut u32).write_unaligned(0u32);
					v915 = (((v882 as u64)) as *const u32).read_unaligned();
					v916 = i05fa84e00920a837(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v143, v96, v915);
					(((v916.wrapping_add(376u64) as u64)) as *mut u32).write_unaligned(65536u32);
					v919 = (((v882 as u64)) as *const u32).read_unaligned();
					v920 = i05fa84e00920a837(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v143, v96, v919);
					(((v920.wrapping_add(380u64) as u64)) as *mut u32).write_unaligned(0u32);
					v923 = (((v882 as u64)) as *const u32).read_unaligned();
					v924 = i05fa84e00920a837(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v143, v96, v923);
					(((v924.wrapping_add(384u64) as u64)) as *mut u32).write_unaligned(0u32);
					v927 = (((v882 as u64)) as *const u32).read_unaligned();
					v928 = i05fa84e00920a837(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v143, v96, v927);
					(((v928.wrapping_add(388u64) as u64)) as *mut u32).write_unaligned(0u32);
					v931 = (((v882 as u64)) as *const u32).read_unaligned();
					v932 = i05fa84e00920a837(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v143, v96, v931);
					(((v932.wrapping_add(392u64) as u64)) as *mut u32).write_unaligned(131328u32);
					v935 = (((v882 as u64)) as *const u32).read_unaligned();
					v936 = i05fa84e00920a837(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v143, v96, v935);
					(((v936.wrapping_add(396u64) as u64)) as *mut u32).write_unaligned(0u32);
					v939 = (((v882 as u64)) as *const u32).read_unaligned();
					v940 = i05fa84e00920a837(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v143, v96, v939);
					(((v940.wrapping_add(400u64) as u64)) as *mut u32).write_unaligned(0u32);
					v943 = (((v882 as u64)) as *const u32).read_unaligned();
					v944 = i05fa84e00920a837(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v143, v96, v943);
					(((v944.wrapping_add(404u64) as u64)) as *mut u32).write_unaligned(0u32);
					v947 = (((v882 as u64)) as *const u32).read_unaligned();
					v948 = i05fa84e00920a837(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v143, v96, v947);
					(((v948.wrapping_add(408u64) as u64)) as *mut u32).write_unaligned(0u32);
					v951 = (((v882 as u64)) as *const u32).read_unaligned();
					v952 = i05fa84e00920a837(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v143, v96, v951);
					(((v952.wrapping_add(412u64) as u64)) as *mut u32).write_unaligned(0u32);
					v955 = (((v882 as u64)) as *const u32).read_unaligned();
					v956 = i05fa84e00920a837(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v143, v96, v955);
					(((v956.wrapping_add(416u64) as u64)) as *mut u32).write_unaligned(0u32);
					v959 = (((v882 as u64)) as *const u32).read_unaligned();
					v960 = i05fa84e00920a837(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v143, v96, v959);
					(((v960.wrapping_add(420u64) as u64)) as *mut u32).write_unaligned(0u32);
					v963 = (((v882 as u64)) as *const u32).read_unaligned();
					v964 = i05fa84e00920a837(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v143, v96, v963);
					(((v964.wrapping_add(424u64) as u64)) as *mut u32).write_unaligned(0u32);
					v967 = (((v882 as u64)) as *const u32).read_unaligned();
					v968 = i05fa84e00920a837(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v143, v96, v967);
					(((v968.wrapping_add(428u64) as u64)) as *mut u32).write_unaligned(0u32);
					v971 = (((v882 as u64)) as *const u32).read_unaligned();
					v972 = i05fa84e00920a837(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v143, v96, v971);
					(((v972.wrapping_add(432u64) as u64)) as *mut u32).write_unaligned(0u32);
					v975 = (((v882 as u64)) as *const u32).read_unaligned();
					v976 = i05fa84e00920a837(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v143, v96, v975);
					(((v976.wrapping_add(436u64) as u64)) as *mut u32).write_unaligned(0u32);
					v979 = (((v882 as u64)) as *const u32).read_unaligned();
					v980 = i05fa84e00920a837(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v143, v96, v979);
					(((v980.wrapping_add(440u64) as u64)) as *mut u32).write_unaligned(0u32);
					v983 = (((v882 as u64)) as *const u32).read_unaligned();
					v984 = i05fa84e00920a837(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v143, v96, v983);
					(((v984.wrapping_add(444u64) as u64)) as *mut u32).write_unaligned(0u32);
					v987 = (((v882 as u64)) as *const u32).read_unaligned();
					v988 = i05fa84e00920a837(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v143, v96, v987);
					(((v988.wrapping_add(448u64) as u64)) as *mut u32).write_unaligned(0u32);
					v991 = (((v882 as u64)) as *const u32).read_unaligned();
					v992 = i05fa84e00920a837(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v143, v96, v991);
					(((v992.wrapping_add(452u64) as u64)) as *mut u32).write_unaligned(0u32);
					v995 = (((v882 as u64)) as *const u32).read_unaligned();
					v996 = i05fa84e00920a837(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v143, v96, v995);
					(((v996.wrapping_add(456u64) as u64)) as *mut u32).write_unaligned(0u32);
					v999 = (((v882 as u64)) as *const u32).read_unaligned();
					v1000 = i05fa84e00920a837(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v143, v96, v999);
					(((v1000.wrapping_add(460u64) as u64)) as *mut u32).write_unaligned(0u32);
					v1003 = (((v882 as u64)) as *const u32).read_unaligned();
					v1004 = i05fa84e00920a837(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v143, v96, v1003);
					(((v1004.wrapping_add(464u64) as u64)) as *mut u32).write_unaligned(0u32);
					v1007 = (((v882 as u64)) as *const u32).read_unaligned();
					v1008 = i05fa84e00920a837(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v143, v96, v1007);
					(((v1008.wrapping_add(468u64) as u64)) as *mut u32).write_unaligned(0u32);
					v1011 = (((v882 as u64)) as *const u32).read_unaligned();
					v1012 = i05fa84e00920a837(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v143, v96, v1011);
					v1013 = (((v96 as u64)) as *const u64).read_unaligned();
					v1014 = (((v882 as u64)) as *const u32).read_unaligned();
					v1015 = i743c6535af34b353(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v143, v1013, v1014);
					v1017 = (((v1015.wrapping_add(24u64) as u64)) as *const u64).read_unaligned();
					i068173b0c695b8dc(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v143, v1012, v1017);
					break 'b28;
				} else {
					break 'b28;
				}
			}
			'b31: {
				v1021 = (((v155 as u64)) as *const u32).read_unaligned();
				if ((((v1021.wrapping_shr(6u32 as u32) & 1u32)) != 0)) {
					v1026 = v110.wrapping_add(40u64);
					v1027 = (((v1026 as u64)) as *const u32).read_unaligned();
					v1028 = i05fa84e00920a837(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v143, v96, v1027);
					(((v1028.wrapping_add(344u64) as u64)) as *mut u32).write_unaligned(2u32);
					v1031 = (((v1026 as u64)) as *const u32).read_unaligned();
					v1032 = i05fa84e00920a837(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v143, v96, v1031);
					(((v1032.wrapping_add(348u64) as u64)) as *mut u32).write_unaligned(0u32);
					v1035 = (((v1026 as u64)) as *const u32).read_unaligned();
					v1036 = i05fa84e00920a837(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v143, v96, v1035);
					(((v1036.wrapping_add(352u64) as u64)) as *mut u32).write_unaligned(0u32);
					v1039 = (((v1026 as u64)) as *const u32).read_unaligned();
					v1040 = i05fa84e00920a837(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v143, v96, v1039);
					(((v1040.wrapping_add(356u64) as u64)) as *mut u32).write_unaligned(0u32);
					v1043 = (((v1026 as u64)) as *const u32).read_unaligned();
					v1044 = i05fa84e00920a837(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v143, v96, v1043);
					(((v1044.wrapping_add(360u64) as u64)) as *mut u32).write_unaligned(0u32);
					v1047 = (((v1026 as u64)) as *const u32).read_unaligned();
					v1048 = i05fa84e00920a837(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v143, v96, v1047);
					(((v1048.wrapping_add(364u64) as u64)) as *mut u32).write_unaligned(0u32);
					v1051 = (((v1026 as u64)) as *const u32).read_unaligned();
					v1052 = i05fa84e00920a837(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v143, v96, v1051);
					(((v1052.wrapping_add(368u64) as u64)) as *mut u32).write_unaligned(0u32);
					v1055 = (((v1026 as u64)) as *const u32).read_unaligned();
					v1056 = i05fa84e00920a837(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v143, v96, v1055);
					(((v1056.wrapping_add(372u64) as u64)) as *mut u32).write_unaligned(0u32);
					v1059 = (((v1026 as u64)) as *const u32).read_unaligned();
					v1060 = i05fa84e00920a837(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v143, v96, v1059);
					(((v1060.wrapping_add(376u64) as u64)) as *mut u32).write_unaligned(0u32);
					v1063 = (((v1026 as u64)) as *const u32).read_unaligned();
					v1064 = i05fa84e00920a837(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v143, v96, v1063);
					(((v1064.wrapping_add(380u64) as u64)) as *mut u32).write_unaligned(0u32);
					v1067 = (((v1026 as u64)) as *const u32).read_unaligned();
					v1068 = i05fa84e00920a837(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v143, v96, v1067);
					(((v1068.wrapping_add(384u64) as u64)) as *mut u32).write_unaligned(0u32);
					v1071 = (((v1026 as u64)) as *const u32).read_unaligned();
					v1072 = i05fa84e00920a837(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v143, v96, v1071);
					(((v1072.wrapping_add(388u64) as u64)) as *mut u32).write_unaligned(0u32);
					v1075 = (((v1026 as u64)) as *const u32).read_unaligned();
					v1076 = i05fa84e00920a837(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v143, v96, v1075);
					(((v1076.wrapping_add(392u64) as u64)) as *mut u32).write_unaligned(256u32);
					v1079 = (((v1026 as u64)) as *const u32).read_unaligned();
					v1080 = i05fa84e00920a837(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v143, v96, v1079);
					(((v1080.wrapping_add(396u64) as u64)) as *mut u32).write_unaligned(0u32);
					v1083 = (((v1026 as u64)) as *const u32).read_unaligned();
					v1084 = i05fa84e00920a837(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v143, v96, v1083);
					(((v1084.wrapping_add(400u64) as u64)) as *mut u32).write_unaligned(0u32);
					v1087 = (((v1026 as u64)) as *const u32).read_unaligned();
					v1088 = i05fa84e00920a837(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v143, v96, v1087);
					(((v1088.wrapping_add(404u64) as u64)) as *mut u32).write_unaligned(0u32);
					v1091 = (((v1026 as u64)) as *const u32).read_unaligned();
					v1092 = i05fa84e00920a837(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v143, v96, v1091);
					(((v1092.wrapping_add(408u64) as u64)) as *mut u32).write_unaligned(0u32);
					v1095 = (((v1026 as u64)) as *const u32).read_unaligned();
					v1096 = i05fa84e00920a837(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v143, v96, v1095);
					(((v1096.wrapping_add(412u64) as u64)) as *mut u32).write_unaligned(0u32);
					v1099 = (((v1026 as u64)) as *const u32).read_unaligned();
					v1100 = i05fa84e00920a837(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v143, v96, v1099);
					(((v1100.wrapping_add(416u64) as u64)) as *mut u32).write_unaligned(0u32);
					v1103 = (((v1026 as u64)) as *const u32).read_unaligned();
					v1104 = i05fa84e00920a837(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v143, v96, v1103);
					(((v1104.wrapping_add(420u64) as u64)) as *mut u32).write_unaligned(0u32);
					v1107 = (((v1026 as u64)) as *const u32).read_unaligned();
					v1108 = i05fa84e00920a837(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v143, v96, v1107);
					(((v1108.wrapping_add(424u64) as u64)) as *mut u32).write_unaligned(0u32);
					v1111 = (((v1026 as u64)) as *const u32).read_unaligned();
					v1112 = i05fa84e00920a837(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v143, v96, v1111);
					(((v1112.wrapping_add(428u64) as u64)) as *mut u32).write_unaligned(0u32);
					v1115 = (((v1026 as u64)) as *const u32).read_unaligned();
					v1116 = i05fa84e00920a837(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v143, v96, v1115);
					(((v1116.wrapping_add(432u64) as u64)) as *mut u32).write_unaligned(0u32);
					v1119 = (((v1026 as u64)) as *const u32).read_unaligned();
					v1120 = i05fa84e00920a837(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v143, v96, v1119);
					(((v1120.wrapping_add(436u64) as u64)) as *mut u32).write_unaligned(0u32);
					v1123 = (((v1026 as u64)) as *const u32).read_unaligned();
					v1124 = i05fa84e00920a837(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v143, v96, v1123);
					(((v1124.wrapping_add(440u64) as u64)) as *mut u32).write_unaligned(0u32);
					v1127 = (((v1026 as u64)) as *const u32).read_unaligned();
					v1128 = i05fa84e00920a837(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v143, v96, v1127);
					(((v1128.wrapping_add(444u64) as u64)) as *mut u32).write_unaligned(0u32);
					v1131 = (((v1026 as u64)) as *const u32).read_unaligned();
					v1132 = i05fa84e00920a837(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v143, v96, v1131);
					(((v1132.wrapping_add(448u64) as u64)) as *mut u32).write_unaligned(0u32);
					v1135 = (((v1026 as u64)) as *const u32).read_unaligned();
					v1136 = i05fa84e00920a837(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v143, v96, v1135);
					(((v1136.wrapping_add(452u64) as u64)) as *mut u32).write_unaligned(0u32);
					v1139 = (((v1026 as u64)) as *const u32).read_unaligned();
					v1140 = i05fa84e00920a837(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v143, v96, v1139);
					(((v1140.wrapping_add(456u64) as u64)) as *mut u32).write_unaligned(0u32);
					v1143 = (((v1026 as u64)) as *const u32).read_unaligned();
					v1144 = i05fa84e00920a837(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v143, v96, v1143);
					(((v1144.wrapping_add(460u64) as u64)) as *mut u32).write_unaligned(0u32);
					v1147 = (((v1026 as u64)) as *const u32).read_unaligned();
					v1148 = i05fa84e00920a837(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v143, v96, v1147);
					(((v1148.wrapping_add(464u64) as u64)) as *mut u32).write_unaligned(0u32);
					v1151 = (((v1026 as u64)) as *const u32).read_unaligned();
					v1152 = i05fa84e00920a837(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v143, v96, v1151);
					(((v1152.wrapping_add(468u64) as u64)) as *mut u32).write_unaligned(0u32);
					v1155 = (((v1026 as u64)) as *const u32).read_unaligned();
					v1156 = i05fa84e00920a837(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v143, v96, v1155);
					v1157 = (((v96 as u64)) as *const u64).read_unaligned();
					v1158 = (((v1026 as u64)) as *const u32).read_unaligned();
					v1159 = i743c6535af34b353(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v143, v1157, v1158);
					v1161 = (((v1159.wrapping_add(24u64) as u64)) as *const u64).read_unaligned();
					i068173b0c695b8dc(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v143, v1156, v1161);
					break 'b31;
				} else {
					break 'b31;
				}
			}
			'b34: {
				v1165 = (((v155 as u64)) as *const u32).read_unaligned();
				if ((((v1165.wrapping_shr(7u32 as u32) & 1u32)) != 0)) {
					v1170 = v110.wrapping_add(44u64);
					v1171 = (((v1170 as u64)) as *const u32).read_unaligned();
					v1172 = i05fa84e00920a837(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v143, v96, v1171);
					(((v1172.wrapping_add(344u64) as u64)) as *mut u32).write_unaligned(2u32);
					v1175 = (((v1170 as u64)) as *const u32).read_unaligned();
					v1176 = i05fa84e00920a837(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v143, v96, v1175);
					(((v1176.wrapping_add(348u64) as u64)) as *mut u32).write_unaligned(0u32);
					v1179 = (((v1170 as u64)) as *const u32).read_unaligned();
					v1180 = i05fa84e00920a837(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v143, v96, v1179);
					(((v1180.wrapping_add(352u64) as u64)) as *mut u32).write_unaligned(0u32);
					v1183 = (((v1170 as u64)) as *const u32).read_unaligned();
					v1184 = i05fa84e00920a837(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v143, v96, v1183);
					(((v1184.wrapping_add(356u64) as u64)) as *mut u32).write_unaligned(0u32);
					v1187 = (((v1170 as u64)) as *const u32).read_unaligned();
					v1188 = i05fa84e00920a837(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v143, v96, v1187);
					(((v1188.wrapping_add(360u64) as u64)) as *mut u32).write_unaligned(0u32);
					v1191 = (((v1170 as u64)) as *const u32).read_unaligned();
					v1192 = i05fa84e00920a837(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v143, v96, v1191);
					(((v1192.wrapping_add(364u64) as u64)) as *mut u32).write_unaligned(0u32);
					v1195 = (((v1170 as u64)) as *const u32).read_unaligned();
					v1196 = i05fa84e00920a837(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v143, v96, v1195);
					(((v1196.wrapping_add(368u64) as u64)) as *mut u32).write_unaligned(0u32);
					v1199 = (((v1170 as u64)) as *const u32).read_unaligned();
					v1200 = i05fa84e00920a837(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v143, v96, v1199);
					(((v1200.wrapping_add(372u64) as u64)) as *mut u32).write_unaligned(0u32);
					v1203 = (((v1170 as u64)) as *const u32).read_unaligned();
					v1204 = i05fa84e00920a837(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v143, v96, v1203);
					(((v1204.wrapping_add(376u64) as u64)) as *mut u32).write_unaligned(0u32);
					v1207 = (((v1170 as u64)) as *const u32).read_unaligned();
					v1208 = i05fa84e00920a837(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v143, v96, v1207);
					(((v1208.wrapping_add(380u64) as u64)) as *mut u32).write_unaligned(0u32);
					v1211 = (((v1170 as u64)) as *const u32).read_unaligned();
					v1212 = i05fa84e00920a837(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v143, v96, v1211);
					(((v1212.wrapping_add(384u64) as u64)) as *mut u32).write_unaligned(0u32);
					v1215 = (((v1170 as u64)) as *const u32).read_unaligned();
					v1216 = i05fa84e00920a837(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v143, v96, v1215);
					(((v1216.wrapping_add(388u64) as u64)) as *mut u32).write_unaligned(0u32);
					v1219 = (((v1170 as u64)) as *const u32).read_unaligned();
					v1220 = i05fa84e00920a837(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v143, v96, v1219);
					(((v1220.wrapping_add(392u64) as u64)) as *mut u32).write_unaligned(256u32);
					v1223 = (((v1170 as u64)) as *const u32).read_unaligned();
					v1224 = i05fa84e00920a837(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v143, v96, v1223);
					(((v1224.wrapping_add(396u64) as u64)) as *mut u32).write_unaligned(0u32);
					v1227 = (((v1170 as u64)) as *const u32).read_unaligned();
					v1228 = i05fa84e00920a837(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v143, v96, v1227);
					(((v1228.wrapping_add(400u64) as u64)) as *mut u32).write_unaligned(0u32);
					v1231 = (((v1170 as u64)) as *const u32).read_unaligned();
					v1232 = i05fa84e00920a837(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v143, v96, v1231);
					(((v1232.wrapping_add(404u64) as u64)) as *mut u32).write_unaligned(0u32);
					v1235 = (((v1170 as u64)) as *const u32).read_unaligned();
					v1236 = i05fa84e00920a837(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v143, v96, v1235);
					(((v1236.wrapping_add(408u64) as u64)) as *mut u32).write_unaligned(0u32);
					v1239 = (((v1170 as u64)) as *const u32).read_unaligned();
					v1240 = i05fa84e00920a837(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v143, v96, v1239);
					(((v1240.wrapping_add(412u64) as u64)) as *mut u32).write_unaligned(0u32);
					v1243 = (((v1170 as u64)) as *const u32).read_unaligned();
					v1244 = i05fa84e00920a837(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v143, v96, v1243);
					(((v1244.wrapping_add(416u64) as u64)) as *mut u32).write_unaligned(0u32);
					v1247 = (((v1170 as u64)) as *const u32).read_unaligned();
					v1248 = i05fa84e00920a837(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v143, v96, v1247);
					(((v1248.wrapping_add(420u64) as u64)) as *mut u32).write_unaligned(0u32);
					v1251 = (((v1170 as u64)) as *const u32).read_unaligned();
					v1252 = i05fa84e00920a837(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v143, v96, v1251);
					(((v1252.wrapping_add(424u64) as u64)) as *mut u32).write_unaligned(0u32);
					v1255 = (((v1170 as u64)) as *const u32).read_unaligned();
					v1256 = i05fa84e00920a837(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v143, v96, v1255);
					(((v1256.wrapping_add(428u64) as u64)) as *mut u32).write_unaligned(0u32);
					v1259 = (((v1170 as u64)) as *const u32).read_unaligned();
					v1260 = i05fa84e00920a837(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v143, v96, v1259);
					(((v1260.wrapping_add(432u64) as u64)) as *mut u32).write_unaligned(0u32);
					v1263 = (((v1170 as u64)) as *const u32).read_unaligned();
					v1264 = i05fa84e00920a837(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v143, v96, v1263);
					(((v1264.wrapping_add(436u64) as u64)) as *mut u32).write_unaligned(0u32);
					v1267 = (((v1170 as u64)) as *const u32).read_unaligned();
					v1268 = i05fa84e00920a837(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v143, v96, v1267);
					(((v1268.wrapping_add(440u64) as u64)) as *mut u32).write_unaligned(0u32);
					v1271 = (((v1170 as u64)) as *const u32).read_unaligned();
					v1272 = i05fa84e00920a837(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v143, v96, v1271);
					(((v1272.wrapping_add(444u64) as u64)) as *mut u32).write_unaligned(0u32);
					v1275 = (((v1170 as u64)) as *const u32).read_unaligned();
					v1276 = i05fa84e00920a837(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v143, v96, v1275);
					(((v1276.wrapping_add(448u64) as u64)) as *mut u32).write_unaligned(0u32);
					v1279 = (((v1170 as u64)) as *const u32).read_unaligned();
					v1280 = i05fa84e00920a837(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v143, v96, v1279);
					(((v1280.wrapping_add(452u64) as u64)) as *mut u32).write_unaligned(0u32);
					v1283 = (((v1170 as u64)) as *const u32).read_unaligned();
					v1284 = i05fa84e00920a837(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v143, v96, v1283);
					(((v1284.wrapping_add(456u64) as u64)) as *mut u32).write_unaligned(0u32);
					v1287 = (((v1170 as u64)) as *const u32).read_unaligned();
					v1288 = i05fa84e00920a837(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v143, v96, v1287);
					(((v1288.wrapping_add(460u64) as u64)) as *mut u32).write_unaligned(0u32);
					v1291 = (((v1170 as u64)) as *const u32).read_unaligned();
					v1292 = i05fa84e00920a837(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v143, v96, v1291);
					(((v1292.wrapping_add(464u64) as u64)) as *mut u32).write_unaligned(0u32);
					v1295 = (((v1170 as u64)) as *const u32).read_unaligned();
					v1296 = i05fa84e00920a837(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v143, v96, v1295);
					(((v1296.wrapping_add(468u64) as u64)) as *mut u32).write_unaligned(0u32);
					v1299 = (((v1170 as u64)) as *const u32).read_unaligned();
					v1300 = i05fa84e00920a837(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v143, v96, v1299);
					v1301 = (((v96 as u64)) as *const u64).read_unaligned();
					v1302 = (((v1170 as u64)) as *const u32).read_unaligned();
					v1303 = i743c6535af34b353(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v143, v1301, v1302);
					v1305 = (((v1303.wrapping_add(24u64) as u64)) as *const u64).read_unaligned();
					i068173b0c695b8dc(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v143, v1300, v1305);
					break 'b34;
				} else {
					break 'b34;
				}
			}
			v1309 = (((v155 as u64)) as *const u32).read_unaligned();
			if ((((v1309.wrapping_shr(8u32 as u32) & 1u32)) != 0)) {
				v1314 = v110.wrapping_add(48u64);
				v1315 = (((v1314 as u64)) as *const u32).read_unaligned();
				v1316 = i05fa84e00920a837(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v143, v96, v1315);
				(((v1316.wrapping_add(344u64) as u64)) as *mut u32).write_unaligned(6u32);
				v1319 = (((v1314 as u64)) as *const u32).read_unaligned();
				v1320 = i05fa84e00920a837(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v143, v96, v1319);
				(((v1320.wrapping_add(348u64) as u64)) as *mut u32).write_unaligned(0u32);
				v1323 = (((v1314 as u64)) as *const u32).read_unaligned();
				v1324 = i05fa84e00920a837(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v143, v96, v1323);
				(((v1324.wrapping_add(352u64) as u64)) as *mut u32).write_unaligned(0u32);
				v1327 = (((v1314 as u64)) as *const u32).read_unaligned();
				v1328 = i05fa84e00920a837(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v143, v96, v1327);
				(((v1328.wrapping_add(356u64) as u64)) as *mut u32).write_unaligned(0u32);
				v1331 = (((v1314 as u64)) as *const u32).read_unaligned();
				v1332 = i05fa84e00920a837(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v143, v96, v1331);
				(((v1332.wrapping_add(360u64) as u64)) as *mut u32).write_unaligned(0u32);
				v1335 = (((v1314 as u64)) as *const u32).read_unaligned();
				v1336 = i05fa84e00920a837(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v143, v96, v1335);
				(((v1336.wrapping_add(364u64) as u64)) as *mut u32).write_unaligned(0u32);
				v1339 = (((v1314 as u64)) as *const u32).read_unaligned();
				v1340 = i05fa84e00920a837(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v143, v96, v1339);
				(((v1340.wrapping_add(368u64) as u64)) as *mut u32).write_unaligned(0u32);
				v1343 = (((v1314 as u64)) as *const u32).read_unaligned();
				v1344 = i05fa84e00920a837(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v143, v96, v1343);
				(((v1344.wrapping_add(372u64) as u64)) as *mut u32).write_unaligned(0u32);
				v1347 = (((v1314 as u64)) as *const u32).read_unaligned();
				v1348 = i05fa84e00920a837(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v143, v96, v1347);
				(((v1348.wrapping_add(376u64) as u64)) as *mut u32).write_unaligned(0u32);
				v1351 = (((v1314 as u64)) as *const u32).read_unaligned();
				v1352 = i05fa84e00920a837(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v143, v96, v1351);
				(((v1352.wrapping_add(380u64) as u64)) as *mut u32).write_unaligned(0u32);
				v1355 = (((v1314 as u64)) as *const u32).read_unaligned();
				v1356 = i05fa84e00920a837(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v143, v96, v1355);
				(((v1356.wrapping_add(384u64) as u64)) as *mut u32).write_unaligned(0u32);
				v1359 = (((v1314 as u64)) as *const u32).read_unaligned();
				v1360 = i05fa84e00920a837(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v143, v96, v1359);
				(((v1360.wrapping_add(388u64) as u64)) as *mut u32).write_unaligned(0u32);
				v1363 = (((v1314 as u64)) as *const u32).read_unaligned();
				v1364 = i05fa84e00920a837(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v143, v96, v1363);
				(((v1364.wrapping_add(392u64) as u64)) as *mut u32).write_unaligned(50462976u32);
				v1367 = (((v1314 as u64)) as *const u32).read_unaligned();
				v1368 = i05fa84e00920a837(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v143, v96, v1367);
				(((v1368.wrapping_add(396u64) as u64)) as *mut u32).write_unaligned(1284u32);
				v1371 = (((v1314 as u64)) as *const u32).read_unaligned();
				v1372 = i05fa84e00920a837(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v143, v96, v1371);
				(((v1372.wrapping_add(400u64) as u64)) as *mut u32).write_unaligned(0u32);
				v1375 = (((v1314 as u64)) as *const u32).read_unaligned();
				v1376 = i05fa84e00920a837(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v143, v96, v1375);
				(((v1376.wrapping_add(404u64) as u64)) as *mut u32).write_unaligned(0u32);
				v1379 = (((v1314 as u64)) as *const u32).read_unaligned();
				v1380 = i05fa84e00920a837(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v143, v96, v1379);
				(((v1380.wrapping_add(408u64) as u64)) as *mut u32).write_unaligned(0u32);
				v1383 = (((v1314 as u64)) as *const u32).read_unaligned();
				v1384 = i05fa84e00920a837(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v143, v96, v1383);
				(((v1384.wrapping_add(412u64) as u64)) as *mut u32).write_unaligned(0u32);
				v1387 = (((v1314 as u64)) as *const u32).read_unaligned();
				v1388 = i05fa84e00920a837(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v143, v96, v1387);
				(((v1388.wrapping_add(416u64) as u64)) as *mut u32).write_unaligned(0u32);
				v1391 = (((v1314 as u64)) as *const u32).read_unaligned();
				v1392 = i05fa84e00920a837(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v143, v96, v1391);
				(((v1392.wrapping_add(420u64) as u64)) as *mut u32).write_unaligned(0u32);
				v1395 = (((v1314 as u64)) as *const u32).read_unaligned();
				v1396 = i05fa84e00920a837(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v143, v96, v1395);
				(((v1396.wrapping_add(424u64) as u64)) as *mut u32).write_unaligned(0u32);
				v1399 = (((v1314 as u64)) as *const u32).read_unaligned();
				v1400 = i05fa84e00920a837(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v143, v96, v1399);
				(((v1400.wrapping_add(428u64) as u64)) as *mut u32).write_unaligned(0u32);
				v1403 = (((v1314 as u64)) as *const u32).read_unaligned();
				v1404 = i05fa84e00920a837(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v143, v96, v1403);
				(((v1404.wrapping_add(432u64) as u64)) as *mut u32).write_unaligned(0u32);
				v1407 = (((v1314 as u64)) as *const u32).read_unaligned();
				v1408 = i05fa84e00920a837(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v143, v96, v1407);
				(((v1408.wrapping_add(436u64) as u64)) as *mut u32).write_unaligned(0u32);
				v1411 = (((v1314 as u64)) as *const u32).read_unaligned();
				v1412 = i05fa84e00920a837(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v143, v96, v1411);
				(((v1412.wrapping_add(440u64) as u64)) as *mut u32).write_unaligned(0u32);
				v1415 = (((v1314 as u64)) as *const u32).read_unaligned();
				v1416 = i05fa84e00920a837(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v143, v96, v1415);
				(((v1416.wrapping_add(444u64) as u64)) as *mut u32).write_unaligned(0u32);
				v1419 = (((v1314 as u64)) as *const u32).read_unaligned();
				v1420 = i05fa84e00920a837(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v143, v96, v1419);
				(((v1420.wrapping_add(448u64) as u64)) as *mut u32).write_unaligned(0u32);
				v1423 = (((v1314 as u64)) as *const u32).read_unaligned();
				v1424 = i05fa84e00920a837(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v143, v96, v1423);
				(((v1424.wrapping_add(452u64) as u64)) as *mut u32).write_unaligned(0u32);
				v1427 = (((v1314 as u64)) as *const u32).read_unaligned();
				v1428 = i05fa84e00920a837(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v143, v96, v1427);
				(((v1428.wrapping_add(456u64) as u64)) as *mut u32).write_unaligned(0u32);
				v1431 = (((v1314 as u64)) as *const u32).read_unaligned();
				v1432 = i05fa84e00920a837(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v143, v96, v1431);
				(((v1432.wrapping_add(460u64) as u64)) as *mut u32).write_unaligned(0u32);
				v1435 = (((v1314 as u64)) as *const u32).read_unaligned();
				v1436 = i05fa84e00920a837(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v143, v96, v1435);
				(((v1436.wrapping_add(464u64) as u64)) as *mut u32).write_unaligned(0u32);
				v1439 = (((v1314 as u64)) as *const u32).read_unaligned();
				v1440 = i05fa84e00920a837(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v143, v96, v1439);
				(((v1440.wrapping_add(468u64) as u64)) as *mut u32).write_unaligned(0u32);
				v1443 = (((v1314 as u64)) as *const u32).read_unaligned();
				v1444 = i05fa84e00920a837(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v143, v96, v1443);
				v1445 = (((v96 as u64)) as *const u64).read_unaligned();
				v1446 = (((v1314 as u64)) as *const u32).read_unaligned();
				v1447 = i743c6535af34b353(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v143, v1445, v1446);
				v1449 = (((v1447.wrapping_add(24u64) as u64)) as *const u64).read_unaligned();
				i068173b0c695b8dc(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v143, v1444, v1449);
				return ;
			} else {
				return ;
			}
		} else {
			return ;
		}
	}
}

/// `wv_xemit`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i6b89dbf41f673738(cx: Cx, k: R<2>, a0: u64, a1: R<2>, a2: R<2>, a3: i32, a4: u64, a5: R<2>, a6: R<2>) -> R<2> {
	let mut v1: R<2>;
	let mut v15: u64;
	let mut v17: u32;
	let mut v19: u64;
	let mut v22: R<2>;
	let mut v23: R<2>;
	let mut v26: R<2>;
	'b3: {
		v1 = k;
		v15 = (((a0.wrapping_add(192u64) as u64)) as *const u64).read_unaligned();
		v17 = (((a0.wrapping_add(200u64) as u64)) as *const u32).read_unaligned();
		v19 = (((a0.wrapping_add(176u64) as u64)) as *const u64).read_unaligned();
		if ((a4 != 0u64)) {
			v22 = add_r(a5, a6);
			v23 = add_r(a1, splat(24u32 as u32));
			v26 = ld_u32((0u64.wrapping_add((v19 as u64))) as *const u8, ix_on(v1, v23), 1);
			ib5dd7cde7d0d3bdd(Cx { fp: cx.fp.wrapping_add(11264), ..cx }, v1, v15, v17, a4, v22, a3, v26, a2);
			break 'b3;
		} else {
			break 'b3;
		}
	}
	return add_r(a6, splat(1u32 as u32));
}

/// `sk_group_steps`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i6ba040257da3d59d(cx: Cx, k: R<2>, a0: u64, a1: u32, a2: u64, a3: u32, a4: u32, a5: R<2>, a6: u32, a7: u64) -> R<2> {
	let mut v3: R<2>;
	let mut v14: u32;
	let mut v18: u32;
	let mut v19: R<2>;
	let mut v20: R<2>;
	let mut v54: R<2>;
	let mut v21: R<2>;
	let mut v23: R<2>;
	let mut v24: R<2>;
	let mut v25: R<2>;
	let mut v29: R<2>;
	let mut v30: R<2>;
	let mut v31: R<4>;
	let mut v32: R<2>;
	let mut v33: R<2>;
	let mut v34: R<2>;
	let mut v36: R<2>;
	let mut v37: R<4>;
	let mut v39: R<4>;
	let mut v42: R<2>;
	let mut v44: R<2>;
	let mut v45: R<2>;
	let mut v46: R<2>;
	let mut v47: R<2>;
	let mut v49: R<2>;
	let mut v50: R<4>;
	let mut v51: R<2>;
	let mut v52: bool;
	let mut v59: R<4>;
	let mut v71: R<2>;
	let mut v72: R<4>;
	let mut v73: R<2>;
	let mut v62: R<2>;
	let mut v74: bool;
	let mut v63: R<2>;
	let mut v64: R<4>;
	let mut v66: R<4>;
	let mut v69: bool;
	let mut v80: R<2>;
	let mut v81: R<2>;
	let mut v82: bool;
	let mut v76: R<2>;
	let mut v117: R<2>;
	let mut v86: R<2>;
	let mut v77: R<4>;
	let mut v93: R<2>;
	let mut v94: R<4>;
	let mut v95: R<2>;
	let mut v118: R<2>;
	let mut v119: R<2>;
	let mut v120: bool;
	let mut v90: R<4>;
	let mut v96: bool;
	let mut v122: R<2>;
	let mut v123: R<2>;
	let mut v124: R<2>;
	let mut v127: R<2>;
	let mut v129: R<2>;
	let mut v102: R<2>;
	let mut v103: R<2>;
	let mut v104: bool;
	let mut v98: R<2>;
	let mut v132: R<4>;
	let mut v133: R<2>;
	let mut v134: R<2>;
	let mut v135: R<4>;
	let mut v136: R<2>;
	let mut v138: R<2>;
	let mut v139: R<2>;
	let mut v140: R<2>;
	let mut v142: R<2>;
	let mut v143: bool;
	let mut v108: R<2>;
	let mut v99: R<2>;
	let mut v145: u32;
	let mut v112: R<4>;
	'b4: {
		v3 = k;
		v14 = 0u32;
		if ((0u32 < a1)) {
			(v18, v19, v20) = (0u32, splat(0u32 as u32), splat(a4 as u32));
			'l3: loop {
				'b8: {
					v21 = add_r(splat(v18 as u32), a5);
					v23 = clt_r(v21, splat(a1 as u32));
					v24 = and_r(v3, v23);
					v25 = bic_r(v3, v23);
					v29 = ld_u32(base_on(&v24, 0u64.wrapping_add((a0 as u64))), ix_on(v24, v21), 4);
					v30 = bsl_r(v25, splat(0u32 as u32), v29);
					v31 = fla((cx.fp as u64).wrapping_add(3072), 8);
					v32 = cne_r(v30, splat(0u32 as u32));
					v33 = v32;
					v34 = bic_r(v3, v33);
					v36 = bsl_r(v34, splat(0u32 as u32), add_r(v21, splat(1u32 as u32)));
					v37 = fla((cx.fp as u64).wrapping_add(3328), 8);
					i0a7efba1a13bd92e(Cx { fp: cx.fp.wrapping_add(5120), ..cx }, v3, v36, a5, a6, a7);
					v39 = fla((cx.fp as u64).wrapping_add(8704), 8);
					cpyb((cx.fp as u64).wrapping_add(3328), (cx.fp as u64).wrapping_add(8704), &v3, 8);
					cpyb((cx.fp as u64).wrapping_add(3072), (cx.fp as u64).wrapping_add(3328), &v3, 8);
					v42 = ld_u32(((cx.fp as u64).wrapping_add(3072)) as *const u8, iota(0), 8);
					v44 = cne_r(v42, splat(0u32 as u32));
					v45 = and_r(v3, v44);
					v46 = bic_r(v3, v44);
					v47 = ld_u32(((cx.fp as u64).wrapping_add(3072)) as *const u8, iota(0), 8);
					v49 = bsl_r(v46, v19, sub_r(v47, splat(1u32 as u32)));
					v50 = fla((cx.fp as u64).wrapping_add(3840), 8);
					v51 = and_r(v3, v33);
					v52 = any(&v51);
					if v52 {
						v59 = cat_w(sub_r(v21, v49), R([vdupq_n_u32(0); 2]));
						(v71, v72, v73) = (v51, v59, splat(1u32 as u32));
						'l7: loop {
							'b15: {
								v74 = any(&v71);
								if v74 {
									v80 = ge64(v72, splat64(128u64 as u64));
									v81 = and_r(v71, v80);
									v82 = any(&v81);
									if v82 {
										v86 = bsl_r(v81, add_r(v73, splat(1u32 as u32)), v73);
										if v82 {
											v90 = bsl_w(v81, shr64(v72, (7u64 as u32) % 64), v72);
											(v71, v72, v73) = (v81, v90, v86);
											continue 'l7;
										} else {
											v76 = v86;
											break 'b15;
										}
									} else {
										v76 = v73;
										break 'b15;
									}
								} else {
									v76 = v73;
									break 'b15;
								}
							}
							v77 = cat_w(v30, R([vdupq_n_u32(0); 2]));
							(v93, v94, v95) = (v51, v77, splat(1u32 as u32));
							'l19: loop {
								'b27: {
									v96 = any(&v93);
									if v96 {
										v102 = ge64(v94, splat64(128u64 as u64));
										v103 = and_r(v93, v102);
										v104 = any(&v103);
										if v104 {
											v108 = bsl_r(v103, add_r(v95, splat(1u32 as u32)), v95);
											if v104 {
												v112 = bsl_w(v103, shr64(v94, (7u64 as u32) % 64), v94);
												(v93, v94, v95) = (v103, v112, v108);
												continue 'l19;
											} else {
												v98 = v108;
												break 'b27;
											}
										} else {
											v98 = v95;
											break 'b27;
										}
									} else {
										v98 = v95;
										break 'b27;
									}
								}
								v99 = add_r(v76, v98);
								v62 = v99;
								break 'b8;
							}
						}
					} else {
						v62 = splat(v14 as u32);
						break 'b8;
					}
				}
				'b16: {
					v63 = bsl_r(v34, splat(0u32 as u32), v62);
					v64 = fla((cx.fp as u64).wrapping_add(4096), 8);
					i7a892ed65124b58b(Cx { fp: cx.fp.wrapping_add(5120), ..cx }, v3, v63, a5, a6, a7);
					v66 = fla((cx.fp as u64).wrapping_add(8192), 8);
					cpyb((cx.fp as u64).wrapping_add(4096), (cx.fp as u64).wrapping_add(8192), &v3, 8);
					cpyb((cx.fp as u64).wrapping_add(3840), (cx.fp as u64).wrapping_add(4096), &v3, 8);
					v69 = (a2 != 0u64);
					if v69 {
						v117 = v32;
						break 'b16;
					} else {
						v117 = splat(if v69 { u32::MAX } else { 0 });
						break 'b16;
					}
				}
				'b24: {
					v118 = v117;
					v119 = and_r(v3, v118);
					v120 = any(&v119);
					if v120 {
						v122 = add_r(splat(a3 as u32), v20);
						v123 = ld_u32(((cx.fp as u64).wrapping_add(3840)) as *const u8, iota(0), 8);
						v124 = add_r(v122, v123);
						v127 = idb674370dd17b410(Cx { fp: cx.fp.wrapping_add(5120), ..cx }, v119, a2, v124, cat_w(sub_r(v21, v49), R([vdupq_n_u32(0); 2])));
						v129 = idb674370dd17b410(Cx { fp: cx.fp.wrapping_add(5120), ..cx }, v119, a2, v127, cat_w(v30, R([vdupq_n_u32(0); 2])));
						break 'b24;
					} else {
						break 'b24;
					}
				}
				v132 = fla((cx.fp as u64).wrapping_add(3844), 8);
				v133 = ld_u32(((cx.fp as u64).wrapping_add(3844)) as *const u8, iota(0), 8);
				v134 = add_r(v20, v133);
				v135 = fla((cx.fp as u64).wrapping_add(3076), 8);
				v136 = ld_u32(((cx.fp as u64).wrapping_add(3076)) as *const u8, iota(0), 8);
				v138 = cne_r(v136, splat(0u32 as u32));
				v139 = and_r(v3, v138);
				v140 = ld_u32(((cx.fp as u64).wrapping_add(3076)) as *const u8, iota(0), 8);
				v142 = bsl_r(v139, sub_r(v140, splat(1u32 as u32)), v19);
				v143 = any(&v3);
				if v143 {
					v145 = v18.wrapping_add(a6);
					if v143 {
						if ((v145 < a1)) {
							(v18, v19, v20) = (v145, v142, v134);
							continue 'l3;
						} else {
							v54 = v134;
							break 'b4;
						}
					} else {
						v54 = v134;
						break 'b4;
					}
				} else {
					v54 = v134;
					break 'b4;
				}
			}
		} else {
			v54 = splat(a4 as u32);
			break 'b4;
		}
	}
	return v54;
}

/// `square_map_items_inner`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i6bbde4db88826044(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<2>) {
	let mut v7: R<2>;
	let mut v42: u32;
	let mut v43: u32;
	let mut v45: u32;
	let mut v47: u32;
	let mut v48: u64;
	let mut v49: u64;
	let mut v51: u64;
	let mut v55: R<2>;
	let mut v56: R<2>;
	let mut v57: R<2>;
	let mut v58: bool;
	let mut v63: R<4>;
	let mut v65: R<4>;
	let mut v67: R<2>;
	let mut v68: R<2>;
	let mut v69: bool;
	let mut v81: u32;
	let mut v87: u64;
	let mut v88: u64;
	let mut v89: u64;
	let mut v94: u32;
	let mut v95: bool;
	let mut v105: u32;
	let mut v106: bool;
	let mut v109: R<2>;
	let mut v120: R<2>;
	let mut v116: u32;
	let mut v118: R<2>;
	let mut v110: R<2>;
	let mut v111: R<2>;
	let mut v112: bool;
	let mut v122: R<2>;
	let mut v127: u64;
	let mut v128: u32;
	let mut v133: R<2>;
	let mut v138: u64;
	let mut v139: R<4>;
	let mut v142: u32;
	let mut v143: R<4>;
	let mut v145: R<4>;
	let mut v146: R<2>;
	let mut v149: R<2>;
	let mut v151: u32;
	let mut v154: u32;
	v7 = k;
	v42 = 0u32;
	v43 = (((a3 as u64)) as *const u32).read_unaligned();
	v45 = (((a3.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	v47 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v48 = (cx.fp as u64).wrapping_add(7680);
	v49 = (cx.fp as u64).wrapping_add(13312);
	ieb80a7aaea84a78f(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v7, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v51 = (cx.fp as u64).wrapping_add(37376);
	core::ptr::copy((v51 as u64) as *const u8, (v49 as u64) as *mut u8, 176);
	core::ptr::copy((v49 as u64) as *const u8, (v48 as u64) as *mut u8, 176);
	v55 = cne_r(a27, splat(0u32 as u32));
	v56 = and_r(v7, v55);
	v57 = bic_r(v7, v56);
	v58 = any(&v57);
	if v58 {
		'b7: {
			if ((v43 == 0u32)) {
				v63 = fla((cx.fp as u64).wrapping_add(20480), 176);
				cpy(at((cx.fp as u64).wrapping_add(20480), iota(0), 176), [(v48 as u64); 8], &v57, 176);
				v65 = i9998e6e77c67fdf5(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v57, v63);
				v67 = ne64(v65, splat64(0u64 as u64));
				v68 = and_r(v57, v67);
				v69 = any(&v68);
				if v69 {
					sta_u32(add64(v65, splat64(0u64 as u64)), v68, splat(0u32 as u32));
					sta_u32(add64(v65, splat64(4u64 as u64)), v68, splat(0u32 as u32));
					sta_u32(add64(v65, splat64(8u64 as u64)), v68, splat(0u32 as u32));
					break 'b7;
				} else {
					break 'b7;
				}
			} else {
				break 'b7;
			}
		}
		'b12: {
			if v58 {
				if ((0u32 < v45)) {
					v81 = 0u32;
					'l13: loop {
						'b18: {
							v87 = ((v81.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
							v88 = a4.wrapping_add(v87);
							v89 = a5.wrapping_add(v87);
							v94 = (((v88.wrapping_add((((32u32.wrapping_add(v43) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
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
										v118 = bsl_r(v57, splat(if ((v116 != 0u32)) { u32::MAX } else { 0 }), splat(if v106 { u32::MAX } else { 0 }));
										v120 = v118;
										break 'b19;
									}
								}
								v122 = bsl_r(v57, ceq_r(v120, R([vdupq_n_u32(0); 2])), splat(if v95 { u32::MAX } else { 0 }));
								v109 = v122;
								break 'b18;
							} else {
								v109 = splat(if v95 { u32::MAX } else { 0 });
								break 'b18;
							}
						}
						'b22: {
							v110 = v109;
							v111 = and_r(v57, v110);
							v112 = any(&v111);
							if v112 {
								v127 = v88.wrapping_add((((160u32.wrapping_add(v43) as u64)).wrapping_mul(4u64)));
								v128 = (((v127 as u64)) as *const u32).read_unaligned();
								(((v127 as u64)) as *mut u32).write_unaligned(v128.wrapping_add(1u32));
								break 'b22;
							} else {
								break 'b22;
							}
						}
						'b25: {
							v133 = bic_r(v57, v110);
							if v112 {
								v138 = a1.wrapping_add((((v81.wrapping_mul(v47) as u64)).wrapping_mul(4u64)));
								v139 = fla((cx.fp as u64).wrapping_add(20480), 176);
								cpy(at((cx.fp as u64).wrapping_add(20480), iota(0), 176), [(v48 as u64); 8], &v111, 176);
								v142 = (((v138.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
								v143 = i84c1659e310c7803(Cx { fp: cx.fp.wrapping_add(28672), ..cx }, v111, v139, splat(v142 as u32));
								v145 = lda_u64(add64(v143, splat64(328u64 as u64)), v111);
								v146 = lo::<2, 4>(v145);
								v149 = v146;
								break 'b25;
							} else {
								v149 = splat(v42 as u32);
								break 'b25;
							}
						}
						v151 = (words2(bsl_r(v133, splat(0u32 as u32), v149))[first(&v57) & 7] as u32);
						i917b8eeae670424b(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v57, v88, a3, v151);
						if v58 {
							v154 = v81.wrapping_add(1u32);
							if v58 {
								if ((v154 < v45)) {
									v81 = v154;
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
		i63f7d9c53b1abaac(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v57, a5, a3);
		return ;
	} else {
		return ;
	}
}

/// `member_kill`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i6c174e57ac86a19b(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: R<2>) -> R<2> {
	let mut v3: R<2>;
	let mut v17: bool;
	let mut v19: u64;
	let mut v20: u64;
	let mut v22: u32;
	let mut v24: u32;
	let mut v28: u32;
	let mut v30: R<4>;
	let mut v32: R<2>;
	let mut v40: R<2>;
	let mut v34: R<2>;
	let mut v35: R<2>;
	let mut v36: R<2>;
	let mut v37: R<2>;
	let mut v38: bool;
	let mut v42: R<2>;
	let mut v44: R<2>;
	let mut v47: R<2>;
	let mut v48: R<2>;
	let mut v49: R<2>;
	let mut v50: R<2>;
	let mut v51: bool;
	let mut v53: R<4>;
	let mut v54: R<4>;
	let mut v56: R<4>;
	let mut v59: R<2>;
	let mut v62: R<2>;
	let mut v63: R<2>;
	let mut v64: R<2>;
	let mut v65: R<2>;
	let mut v66: bool;
	let mut v74: R<2>;
	let mut v75: R<2>;
	let mut v76: bool;
	let mut v68: R<2>;
	let mut v69: R<2>;
	let mut v81: R<2>;
	let mut v82: R<2>;
	let mut v83: R<2>;
	let mut v70: R<2>;
	let mut v71: R<2>;
	let mut v84: bool;
	let mut v97: R<2>;
	let mut v98: R<2>;
	let mut v99: bool;
	let mut v86: R<2>;
	let mut v103: R<4>;
	let mut v104: R<4>;
	let mut v106: R<2>;
	let mut v107: R<2>;
	let mut v108: bool;
	let mut v87: R<2>;
	let mut v88: R<2>;
	let mut v89: R<2>;
	let mut v90: R<2>;
	let mut v91: R<2>;
	let mut v92: R<2>;
	let mut v93: bool;
	let mut v112: R<2>;
	let mut v115: R<2>;
	let mut v116: R<2>;
	'b3: {
		v3 = k;
		v17 = ((((a1.wrapping_add(64u64) as u64)) as *const u8).read_unaligned() != 0);
		v19 = (((a1.wrapping_add(16u64) as u64)) as *const u64).read_unaligned();
		v20 = (((a1 as u64)) as *const u64).read_unaligned();
		v22 = (((a1.wrapping_add(52u64) as u64)) as *const u32).read_unaligned();
		v24 = (((a1.wrapping_add(56u64) as u64)) as *const u32).read_unaligned();
		if ((!v17)) {
			v28 = (((v19.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
			v30 = ice5da2406be24998(Cx { fp: cx.fp.wrapping_add(34816), ..cx }, v3, v19, 0u32, add_r(splat(v28 as u32), a2), 1u32, 0u64);
			v32 = lo::<2, 4>(v30);
			v40 = v32;
			break 'b3;
		} else {
			'b6: {
				v34 = iaf13de9f0e1074d4(Cx { fp: cx.fp.wrapping_add(33280), ..cx }, v3, v20, a2);
				v35 = ceq_r(v34, R([vdupq_n_u32(0); 2]));
				v36 = v35;
				v37 = bic_r(v3, v36);
				v38 = any(&v37);
				if v38 {
					v42 = i84d4cbb8a2eff899(Cx { fp: cx.fp.wrapping_add(33280), ..cx }, v37, v20, a2);
					v44 = bsl_r(v37, R(core::array::from_fn(|r| vcgeq_s32(vreinterpretq_s32_u32(v42.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r])))), v35);
					v47 = v44;
					break 'b6;
				} else {
					v47 = v35;
					break 'b6;
				}
			}
			v48 = v47;
			v49 = and_r(v3, v48);
			v50 = bic_r(v3, v49);
			v51 = any(&v50);
			if v51 {
				v53 = fla((cx.fp as u64).wrapping_add(8448), 368);
				v54 = fla((cx.fp as u64).wrapping_add(20224), 368);
				id6f590693564b3e3(Cx { fp: cx.fp.wrapping_add(33280), ..cx }, v50, a0, v22, v20, a2, v24);
				v56 = fla((cx.fp as u64).wrapping_add(52224), 368);
				cpyb((cx.fp as u64).wrapping_add(20224), (cx.fp as u64).wrapping_add(52224), &v50, 368);
				cpyb((cx.fp as u64).wrapping_add(8448), (cx.fp as u64).wrapping_add(20224), &v50, 368);
				v59 = iac3b8c29d2df4444(Cx { fp: cx.fp.wrapping_add(33280), ..cx }, v50, v53);
				(v62, v63, v64, v65) = (v50, v59, v49, splat(4294967295u32 as u32));
				'l9: loop {
					'b14: {
						v66 = any(&v62);
						if v66 {
							v74 = cne_r(v63, splat(4294967295u32 as u32));
							v75 = and_r(v62, v74);
							v76 = any(&v75);
							if v76 {
								(v81, v82, v83) = (v75, splat(0u32 as u32), splat(if true { u32::MAX } else { 0 }));
								'l15: loop {
									'b20: {
										v84 = any(&v81);
										if v84 {
											v97 = and_r(clt_r(v82, splat(v24 as u32)), v83);
											v98 = and_r(v81, v97);
											v99 = any(&v98);
											if v99 {
												v103 = i48dfc2651bb78ef1(Cx { fp: cx.fp.wrapping_add(33280), ..cx }, v98, add64(v53, splat64(184u64 as u64)), v63, v82);
												v104 = id02abe6c05a9edee(Cx { fp: cx.fp.wrapping_add(33280), ..cx }, v98, v20, a2, v82);
												v106 = bsl_r(v98, eq64(v103, v104), v83);
												v107 = bic_r(v98, v64);
												v108 = any(&v107);
												if v108 {
													v112 = bsl_r(v107, add_r(v82, splat(1u32 as u32)), v82);
													(v81, v82, v83) = (v107, v112, v106);
													continue 'l15;
												} else {
													v86 = v106;
													break 'b20;
												}
											} else {
												v86 = v83;
												break 'b20;
											}
										} else {
											v86 = v83;
											break 'b20;
										}
									}
									v87 = bic_r(v75, v64);
									v88 = v86;
									v89 = and_r(v87, v88);
									v90 = bsl_r(v89, v63, v65);
									v91 = orr_r(v64, v89);
									v92 = bic_r(v75, v91);
									v93 = any(&v92);
									if v93 {
										v115 = iac3b8c29d2df4444(Cx { fp: cx.fp.wrapping_add(33280), ..cx }, v92, v53);
										v116 = bsl_r(v92, v115, v63);
										(v62, v63, v64, v65) = (v92, v116, v91, v90);
										continue 'l9;
									} else {
										(v68, v69) = (v91, v90);
										break 'b14;
									}
								}
							} else {
								(v68, v69) = (v64, v65);
								break 'b14;
							}
						} else {
							(v68, v69) = (v64, v65);
							break 'b14;
						}
					}
					v70 = bic_r(v50, v68);
					v71 = bsl_r(v70, splat(4294967295u32 as u32), v69);
					v40 = v71;
					break 'b3;
				}
			} else {
				v40 = splat(4294967295u32 as u32);
				break 'b3;
			}
		}
	}
	return v40;
}

/// `wv_adder`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i6c372953fbb054fb(cx: Cx, k: R<2>, a0: R<4>, a1: R<2>, a2: R<2>) -> R<2> {
	let mut v1: R<2>;
	let mut v5: R<2>;
	let mut v9: u32;
	let mut v12: u64;
	let mut v14: R<2>;
	let mut v15: R<2>;
	let mut v16: bool;
	let mut v19: R<2>;
	let mut v24: R<2>;
	let mut v28: R<2>;
	let mut v34: R<2>;
	let mut v35: R<2>;
	let mut v36: R<2>;
	let mut v37: R<2>;
	let mut v30: R<2>;
	let mut v32: R<2>;
	let mut v38: bool;
	let mut v46: R<2>;
	let mut v47: R<2>;
	let mut v48: bool;
	let mut v40: R<2>;
	let mut v41: R<2>;
	let mut v51: R<2>;
	let mut v55: R<2>;
	let mut v57: R<2>;
	let mut v58: R<2>;
	let mut v59: R<2>;
	let mut v60: R<2>;
	let mut v61: R<2>;
	let mut v62: bool;
	let mut v42: R<2>;
	let mut v43: R<2>;
	let mut v66: R<2>;
	'b4: {
		v1 = k;
		v5 = R([vdupq_n_u32(0); 2]);
		v9 = 0u32;
		v12 = (l64(a0)[first(&v1) & 7] as u64);
		v14 = eq64(a0, splat64(v12 as u64));
		v15 = bic_r(v1, v14);
		v16 = any(&v15);
		if v16 {
			v19 = lda_u32(add64(a0, splat64(488u64 as u64)), v1);
			v24 = lda_u32(add64(a0, cat_w(add_r(v19, mul_r(splat(4u32 as u32), a1)), R([vdupq_n_u32(0); 2]))), v1);
			v28 = lda_u32(add64(a0, cat_w(add_r(v24, splat(24u32 as u32)), R([vdupq_n_u32(0); 2]))), v1);
			(v34, v35, v36, v37) = (v1, splat(0u32 as u32), splat(v9 as u32), v5);
			'l3: loop {
				'b9: {
					v38 = any(&v34);
					if v38 {
						v46 = cle_r(v35, v28);
						v47 = and_r(v34, v46);
						v48 = any(&v47);
						if v48 {
							v51 = i9d3405895b4cec2d(Cx { fp: cx.fp.wrapping_add(2048), ..cx }, v47, a0, a1, v35);
							v55 = lda_u32(add64(a0, cat_w(add_r(v51, splat(24u32 as u32)), R([vdupq_n_u32(0); 2]))), v47);
							v57 = ceq_r(v55, a2);
							v58 = and_r(v47, v57);
							v59 = bsl_r(v58, v51, v36);
							v60 = orr_r(v37, v58);
							v61 = bic_r(v47, v60);
							v62 = any(&v61);
							if v62 {
								v66 = bsl_r(v61, add_r(v35, splat(1u32 as u32)), v35);
								(v34, v35, v36, v37) = (v61, v66, v59, v60);
								continue 'l3;
							} else {
								(v40, v41) = (v60, v59);
								break 'b9;
							}
						} else {
							(v40, v41) = (v37, v36);
							break 'b9;
						}
					} else {
						(v40, v41) = (v37, v36);
						break 'b9;
					}
				}
				v42 = bic_r(v1, v40);
				v43 = bsl_r(v42, splat(4294967295u32 as u32), v41);
				v32 = v43;
				break 'b4;
			}
		} else {
			v30 = id828ed3e10f70cd1(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v1, v12, a1, a2);
			v32 = v30;
			break 'b4;
		}
	}
	return v32;
}

/// `clif_f16_end`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i6c670f81d4d25540(cx: Cx, k: R<2>, a0: R<4>, a1: R<4>, a2: R<4>, a3: R<2>) -> R<2> {
	let mut v0: R<2>;
	let mut v8: u64;
	let mut v10: R<2>;
	let mut v11: R<2>;
	let mut v12: u64;
	let mut v14: R<2>;
	let mut v15: R<2>;
	let mut v16: R<2>;
	let mut v17: u64;
	let mut v19: R<2>;
	let mut v20: R<2>;
	let mut v21: R<2>;
	let mut v22: bool;
	let mut v24: R<2>;
	let mut v25: R<2>;
	let mut v27: R<2>;
	let mut v28: R<2>;
	let mut v29: R<2>;
	let mut v34: R<2>;
	let mut v36: R<2>;
	let mut v37: R<2>;
	let mut v38: R<2>;
	let mut v42: R<2>;
	let mut v40: R<2>;
	'b3: {
		v0 = k;
		v8 = (l64(a0)[first(&v0) & 7] as u64);
		v10 = eq64(a0, splat64(v8 as u64));
		v11 = bic_r(v0, v10);
		v12 = (l64(a1)[first(&v0) & 7] as u64);
		v14 = eq64(a1, splat64(v12 as u64));
		v15 = bic_r(v0, v14);
		v16 = orr_r(v11, v15);
		v17 = (l64(a2)[first(&v0) & 7] as u64);
		v19 = eq64(a2, splat64(v17 as u64));
		v20 = bic_r(v0, v19);
		v21 = orr_r(v16, v20);
		v22 = any(&v21);
		if v22 {
			v24 = id5880fb2d81706e9(Cx { fp: cx.fp.wrapping_add(2048), ..cx }, v0, a0, a1, a2, a3);
			v25 = idefdf8fdd3833a2a(Cx { fp: cx.fp.wrapping_add(2048), ..cx }, v0, a0, a1, a2, a3);
			v27 = clt_r(v25, v24);
			v28 = bic_r(v0, v27);
			v29 = bsl_r(v28, v25, v24);
			v34 = lda_u32(add64(a1, splat64((((92u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64)) as u64)), v0);
			v36 = clt_r(v29, v34);
			v37 = bic_r(v0, v36);
			v38 = bsl_r(v37, v34, v29);
			v42 = v38;
			break 'b3;
		} else {
			v40 = i509da6eb305f8d6d(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v0, v8, v12, v17, a3);
			v42 = v40;
			break 'b3;
		}
	}
	return v42;
}

/// `plan_order_order`'s chunk of every lane.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i6c690de45738a523(cx: Cx) {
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
	ibb0a4c331f1e5027(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64, v65);
	return;
}

